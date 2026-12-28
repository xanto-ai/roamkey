//! Lazy clipboard file transfer.
//!
//! Copying files only announces a [`FileOffer`] (metadata) over the
//! existing clipboard routes. The bytes move when someone pastes: the
//! pasting device intercepts ⌘V, pulls the offer from the peer it learned
//! it from, stages it under the cache directory, puts the staged files on
//! the pasteboard and replays ⌘V.
//!
//! Data goes over TLS on TCP, on the same port number as the DTLS
//! listener. A TCP connection is always opened by the device that also
//! dials the DTLS session, so it reuses the existing trust:
//!
//! - Upstream is a client we dial: `FETCH offer` on a new connection.
//! - Upstream is a peer that dials us: send it a
//!   [`ClipboardPayload::FilePull`] over DTLS; it dials back with
//!   `PUSH token` and streams the offer.
//!
//! A relaying device (e.g. a hub between two peers) serves an offer it
//! doesn't hold locally by pulling it from its own upstream and piping the
//! stream through, without touching disk.
//!
//! Long clipboard text uses the same channel, see [`text`].
//!
//! [`ClipboardPayload::FilePull`]: roamkey_proto::ClipboardPayload::FilePull

pub(crate) mod archive;
#[cfg(any(target_os = "macos", windows))]
pub(crate) mod drag;
pub(crate) mod failure;
#[cfg(any(windows, test))]
pub(crate) mod helper_proto;
mod image;
pub(crate) mod names;
#[cfg(target_os = "macos")]
mod paste;
pub(crate) mod paste_filter;
#[cfg(target_os = "macos")]
mod place;
mod text;
pub(crate) mod tls;
#[cfg(target_os = "macos")]
mod transfers;
mod wallpaper;
#[cfg(windows)]
pub(crate) mod win_helper;

use std::collections::{HashMap, HashSet, VecDeque};
use std::future::Future;
use std::io;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::pin::Pin;
#[cfg(not(target_os = "macos"))]
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll};
use std::time::{Duration, Instant};

use roamkey_i18n::Language;
use roamkey_ipc::ClientHandle;
use roamkey_ipc::group::normalize_fingerprint;
use roamkey_proto::{CAP_FILE_DRAG_V1, FileOffer, PROTOCOL_CAPABILITIES};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt, ReadBuf};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};
use tokio::sync::oneshot;
use tokio::task::JoinHandle;
use tokio_rustls::{TlsAcceptor, TlsConnector};
use tokio_util::sync::{CancellationToken, WaitForCancellationFutureOwned};
use webrtc_dtls::crypto::Certificate;

use self::archive::{Progress, Unpacked};
use self::failure::{FailureKind, Subject};
use self::image::REQ_IMAGE_FETCH_V1;
pub(crate) use self::image::{ImageAnnouncement, ImageSource};
use self::text::REQ_TEXT_FETCH_V1;
pub(crate) use self::text::{Audience, CopiedText, TextAnnouncement, TextClipboard, TextSource};
use self::tls::AuthorizedPeers;
pub(crate) use self::wallpaper::Answer as WallpaperAnswer;
use self::wallpaper::REQ_WALLPAPER_V1;
use crate::client::ClientManager;
use crate::notify::{TestRecord, notify, test_log};

const STREAM_MAGIC: &[u8; 8] = b"MHXFER01";
const REQ_FETCH: u8 = 1;
const REQ_PUSH: u8 = 2;
#[cfg(any(target_os = "macos", windows))]
const REQ_DRAG_FETCH_V1: u8 = 3;
const STATUS_OK: u8 = 0;
const STATUS_UNKNOWN: u8 = 1;
const STATUS_DENIED: u8 = 2;

const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);
/// A transfer with no data for this long has lost its connection (D11).
const IDLE_TIMEOUT: Duration = Duration::from_secs(30);
/// Same, for the first data of an archive: the source computer may be
/// asking its user for access to the files (see `archive::write_archive`).
const FIRST_DATA_TIMEOUT: Duration = Duration::from_secs(120);
/// Same, for data the peer doesn't take. The sender can't tell a lost
/// connection from a receiver whose disk is slow, and the receiver finds
/// out by itself, so this only bounds how long a dead stream is held.
const WRITE_TIMEOUT: Duration = Duration::from_secs(300);
/// How long a pull waits for the upstream to dial back, per attempt.
const PUSH_WAIT: Duration = Duration::from_secs(4);
const PULL_ATTEMPTS: usize = 3;
/// Offers remembered for serving; older ones are forgotten.
const MAX_OFFERS: usize = 8;
/// Downloads that finish within this window are pasted automatically;
/// after a longer wait the user may have moved on, so we only notify.
const AUTO_PASTE_WINDOW: Duration = Duration::from_secs(15);
/// Notify on start only when a download is likely to take a moment.
const NOTIFY_START_BYTES: u64 = 50 * 1024 * 1024;

/// Where a remote offer can be pulled from.
#[derive(Clone, Debug)]
pub(crate) enum Upstream {
    /// An outgoing client (we dial it): fetch over a new TLS connection.
    Client {
        addr: SocketAddr,
        fingerprint: String,
    },
    /// An incoming peer (it dials us) at this DTLS address: ask it to push.
    Incoming { addr: SocketAddr },
}

/// Requests from the transfer tasks to the service, which owns the DTLS
/// sessions and the pasteboard.
#[derive(Debug)]
pub(crate) enum TransferEvent {
    /// Send `FilePull { offer_id, token }` to the incoming peer at `addr`.
    SendPull {
        addr: SocketAddr,
        offer_id: u64,
        token: u64,
    },
    /// An offer was downloaded. If [`FileTransfer::claim`] agrees, hand it
    /// to [`FileTransfer::publish`].
    Staged { offer_id: u64, files: StagedFiles },
    /// ⌘V was intercepted while an offer is armed; the service should
    /// call [`FileTransfer::start_download`].
    PasteRequested,
    /// Downloading `offer_id` failed or gave nothing to paste; ⌘V should
    /// paste normally again.
    Failed { offer_id: u64 },
    /// Files copied here are ready to announce, unless a newer local copy
    /// happened since (see [`FileTransfer::is_current_local`]).
    LocalOffer { generation: u64, offer: FileOffer },
    /// A long text is ready for peers to fetch, unless the clipboard changed
    /// since (see [`FileTransfer::is_current_text`]).
    AnnounceText(TextAnnouncement),
    /// An image is ready for peers to fetch, unless the clipboard changed
    /// since it was announced.
    AnnounceImage(ImageAnnouncement),
    /// The end of a [`FileTransfer::fetch_wallpaper`] request.
    Wallpaper {
        fingerprint: String,
        result: io::Result<WallpaperAnswer>,
    },
}

/// Downloaded files on their way to the clipboard.
#[derive(Debug)]
pub(crate) struct StagedFiles {
    pub(crate) paths: Vec<PathBuf>,
    /// Replay the paste key: the user is still waiting for it.
    paste: bool,
    notices: Notices,
}

type BoxedRead = Box<dyn AsyncRead + Send + Unpin>;

/// Whether a peer announcing `capabilities` in its Hello takes part in
/// file transfer (drag-and-drop and file paste).
pub(crate) fn peer_supports_file_transfer(capabilities: u32) -> bool {
    capabilities & CAP_FILE_DRAG_V1 != 0
}

/// Whether this build can receive files (drop them, put them on the
/// pasteboard). Derived from the advertised capabilities so a platform
/// gains support by advertising the bit.
pub(crate) fn local_file_transfer_supported() -> bool {
    peer_supports_file_transfer(PROTOCOL_CAPABILITIES)
}

/// What [`FileTransfer::offer_remote`] did with a peer's offer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RemoteOffer {
    /// Our own offer came back around a loop.
    Ignored,
    /// The next paste downloads it.
    Armed,
    /// This device cannot paste files: only remembered as relayable so
    /// another peer can still pull it through us. `first` is true the
    /// first time this offer was seen (tell the user once per offer).
    Unsupported { first: bool },
}

#[derive(Default)]
struct Offers {
    local: HashMap<u64, Arc<Vec<PathBuf>>>,
    relayed: HashMap<u64, Upstream>,
    order: VecDeque<u64>,
}

impl Offers {
    /// Record a remote offer as relayable through this device.
    fn register_remote(
        &mut self,
        offer_id: u64,
        upstream: Upstream,
        paste_supported: bool,
    ) -> RemoteOffer {
        if self.local.contains_key(&offer_id) {
            return RemoteOffer::Ignored;
        }
        let first = self.relayed.insert(offer_id, upstream).is_none();
        self.remember(offer_id);
        if paste_supported {
            RemoteOffer::Armed
        } else {
            RemoteOffer::Unsupported { first }
        }
    }

    fn remember(&mut self, id: u64) {
        self.order.retain(|&o| o != id);
        self.order.push_back(id);
        while self.order.len() > MAX_OFFERS {
            if let Some(old) = self.order.pop_front() {
                self.local.remove(&old);
                self.relayed.remove(&old);
            }
        }
    }
}

/// Open transfer streams by peer, so a peer that lost access can be cut
/// off mid-transfer (S04): removing its authorization only refuses new
/// connections.
#[derive(Default)]
struct ActiveStreams {
    next: u64,
    /// Stream id → (normalized peer fingerprint, its cancellation, when it
    /// was opened).
    streams: HashMap<u64, (String, CancellationToken, Instant)>,
}

/// A stream open for less than this is not worth waiting for. Hosts keep
/// asking for wallpapers over such streams, too.
const BRIEF: Duration = Duration::from_secs(1);

impl ActiveStreams {
    fn register(&mut self, fingerprint: &str) -> (u64, CancellationToken) {
        self.next = self.next.wrapping_add(1);
        let token = CancellationToken::new();
        let stream = (peer_key(fingerprint), token.clone(), Instant::now());
        self.streams.insert(self.next, stream);
        (self.next, token)
    }

    fn transferring(&self, now: Instant) -> bool {
        let mut streams = self.streams.values();
        streams.any(|(_, _, opened)| now.saturating_duration_since(*opened) >= BRIEF)
    }

    /// Cancel and forget every stream with `fingerprint`; returns how many.
    fn abort(&mut self, fingerprint: &str) -> usize {
        let wanted = peer_key(fingerprint);
        let before = self.streams.len();
        self.streams.retain(|_, (peer, token, _)| {
            let matched = *peer == wanted;
            if matched {
                token.cancel();
            }
            !matched
        });
        before - self.streams.len()
    }
}

/// Comparable form of a certificate fingerprint.
fn peer_key(fingerprint: &str) -> String {
    normalize_fingerprint(fingerprint).unwrap_or_else(|| fingerprint.trim().to_lowercase())
}

/// A transfer stream with a known peer: registered in [`ActiveStreams`]
/// while it lives, and failing with `ConnectionAborted` once
/// [`FileTransfer::abort_peer`] cancels that peer. Dropping it (the
/// task ending either way) closes the connection.
pub(crate) struct Tracked<S> {
    inner: S,
    token: CancellationToken,
    cancelled: Pin<Box<WaitForCancellationFutureOwned>>,
    id: u64,
    registry: Arc<Mutex<ActiveStreams>>,
}

impl<S> Tracked<S> {
    fn new(inner: S, fingerprint: &str, registry: Arc<Mutex<ActiveStreams>>) -> Self {
        let (id, token) = registry.lock().expect("lock").register(fingerprint);
        Self {
            inner,
            cancelled: Box::pin(token.clone().cancelled_owned()),
            token,
            id,
            registry,
        }
    }

    /// `Err` once the peer was cut off; otherwise registers the waker so
    /// a later cancellation wakes the pending read or write.
    fn check(&mut self, cx: &mut Context<'_>) -> io::Result<()> {
        if self.token.is_cancelled() || self.cancelled.as_mut().poll(cx).is_ready() {
            return Err(io::Error::new(
                io::ErrorKind::ConnectionAborted,
                "file transfer aborted: the peer is no longer allowed",
            ));
        }
        Ok(())
    }
}

impl<S> Drop for Tracked<S> {
    fn drop(&mut self) {
        if let Ok(mut registry) = self.registry.lock() {
            registry.streams.remove(&self.id);
        }
    }
}

impl<S: AsyncRead + Unpin> AsyncRead for Tracked<S> {
    fn poll_read(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        let this = self.get_mut();
        if let Err(e) = this.check(cx) {
            return Poll::Ready(Err(e));
        }
        Pin::new(&mut this.inner).poll_read(cx, buf)
    }
}

impl<S: AsyncWrite + Unpin> AsyncWrite for Tracked<S> {
    fn poll_write(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<io::Result<usize>> {
        let this = self.get_mut();
        if let Err(e) = this.check(cx) {
            return Poll::Ready(Err(e));
        }
        Pin::new(&mut this.inner).poll_write(cx, buf)
    }

    fn poll_flush(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        let this = self.get_mut();
        if let Err(e) = this.check(cx) {
            return Poll::Ready(Err(e));
        }
        Pin::new(&mut this.inner).poll_flush(cx)
    }

    fn poll_shutdown(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        let this = self.get_mut();
        if let Err(e) = this.check(cx) {
            return Poll::Ready(Err(e));
        }
        Pin::new(&mut this.inner).poll_shutdown(cx)
    }
}

/// Fails with `TimedOut` when the peer stops moving data. Only time spent
/// waiting for the peer counts: not the pauses between reads (a slow disk
/// here, or in a relay the other connection).
struct Idle<S> {
    inner: S,
    limits: IdleLimits,
    /// Until data arrives, [`IdleLimits::first`] applies.
    first: bool,
    reading: Stall,
    writing: Stall,
}

#[derive(Clone, Copy)]
struct IdleLimits {
    read: Duration,
    first: Duration,
    write: Duration,
}

impl Default for IdleLimits {
    fn default() -> Self {
        Self {
            read: IDLE_TIMEOUT,
            first: FIRST_DATA_TIMEOUT,
            write: WRITE_TIMEOUT,
        }
    }
}

impl<S> Idle<S> {
    fn new(inner: S, limits: IdleLimits) -> Self {
        Self {
            inner,
            limits,
            first: false,
            reading: Stall::new(),
            writing: Stall::new(),
        }
    }

