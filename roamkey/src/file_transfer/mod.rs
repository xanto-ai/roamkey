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
//! [`ClipboardPayload::FilePull`]: roamkey_proto::ClipboardPayload::FilePull

pub(crate) mod archive;
#[cfg(any(target_os = "macos", windows))]
#[cfg_attr(windows, allow(dead_code))] // 005-R3
pub(crate) mod drag;
#[allow(dead_code)] // 005-R3
pub(crate) mod failure;
#[allow(dead_code)] // 005-R3
pub(crate) mod helper_proto;
#[allow(dead_code)] // 005-R3
pub(crate) mod names;
pub(crate) mod paste_filter;
pub(crate) mod tls;
#[cfg(windows)]
#[allow(dead_code)] // 005-R3
pub(crate) mod win_helper;

use std::collections::{HashMap, VecDeque};
use std::future::Future;
use std::io;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll};
use std::time::{Duration, Instant};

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

use self::archive::Progress;
use self::tls::AuthorizedPeers;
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
    /// An offer was downloaded into `paths`; put them on the pasteboard
    /// and, if `paste`, replay ⌘V.
    Staged {
        offer_id: u64,
        paths: Vec<PathBuf>,
        paste: bool,
    },
    /// ⌘V was intercepted while an offer is armed; the service should
    /// call [`FileTransfer::start_download`].
    PasteRequested,
    /// Downloading `offer_id` failed; ⌘V should paste normally again.
    Failed { offer_id: u64 },
    /// Files copied here are ready to announce, unless a newer local copy
    /// happened since (see [`FileTransfer::is_current_local`]).
    LocalOffer { generation: u64, offer: FileOffer },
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
    /// Stream id → (normalized peer fingerprint, its cancellation).
    streams: HashMap<u64, (String, CancellationToken)>,
}

impl ActiveStreams {
    fn register(&mut self, fingerprint: &str) -> (u64, CancellationToken) {
        self.next = self.next.wrapping_add(1);
        let token = CancellationToken::new();
        self.streams
            .insert(self.next, (peer_key(fingerprint), token.clone()));
        (self.next, token)
    }

