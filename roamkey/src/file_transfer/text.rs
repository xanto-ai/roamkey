//! Clipboard text that does not fit into a clipboard frame (feature 006).
//!
//! The service only handles a [`TextOffer`]; the text itself stays in here,
//! behind an `Arc`, because it can be up to 100 MiB long and the service loop
//! also moves the pointer. Hashing, checking and writing it to the clipboard
//! happen on the transfer runtime. What a peer sends is not trusted, and
//! contents are never logged.
//!
//! The clipboard generation decides which text wins. Every change of the
//! clipboard, here or accepted from a peer, starts a new one, and only the
//! text of the current generation is served, announced or written. Copies
//! that the monitor doesn't report start none. The change marker of the
//! clipboard and the time of its last change give those away.

use std::collections::VecDeque;
use std::io;
use std::net::{IpAddr, SocketAddr};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use input_capture::clipboard::{
    ChangeMarker, ClipboardMonitor, ClipboardWatch, ReadBack, Reported,
};
use input_emulation::clipboard::{ClipboardEmulation, ClipboardError, LockedClipboard};
use input_event::ClipboardImage;
use roamkey_i18n::{FluentArgs, Language, translate_in};
use roamkey_ipc::ClientHandle;
use roamkey_proto::{MAX_TEXT_BYTES, TextOffer};
use sha2::{Digest, Sha256};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::task::spawn_blocking;
use tokio_util::sync::CancellationToken;

use super::failure::{FailureKind, classify, size_text};
use super::{
    Ctx, FileTransfer, Notices, REQ_PUSH, STATUS_DENIED, STATUS_OK, STATUS_UNKNOWN, TransferEvent,
    Upstream, check_status, dial, open_stream, tls, write_request,
};
use crate::client::ClientManager;
use crate::notify::peer_text;

pub(super) const REQ_TEXT_FETCH_V1: u8 = 5;

/// Announcements remembered to recognize repeated ones.
const MAX_SEEN: usize = 64;
/// First allocation for a text; it grows with what really arrives.
const FIRST_BUFFER: usize = 64 * 1024;
/// Pushed as the length of a text that is no longer current.
const OUTDATED: u64 = u64::MAX;
/// How long to try while another program is using the clipboard, and how often.
const PATIENCE: Duration = Duration::from_secs(2);
const TRY_AGAIN_AFTER: Duration = Duration::from_millis(50);

/// Shortened in tests.
#[derive(Clone, Copy)]
struct Timing {
    /// A fetch that takes longer is shown to the user.
    notice_after: Duration,
    retry_after: Duration,
    /// Pauses before each announcement; the frames may be lost.
    announce_after: [Duration; 3],
}

impl Default for Timing {
    fn default() -> Self {
        Self {
            notice_after: Duration::from_secs(2),
            retry_after: Duration::from_secs(1),
            announce_after: [0, 1, 2].map(Duration::from_secs),
        }
    }
}

/// The system clipboard as far as text from peers is concerned.
pub(crate) struct TextClipboard {
    /// `None` if the clipboard is disabled (L04).
    sink: Option<ClipboardEmulation>,
    watch: ClipboardWatch,
    /// As if another program was using the clipboard.
    #[cfg(test)]
    occupied: std::sync::atomic::AtomicBool,
}

impl Clone for TextClipboard {
    fn clone(&self) -> Self {
        Self {
            sink: self.sink.clone(),
            watch: self.watch.clone(),
            #[cfg(test)]
            occupied: std::sync::atomic::AtomicBool::new(
                self.occupied.load(std::sync::atomic::Ordering::SeqCst),
            ),
        }
    }
}

impl TextClipboard {
    pub(crate) fn new(
        sink: Option<ClipboardEmulation>,
        monitor: Option<&ClipboardMonitor>,
    ) -> Self {
        Self {
            sink,
            watch: match monitor {
                Some(monitor) => monitor.watch(),
                None => ClipboardWatch::new(Default::default()),
            },
            #[cfg(test)]
            occupied: Default::default(),
        }
    }

    /// Run `f` while nothing else in this program writes to the clipboard.
    fn locked<T>(&self, f: impl FnOnce(Option<&mut LockedClipboard>) -> T) -> T {
        match &self.sink {
            Some(sink) => sink.locked(|clipboard| f(Some(clipboard))),
            None => f(None),
        }
    }

    pub(crate) fn look(&self) -> ChangeMarker {
        self.watch.look()
    }

    pub(crate) fn changed_at(&self) -> Option<Instant> {
        self.watch.changed_at()
    }

    /// Blocking. Write `text` if it is still `wanted`, which is asked with
    /// the clipboard locked. It is not locked between attempts, so that a
    /// later text doesn't have to wait for this one.
    fn write(
        &self,
        text: &str,
        read_back: ReadBack,
        wanted: impl Fn() -> bool,
    ) -> Result<Written, ClipboardError> {
        let started = Instant::now();
        loop {
            match self.try_write(text, read_back, &wanted) {
                Err(ClipboardError::Occupied) if started.elapsed() < PATIENCE => {
                    std::thread::sleep(TRY_AGAIN_AFTER)
                }
                result => return result,
            }
        }
    }

    fn try_write(
        &self,
        text: &str,
        read_back: ReadBack,
        wanted: impl Fn() -> bool,
    ) -> Result<Written, ClipboardError> {
        self.locked(|clipboard| {
            if !wanted() {
                return Ok(Written::Superseded);
            }
            let Some(clipboard) = clipboard else {
                return Ok(Written::Disabled);
            };
            #[cfg(test)]
            if self.occupied.load(std::sync::atomic::Ordering::SeqCst) {
                return Err(ClipboardError::Occupied);
            }
            let set = || clipboard.set_text(text);
            let marker = self.watch.record_text(text, read_back, set)?;
            Ok(Written::Done(marker))
        })
    }