    /// The peer goes on with an archive, which may take it a while.
    fn expect_archive(&mut self) {
        self.first = true;
    }
}

/// One direction waiting for the peer.
struct Stall {
    waiting: bool,
    timer: Pin<Box<tokio::time::Sleep>>,
}

impl Stall {
    fn new() -> Self {
        Self {
            waiting: false,
            timer: Box::pin(tokio::time::sleep(Duration::ZERO)),
        }
    }

    /// Pass `result` on, or an error if it has been pending for `limit`.
    fn check<T>(
        &mut self,
        cx: &mut Context<'_>,
        limit: Duration,
        result: Poll<io::Result<T>>,
    ) -> Poll<io::Result<T>> {
        if result.is_ready() {
            self.waiting = false;
            return result;
        }
        if !self.waiting {
            self.waiting = true;
            let deadline = tokio::time::Instant::now() + limit;
            self.timer.as_mut().reset(deadline);
        }
        self.timer.as_mut().poll(cx).map(|()| {
            Err(io::Error::new(
                io::ErrorKind::TimedOut,
                format!("no data moved for {limit:?}"),
            ))
        })
    }
}

impl<S: AsyncRead + Unpin> AsyncRead for Idle<S> {
    fn poll_read(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        let this = self.get_mut();
        let result = Pin::new(&mut this.inner).poll_read(cx, buf);
        let limit = if this.first {
            this.limits.first
        } else {
            this.limits.read
        };
        if result.is_ready() {
            this.first = false;
        }
        this.reading.check(cx, limit, result)
    }
}

impl<S: AsyncWrite + Unpin> AsyncWrite for Idle<S> {
    fn poll_write(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<io::Result<usize>> {
        let this = self.get_mut();
        let result = Pin::new(&mut this.inner).poll_write(cx, buf);
        this.writing.check(cx, this.limits.write, result)
    }

    fn poll_flush(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        let this = self.get_mut();
        let result = Pin::new(&mut this.inner).poll_flush(cx);
        this.writing.check(cx, this.limits.write, result)
    }

    fn poll_shutdown(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        let this = self.get_mut();
        let result = Pin::new(&mut this.inner).poll_shutdown(cx);
        this.writing.check(cx, this.limits.write, result)
    }
}

/// Remembers whether writing failed, to tell a peer that went away from
/// files that can't be read.
struct Outgoing<'a, W> {
    inner: &'a mut W,
    failed: bool,
}

impl<W> Outgoing<'_, W> {
    fn note<T>(&mut self, result: Poll<io::Result<T>>) -> Poll<io::Result<T>> {
        self.failed |= matches!(result, Poll::Ready(Err(_)));
        result
    }
}

impl<W: AsyncWrite + Unpin> AsyncWrite for Outgoing<'_, W> {
    fn poll_write(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<io::Result<usize>> {
        let this = self.get_mut();
        let result = Pin::new(&mut *this.inner).poll_write(cx, buf);
        this.note(result)
    }

    fn poll_flush(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        let this = self.get_mut();
        let result = Pin::new(&mut *this.inner).poll_flush(cx);
        this.note(result)
    }

    fn poll_shutdown(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        let this = self.get_mut();
        let result = Pin::new(&mut *this.inner).poll_shutdown(cx);
        this.note(result)
    }
}

/// State shared between the service and spawned transfer tasks.
struct PendingPush {
    expected: Option<String>,
    /// Files are coming, which may take the peer a while.
    archive: bool,
    tx: oneshot::Sender<BoxedRead>,
}
struct Ctx {
    #[cfg(any(target_os = "macos", windows))]
    drags: Mutex<drag::Offers>,
    cert: Certificate,
    authorized: AuthorizedPeers,
    offers: Mutex<Offers>,
    pending_push: Mutex<HashMap<u64, PendingPush>>,
    events: UnboundedSender<TransferEvent>,
    /// Every dialed or accepted transfer stream, by peer.
    streams: Arc<Mutex<ActiveStreams>>,
    /// Last complete download: Explorer or Finder may still be copying from it.
    last_staged: Mutex<Option<PathBuf>>,
    /// Directories of downloads that are being filled or deleted. Locked
    /// before `last_staged`.
    busy_staging: Mutex<HashSet<PathBuf>>,
    #[cfg(target_os = "macos")]
    transfers: transfers::Transfers,
    wallpaper: Mutex<wallpaper::Served>,
    text: text::State,
    image: image::State,
    limits: IdleLimits,
    /// Where notices of transfers go.
    out: Output,
}

impl Ctx {
    fn new(
        cert: Certificate,
        authorized: AuthorizedPeers,
        limits: IdleLimits,
        out: Output,
        text: text::State,
    ) -> (Arc<Self>, UnboundedReceiver<TransferEvent>) {
        let (events, event_rx) = unbounded_channel();
        let image_clipboard = text.clipboard_clone();
        let ctx = Arc::new(Ctx {
            cert,
            authorized,
            offers: Default::default(),
            pending_push: Default::default(),
            #[cfg(any(target_os = "macos", windows))]
            drags: Default::default(),
            events,
            streams: Default::default(),
            last_staged: Default::default(),
            busy_staging: Default::default(),
            #[cfg(target_os = "macos")]
            transfers: Default::default(),
            wallpaper: Default::default(),
            text,
            image: image::State::new(image_clipboard),
            limits,
            out,
        });
        (ctx, event_rx)
    }

    /// Register `stream` as a transfer with the peer `fingerprint`.
    fn track<S>(&self, stream: S, fingerprint: &str) -> Idle<Tracked<S>> {
        let stream = Tracked::new(stream, fingerprint, self.streams.clone());
        Idle::new(stream, self.limits)
    }

    /// Notices about files from the computer called `peer`.
    fn notices(&self, peer: String) -> Notices {
        Notices::new(peer, self.out.clone())
    }
}

/// Whether a download is running.
#[cfg(not(target_os = "macos"))]
type Downloading = Arc<AtomicBool>;
#[cfg(target_os = "macos")]
use paste::Downloading;

/// A peer's offer that the next paste downloads.
#[derive(Clone)]
struct ArmedOffer {
    offer: FileOffer,
    upstream: Upstream,
    /// Display name of the computer the files were copied on.
    peer: String,
}

pub(crate) struct FileTransfer {
    ctx: Arc<Ctx>,
    /// Transfers run on their own small multi-threaded runtime so TLS and
    /// file I/O for large copies never compete with the daemon's
    /// single-threaded input loop.
    runtime: Option<tokio::runtime::Runtime>,
    event_rx: UnboundedReceiver<TransferEvent>,
    paste_rx: UnboundedReceiver<()>,
    listener: Option<JoinHandle<()>>,
    armed: Option<ArmedOffer>,
    clipboard: ClipboardTarget,
    downloading: Downloading,
    /// Bumped on every local copy; a file offer still being summarized
    /// is dropped if a newer local copy happened meanwhile.
    local_generation: u64,
}

impl FileTransfer {
    pub(crate) fn new(
        cert: Certificate,
        authorized: AuthorizedPeers,
        port: u16,
        text: TextClipboard,
    ) -> Self {
        let (ctx, event_rx) = Ctx::new(
            cert,
            authorized,
            Default::default(),
            Default::default(),
            text::State::new(text),
        );
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .thread_name("roamkey-xfer")
            .enable_all()
            .build()
            .expect("failed to build file transfer runtime");
        let staging = ctx.clone();
        runtime.spawn_blocking(move || {
            if let Some(root) = staging_root() {
                cleanup_staging(&staging, &root);
            }
        });
        #[cfg(any(target_os = "macos", windows))]
        runtime.spawn_blocking(drag::cleanup_pending);
        #[cfg(target_os = "macos")]
        runtime.spawn(ctx.transfers.clone().run(transfers::Programs::system()));
        let mut this = Self {
            ctx,
            runtime: Some(runtime),
            event_rx,
            paste_rx: input_capture::paste_hook::subscribe(),
            listener: None,
            armed: None,
            clipboard: ClipboardTarget::from_env(),
            downloading: Default::default(),
            local_generation: 0,
        };
        this.set_port(port);
        this
    }

    fn rt(&self) -> &tokio::runtime::Handle {
        self.runtime
            .as_ref()
            .expect("runtime lives until drop")
            .handle()
    }

    /// (Re)bind the TCP listener to `port` (same number as DTLS).
    pub(crate) fn set_port(&mut self, port: u16) {
        if let Some(task) = self.listener.take() {
            task.abort();
        }
        let acceptor = match tls::server_config(&self.ctx.cert, self.ctx.authorized.clone()) {
            Ok(config) => TlsAcceptor::from(config),
            Err(e) => {
                log::warn!("file transfer disabled: TLS server config failed: {e}");
                return;
            }
        };
        let ctx = self.ctx.clone();
        self.listener = Some(self.rt().spawn(async move {
            let listener = match listen_dual_stack(port) {
                Ok(l) => l,
                Err(_) => match TcpListener::bind(("0.0.0.0", port)).await {
                    Ok(l) => l,
                    Err(e) => {
                        log::warn!("file transfer: cannot listen on TCP port {port}: {e}");
                        return;
                    }
                },
            };
            log::info!("file transfer listening on TCP port {port}");
            accept_loop(listener, ctx, acceptor).await;
        }));
    }

    /// Next request for the service.
    pub(crate) async fn event(&mut self) -> TransferEvent {
        tokio::select! {
            event = self.event_rx.recv() => event.expect("sender held by ctx"),
            Some(()) = self.paste_rx.recv() => TransferEvent::PasteRequested,
        }
    }

    /// Files were copied on this device. Summarizing a large tree can take
    /// a while, so the offer arrives later as [`TransferEvent::LocalOffer`].
    pub(crate) fn offer_local(&mut self, paths: Vec<PathBuf>) {
        let generation = self.local_copy();
        let ctx = self.ctx.clone();
        self.rt().spawn(async move {
            let roots = paths.clone();
            let summary =
                match tokio::task::spawn_blocking(move || archive::summarize(&roots)).await {
                    Ok(Ok(summary)) => summary,
                    Ok(Err(e)) => {
                        log::warn!("cannot offer copied files: {e}");
                        return;
                    }
                    Err(e) => {
                        log::warn!("cannot offer copied files: {e}");
                        return;
                    }
                };
            let offer = FileOffer {
                id: tls::random_u64(),
                total_bytes: summary.total_bytes,
                file_count: summary.file_count,
                names: paths
                    .iter()
                    .filter_map(|p| p.file_name()?.to_str().map(str::to_owned))
                    .collect(),
            };
            let mut offers = ctx.offers.lock().expect("lock");
            offers.local.insert(offer.id, Arc::new(paths));
            offers.remember(offer.id);
            drop(offers);
            let _ = ctx
                .events
                .send(TransferEvent::LocalOffer { generation, offer });
        });
    }

    /// A clipboard image was copied locally. Hash it off the service loop and
    /// announce only the bounded metadata.
    pub(crate) fn offer_image(&mut self, image: input_event::ClipboardImage, origin: &str) {
        self.local_copy();
        let ctx = self.ctx.clone();
        let origin = origin.to_owned();
        self.rt().spawn(async move {
            ctx.image.offer_local_with_ctx(&ctx, image, &origin).await;
        });
    }

    pub(crate) fn fetch_image(
        &mut self,
        offer: roamkey_proto::ImageOffer,
        source: ImageSource,
        origin: String,
        audience: Audience,
    ) {
        let ctx = self.ctx.clone();
        self.rt().spawn(async move {
            ctx.image.fetch(&ctx, offer, source, origin, audience).await;
        });
    }

    pub(crate) fn knows_image(&self, id: u64) -> bool {
        self.ctx.image.get(id).is_some()
    }

    pub(crate) fn is_current_image(&self, generation: u64) -> bool {
        self.ctx.image.is_current(generation)
    }

    pub(crate) fn announce_image_to(&self, handle: ClientHandle, id: u64, origin: String) {
        let Some(image) = self.ctx.image.get(id) else {
            return;
        };
        let audience = Audience::Client(handle);
        let ctx = self.ctx.clone();
        let generation = ctx.image.generation();
        self.rt().spawn(async move {
            image::State::announce(&ctx, generation, image.offer, origin, audience).await;
        });
    }

    pub(crate) fn answer_image_pull(
        &self,
        clients: &ClientManager,
        handle: ClientHandle,
        addr: SocketAddr,
        id: u64,
        token: u64,
    ) -> bool {
        let Some(image) = self.ctx.image.get(id) else {
            return false;
        };
        if !clients.clipboard_send_enabled(handle) {
            return true;
        }
        let Some(fingerprint) = clients.peer_fingerprint(handle) else {
            return true;
        };
        let ctx = self.ctx.clone();
        self.rt().spawn(async move {
            match image::push(&ctx, addr, fingerprint, token, image).await {
                Ok(()) => log::info!("pushed image {id:016x} to client {handle}"),
                Err(e) => log::warn!("push of image {id:016x} failed: {e}"),
            }
        });
        true
    }