    /// Cancel and forget every stream with `fingerprint`; returns how many.
    fn abort(&mut self, fingerprint: &str) -> usize {
        let wanted = peer_key(fingerprint);
        let before = self.streams.len();
        self.streams.retain(|_, (peer, token)| {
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

/// State shared between the service and spawned transfer tasks.
struct PendingPush {
    expected: Option<String>,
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
}

impl Ctx {
    fn new(
        cert: Certificate,
        authorized: AuthorizedPeers,
    ) -> (Arc<Self>, UnboundedReceiver<TransferEvent>) {
        let (events, event_rx) = unbounded_channel();
        let ctx = Arc::new(Ctx {
            cert,
            authorized,
            offers: Default::default(),
            pending_push: Default::default(),
            #[cfg(any(target_os = "macos", windows))]
            drags: Default::default(),
            events,
            streams: Default::default(),
        });
        (ctx, event_rx)
    }

    /// Register `stream` as a transfer with the peer `fingerprint`.
    fn track<S>(&self, stream: S, fingerprint: &str) -> Tracked<S> {
        Tracked::new(stream, fingerprint, self.streams.clone())
    }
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
    armed: Option<(FileOffer, Upstream)>,
    downloading: Arc<AtomicBool>,
    /// Bumped on every local copy; a file offer still being summarized
    /// is dropped if a newer local copy happened meanwhile.
    local_generation: u64,
}

impl FileTransfer {
    pub(crate) fn new(cert: Certificate, authorized: AuthorizedPeers, port: u16) -> Self {
        let (ctx, event_rx) = Ctx::new(cert, authorized);
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .thread_name("roamkey-xfer")
            .enable_all()
            .build()
            .expect("failed to build file transfer runtime");
        runtime.spawn_blocking(|| cleanup_staging(None));
        let mut this = Self {
            ctx,
            runtime: Some(runtime),
            event_rx,
            paste_rx: input_capture::paste_hook::subscribe(),
            listener: None,
            armed: None,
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
            // `[::]` is dual-stack on macOS/Linux by default.
            let listener = match TcpListener::bind(("::", port)).await {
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

    /// Something was copied on this device: a pending remote offer is
    /// stale. Returns the new local-copy generation.
    pub(crate) fn local_copy(&mut self) -> u64 {
        self.disarm();
        self.local_generation += 1;
        self.local_generation
    }

    /// Whether a [`TransferEvent::LocalOffer`] still reflects the latest
    /// local copy.
    pub(crate) fn is_current_local(&self, generation: u64) -> bool {
        generation == self.local_generation
    }

    /// A peer offered files: remember where to pull them from and, where
    /// this device can paste files, make the next ⌘V download them.
    /// Elsewhere the offer is only kept for relaying and the paste key is
    /// left alone.
    pub(crate) fn offer_remote(&mut self, offer: FileOffer, upstream: Upstream) -> RemoteOffer {
        let outcome = self.ctx.offers.lock().expect("lock").register_remote(
            offer.id,
            upstream.clone(),
            local_file_transfer_supported(),
        );
        match outcome {
            RemoteOffer::Armed => {
                log::info!("clipboard now holds remote {offer}; next ⌘V downloads it");
                self.armed = Some((offer, upstream));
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
    pub(crate) fn start_download(&mut self) {
        let Some((offer, upstream)) = self.armed.clone() else {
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
            let started = Instant::now();
            if offer.total_bytes >= NOTIFY_START_BYTES {
                notify(&format!(
                    "Receiving {} ({})…",
                    describe(&offer),
                    human_bytes(offer.total_bytes)
                ));
            }
            match download(&ctx, &offer, &upstream).await {
                Ok(paths) => {
                    let elapsed = started.elapsed();
                    log::info!(
                        "received {} ({} bytes) in {:.1}s",
                        describe(&offer),
                        offer.total_bytes,
                        elapsed.as_secs_f64()
                    );
                    let paste = elapsed < AUTO_PASTE_WINDOW;
                    if !paste {
                        notify(&format!("{} ready — press ⌘V to paste", describe(&offer)));
                    }
                    let _ = ctx.events.send(TransferEvent::Staged {
                        offer_id: offer.id,
                        paths,
                        paste,
                    });
                }
                Err(e) => {
                    log::warn!("failed to receive {offer}: {e}");
                    notify(&format!("Failed to receive {}: {e}", describe(&offer)));
                    // Give ⌘V back to the user rather than eating it forever.
                    let _ = ctx
                        .events
                        .send(TransferEvent::Failed { offer_id: offer.id });
                }
            }
            downloading.store(false, Ordering::SeqCst);
        });
    }

    /// A download of `offer_id` ended (staged or failed); stop
    /// intercepting if it is still the armed offer.
    pub(crate) fn finished(&mut self, offer_id: u64) {
        if self.armed.as_ref().is_some_and(|(o, _)| o.id == offer_id) {
            self.disarm();
        }
    }

    /// Cut off every transfer with the peer `fingerprint` that is in
    /// progress (fetches it makes from us, pushes, downloads and relays
    /// through it). New connections are refused by the authorized list;
    /// call this after removing it. Returns how many streams were aborted.
    pub(crate) fn abort_peer(&self, fingerprint: &str) -> usize {
        self.ctx.streams.lock().expect("lock").abort(fingerprint)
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
        // Dropping a runtime blocks, which panics inside the daemon's
        // async context; shut it down without waiting instead.
        if let Some(runtime) = self.runtime.take() {
            runtime.shutdown_background();
        }
    }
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

fn describe(offer: &FileOffer) -> String {
    match (offer.file_count, offer.names.as_slice()) {
        (1, [name]) => format!("\"{name}\""),
        (n, _) => format!("{n} files"),
    }
}

/// Subject of a notice when the contents aren't known (yet).
#[allow(dead_code)] // 005-R3
const UNKNOWN_SUBJECT: &str = "the files";

/// "“name”" for one received entry, "N items" for more.
#[allow(dead_code)] // 005-R3
fn subject_of(paths: &[PathBuf]) -> String {
    const MAX_CHARS: usize = 40;
    let [path] = paths else {
        return format!("{} items", paths.len());
    };
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    // Notices are cut at the end, where they say what went wrong.
    if name.chars().count() > MAX_CHARS {
        let short: String = name.chars().take(MAX_CHARS - 1).collect();
        format!("\u{201c}{short}\u{2026}\u{201d}")
    } else {
        format!("\u{201c}{name}\u{201d}")
    }
}

/// Where notices and L11 records go. Tests capture them, because they must
/// neither show banners nor write to a log that another test has set up.
#[derive(Clone, Default)]
#[allow(dead_code)] // 005-R3
pub(crate) enum Output {
    #[default]
    Desktop,
    #[cfg(test)]
    Captured(Arc<Mutex<Captured>>),
}

#[cfg(test)]
#[derive(Default)]
pub(crate) struct Captured {
    pub(crate) texts: Vec<String>,
    pub(crate) records: Vec<TestRecord>,
}

#[allow(dead_code)] // 005-R3
impl Output {
    fn text(&self, text: &str) {
        match self {
            Self::Desktop => notify(text),
            #[cfg(test)]
            Self::Captured(seen) => seen.lock().unwrap().texts.push(text.to_owned()),
        }
    }

    fn record(&self, record: TestRecord) {
        match self {
            Self::Desktop => test_log(&record),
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
#[allow(dead_code)] // 005-R3
pub(crate) struct Notices {
    /// Display name of the computer the files come from; may be empty.
    peer: String,
    subject: Mutex<String>,
    out: Output,
}

#[allow(dead_code)] // 005-R3
impl Notices {
    pub(crate) fn new(peer: String) -> Self {
        Self {
            peer,
            subject: Mutex::new(UNKNOWN_SUBJECT.to_owned()),
            out: Output::default(),
        }
    }

    #[cfg(test)]
    pub(crate) fn captured(peer: &str) -> (Self, Arc<Mutex<Captured>>) {
        let (out, seen) = Output::captured();
        let notices = Self {
            out,
            ..Self::new(peer.to_owned())
        };
        (notices, seen)
    }

    /// What a failure from now on is about.
    fn set_subject(&self, paths: &[PathBuf]) {
        *self.subject.lock().expect("lock") = subject_of(paths);
    }

    fn record(&self, record: TestRecord) {
        self.out.record(record);
    }

    fn notice(&self, kind: &'static str, text: &str) {
        self.out.text(text);
        self.record(TestRecord::Notice {
            kind,
            count: None,
            listed: None,
            more: None,
        });
    }

    /// A large transfer has started.
    fn receiving(&self, subject: &str, bytes: Option<u64>) {
        self.record(TestRecord::Receiving);
        let text = failure::receiving_text(&self.peer, subject, bytes);
        self.notice("receiving", &text);
    }

    fn renamed(&self, renames: &[names::Rename]) {
        if renames.is_empty() {
            return;
        }
        let (text, listed, more) = failure::renamed_text(renames, failure::notice_limit());
        self.out.text(&text);
        self.record(TestRecord::Notice {
            kind: "renamed",
            count: None,
            listed: Some(listed),
            more: Some(more),
        });
    }

    fn delivered(&self, count: usize, renames: &[names::Rename], skipped_links: u32) {
        self.record(TestRecord::Delivered {
            count,
            renamed: renames.len() as u32,
            skipped_links,
        });
        self.renamed(renames);
    }

    fn failed(&self, e: &io::Error) {
        let (kind, reason) = (failure::classify(e), failure::reason_of(e));
        self.record(TestRecord::Failed {
            kind: kind.name(),
            reason: reason.map(failure::Reason::name),
        });
        let subject = self.subject.lock().expect("lock").clone();
        let text = failure::failure_text(kind, reason, &self.peer, &subject);
        self.notice("failed", &text);
    }
}

fn human_bytes(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{bytes} B")
    } else {
        format!("{value:.1} {}", UNITS[unit])
    }
}

/// Root of staged downloads.
fn staging_root() -> Option<PathBuf> {
    #[cfg(target_os = "macos")]
    let base = PathBuf::from(std::env::var_os("HOME")?).join("Library/Caches/RoamKey");
    #[cfg(not(target_os = "macos"))]
    let base = std::env::temp_dir().join("roamkey");
    Some(base.join("received"))
}

/// Remove staged downloads except `keep`. Staged files stay on disk until
/// the next download (or restart) so repeated pastes keep working.
fn cleanup_staging(keep: Option<&Path>) {
    let Some(root) = staging_root() else { return };
    let Ok(entries) = std::fs::read_dir(&root) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if Some(path.as_path()) != keep {
            if let Err(e) = std::fs::remove_dir_all(&path) {
                log::debug!("failed to clean {}: {e}", path.display());
            }
        }
    }
}

struct LogProgress {
    label: String,
    total: u64,
    done: u64,
    last: Instant,
}

impl Progress for LogProgress {
    fn advance(&mut self, bytes: u64) {
        self.done += bytes;
        if self.last.elapsed() >= Duration::from_secs(5) {
            self.last = Instant::now();
            log::info!(
                "{}: {} / {} bytes ({:.0}%)",
                self.label,
                self.done,
                self.total,
                self.done as f64 * 100.0 / self.total.max(1) as f64
            );
        }
    }
}

async fn download(
    ctx: &Arc<Ctx>,
    offer: &FileOffer,
    upstream: &Upstream,
) -> io::Result<Vec<PathBuf>> {
    let root = staging_root().ok_or_else(|| io::Error::other("no cache directory"))?;
    let dest = root.join(format!("{:016x}", offer.id));
    let keep = dest.clone();
    tokio::task::spawn_blocking(move || cleanup_staging(Some(&keep)))
        .await
        .map_err(io::Error::other)?;
    if tokio::fs::try_exists(&dest).await? {
        tokio::fs::remove_dir_all(&dest).await?;
    }
    tokio::fs::create_dir_all(&dest).await?;
    let mut stream = open_upstream(ctx, upstream, offer.id).await?;
    let mut progress = LogProgress {
        label: format!("receiving offer {:016x}", offer.id),
        total: offer.total_bytes,
        done: 0,
        last: Instant::now(),
    };
    let result = archive::read_archive(&mut stream, &dest, &mut progress).await;
    if result.is_err() {
        let _ = tokio::fs::remove_dir_all(&dest).await;
    }
    result.map(|unpacked| unpacked.roots)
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
    match upstream {
        Upstream::Client {
            addr, fingerprint, ..
        } => {
            let mut stream = dial(ctx, *addr, fingerprint.clone()).await?;
            write_request(&mut stream, kind, offer_id).await?;
            check_status(&mut stream).await?;
            Ok(Box::new(stream))
        }
        Upstream::Incoming { addr } => {
            let token = tls::random_u64();
            let (tx, mut rx) = oneshot::channel();
            ctx.pending_push
                .lock()
                .expect("lock")
                .insert(token, PendingPush { tx, expected });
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
            ctx.pending_push.lock().expect("lock").remove(&token);
            result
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
        archive::write_archive(&paths, out, &mut progress, archive::paste_link_mode()).await?;
    } else if let Some(upstream) = relayed {
        log::info!("relaying offer {offer_id:016x} from {upstream:?}");
        let mut input = open_upstream(ctx, &upstream, offer_id).await?;
        tokio::io::copy(&mut input, out).await?;
    } else {
        return Err(io::Error::new(io::ErrorKind::NotFound, "unknown offer"));
    }
    out.shutdown().await
}

async fn dial(
    ctx: &Ctx,
    addr: SocketAddr,
    fingerprint: String,
) -> io::Result<Tracked<tokio_rustls::client::TlsStream<TcpStream>>> {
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
    let stream = TlsConnector::from(config).connect(name, tcp).await?;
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
        STATUS_DENIED => Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "peer does not send files to this device",
        )),
        other => Err(io::Error::other(format!("unexpected status {other}"))),
    }
}

/// Handle one inbound TLS connection: a FETCH from a peer that dials us,
/// or a PUSH answering one of our pulls.
async fn serve_connection(ctx: Arc<Ctx>, acceptor: TlsAcceptor, tcp: TcpStream) -> io::Result<()> {
    let _ = tcp.set_nodelay(true);
    let stream = acceptor.accept(tcp).await?;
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
            let _ = waiter.tx.send(Box::new(stream));
            Ok(())
        }
        other => Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("unknown request kind {other}"),
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use roamkey_ipc::IncomingPeerConfig;

    fn cert() -> Certificate {
        Certificate::generate_self_signed(["ignored".to_owned()]).unwrap()
    }

    fn fp(cert: &Certificate) -> String {
        crate::crypto::certificate_fingerprint(cert)
    }

    /// Peers authorized on a node, with their `file_send` flag. The
    /// clipboard gates stay off: files must not depend on them.
    fn authorized(peers: &[(&Certificate, bool)]) -> AuthorizedPeers {
        authorized_with(
            &peers
                .iter()
                .map(|(c, send)| (*c, false, *send))
                .collect::<Vec<_>>(),
        )
    }

    /// Peers with explicit `(clipboard_send, file_send)` flags.
    fn authorized_with(peers: &[(&Certificate, bool, bool)]) -> AuthorizedPeers {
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

    async fn node(
        cert: &Certificate,
        authorized: AuthorizedPeers,
    ) -> (Arc<Ctx>, UnboundedReceiver<TransferEvent>, SocketAddr) {
        let (ctx, rx) = Ctx::new(cert.clone(), authorized.clone());
        let acceptor = TlsAcceptor::from(tls::server_config(cert, authorized).unwrap());
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(accept_loop(listener, ctx.clone(), acceptor));
        (ctx, rx, addr)
    }

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "roamkey-xfer-{name}-{}-{}",
            std::process::id(),
            tls::random_u64()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// A source directory with one file, registered as a local offer.
    fn share(ctx: &Ctx, contents: &[u8]) -> (u64, PathBuf) {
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
        let roots = archive::read_archive(&mut stream, &dest, &mut ())
            .await?
            .roots;
        assert_eq!(roots, vec![dest.join("payload.bin")]);
        let data = std::fs::read(&roots[0])?;
        let _ = std::fs::remove_dir_all(dest);
        Ok(data)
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
            cfg!(target_os = "macos"),
            "only macOS advertises file transfer today"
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

    #[cfg(target_os = "macos")]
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

    #[cfg(target_os = "macos")]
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

    #[cfg(target_os = "macos")]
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
        notices.set_subject(&["/d/a b.txt".into()]);
        notices.failed(&failure::error(failure::Reason::PathTooLong));
        notices.set_subject(&["/d/a".into(), "/d/b".into()]);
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
                    more: Some(0)
                }
            ]
        );
        let long = subject_of(&["长".repeat(100).into()]);
        assert_eq!(long.chars().count(), 42);
    }

    #[test]
    fn human_bytes_formats_units() {
        assert_eq!(human_bytes(512), "512 B");
        assert_eq!(human_bytes(1536), "1.5 KB");
        assert_eq!(human_bytes(50 * 1024 * 1024 * 1024), "50.0 GB");
    }
}