    /// Blocking. Write image content while holding the same clipboard lock as
    /// text writes, and record it so the monitor does not self-echo.
    pub(crate) fn write_image(
        &self,
        image: &ClipboardImage,
        read_back: ReadBack,
        wanted: impl Fn() -> bool,
    ) -> Result<Written, ClipboardError> {
        let started = Instant::now();
        loop {
            let result = self.locked(|clipboard| {
                if !wanted() {
                    return Ok(Written::Superseded);
                }
                let Some(clipboard) = clipboard else {
                    return Ok(Written::Disabled);
                };
                let marker = self
                    .watch
                    .record_image(image, read_back, || clipboard.set_image(image))?;
                Ok(Written::Done(marker))
            });
            match result {
                Err(ClipboardError::Occupied) if started.elapsed() < PATIENCE => {
                    std::thread::sleep(TRY_AGAIN_AFTER)
                }
                result => return result,
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Written {
    /// The clipboard is at this marker now.
    Done(ChangeMarker),
    /// The clipboard changed since; nothing was written.
    Superseded,
    /// There is no clipboard to write to.
    Disabled,
}

/// When a text was copied, on whatever computer.
#[derive(Debug, Clone, Copy)]
struct Copied {
    /// It was this old ...
    age: Duration,
    /// ... at this time. Not subtracted, because a clock may start later.
    at: Instant,
}

impl Copied {
    fn now() -> Self {
        Self::on(Instant::now())
    }

    fn on(at: Instant) -> Self {
        let age = Duration::ZERO;
        Self { age, at }
    }

    /// Longer ago than anything else.
    fn unknown() -> Self {
        Self {
            age: Duration::MAX,
            ..Self::now()
        }
    }

    /// As the announcement says that arrived just now.
    fn before(offer: &TextOffer) -> Self {
        let age = Duration::from_millis(offer.age_ms.into());
        Self { age, ..Self::now() }
    }

    fn age(&self) -> Duration {
        self.age.saturating_add(self.at.elapsed())
    }
}

#[derive(Clone)]
struct LongText {
    /// Its age is that of [`LongText::copied`].
    offer: TextOffer,
    text: Arc<String>,
    copied: Copied,
    /// The clipboard with this text, unless writing it failed.
    marker: Option<ChangeMarker>,
}

pub(super) struct State {
    inner: Mutex<Inner>,
    clipboard: TextClipboard,
    /// Held while a text is fetched: one at a time.
    fetching: tokio::sync::Mutex<()>,
    timing: Timing,
}

impl State {
    pub(super) fn clipboard_clone(&self) -> TextClipboard {
        self.clipboard.clone()
    }
}

#[derive(Default)]
struct Inner {
    generation: u64,
    /// The text peers can fetch now. Only ever of the current generation.
    current: Option<LongText>,
    /// Ends a fetch for the current generation.
    cancel: CancellationToken,
    seen: VecDeque<u64>,
    /// Anything a peer had copied was accepted.
    received: bool,
    /// Texts that were current at some time, up to now.
    offered: VecDeque<u64>,
}

/// Remember `id` along with some others.
fn remember(ids: &mut VecDeque<u64>, id: u64) {
    if ids.len() == MAX_SEEN {
        ids.pop_front();
    }
    ids.push_back(id);
}

impl State {
    pub(super) fn new(clipboard: TextClipboard) -> Self {
        Self {
            inner: Default::default(),
            clipboard,
            fetching: Default::default(),
            timing: Default::default(),
        }
    }

    /// Start a new generation. Returns it, its cancellation and the text
    /// that was current until now.
    fn supersede(&self) -> (u64, CancellationToken, Option<LongText>) {
        let mut inner = self.inner.lock().expect("lock");
        inner.generation += 1;
        std::mem::take(&mut inner.cancel).cancel();
        (inner.generation, inner.cancel.clone(), inner.current.take())
    }

    pub(super) fn generation(&self) -> u64 {
        self.inner.lock().expect("lock").generation
    }

    fn is_current(&self, generation: u64) -> bool {
        self.generation() == generation
    }

    /// Offer `text` to peers unless the clipboard changed since `generation`.
    fn hold(&self, generation: u64, text: LongText) -> bool {
        let mut inner = self.inner.lock().expect("lock");
        let current = inner.generation == generation;
        if current {
            remember(&mut inner.offered, text.offer.id);
            inner.current = Some(text);
        }
        current
    }

    fn get(&self, id: u64) -> Option<LongText> {
        let inner = self.inner.lock().expect("lock");
        inner.current.clone().filter(|c| c.offer.id == id)
    }

    /// Note that content of a peer replaces what is on the clipboard.
    pub(super) fn received(&self) {
        self.inner.lock().expect("lock").received = true;
    }

    /// Whether something is known to have come here later than `offer`, which
    /// arrived just now and was `copied` before.
    fn has_newer_than(&self, offer: &TextOffer, copied: Copied) -> bool {
        let unknown = offer.age_ms == u32::MAX;
        self.changed_since(copied) || unknown && self.inner.lock().expect("lock").received
    }

    /// Whether something was copied here later than `copied`, reported or
    /// not, as far as the monitor has noticed.
    fn changed_since(&self, copied: Copied) -> bool {
        let changed = self.clipboard.watch.changed_at();
        changed.is_some_and(|at| at.elapsed() < copied.age())
    }

    /// Blocking. Have `write` put files on the clipboard, unless it changed
    /// since `generation` began. `false` if so.
    pub(super) fn write_files(
        &self,
        generation: u64,
        paths: Vec<PathBuf>,
        write: impl FnOnce() -> Result<(), String>,
    ) -> Result<bool, String> {
        self.clipboard.locked(|_| {
            let current = self.is_current(generation);
            if current {
                self.clipboard.watch.record_files(paths, write)?;
            }
            Ok(current)
        })
    }

    /// `false` if `id` was announced before.
    fn first_seen(&self, id: u64) -> bool {
        let mut inner = self.inner.lock().expect("lock");
        if inner.seen.contains(&id) {
            return false;
        }
        remember(&mut inner.seen, id);
        true
    }
}

/// Where an announced text is fetched.
pub(crate) struct TextSource {
    pub(crate) upstream: Upstream,
    /// Certificate an upstream that dials back has to present.
    pub(crate) expected: Option<String>,
}

/// Peers to announce a text to.
#[derive(Debug, Clone)]
pub(crate) enum Audience {
    /// Everyone, except the peer the text came from: its handle, if this
    /// computer dialed it, and address.
    Everyone(Option<(Option<ClientHandle>, IpAddr)>),
    Client(ClientHandle),
    /// Nobody yet, only computers the pointer enters.
    Later,
}

/// What became of long text that was copied here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CopiedText {
    Offered,
    TooLong,
    /// It was there before this program started, and there is newer content.
    Outdated,
}

/// Asks the service to announce a text.
#[derive(Debug, Clone)]
pub(crate) struct TextAnnouncement {
    generation: u64,
    offer: TextOffer,
    copied: Copied,
    /// Certificate of the computer the text was copied on.
    pub(crate) origin: String,
    pub(crate) audience: Audience,
    /// The same announcement is made several times.
    pub(crate) first: bool,
}

impl TextAnnouncement {
    /// To be sent now: it says how old the text is.
    pub(crate) fn offer(&self) -> TextOffer {
        TextOffer {
            age_ms: self.copied.age().as_millis().try_into().unwrap_or(u32::MAX),
            ..self.offer
        }
    }
}

/// An accepted announcement.
struct Arrival {
    offer: TextOffer,
    copied: Copied,
    source: TextSource,
    origin: String,
    audience: Audience,
    generation: u64,
    /// The same text, if it was already here.
    held: Option<LongText>,
}

impl FileTransfer {
    /// The clipboard changed: whatever text is offered or on its way is
    /// outdated. Returns the new generation.
    pub(super) fn supersede_text(&self) -> u64 {
        let (generation, _, old) = self.ctx.text.supersede();
        self.discard(old);
        generation
    }

    /// Freeing 100 MiB takes time the service loop doesn't have.
    fn discard(&self, old: impl Send + 'static) {
        if let Some(runtime) = &self.runtime {
            runtime.spawn_blocking(move || drop(old));
        }
    }

    /// Text that needs a [`TextOffer`] was copied on this computer, which has
    /// the certificate `origin`. It is announced once it is hashed. If it is
    /// too long for that, the previous text is gone all the same.
    ///
    /// Text that was there when this program started may be older than what
    /// other computers hold, so it is only announced where the pointer goes.
    pub(crate) fn offer_text(&mut self, text: String, origin: &str) -> CopiedText {
        let reported = self.ctx.text.clipboard.watch.reported();
        let reported = reported.unwrap_or_else(|| Reported {
            marker: Default::default(),
            copied: Some(Instant::now()),
        });
        let too_long = text.len() > MAX_TEXT_BYTES;
        if reported.copied.is_none() && (too_long || self.ctx.text.generation() > 0) {
            log::debug!("not offering {} bytes from before the start", text.len());
            self.discard(text);
            return CopiedText::Outdated;
        }
        self.local_copy();
        if too_long {
            log::info!("copied text of {} bytes is too long to send", text.len());
            self.discard(text);
            return CopiedText::TooLong;
        }
        let generation = self.ctx.text.generation();
        let (ctx, origin) = (self.ctx.clone(), origin.to_owned());
        self.rt().spawn(async move {
            let text = Arc::new(text);
            let hashed = text.clone();
            let hash = spawn_blocking(move || Sha256::digest(hashed.as_bytes()).into());
            let sha256 = match hash.await {
                Ok(sha256) => sha256,
                Err(e) => return log::warn!("cannot offer copied text: {e}"),
            };
            let offer = TextOffer {
                id: tls::random_u64(),
                bytes: text.len() as u64,
                sha256,
                age_ms: 0,
            };
            let (copied, audience) = match reported.copied {
                Some(at) => (Copied::on(at), Audience::Everyone(None)),
                None => (Copied::unknown(), Audience::Later),
            };
            let text = LongText {
                offer,
                text,
                copied,
                marker: Some(reported.marker),
            };
            if !ctx.text.hold(generation, text) {
                return log::debug!("dropping copied {offer}: clipboard changed since");
            }
            log::info!("local clipboard holds {offer}");
            announce(&ctx, generation, offer, copied, origin, audience).await;
        });
        CopiedText::Offered
    }

    /// Put text that came in a clipboard frame on the clipboard, unless it
    /// changes again before that. Does not wait for it.
    pub(crate) fn apply_text(&mut self, text: String, source: String) {
        self.disarm();
        let generation = self.supersede_text();
        self.ctx.text.received();
        let ctx = self.ctx.clone();
        self.rt().spawn_blocking(move || {
            let wanted = || ctx.text.is_current(generation);
            match ctx.text.clipboard.write(&text, ReadBack::Yes, wanted) {
                Ok(Written::Done(_)) => {
                    log::info!("applied clipboard ({} bytes) from {source}", text.len())
                }
                Ok(Written::Superseded) => {
                    log::debug!("not applying clipboard from {source}: changed since")
                }
                Ok(Written::Disabled) => {
                    log::warn!("clipboard unavailable; ignoring frame from {source}")
                }
                Err(e) => log::warn!("failed to set clipboard from {source}: {e}"),
            }
        });
    }

    /// A peer announced `offer`: fetch it from `source`, put it on the
    /// clipboard and announce it to `audience`. `name` is that of the
    /// computer `origin` where the text was copied, for the user.
    pub(crate) fn fetch_text(
        &mut self,
        offer: TextOffer,
        source: TextSource,
        origin: String,
        audience: Audience,
        name: String,
    ) {
        if offer.bytes > MAX_TEXT_BYTES as u64 {
            return log::warn!("ignoring {offer}: too long");
        }
        if !self.ctx.text.first_seen(offer.id) {
            return log::debug!("ignoring {offer}: announced before");
        }
        let copied = Copied::before(&offer);
        if self.ctx.text.has_newer_than(&offer, copied) {
            return log::info!("ignoring {offer}: something was copied here since");
        }
        self.disarm();
        self.ctx.text.received();
        let (generation, cancel, old) = self.ctx.text.supersede();
        let held = old
            .clone()
            .filter(|old| old.offer.sha256 == offer.sha256 && old.offer.bytes == offer.bytes);
        self.discard(old);
        let arrival = Arrival {
            offer,
            copied,
            source,
            origin,
            audience,
            generation,
            held,
        };
        let ctx = self.ctx.clone();
        self.rt().spawn(async move {
            tokio::select! {
                biased;
                () = cancel.cancelled() => log::info!("{offer} is outdated: clipboard changed"),
                () = receive(&ctx, arrival, ctx.notices(name)) => {}
            }
        });
    }

    /// Whether peers can fetch the text `id` from here now.
    pub(crate) fn knows_text(&self, id: u64) -> bool {
        self.ctx.text.get(id).is_some()
    }

    /// Whether the clipboard has not changed since `announcement` was made.
    pub(crate) fn is_current_text(&self, announcement: &TextAnnouncement) -> bool {
        self.ctx.text.is_current(announcement.generation)
    }

    /// Announce the text `id` to one client only, if it is current.
    pub(crate) fn announce_text_to(&self, handle: ClientHandle, id: u64, origin: String) {
        let ctx = self.ctx.clone();
        let generation = ctx.text.generation();
        let Some(text) = ctx.text.get(id) else {
            return;
        };
        self.rt().spawn(async move {
            let (offer, copied) = (text.offer, text.copied);
            drop(text);
            let audience = Audience::Client(handle);
            announce(&ctx, generation, offer, copied, origin, audience).await
        });
    }

    /// The client `handle` at `addr` asks us to dial back and push `id`, with
    /// its `token`. `false` if that never was a text. The switch for files
    /// has no say in it.
    pub(crate) fn answer_text_pull(
        &self,
        clients: &ClientManager,
        handle: ClientHandle,
        addr: SocketAddr,
        id: u64,
        token: u64,
    ) -> bool {
        let offered = |inner: &Inner| inner.offered.contains(&id);
        if !offered(&self.ctx.text.inner.lock().expect("lock")) {
            return false;
        }
        if !clients.clipboard_send_enabled(handle) {
            log::debug!("ignoring text pull from client {handle}: clipboard_send disabled");
        } else if let Some(fingerprint) = clients.peer_fingerprint(handle) {
            self.push_text(handle, addr, fingerprint, id, token);
        } else {
            log::warn!("ignoring text pull from client {handle}: peer certificate unknown");
        }
        true
    }

    /// Dial a client that may have the text `id` and push it, or tell that it
    /// is outdated.
    fn push_text(
        &self,
        handle: ClientHandle,
        addr: SocketAddr,
        fingerprint: String,
        id: u64,
        token: u64,
    ) {
        let text = self.ctx.text.get(id).map(|current| current.text);
        let ctx = self.ctx.clone();
        self.rt().spawn(async move {
            let text = text.as_ref().map(|text| text.as_str());
            let what = if text.is_some() {
                ""
            } else {
                "that is outdated "
            };
            match push(&ctx, addr, fingerprint, token, text).await {
                Ok(()) => log::info!("pushed text {id:016x} {what}to client {handle}"),
                Err(e) => log::warn!("push of text {id:016x} to client {handle} failed: {e}"),
            }
        });
    }

    /// Text of `bytes` was copied that no peer will get.
    pub(crate) fn notify_text_too_long(&self, bytes: usize) {
        self.ctx.notices(String::new()).text_too_long(bytes);
    }

    /// The computer called `peer` can't take the text announced by this one.
    pub(crate) fn notify_text_peer_outdated(&self, peer: String) {
        self.ctx.notices(peer).text_peer_outdated();
    }
}

impl Notices {
    fn text_too_long(&self, bytes: usize) {
        // A little over the limit must not be rounded down to it.
        const TENTH: usize = (1usize << 20).div_ceil(10);
        let bytes = bytes.max(MAX_TEXT_BYTES + TENTH);
        self.notice("text_too_long", |lang| {
            let mut args = FluentArgs::new();
            args.set("size", size_text(bytes as u64));
            args.set("limit", size_text(MAX_TEXT_BYTES as u64));
            translate_in(lang, "notify-text-too-long", Some(&args))
        });
    }

    fn text_peer_outdated(&self) {
        let keys = [
            "notify-text-peer-outdated",
            "notify-text-peer-outdated-no-name",
        ];
        self.notice("text_peer_outdated", self.about_peer(keys, None));
    }

    fn text_failed(&self) {
        let keys = ["notify-text-failed", "notify-text-failed-no-name"];
        self.notice("text_failed", self.about_peer(keys, None));
    }

    fn text_receiving(&self, bytes: u64) {
        let keys = ["notify-text-receiving", "notify-text-receiving-no-name"];
        self.notice("text_receiving", self.about_peer(keys, Some(bytes)));
    }

    fn text_ready(&self) {
        self.notice("text_ready", |lang| {
            translate_in(lang, "notify-text-ready", None)
        });
    }

    fn about_peer(
        &self,
        keys: [&'static str; 2],
        bytes: Option<u64>,
    ) -> impl FnOnce(Language) -> String + '_ {
        move |lang| {
            let mut args = FluentArgs::new();
            if let Some(bytes) = bytes {
                args.set("size", size_text(bytes));
            }
            peer_text(lang, keys, &self.peer, args)
        }
    }
}

/// Have the service announce `offer` until the clipboard changes. The text
/// itself is not held meanwhile, or it could not be freed.
async fn announce(
    ctx: &Ctx,
    generation: u64,
    offer: TextOffer,
    copied: Copied,
    origin: String,
    audience: Audience,
) {
    let mut announcement = TextAnnouncement {
        generation,
        offer,
        copied,
        origin,
        audience,
        first: true,
    };
    for after in ctx.text.timing.announce_after {
        tokio::time::sleep(after).await;
        if !ctx.text.is_current(generation) {
            return;
        }
        let _ = ctx
            .events
            .send(TransferEvent::AnnounceText(announcement.clone()));
        if matches!(announcement.audience, Audience::Later) {
            return;
        }
        announcement.first = false;
    }
}

/// How an arrival ended, if not with an error.
enum Outcome {
    /// Peers can fetch the text from here now. The error is why it could not
    /// be written to the clipboard of this computer.
    Published(Option<ClipboardError>),
    Superseded,
}

async fn receive(ctx: &Arc<Ctx>, arrival: Arrival, notices: Notices) {
    let offer = arrival.offer;
    let started = Instant::now();
    let mut noticed = false;
    let outcome = {
        let mut work = std::pin::pin!(fetch_and_publish(ctx, &arrival));
        tokio::select! {
            biased;
            outcome = &mut work => outcome,
            () = tokio::time::sleep(ctx.text.timing.notice_after) => {
                notices.text_receiving(offer.bytes);
                noticed = true;
                work.await
            }
        }
    };
    let write_error = match outcome {
        Ok(Outcome::Published(e)) => e,
        Ok(Outcome::Superseded) => {
            return log::info!("{offer} is outdated: clipboard changed");
        }
        // The peer has something newer, which it announces as well.
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            return log::info!("{offer} is no longer available");
        }
        Err(e) => {
            log::warn!("failed to receive {offer}: {e}");
            return notices.text_failed();
        }
    };
    match write_error {
        Some(e) => {
            log::warn!("failed to put {offer} on the clipboard: {e}");
            notices.text_failed();
        }
        None => {
            log::info!(
                "received {offer} in {:.1}s",
                started.elapsed().as_secs_f64()
            );
            if noticed {
                notices.text_ready();
            }
        }
    }
    let Arrival {
        generation,
        origin,
        audience,
        copied,
        held,
        ..
    } = arrival;
    drop(held);
    announce(ctx, generation, offer, copied, origin, audience).await;
}

async fn fetch_and_publish(ctx: &Arc<Ctx>, arrival: &Arrival) -> io::Result<Outcome> {
    // First: every copy that is made here from now on is later.
    let looking = ctx.clone();
    let now = spawn_blocking(move || looking.text.clipboard.watch.look()).await?;
    let (offer, copied, generation) = (arrival.offer, arrival.copied, arrival.generation);
    if ctx.text.changed_since(copied) {
        return Ok(Outcome::Superseded);
    }
    if let Some(held) = &arrival.held {
        let marker = held.marker.as_ref();
        if marker.is_some_and(|marker| marker.unchanged_until(&now)) {
            // Still there. A clipboard manager would take another write for a
            // copy, and if the peer has one too, that would never end.
            let text = LongText {
                offer,
                copied,
                ..held.clone()
            };
            return Ok(if ctx.text.hold(generation, text) {
                Outcome::Published(None)
            } else {
                Outcome::Superseded
            });
        }
    }
    let _only = ctx.text.fetching.lock().await;
    let text = match &arrival.held {
        Some(held) => held.text.clone(),
        None => Arc::new(fetch(ctx, &arrival.source, offer).await?),
    };
    let text = LongText {
        offer,
        text,
        copied,
        marker: None,
    };
    let ctx = ctx.clone();
    Ok(spawn_blocking(move || publish(&ctx.text, generation, text)).await?)
}

/// Blocking. Write `text` to the clipboard and offer it to peers, unless the
/// clipboard changed since `generation` began, or something was copied here
/// since the text was. That includes copies that the monitor has not seen yet,
/// or keeps to itself, but not what the Universal Clipboard brings: it may
/// well be this text.
fn publish(state: &State, generation: u64, mut text: LongText) -> Outcome {
    let wanted = || {
        state.clipboard.watch.look();
        state.is_current(generation) && !state.changed_since(text.copied)
    };
    let error = match state.clipboard.write(&text.text, ReadBack::No, wanted) {
        Ok(Written::Done(marker)) => {
            text.marker = Some(marker);
            None
        }
        Ok(Written::Superseded) => return Outcome::Superseded,
        Ok(Written::Disabled) => None,
        Err(e) => Some(e),
    };
    if !state.hold(generation, text) {
        return Outcome::Superseded;
    }
    Outcome::Published(error)
}

async fn fetch(ctx: &Arc<Ctx>, source: &TextSource, offer: TextOffer) -> io::Result<String> {
    let mut result = fetch_once(ctx, source, offer).await;
    if let Err(e) = &result {
        // Aborted: the peer lost its access.
        if classify(e) == FailureKind::ConnectionLost
            && e.kind() != io::ErrorKind::ConnectionAborted
        {
            log::info!("fetching {offer} failed, trying once more: {e}");
            tokio::time::sleep(ctx.text.timing.retry_after).await;
            result = fetch_once(ctx, source, offer).await;
        }
    }
    result
}

async fn fetch_once(ctx: &Arc<Ctx>, source: &TextSource, offer: TextOffer) -> io::Result<String> {
    let TextSource { upstream, expected } = source;
    let stream = open_stream(ctx, upstream, offer.id, REQ_TEXT_FETCH_V1, expected.clone()).await?;
    let body = read_body(stream, offer).await?;
    spawn_blocking(move || String::from_utf8(body))
        .await?
        // The error itself contains the text.
        .map_err(|_| invalid("the text is not valid UTF-8"))
}

/// Read what [`write_body`] wrote and check it against `offer`.
async fn read_body(mut input: impl AsyncRead + Unpin, offer: TextOffer) -> io::Result<Vec<u8>> {
    let len = input.read_u64().await?;
    if len == OUTDATED {
        return Err(io::ErrorKind::NotFound.into());
    }
    if len != offer.bytes || len > MAX_TEXT_BYTES as u64 {
        return Err(invalid(format!("{len} bytes instead of {}", offer.bytes)));
    }
    let len = len as usize;
    let mut input = input.take(len as u64);
    let mut hash = Sha256::new();
    let mut body = Vec::new();
    while body.len() < len {
        if body.len() == body.capacity() {
            // The length is only a claim: doubles what has arrived.
            let more = body.len().max(FIRST_BUFFER).min(len - body.len());
            body.reserve_exact(more);
        }
        let start = body.len();
        if input.read_buf(&mut body).await? == 0 {
            return Err(io::ErrorKind::UnexpectedEof.into());
        }
        hash.update(&body[start..]);
    }
    if hash.finalize()[..] != offer.sha256 {
        return Err(invalid("the text is damaged"));
    }
    Ok(body)
}

/// `[len u64][utf8]`, and nothing after it.
async fn write_body<W: AsyncWrite + Unpin>(text: &str, out: &mut W) -> io::Result<()> {
    out.write_u64(text.len() as u64).await?;
    out.write_all(text.as_bytes()).await?;
    out.shutdown().await
}

/// Answer the peer with the certificate `fingerprint`, which wants the text
/// `id`.
pub(super) async fn serve<W: AsyncWrite + Unpin>(
    ctx: &Ctx,
    fingerprint: &str,
    id: u64,
    out: &mut W,
) -> io::Result<()> {
    let allowed = ctx
        .authorized
        .read()
        .expect("lock")
        .get(fingerprint)
        .is_some_and(|peer| peer.clipboard_send);
    let refusal = if !allowed {
        STATUS_DENIED
    } else if let Some(text) = ctx.text.get(id) {
        let peer = &fingerprint[..fingerprint.len().min(8)];
        log::info!("serving text {id:016x} to {peer}");
        out.write_u8(STATUS_OK).await?;
        return write_body(&text.text, out).await;
    } else {
        STATUS_UNKNOWN
    };
    out.write_u8(refusal).await?;
    out.shutdown().await
}

async fn push(
    ctx: &Ctx,
    addr: SocketAddr,
    fingerprint: String,
    token: u64,
    text: Option<&str>,
) -> io::Result<()> {
    let mut stream = dial(ctx, addr, fingerprint).await?;
    write_request(&mut stream, REQ_PUSH, token).await?;
    check_status(&mut stream).await?;
    let Some(text) = text else {
        stream.write_u64(OUTDATED).await?;
        return stream.shutdown().await;
    };
    write_body(text, &mut stream).await
}

fn invalid(what: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, what.into())
}

#[cfg(test)]
impl Default for State {
    /// Without a clipboard.
    fn default() -> Self {
        Self::new(TextClipboard {
            sink: None,
            watch: ClipboardWatch::in_directory("/nonexistent".into()),
            occupied: Default::default(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{authorized_with, cert, fp, node_with_text, scratch, transfer_with};
    use super::super::{
        Captured, ClipboardTarget, IdleLimits, Output, StagedFiles, tls::AuthorizedPeers,
    };
    use super::*;
    use crate::notify::TestRecord;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use tokio::net::TcpListener;
    use tokio::sync::Semaphore;
    use tokio_rustls::TlsAcceptor;
    use webrtc_dtls::crypto::Certificate;

    const QUICK: Timing = Timing {
        notice_after: Duration::from_secs(60),
        retry_after: Duration::from_millis(20),
        announce_after: [Duration::ZERO, Duration::from_millis(20), Duration::ZERO],
    };

    /// A computer with its own clipboard in a directory. Nothing polls it
    /// unless there is a `monitor`.
    struct Computer {
        cert: Certificate,
        transfer: FileTransfer,
        ctx: Arc<Ctx>,
        addr: SocketAddr,
        seen: Arc<Mutex<Captured>>,
        clipboard: PathBuf,
        monitor: Option<ClipboardMonitor>,
    }

    impl Drop for Computer {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.clipboard);
        }
    }

    async fn computer_with(cert: Certificate, peers: AuthorizedPeers, timing: Timing) -> Computer {
        let clipboard = scratch("text");
        std::fs::write(clipboard.join("text"), "before").unwrap();
        let watch = ClipboardWatch::in_directory(clipboard.clone());
        computer_in(clipboard, watch, None, cert, peers, timing).await
    }

    async fn computer_in(
        clipboard: PathBuf,
        watch: ClipboardWatch,
        monitor: Option<ClipboardMonitor>,
        cert: Certificate,
        peers: AuthorizedPeers,
        timing: Timing,
    ) -> Computer {
        let mut state = State::new(TextClipboard {
            sink: Some(ClipboardEmulation::in_directory(clipboard.clone())),
            watch,
            occupied: Default::default(),
        });
        state.timing = timing;
        let (out, seen) = Output::captured();
        let limits = IdleLimits::default();
        let (ctx, events, addr) = node_with_text(&cert, peers, limits, out, state).await;
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .unwrap();
        Computer {
            cert,
            transfer: transfer_with(ctx.clone(), events, Some(runtime)),
            ctx,
            addr,
            seen,
            clipboard,
            monitor,
        }
    }

    /// `peers` can fetch text from it, but no files.
    async fn computer(cert: Certificate, peers: &[&Certificate]) -> Computer {
        let peers: Vec<_> = peers.iter().map(|c| (*c, true, false)).collect();
        computer_with(cert, authorized_with(&peers), QUICK).await
    }

    /// One that notices what is copied, and starts with `before` on its
    /// clipboard.
    async fn monitored(cert: Certificate, peer: &Certificate, before: Option<&str>) -> Computer {
        monitored_with(cert, peer, before, QUICK).await
    }

    async fn monitored_with(
        cert: Certificate,
        peer: &Certificate,
        before: Option<&str>,
        timing: Timing,
    ) -> Computer {
        let dir = scratch("text");
        if let Some(before) = before {
            std::fs::write(dir.join("text"), before).unwrap();
        }
        let fingerprint = fp(&cert);
        let monitor = ClipboardMonitor::in_directory(dir.clone(), move |text| {
            !roamkey_proto::clipboard_text_fits(&fingerprint, text)
        });
        let watch = monitor.watch();
        let peers = authorized_with(&[(peer, true, false)]);
        computer_in(dir, watch, Some(monitor), cert, peers, timing).await
    }

    impl Computer {
        fn fp(&self) -> String {
            fp(&self.cert)
        }

        fn clipboard(&self) -> String {
            std::fs::read_to_string(self.clipboard.join("text")).unwrap()
        }

        fn notices(&self) -> Vec<String> {
            let seen = self.seen.lock().unwrap();
            assert_eq!(seen.texts.len(), seen.records.len());
            seen.texts.clone()
        }

        /// Fetch `offer` from `from`, which this computer dials.
        fn fetch(&mut self, offer: TextOffer, addr: SocketAddr, from: &Certificate) {
            let upstream = Upstream::Client {
                addr,
                fingerprint: fp(from),
            };
            self.fetch_from(offer, upstream, None);
        }

        fn fetch_from(&mut self, offer: TextOffer, upstream: Upstream, expected: Option<String>) {
            let source = TextSource { upstream, expected };
            let audience = Audience::Everyone(None);
            let transfer = &mut self.transfer;
            at_once(|| transfer.fetch_text(offer, source, "origin".into(), audience, "mac".into()));
        }

        async fn event(&mut self) -> TransferEvent {
            let event = tokio::time::timeout(Duration::from_secs(120), self.transfer.event());
            event.await.expect("an event")
        }

        /// The next first announcement.
        async fn announced(&mut self) -> TextAnnouncement {
            loop {
                match self.event().await {
                    TransferEvent::AnnounceText(a) if a.first => return a,
                    TransferEvent::AnnounceText(_) => {}
                    other => panic!("{other:?}"),
                }
            }
        }

        async fn copy(&mut self, text: String) -> TextOffer {
            let origin = self.fp();
            let transfer = &mut self.transfer;
            let outcome = at_once(|| transfer.offer_text(text, &origin));
            assert_eq!(outcome, CopiedText::Offered);
            let announcement = self.announced().await;
            assert_eq!(announcement.origin, origin);
            announcement.offer()
        }

        /// Hand the next pull of this computer to `dialer`, as its service does.
        async fn deliver_pull(&mut self, dialer: &Computer) {
            loop {
                if let TransferEvent::SendPull {
                    offer_id, token, ..
                } = self.event().await
                {
                    let clients = clients(&self.fp(), true);
                    let (addr, transfer) = (self.addr, &dialer.transfer);
                    assert!(transfer.answer_text_pull(&clients, 0, addr, offer_id, token));
                    return;
                }
            }
        }

        /// Copied here, but the service doesn't hear of it.
        fn copy_privately(&self, text: &str) {
            std::fs::write(self.clipboard.join("text"), text).unwrap();
        }

        /// The Universal Clipboard of macOS brings `text`.
        fn hand_over(&self, text: &str) {
            std::fs::write(self.clipboard.join("remote"), "").unwrap();
            self.copy_privately(text);
        }

        /// The text the monitor reports next.
        async fn reported(&mut self) -> String {
            let event = self.monitor.as_mut().unwrap().recv();
            let event = tokio::time::timeout(Duration::from_secs(20), event);
            copied_text(event.await.expect("a report"))
        }

        fn watch(&self) -> &ClipboardWatch {
            &self.ctx.text.clipboard.watch
        }

        /// Whether a fetch is running, including its last step.
        fn busy(&self) -> bool {
            self.ctx.text.fetching.try_lock().is_err()
        }

        /// Without connections, and not waiting for any.
        fn idle(&self) -> bool {
            self.ctx.streams.lock().unwrap().streams.is_empty()
                && self.ctx.pending_push.lock().unwrap().is_empty()
        }
    }

    /// The one client, number 0, of a computer that shares files with it, and
    /// text if `clipboard_send`.
    fn clients(fingerprint: &str, clipboard_send: bool) -> ClientManager {
        let clients = ClientManager::default();
        let handle = clients.add_client();
        assert_eq!(handle, 0);
        clients.set_file_send(handle, true);
        clients.set_clipboard_send(handle, clipboard_send);
        clients.set_peer_fingerprint(handle, Some(fingerprint.into()));
        clients
    }

    /// The service loop makes these calls, and also moves the pointer.
    fn at_once<T>(call: impl FnOnce() -> T) -> T {
        let start = Instant::now();
        let result = call();
        assert!(start.elapsed() < Duration::from_millis(200));
        result
    }

    async fn until(what: &str, mut done: impl FnMut() -> bool) {
        let start = Instant::now();
        while !done() {
            assert!(start.elapsed() < Duration::from_secs(60), "{what}");
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    }

    /// Long enough for anything that must not happen to have happened.
    async fn a_while() {
        tokio::time::sleep(Duration::from_millis(150)).await;
    }

    /// Text of exactly `bytes` with characters of one to four bytes.
    fn text_of(bytes: usize) -> String {
        let pattern = "Grüße, 漫键 🖱\r\n";
        let mut text = pattern.repeat(bytes / pattern.len());
        text.push_str(&"x".repeat(bytes - text.len()));
        text
    }

    fn offer_of(text: &[u8]) -> TextOffer {
        TextOffer {
            id: tls::random_u64(),
            bytes: text.len() as u64,
            sha256: Sha256::digest(text).into(),
            age_ms: 0,
        }
    }

    fn framed(text: &[u8]) -> Vec<u8> {
        [&[STATUS_OK][..], &(text.len() as u64).to_be_bytes(), text].concat()
    }

    /// A peer that answers fetches with bytes of our choice.
    struct Rogue {
        cert: Certificate,
        addr: SocketAddr,
        fetches: Arc<AtomicUsize>,
        gate: Arc<Semaphore>,
    }

    impl Rogue {
        fn fetches(&self) -> usize {
            self.fetches.load(Ordering::SeqCst)
        }
    }

    /// It sends `head`, then `tail` once the gate is open, and closes.
    async fn rogue(peer: &Certificate, head: Vec<u8>, tail: Vec<u8>) -> Rogue {
        let cert = cert();
        let config = tls::server_config(&cert, authorized_with(&[(peer, true, false)])).unwrap();
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let rogue = Rogue {
            cert,
            addr: listener.local_addr().unwrap(),
            fetches: Default::default(),
            gate: Arc::new(Semaphore::new(0)),
        };
        let (fetches, gate) = (rogue.fetches.clone(), rogue.gate.clone());
        let answer = move |tcp| {
            let acceptor = TlsAcceptor::from(config.clone());
            let (fetches, gate) = (fetches.clone(), gate.clone());
            let (head, tail) = (head.clone(), tail.clone());
            async move {
                let mut stream = acceptor.accept(tcp).await.unwrap();
                let mut request = [0u8; 17];
                stream.read_exact(&mut request).await.unwrap();
                assert_eq!(request[8], REQ_TEXT_FETCH_V1);
                fetches.fetch_add(1, Ordering::SeqCst);
                let _ = stream.write_all(&head).await;
                let _ = stream.flush().await;
                if !tail.is_empty() {
                    gate.acquire().await.unwrap().forget();
                    let _ = stream.write_all(&tail).await;
                }
                let _ = stream.shutdown().await;
            }
        };
        tokio::spawn(async move {
            loop {
                let (tcp, _) = listener.accept().await.unwrap();
                tokio::spawn(answer(tcp));
            }
        });
        rogue
    }

    /// One that stops in the middle of `text` until the gate is opened.
    async fn slow_rogue(peer: &Certificate, text: &[u8]) -> Rogue {
        let mut head = framed(text);
        let tail = head.split_off(head.len() / 2);
        rogue(peer, head, tail).await
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn exactly_100_mib_arrive_unchanged_in_both_directions() {
        let (a, b) = (cert(), cert());
        let mut dialed = computer(a.clone(), &[&b]).await;
        let mut dialer = computer(b.clone(), &[&a]).await;
        let text = text_of(MAX_TEXT_BYTES);
        let same = |got: &Computer, text: &str| {
            // Not `assert_eq!`, which would print all of it.
            let got = std::fs::read(got.clipboard.join("text")).unwrap();
            assert!(got == text.as_bytes(), "{} bytes", got.len());
        };

        let start = Instant::now();
        let offer = dialed.copy(text.clone()).await;
        assert_eq!(offer.bytes, 104_857_600);
        dialer.fetch(offer, dialed.addr, &a);
        let passed_on = dialer.announced().await;
        eprintln!("fetched after {:?}", start.elapsed());
        assert_eq!(passed_on.offer.id, offer.id);
        assert_eq!(passed_on.origin, "origin");
        same(&dialer, &text);

        // Copied on the computer that dials: it is asked to push. Another text,
        // because this one is already there.
        let text = text.replacen("Gr", "gr", 1);
        let start = Instant::now();
        let offer = dialer.copy(text.clone()).await;
        let upstream = Upstream::Incoming { addr: dialer.addr };
        dialed.fetch_from(offer, upstream, Some(fp(&b)));
        dialed.deliver_pull(&dialer).await;
        dialed.announced().await;
        eprintln!("pushed after {:?}", start.elapsed());
        same(&dialed, &text);
        assert!(dialer.notices().is_empty() && dialed.notices().is_empty());
        until("closed", || dialed.idle() && dialer.idle()).await;
    }

    #[tokio::test]
    async fn one_byte_more_goes_nowhere_and_leaves_nothing_to_fetch() {
        let (a, b) = (cert(), cert());
        let mut sender = computer(a.clone(), &[&b]).await;
        let mut receiver = computer(b, &[]).await;
        let earlier = sender.copy(text_of(5000)).await;
        let origin = sender.fp();
        let too_long = "x".repeat(MAX_TEXT_BYTES + 1);
        let outcome = sender.transfer.offer_text(too_long, &origin);
        assert_eq!(outcome, CopiedText::TooLong);
        assert!(!sender.transfer.knows_text(earlier.id));
        sender.transfer.notify_text_too_long(MAX_TEXT_BYTES * 2);
        let notices = sender.notices();
        assert!(notices.len() == 1 && notices[0].contains("200.0 MB"));
        assert!(notices[0].contains("100.0 MB"));
        sender.transfer.notify_text_too_long(MAX_TEXT_BYTES + 1);
        assert!(sender.notices()[1].contains("(100.1 MB, the limit is 100.0 MB)"));

        // Announced all the same: not even asked for.
        let too_long = TextOffer {
            bytes: MAX_TEXT_BYTES as u64 + 1,
            ..earlier
        };
        let generation = receiver.ctx.text.generation();
        receiver.fetch(too_long, sender.addr, &a);
        assert_eq!(receiver.ctx.text.generation(), generation);
        // What is no longer offered is no failure: something newer is coming.
        receiver.fetch(earlier, sender.addr, &a);
        until("tried", || receiver.idle() && !receiver.busy()).await;
        a_while().await;
        assert!(receiver.notices().is_empty());
        assert_eq!(receiver.clipboard(), "before");
    }

    /// right -> hub -> mini: the hub dials both.
    #[tokio::test]
    async fn text_is_passed_on_through_the_hub() {
        let (r, h, m) = (cert(), cert(), cert());
        let mut right = computer(r.clone(), &[&h]).await;
        let mut hub = computer(h.clone(), &[]).await;
        let mut mini = computer(m, &[&h]).await;
        let text = text_of(700_000);
        let offer = right.copy(text.clone()).await;
        hub.fetch(offer, right.addr, &r);
        let passed_on = hub.announced().await;
        assert_eq!(
            (passed_on.offer.id, &*passed_on.origin),
            (offer.id, "origin")
        );

        let upstream = Upstream::Incoming { addr: hub.addr };
        mini.fetch_from(offer, upstream, Some(fp(&h)));
        mini.deliver_pull(&hub).await;
        mini.announced().await;
        for computer in [&hub, &mini] {
            assert!(computer.clipboard() == text);
            assert!(computer.transfer.knows_text(offer.id));
            assert!(computer.notices().is_empty(), "too quick to mention");
        }
    }

    #[tokio::test]
    async fn text_follows_the_clipboard_switch_and_needs_authorization() {
        let (a, b, stranger) = (cert(), cert(), cert());
        let peers = authorized_with(&[(&b, false, true)]);
        let mut sender = computer_with(a.clone(), peers.clone(), QUICK).await;
        let mut receiver = computer(b.clone(), &[]).await;
        let text = text_of(5000);
        let offer = sender.copy(text.clone()).await;
        // Files on, clipboard off.
        receiver.fetch(offer, sender.addr, &a);
        until("refused", || !receiver.notices().is_empty()).await;
        let expected = "The long text copied on \u{201c}mac\u{201d} didn't arrive. Copy it again.";
        assert_eq!(receiver.notices(), [expected]);
        assert_eq!(receiver.clipboard(), "before");

        // The other way round.
        let source = TextSource {
            upstream: Upstream::Client {
                addr: sender.addr,
                fingerprint: fp(&a),
            },
            expected: None,
        };
        let peer = |clipboard_send| roamkey_ipc::IncomingPeerConfig {
            clipboard_send,
            ..Default::default()
        };
        peers.write().unwrap().insert(fp(&b), peer(true));
        let got = fetch_once(&receiver.ctx, &source, offer).await;
        assert!(got.unwrap() == text);
        let unknown = TextOffer { id: 1, ..offer };
        let error = fetch_once(&receiver.ctx, &source, unknown).await;
        assert_eq!(error.unwrap_err().kind(), io::ErrorKind::NotFound);
        // Not even whether it exists.
        peers.write().unwrap().insert(fp(&b), peer(false));
        let error = fetch_once(&receiver.ctx, &source, unknown).await;
        assert_eq!(error.unwrap_err().kind(), io::ErrorKind::PermissionDenied);

        let stranger = computer(stranger, &[]).await;
        assert!(fetch_once(&stranger.ctx, &source, offer).await.is_err());
        // Were the entry removed after the handshake, the answer is no.
        peers.write().unwrap().clear();
        let mut out = Vec::new();
        serve(&sender.ctx, &fp(&b), offer.id, &mut out)
            .await
            .unwrap();
        assert_eq!(out, [STATUS_DENIED]);
    }

    #[tokio::test]
    async fn what_does_not_match_the_announcement_never_reaches_the_clipboard() {
        let me = cert();
        let text = text_of(200_000);
        let good = framed(text.as_bytes());
        let mut damaged = good.clone();
        *damaged.last_mut().unwrap() ^= 1;
        let binary = [&[b'x'; 5000][..], &[0xff]].concat();
        let offer = offer_of(text.as_bytes());
        for (what, offer, answer, fetches) in [
            ("shorter", offer, framed(&text.as_bytes()[1..]), 1),
            ("longer", offer, framed(format!("{text}x").as_bytes()), 1),
            ("damaged", offer, damaged, 1),
            ("not text", offer_of(&binary), framed(&binary), 1),
            // A lost connection is tried once more.
            ("cut off", offer, good[..good.len() / 2].to_vec(), 2),
            ("closed", offer, Vec::new(), 2),
        ] {
            let mut receiver = computer(me.clone(), &[]).await;
            let rogue = rogue(&me, answer, Vec::new()).await;
            receiver.fetch(offer, rogue.addr, &rogue.cert);
            until(what, || !receiver.notices().is_empty()).await;
            a_while().await;
            assert_eq!(receiver.notices().len(), 1, "{what}");
            assert_eq!(rogue.fetches(), fetches, "{what}");
            assert_eq!(receiver.clipboard(), "before", "{what}");
            assert!(!receiver.transfer.knows_text(offer.id), "{what}");
        }
    }

    #[tokio::test]
    async fn a_later_copy_cancels_the_fetch() {
        let me = cert();
        let mut receiver = computer(me.clone(), &[]).await;
        let text = text_of(5000);
        let rogue = slow_rogue(&me, text.as_bytes()).await;
        // Copied here, and received in a frame.
        for change in [None, Some("newer")] {
            receiver.fetch(offer_of(text.as_bytes()), rogue.addr, &rogue.cert);
            until("fetching", || !receiver.idle()).await;
            match change {
                None => _ = receiver.transfer.local_copy(),
                Some(text) => receiver.transfer.apply_text(text.into(), "test".into()),
            }
            until("closed", || receiver.idle() && !receiver.busy()).await;
        }
        until("written", || receiver.clipboard() == "newer").await;

        // While waiting for a push.
        let upstream = Upstream::Incoming { addr: rogue.addr };
        receiver.fetch_from(offer_of(b"text"), upstream, None);
        until("waiting", || !receiver.idle()).await;
        receiver.transfer.local_copy();
        until("given up", || receiver.idle()).await;

        rogue.gate.add_permits(10);
        a_while().await;
        assert_eq!(receiver.clipboard(), "newer");
        assert!(receiver.notices().is_empty());
    }

    #[tokio::test]
    async fn a_copy_that_was_not_reported_is_not_overwritten() {
        let me = cert();
        let mut receiver = computer(me.clone(), &[]).await;
        let text = text_of(5000);
        let rogue = slow_rogue(&me, text.as_bytes()).await;
        let offer = offer_of(text.as_bytes());
        receiver.fetch(offer, rogue.addr, &rogue.cert);
        until("fetching", || rogue.fetches() == 1).await;
        // In a private app, or just now.
        receiver.copy_privately("private");
        rogue.gate.add_permits(1);
        until("ended", || receiver.idle() && !receiver.busy()).await;
        a_while().await;
        assert_eq!(receiver.clipboard(), "private");
        assert!(!receiver.transfer.knows_text(offer.id), "not passed on");
        assert!(receiver.notices().is_empty());
    }

    /// The hub needed some time to fetch the text and pass it on.
    #[tokio::test]
    async fn a_private_copy_made_before_the_announcement_came_is_not_overwritten() {
        let me = cert();
        let text = text_of(5000);
        let rogue = rogue(&me, framed(text.as_bytes()), Vec::new()).await;
        // Whether or not the monitor has looked yet.
        for looked in [true, false] {
            let mut receiver = computer(me.clone(), &[]).await;
            let own = receiver.copy(text_of(6000)).await;
            receiver.watch().look();
            receiver.copy_privately("private");
            if looked {
                receiver.watch().look();
            }
            let offer = TextOffer {
                age_ms: 3000,
                ..offer_of(text.as_bytes())
            };
            receiver.fetch(offer, rogue.addr, &rogue.cert);
            a_while().await;
            assert_eq!(receiver.clipboard(), "private");
            assert_eq!(rogue.fetches(), 0);
            assert!(!receiver.transfer.knows_text(offer.id), "not passed on");
            // Older than what was copied here, so it takes nothing away.
            assert_eq!(receiver.transfer.knows_text(own.id), looked);

            // Copied after that.
            receiver.fetch(offer_of(text.as_bytes()), rogue.addr, &rogue.cert);
            receiver.announced().await;
            assert_eq!(receiver.clipboard(), text);
            rogue.fetches.store(0, Ordering::SeqCst);
        }
    }

    /// Macs with the same Apple account share their clipboards already.
    #[tokio::test]
    async fn the_universal_clipboard_does_not_keep_long_text_away() {
        let me = cert();
        let text = text_of(5000);
        let offer = TextOffer {
            age_ms: 3000,
            ..offer_of(text.as_bytes())
        };
        // It may arrive before the announcement or after it.
        let mut receiver = computer(me.clone(), &[]).await;
        let rogue = slow_rogue(&me, text.as_bytes()).await;
        receiver.hand_over("the start of the text");
        receiver.watch().look();
        receiver.fetch(offer, rogue.addr, &rogue.cert);
        until("fetching", || rogue.fetches() == 1).await;
        receiver.hand_over(&text);
        rogue.gate.add_permits(1);
        receiver.announced().await;
        assert_eq!(receiver.watch().changed_at(), None);
        assert_eq!(receiver.clipboard(), text);
        assert!(receiver.transfer.knows_text(offer.id));

        // A copy that is made here still does.
        let other = text_of(6000);
        let rogue = slow_rogue(&me, other.as_bytes()).await;
        receiver.fetch(offer_of(other.as_bytes()), rogue.addr, &rogue.cert);
        until("fetching", || rogue.fetches() == 1).await;
        receiver.hand_over("from the phone");
        receiver.watch().look();
        std::fs::remove_file(receiver.clipboard.join("remote")).unwrap();
        receiver.copy_privately("private");
        rogue.gate.add_permits(1);
        until("ended", || receiver.idle() && !receiver.busy()).await;
        a_while().await;
        assert_eq!(receiver.clipboard(), "private");
        assert!(receiver.notices().is_empty(), "not a failure");
    }

    /// Where the system can't tell whether the text is still there.
    #[tokio::test]
    async fn text_is_written_again_without_a_change_marker() {
        let me = cert();
        let mut receiver = computer(me.clone(), &[]).await;
        let text = text_of(5000);
        let rogue = rogue(&me, framed(text.as_bytes()), Vec::new()).await;
        receiver.fetch(offer_of(text.as_bytes()), rogue.addr, &rogue.cert);
        receiver.announced().await;
        let unknown = Some(ChangeMarker::default());
        let current = |inner: &mut Inner| inner.current.as_mut().unwrap().marker = unknown;
        current(&mut receiver.ctx.text.inner.lock().unwrap());
        // Neither reported nor noticed.
        let written = receiver.watch().look();
        receiver.fetch(offer_of(text.as_bytes()), rogue.addr, &rogue.cert);
        receiver.announced().await;
        assert_ne!(receiver.watch().look(), written);
        assert_eq!(rogue.fetches(), 1, "but not fetched again");
    }

    #[tokio::test]
    async fn text_from_before_the_start_goes_only_where_the_pointer_goes() {
        let (s, r) = (cert(), cert());
        let text = text_of(5000);
        let origin = fp(&s);
        let mut sender = monitored(s.clone(), &r, Some(&text)).await;
        let copied = sender.reported().await;
        let outcome = sender.transfer.offer_text(copied, &origin);
        assert_eq!(outcome, CopiedText::Offered);
        let announcement = sender.announced().await;
        assert!(matches!(announcement.audience, Audience::Later));
        a_while().await;
        let more = tokio::time::timeout(Duration::from_millis(50), sender.transfer.event());
        assert!(more.await.is_err(), "only once");

        // The pointer enters a computer.
        let id = announcement.offer.id;
        let transfer = &mut sender.transfer;
        transfer.announce_text_to(0, id, origin.clone());
        let announcement = sender.announced().await;
        assert!(matches!(announcement.audience, Audience::Client(0)));
        let offer = announcement.offer();
        assert_eq!(offer.age_ms, u32::MAX);
        let mut fresh = computer(r.clone(), &[]).await;
        fresh.fetch(offer, sender.addr, &s);
        assert_eq!(fresh.announced().await.offer().age_ms, u32::MAX);
        assert_eq!(fresh.clipboard(), text);
        // Something came there since: copied, or from another computer.
        for received in [false, true] {
            let mut busy = computer(r.clone(), &[]).await;
            if received {
                busy.transfer.apply_text("newer".into(), "test".into());
                until("written", || busy.clipboard() == "newer").await;
            } else {
                busy.copy_privately("newer");
                busy.watch().look();
            }
            busy.fetch(offer, sender.addr, &s);
            a_while().await;
            assert_eq!(busy.clipboard(), "newer");
            assert!(!busy.transfer.knows_text(offer.id));
        }

        // What is copied later is announced as usual.
        sender.copy_privately(&text);
        let copied = sender.reported().await;
        sender.transfer.offer_text(copied, &origin);
        let announcement = sender.announced().await;
        assert!(matches!(announcement.audience, Audience::Everyone(None)));
        assert!(announcement.offer().age_ms < 60_000);
    }

    /// Reading it took so long that a peer was faster.
    #[tokio::test]
    async fn text_from_before_the_start_does_not_stop_a_fetch() {
        let (me, peer) = (cert(), cert());
        let mut receiver = monitored(me.clone(), &peer, Some(&text_of(6000))).await;
        let text = text_of(5000);
        let rogue = slow_rogue(&me, text.as_bytes()).await;
        receiver.fetch(offer_of(text.as_bytes()), rogue.addr, &rogue.cert);
        until("fetching", || rogue.fetches() == 1).await;
        let copied = receiver.reported().await;
        let origin = receiver.fp();
        let outcome = receiver.transfer.offer_text(copied, &origin);
        assert_eq!(outcome, CopiedText::Outdated);
        rogue.gate.add_permits(1);
        receiver.announced().await;
        assert_eq!(receiver.clipboard(), text);
    }

    #[tokio::test]
    async fn only_the_current_text_is_kept_and_only_once() {
        let (a, b) = (cert(), cert());
        // It is still being announced when these are asked for.
        let timing = Timing {
            announce_after: [Duration::ZERO, Duration::from_secs(600), Duration::ZERO],
            ..QUICK
        };
        let mut sender = monitored_with(a.clone(), &b, None, timing).await;
        let mut receiver = monitored_with(b, &a, None, timing).await;
        let current = |computer: &Computer| {
            let inner = computer.ctx.text.inner.lock().unwrap();
            Arc::downgrade(&inner.current.as_ref().unwrap().text)
        };
        let mut earlier = Vec::new();
        for n in 1..=3 {
            let text = text_of(300_000 + n);
            let origin = sender.fp();
            sender.copy_privately(&text);
            let copied = sender.reported().await;
            sender.transfer.offer_text(copied, &origin);
            let offer = sender.announced().await.offer();
            receiver.fetch(offer, sender.addr, &a);
            receiver.announced().await;
            let texts = [current(&sender), current(&receiver)];
            let single = || texts.iter().all(|text| text.strong_count() == 1);
            until("kept once", single).await;
            let gone = || {
                earlier
                    .iter()
                    .all(|t: &std::sync::Weak<_>| t.strong_count() == 0)
            };
            until("freed", gone).await;
            earlier.extend(texts);
            // The same text again changes nothing about that.
            let again = TextOffer {
                id: n as u64,
                ..offer
            };
            receiver.fetch(again, sender.addr, &a);
            receiver.announced().await;
            until("kept once", || {
                earlier.iter().rev().take(2).all(|t| t.strong_count() == 1)
            })
            .await;
        }
        sender.transfer.local_copy();
        receiver.transfer.apply_text("short".into(), "test".into());
        let gone = || earlier.iter().all(|t| t.strong_count() == 0);
        until("freed", gone).await;
    }

    #[tokio::test]
    async fn what_this_program_wrote_does_not_count_as_a_later_copy() {
        let me = cert();
        let mut receiver = computer(me.clone(), &[]).await;
        let text = text_of(5000);
        let rogue = rogue(&me, framed(text.as_bytes()), Vec::new()).await;
        receiver
            .transfer
            .apply_text("short".into(), "test".to_owned());
        until("written", || receiver.clipboard() == "short").await;
        let offer = TextOffer {
            age_ms: 3000,
            ..offer_of(text.as_bytes())
        };
        receiver.fetch(offer, rogue.addr, &rogue.cert);
        receiver.announced().await;
        assert_eq!(receiver.clipboard(), text);
        assert_eq!(receiver.watch().changed_at(), None);
    }

    #[tokio::test]
    async fn the_age_of_a_text_includes_the_time_spent_on_the_way() {
        let me = cert();
        let mut hub = computer(me.clone(), &[]).await;
        let text = text_of(5000);
        let rogue = slow_rogue(&me, text.as_bytes()).await;
        let offer = TextOffer {
            age_ms: 1000,
            ..offer_of(text.as_bytes())
        };
        hub.fetch(offer, rogue.addr, &rogue.cert);
        a_while().await;
        rogue.gate.add_permits(1);
        let announcement = hub.announced().await;
        let age = announcement.offer().age_ms;
        assert!((1150..10_000).contains(&age), "{age}");
        a_while().await;
        assert!(announcement.offer().age_ms >= age + 150);

        let old = TextOffer {
            age_ms: u32::MAX,
            ..offer_of(b"x")
        };
        let copied = Copied::before(&old);
        assert!(copied.age() >= Duration::from_millis(u32::MAX.into()));
        let announcement = TextAnnouncement {
            offer: old,
            copied,
            ..announcement
        };
        assert_eq!(announcement.offer().age_ms, u32::MAX);
    }

    #[tokio::test]
    async fn an_outdated_text_is_declined_at_once_when_pushing() {
        let (d, u) = (cert(), cert());
        let mut dialer = computer(d.clone(), &[]).await;
        let mut receiver = computer(u, &[&d]).await;
        let offer = dialer.copy(text_of(5000)).await;
        let start = Instant::now();
        let upstream = Upstream::Incoming { addr: dialer.addr };
        receiver.fetch_from(offer, upstream, Some(fp(&d)));
        dialer.transfer.local_copy();
        receiver.deliver_pull(&dialer).await;
        until("answered", || receiver.idle() && !receiver.busy()).await;
        assert!(start.elapsed() < Duration::from_secs(3), "not timed out");
        a_while().await;
        assert!(receiver.notices().is_empty());
        assert_eq!(receiver.clipboard(), "before");
        // Neither asked for again.
        let more = tokio::time::timeout(Duration::from_millis(50), receiver.transfer.event());
        assert!(more.await.is_err());
        // Files are not its business.
        let clients = clients(&receiver.fp(), true);
        let transfer = &dialer.transfer;
        assert!(!transfer.answer_text_pull(&clients, 0, receiver.addr, 1, 1));
    }

    #[tokio::test]
    async fn pushing_follows_the_clipboard_switch() {
        let (d, u) = (cert(), cert());
        let mut dialer = computer(d.clone(), &[]).await;
        let mut receiver = computer(u, &[&d]).await;
        let text = text_of(5000);
        let current = dialer.copy(text.clone()).await;
        let upstream = Upstream::Incoming { addr: dialer.addr };
        receiver.fetch_from(current, upstream, Some(fp(&d)));
        let TransferEvent::SendPull { token, .. } = receiver.event().await else {
            panic!("no pull")
        };
        let answer = |id, clipboard_send| {
            let clients = clients(&receiver.fp(), clipboard_send);
            let transfer = &dialer.transfer;
            // Handled, even if refused: it must not count as a file.
            assert!(transfer.answer_text_pull(&clients, 0, receiver.addr, id, token));
        };
        // Files on, clipboard off.
        answer(current.id, false);
        a_while().await;
        assert!(receiver.busy() && !receiver.idle(), "still waiting");
        assert_eq!(receiver.clipboard(), "before");
        answer(current.id, true);
        receiver.announced().await;
        assert_eq!(receiver.clipboard(), text);

        // An outdated one isn't answered either.
        let next = dialer.copy(text_of(6000)).await;
        dialer.transfer.local_copy();
        let upstream = Upstream::Incoming { addr: dialer.addr };
        receiver.fetch_from(next, upstream, Some(fp(&d)));
        let token = loop {
            if let TransferEvent::SendPull { token, .. } = receiver.event().await {
                break token;
            }
        };
        let answer = |clipboard_send| {
            let clients = clients(&receiver.fp(), clipboard_send);
            let transfer = &dialer.transfer;
            assert!(transfer.answer_text_pull(&clients, 0, receiver.addr, next.id, token));
        };
        answer(false);
        a_while().await;
        assert!(receiver.busy(), "still waiting");
        answer(true);
        until("answered", || !receiver.busy()).await;
    }

    #[tokio::test]
    async fn an_occupied_clipboard_is_waited_for_unless_something_newer_comes() {
        let mut receiver = computer(cert(), &[]).await;
        let occupied = |receiver: &Computer, yes| {
            let clipboard = &receiver.ctx.text.clipboard;
            clipboard.occupied.store(yes, Ordering::SeqCst);
        };
        occupied(&receiver, true);
        receiver.transfer.apply_text("first".into(), "test".into());
        a_while().await;
        assert_eq!(receiver.clipboard(), "before");
        occupied(&receiver, false);
        until("written", || receiver.clipboard() == "first").await;

        occupied(&receiver, true);
        receiver.transfer.apply_text("second".into(), "test".into());
        a_while().await;
        receiver.transfer.apply_text("third".into(), "test".into());
        occupied(&receiver, false);
        until("written", || receiver.clipboard() == "third").await;
        a_while().await;
        assert_eq!(receiver.clipboard(), "third");

        // Not forever. While it lasts, others get their turn.
        occupied(&receiver, true);
        let clipboard = &receiver.ctx.text.clipboard;
        let start = Instant::now();
        std::thread::scope(|scope| {
            let write = scope.spawn(|| clipboard.write("fourth", ReadBack::Yes, || true));
            std::thread::sleep(Duration::from_millis(120));
            at_once(|| clipboard.locked(|_| ()));
            let result = write.join().unwrap();
            assert!(matches!(result, Err(ClipboardError::Occupied)));
        });
        assert!(start.elapsed() >= PATIENCE);
        assert!(start.elapsed() < PATIENCE * 5);
        // Given up as soon as it is outdated.
        let start = Instant::now();
        let wanted = || start.elapsed() < Duration::from_millis(100);
        let result = clipboard.write("fourth", ReadBack::Yes, wanted);
        assert_eq!(result.unwrap(), Written::Superseded);
        assert!(start.elapsed() < PATIENCE);
    }

    /// `computer` rewrites its clipboard once whenever it was changed.
    fn clipboard_manager(
        clipboard: PathBuf,
        rewrites: Arc<AtomicUsize>,
    ) -> impl std::future::Future<Output = ()> {
        let file = clipboard.join("text");
        let changed = |file: &PathBuf| std::fs::metadata(file).and_then(|m| m.modified()).ok();
        // Now, not when the task gets to run: something may be copied before.
        let mut known = changed(&file);
        async move {
            loop {
                tokio::time::sleep(Duration::from_millis(20)).await;
                if changed(&file) == known {
                    continue;
                }
                // Until the text is complete.
                tokio::time::sleep(Duration::from_millis(20)).await;
                let text = std::fs::read(&file).unwrap();
                std::fs::write(clipboard.join("managed"), text).unwrap();
                std::fs::rename(clipboard.join("managed"), &file).unwrap();
                known = changed(&file);
                rewrites.fetch_add(1, Ordering::SeqCst);
            }
        }
    }

    fn copied_text(event: Option<input_capture::CaptureEvent>) -> String {
        match event {
            Some(input_capture::CaptureEvent::Input(input_event::Event::Clipboard(
                input_event::ClipboardEvent::Text(text),
            ))) => text,
            other => panic!("{other:?}"),
        }
    }

    /// What the services of two computers do, until nothing happened for a
    /// while. Returns how many texts were announced by each.
    async fn run_until_quiet(a: &mut Computer, b: &mut Computer) -> [usize; 2] {
        let mut announced = [0, 0];
        let quiet = Duration::from_millis(2500);
        let start = Instant::now();
        loop {
            assert!(start.elapsed() < Duration::from_secs(60), "{announced:?}");
            let (monitor_a, monitor_b) = (&mut a.monitor, &mut b.monitor);
            let (from, event) = tokio::select! {
                event = monitor_a.as_mut().unwrap().recv() => {
                    a.transfer.offer_text(copied_text(event), &fp(&a.cert));
                    continue;
                }
                event = monitor_b.as_mut().unwrap().recv() => {
                    b.transfer.offer_text(copied_text(event), &fp(&b.cert));
                    continue;
                }
                event = a.transfer.event() => (0, event),
                event = b.transfer.event() => (1, event),
                () = tokio::time::sleep(quiet) => return announced,
            };
            let TransferEvent::AnnounceText(announcement) = event else {
                panic!("{event:?}")
            };
            // What came from the other one is not announced to it again.
            if announcement.origin == [a.fp(), b.fp()][from] {
                announced[from] += usize::from(announcement.first);
                let (from, to) = match from {
                    0 => (&*a, &mut *b),
                    _ => (&*b, &mut *a),
                };
                let upstream = Upstream::Client {
                    addr: from.addr,
                    fingerprint: from.fp(),
                };
                let source = TextSource {
                    upstream,
                    expected: None,
                };
                let audience = Audience::Everyone(None);
                to.transfer.fetch_text(
                    announcement.offer(),
                    source,
                    from.fp(),
                    audience,
                    String::new(),
                );
            }
        }
    }

    #[tokio::test]
    async fn the_same_text_is_fetched_once() {
        let me = cert();
        let mut receiver = computer(me.clone(), &[]).await;
        let text = text_of(5000);
        let rogue = rogue(&me, framed(text.as_bytes()), Vec::new()).await;
        let offer = offer_of(text.as_bytes());
        for _ in 0..3 {
            receiver.fetch(offer, rogue.addr, &rogue.cert);
        }
        assert_eq!(receiver.announced().await.offer.id, offer.id);
        // Copied again there: other computers have to hear of it.
        let again = offer_of(text.as_bytes());
        let written = receiver.watch().look();
        receiver.fetch(again, rogue.addr, &rogue.cert);
        assert_eq!(receiver.announced().await.offer.id, again.id);
        assert_eq!(receiver.watch().look(), written, "it was there already");
        assert!(receiver.transfer.knows_text(again.id));
        assert!(!receiver.transfer.knows_text(offer.id));
        assert_eq!(rogue.fetches(), 1);
        assert_eq!(receiver.clipboard(), text);
        // Not there anymore, but still known.
        receiver.copy_privately("other");
        receiver.watch().look();
        let third = offer_of(text.as_bytes());
        receiver.fetch(third, rogue.addr, &rogue.cert);
        assert_eq!(receiver.announced().await.offer.id, third.id);
        assert_eq!(rogue.fetches(), 1);
        assert_eq!(receiver.clipboard(), text);
    }

    /// Both have a clipboard manager that rewrites whatever is copied. Text
    /// that was copied again is announced again, but that has to end.
    #[tokio::test(flavor = "multi_thread")]
    async fn clipboard_managers_do_not_send_text_back_and_forth() {
        for managed in [false, true] {
            let (c, d) = (cert(), cert());
            let mut a = monitored(c.clone(), &d, None).await;
            let mut b = monitored(d, &c, None).await;
            let rewrites = [(); 2].map(|()| Arc::new(AtomicUsize::new(0)));
            let managers = [&a, &b].into_iter().zip(&rewrites).map(|(computer, n)| {
                let manager = clipboard_manager(computer.clipboard.clone(), n.clone());
                managed.then(|| tokio::spawn(manager))
            });
            let managers: Vec<_> = managers.flatten().collect();
            let text = text_of(5000);
            a.copy_privately(&text);
            let announced = run_until_quiet(&mut a, &mut b).await;
            managers.iter().for_each(|manager| manager.abort());
            assert_eq!(b.clipboard(), text);
            let rewrites = rewrites.map(|n| n.load(Ordering::SeqCst));
            if managed {
                assert!(rewrites.iter().all(|n| (1..=5).contains(n)), "{rewrites:?}");
                assert!(
                    announced.iter().all(|n| (1..=5).contains(n)),
                    "{announced:?}"
                );
            } else {
                // Not taken for a copy where it was received.
                assert_eq!(announced, [1, 0]);
            }

            // The user is told to copy it again if it did not arrive.
            if !managed {
                tokio::time::sleep(Duration::from_millis(250)).await;
                a.copy_privately(&text);
                assert_eq!(run_until_quiet(&mut a, &mut b).await, [1, 0]);
            }
        }
    }

    #[tokio::test]
    async fn losing_access_ends_a_transfer_on_both_sides() {
        let me = cert();
        let text = text_of(5000);
        let mut receiver = computer(me.clone(), &[]).await;
        let rogue = slow_rogue(&me, text.as_bytes()).await;
        receiver.fetch(offer_of(text.as_bytes()), rogue.addr, &rogue.cert);
        until("fetching", || rogue.fetches() == 1).await;
        assert_eq!(receiver.transfer.abort_peer(&fp(&rogue.cert)), 1);
        until("told", || !receiver.notices().is_empty()).await;
        a_while().await;
        assert_eq!(rogue.fetches(), 1, "not tried again");
        assert_eq!(receiver.clipboard(), "before");

        let other = cert();
        let mut sender = computer(other.clone(), &[&me]).await;
        // More than the buffers in between hold.
        let offer = sender.copy(text_of(30_000_000)).await;
        let mut stream = dial(&receiver.ctx, sender.addr, fp(&other)).await.unwrap();
        write_request(&mut stream, REQ_TEXT_FETCH_V1, offer.id)
            .await
            .unwrap();
        check_status(&mut stream).await.unwrap();
        assert_eq!(sender.transfer.abort_peer(&fp(&me)), 1);
        assert!(read_body(stream, offer).await.is_err());
    }

    #[tokio::test]
    async fn the_user_hears_of_a_fetch_that_takes_long() {
        let me = cert();
        let timing = Timing {
            notice_after: Duration::from_millis(60),
            ..QUICK
        };
        let mut receiver = computer_with(me.clone(), authorized_with(&[]), timing).await;
        let text = text_of(2 * 1024 * 1024);
        let rogue = slow_rogue(&me, text.as_bytes()).await;
        receiver.fetch(offer_of(text.as_bytes()), rogue.addr, &rogue.cert);
        until("mentioned", || !receiver.notices().is_empty()).await;
        let receiving = "Receiving long text from \u{201c}mac\u{201d} (2.0 MB)\u{2026}";
        assert_eq!(receiver.notices(), [receiving]);
        rogue.gate.add_permits(1);
        receiver.announced().await;
        let ready = "The long text has arrived. You can paste it now.";
        assert_eq!(receiver.notices(), [receiving, ready]);
        assert_eq!(receiver.clipboard(), text);
    }

    #[tokio::test]
    async fn only_the_computer_that_was_asked_can_push() {
        let (h, m, other) = (cert(), cert(), cert());
        let mut hub = computer(h.clone(), &[]).await;
        let mut mini = computer(m.clone(), &[&h, &other]).await;
        let intruder = computer(other, &[]).await;
        let text = text_of(5000);
        let offer = hub.copy(text.clone()).await;
        let upstream = Upstream::Incoming { addr: hub.addr };
        mini.fetch_from(offer, upstream, Some(fp(&h)));
        let TransferEvent::SendPull { token, .. } = mini.event().await else {
            panic!("no pull")
        };
        let refused = push(&intruder.ctx, mini.addr, fp(&m), token, Some("x")).await;
        assert_eq!(refused.unwrap_err().kind(), io::ErrorKind::NotFound);
        hub.transfer
            .push_text(0, mini.addr, fp(&m), offer.id, token);
        mini.announced().await;
        assert_eq!(mini.clipboard(), text);
    }

    #[tokio::test]
    async fn of_two_writes_the_later_one_stays() {
        let mut receiver = computer(cert(), &[]).await;
        let sink = receiver.ctx.text.clipboard.sink.clone().unwrap();
        // Both wait for the clipboard, in whatever order.
        sink.locked(|_| {
            receiver.transfer.apply_text("first".into(), "test".into());
            receiver.transfer.apply_text("second".into(), "test".into());
            std::thread::sleep(Duration::from_millis(50));
        });
        until("written", || receiver.clipboard() == "second").await;
        a_while().await;
        assert_eq!(receiver.clipboard(), "second");
    }

    #[tokio::test]
    async fn downloaded_files_do_not_replace_what_came_later() {
        let mut receiver = computer(cert(), &[]).await;
        let dir = receiver.clipboard.clone();
        receiver.transfer.clipboard = ClipboardTarget::Fake(dir.clone());
        let sink = receiver.ctx.text.clipboard.sink.clone().unwrap();
        let files = |receiver: &Computer| StagedFiles {
            paths: vec!["/cache/a.txt".into()],
            paste: true,
            notices: receiver.ctx.notices("mac".into()),
        };
        // Both wait for the clipboard, in whatever order.
        sink.locked(|_| {
            receiver.transfer.publish(files(&receiver));
            receiver.transfer.apply_text("newer".into(), "test".into());
            std::thread::sleep(Duration::from_millis(50));
            assert!(!dir.join("files").exists(), "not its turn");
        });
        until("written", || receiver.clipboard() == "newer").await;
        a_while().await;
        assert!(!dir.join("files").exists());
        // Or the older text would be pasted.
        assert!(receiver.seen.lock().unwrap().records.is_empty());

        receiver.transfer.publish(files(&receiver));
        until("written", || dir.join("files").exists()).await;
        until("pasted", || {
            receiver.seen.lock().unwrap().records == [TestRecord::PasteReplayed]
        })
        .await;
        receiver.watch().look();
        assert_eq!(receiver.watch().changed_at(), None, "not a copy");
    }

    #[tokio::test]
    async fn announcements_are_repeated_until_the_clipboard_changes() {
        let mut sender = computer(cert(), &[]).await;
        let origin = sender.fp();
        let firsts =
            |events: &[TextAnnouncement]| events.iter().map(|a| a.first).collect::<Vec<_>>();
        let mut events = Vec::new();
        sender.transfer.offer_text(text_of(5000), &origin);
        while events.len() < 3 {
            let TransferEvent::AnnounceText(a) = sender.event().await else {
                panic!("something else")
            };
            assert!(sender.transfer.is_current_text(&a));
            events.push(a);
        }
        assert_eq!(firsts(&events), [true, false, false]);

        let last = sender.copy(text_of(6000)).await;
        sender.transfer.local_copy();
        assert!(!sender.transfer.is_current_text(&events[0]));
        assert!(!sender.transfer.knows_text(last.id));
        a_while().await;
        let more = sender.transfer.event();
        let more = tokio::time::timeout(Duration::from_millis(50), more).await;
        assert!(more.is_err(), "{more:?}");
    }

    #[test]
    fn notices_name_the_computer_in_every_language() {
        for lang in Language::ALL {
            for (peer, count) in [("mac", 3), ("", 0)] {
                let (notices, seen) = Notices::captured(peer);
                seen.lock().unwrap().lang = Some(lang);
                notices.text_peer_outdated();
                notices.text_failed();
                notices.text_receiving(3 << 20);
                notices.text_ready();
                notices.text_too_long(MAX_TEXT_BYTES + (50 << 20));
                let seen = seen.lock().unwrap();
                let texts = &seen.texts;
                assert_eq!(texts.iter().filter(|t| t.contains("mac")).count(), count);
                assert!(texts[2].contains("3.0 MB"), "{lang:?}");
                assert!(texts[4].contains("150.0 MB") && texts[4].contains("100.0 MB"));
                for text in texts {
                    assert!(
                        !text.contains(['{', '}']) && !text.contains("notify-"),
                        "{text}"
                    );
                }
            }
        }
    }
}