    /// Something was copied on this device: a pending remote offer is
    /// stale, and so is long text. Returns the new local-copy generation.
    pub(crate) fn local_copy(&mut self) -> u64 {
        self.disarm();
        self.supersede_text();
        self.supersede_image();
        self.local_generation += 1;
        self.local_generation
    }

    /// Invalidate any image offer or fetch currently in progress.
    pub(crate) fn supersede_image(&self) -> u64 {
        self.ctx.image.supersede()
    }

    /// Whether a [`TransferEvent::LocalOffer`] still reflects the latest
    /// local copy.
    pub(crate) fn is_current_local(&self, generation: u64) -> bool {
        generation == self.local_generation
    }

    /// A peer offered files: remember where to pull them from and, where
    /// this device can paste files, make the next ⌘V download them.
    /// Elsewhere the offer is only kept for relaying and the paste key is
    /// left alone. `peer` names the computer the files were copied on.
    pub(crate) fn offer_remote(
        &mut self,
        offer: FileOffer,
        upstream: Upstream,
        peer: String,
    ) -> RemoteOffer {
        let outcome = self.ctx.offers.lock().expect("lock").register_remote(
            offer.id,
            upstream.clone(),
            local_file_transfer_supported(),
        );
        if outcome != RemoteOffer::Ignored {
            self.supersede_text();
            self.ctx.text.received();
        }
        match outcome {
            RemoteOffer::Armed => {
                log::info!("clipboard now holds remote {offer}; next ⌘V downloads it");
                self.armed = Some(ArmedOffer {
                    offer,
                    upstream,
                    peer,
                });
                input_capture::paste_hook::set_armed(true);
            }
            RemoteOffer::Unsupported { .. } => {
                // A previously armed offer is superseded by this copy.
                self.disarm();
                log::info!("peer copied {offer}; file paste is not supported on this device");
            }
            RemoteOffer::Ignored => {}
        }
        outcome
    }

    /// The clipboard changed to something else (local copy or remote text).
    pub(crate) fn disarm(&mut self) {
        if self.armed.take().is_some() {
            log::debug!("pending remote file offer superseded");
        }
        input_capture::paste_hook::set_armed(false);
    }

    /// Whether `offer_id` was announced by this device or relayed through it.
    pub(crate) fn knows(&self, offer_id: u64) -> bool {
        let offers = self.ctx.offers.lock().expect("lock");
        offers.local.contains_key(&offer_id) || offers.relayed.contains_key(&offer_id)
    }

    /// The user pressed ⌘V while an offer is armed: download it.
    #[cfg(not(target_os = "macos"))]
    pub(crate) fn start_download(&mut self) {
        let Some(armed) = self.armed.clone() else {
            log::debug!("paste requested with no pending offer");
            return;
        };
        if self.downloading.swap(true, Ordering::SeqCst) {
            log::info!("paste requested while a download is running; ignoring");
            return;
        }
        let ctx = self.ctx.clone();
        let downloading = self.downloading.clone();
        self.rt().spawn(async move {
            let event = run_download(&ctx, armed, staging_root()).await;
            let _ = ctx.events.send(event);
            downloading.store(false, Ordering::SeqCst);
        });
    }

    /// Whether the downloaded `offer_id` may still go to the clipboard. It
    /// may not once something else was copied, here or on a peer.
    pub(crate) fn claim(&mut self, offer_id: u64) -> bool {
        let current = self.armed.as_ref().is_some_and(|a| a.offer.id == offer_id);
        self.finished(offer_id);
        current
    }

    /// Put downloaded files on the clipboard and paste them if the user is
    /// still waiting. In the background: Windows may take a while.
    pub(crate) fn publish(&self, files: StagedFiles) {
        let (target, ctx) = (self.clipboard.clone(), self.ctx.clone());
        let generation = ctx.text.generation();
        self.rt().spawn_blocking(move || {
            publish_staged(&ctx.text, generation, &target, &mut SystemClipboard, files)
        });
    }

    /// A download of `offer_id` ended (staged or failed); stop
    /// intercepting if it is still the armed offer.
    pub(crate) fn finished(&mut self, offer_id: u64) {
        if self.armed.as_ref().is_some_and(|a| a.offer.id == offer_id) {
            self.disarm();
        }
    }

    /// Cut off every transfer of files or text with the peer `fingerprint`
    /// that is in progress (fetches it makes from us, pushes, downloads and relays
    /// through it). New connections are refused by the authorized list;
    /// call this after removing it. It is no longer given the wallpaper
    /// either. Returns how many streams were aborted.
    pub(crate) fn abort_peer(&self, fingerprint: &str) -> usize {
        self.ctx.wallpaper.lock().expect("lock").forget(fingerprint);
        self.ctx.streams.lock().expect("lock").abort(fingerprint)
    }

    /// Whether files or long texts are on their way, in either direction.
    pub(crate) fn transferring(&self) -> bool {
        let streams = self.ctx.streams.lock().expect("lock");
        streams.transferring(Instant::now())
    }

    /// The program is ending. Dropping this waits for what is left to do.
    #[cfg(target_os = "macos")]
    pub(crate) fn cancel_transfers(&self) {
        self.ctx.transfers.cancel_all();
    }

    /// An outgoing client asked us to push `offer_id` to it.
    pub(crate) fn push_to_client(
        &self,
        handle: ClientHandle,
        addr: SocketAddr,
        fingerprint: String,
        offer_id: u64,
        token: u64,
    ) {
        let ctx = self.ctx.clone();
        self.rt().spawn(async move {
            match push(&ctx, addr, fingerprint, offer_id, token).await {
                Ok(()) => log::info!("pushed offer {offer_id:016x} to client {handle}"),
                Err(e) => {
                    log::warn!("push of offer {offer_id:016x} to client {handle} failed: {e}")
                }
            }
        });
    }
}

impl Drop for FileTransfer {
    fn drop(&mut self) {
        if let Some(task) = self.listener.take() {
            task.abort();
        }
        input_capture::paste_hook::set_armed(false);
        // Nobody handles these anymore.
        #[cfg(target_os = "macos")]
        while self.event_rx.try_recv().is_ok() {}
        // Lets cancelled transfers clean up. This blocks, but only until the
        // time is up, and there is nothing else left to do.
        #[cfg(target_os = "macos")]
        self.ctx.transfers.stop();
        // Dropping a runtime blocks, which panics inside the daemon's
        // async context; shut it down without waiting instead.
        if let Some(runtime) = self.runtime.take() {
            runtime.shutdown_background();
        }
    }
}

/// Listen on `[::]:port` accepting IPv4 too. Windows defaults to
/// IPV6_V6ONLY, so it must be cleared explicitly. Needs a tokio runtime.
fn listen_dual_stack(port: u16) -> io::Result<TcpListener> {
    use socket2::{Domain, Protocol, Socket, Type};
    let socket = Socket::new(Domain::IPV6, Type::STREAM, Some(Protocol::TCP))?;
    socket.set_only_v6(false)?;
    // Like tokio's bind; on Windows it would allow port hijacking.
    #[cfg(unix)]
    socket.set_reuse_address(true)?;
    socket.set_nonblocking(true)?;
    socket.bind(&SocketAddr::from((std::net::Ipv6Addr::UNSPECIFIED, port)).into())?;
    socket.listen(1024)?;
    TcpListener::from_std(socket.into())
}

async fn accept_loop(listener: TcpListener, ctx: Arc<Ctx>, acceptor: TlsAcceptor) {
    loop {
        let (stream, addr) = match listener.accept().await {
            Ok(s) => s,
            Err(e) => {
                log::warn!("file transfer accept failed: {e}");
                tokio::time::sleep(Duration::from_millis(200)).await;
                continue;
            }
        };
        // Dual-stack peers show up as `::ffff:a.b.c.d`.
        let addr = SocketAddr::new(addr.ip().to_canonical(), addr.port());
        let ctx = ctx.clone();
        let acceptor = acceptor.clone();
        tokio::spawn(async move {
            if let Err(e) = serve_connection(ctx, acceptor, stream).await {
                log::warn!("file transfer from {addr} failed: {e}");
            }
        });
    }
}

async fn push(
    ctx: &Arc<Ctx>,
    addr: SocketAddr,
    fingerprint: String,
    offer_id: u64,
    token: u64,
) -> io::Result<()> {
    let mut stream = dial(ctx, addr, fingerprint).await?;
    write_request(&mut stream, REQ_PUSH, token).await?;
    check_status(&mut stream).await?;
    serve_offer(ctx, offer_id, &mut stream).await
}

/// Download an armed offer into a directory in `root`; the event tells the
/// service how it went.
#[cfg(not(target_os = "macos"))]
async fn run_download(ctx: &Arc<Ctx>, armed: ArmedOffer, root: Option<PathBuf>) -> TransferEvent {
    let ArmedOffer {
        offer,
        upstream,
        peer,
    } = armed;
    let started = Instant::now();
    let notices = ctx.notices(peer);
    notices.set_subject(offer_subject(&offer));
    if offer.total_bytes >= NOTIFY_START_BYTES {
        notices.receiving(None, Some(offer.total_bytes));
    }
    let unpacked = match download(ctx, &offer, &upstream, root).await {
        Ok(unpacked) => unpacked,
        Err(e) => {
            log::warn!("failed to receive {offer}: {e}");
            notices.failed(&cache_error(e));
            // Give ⌘V back to the user rather than eating it forever.
            return TransferEvent::Failed { offer_id: offer.id };
        }
    };
    let elapsed = started.elapsed();
    log::info!("received {offer} in {:.1}s", elapsed.as_secs_f64());
    conclude_download(offer.id, unpacked, elapsed, notices)
}

/// An error from receiving into the cache.
fn cache_error(e: io::Error) -> io::Error {
    match failure::classify(&e) {
        // Would read as "no permission for the folder you dropped into".
        FailureKind::NotWritable => io::Error::other(e.to_string()),
        _ => e,
    }
}

fn conclude_download(
    offer_id: u64,
    unpacked: Unpacked,
    elapsed: Duration,
    notices: Notices,
) -> TransferEvent {
    let (paths, skipped_links) = (unpacked.roots, unpacked.skipped_links);
    if paths.is_empty() && skipped_links == 0 {
        notices.failed(&io::Error::other("nothing was sent"));
        return TransferEvent::Failed { offer_id };
    }
    notices.delivered(paths.len(), &unpacked.renames, skipped_links);
    if paths.is_empty() {
        // Nothing but links: leave the clipboard alone.
        return TransferEvent::Failed { offer_id };
    }
    let files = StagedFiles {
        paths,
        paste: elapsed < AUTO_PASTE_WINDOW,
        notices,
    };
    TransferEvent::Staged { offer_id, files }
}

fn offer_subject(offer: &FileOffer) -> Subject {
    match offer.names.as_slice() {
        [] => Subject::Unknown,
        [name] => named(name),
        names => Subject::Count(names.len() as u32),
    }
}

/// Where downloaded files are put for pasting.
#[derive(Clone, Debug, PartialEq, Eq)]
enum ClipboardTarget {
    /// L04.
    Disabled,
    /// L10: this directory stands in for the clipboard, and no key is sent.
    Fake(PathBuf),
    System,
}

impl ClipboardTarget {
    fn from_env() -> Self {
        Self::choose(
            input_emulation::clipboard::clipboard_disabled_by_env(),
            std::env::var_os("ROAMKEY_FAKE_CLIPBOARD"),
        )
    }

    fn choose(disabled: bool, fake: Option<std::ffi::OsString>) -> Self {
        match fake.filter(|dir| !dir.is_empty()) {
            _ if disabled => Self::Disabled,
            Some(dir) => Self::Fake(dir.into()),
            None => Self::System,
        }
    }
}

/// The desktop's clipboard and keyboard, replaced in tests.
trait PasteDesktop {
    fn write(&mut self, paths: &[PathBuf]) -> Result<(), String>;
    /// Press the paste key in the focused program.
    fn paste(&mut self) -> Result<(), String>;
}

struct SystemClipboard;

#[cfg(target_os = "macos")]
impl PasteDesktop for SystemClipboard {
    fn write(&mut self, paths: &[PathBuf]) -> Result<(), String> {
        input_capture::pasteboard_files::write_file_urls(paths)
    }
    fn paste(&mut self) -> Result<(), String> {
        input_capture::pasteboard_files::post_paste_shortcut()
    }
}

#[cfg(windows)]
impl PasteDesktop for SystemClipboard {
    fn write(&mut self, paths: &[PathBuf]) -> Result<(), String> {
        input_capture::windows_clipboard::write_file_list(paths)
    }
    fn paste(&mut self) -> Result<(), String> {
        input_capture::windows_clipboard::post_paste_shortcut()
    }
}

#[cfg(not(any(target_os = "macos", windows)))]
impl PasteDesktop for SystemClipboard {
    fn write(&mut self, _: &[PathBuf]) -> Result<(), String> {
        Err("not supported on this system".into())
    }
    fn paste(&mut self) -> Result<(), String> {
        Err("not supported on this system".into())
    }
}

/// Blocking. `desktop` is only touched for [`ClipboardTarget::System`], and
/// nothing is if the clipboard changed since `generation` began.
fn publish_staged(
    text: &text::State,
    generation: u64,
    target: &ClipboardTarget,
    desktop: &mut dyn PasteDesktop,
    files: StagedFiles,
) {
    let StagedFiles {
        paths,
        paste,
        notices,
    } = files;
    if *target == ClipboardTarget::Disabled {
        return;
    }
    let write = || match target {
        ClipboardTarget::Fake(dir) => write_fake_files(dir, &paths),
        _ => desktop.write(&paths),
    };
    match text.write_files(generation, paths.clone(), write) {
        Ok(true) => {}
        Ok(false) => {
            return log::info!("not publishing received files: something else was copied since");
        }
        Err(e) => {
            // The paste key would paste whatever was copied before.
            log::warn!("failed to put received files on the clipboard: {e}");
            return notices.failed(&io::Error::other(e));
        }
    }
    if paste {
        let pasted = match target {
            ClipboardTarget::System => desktop.paste(),
            _ => Ok(()),
        };
        match pasted {
            Ok(()) => {
                #[cfg(target_os = "macos")]
                notices.pasted(&paths);
                return notices.record(TestRecord::PasteReplayed);
            }
            Err(e) => log::warn!("failed to replay the paste key: {e}"),
        }
    }
    notices.paste_ready();
}

/// `<dir>/files`, one path per line. Replaced as a whole, because it is
/// being polled.
fn write_fake_files(dir: &Path, paths: &[PathBuf]) -> Result<(), String> {
    let mut text = String::new();
    for path in paths {
        text.push_str(path.to_str().ok_or("path is not Unicode")?);
        text.push('\n');
    }
    std::fs::create_dir_all(dir)
        .and_then(|()| std::fs::write(dir.join("files.new"), text))
        .and_then(|()| std::fs::rename(dir.join("files.new"), dir.join("files")))
        .map_err(|e| e.to_string())
}

/// Files dragged back to this computer from a peer could not be taken
/// along, and the peer has ended its own drag already. Tell the user.
#[cfg(any(target_os = "macos", windows))]
pub(crate) fn notify_return_lost() {
    let notices = Notices::new(String::new(), Output::default());
    #[cfg(target_os = "macos")]
    let notices = match transfers::Transfers::current() {
        Some(transfers) => notices.shown_in(&transfers, Instant::now()),
        None => notices,
    };
    notices.failed(&failure::error(failure::Reason::ReturnLost));
}

fn subject_of(paths: &[PathBuf]) -> Subject {
    match paths {
        [] => Subject::Unknown,
        [path] => named(&path.file_name().unwrap_or_default().to_string_lossy()),
        _ => Subject::Count(paths.len() as u32),
    }
}

/// The entry `name`, shortened: notices are cut at the end, where they say
/// what went wrong.
fn named(name: &str) -> Subject {
    const MAX_CHARS: usize = 40;
    if name.chars().count() > MAX_CHARS {
        let short: String = name.chars().take(MAX_CHARS - 1).collect();
        Subject::Named(format!("{short}\u{2026}"))
    } else {
        Subject::Named(name.to_owned())
    }
}

/// Where notices and L11 records go. Tests capture them, because they must
/// neither show banners nor write to a log that another test has set up.
#[derive(Clone, Debug, Default)]
pub(crate) enum Output {
    #[default]
    Desktop,
    /// Texts go to the transfer window.
    #[cfg(target_os = "macos")]
    Window,
    #[cfg(test)]
    Captured(Arc<Mutex<Captured>>),
}

#[cfg(test)]
#[derive(Debug, Default)]
pub(crate) struct Captured {
    pub(crate) texts: Vec<String>,
    pub(crate) records: Vec<TestRecord>,
    /// Stands in for the current language; English unless set.
    pub(crate) lang: Option<Language>,
}

impl Output {
    /// Language of the next notice. Tests don't use the process-wide one,
    /// which follows the system they run on.
    fn language(&self) -> Language {
        match self {
            Self::Desktop => roamkey_i18n::current_language(),
            #[cfg(target_os = "macos")]
            Self::Window => roamkey_i18n::current_language(),
            #[cfg(test)]
            Self::Captured(seen) => seen.lock().unwrap().lang.unwrap_or(Language::En),
        }
    }

    fn text(&self, text: &str) {
        match self {
            Self::Desktop => notify(text),
            #[cfg(target_os = "macos")]
            Self::Window => {}
            #[cfg(test)]
            Self::Captured(seen) => seen.lock().unwrap().texts.push(text.to_owned()),
        }
    }

    fn record(&self, record: TestRecord) {
        match self {
            Self::Desktop => test_log(&record),
            #[cfg(target_os = "macos")]
            Self::Window => test_log(&record),
            #[cfg(test)]
            Self::Captured(seen) => seen.lock().unwrap().records.push(record),
        }
    }

    #[cfg(test)]
    pub(crate) fn captured() -> (Self, Arc<Mutex<Captured>>) {
        let seen = Arc::new(Mutex::new(Captured::default()));
        (Self::Captured(seen.clone()), seen)
    }
}

/// What the user gets to see about one transfer. Every notice is also
/// recorded in the L11 log, by category and count only.
#[derive(Debug)]
pub(crate) struct Notices {
    /// Display name of the computer the files come from; may be empty.
    peer: String,
    subject: Mutex<Subject>,
    out: Output,
    /// Where macOS shows them, if they are about files that arrive here.
    #[cfg(target_os = "macos")]
    row: Option<transfers::Row>,
}

impl Notices {
    fn new(peer: String, out: Output) -> Self {
        Self {
            peer,
            subject: Mutex::default(),
            out,
            #[cfg(target_os = "macos")]
            row: None,
        }
    }

    #[cfg(test)]
    pub(crate) fn captured(peer: &str) -> (Self, Arc<Mutex<Captured>>) {
        let (out, seen) = Output::captured();
        (Self::new(peer.to_owned(), out), seen)
    }

    /// What a failure from now on is about.
    fn set_subject(&self, subject: Subject) {
        #[cfg(target_os = "macos")]
        if let Some(row) = &self.row {
            row.set_subject(&subject);
        }
        *self.subject.lock().expect("lock") = subject;
    }

    fn subject(&self) -> Subject {
        self.subject.lock().expect("lock").clone()
    }

    fn record(&self, record: TestRecord) {
        self.out.record(record);
    }

    fn notice(&self, kind: &'static str, text: impl FnOnce(Language) -> String) {
        self.counted(kind, None, text);
    }

    /// `text` is in the language in use right now, however long ago the
    /// transfer started.
    fn counted(
        &self,
        kind: &'static str,
        count: Option<u32>,
        text: impl FnOnce(Language) -> String,
    ) {
        let lang = self.out.language();
        let text = text(lang);
        #[cfg(target_os = "macos")]
        self.show(kind, &text);
        self.out.text(&text);
        self.record(TestRecord::Notice {
            kind,
            count,
            listed: None,
            more: None,
            lang: lang.tag(),
        });
    }

    /// A large transfer has started. `arriving` is what can be told about
    /// its contents if they weren't known beforehand.
    fn receiving(&self, arriving: Option<Subject>, bytes: Option<u64>) {
        self.record(TestRecord::Receiving);
        let subject = match self.subject() {
            Subject::Unknown => arriving.unwrap_or_default(),
            known => known,
        };
        self.notice("receiving", |lang| {
            failure::receiving_text(&self.peer, &subject, bytes, lang)
        });
    }

    fn paste_ready(&self) {
        self.notice("paste_ready", |lang| {
            failure::paste_ready_text(&self.subject(), lang)
        });
    }

    /// On the computer the files come from.
    fn send_failed(&self) {
        self.notice("send_failed", |lang| {
            failure::send_failed_text(&self.subject(), lang)
        });
    }

    /// On the computer the files come from.
    fn links_not_sent(&self, count: u32, others: bool) {
        self.counted("links_not_sent", Some(count), |lang| {
            failure::links_not_sent_text(count, others, lang)
        });
    }

    fn renamed(&self, renames: &[names::Rename]) {
        if renames.is_empty() {
            return;
        }
        let lang = self.out.language();
        let (text, listed, more) = failure::renamed_text(renames, failure::notice_limit(), lang);
        #[cfg(target_os = "macos")]
        self.show("renamed", &text);
        self.out.text(&text);
        self.record(TestRecord::Notice {
            kind: "renamed",
            count: None,
            listed: Some(listed),
            more: Some(more),
            lang: lang.tag(),
        });
    }

    fn delivered(&self, count: usize, renames: &[names::Rename], skipped_links: u32) {
        self.record(TestRecord::Delivered {
            count,
            renamed: renames.len() as u32,
            skipped_links,
        });
        self.differences(count, renames, skipped_links);
    }

    /// How the `count` files that arrived are not what was sent.
    fn differences(&self, count: usize, renames: &[names::Rename], skipped_links: u32) {
        self.renamed(renames);
        if skipped_links > 0 {
            self.counted("links_skipped", Some(skipped_links), |lang| {
                failure::links_skipped_text(skipped_links, count > 0, lang)
            });
        }
    }

    fn failed(&self, e: &io::Error) {
        #[cfg(target_os = "macos")]
        if self.end_cancelled() {
            return;
        }
        let (kind, reason) = (failure::classify(e), failure::reason_of(e));
        self.record(TestRecord::Failed {
            kind: kind.name(),
            reason: reason.map(failure::Reason::name),
        });
        self.notice("failed", |lang| {
            failure::failure_text(e, &self.peer, &self.subject(), lang)
        });
    }
}

/// Files this program keeps between runs only for convenience.
fn cache_root() -> Option<PathBuf> {
    #[cfg(all(target_os = "macos", not(test)))]
    let root = PathBuf::from(std::env::var_os("HOME")?).join("Library/Caches/RoamKey");
    // Drops are received there, and tests must not touch real ones.
    #[cfg(all(target_os = "macos", test))]
    let root = std::env::temp_dir().join("roamkey-tests");
    #[cfg(windows)]
    let root = PathBuf::from(std::env::var_os("LOCALAPPDATA")?)
        .join("RoamKey")
        .join("Cache");
    #[cfg(not(any(target_os = "macos", windows)))]
    let root = std::env::temp_dir().join("roamkey");
    root.is_absolute().then_some(root)
}

/// Root of staged downloads.
fn staging_root() -> Option<PathBuf> {
    Some(cache_root()?.join("received"))
}

/// Remove staged downloads except the last one and those still in progress.
/// Staged files stay on disk until the second next download (or restart):
/// repeated pastes keep working, and a paste still being copied is not cut
/// off by the next one.
fn cleanup_staging(ctx: &Ctx, root: &Path) {
    let Ok(entries) = std::fs::read_dir(root) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        {
            let mut busy = ctx.busy_staging.lock().expect("lock");
            let last = ctx.last_staged.lock().expect("lock");
            if last.as_ref() == Some(&path) || !busy.insert(path.clone()) {
                continue;
            }
        }
        if let Err(e) = std::fs::remove_dir_all(&path) {
            log::debug!("failed to clean {}: {e}", path.display());
        }
        ctx.busy_staging.lock().expect("lock").remove(&path);
    }
}

/// The directory of a download, not touched by others while this exists.
struct Slot {
    ctx: Arc<Ctx>,
    dir: PathBuf,
}

impl Slot {
    /// Clean up, and create a directory in `root`.
    async fn reserve(ctx: &Arc<Ctx>, offer_id: u64, root: Option<PathBuf>) -> io::Result<Self> {
        let root = root.ok_or_else(|| io::Error::other("no cache directory"))?;
        let ctx = ctx.clone();
        let reserve = move || {
            cleanup_staging(&ctx, &root);
            let mut dir = root.join(format!("{offer_id:016x}"));
            {
                let mut busy = ctx.busy_staging.lock().expect("lock");
                if busy.contains(&dir) || dir.try_exists()? {
                    // The same offer again, and its files may still be in use.
                    dir = root.join(format!("{:016x}", tls::random_u64()));
                }
                busy.insert(dir.clone());
            }
            let slot = Self { ctx, dir };
            std::fs::create_dir_all(&slot.dir)?;
            Ok(slot)
        };
        tokio::task::spawn_blocking(reserve)
            .await
            .map_err(io::Error::other)?
    }

    async fn fill(
        &self,
        offer: &FileOffer,
        upstream: &Upstream,
        progress: &mut dyn Progress,
    ) -> io::Result<Unpacked> {
        let mut stream = open_upstream(&self.ctx, upstream, offer.id).await?;
        archive::read_archive(&mut stream, &self.dir, progress).await
    }

    /// The files stay until the second next download.
    fn keep(self) {
        *self.ctx.last_staged.lock().expect("lock") = Some(self.dir.clone());
    }

    #[cfg(not(target_os = "macos"))]
    async fn discard(self) {
        let _ = tokio::fs::remove_dir_all(&self.dir).await;
    }

    #[cfg(target_os = "macos")]
    async fn discard(self) {
        let _ = tokio::task::spawn_blocking(move || drag::remove_received(&self.dir)).await;
    }
}

impl Drop for Slot {
    fn drop(&mut self) {
        if let Ok(mut busy) = self.ctx.busy_staging.lock() {
            busy.remove(&self.dir);
        }
    }
}

struct LogProgress {
    label: String,
    /// 0 if unknown.
    total: u64,
    done: u64,
    last: Instant,
}

impl Progress for LogProgress {
    fn advance(&mut self, bytes: u64) {
        self.done += bytes;
        if self.last.elapsed() >= Duration::from_secs(5) {
            self.last = Instant::now();
            log::info!("{}", self.line());
        }
    }
}

impl LogProgress {
    fn receiving(offer: &FileOffer) -> Self {
        Self {
            label: format!("receiving offer {:016x}", offer.id),
            total: offer.total_bytes,
            done: 0,
            last: Instant::now(),
        }
    }

    fn line(&self) -> String {
        let Self {
            label, total, done, ..
        } = self;
        if *total == 0 {
            return format!("{label}: {done} bytes");
        }
        let percent = *done as f64 * 100.0 / *total as f64;
        format!("{label}: {done} / {total} bytes ({percent:.0}%)")
    }
}

#[cfg(any(not(target_os = "macos"), test))]
async fn download(
    ctx: &Arc<Ctx>,
    offer: &FileOffer,
    upstream: &Upstream,
    root: Option<PathBuf>,
) -> io::Result<Unpacked> {
    let slot = Slot::reserve(ctx, offer.id, root).await?;
    let mut progress = LogProgress::receiving(offer);
    let result = slot.fill(offer, upstream, &mut progress).await;
    if result.is_err() {
        slot.discard().await;
    } else {
        slot.keep();
    }
    result
}

/// Open a stream of `offer_id` from `upstream`.
async fn open_upstream(
    ctx: &Arc<Ctx>,
    upstream: &Upstream,
    offer_id: u64,
) -> io::Result<BoxedRead> {
    open_stream(ctx, upstream, offer_id, REQ_FETCH, None).await
}

async fn open_stream(
    ctx: &Arc<Ctx>,
    upstream: &Upstream,
    offer_id: u64,
    kind: u8,
    expected: Option<String>,
) -> io::Result<BoxedRead> {
    let archive = kind != REQ_TEXT_FETCH_V1 && kind != REQ_IMAGE_FETCH_V1;
    match upstream {
        Upstream::Client {
            addr, fingerprint, ..
        } => {
            let mut stream = dial(ctx, *addr, fingerprint.clone()).await?;
            write_request(&mut stream, kind, offer_id).await?;
            check_status(&mut stream).await?;
            if archive {
                stream.expect_archive();
            }
            Ok(Box::new(stream))
        }
        Upstream::Incoming { addr } => {
            let token = tls::random_u64();
            let (tx, mut rx) = oneshot::channel();
            let push = PendingPush {
                tx,
                expected,
                archive,
            };
            ctx.pending_push.lock().expect("lock").insert(token, push);
            let _awaited = AwaitedPush { ctx, token };
            let mut result = Err(io::Error::new(
                io::ErrorKind::TimedOut,
                format!("{addr} did not connect back to push the files"),
            ));
            // DTLS is lossy: resend the pull until the push arrives.
            for _ in 0..PULL_ATTEMPTS {
                let _ = ctx.events.send(TransferEvent::SendPull {
                    addr: *addr,
                    offer_id,
                    token,
                });
                match tokio::time::timeout(PUSH_WAIT, &mut rx).await {
                    Ok(Ok(stream)) => {
                        result = Ok(stream);
                        break;
                    }
                    Ok(Err(_)) => break,
                    Err(_) => log::debug!("no push for offer {offer_id:016x} yet; resending pull"),
                }
            }
            result
        }
    }
}

/// Stops waiting for a push when dropped, also if the task waiting for it is
/// cancelled.
struct AwaitedPush<'a> {
    ctx: &'a Ctx,
    token: u64,
}

impl Drop for AwaitedPush<'_> {
    fn drop(&mut self) {
        if let Ok(mut pending) = self.ctx.pending_push.lock() {
            pending.remove(&self.token);
        }
    }
}

/// Write `offer_id` to `out`: from disk if it was copied here, otherwise
/// piped from the upstream we learned it from.
async fn serve_offer<W: AsyncWrite + Unpin>(
    ctx: &Arc<Ctx>,
    offer_id: u64,
    out: &mut W,
) -> io::Result<()> {
    let (local, relayed) = {
        let offers = ctx.offers.lock().expect("lock");
        (
            offers.local.get(&offer_id).cloned(),
            offers.relayed.get(&offer_id).cloned(),
        )
    };
    if let Some(paths) = local {
        let mut progress = LogProgress {
            label: format!("sending offer {offer_id:016x}"),
            total: 0,
            done: 0,
            last: Instant::now(),
        };
        send_local(ctx, &paths, out, &mut progress, archive::paste_link_mode()).await?;
    } else if let Some(upstream) = relayed {
        log::info!("relaying offer {offer_id:016x} from {upstream:?}");
        let mut input = open_upstream(ctx, &upstream, offer_id).await?;
        tokio::io::copy(&mut input, out).await?;
    } else {
        return Err(io::Error::new(io::ErrorKind::NotFound, "unknown offer"));
    }
    out.shutdown().await
}

/// Write files of this computer to `out`. Tells the user here if they can't
/// be read: the receiver only sees the stream end.
async fn send_local<W: AsyncWrite + Unpin>(
    ctx: &Ctx,
    paths: &[PathBuf],
    out: &mut W,
    progress: &mut dyn Progress,
    links: archive::LinkMode,
) -> io::Result<()> {
    let notices = ctx.notices(String::new());
    notices.set_subject(subject_of(paths));
    let mut out = Outgoing {
        inner: out,
        failed: false,
    };
    match archive::write_archive(paths, &mut out, progress, links).await {
        Ok(packed) => {
            if packed.skipped_links > 0 {
                notices.links_not_sent(packed.skipped_links, packed.entries > 0);
            }
            Ok(())
        }
        Err(e) => {
            // Otherwise the peer stopped or was cut off, which it knows.
            if !out.failed {
                notices.send_failed();
            }
            Err(e)
        }
    }
}

async fn dial(
    ctx: &Ctx,
    addr: SocketAddr,
    fingerprint: String,
) -> io::Result<Idle<Tracked<tokio_rustls::client::TlsStream<TcpStream>>>> {
    let peer = fingerprint.clone();
    let config = tls::client_config(&ctx.cert, fingerprint).map_err(io::Error::other)?;
    let tcp = tokio::time::timeout(CONNECT_TIMEOUT, TcpStream::connect(addr))
        .await
        .map_err(|_| {
            io::Error::new(
                io::ErrorKind::TimedOut,
                format!("connect to {addr} timed out"),
            )
        })??;
    let _ = tcp.set_nodelay(true);
    let name = rustls::pki_types::ServerName::try_from(tls::SERVER_NAME).expect("static name");
    let handshake = TlsConnector::from(config).connect(name, tcp);
    let stream = tokio::time::timeout(ctx.limits.read, handshake).await??;
    Ok(ctx.track(stream, &peer))
}

async fn write_request<W: AsyncWrite + Unpin>(w: &mut W, kind: u8, id: u64) -> io::Result<()> {
    w.write_all(STREAM_MAGIC).await?;
    w.write_u8(kind).await?;
    w.write_u64(id).await?;
    w.flush().await
}

async fn check_status<R: AsyncRead + Unpin>(r: &mut R) -> io::Result<()> {
    match r.read_u8().await? {
        STATUS_OK => Ok(()),
        STATUS_UNKNOWN => Err(io::Error::new(
            io::ErrorKind::NotFound,
            "peer no longer has the offer",
        )),
        STATUS_DENIED => Err(failure::error(failure::Reason::PeerRefused)),
        other => Err(io::Error::other(format!("unexpected status {other}"))),
    }
}

/// Handle one inbound TLS connection: a FETCH from a peer that dials us,
/// or a PUSH answering one of our pulls.
async fn serve_connection(ctx: Arc<Ctx>, acceptor: TlsAcceptor, tcp: TcpStream) -> io::Result<()> {
    let _ = tcp.set_nodelay(true);
    let stream = tokio::time::timeout(ctx.limits.read, acceptor.accept(tcp)).await??;
    let fingerprint = stream
        .get_ref()
        .1
        .peer_certificates()
        .and_then(|c| c.first())
        .map(|c| crate::crypto::generate_fingerprint(c))
        .ok_or_else(|| io::Error::other("peer presented no certificate"))?;
    let mut stream = ctx.track(stream, &fingerprint);
    let mut magic = [0u8; 8];
    stream.read_exact(&mut magic).await?;
    if &magic != STREAM_MAGIC {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "bad request magic",
        ));
    }
    let kind = stream.read_u8().await?;
    let id = stream.read_u64().await?;
    match kind {
        #[cfg(any(target_os = "macos", windows))]
        REQ_DRAG_FETCH_V1 => {
            let allowed = ctx
                .authorized
                .read()
                .unwrap()
                .get(&fingerprint)
                .is_some_and(|peer| peer.file_send);
            let source = allowed
                .then(|| ctx.drags.lock().unwrap().take(id, &fingerprint))
                .flatten();
            let Some(source) = source else {
                stream.write_u8(STATUS_DENIED).await?;
                return stream.flush().await;
            };
            stream.write_u8(STATUS_OK).await?;
            stream.flush().await?;
            drag::serve(&ctx, source, &mut stream).await
        }
        REQ_FETCH => {
            // Only peers we send files to may fetch our files.
            let allowed = ctx
                .authorized
                .read()
                .expect("lock")
                .get(&fingerprint)
                .is_some_and(|p| p.file_send);
            let known = {
                let offers = ctx.offers.lock().expect("lock");
                offers.local.contains_key(&id) || offers.relayed.contains_key(&id)
            };
            let status = match (allowed, known) {
                (false, _) => STATUS_DENIED,
                (true, false) => STATUS_UNKNOWN,
                (true, true) => STATUS_OK,
            };
            stream.write_u8(status).await?;
            stream.flush().await?;
            if status != STATUS_OK {
                return Ok(());
            }
            log::info!(
                "serving offer {id:016x} to {}",
                &fingerprint[..fingerprint.len().min(8)]
            );
            serve_offer(&ctx, id, &mut stream).await
        }
        REQ_PUSH => {
            let waiter = {
                let mut pending = ctx.pending_push.lock().expect("lock");
                if pending
                    .get(&id)
                    .is_some_and(|p| p.expected.as_ref().is_none_or(|fp| fp == &fingerprint))
                {
                    pending.remove(&id)
                } else {
                    None
                }
            };
            let Some(waiter) = waiter else {
                stream.write_u8(STATUS_UNKNOWN).await?;
                return stream.flush().await;
            };
            stream.write_u8(STATUS_OK).await?;
            stream.flush().await?;
            if waiter.archive {
                stream.expect_archive();
            }
            let _ = waiter.tx.send(Box::new(stream));
            Ok(())
        }
        REQ_WALLPAPER_V1 => wallpaper::serve(&ctx, &fingerprint, id, &mut stream).await,
        REQ_TEXT_FETCH_V1 => text::serve(&ctx, &fingerprint, id, &mut stream).await,
        REQ_IMAGE_FETCH_V1 => image::serve(&ctx, &fingerprint, id, &mut stream).await,
        other => Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("unknown request kind {other}"),
        )),
    }
}

#[cfg(test)]
mod tests {
    #[cfg(target_os = "macos")]
    use super::paste::run_download;
    use super::*;
    use roamkey_ipc::IncomingPeerConfig;

    #[tokio::test]
    async fn dual_stack_listener_takes_v4_and_v6() {
        let listener = listen_dual_stack(0).expect("listen");
        let port = listener.local_addr().unwrap().port();
        assert_ne!(port, 0);
        let v4 = TcpStream::connect(("127.0.0.1", port));
        let (accepted, client) = tokio::join!(listener.accept(), v4);
        client.expect("IPv4 connect");
        let (_, peer) = accepted.unwrap();
        assert!(peer.ip().to_canonical().is_ipv4());
        // Skip the IPv6 half where ::1 is unavailable.
        if let Ok(client) = TcpStream::connect(("::1", port)).await {
            let (_, peer) = listener.accept().await.unwrap();
            assert!(peer.ip().is_ipv6());
            drop(client);
        }
    }

    pub(super) fn cert() -> Certificate {
        Certificate::generate_self_signed(["ignored".to_owned()]).unwrap()
    }

    pub(super) fn fp(cert: &Certificate) -> String {
        crate::crypto::certificate_fingerprint(cert)
    }

    /// Peers authorized on a node, with their `file_send` flag. The
    /// clipboard gates stay off: files must not depend on them.
    pub(super) fn authorized(peers: &[(&Certificate, bool)]) -> AuthorizedPeers {
        authorized_with(
            &peers
                .iter()
                .map(|(c, send)| (*c, false, *send))
                .collect::<Vec<_>>(),
        )
    }

    /// Peers with explicit `(clipboard_send, file_send)` flags.
    pub(super) fn authorized_with(peers: &[(&Certificate, bool, bool)]) -> AuthorizedPeers {
        let map = peers
            .iter()
            .map(|(c, clipboard_send, file_send)| {
                let config = IncomingPeerConfig {
                    clipboard_send: *clipboard_send,
                    file_send: *file_send,
                    ..Default::default()
                };
                (fp(c), config)
            })
            .collect();
        Arc::new(std::sync::RwLock::new(map))
    }

    pub(super) async fn node(
        cert: &Certificate,
        authorized: AuthorizedPeers,
    ) -> (Arc<Ctx>, UnboundedReceiver<TransferEvent>, SocketAddr) {
        node_with(
            cert,
            authorized,
            IdleLimits::default(),
            Output::captured().0,
        )
        .await
    }

    pub(super) async fn node_with(
        cert: &Certificate,
        authorized: AuthorizedPeers,
        limits: IdleLimits,
        out: Output,
    ) -> (Arc<Ctx>, UnboundedReceiver<TransferEvent>, SocketAddr) {
        node_with_text(cert, authorized, limits, out, Default::default()).await
    }

    pub(super) async fn node_with_text(
        cert: &Certificate,
        authorized: AuthorizedPeers,
        limits: IdleLimits,
        out: Output,
        text: text::State,
    ) -> (Arc<Ctx>, UnboundedReceiver<TransferEvent>, SocketAddr) {
        let (ctx, rx) = Ctx::new(cert.clone(), authorized.clone(), limits, out, text);
        let acceptor = TlsAcceptor::from(tls::server_config(cert, authorized).unwrap());
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(accept_loop(listener, ctx.clone(), acceptor));
        (ctx, rx, addr)
    }

    pub(super) fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "roamkey-xfer-{name}-{}-{}",
            std::process::id(),
            tls::random_u64()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// A source directory with one file, registered as a local offer.
    pub(super) fn share(ctx: &Ctx, contents: &[u8]) -> (u64, PathBuf) {
        let src = scratch("src");
        let file = src.join("payload.bin");
        std::fs::write(&file, contents).unwrap();
        let id = tls::random_u64();
        let mut offers = ctx.offers.lock().unwrap();
        offers.local.insert(id, Arc::new(vec![file]));
        offers.remember(id);
        (id, src)
    }

    async fn receive(mut stream: BoxedRead) -> io::Result<Vec<u8>> {
        let dest = scratch("dest");
        let result = archive::read_archive(&mut stream, &dest, &mut ()).await;
        let data = result.as_ref().map(|got| std::fs::read(&got.roots[0]));
        let _ = std::fs::remove_dir_all(&dest);
        let data = data.ok();
        assert_eq!(result?.roots, vec![dest.join("payload.bin")]);
        data.expect("complete")
    }

    #[tokio::test]
    async fn fetch_streams_a_local_offer_over_tls() {
        let (a, b) = (cert(), cert());
        let (ctx_a, _rx_a, addr_a) = node(&a, authorized(&[(&b, true)])).await;
        let (ctx_b, _rx_b, _) = node(&b, authorized(&[])).await;
        let payload: Vec<u8> = (0..3_000_000u32).map(|i| i as u8).collect();
        let (id, src) = share(&ctx_a, &payload);

        let upstream = Upstream::Client {
            addr: addr_a,
            fingerprint: fp(&a),
        };
        let stream = open_upstream(&ctx_b, &upstream, id).await.unwrap();
        assert_eq!(receive(stream).await.unwrap(), payload);

        // Unknown offers are refused cleanly.
        let err = open_upstream(&ctx_b, &upstream, id ^ 1)
            .await
            .err()
            .unwrap();
        assert_eq!(err.kind(), io::ErrorKind::NotFound);
        let _ = std::fs::remove_dir_all(src);
    }

    #[tokio::test]
    async fn fetch_follows_file_send_not_clipboard_send() {
        let (a, b) = (cert(), cert());
        let upstream = |addr| Upstream::Client {
            addr,
            fingerprint: fp(&a),
        };

        // Files off, clipboard on: the fetch is refused.
        let (ctx_a, _rx_a, addr_a) = node(&a, authorized_with(&[(&b, true, false)])).await;
        let (ctx_b, _rx_b, _) = node(&b, authorized(&[])).await;
        let (id, src) = share(&ctx_a, b"files off");
        let err = open_upstream(&ctx_b, &upstream(addr_a), id)
            .await
            .err()
            .unwrap();
        assert_eq!(err.kind(), io::ErrorKind::PermissionDenied);
        let _ = std::fs::remove_dir_all(src);

        // Clipboard off, files on: the fetch succeeds.
        let (ctx_a, _rx_a, addr_a) = node(&a, authorized_with(&[(&b, false, true)])).await;
        let (id, src) = share(&ctx_a, b"files on");
        let stream = open_upstream(&ctx_b, &upstream(addr_a), id).await.unwrap();
        assert_eq!(receive(stream).await.unwrap(), b"files on");
        let _ = std::fs::remove_dir_all(src);
    }

    #[tokio::test]
    async fn abort_peer_stops_only_that_peers_transfers() {
        let (a, b, c) = (cert(), cert(), cert());
        let (ctx_a, _rx_a, addr_a) = node(&a, authorized(&[(&b, true)])).await;
        let (ctx_b, _rx_b, _) = node(&b, authorized(&[])).await;
        let payload: Vec<u8> = (0..3_000_000u32).map(|i| i as u8).collect();
        let (id, src) = share(&ctx_a, &payload);
        let upstream = Upstream::Client {
            addr: addr_a,
            fingerprint: fp(&a),
        };
        // A download from a is under way on b...
        let from_a = open_upstream(&ctx_b, &upstream, id).await.unwrap();
        // ...next to a transfer with another peer, c.
        let (near, mut far) = tokio::io::duplex(64);
        let mut with_c = ctx_b.track(near, &fp(&c));

        // Matched in normalized form, like the fingerprints from config.
        let aborted = ctx_b.streams.lock().unwrap().abort(&fp(&a).to_uppercase());
        assert_eq!(aborted, 1);
        assert!(receive(from_a).await.is_err());

        with_c.write_all(b"still here").await.unwrap();
        let mut got = [0u8; 10];
        far.read_exact(&mut got).await.unwrap();
        assert_eq!(&got, b"still here");
        assert_eq!(ctx_b.streams.lock().unwrap().abort(&fp(&a)), 0);

        // A stream unregisters itself when it ends.
        drop(with_c);
        assert!(ctx_b.streams.lock().unwrap().streams.is_empty());
        let _ = std::fs::remove_dir_all(src);
    }

    #[tokio::test]
    async fn a_stream_counts_as_a_transfer_unless_it_is_brief() {
        let registry: Arc<Mutex<ActiveStreams>> = Default::default();
        let (near, _far) = tokio::io::duplex(64);
        let stream = Tracked::new(near, "aa:bb", registry.clone());
        let now = Instant::now();
        assert!(!registry.lock().unwrap().transferring(now));
        assert!(registry.lock().unwrap().transferring(now + BRIEF));
        drop(stream);
        assert!(!registry.lock().unwrap().transferring(now + BRIEF));
    }

    #[tokio::test]
    async fn aborted_stream_fails_pending_reads_and_writes() {
        let registry: Arc<Mutex<ActiveStreams>> = Default::default();
        let (near, _far) = tokio::io::duplex(64);
        let mut stream = Tracked::new(near, "AA:BB", registry.clone());
        let (other, _other_far) = tokio::io::duplex(64);
        let _other = Tracked::new(other, "cc:dd", registry.clone());
        // A read waiting for data is woken by the abort.
        let reader = async {
            let mut buf = [0u8; 1];
            stream.read(&mut buf).await
        };
        let abort = async {
            tokio::task::yield_now().await;
            registry.lock().unwrap().abort("aa:bb")
        };
        let (read, aborted) = tokio::join!(reader, abort);
        assert_eq!(aborted, 1);
        assert_eq!(read.unwrap_err().kind(), io::ErrorKind::ConnectionAborted);
        assert_eq!(
            stream.write_all(b"x").await.unwrap_err().kind(),
            io::ErrorKind::ConnectionAborted
        );
        assert_eq!(registry.lock().unwrap().streams.len(), 1);
    }

    #[test]
    fn unsupported_device_keeps_offer_for_relay_without_arming_paste() {
        use input_event::{Event, KeyboardEvent};
        use paste_filter::{PasteFilter, PasteKey};

        let upstream = Upstream::Incoming {
            addr: "192.0.2.1:4252".parse().unwrap(),
        };
        let mut offers = Offers::default();
        let outcome = offers.register_remote(7, upstream.clone(), false);
        assert_eq!(outcome, RemoteOffer::Unsupported { first: true });
        // Still relayable for a peer that pulls through this device.
        assert!(offers.relayed.contains_key(&7));
        // The same offer arriving over another route is not new.
        assert_eq!(
            offers.register_remote(7, upstream.clone(), false),
            RemoteOffer::Unsupported { first: false }
        );
        assert_eq!(
            offers.register_remote(8, upstream.clone(), false),
            RemoteOffer::Unsupported { first: true }
        );
        // Supported devices arm the paste.
        assert_eq!(
            offers.register_remote(9, upstream.clone(), true),
            RemoteOffer::Armed
        );
        // Our own offer coming back is ignored.
        offers.local.insert(10, Arc::new(vec![]));
        assert_eq!(
            offers.register_remote(10, upstream, false),
            RemoteOffer::Ignored
        );

        // Not armed ⇒ a forwarded ⌘V passes through to the focused app.
        let key = |key, state| {
            Event::Keyboard(KeyboardEvent::Key {
                time: 0,
                key,
                state,
            })
        };
        let mut filter = PasteFilter::default();
        assert_eq!(filter.classify(&key(125, 1), false), PasteKey::Pass);
        assert_eq!(filter.classify(&key(47, 1), false), PasteKey::Pass);
        assert_eq!(filter.classify(&key(47, 0), false), PasteKey::Pass);
    }

    #[test]
    fn file_transfer_support_follows_the_drag_capability() {
        assert!(!peer_supports_file_transfer(0));
        assert!(peer_supports_file_transfer(CAP_FILE_DRAG_V1));
        assert!(!peer_supports_file_transfer(
            roamkey_proto::CAP_ATOMIC_HANDOVER | roamkey_proto::CAP_TRANSACTIONAL_HANDOVER
        ));
        assert_eq!(
            local_file_transfer_supported(),
            cfg!(any(target_os = "macos", windows)),
            "macOS and Windows advertise file transfer"
        );
    }

    #[tokio::test]
    async fn fetch_requires_file_send_and_a_pinned_server() {
        let (a, b, impostor) = (cert(), cert(), cert());
        let (ctx_a, _rx_a, addr_a) = node(&a, authorized(&[(&b, false)])).await;
        let (ctx_b, _rx_b, _) = node(&b, authorized(&[])).await;
        let (id, src) = share(&ctx_a, b"secret");

        let denied = Upstream::Client {
            addr: addr_a,
            fingerprint: fp(&a),
        };
        let err = open_upstream(&ctx_b, &denied, id).await.err().unwrap();
        assert_eq!(err.kind(), io::ErrorKind::PermissionDenied);

        let wrong_pin = Upstream::Client {
            addr: addr_a,
            fingerprint: fp(&impostor),
        };
        assert!(open_upstream(&ctx_b, &wrong_pin, id).await.is_err());
        let _ = std::fs::remove_dir_all(src);
    }

    /// Cancelling a transfer drops the task that waits for the push.
    #[tokio::test]
    async fn an_abandoned_wait_for_a_push_leaves_nothing_behind() {
        let (ctx, mut requests, addr) = node(&cert(), authorized(&[])).await;
        let waiting = {
            let ctx = ctx.clone();
            tokio::spawn(async move {
                let upstream = Upstream::Incoming { addr };
                open_upstream(&ctx, &upstream, 7).await.map(|_| ())
            })
        };
        assert!(matches!(
            requests.recv().await,
            Some(TransferEvent::SendPull { .. })
        ));
        assert_eq!(ctx.pending_push.lock().unwrap().len(), 1);
        waiting.abort();
        assert!(waiting.await.unwrap_err().is_cancelled());
        assert!(ctx.pending_push.lock().unwrap().is_empty());
    }

    /// right -> hub -> mini: the hub dials both. Mini pastes an offer that
    /// originated on right; it asks the hub to push, and the hub pipes a
    /// fetch from right into that push.
    #[tokio::test]
    async fn pull_is_relayed_through_the_dialing_hub() {
        let (right, hub, mini) = (cert(), cert(), cert());
        let (ctx_right, _rx_right, addr_right) = node(&right, authorized(&[(&hub, true)])).await;
        let (ctx_hub, _rx_hub, addr_hub) = node(&hub, authorized(&[])).await;
        let (ctx_mini, mut rx_mini, addr_mini) = node(&mini, authorized(&[(&hub, true)])).await;
        let payload = vec![42u8; 700_000];
        let (id, src) = share(&ctx_right, &payload);
        {
            let mut offers = ctx_hub.offers.lock().unwrap();
            offers.relayed.insert(
                id,
                Upstream::Client {
                    addr: addr_right,
                    fingerprint: fp(&right),
                },
            );
            offers.remember(id);
        }

        // Stand in for the two services: deliver mini's DTLS pull to the
        // hub, which dials mini back.
        let hub_ctx = ctx_hub.clone();
        let mini_fp = fp(&mini);
        tokio::spawn(async move {
            while let Some(event) = rx_mini.recv().await {
                if let TransferEvent::SendPull {
                    offer_id, token, ..
                } = event
                {
                    push(&hub_ctx, addr_mini, mini_fp.clone(), offer_id, token)
                        .await
                        .unwrap();
                }
            }
        });

        let upstream = Upstream::Incoming { addr: addr_hub };
        let stream = open_upstream(&ctx_mini, &upstream, id).await.unwrap();
        assert_eq!(receive(stream).await.unwrap(), payload);
        assert!(ctx_mini.pending_push.lock().unwrap().is_empty());
        let _ = std::fs::remove_dir_all(src);
    }

    #[cfg(any(target_os = "macos", windows))]
    #[tokio::test]
    async fn drag_directly_between_paired_macs_in_both_directions_once() {
        use drag::{Source, Target};
        let (a, b) = (cert(), cert());
        let (left, _, left_addr) = node(&a, authorized(&[(&b, true)])).await;
        let (right, _, right_addr) = node(&b, authorized(&[(&a, true)])).await;
        let l = tempfile::tempdir().unwrap();
        let r = tempfile::tempdir().unwrap();
        std::fs::write(l.path().join("往返.txt"), b"original").unwrap();
        for (source, receiver, addr, sender_fp, receiver_fp, src, dest) in [
            (&left, &right, left_addr, fp(&a), fp(&b), l.path(), r.path()),
            (
                &right,
                &left,
                right_addr,
                fp(&b),
                fp(&a),
                r.path(),
                l.path(),
            ),
        ] {
            let id = source
                .drags
                .lock()
                .unwrap()
                .insert(receiver_fp, Source::Local(vec![src.join("往返.txt")]));
            let from = Upstream::Client {
                addr,
                fingerprint: sender_fp,
            };
            let (notices, _) = Notices::captured("peer");
            let receive = || {
                drag::receive_into(
                    receiver,
                    id,
                    &from,
                    None,
                    Target::Folder(dest.into()),
                    &notices,
                )
            };
            receive().await.unwrap();
            assert_eq!(
                receive().await.unwrap_err().kind(),
                io::ErrorKind::PermissionDenied
            );
            assert_eq!(std::fs::read(src.join("往返.txt")).unwrap(), b"original");
        }
        assert_eq!(
            std::fs::read(l.path().join("往返 (1).txt")).unwrap(),
            b"original"
        );
        assert_eq!(std::fs::read_dir(l.path()).unwrap().count(), 2);
        assert_eq!(std::fs::read_dir(r.path()).unwrap().count(), 1);
    }

    #[cfg(any(target_os = "macos", windows))]
    #[tokio::test]
    async fn drag_three_macs_via_controller_without_touching_clipboard() {
        use drag::{Source, Target};
        let (left, hub, right) = (cert(), cert(), cert());
        let (l, _, left_addr) = node(&left, authorized(&[(&hub, true)])).await;
        let (h, _, hub_addr) = node(&hub, authorized(&[])).await;
        let (r, mut requests, right_addr) = node(&right, authorized(&[(&hub, false)])).await;
        let root = tempfile::tempdir().unwrap();
        let src = root.path().join("资料");
        std::fs::create_dir(&src).unwrap();
        let data = vec![42u8; 600_001];
        std::fs::write(src.join("跨屏.txt"), &data).unwrap();
        let extra = root.path().join("第二个文件");
        std::fs::write(&extra, b"hello").unwrap();
        let id = l
            .drags
            .lock()
            .unwrap()
            .insert(fp(&hub), Source::Local(vec![src.clone(), extra]));
        let upstream = Upstream::Client {
            addr: left_addr,
            fingerprint: fp(&left),
        };
        let relay = h.drags.lock().unwrap().insert(
            fp(&right),
            Source::Relay {
                offer_id: id,
                upstream,
            },
        );
        let dest = tempfile::tempdir().unwrap();
        let expected = fp(&hub);
        let task = tokio::spawn(async move {
            let Some(TransferEvent::SendPull {
                offer_id, token, ..
            }) = requests.recv().await
            else {
                panic!("缺少文件请求")
            };
            assert_eq!(offer_id, relay);
            let source = h.drags.lock().unwrap().take(offer_id, &fp(&right)).unwrap();
            drag::push_drag_stream(&h, right_addr, fp(&right), token, source)
                .await
                .unwrap();
        });
        drag::receive_into(
            &r,
            relay,
            &Upstream::Incoming { addr: hub_addr },
            Some(expected),
            Target::Folder(dest.path().into()),
            &Notices::captured("hub").0,
        )
        .await
        .unwrap();
        task.await.unwrap();
        assert_eq!(
            std::fs::read(dest.path().join("资料/跨屏.txt")).unwrap(),
            data
        );
        assert_eq!(std::fs::read(src.join("跨屏.txt")).unwrap(), data);
        assert_eq!(
            std::fs::read(dest.path().join("第二个文件")).unwrap(),
            b"hello"
        );
        assert!(r.pending_push.lock().unwrap().is_empty());
        assert!(r.offers.lock().unwrap().order.is_empty());
    }

    #[cfg(any(target_os = "macos", windows))]
    #[tokio::test]
    async fn drag_requires_permission_and_incomplete_stream_leaves_no_files() {
        let (src, receiver) = (cert(), cert());
        let (sender, _, addr) = node(&src, authorized(&[(&receiver, false)])).await;
        let (sink, _, _) = node(&receiver, authorized(&[])).await;
        let dest = tempfile::tempdir().unwrap();
        let root = tempfile::tempdir().unwrap();
        let good = root.path().join("first");
        std::fs::write(&good, b"first").unwrap();
        let id = sender.drags.lock().unwrap().insert(
            fp(&receiver),
            drag::Source::Local(vec![good, root.path().join("missing")]),
        );
        let from = Upstream::Client {
            addr,
            fingerprint: fp(&src),
        };
        let (notices, _) = Notices::captured("peer");
        let run = || {
            drag::receive_into(
                &sink,
                id,
                &from,
                None,
                drag::Target::Folder(dest.path().into()),
                &notices,
            )
        };
        assert_eq!(
            run().await.unwrap_err().kind(),
            io::ErrorKind::PermissionDenied
        );
        sender
            .authorized
            .write()
            .unwrap()
            .get_mut(&fp(&receiver))
            .unwrap()
            .file_send = true;
        assert!(run().await.is_err());
        assert_eq!(std::fs::read_dir(dest.path()).unwrap().count(), 0);
    }

    #[test]
    fn offers_are_bounded() {
        let mut offers = Offers::default();
        for id in 0..(MAX_OFFERS as u64 + 3) {
            offers.local.insert(id, Arc::new(vec![]));
            offers.remember(id);
        }
        assert_eq!(offers.local.len(), MAX_OFFERS);
        assert!(!offers.local.contains_key(&0));
        assert!(offers.local.contains_key(&(MAX_OFFERS as u64 + 2)));
    }

    #[test]
    fn notices_carry_the_category_and_count() {
        let (notices, seen) = Notices::captured("mac");
        notices.failed(&io::ErrorKind::UnexpectedEof.into());
        notices.set_subject(subject_of(&["/d/a b.txt".into()]));
        notices.failed(&failure::error(failure::Reason::PathTooLong));
        notices.set_subject(subject_of(&["/d/a".into(), "/d/b".into()]));
        notices.failed(&io::ErrorKind::StorageFull.into());
        let rename = names::Rename {
            from: "a?".into(),
            to: "a_".into(),
        };
        notices.delivered(1, &[rename], 0);
        let seen = seen.lock().unwrap();
        for (text, part) in seen.texts.iter().zip([
            "the files: the connection to \u{201c}mac\u{201d}",
            "\u{201c}a b.txt\u{201d}: the destination path",
            "2 items: this computer is out of space",
            "a? \u{2192} a_",
        ]) {
            assert!(text.contains(part), "{text}");
        }
        assert_eq!(seen.texts.len(), 4);
        assert_eq!(
            seen.records[6..],
            [
                TestRecord::Delivered {
                    count: 1,
                    renamed: 1,
                    skipped_links: 0
                },
                TestRecord::Notice {
                    kind: "renamed",
                    count: None,
                    listed: Some(1),
                    more: Some(0),
                    lang: "en"
                }
            ]
        );
        let long = subject_of(&["长".repeat(100).into()]);
        let Subject::Named(long) = long else {
            panic!("{long:?}")
        };
        assert_eq!(long.chars().count(), 40);
    }

    pub(super) const SHORT: IdleLimits = IdleLimits {
        read: Duration::from_millis(300),
        first: Duration::from_millis(900),
        write: Duration::from_millis(1500),
    };

    async fn ms(ms: u64) {
        tokio::time::sleep(Duration::from_millis(ms)).await;
    }

    #[test]
    fn slow_receivers_and_first_data_get_more_time() {
        let limits = IdleLimits::default();
        assert_eq!(limits.read, Duration::from_secs(30));
        assert!(limits.first > limits.read && limits.write > limits.read);
    }

    #[tokio::test]
    async fn silence_is_a_lost_connection_but_slowness_is_not() {
        let (near, mut far) = tokio::io::duplex(64);
        let mut near = Idle::new(near, SHORT);
        let mut buf = [0u8; 1];
        let feed = tokio::spawn(async move {
            for _ in 0..5 {
                ms(100).await;
                far.write_all(b"x").await.unwrap();
            }
            far
        });
        for _ in 0..5 {
            near.read_exact(&mut buf).await.unwrap();
        }
        let mut far = feed.await.unwrap();
        // Busy with something else, not waiting for the peer.
        ms(500).await;
        far.write_all(b"y").await.unwrap();
        near.read_exact(&mut buf).await.unwrap();
        ms(500).await;
        let start = Instant::now();
        let e = near.read_exact(&mut buf).await.unwrap_err();
        assert_eq!(failure::classify(&e), FailureKind::ConnectionLost);
        assert!(start.elapsed() >= SHORT.read);
    }

    #[tokio::test]
    async fn an_archive_may_start_late() {
        let (near, mut far) = tokio::io::duplex(64);
        let mut near = Idle::new(near, SHORT);
        near.expect_archive();
        let feed = tokio::spawn(async move {
            ms(500).await;
            far.write_all(b"x").await.unwrap();
            far
        });
        let mut buf = [0u8; 1];
        near.read_exact(&mut buf).await.unwrap();
        let _far = feed.await.unwrap();
        // Only the start.
        let start = Instant::now();
        assert!(near.read_exact(&mut buf).await.is_err());
        assert!(start.elapsed() < SHORT.first);
    }

    /// source -> relay -> receiver, whose disk stalls for longer than the
    /// limit for reads. Neither connection is to blame.
    #[tokio::test]
    async fn a_slow_receiver_does_not_time_out_a_relay() {
        let (source, relay_in) = tokio::io::duplex(1024);
        let (relay_out, receiver) = tokio::io::duplex(1024);
        let [mut source, mut relay_in, mut relay_out, mut receiver] =
            [source, relay_in, relay_out, receiver].map(|s| Idle::new(s, SHORT));
        let data = vec![7u8; 100_000];
        let sent = data.clone();
        let sender = tokio::spawn(async move {
            source.write_all(&sent).await?;
            source.shutdown().await
        });
        let relay = tokio::spawn(async move {
            tokio::io::copy(&mut relay_in, &mut relay_out).await?;
            relay_out.shutdown().await
        });
        let mut got = vec![0u8; 5000];
        receiver.read_exact(&mut got).await.unwrap();
        ms(700).await;
        receiver.read_to_end(&mut got).await.unwrap();
        assert_eq!(got, data);
        sender.await.unwrap().unwrap();
        relay.await.unwrap().unwrap();
    }

    #[tokio::test]
    async fn a_receiver_that_stopped_for_good_ends_the_sender() {
        let (near, _far) = tokio::io::duplex(8);
        let mut near = Idle::new(near, SHORT);
        let start = Instant::now();
        let e = near.write_all(&[0; 100]).await.unwrap_err();
        assert_eq!(e.kind(), io::ErrorKind::TimedOut);
        assert!(start.elapsed() >= SHORT.write);
    }

    /// Records what would have happened to the real desktop.
    #[derive(Default)]
    struct FakeDesktop {
        calls: Vec<&'static str>,
        write_fails: bool,
    }

    impl PasteDesktop for FakeDesktop {
        fn write(&mut self, _: &[PathBuf]) -> Result<(), String> {
            self.calls.push("write");
            if self.write_fails {
                return Err("busy".into());
            }
            Ok(())
        }
        fn paste(&mut self) -> Result<(), String> {
            self.calls.push("paste");
            Ok(())
        }
    }

    /// What `target` does with one file, on the desktop and in the L11 log.
    fn publish_one(
        target: ClipboardTarget,
        paste: bool,
        write_fails: bool,
    ) -> (Vec<&'static str>, Vec<TestRecord>) {
        let (notices, seen) = Notices::captured("mac");
        let files = StagedFiles {
            paths: vec!["/cache/报告 1.txt".into()],
            paste,
            notices,
        };
        let mut desktop = FakeDesktop {
            write_fails,
            ..Default::default()
        };
        publish_staged(&Default::default(), 0, &target, &mut desktop, files);
        let records = std::mem::take(&mut seen.lock().unwrap().records);
        (desktop.calls, records)
    }

    fn notice(kind: &'static str) -> TestRecord {
        TestRecord::Notice {
            kind,
            count: None,
            listed: None,
            more: None,
            lang: "en",
        }
    }

    #[test]
    fn a_notice_is_in_the_language_of_the_moment_it_is_sent() {
        let (notices, seen) = Notices::captured("mac");
        // Sent from whatever thread the transfer runs on.
        std::thread::scope(|s| {
            for lang in Language::ALL {
                seen.lock().unwrap().lang = Some(lang);
                s.spawn(|| notices.failed(&io::ErrorKind::StorageFull.into()))
                    .join()
                    .unwrap();
                let mut seen = seen.lock().unwrap();
                let text = failure::failure_text(
                    &io::ErrorKind::StorageFull.into(),
                    "mac",
                    &Subject::Unknown,
                    lang,
                );
                assert_eq!(seen.texts.pop(), Some(text));
                let Some(TestRecord::Notice { lang: tag, .. }) = seen.records.last() else {
                    panic!("{:?}", seen.records)
                };
                assert_eq!(*tag, lang.tag());
            }
        });
    }

    #[test]
    fn what_arrives_names_a_transfer_that_was_not_known_before() {
        let (notices, seen) = Notices::captured("mac");
        notices.receiving(None, None);
        notices.receiving(Some(named("a.txt")), None);
        notices.set_subject(Subject::Count(2));
        notices.receiving(Some(named("a.txt")), None);
        for (text, what) in
            seen.lock()
                .unwrap()
                .texts
                .iter()
                .zip(["the files", "\u{201c}a.txt\u{201d}", "2 items"])
        {
            assert_eq!(
                *text,
                format!("Receiving {what} from \u{201c}mac\u{201d}\u{2026}")
            );
        }
    }

    #[test]
    fn l04_wins_over_l10_which_wins_over_the_system() {
        use ClipboardTarget::*;
        let choose = ClipboardTarget::choose;
        assert_eq!(choose(true, Some("/d".into())), Disabled);
        assert_eq!(choose(true, None), Disabled);
        assert_eq!(choose(false, Some("/d".into())), Fake("/d".into()));
        assert_eq!(choose(false, Some("".into())), System);
        assert_eq!(choose(false, None), System);
    }

    #[test]
    fn test_clipboards_never_reach_the_desktop() {
        let dir = scratch("fake-clipboard").join("new");
        for paste in [true, false] {
            let (calls, records) = publish_one(ClipboardTarget::Fake(dir.clone()), paste, true);
            assert!(calls.is_empty());
            let expected = if paste {
                TestRecord::PasteReplayed
            } else {
                notice("paste_ready")
            };
            assert_eq!(records, [expected]);
            let files = std::fs::read_to_string(dir.join("files")).unwrap();
            assert_eq!(files, "/cache/报告 1.txt\n");
        }
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);
        let (calls, records) = publish_one(ClipboardTarget::Disabled, true, false);
        assert!(calls.is_empty() && records.is_empty());
        let _ = std::fs::remove_dir_all(dir.parent().unwrap());
    }

    #[test]
    fn the_paste_key_is_replayed_only_after_writing_worked() {
        let publish = |paste, fails| publish_one(ClipboardTarget::System, paste, fails);
        let (calls, records) = publish(true, false);
        assert_eq!(calls, ["write", "paste"]);
        assert_eq!(records, [TestRecord::PasteReplayed]);
        let (calls, records) = publish(false, false);
        assert_eq!(calls, ["write"]);
        assert_eq!(records, [notice("paste_ready")]);
        let (calls, records) = publish(true, true);
        assert_eq!(calls, ["write"]);
        assert_eq!(records.last(), Some(&notice("failed")));
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn pasted_files_can_be_shown() {
        let transfers = transfers::Transfers::default();
        let publish = |paste| {
            let (notices, _) = Notices::captured("mac");
            let notices = notices.shown_in(&transfers, std::time::Instant::now());
            // Shown in any case, because there is something to tell.
            notices.differences(1, &[], 1);
            let paths = vec![PathBuf::from("/cache/a.txt")];
            let files = StagedFiles {
                paths,
                paste,
                notices,
            };
            let mut desktop = FakeDesktop::default();
            let target = ClipboardTarget::System;
            publish_staged(&Default::default(), 0, &target, &mut desktop, files);
            transfers.files_of_last_row()
        };
        assert_eq!(publish(true), [PathBuf::from("/cache/a.txt")]);
        assert!(publish(false).is_empty());
    }

    pub(super) fn file_offer(id: u64) -> FileOffer {
        FileOffer {
            id,
            total_bytes: 1,
            file_count: 1,
            names: vec!["payload.bin".into()],
        }
    }

    #[test]
    fn pasting_is_automatic_only_while_the_user_waits() {
        let end = |seconds, roots: &[&str], skipped_links| {
            let (notices, seen) = Notices::captured("mac");
            let unpacked = Unpacked {
                roots: roots.iter().map(PathBuf::from).collect(),
                skipped_links,
                ..Default::default()
            };
            let event = conclude_download(1, unpacked, Duration::from_secs(seconds), notices);
            let records = std::mem::take(&mut seen.lock().unwrap().records);
            (event, records)
        };
        for (seconds, expected) in [(14, true), (15, false)] {
            let (event, records) = end(seconds, &["/a"], 0);
            let TransferEvent::Staged { files, .. } = event else {
                panic!("{event:?}")
            };
            assert_eq!(files.paste, expected);
            assert_eq!(records.len(), 1);
        }
        // Only links: a notice about them, but no clipboard and no paste.
        let (event, records) = end(1, &[], 2);
        assert!(matches!(event, TransferEvent::Failed { offer_id: 1 }));
        let links = TestRecord::Notice {
            kind: "links_skipped",
            count: Some(2),
            listed: None,
            more: None,
            lang: "en",
        };
        assert!(matches!(records[0], TestRecord::Delivered { count: 0, .. }));
        assert_eq!(records[1..], [links]);
        let (event, records) = end(1, &[], 0);
        assert!(matches!(event, TransferEvent::Failed { .. }));
        assert_eq!(records.last(), Some(&notice("failed")));
    }

    /// Without a runtime: nothing can be transferred.
    fn idle_transfer() -> (FileTransfer, Arc<Mutex<Captured>>) {
        let (out, seen) = Output::captured();
        let (ctx, event_rx) = Ctx::new(
            cert(),
            authorized(&[]),
            Default::default(),
            out,
            Default::default(),
        );
        (transfer_with(ctx, event_rx, None), seen)
    }

    pub(super) fn transfer_with(
        ctx: Arc<Ctx>,
        event_rx: UnboundedReceiver<TransferEvent>,
        runtime: Option<tokio::runtime::Runtime>,
    ) -> FileTransfer {
        FileTransfer {
            ctx,
            runtime,
            event_rx,
            paste_rx: unbounded_channel().1,
            listener: None,
            armed: None,
            clipboard: ClipboardTarget::Disabled,
            downloading: Default::default(),
            local_generation: 0,
        }
    }

    #[cfg(any(target_os = "macos", windows))]
    #[test]
    fn a_drop_that_can_not_start_is_reported_once() {
        let (transfer, seen) = idle_transfer();
        let check = |kind, reason, part: &str| {
            let mut seen = seen.lock().unwrap();
            let texts = std::mem::take(&mut seen.texts);
            assert!(texts.len() == 1 && texts[0].contains(part), "{texts:?}");
            let records = std::mem::take(&mut seen.records);
            assert_eq!(
                records,
                [TestRecord::Failed { kind, reason }, notice("failed")]
            );
        };
        transfer.drop_refused(false, "mac".into());
        check("connection_lost", None, "\u{201c}mac\u{201d} was lost");
        transfer.drop_refused(true, "mac".into());
        check("other", None, "Did not receive the files");
        let source = drag::Source::Local(vec!["/d/a.txt".into()]);
        transfer.drop_not_sent(source.subject(), "pc".into());
        let part = "Did not send \u{201c}a.txt\u{201d} to \u{201c}pc\u{201d}";
        check("other", Some("not_sent"), part);
    }

    #[test]
    fn a_later_copy_keeps_downloaded_files_off_the_clipboard() {
        let armed = |id| {
            Some(ArmedOffer {
                offer: file_offer(id),
                upstream: Upstream::Incoming {
                    addr: "192.0.2.1:4252".parse().unwrap(),
                },
                peer: "mac".into(),
            })
        };
        let (mut transfer, _) = idle_transfer();
        transfer.armed = armed(1);
        assert!(transfer.claim(1));
        assert!(!transfer.claim(1));
        transfer.armed = armed(1);
        transfer.local_copy();
        assert!(!transfer.claim(1));
        // Another peer's copy stays armed.
        transfer.armed = armed(2);
        assert!(!transfer.claim(1));
        assert!(transfer.armed.is_some());
    }

    #[tokio::test]
    async fn a_paste_is_staged_and_a_broken_one_tells_both_users() {
        let (a, b) = (cert(), cert());
        let (out_a, seen_a) = Output::captured();
        let (out_b, seen_b) = Output::captured();
        let peers = authorized(&[(&b, true)]);
        let (ctx_a, _rx_a, addr_a) = node_with(&a, peers, SHORT, out_a).await;
        let (ctx_b, _rx_b, _) = node_with(&b, authorized(&[]), SHORT, out_b).await;
        let (id, src) = share(&ctx_a, b"content");
        let root = scratch("received");
        let paste = |id, fingerprint| {
            let armed = ArmedOffer {
                offer: file_offer(id),
                upstream: Upstream::Client {
                    addr: addr_a,
                    fingerprint,
                },
                peer: "mac".into(),
            };
            run_download(&ctx_b, armed, Some(root.clone()))
        };
        let TransferEvent::Staged { files, .. } = paste(id, fp(&a)).await else {
            panic!("not staged")
        };
        assert_eq!(std::fs::read(&files.paths[0]).unwrap(), b"content");
        assert!(seen_a.lock().unwrap().records.is_empty());

        // Deleted on the source before it was pasted.
        std::fs::remove_file(src.join("payload.bin")).unwrap();
        let event = paste(id, fp(&a)).await;
        assert!(matches!(event, TransferEvent::Failed { .. }));
        // Only the earlier paste is left.
        assert_eq!(std::fs::read_dir(&root).unwrap().count(), 1);
        assert!(files.paths[0].exists());
        let seen = seen_b.lock().unwrap();
        let last = seen.texts.last().unwrap();
        assert!(last.contains("payload.bin") && last.contains("\u{201c}mac\u{201d} was lost"));
        assert!(seen.texts.len() == 1 && seen_a.lock().unwrap().texts.len() == 1);
        assert_eq!(seen_a.lock().unwrap().records, [notice("send_failed")]);
        let _ = std::fs::remove_dir_all(src);
        let _ = std::fs::remove_dir_all(root);
    }

    #[tokio::test]
    async fn a_download_leaves_the_previous_one_alone() {
        let (a, b) = (cert(), cert());
        let (ctx_a, _rx_a, addr_a) = node(&a, authorized(&[(&b, true)])).await;
        let (ctx_b, _rx_b, _) = node(&b, authorized(&[])).await;
        let root = scratch("consecutive");
        let paste = |id| {
            let upstream = Upstream::Client {
                addr: addr_a,
                fingerprint: fp(&a),
            };
            let (ctx, root) = (ctx_b.clone(), root.clone());
            async move {
                let mut got = download(&ctx, &file_offer(id), &upstream, Some(root)).await?;
                io::Result::Ok(got.roots.remove(0))
            }
        };
        let left = || std::fs::read_dir(&root).unwrap().count();
        let shared = [b"1", b"2", b"3"].map(|content| share(&ctx_a, content));
        let first = paste(shared[0].0).await.unwrap();
        let second = paste(shared[1].0).await.unwrap();
        assert!(first.exists() && second.exists());
        // Failing does not change what is kept.
        assert!(paste(1).await.is_err());
        assert!(!first.exists() && second.exists());
        let third = paste(shared[2].0).await.unwrap();
        assert!(second.exists() && third.exists());
        assert_eq!(left(), 2);
        // The same offer again goes next to the copy still in use.
        let again = paste(shared[2].0).await.unwrap();
        assert!(again != third && !second.exists());
        assert_eq!(std::fs::read(&third).unwrap(), b"3");
        assert_eq!(std::fs::read(&again).unwrap(), b"3");
        assert_eq!(left(), 2);
        // As on startup.
        *ctx_b.last_staged.lock().unwrap() = None;
        cleanup_staging(&ctx_b, &root);
        assert_eq!(left(), 0);
        for (_, src) in shared {
            let _ = std::fs::remove_dir_all(src);
        }
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn progress_without_a_known_total_shows_only_bytes() {
        let line = |total| {
            LogProgress {
                label: "sending".into(),
                total,
                done: 50,
                last: Instant::now(),
            }
            .line()
        };
        assert_eq!(line(0), "sending: 50 bytes");
        assert_eq!(line(200), "sending: 50 / 200 bytes (25%)");
    }

    #[tokio::test]
    async fn a_receiver_that_stops_is_no_failure_of_the_source() {
        let (out, seen) = Output::captured();
        let (ctx, _rx, _) = node_with(&cert(), authorized(&[]), IdleLimits::default(), out).await;
        let (_, src) = share(&ctx, &[1; 100_000]);
        let (near, far) = tokio::io::duplex(64);
        let mut near = near;
        drop(far);
        let paths = [src.join("payload.bin")];
        let emit = archive::LinkMode::Emit;
        let sent = send_local(&ctx, &paths, &mut near, &mut (), emit).await;
        assert!(sent.is_err());
        assert!(seen.lock().unwrap().records.is_empty());
        let _ = std::fs::remove_dir_all(src);
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn links_left_out_are_reported_on_the_source() {
        let (out, seen) = Output::captured();
        let (ctx, _rx, _) = node_with(&cert(), authorized(&[]), IdleLimits::default(), out).await;
        let src = scratch("links");
        std::fs::write(src.join("a"), b"a").unwrap();
        std::os::unix::fs::symlink("a", src.join("link")).unwrap();
        let skip = archive::LinkMode::Skip;
        let send = |name: &str| {
            let paths = [src.join(name)];
            let ctx = ctx.clone();
            async move { send_local(&ctx, &paths, &mut Vec::new(), &mut (), skip).await }
        };
        send("").await.unwrap();
        send("link").await.unwrap();
        send("a").await.unwrap();
        let seen = seen.lock().unwrap();
        assert_eq!(seen.texts.len(), 2);
        assert!(seen.texts[0].contains("other files were sent"));
        assert!(!seen.texts[1].contains("other files"));
        let _ = std::fs::remove_dir_all(src);
    }

    #[tokio::test]
    async fn a_refusal_is_not_reported_as_a_missing_permission() {
        let e = check_status(&mut &[STATUS_DENIED][..]).await.unwrap_err();
        assert_eq!(e.kind(), io::ErrorKind::PermissionDenied);
        assert_eq!(failure::classify(&e), FailureKind::Other);
    }
}
