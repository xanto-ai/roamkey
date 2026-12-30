use crate::config::local_commit;
use crate::exit_edges::{EdgeReportLimiter, accept_exit_edges, serial_is_newer};
use crate::file_transfer::paste_filter::{PasteFilter, PasteKey};
use crate::listen::{
    ForLog, ListenEvent, ListenerCreationError, ListenerSession, RoamKeyListener, is_authorized,
};
use crate::reliable_input::{Attempt, AttemptGate, Batch, ReceiveLog};
use crate::route::ExitSpec;
use futures::{FutureExt, StreamExt};
use input_emulation::{
    EdgeWarpOutcome, EmulationError, EmulationHandle, InputEmulation, InputEmulationError,
    ReceivePostProcessing,
};
use input_event::{
    Event, PointerEvent,
    display::{DisplayEdge, DisplayLayout},
};
use local_channel::mpsc::{Receiver, Sender, channel};
use roamkey_ipc::IncomingPeerConfig;
use roamkey_proto::{
    CAP_GRID_V1, CAP_IMAGE_CLIPBOARD_V1, CAP_LARGE_TEXT_V1, CAP_RELIABLE_INPUT_V1,
    CAP_TRANSACTIONAL_HANDOVER, ClipboardPayload, HandoverWarpStatus, HostInputState, InputFrame,
    LEAVE_HANDOVER, LEAVE_RELEASE_ONLY, Position, ProtoEvent, encode_clipboard_event,
};
use std::{
    cell::{Cell, RefCell},
    collections::{HashMap, HashSet, VecDeque},
    net::{IpAddr, SocketAddr},
    rc::Rc,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use tokio::{
    select,
    sync::oneshot,
    task::{JoinHandle, spawn_local},
};

fn to_pp(peer: &IncomingPeerConfig) -> ReceivePostProcessing {
    ReceivePostProcessing {
        natural_scroll: peer.natural_scroll,
        mouse_sensitivity: peer.mouse_sensitivity,
    }
}

/// Whether `content` may be sent to an authorized incoming peer: text
/// follows its `clipboard_send`, file offers and pulls its `file_send`.
pub(crate) fn incoming_may_send(peer: &IncomingPeerConfig, content: &ClipboardPayload) -> bool {
    match content {
        ClipboardPayload::Text(_)
        | ClipboardPayload::TextOffer(_)
        | ClipboardPayload::ImageOffer(_) => peer.clipboard_send,
        ClipboardPayload::FileOffer(_) | ClipboardPayload::FilePull { .. } => peer.file_send,
    }
}

/// Whether `content` from an authorized incoming peer may be accepted:
/// text follows its `clipboard_receive`, files its `file_receive`.
pub(crate) fn incoming_may_receive(peer: &IncomingPeerConfig, content: &ClipboardPayload) -> bool {
    match content {
        ClipboardPayload::Text(_)
        | ClipboardPayload::TextOffer(_)
        | ClipboardPayload::ImageOffer(_) => peer.clipboard_receive,
        ClipboardPayload::FileOffer(_) | ClipboardPayload::FilePull { .. } => peer.file_receive,
    }
}

/// Incoming peers that should receive `content` over their inbound
/// session: authorized peers whose gate for that content type is set (see
/// [`incoming_may_send`]), minus any address in `exclude_ips` (the frame's
/// source, and peers already reached through an outgoing connection).
/// Sorted for deterministic order.
fn reverse_clipboard_targets(
    addr_to_fingerprint: &HashMap<SocketAddr, String>,
    incoming_peers: &HashMap<String, IncomingPeerConfig>,
    exclude_ips: &HashSet<IpAddr>,
    content: &ClipboardPayload,
) -> Vec<SocketAddr> {
    let mut targets: Vec<SocketAddr> = addr_to_fingerprint
        .iter()
        .filter(|(addr, _)| !exclude_ips.contains(&addr.ip()))
        .filter(|(_, fp)| {
            incoming_peers
                .get(*fp)
                .is_some_and(|p| incoming_may_send(p, content))
        })
        .map(|(addr, _)| *addr)
        .collect();
    targets.sort();
    targets
}

/// Peers an announcement of long text goes to.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct LongTextTargets<T> {
    pub(crate) capable: Vec<T>,
    /// Said in their Hello that they don't know such announcements.
    pub(crate) outdated: Vec<T>,
}

/// Sort `peers` by the capabilities from their Hello. A peer whose Hello has
/// not arrived yet (`None`) gets nothing, but isn't outdated either.
pub(crate) fn long_text_targets<T>(
    peers: impl IntoIterator<Item = (T, Option<u32>)>,
) -> LongTextTargets<T> {
    capability_targets(peers, CAP_LARGE_TEXT_V1)
}

pub(crate) fn capability_targets<T>(
    peers: impl IntoIterator<Item = (T, Option<u32>)>,
    required: u32,
) -> LongTextTargets<T> {
    let mut targets = LongTextTargets {
        capable: Vec::new(),
        outdated: Vec::new(),
    };
    for (peer, capabilities) in peers {
        match capabilities {
            Some(c) if c & required != 0 => targets.capable.push(peer),
            Some(_) => targets.outdated.push(peer),
            None => {}
        }
    }
    targets
}

fn update_locked_host(
    locked_hosts: &mut HashSet<SocketAddr>,
    addr: SocketAddr,
    state: HostInputState,
) -> bool {
    match state {
        HostInputState::Locked => locked_hosts.insert(addr),
        HostInputState::Unlocked => {
            locked_hosts.remove(&addr);
            false
        }
    }
}

fn remote_input_allowed(locked_hosts: &HashSet<SocketAddr>, addr: SocketAddr) -> bool {
    !locked_hosts.contains(&addr)
}

fn remote_session_owns_input(
    locked_hosts: &HashSet<SocketAddr>,
    owners: &HashMap<(SocketAddr, ListenerSession), u32>,
    addr: SocketAddr,
    session: ListenerSession,
) -> bool {
    remote_input_allowed(locked_hosts, addr) && owners.contains_key(&(addr, session))
}

fn remote_transaction_owns_input(
    locked_hosts: &HashSet<SocketAddr>,
    owners: &HashMap<(SocketAddr, ListenerSession), u32>,
    addr: SocketAddr,
    session: ListenerSession,
    serial: u32,
) -> bool {
    remote_input_allowed(locked_hosts, addr)
        && owners.get(&(addr, session)).copied() == Some(serial)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum TransactionalInputDisposition {
    Consume,
    ReportOwnershipLost,
}

fn classify_transactional_input(
    locked_hosts: &HashSet<SocketAddr>,
    owners: &HashMap<(SocketAddr, ListenerSession), u32>,
    addr: SocketAddr,
    session: ListenerSession,
    serial: u32,
) -> TransactionalInputDisposition {
    if remote_transaction_owns_input(locked_hosts, owners, addr, session, serial) {
        TransactionalInputDisposition::Consume
    } else {
        TransactionalInputDisposition::ReportOwnershipLost
    }
}

fn heartbeat_ownership_loss(
    peer_capabilities: &HashMap<(SocketAddr, ListenerSession), u32>,
    owners: &HashMap<(SocketAddr, ListenerSession), u32>,
    addr: SocketAddr,
    session: ListenerSession,
) -> Option<ProtoEvent> {
    peer_capabilities
        .get(&(addr, session))
        .is_some_and(|capabilities| capabilities & CAP_TRANSACTIONAL_HANDOVER != 0)
        .then(|| owners.get(&(addr, session)).copied())
        .flatten()
        .map(|serial| ProtoEvent::OwnershipLost { serial })
}

fn refresh_topology_generation(
    last_layout: &mut Option<DisplayLayout>,
    generation: &mut u32,
    current_layout: &Option<DisplayLayout>,
) {
    let Some(current_layout) = current_layout else {
        // A transient unavailable query must not consume a generation or
        // forget the last good snapshot. The emulation backend retains its
        // previous complete layout until a new one is ready.
        return;
    };
    if last_layout.as_ref() != Some(current_layout) {
        *generation = generation.wrapping_add(1);
        *last_layout = Some(current_layout.clone());
    }
}

fn accept_host_input_state(
    latest_states: &mut HashMap<SocketAddr, (u32, HostInputState)>,
    addr: SocketAddr,
    state: HostInputState,
    generation: u32,
) -> bool {
    match latest_states.get(&addr).copied() {
        None => {
            latest_states.insert(addr, (generation, state));
            true
        }
        Some((current_generation, current_state)) if generation == current_generation => {
            // Repeated state is an expected retry after a lost acknowledgement.
            // A different state with the same generation is contradictory and
            // must not mutate the input gate.
            state == current_state
        }
        Some((current_generation, _))
            if generation.wrapping_sub(current_generation) < (1 << 31) =>
        {
            latest_states.insert(addr, (generation, state));
            true
        }
        Some(_) => false,
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum HandoverDisposition {
    Apply,
    Reack,
    DropStale,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct CompletedHandover {
    serial: u32,
    warp: HandoverWarpStatus,
    layout: Option<DisplayLayout>,
    topology_generation: u32,
}

fn classify_handover(completed: Option<u32>, candidate: u32) -> HandoverDisposition {
    match completed {
        None => HandoverDisposition::Apply,
        Some(current) if candidate == current => HandoverDisposition::Reack,
        Some(current) if serial_is_newer(candidate, current) => HandoverDisposition::Apply,
        Some(_) => HandoverDisposition::DropStale,
    }
}

fn handover_leave_revokes(completed: Option<u32>, owner: Option<u32>, candidate: u32) -> bool {
    match classify_handover(completed, candidate) {
        HandoverDisposition::Apply => true,
        HandoverDisposition::Reack => owner == Some(candidate),
        HandoverDisposition::DropStale => false,
    }
}

/// Whether a session runs the multi-hop exit protocol (contracts 5.5): the
/// peer's Hello carried both `CAP_TRANSACTIONAL_HANDOVER` and `CAP_GRID_V1`.
/// This side always advertises `CAP_GRID_V1` (`PROTOCOL_CAPABILITIES`).
fn grid_session(capabilities: Option<u32>) -> bool {
    const REQUIRED: u32 = CAP_TRANSACTIONAL_HANDOVER | CAP_GRID_V1;
    capabilities.is_some_and(|capabilities| capabilities & REQUIRED == REQUIRED)
}

/// The exit spec last accepted on one listener session, with the
/// `(serial, rev)` of the `ExitEdges` it came from (data-model E09).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct StoredExits {
    serial: u32,
    rev: u32,
    spec: ExitSpec,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ExitEdgesDisposition {
    /// Not the current session, or not a grid session: drop silently.
    Drop,
    /// Acknowledge (duplicates and older ones too). `store` when it replaces
    /// the stored spec; `notify` when stored and its serial currently owns
    /// input, i.e. the barriers of the live crossing must change.
    Ack { store: bool, notify: bool },
}

fn classify_exit_edges(
    session_current: bool,
    capabilities: Option<u32>,
    stored: Option<&StoredExits>,
    owner: Option<u32>,
    serial: u32,
    rev: u32,
) -> ExitEdgesDisposition {
    if !session_current || !grid_session(capabilities) {
        return ExitEdgesDisposition::Drop;
    }
    let store = accept_exit_edges(stored.map(|s| (s.serial, s.rev)), serial, rev);
    ExitEdgesDisposition::Ack {
        store,
        notify: store && owner == Some(serial),
    }
}

/// Exits for the `Entered` of handover `serial`: only a spec the host sent
/// for that very serial (it may arrive just before the `HandoverEnter`).
fn exits_for_entry(stored: Option<&StoredExits>, serial: u32) -> Option<ExitSpec> {
    stored.filter(|s| s.serial == serial).map(|s| s.spec)
}

/// A fraction the wire accepts (finite, within `0..=1`), else none: the
/// peer's decoder rejects the whole frame for an invalid one.
fn wire_fraction(fraction: Option<f32>) -> Option<f32> {
    fraction.filter(|f| f.is_finite() && (0.0..=1.0).contains(f))
}

/// The report-only `EdgeExit` for a hit on `side`. Only while this session
/// owns input under a real (non-zero) serial on a grid session; it does not
/// revoke ownership. Returns the serial for the caller's rate limit
/// (`EdgeReportLimiter`) together with the event.
fn edge_report_event(
    capabilities: Option<u32>,
    owner: Option<u32>,
    side: roamkey_ipc::Position,
    fraction: Option<f32>,
) -> Option<(u32, ProtoEvent)> {
    let serial = owner.filter(|&serial| serial != 0)?;
    grid_session(capabilities).then(|| {
        (
            serial,
            ProtoEvent::EdgeExit {
                serial,
                side: to_proto_pos(side),
                fraction: wire_fraction(fraction),
            },
        )
    })
}

/// What a transactional session sends when the local pointer crossed its
/// return barrier (contracts 9.3): a returning file drag first; otherwise an
/// `EdgeExit` when the exit side is known, this is a plain release and the
/// peer speaks `CAP_GRID_V1`; otherwise the 002 `HandoverLeave`.
fn release_leave_event(
    serial: u32,
    handover: bool,
    capabilities: u32,
    drag: Option<(u64, Option<input_event::DragPreview>)>,
    side: Option<roamkey_ipc::Position>,
    fraction: Option<f32>,
) -> ProtoEvent {
    let drag = drag.filter(|_| !handover && capabilities & roamkey_proto::CAP_FILE_DRAG_V1 != 0);
    if let Some((offer_id, image)) = drag {
        let supports_preview = capabilities & roamkey_proto::CAP_DRAG_PREVIEW_V1 != 0;
        return match image.filter(|_| supports_preview) {
            Some(preview) => ProtoEvent::FilePreview {
                serial,
                return_offer: std::num::NonZeroU64::new(offer_id),
                preview,
            },
            None => ProtoEvent::FileReturn { serial, offer_id },
        };
    }
    // Serial 0 marks a legacy `Enter`; the wire rejects it in `EdgeExit`.
    let grid = !handover && serial != 0 && capabilities & CAP_GRID_V1 != 0;
    match side.filter(|_| grid) {
        Some(side) => ProtoEvent::EdgeExit {
            serial,
            side: to_proto_pos(side),
            fraction: wire_fraction(fraction),
        },
        None => ProtoEvent::HandoverLeave {
            serial,
            mode: if handover {
                LEAVE_HANDOVER
            } else {
                LEAVE_RELEASE_ONLY
            },
        },
    }
}

fn entry_edge(pos: Position) -> DisplayEdge {
    match pos {
        Position::Left => DisplayEdge::Left,
        Position::Right => DisplayEdge::Right,
        Position::Top => DisplayEdge::Top,
        Position::Bottom => DisplayEdge::Bottom,
    }
}

/// Whether a handover from this peer uses numbered, confirmed input. This side
/// always supports it (`PROTOCOL_CAPABILITIES`).
fn reliable_session(capabilities: Option<u32>) -> bool {
    const REQUIRED: u32 = CAP_TRANSACTIONAL_HANDOVER | CAP_RELIABLE_INPUT_V1;
    capabilities.is_some_and(|capabilities| capabilities & REQUIRED == REQUIRED)
}

/// Time of the clock that also drives the timers.
fn now() -> Instant {
    tokio::time::Instant::now().into_std()
}

/// Never ready without a time.
async fn wait_until(at: Option<Instant>) {
    match at {
        Some(at) => tokio::time::sleep_until(at.into()).await,
        None => std::future::pending().await,
    }
}

/// One inbound connection.
type Link = (SocketAddr, ListenerSession);

/// How long a new crossing of the same host waits for the input of its last
/// one that is still on its way. The host repeats the `HandoverEnter` every
/// 100 ms and gives a hop up after 600 ms (`HOP_ACK_TIMEOUT`). This waits for
/// the first repetition after that time, up to 100 ms more. The rest has to
/// suffice for a lost one, the way there and back, and the entry itself.
const MAKE_WAY: Duration = Duration::from_millis(300);
/// The host answers an exit at once with `InputLeave`. If it is there, but has
/// not done so after this many retries (100 ms each), it is not going to.
const UNANSWERED_EXITS: u32 = 20;
/// The host pings every 500 ms while it controls this computer.
const LINK_ALIVE: Duration = Duration::from_millis(700);
/// `InputAck`s before an `OwnershipLost`, which makes the host report every key
/// it has not seen confirmed. It asks no more once it got that, so a lost
/// `InputAck` could not be made up for. If the `OwnershipLost` is lost too, the
/// host's next packet brings the whole answer again.
const LAST_ACKS: usize = 3;
/// Finished controls remembered to answer late packets.
const MAX_ENDED: usize = 64;

/// This computer being controlled by a host with `CAP_RELIABLE_INPUT_V1`,
/// identified by the host's certificate and the handover serial.
///
/// Unlike everything keyed by address and session it outlives the connection:
/// the host continues on the next one. It does not say where the cursor is;
/// that is `input_owner_sessions`, as for every other host. Once the cursor is
/// gone the control only delivers what is still on its way.
struct Control {
    fingerprint: String,
    log: ReceiveLog,
    /// `None` while the host is disconnected.
    link: Option<Link>,
    /// Session of the last link. Late packets of an earlier one must not move
    /// the control back.
    session: ListenerSession,
    /// Session of the `HandoverEnter`.
    entered: ListenerSession,
    pos: Position,
    grid: bool,
    completed: CompletedHandover,
    /// Kept for the next link while there is none.
    exits: Option<StoredExits>,
    paste: PasteFilter,
    /// Tells the host that the cursor left; repeated until its `InputLeave`.
    exit: Option<ProtoEvent>,
    unanswered: u32,
    /// When the host first asked to enter again.
    superseded: Option<Instant>,
}

impl Control {
    fn is(&self, fingerprint: &str, serial: u32) -> bool {
        self.log.serial() == serial && self.fingerprint == fingerprint
    }

    /// Whether the cursor may still be here.
    fn holds_cursor(&self) -> bool {
        !self.log.is_draining() && !self.log.leave_requested()
    }
}

struct EndedControl {
    fingerprint: String,
    serial: u32,
    applied: u64,
    /// The host had asked to leave, and got everything it asked for.
    completed: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum EndOfControl {
    /// Everything up to the host's `InputLeave` was executed.
    Left,
    /// This side ends it: the host has to take the control back and tell the
    /// user what did not arrive.
    Lost,
    /// The host knows already.
    Silent,
}

/// Result of [`ListenTask::find_control`].
enum Lookup {
    /// Index in `controls`.
    Found(usize),
    Unknown,
    /// Known, but it can't continue here yet. The host asks again.
    Later,
}

/// The maps of [`ListenTask::run`] that say where the cursor is.
struct Crossings<'a> {
    owners: &'a mut HashMap<Link, u32>,
    completed: &'a mut HashMap<Link, CompletedHandover>,
    exits: &'a mut HashMap<Link, StoredExits>,
    leaves: &'a mut HashMap<(SocketAddr, ListenerSession, u32), ProtoEvent>,
}

impl Crossings<'_> {
    /// The cursor is not here any more on behalf of `serial`.
    fn disown(&mut self, link: Link, serial: u32) {
        if self.owners.get(&link) == Some(&serial) {
            self.owners.remove(&link);
        }
    }
}

/// `None` if `event` is a paste that has to wait for a download, or belongs to
/// one.
fn filter_paste(filter: &mut PasteFilter, event: Event, addr: SocketAddr) -> Option<Event> {
    let armed = input_capture::paste_hook::is_armed();
    match filter.classify(&event, armed) {
        PasteKey::Pass => Some(event),
        PasteKey::Swallow => None,
        PasteKey::Intercept => {
            if input_capture::paste_hook::trigger() {
                log::info!("intercepted ⌘V from {addr} for pending clipboard file offer");
                None
            } else {
                Some(event)
            }
        }
    }
}

/// Bound on [`Emulation::flush`]: the main loop waits for it, and the
/// listen task may in turn be waiting for the main loop.
const FLUSH_TIMEOUT: Duration = Duration::from_millis(200);

/// emulation handling events received from a listener
pub(crate) struct Emulation {
    task: JoinHandle<()>,
    request_tx: Sender<EmulationRequest>,
    event_rx: Receiver<EmulationEvent>,
}

pub(crate) enum EmulationEvent {
    Connected {
        addr: SocketAddr,
        /// Exact inbound DTLS generation that replaced any prior connection
        /// from the same source address.
        session: ListenerSession,
        fingerprint: String,
    },
    ConnectionAttempt {
        fingerprint: String,
    },
    /// new connection
    Entered {
        /// address of the connection
        addr: SocketAddr,
        /// Exact inbound DTLS generation that owns this barrier.
        session: ListenerSession,
        /// position of the connection
        pos: roamkey_ipc::Position,
        /// certificate fingerprint of the connection
        fingerprint: String,
        /// Exits the host sent for this very handover serial (`ExitEdges`
        /// may precede `HandoverEnter`); `None` if none arrived yet.
        exits: Option<ExitSpec>,
        /// The session speaks `CAP_GRID_V1`: barriers then follow `exits`
        /// only, never the entry side (data-model 3.4).
        grid: bool,
    },
    /// The current owner's handover serial received a newer exit spec
    /// (contracts 5.5); the barriers of the live crossing must follow it.
    ExitEdgesChanged {
        addr: SocketAddr,
        session: ListenerSession,
        exits: ExitSpec,
    },
    /// `GroupLayout` or `GroupControl` received on an inbound session,
    /// forwarded as is; the service filters it (S06).
    Group {
        addr: SocketAddr,
        session: ListenerSession,
        /// Certificate fingerprint of that session.
        fingerprint: String,
        msg: ProtoEvent,
    },
    /// connection closed
    Disconnected {
        addr: SocketAddr,
        session: ListenerSession,
        /// Certificate fingerprint of the session when its transport
        /// actually closed. `None` for an unresponsive session that stays
        /// authenticated (it may resume) or an unknown peer.
        fingerprint: Option<String>,
    },
    /// the port of the listener has changed
    PortChanged(Result<u16, ListenerCreationError>),
    /// emulation was disabled
    EmulationDisabled,
    /// emulation was enabled
    EmulationEnabled,
    /// capture should be released
    ReleaseNotify(oneshot::Sender<bool>),
    /// peer sent us a Hello with its build commit hash. Used to
    /// populate `client_manager.peer_commit` from the listen side
    /// too — without this, peer-version visibility silently fails
    /// whenever the outgoing connection in the *other* direction is
    /// broken (one-way setups, asymmetric NAT, peer's TCP listener
    /// down). The connect-side path stays as the primary source;
    /// this is the defensive fallback.
    PeerHello {
        addr: SocketAddr,
        commit: [u8; 8],
        /// Certificate fingerprint of the session, if known.
        fingerprint: Option<String>,
        /// Capability bits from the Hello.
        capabilities: u32,
    },
    /// Authenticated peer reported a confirmed lock/unlock transition. The
    /// receiver uses this only for recovery guidance; no input or password is
    /// accepted in response.
    RemoteHostState {
        addr: SocketAddr,
        fingerprint: String,
        state: HostInputState,
    },
    #[cfg(any(target_os = "macos", windows))]
    FileDrop {
        addr: SocketAddr,
        session: ListenerSession,
        offer_id: u64,
    },
    /// Authorized peer at `addr` delivered a clipboard frame whose
    /// receive-side gate evaluated true. Service writes it to the local
    /// clipboard, refreshes the `ClipboardMonitor`'s last-known-content
    /// (so the next poll doesn't re-emit it as a fresh local change) and
    /// fans the payload out to other peers that opted in.
    /// `from_fingerprint` is the *originator*'s certificate
    /// fingerprint stamped on the wire — distinct from the
    /// fingerprint of the peer at `addr` when the message has
    /// been forwarded through an intermediate hop.
    ClipboardReceived {
        addr: SocketAddr,
        /// Certificate of the peer at `addr`.
        peer: String,
        from_fingerprint: String,
        content: ClipboardPayload,
    },
    /// The text `offer_id` was not announced to the peer at `addr`, which
    /// should have got it: its version only takes short text.
    TextPeerOutdated {
        addr: SocketAddr,
        fingerprint: String,
        offer_id: u64,
    },
}

enum EmulationRequest {
    Reenable,
    Release {
        addr: SocketAddr,
        session: ListenerSession,
        handover: bool,
        drag: Option<(u64, Option<input_event::DragPreview>)>,
        /// Side of this computer the pointer left through, and where along
        /// it; with a grid peer this becomes an `EdgeExit` (contracts 9.3).
        side: Option<roamkey_ipc::Position>,
        fraction: Option<f32>,
    },
    /// A report-only barrier was hit: send `EdgeExit` without revoking
    /// ownership, rate limited per `(serial, side)`.
    ReportEdge {
        addr: SocketAddr,
        session: ListenerSession,
        side: roamkey_ipc::Position,
        fraction: Option<f32>,
    },
    ChangePort(u16),
    /// Replace the per-fingerprint receive-side post-processing
    /// table. Service pushes this on startup, on every authorization
    /// change, and whenever the user adjusts a peer's natural-scroll
    /// or sensitivity from the GUI.
    SetIncomingPeers(HashMap<String, IncomingPeerConfig>),
    /// Send a clipboard frame back to every connected incoming peer whose
    /// `clipboard_send` is set, skipping `exclude_ips`.
    SendClipboard {
        from_fingerprint: String,
        content: ClipboardPayload,
        exclude_ips: HashSet<IpAddr>,
    },
    /// Send one clipboard control frame (a file pull) to the incoming
    /// peer at `addr` over its current session.
    SendToPeer {
        addr: SocketAddr,
        event: ProtoEvent,
    },
    /// Whether the capture backend is running, i.e. whether this computer
    /// can report the cursor reaching an exit.
    CaptureRunning(bool),
    /// Answered once every request before it was carried out.
    Flush(oneshot::Sender<()>),
    Terminate,
}

impl Emulation {
    pub(crate) fn new(
        backend: Option<input_emulation::Backend>,
        listener: RoamKeyListener,
    ) -> Self {
        let (report_tx, report_rx) = channel();
        let emulation_proxy = EmulationProxy::new(backend.into(), report_tx);
        Self::with_proxy(emulation_proxy, report_rx, listener)
    }

    fn with_proxy(
        emulation_proxy: EmulationProxy,
        report_rx: Receiver<Report>,
        listener: RoamKeyListener,
    ) -> Self {
        let (request_tx, request_rx) = channel();
        let (event_tx, event_rx) = channel();
        let emulation_task = ListenTask {
            listener,
            emulation_proxy,
            request_rx,
            event_tx,
            addr_to_fingerprint: HashMap::new(),
            incoming_peers: HashMap::new(),
            capture_running: false,
            locked_hosts: HashSet::new(),
            latest_host_input_states: HashMap::new(),
            paste_filters: HashMap::new(),
            controls: Vec::new(),
            ended_controls: VecDeque::new(),
            report_rx,
        };
        let task = spawn_local(emulation_task.run());
        Self {
            task,
            request_tx,
            event_rx,
        }
    }

    pub(crate) fn send_leave_event(
        &self,
        addr: SocketAddr,
        session: ListenerSession,
        handover: bool,
        drag: Option<(u64, Option<input_event::DragPreview>)>,
        side: Option<roamkey_ipc::Position>,
        fraction: Option<f32>,
    ) {
        self.request_tx
            .send(EmulationRequest::Release {
                addr,
                session,
                handover,
                drag,
                side,
                fraction,
            })
            .expect("channel closed");
    }

    /// The pointer hit report-only barrier `side` of the crossing owned by
    /// `(addr, session)`; `fraction` is where along that side.
    pub(crate) fn report_edge(
        &self,
        addr: SocketAddr,
        session: ListenerSession,
        side: roamkey_ipc::Position,
        fraction: Option<f32>,
    ) {
        self.request_tx
            .send(EmulationRequest::ReportEdge {
                addr,
                session,
                side,
                fraction,
            })
            .expect("channel closed");
    }

    pub(crate) fn reenable(&self) {
        self.request_tx
            .send(EmulationRequest::Reenable)
            .expect("channel closed");
    }

    pub(crate) fn request_port_change(&self, port: u16) {
        self.request_tx
            .send(EmulationRequest::ChangePort(port))
            .expect("channel closed")
    }

    /// Push the latest authorized-peers table to the receive
    /// pipeline. Calls fire-and-forget; ListenTask resolves
    /// per-fingerprint settings against its addr→fingerprint cache
    /// and pushes per-handle post-processing into InputEmulation.
    pub(crate) fn set_incoming_peers(&self, peers: HashMap<String, IncomingPeerConfig>) {
        self.request_tx
            .send(EmulationRequest::SetIncomingPeers(peers))
            .expect("channel closed")
    }

    /// Fan a clipboard frame out to incoming peers over their existing
    /// inbound sessions (the reverse direction of clipboard sync).
    /// Fire-and-forget; peers without a live session are skipped.
    pub(crate) fn send_clipboard(
        &self,
        from_fingerprint: String,
        content: ClipboardPayload,
        exclude_ips: HashSet<IpAddr>,
    ) {
        self.request_tx
            .send(EmulationRequest::SendClipboard {
                from_fingerprint,
                content,
                exclude_ips,
            })
            .expect("channel closed")
    }

    /// Send `event` to the incoming peer at `addr`, if it has a session.
    pub(crate) fn send_to_peer(&self, addr: SocketAddr, event: ProtoEvent) {
        self.request_tx
            .send(EmulationRequest::SendToPeer { addr, event })
            .expect("channel closed")
    }

    pub(crate) fn set_capture_running(&self, running: bool) {
        self.request_tx
            .send(EmulationRequest::CaptureRunning(running))
            .expect("channel closed");
    }

    /// Wait until the frames handed over so far were sent, for at most
    /// [`FLUSH_TIMEOUT`]. Used before closing a session that still has to
    /// carry an acknowledgement.
    pub(crate) async fn flush(&self) {
        let (done, sent) = oneshot::channel();
        self.request_tx
            .send(EmulationRequest::Flush(done))
            .expect("channel closed");
        if tokio::time::timeout(FLUSH_TIMEOUT, sent).await.is_err() {
            log::debug!("frames still unsent after {FLUSH_TIMEOUT:?}");
        }
    }

    pub(crate) async fn event(&mut self) -> EmulationEvent {
        self.event_rx.recv().await.expect("channel closed")
    }

    /// wait for termination
    pub(crate) async fn terminate(&mut self) {
        log::debug!("terminating emulation");
        self.request_tx
            .send(EmulationRequest::Terminate)
            .expect("channel closed");
        if let Err(e) = (&mut self.task).await {
            log::warn!("{e}");
        }
    }
}

struct ListenTask {
    listener: RoamKeyListener,
    emulation_proxy: EmulationProxy,
    request_rx: Receiver<EmulationRequest>,
    event_tx: Sender<EmulationEvent>,
    /// addr→fingerprint cache populated from `ListenEvent::Accept`.
    /// Lets ListenTask resolve `IncomingPeerConfig` for an incoming
    /// peer without a per-packet round-trip into the listener.
    addr_to_fingerprint: HashMap<SocketAddr, String>,
    /// Latest authorized-peers map pushed by Service. Read on Accept
    /// and on `SetIncomingPeers` to build the per-handle
    /// `ReceivePostProcessing` snapshots that go into InputEmulation.
    incoming_peers: HashMap<String, IncomingPeerConfig>,
    /// Exits are only confirmed to the host while this is set; until then
    /// it keeps its own way of taking the cursor back.
    capture_running: bool,
    /// Peers that have authoritatively reported themselves locked. Input from
    /// these addresses is dropped until a confirmed unlock, guarding against
    /// queued/reordered datagrams after the sender released capture.
    locked_hosts: HashSet<SocketAddr>,
    /// Latest ordered host-input transition per authenticated DTLS session.
    /// A generation number prevents a delayed Locked retry from overriding a
    /// newer Unlocked transition after recovery has completed.
    latest_host_input_states: HashMap<SocketAddr, (u32, HostInputState)>,
    /// Per-peer ⌘V detection for lazy clipboard file transfer.
    paste_filters: HashMap<SocketAddr, PasteFilter>,
    /// Hosts with `CAP_RELIABLE_INPUT_V1` whose input is (still) executed.
    controls: Vec<Control>,
    ended_controls: VecDeque<EndedControl>,
    /// What became of their input.
    report_rx: Receiver<Report>,
}

impl ListenTask {
    /// Hand peer input to emulation, unless it is a ⌘V that should first
    /// download a pending clipboard file offer.
    fn consume_input(&mut self, event: Event, addr: SocketAddr) {
        let filter = self.paste_filters.entry(addr).or_default();
        if let Some(event) = filter_paste(filter, event, addr) {
            self.emulation_proxy.consume(event, addr);
        }
    }

    /// Whether handover `serial` of the peer at `addr` uses numbered input.
    fn is_reliable(&self, addr: SocketAddr, serial: u32) -> bool {
        self.addr_to_fingerprint
            .get(&addr)
            .is_some_and(|fp| self.controls.iter().any(|control| control.is(fp, serial)))
    }

    fn controls_linked_to(&mut self, link: Link) -> impl Iterator<Item = &mut Control> {
        self.controls
            .iter_mut()
            .filter(move |control| control.link == Some(link))
    }

    async fn reply_to(&self, link: Option<Link>, event: ProtoEvent) {
        if let Some((addr, session)) = link {
            self.listener.reply(addr, session, event).await;
        }
    }

    /// The control `serial` belongs to. If it arrived on a newer connection
    /// than the last one, the control continues there. The cursor stays where
    /// it is. `leave` is the `last_seq` if the host asks to leave.
    async fn find_control(
        &mut self,
        link: Link,
        serial: u32,
        leave: Option<u64>,
        crossings: &mut Crossings<'_>,
    ) -> Lookup {
        let fingerprint = self.addr_to_fingerprint.get(&link.0);
        let index = fingerprint.and_then(|fingerprint| {
            self.controls
                .iter()
                .position(|control| control.is(fingerprint, serial))
        });
        let Some(index) = index else {
            return Lookup::Unknown;
        };
        let control = &self.controls[index];
        if control.link == Some(link) || (control.link.is_some() && link.1 < control.session) {
            return Lookup::Found(index);
        }
        let (addr, session) = link;
        // Meanwhile the local mouse may have been moved to another computer.
        // The capture takes what is executed here as well and would forward it
        // there, so end that first, as for every entry.
        let more = leave.is_none_or(|last_seq| last_seq > control.log.applied_seq());
        if more
            && (!self.request_capture_release().await || !self.session_is_current(addr, session))
        {
            log::debug!("handover {serial} can't continue: capture was not released");
            return Lookup::Later;
        }
        let leaving = leave.is_some();
        let control = &mut self.controls[index];
        log::info!("handover {serial} continues on a new connection from {addr}");
        let previous = control.link.replace(link);
        control.session = session;
        control.unanswered = 0;
        control.log.resumed(now());
        if let Some(previous) = previous {
            // Not known to be dead yet. The way back that was set up for it
            // must go, or the cursor would leave through the wrong one.
            let exits = crossings.exits.get(&previous);
            control.exits = exits.filter(|exits| exits.serial == serial).copied();
            crossings.disown(previous, serial);
            crossings.leaves.remove(&(previous.0, previous.1, serial));
            self.event_tx
                .send(EmulationEvent::Disconnected {
                    addr: previous.0,
                    session: previous.1,
                    fingerprint: None,
                })
                .expect("channel closed");
        }
        let current = crossings.completed.get(&link).map(|c| c.serial);
        if classify_handover(current, serial) == HandoverDisposition::Apply {
            crossings.completed.insert(link, control.completed.clone());
            if let Some(exits) = control.exits.take() {
                let stored = crossings.exits.get(&link).map(|e| (e.serial, e.rev));
                if accept_exit_edges(stored, exits.serial, exits.rev) {
                    crossings.exits.insert(link, exits);
                }
            }
            if control.holds_cursor() && !leaving {
                crossings.owners.insert(link, serial);
                self.event_tx
                    .send(EmulationEvent::Entered {
                        addr,
                        session,
                        pos: to_ipc_pos(control.pos),
                        fingerprint: control.fingerprint.clone(),
                        exits: exits_for_entry(crossings.exits.get(&link), serial),
                        grid: control.grid,
                    })
                    .expect("channel closed");
            }
        }
        if let Some(exit) = control.exit.clone().filter(|_| !leaving) {
            crossings
                .leaves
                .insert((addr, session, serial), exit.clone());
            self.listener.reply(addr, session, exit).await;
        }
        Lookup::Found(index)
    }

    /// Hosts never ask to enter again on a later connection. One that does was
    /// restarted and counts from 1 again: its input is not a repetition.
    async fn end_control_before_restart(
        &mut self,
        link: Link,
        serial: u32,
        crossings: &mut Crossings<'_>,
    ) {
        let Some(fingerprint) = self.addr_to_fingerprint.get(&link.0) else {
            return;
        };
        let index = self
            .controls
            .iter()
            .position(|control| control.is(fingerprint, serial) && control.entered < link.1);
        if let Some(index) = index {
            self.end_control(index, EndOfControl::Silent, crossings)
                .await;
            crossings.completed.remove(&link);
        }
    }

    async fn on_input_frame(
        &mut self,
        frame: InputFrame,
        link: Link,
        crossings: &mut Crossings<'_>,
    ) {
        let serial = frame.serial;
        let index = match self.find_control(link, serial, None, crossings).await {
            Lookup::Found(index) => index,
            Lookup::Later => return,
            Lookup::Unknown => {
                let last = frame.first_seq + frame.items.len() as u64 - 1;
                return self.answer_ended(link, serial, last).await;
            }
        };
        let control = &mut self.controls[index];
        let paste = &mut control.paste;
        let batch = control
            .log
            .accept(frame, now(), |event| filter_paste(paste, event, link.0));
        let id = control.log.id();
        let post_processing = self.incoming_peers.get(&control.fingerprint).map(to_pp);
        if let Some(batch) = batch {
            self.emulation_proxy
                .execute(id, batch, post_processing.unwrap_or_default());
        }
        self.send_ack(index).await;
    }

    /// The host moved on, or gave up.
    async fn on_input_leave(
        &mut self,
        (serial, mode, last_seq): (u32, u32, u64),
        link: Link,
        crossings: &mut Crossings<'_>,
    ) {
        crossings.leaves.remove(&(link.0, link.1, serial));
        // The answer may be the last one: count everything that was executed.
        self.absorb_reports();
        let found = self
            .find_control(link, serial, Some(last_seq), crossings)
            .await;
        if matches!(found, Lookup::Later) {
            return;
        }
        let Lookup::Found(index) = found else {
            // A `HandoverEnter` this overtook must not take effect any more.
            let current = crossings.completed.get(&link).map(|c| c.serial);
            if classify_handover(current, serial) == HandoverDisposition::Apply {
                let completed = CompletedHandover {
                    serial,
                    warp: HandoverWarpStatus::NotRequested,
                    layout: None,
                    topology_generation: 0,
                };
                crossings.completed.insert(link, completed);
            }
            return self.answer_ended_leave(link, serial, last_seq).await;
        };
        crossings.disown(link, serial);
        let control = &mut self.controls[index];
        control.exit = None;
        if let Some(void) = control.log.leave(last_seq, mode, now()) {
            self.emulation_proxy.void(void);
        }
        self.finish_leave(index, crossings).await;
    }

    async fn on_report(&mut self, report: Report, crossings: &mut Crossings<'_>) {
        if let Some(index) = self.record(&report) {
            if !self.finish_leave(index, crossings).await {
                self.send_ack(index).await;
            }
        }
    }

    /// What was executed until now counts, though nobody looked at the reports
    /// yet. The timer of the logs takes care of the answers.
    fn absorb_reports(&mut self) {
        while let Some(Some(report)) = self.report_rx.recv().now_or_never() {
            self.record(&report);
        }
    }

    fn record(&mut self, report: &Report) -> Option<usize> {
        let id = report.control;
        let index = self.controls.iter().position(|c| c.log.id() == id)?;
        let log = &mut self.controls[index].log;
        if let Some(seq) = report.applied {
            log.applied(report.attempt, seq, now());
        }
        if report.failed {
            log.failed(report.attempt);
        }
        Some(index)
    }

    async fn send_ack(&mut self, index: usize) {
        let control = &mut self.controls[index];
        if let Some(applied_seq) = control.log.poll_ack(now()) {
            let serial = control.log.serial();
            let link = control.link;
            self.reply_to(
                link,
                ProtoEvent::InputAck {
                    serial,
                    applied_seq,
                },
            )
            .await;
        }
    }

    /// End the control if everything up to its `InputLeave` was executed.
    async fn finish_leave(&mut self, index: usize, crossings: &mut Crossings<'_>) -> bool {
        let ready = self.controls[index].log.leave_ready().is_some();
        if ready {
            self.end_control(index, EndOfControl::Left, crossings).await;
        }
        ready
    }

    /// Release what the host holds and answer it. Nothing more of its input is
    /// executed.
    async fn end_control(
        &mut self,
        index: usize,
        mut end: EndOfControl,
        crossings: &mut Crossings<'_>,
    ) {
        // The answer is final.
        self.absorb_reports();
        let control = self.controls.remove(index);
        if end == EndOfControl::Lost && control.log.leave_ready().is_some() {
            end = EndOfControl::Left;
        }
        let serial = control.log.serial();
        self.emulation_proxy.void(control.log.current_attempt());
        self.emulation_proxy.end_control(control.log.id());
        if let Some(link) = control.link {
            crossings.disown(link, serial);
            crossings.leaves.remove(&(link.0, link.1, serial));
        }
        let stats = control.log.finish();
        log::info!("handover {serial}: {stats}");
        let ended = EndedControl {
            fingerprint: control.fingerprint,
            serial,
            applied: stats.applied,
            completed: end == EndOfControl::Left,
        };
        self.answer_end(control.link, &ended, end).await;
        self.ended_controls.push_back(ended);
        if self.ended_controls.len() > MAX_ENDED {
            self.ended_controls.pop_front();
        }
    }

    async fn answer_end(&self, link: Option<Link>, ended: &EndedControl, end: EndOfControl) {
        let serial = ended.serial;
        let (answer, acks) = match end {
            // Confirms everything the host asked for by itself.
            EndOfControl::Left => (ProtoEvent::HandoverLeaveAck { serial }, 1),
            EndOfControl::Lost => (ProtoEvent::OwnershipLost { serial }, LAST_ACKS),
            EndOfControl::Silent => return,
        };
        // First, so that the host reports only what really did not arrive.
        let applied_seq = ended.applied;
        for _ in 0..acks {
            self.reply_to(
                link,
                ProtoEvent::InputAck {
                    serial,
                    applied_seq,
                },
            )
            .await;
        }
        self.reply_to(link, answer).await;
    }

    fn ended_control(&self, link: Link, serial: u32) -> Option<&EndedControl> {
        let fingerprint = self.addr_to_fingerprint.get(&link.0)?;
        // The last one: a host that was restarted counts from 1 again.
        self.ended_controls
            .iter()
            .rfind(|ended| ended.serial == serial && ended.fingerprint == *fingerprint)
    }

    /// Input up to `last` for a control that is over or was never known.
    async fn answer_ended(&self, link: Link, serial: u32, last: u64) {
        match self.ended_control(link, serial) {
            // A repetition from before the answer to its `InputLeave`.
            Some(ended) if ended.completed && last <= ended.applied => {
                let applied_seq = ended.applied;
                self.reply_to(
                    Some(link),
                    ProtoEvent::InputAck {
                        serial,
                        applied_seq,
                    },
                )
                .await;
            }
            Some(ended) => self.answer_end(Some(link), ended, EndOfControl::Lost).await,
            None => {
                self.reply_to(Some(link), ProtoEvent::OwnershipLost { serial })
                    .await;
            }
        }
    }

    /// `InputLeave` for a control that is over or was never known.
    async fn answer_ended_leave(&self, link: Link, serial: u32, last_seq: u64) {
        let ended = self.ended_control(link, serial);
        let end = if last_seq <= ended.map_or(0, |ended| ended.applied) {
            EndOfControl::Left
        } else {
            EndOfControl::Lost
        };
        match ended {
            Some(ended) => self.answer_end(Some(link), ended, end).await,
            None if end == EndOfControl::Left => {
                self.reply_to(Some(link), ProtoEvent::HandoverLeaveAck { serial })
                    .await;
            }
            None => {
                self.reply_to(Some(link), ProtoEvent::OwnershipLost { serial })
                    .await;
            }
        }
    }

    /// A crossing by `fingerprint` is about to replace the running controls.
    /// `serial` is the one to come; `None` for a host without numbered input.
    /// Returns `false` if it has to wait: input of the same host is still on
    /// its way and must come first. The host asks again.
    async fn make_way(
        &mut self,
        fingerprint: &str,
        serial: Option<u32>,
        crossings: &mut Crossings<'_>,
    ) -> bool {
        let now = now();
        let mut clear = true;
        for index in (0..self.controls.len()).rev() {
            let control = &mut self.controls[index];
            let end = if control.fingerprint != fingerprint {
                EndOfControl::Lost
            } else if Some(control.log.serial()) == serial {
                // The host was restarted and counts from 1 again.
                EndOfControl::Silent
            } else {
                control.log.drain();
                if let Some(link) = control.link {
                    crossings.disown(link, control.log.serial());
                }
                let since = *control.superseded.get_or_insert(now);
                if serial.is_some() && now < since + MAKE_WAY {
                    clear = false;
                    continue;
                }
                EndOfControl::Lost
            };
            self.end_control(index, end, crossings).await;
        }
        clear
    }

    async fn end_all_controls(&mut self, reason: &str, crossings: &mut Crossings<'_>) {
        self.end_controls(reason, |_| true, crossings).await;
    }

    async fn end_controls(
        &mut self,
        reason: &str,
        mut which: impl FnMut(&Control) -> bool,
        crossings: &mut Crossings<'_>,
    ) {
        for index in (0..self.controls.len()).rev() {
            if which(&self.controls[index]) {
                let serial = self.controls[index].log.serial();
                log::warn!("ending handover {serial}: {reason}");
                self.end_control(index, EndOfControl::Lost, crossings).await;
            }
        }
    }

    /// The connection `link` is gone; its controls wait for the next one.
    fn unlink_controls(&mut self, link: Link, exits: &HashMap<Link, StoredExits>) {
        for control in self.controls_linked_to(link) {
            let serial = control.log.serial();
            log::info!("handover {serial} waits for a new connection");
            control.link = None;
            control.exits = exits.get(&link).filter(|e| e.serial == serial).copied();
        }
    }

    /// The cursor left through the way back. What the host sent before it
    /// learns about that still belongs here.
    fn drain_control(&mut self, link: Link, serial: u32, exit: &ProtoEvent) {
        let proxy = &self.emulation_proxy;
        let control = self
            .controls
            .iter_mut()
            .find(|c| c.link == Some(link) && c.log.serial() == serial);
        let Some(control) = control else {
            return;
        };
        control.log.drain();
        control.exit = Some(exit.clone());
        control.unanswered = 0;
        if matches!(
            exit,
            ProtoEvent::FileReturn { .. } | ProtoEvent::FilePreview { .. }
        ) {
            // The host keeps the button for the files it takes over. The drag
            // that ends here must not wait for the network.
            proxy.release_buttons(control.log.id());
        }
    }

    /// Every 100 ms: a control the cursor has left needs an end even if the
    /// host is there but does not ask for it.
    async fn check_drained_controls(&mut self, crossings: &mut Crossings<'_>) {
        let now = now();
        for control in &mut self.controls {
            let waiting = control.log.is_draining()
                && !control.log.leave_requested()
                && control.link.is_some()
                && control.log.heard_within(LINK_ALIVE, now);
            control.unanswered = if waiting { control.unanswered + 1 } else { 0 };
        }
        self.end_controls(
            "the host does not take the cursor back",
            |control| control.unanswered >= UNANSWERED_EXITS,
            crossings,
        )
        .await;
    }

    fn next_control_wakeup(&self) -> Option<Instant> {
        self.controls.iter().map(|c| c.log.next_wakeup()).min()
    }

    async fn on_control_wakeup(&mut self, crossings: &mut Crossings<'_>) {
        for index in (0..self.controls.len()).rev() {
            if !self.finish_leave(index, crossings).await {
                self.send_ack(index).await;
            }
        }
        let now = now();
        for control in &mut self.controls {
            if control.log.host_gave_up(now) {
                self.emulation_proxy.release_buttons(control.log.id());
            }
        }
        self.end_controls(
            "the host has been silent for too long",
            |control| control.log.expired(now),
            crossings,
        )
        .await;
    }

    fn post_processing_for_addr(&self, addr: SocketAddr) -> ReceivePostProcessing {
        self.addr_to_fingerprint
            .get(&addr)
            .and_then(|fp| self.incoming_peers.get(fp))
            .map(to_pp)
            .unwrap_or_default()
    }

    fn session_is_current(&self, addr: SocketAddr, session: ListenerSession) -> bool {
        self.listener.current_session(addr) == Some(session)
    }

    async fn request_capture_release(&self) -> bool {
        let (completion, completed) = oneshot::channel();
        self.event_tx
            .send(EmulationEvent::ReleaseNotify(completion))
            .expect("channel closed");
        tokio::time::timeout(Duration::from_secs(2), completed)
            .await
            .ok()
            .and_then(Result::ok)
            .unwrap_or(false)
    }

    #[allow(clippy::too_many_arguments)]
    async fn send_entry_metadata(
        &self,
        addr: SocketAddr,
        session: ListenerSession,
        post_processing: ReceivePostProcessing,
        bounds: Option<(u32, u32)>,
        layout: Option<DisplayLayout>,
        topology_epoch: u64,
        topology_generation: u32,
    ) -> bool {
        if !self.session_is_current(addr, session) {
            return false;
        }
        self.listener
            .reply(
                addr,
                session,
                ProtoEvent::ReceiverSensitivity {
                    mouse_sensitivity: post_processing.mouse_sensitivity,
                },
            )
            .await;
        if !self.session_is_current(addr, session) {
            return false;
        }
        if let Some((width, height)) = bounds {
            self.listener
                .reply(addr, session, ProtoEvent::Bounds { width, height })
                .await;
            if !self.session_is_current(addr, session) {
                return false;
            }
        }
        if let Some(layout) = layout {
            self.listener
                .reply(
                    addr,
                    session,
                    ProtoEvent::display_layout_generation(
                        layout,
                        topology_epoch,
                        topology_generation,
                    ),
                )
                .await;
            if !self.session_is_current(addr, session) {
                return false;
            }
        }
        true
    }

    async fn reply_handover_ack(
        &self,
        addr: SocketAddr,
        session: ListenerSession,
        serial: u32,
        transactional: bool,
        warp: HandoverWarpStatus,
    ) {
        let event = if transactional {
            ProtoEvent::HandoverAck { serial, warp }
        } else {
            ProtoEvent::Ack(serial)
        };
        self.listener.reply(addr, session, event).await;
    }

    async fn run(mut self) {
        let mut heartbeat_interval = tokio::time::interval(Duration::from_secs(5));
        let mut topology_interval = tokio::time::interval(Duration::from_secs(2));
        let mut leave_retry_interval = tokio::time::interval(Duration::from_millis(100));
        leave_retry_interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        let mut last_response = HashMap::new();
        let mut rejected_connections = HashMap::new();
        let mut last_topology = None;
        let mut topology_generation = 0u32;
        let mut completed_handovers: HashMap<(SocketAddr, ListenerSession), CompletedHandover> =
            HashMap::new();
        let mut legacy_enter_ready: HashSet<(SocketAddr, ListenerSession)> = HashSet::new();
        let mut input_owner_sessions: HashMap<(SocketAddr, ListenerSession), u32> = HashMap::new();
        let mut peer_capabilities: HashMap<(SocketAddr, ListenerSession), u32> = HashMap::new();
        let mut pending_leaves: HashMap<(SocketAddr, ListenerSession, u32), ProtoEvent> =
            HashMap::new();
        // Latest accepted `ExitEdges` per session. Kept across a heartbeat
        // pseudo-disconnect: the host stops resending once acknowledged.
        let mut exit_specs: HashMap<(SocketAddr, ListenerSession), StoredExits> = HashMap::new();
        let mut edge_limiters: HashMap<(SocketAddr, ListenerSession), EdgeReportLimiter> =
            HashMap::new();
        #[cfg(any(target_os = "macos", windows))]
        let mut seen_drops = std::collections::VecDeque::new();
        #[cfg(any(target_os = "macos", windows))]
        let mut preview = crate::file_transfer::drag::Preview::default();
        // Distinguish topology counters across daemon/peer restarts. A queued
        // datagram from an old same-address read loop can otherwise establish
        // a high generation after Begin and make the restarted sender's gen=1
        // refreshes look stale forever.
        let topology_epoch = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos() as u64;
        macro_rules! crossings {
            () => {
                &mut Crossings {
                    owners: &mut input_owner_sessions,
                    completed: &mut completed_handovers,
                    exits: &mut exit_specs,
                    leaves: &mut pending_leaves,
                }
            };
        }
        loop {
            let control_wakeup = self.next_control_wakeup();
            select! {
                report = self.report_rx.recv() => {
                    self.on_report(report.expect("channel closed"), crossings!()).await;
                }
                _ = wait_until(control_wakeup) => {
                    self.on_control_wakeup(crossings!()).await;
                }
                e = self.listener.next() => {match e {
                    Some(ListenEvent::Msg { event, addr, session }) => {
                        log::trace!("{} <-<-<-<-<- {addr} session {session}", ForLog(&event));
                        last_response.insert(addr, (session, now()));
                        for control in self.controls_linked_to((addr, session)) {
                            control.log.touch(now());
                        }
                        match event {
                            ProtoEvent::Enter(pos) => {
                                if !remote_input_allowed(&self.locked_hosts, addr) {
                                    log::debug!("dropping Enter from locked host {addr}");
                                } else if let Some(fingerprint) = self.listener.get_certificate_fingerprint(addr, session).await {
                                    if !self.session_is_current(addr, session) {
                                        continue;
                                    }
                                    self.make_way(&fingerprint, None, crossings!()).await;
                                    log::info!("releasing capture before legacy entry from {addr} session {session}");
                                    if !self.request_capture_release().await
                                        || !self.session_is_current(addr, session)
                                    {
                                        log::debug!("legacy entry was superseded while capture released");
                                        continue;
                                    }
                                    // A lost prior Leave must not let a fresh
                                    // crossing inherit held keys in the existing
                                    // backend handle.
                                    self.emulation_proxy.remove(addr);
                                    self.paste_filters.remove(&addr);
                                    let pp = self.post_processing_for_addr(addr);
                                    let layout = self.emulation_proxy.refresh_display_layout().await;
                                    let bounds = layout.as_ref().and_then(DisplayLayout::size);
                                    refresh_topology_generation(
                                        &mut last_topology,
                                        &mut topology_generation,
                                        &layout,
                                    );
                                    if !self.send_entry_metadata(
                                        addr,
                                        session,
                                        pp,
                                        bounds,
                                        layout,
                                        topology_epoch,
                                        topology_generation,
                                    ).await {
                                        continue;
                                    }
                                    legacy_enter_ready.insert((addr, session));
                                    input_owner_sessions.insert((addr, session), 0);
                                    self.listener.reply(addr, session, ProtoEvent::Ack(0)).await;
                                    if self.session_is_current(addr, session) {
                                        // Legacy entry: barriers follow the entry side.
                                        self.event_tx.send(EmulationEvent::Entered {
                                            addr,
                                            session,
                                            pos: to_ipc_pos(pos),
                                            fingerprint,
                                            exits: None,
                                            grid: false,
                                        }).expect("channel closed");
                                    }
                                }
                            }
                            ProtoEvent::HandoverEnter {
                                serial,
                                pos,
                                cross_fraction,
                            } => {
                                let key = (addr, session);
                                let transactional = peer_capabilities
                                    .get(&key)
                                    .is_some_and(|capabilities| {
                                        capabilities & CAP_TRANSACTIONAL_HANDOVER != 0
                                    });
                                if !remote_input_allowed(&self.locked_hosts, addr) {
                                    log::debug!("dropping handover {serial} from locked host {addr}");
                                    continue;
                                }
                                self.end_control_before_restart(key, serial, crossings!()).await;
                                match classify_handover(
                                    completed_handovers.get(&key).map(|completed| completed.serial),
                                    serial,
                                ) {
                                    HandoverDisposition::Reack => {
                                        // The release and warp already completed; only the Ack
                                        // was lost. Never apply either side effect twice. Entry
                                        // metadata is independently lossy, though, so repeat its
                                        // idempotent snapshot before repeating the Ack. Do not
                                        // resurrect a transaction whose local return barrier has
                                        // already revoked receive-side ownership.
                                        if input_owner_sessions.get(&key).copied() != Some(serial) {
                                            log::debug!(
                                                "withholding Ack for revoked handover {serial} from {addr} session {session}"
                                            );
                                            continue;
                                        }
                                        let completed = completed_handovers
                                            .get(&key)
                                            .expect("classified completed handover")
                                            .clone();
                                        let pp = self.post_processing_for_addr(addr);
                                        // Preserve the exact geometry used by
                                        // the original warp. A hotplug after a
                                        // lost Ack must not relabel a different
                                        // topology as the one that was applied.
                                        let layout = completed.layout.clone();
                                        let bounds = layout.as_ref().and_then(DisplayLayout::size);
                                        if self
                                            .send_entry_metadata(
                                                addr,
                                                session,
                                                pp,
                                                bounds,
                                                layout,
                                                topology_epoch,
                                                completed.topology_generation,
                                            )
                                            .await
                                        {
                                            self.reply_handover_ack(
                                                addr,
                                                session,
                                                serial,
                                                transactional,
                                                completed.warp,
                                            )
                                            .await;
                                        }
                                        continue;
                                    }
                                    HandoverDisposition::DropStale => {
                                        log::debug!(
                                            "dropping stale handover {serial} from {addr} session {session}"
                                        );
                                        continue;
                                    }
                                    HandoverDisposition::Apply => {}
                                }
                                let Some(fingerprint) = self
                                    .listener
                                    .get_certificate_fingerprint(addr, session)
                                    .await
                                else {
                                    continue;
                                };
                                if !self.session_is_current(addr, session) {
                                    continue;
                                }
                                let capabilities = peer_capabilities.get(&key).copied();
                                let reliable = reliable_session(capabilities);
                                if !self
                                    .make_way(&fingerprint, reliable.then_some(serial), crossings!())
                                    .await
                                {
                                    log::debug!("handover {serial} waits for the input of the last one");
                                    continue;
                                }
                                log::info!(
                                    "releasing capture before atomic handover {serial} from {addr} session {session}"
                                );
                                if !self.request_capture_release().await
                                    || !self.session_is_current(addr, session)
                                {
                                    log::debug!(
                                        "handover {serial} was superseded while capture released"
                                    );
                                    continue;
                                }
                                // Never carry pressed-key state from a prior
                                // crossing into this newer transaction when its
                                // Leave was lost.
                                self.emulation_proxy.remove(addr);
                                self.paste_filters.remove(&addr);
                                let (layout, warp) = if let Some(cross_fraction) = cross_fraction {
                                    let edge = entry_edge(pos);
                                    match self
                                        .emulation_proxy
                                        .warp_cursor_to_edge(edge, f64::from(cross_fraction))
                                        .await
                                    {
                                        Some(EdgeWarpOutcome::Applied(layout)) => {
                                            (Some(layout), HandoverWarpStatus::Applied)
                                        }
                                        Some(EdgeWarpOutcome::Unsupported) => {
                                            // Some emulation backends cannot place the cursor,
                                            // but can still report useful geometry for the peer.
                                            (
                                                self.emulation_proxy.refresh_display_layout().await,
                                                HandoverWarpStatus::Unsupported,
                                            )
                                        }
                                        None => {
                                            log::warn!(
                                                "handover {serial} cursor warp did not complete; withholding Ack"
                                            );
                                            continue;
                                        }
                                    }
                                } else {
                                    (
                                        self.emulation_proxy.refresh_display_layout().await,
                                        HandoverWarpStatus::NotRequested,
                                    )
                                };
                                if !self.session_is_current(addr, session) {
                                    continue;
                                }
                                let pp = self.post_processing_for_addr(addr);
                                let bounds = layout.as_ref().and_then(DisplayLayout::size);
                                refresh_topology_generation(
                                    &mut last_topology,
                                    &mut topology_generation,
                                    &layout,
                                );
                                let completed_layout = layout.clone();
                                if !self.send_entry_metadata(
                                    addr,
                                    session,
                                    pp,
                                    bounds,
                                    layout,
                                    topology_epoch,
                                    topology_generation,
                                ).await {
                                    continue;
                                }
                                input_owner_sessions.insert(key, serial);
                                let completed = CompletedHandover {
                                    serial,
                                    warp,
                                    layout: completed_layout,
                                    topology_generation,
                                };
                                completed_handovers.insert(key, completed.clone());
                                if reliable {
                                    self.controls.push(Control {
                                        fingerprint: fingerprint.clone(),
                                        log: ReceiveLog::new(serial, now()),
                                        link: Some(key),
                                        session,
                                        entered: session,
                                        pos,
                                        grid: grid_session(capabilities),
                                        completed,
                                        exits: None,
                                        paste: PasteFilter::default(),
                                        exit: None,
                                        unanswered: 0,
                                        superseded: None,
                                    });
                                }
                                self.reply_handover_ack(
                                    addr,
                                    session,
                                    serial,
                                    transactional,
                                    warp,
                                )
                                .await;
                                if self.session_is_current(addr, session) {
                                    self.event_tx.send(EmulationEvent::Entered {
                                        addr,
                                        session,
                                        pos: to_ipc_pos(pos),
                                        fingerprint,
                                        exits: exits_for_entry(exit_specs.get(&key), serial),
                                        grid: grid_session(peer_capabilities.get(&key).copied()),
                                    }).expect("channel closed");
                                }
                            }
                            ProtoEvent::Leave(_)
                                if !peer_capabilities
                                    .get(&(addr, session))
                                    .is_some_and(|capabilities| {
                                        capabilities & CAP_TRANSACTIONAL_HANDOVER != 0
                                    }) =>
                            {
                                self.emulation_proxy.remove(addr);
                                self.paste_filters.remove(&addr);
                                legacy_enter_ready.remove(&(addr, session));
                                input_owner_sessions.remove(&(addr, session));
                            }
                            ProtoEvent::Leave(mode) => {
                                log::debug!(
                                    "dropping unscoped Leave({mode}) from transactional peer {addr} session {session}"
                                );
                            }
                            ProtoEvent::HandoverLeave { serial, .. } => {
                                let key = (addr, session);
                                let disposition = classify_handover(
                                    completed_handovers
                                        .get(&key)
                                        .map(|completed| completed.serial),
                                    serial,
                                );
                                let revoke = handover_leave_revokes(
                                    completed_handovers
                                        .get(&key)
                                        .map(|completed| completed.serial),
                                    input_owner_sessions.get(&key).copied(),
                                    serial,
                                );
                                match disposition {
                                    HandoverDisposition::Apply => {
                                        completed_handovers.insert(
                                            key,
                                            CompletedHandover {
                                                serial,
                                                warp: HandoverWarpStatus::NotRequested,
                                                layout: None,
                                                topology_generation,
                                            },
                                        );
                                    }
                                    HandoverDisposition::Reack | HandoverDisposition::DropStale => {}
                                }
                                if revoke {
                                    #[cfg(any(target_os = "macos", windows))]
                                    preview.hide();
                                    self.emulation_proxy.remove(addr);
                                    self.paste_filters.remove(&addr);
                                    legacy_enter_ready.remove(&key);
                                    input_owner_sessions.remove(&key);
                                }
                                // Not what such a host sends, but as final.
                                let ended = self.addr_to_fingerprint.get(&addr).and_then(|fp| {
                                    self.controls.iter().position(|c| c.is(fp, serial))
                                });
                                if let Some(index) = ended {
                                    self.end_control(index, EndOfControl::Silent, crossings!()).await;
                                }
                                // The host answers a return `EdgeExit` with a
                                // `HandoverLeave` of the same serial (H7): that
                                // ends its retransmission like an Ack does.
                                pending_leaves.remove(&(addr, session, serial));
                                self.listener
                                    .reply(
                                        addr,
                                        session,
                                        ProtoEvent::HandoverLeaveAck { serial },
                                    )
                                    .await;
                            }
                            ProtoEvent::HandoverLeaveAck { serial } => {
                                pending_leaves.remove(&(addr, session, serial));
                            }
                            ProtoEvent::ExitEdges {
                                serial,
                                rev,
                                report_mask,
                                host_side,
                            } => {
                                let key = (addr, session);
                                // May be the first the host sends on a new
                                // connection. What it says there counts, also
                                // under a known revision: it may have been
                                // restarted.
                                let known = exit_specs.contains_key(&key);
                                let found = self.find_control(key, serial, None, crossings!()).await;
                                if matches!(found, Lookup::Later) {
                                    continue;
                                }
                                if !known {
                                    exit_specs.remove(&key);
                                }
                                match classify_exit_edges(
                                    self.session_is_current(addr, session),
                                    peer_capabilities.get(&key).copied(),
                                    exit_specs.get(&key),
                                    input_owner_sessions.get(&key).copied(),
                                    serial,
                                    rev,
                                ) {
                                    ExitEdgesDisposition::Drop => {
                                        log::debug!(
                                            "dropping ExitEdges {serial} rev {rev} from non-grid or replaced session {session} of {addr}"
                                        );
                                    }
                                    ExitEdgesDisposition::Ack { store, notify } => {
                                        let exits = ExitSpec::from_wire(report_mask, host_side);
                                        if store {
                                            exit_specs.insert(key, StoredExits { serial, rev, spec: exits });
                                        }
                                        // Ack duplicates and older ones too: the
                                        // host retries until it sees this exact pair.
                                        if self.capture_running {
                                            self.listener
                                                .reply(addr, session, ProtoEvent::ExitEdgesAck { serial, rev })
                                                .await;
                                        } else {
                                            log::debug!(
                                                "not confirming exits {serial} rev {rev}: capture is not running"
                                            );
                                        }
                                        if notify && self.session_is_current(addr, session) {
                                            self.event_tx
                                                .send(EmulationEvent::ExitEdgesChanged {
                                                    addr,
                                                    session,
                                                    exits,
                                                })
                                                .expect("channel closed");
                                        }
                                    }
                                }
                            }
                            msg @ (ProtoEvent::GroupLayout(_)
                            | ProtoEvent::GroupControl(_)
                            | ProtoEvent::UpdateOrder(_)
                            | ProtoEvent::UpdateReport(_)) => {
                                if !self.session_is_current(addr, session) {
                                    continue;
                                }
                                let Some(fingerprint) = self
                                    .listener
                                    .get_certificate_fingerprint(addr, session)
                                    .await
                                else {
                                    log::debug!("dropping {msg} from {addr}: no fingerprint for session {session}");
                                    continue;
                                };
                                self.event_tx
                                    .send(EmulationEvent::Group {
                                        addr,
                                        session,
                                        fingerprint,
                                        msg,
                                    })
                                    .expect("channel closed");
                            }
                            ProtoEvent::Input(event) => {
                                let transactional = peer_capabilities
                                    .get(&(addr, session))
                                    .is_some_and(|capabilities| {
                                        capabilities & CAP_TRANSACTIONAL_HANDOVER != 0
                                    });
                                if transactional {
                                    log::debug!(
                                        "dropping unscoped input from transactional peer {addr} session {session}"
                                    );
                                } else if !remote_session_owns_input(
                                    &self.locked_hosts,
                                    &input_owner_sessions,
                                    addr,
                                    session,
                                ) {
                                    log::trace!(
                                        "dropping input without active ownership from {addr} session {session}"
                                    );
                                } else {
                                    self.consume_input(event, addr);
                                }
                            }
                            #[cfg(any(target_os = "macos", windows))]
                            ProtoEvent::FileHover { serial } | ProtoEvent::FileDrop { serial, .. }
                            | ProtoEvent::FilePreview { serial, return_offer: None, .. } => {
                                let owned = classify_transactional_input(
                                    &self.locked_hosts, &input_owner_sessions, addr, session, serial,
                                ) == TransactionalInputDisposition::Consume;
                                let capable = peer_capabilities.get(&(addr, session))
                                    .is_some_and(|c| c & roamkey_proto::CAP_FILE_DRAG_V1 != 0);
                                let allowed = self.addr_to_fingerprint.get(&addr)
                                    .and_then(|fp| self.incoming_peers.get(fp))
                                    .is_some_and(|peer| peer.file_receive);
                                // 松手可能早于最后一帧拖影到达，已结束的交接不能重显。
                                let key = (addr, session, serial);
                                let current = owned && capable && !seen_drops.contains(&key);
                                if !accepts_file_frame(&event, current, allowed) {
                                    continue;
                                }
                                let offer_id = match event {
                                    ProtoEvent::FilePreview { preview: image, .. } => {
                                        if peer_capabilities.get(&(addr, session)).is_some_and(|c| c & roamkey_proto::CAP_DRAG_PREVIEW_V1 != 0) {
                                            preview.show(&image);
                                        }
                                        continue;
                                    }
                                    ProtoEvent::FileHover { .. } => {
                                        preview.show(&input_event::DragPreview::unnamed());
                                        continue;
                                    }
                                    ProtoEvent::FileDrop { offer_id, .. } => offer_id,
                                    _ => unreachable!(),
                                };
                                preview.hide();
                                if seen_drops.len() >= 64 {
                                    seen_drops.pop_front();
                                }
                                seen_drops.push_back(key);
                                // 等前面排队的移动处理完再读取落点。
                                self.emulation_proxy.refresh_display_layout().await;
                                // The service checks the session and the
                                // permission, and tells the user.
                                let _ = self.event_tx.send(EmulationEvent::FileDrop {
                                    addr, session, offer_id,
                                });
                            }
                            ProtoEvent::InputFrame(frame) => {
                                self.on_input_frame(frame, (addr, session), crossings!()).await;
                            }
                            ProtoEvent::InputLeave { serial, mode, last_seq } => {
                                #[cfg(any(target_os = "macos", windows))]
                                if input_owner_sessions.get(&(addr, session)) == Some(&serial) {
                                    preview.hide();
                                }
                                let leave = (serial, mode, last_seq);
                                self.on_input_leave(leave, (addr, session), crossings!()).await;
                            }
                            ProtoEvent::HandoverInput { serial, event } => {
                                if classify_transactional_input(
                                    &self.locked_hosts,
                                    &input_owner_sessions,
                                    addr,
                                    session,
                                    serial,
                                ) == TransactionalInputDisposition::Consume
                                    // One control never mixes both ways.
                                    && !self.is_reliable(addr, serial)
                                {
                                    self.consume_input(event, addr);
                                } else {
                                    log::debug!(
                                        "rejecting input for unowned handover {serial} from {addr} session {session}"
                                    );
                                    self.listener
                                        .reply(
                                            addr,
                                            session,
                                            ProtoEvent::OwnershipLost { serial },
                                        )
                                        .await;
                                }
                            }
                            ProtoEvent::Clipboard {
                                content: ClipboardPayload::FilePull { .. },
                                ..
                            } => {
                                // Pulls only travel from the dialed side to
                                // the dialer; this direction is invalid.
                                log::debug!("ignoring file pull from incoming peer {addr}");
                            }
                            ProtoEvent::Clipboard { from_fingerprint, content } => {
                                let peer = self.addr_to_fingerprint.get(&addr).filter(|fp| {
                                    self.incoming_peers
                                        .get(*fp)
                                        .is_some_and(|peer| incoming_may_receive(peer, &content))
                                });
                                if let Some(peer) = peer {
                                    // Service writes the local clipboard
                                    // (independently of input emulation,
                                    // which may be unavailable without
                                    // Accessibility), suppresses the
                                    // monitor's self-echo, and forwards to
                                    // other peers honoring the
                                    // (originator, content) gate.
                                    self.event_tx.send(EmulationEvent::ClipboardReceived {
                                        addr,
                                        peer: peer.clone(),
                                        from_fingerprint,
                                        content,
                                    }).expect("channel closed");
                                } else {
                                    log::debug!(
                                        "dropping clipboard frame from {addr}: receive gate for this content disabled or unauthorized peer"
                                    );
                                }
                            }
                            ProtoEvent::HostInputState { state, generation } => {
                                if let Some(fingerprint) =
                                    self.addr_to_fingerprint.get(&addr).cloned()
                                {
                                    if !accept_host_input_state(
                                        &mut self.latest_host_input_states,
                                        addr,
                                        state,
                                        generation,
                                    ) {
                                        log::warn!(
                                            "dropping stale or contradictory host-input state from {addr}: {state:?} generation {generation}"
                                        );
                                    } else {
                                        if update_locked_host(&mut self.locked_hosts, addr, state) {
                                            // Independent teardown in case the
                                            // sender's following Leave or key-up
                                            // datagrams are lost.
                                            self.emulation_proxy.remove(addr);
                                            self.paste_filters.remove(&addr);
                                            input_owner_sessions.remove(&(addr, session));
                                            // It stopped capturing before it
                                            // reported the lock; keys from
                                            // before that still belong here.
                                            for control in self.controls_linked_to((addr, session)) {
                                                control.log.drain();
                                            }
                                        }
                                        self.event_tx
                                            .send(EmulationEvent::RemoteHostState {
                                                addr,
                                                fingerprint,
                                                state,
                                            })
                                            .expect("channel closed");
                                        self.listener
                                            .reply(
                                                addr,
                                                session,
                                                ProtoEvent::HostInputStateAck {
                                                    state,
                                                    generation,
                                                },
                                            )
                                            .await;
                                    }
                                } else {
                                    log::warn!(
                                        "dropping host-input state from unmapped peer {addr}"
                                    );
                                }
                            }
                            ProtoEvent::Ping => self.listener.reply(addr, session, ProtoEvent::Pong(self.emulation_proxy.emulation_active.get())).await,
                            // Peer's version handshake. Echo our own
                            // commit back so the peer's connect-side
                            // receive_loop populates its `peer_commit`,
                            // AND publish a PeerHello upward so our
                            // service can populate ours from the listen
                            // side too — the connect side is the primary
                            // path, but if the outbound direction is
                            // broken (one-way setup, NAT, peer's TCP
                            // listener down) the version display would
                            // otherwise silently say "unknown" while
                            // the peer is in fact happily talking to us.
                            ProtoEvent::Hello {
                                commit,
                                capabilities,
                                ..
                            } => {
                                peer_capabilities.insert((addr, session), capabilities);
                                self.listener.reply(addr, session, ProtoEvent::hello(local_commit())).await;
                                let fingerprint = self.addr_to_fingerprint.get(&addr).cloned();
                                self.event_tx.send(EmulationEvent::PeerHello { addr, commit, fingerprint, capabilities }).expect("channel closed");
                            }
                            // Capturing peer told us where on its own
                            // screen the user's cursor was, as a
                            // normalized fraction (nx, ny) ∈ [0, 1]
                            // plus the entry side (from our frame).
                            // Scale against our live display bounds
                            // and pin the on-axis dimension to the
                            // matching edge so the cursor lands at
                            // the visually-corresponding point.
                            // Works without a prior Bounds round-trip,
                            // so the very first crossing of a session
                            // also lands at the visually-corresponding
                            // point. The cross-axis multiply is
                            // clamped to dim - 1 so a host edge
                            // (nx == 1.0 or ny == 1.0) doesn't compute
                            // one pixel past the addressable column.
                            ProtoEvent::CursorPos { pos, nx, ny } => {
                                if !remote_input_allowed(&self.locked_hosts, addr) {
                                    log::trace!("dropping cursor warp from locked host {addr}");
                                } else if !legacy_enter_ready.contains(&(addr, session)) {
                                    // A legacy CursorPos can be reordered ahead
                                    // of Enter. Never warp until local capture
                                    // release for that exact session completed.
                                    log::debug!(
                                        "dropping cursor-first legacy warp from {addr} session {session}"
                                    );
                                } else {
                                    let (edge, cross_fraction) = match pos {
                                        Position::Left => (DisplayEdge::Left, ny),
                                        Position::Right => (DisplayEdge::Right, ny),
                                        Position::Top => (DisplayEdge::Top, nx),
                                        Position::Bottom => (DisplayEdge::Bottom, nx),
                                    };
                                    log::info!(
                                        "[cursor-pos] recv pos={pos:?} nx={nx:.3} ny={ny:.3} — projecting onto {edge:?} display contour"
                                    );
                                    let _ = self
                                        .emulation_proxy
                                        .warp_cursor_to_edge(edge, f64::from(cross_fraction))
                                        .await;
                                }
                            }
                            _ => {}
                        }
                    }
                    Some(ListenEvent::Accept { addr, session, fingerprint }) => {
                        // A reused UDP address is a distinct authenticated
                        // session. Do not let the old heartbeat make it look
                        // responsive before this connection speaks.
                        last_response.remove(&addr);
                        let mut replaced: Vec<_> = self.controls.iter().filter_map(|c| c.link).collect();
                        replaced.retain(|link| link.0 == addr);
                        for link in replaced {
                            self.unlink_controls(link, &exit_specs);
                        }
                        completed_handovers.retain(|(candidate, _), _| *candidate != addr);
                        legacy_enter_ready.retain(|(candidate, _)| *candidate != addr);
                        input_owner_sessions.retain(|(candidate, _), _| *candidate != addr);
                        peer_capabilities.retain(|(candidate, _), _| *candidate != addr);
                        pending_leaves.retain(|(candidate, _, _), _| *candidate != addr);
                        exit_specs.retain(|(candidate, _), _| *candidate != addr);
                        edge_limiters.retain(|(candidate, _), _| *candidate != addr);
                        // Destroy any handle owned by the prior authenticated
                        // session before a same-address replacement can send
                        // input. This releases its pressed keys in the backend.
                        self.emulation_proxy.forget(addr);
                        self.paste_filters.remove(&addr);
                        log::debug!("accepted inbound DTLS session {session} from {addr}");
                        // A new authenticated session starts in unknown/unlocked
                        // transport state. A still-locked sender immediately
                        // re-publishes Locked from its retained recovery state.
                        self.locked_hosts.remove(&addr);
                        self.latest_host_input_states.remove(&addr);
                        self.addr_to_fingerprint.insert(addr, fingerprint.clone());
                        // Pre-cache the per-handle post-processing so
                        // EmulationTask can pick it up the moment the
                        // first Input from this addr arrives.
                        let pp = self.post_processing_for_addr(addr);
                        self.emulation_proxy.set_post_processing(addr, pp);
                        self.event_tx.send(EmulationEvent::Connected {
                            addr,
                            session,
                            fingerprint,
                        }).expect("channel closed");
                    }
                    Some(ListenEvent::Disconnected { addr, session }) => {
                        if last_response
                            .get(&addr)
                            .is_some_and(|(current, _)| *current == session)
                        {
                            last_response.remove(&addr);
                        }
                        self.locked_hosts.remove(&addr);
                        self.latest_host_input_states.remove(&addr);
                        let fingerprint = self.addr_to_fingerprint.remove(&addr);
                        self.unlink_controls((addr, session), &exit_specs);
                        completed_handovers.remove(&(addr, session));
                        legacy_enter_ready.remove(&(addr, session));
                        input_owner_sessions.remove(&(addr, session));
                        peer_capabilities.remove(&(addr, session));
                        pending_leaves.retain(|(candidate, generation, _), _| {
                            *candidate != addr || *generation != session
                        });
                        exit_specs.remove(&(addr, session));
                        edge_limiters.remove(&(addr, session));
                        self.emulation_proxy.forget(addr);
                        self.paste_filters.remove(&addr);
                        self.event_tx.send(EmulationEvent::Disconnected {
                            addr,
                            session,
                            fingerprint,
                        }).expect("channel closed");
                    }
                    Some(ListenEvent::Rejected { fingerprint }) => {
                        if rejected_connections.insert(fingerprint.clone(), Instant::now())
                            .is_none_or(|i| i.elapsed() >= Duration::from_secs(2)) {
                                self.event_tx.send(EmulationEvent::ConnectionAttempt { fingerprint }).expect("channel closed");
                            }
                    }
                    None => break
                }}
                event = self.emulation_proxy.event() => {
                    if matches!(event, EmulationEvent::EmulationDisabled) {
                        self.end_all_controls("input emulation stopped", crossings!()).await;
                    }
                    self.event_tx.send(event).expect("channel closed");
                }
                request = self.request_rx.recv() => match request.expect("channel closed") {
                    // reenable emulation
                    EmulationRequest::Reenable => self.emulation_proxy.reenable(),
                    // notify the other end that we hit a barrier (should release capture)
                    EmulationRequest::Release { addr, session, handover, drag, side, fraction } => {
                        // Leave(0) remains the legacy handover signal so a
                        // new sender stays safe with old receivers. Only a
                        // one-way EnterOnly edge opts into the new mode: no
                        // Enter+CursorPos will follow, so the peer must use
                        // its own modeled host warp when releasing.
                        let mode = if handover {
                            LEAVE_HANDOVER
                        } else {
                            LEAVE_RELEASE_ONLY
                        };
                        if self.session_is_current(addr, session) {
                            // The local pointer crossed the exact return barrier,
                            // so this session must stop injecting immediately.
                            // Waiting for the reciprocal Leave makes held-key
                            // cleanup depend on another lossy datagram and lets
                            // stale input race the new local capture.
                            let serial = input_owner_sessions.remove(&(addr, session));
                            #[cfg(any(target_os = "macos", windows))]
                            if serial.is_some() {preview.hide();}
                            legacy_enter_ready.remove(&(addr, session));
                            self.emulation_proxy.remove(addr);
                            self.paste_filters.remove(&addr);
                            let transactional = peer_capabilities
                                .get(&(addr, session))
                                .is_some_and(|capabilities| {
                                    capabilities & CAP_TRANSACTIONAL_HANDOVER != 0
                                });
                            if let Some(serial) = serial.filter(|_| transactional) {
                                edge_limiters.remove(&(addr, session));
                                let leave = release_leave_event(
                                    serial,
                                    handover,
                                    peer_capabilities.get(&(addr, session)).copied().unwrap_or(0),
                                    drag,
                                    side,
                                    fraction,
                                );
                                // A return `EdgeExit` rides the same retry queue
                                // as the `HandoverLeave` it replaces.
                                pending_leaves.insert((addr, session, serial), leave.clone());
                                self.drain_control((addr, session), serial, &leave);
                                self.listener.reply(addr, session, leave).await;
                            } else if !transactional {
                                self.listener
                                    .reply(addr, session, ProtoEvent::Leave(mode))
                                    .await;
                            }
                        }
                    }
                    EmulationRequest::ReportEdge { addr, session, side, fraction } => {
                        if !self.session_is_current(addr, session) {
                            continue;
                        }
                        let key = (addr, session);
                        let Some((serial, event)) = edge_report_event(
                            peer_capabilities.get(&key).copied(),
                            input_owner_sessions.get(&key).copied(),
                            side,
                            fraction,
                        ) else {
                            log::debug!("not reporting edge {side:?} to {addr} session {session}: no owned grid crossing");
                            continue;
                        };
                        // Not retried: pushing on re-reports after the interval.
                        if edge_limiters
                            .entry(key)
                            .or_default()
                            .allow(serial, side, Instant::now())
                        {
                            self.listener.reply(addr, session, event).await;
                        }
                    }
                    EmulationRequest::ChangePort(port) => {
                        self.listener.request_port_change(port);
                        let result = self.listener.port_changed().await;
                        self.event_tx.send(EmulationEvent::PortChanged(result)).expect("channel closed");
                    }
                    EmulationRequest::SetIncomingPeers(peers) => {
                        self.incoming_peers = peers;
                        let peers = self.incoming_peers.clone();
                        self.end_controls(
                            "the host is no longer authorized",
                            |control| !is_authorized(&peers, &control.fingerprint),
                            crossings!(),
                        )
                        .await;
                        // Re-resolve every known address so the live
                        // backend picks up changes for currently-
                        // active peers, not just future ones.
                        let known_addrs: Vec<SocketAddr> = self.addr_to_fingerprint.keys().copied().collect();
                        for addr in known_addrs {
                            let pp = self.post_processing_for_addr(addr);
                            self.emulation_proxy.set_post_processing(addr, pp);
                            // Push the updated sensitivity to the
                            // capturing peer over the wire so their
                            // wall-press auto-release model matches
                            // immediately, without waiting for the
                            // next cross-back-then-cross-forward.
                            if let Some(session) = self.listener.current_session(addr) {
                                self.listener.reply(addr, session, ProtoEvent::ReceiverSensitivity {
                                    mouse_sensitivity: pp.mouse_sensitivity,
                                }).await;
                            }
                        }
                    }
                    EmulationRequest::SendClipboard { from_fingerprint, content, exclude_ips } => {
                        let mut targets = reverse_clipboard_targets(
                            &self.addr_to_fingerprint,
                            &self.incoming_peers,
                            &exclude_ips,
                            &content,
                        );
                        let required_capability = match &content {
                            ClipboardPayload::TextOffer(_) => Some(CAP_LARGE_TEXT_V1),
                            ClipboardPayload::ImageOffer(_) => Some(CAP_IMAGE_CLIPBOARD_V1),
                            _ => None,
                        };
                        if let Some(required_capability) = required_capability {
                            let sorted = capability_targets(targets.into_iter().map(|addr| {
                                let session = self.listener.current_session(addr);
                                let capabilities =
                                    session.and_then(|s| peer_capabilities.get(&(addr, s)));
                                (addr, capabilities.copied())
                            }), required_capability);
                            if matches!(content, ClipboardPayload::TextOffer(_)) {
                                if let ClipboardPayload::TextOffer(offer) = &content {
                                    for addr in sorted.outdated.iter().copied() {
                                        if let Some(fingerprint) = self.addr_to_fingerprint.get(&addr) {
                                            self.event_tx.send(EmulationEvent::TextPeerOutdated {
                                                addr,
                                                fingerprint: fingerprint.clone(),
                                                offer_id: offer.id,
                                            }).expect("channel closed");
                                        }
                                    }
                                }
                            }
                            targets = sorted.capable;
                        }
                        let event = ProtoEvent::Clipboard { from_fingerprint, content };
                        // Check the wire size once rather than having
                        // every per-peer reply reject it.
                        if !targets.is_empty() {
                            if let Err(e) = encode_clipboard_event(&event) {
                                log::warn!("not sending clipboard back to incoming peers: {e}");
                                continue;
                            }
                        }
                        for addr in targets {
                            let Some(session) = self.listener.current_session(addr) else {
                                continue;
                            };
                            log::info!("sending clipboard back to incoming peer {addr}");
                            self.listener.reply(addr, session, event.clone()).await;
                        }
                    }
                    EmulationRequest::SendToPeer { addr, event } => {
                        match self.listener.current_session(addr) {
                            Some(session) => self.listener.reply(addr, session, event).await,
                            None => log::debug!("no session to {addr}; dropping {}", ForLog(&event)),
                        }
                    }
                    EmulationRequest::CaptureRunning(running) => self.capture_running = running,
                    EmulationRequest::Flush(done) => {
                        let _ = done.send(());
                    }
                    EmulationRequest::Terminate => break,
                },
                _ = heartbeat_interval.tick() => {
                    let timed_out: Vec<_> = last_response
                        .iter()
                        .filter_map(|(&addr, &(session, instant))| {
                            (now().saturating_duration_since(instant) > Duration::from_secs(1))
                                .then_some((addr, session))
                        })
                        .collect();
                    for (addr, session) in timed_out {
                        // The map is keyed by address, so verify the exact
                        // generation before removing a timeout snapshot that
                        // could have been superseded by a newer session.
                        if !last_response.get(&addr).is_some_and(|(current, instant)| {
                            *current == session
                                && now().saturating_duration_since(*instant) > Duration::from_secs(1)
                        }) {
                            continue;
                        }
                        // Such a host keeps the control through a stall. Its
                        // keys are released by their lease, and the control
                        // ends by itself if the silence goes on.
                        if self.controls_linked_to((addr, session)).next().is_some() {
                            continue;
                        }
                        last_response.remove(&addr);
                        if !self.session_is_current(addr, session) {
                            continue;
                        }

                        // Preserve and report the exact active transaction
                        // before clearing it. This lets an entirely idle
                        // sender leave Sending immediately instead of waiting
                        // for another input event to discover ownership loss.
                        // Legacy peers receive no new control frame.
                        if let Some(event) = heartbeat_ownership_loss(
                            &peer_capabilities,
                            &input_owner_sessions,
                            addr,
                            session,
                        ) {
                            self.listener.reply(addr, session, event).await;
                            if !self.session_is_current(addr, session) {
                                continue;
                            }
                        }

                        log::warn!(
                            "releasing keys: {addr} session {session} not responding!"
                        );
                        self.locked_hosts.remove(&addr);
                        self.latest_host_input_states.remove(&addr);
                        self.emulation_proxy.remove(addr);
                        self.paste_filters.remove(&addr);
                        // A retry on this still-authenticated session must
                        // re-run release/warp and recreate the return barrier
                        // after the pseudo-disconnect. Re-Acking the prior
                        // completed serial would resume input without those
                        // side effects.
                        completed_handovers.remove(&(addr, session));
                        legacy_enter_ready.remove(&(addr, session));
                        input_owner_sessions.remove(&(addr, session));
                        self.event_tx
                            .send(EmulationEvent::Disconnected {
                                addr,
                                session,
                                fingerprint: None,
                            })
                            .expect("channel closed");
                    }
                }
                _ = leave_retry_interval.tick() => {
                    #[cfg(any(target_os = "macos", windows))]
                    preview.expire();
                    let retries: Vec<_> = pending_leaves
                        .iter()
                        .map(|(&(addr, session, serial), event)| {
                            (addr, session, serial, event.clone())
                        })
                        .collect();
                    for (addr, session, serial, event) in retries {
                        if self.session_is_current(addr, session) {
                            self.listener
                                .reply(
                                    addr,
                                    session,
                                    event,
                                )
                                .await;
                        } else {
                            pending_leaves.remove(&(addr, session, serial));
                        }
                    }
                    self.check_drained_controls(crossings!()).await;
                }
                _ = topology_interval.tick() => {
                    // Republish the complete current topology to every
                    // actively responding peer, even when it is unchanged.
                    // These are UDP datagrams with no topology Ack; advancing
                    // a global "last sent" cache after one fire-and-forget
                    // send made a single lost Layout permanent until another
                    // hotplug or Enter. The two-second refresh is cheap and
                    // makes both packet loss and listener replacement
                    // self-healing. Old peers ignore the extension event.
                    let bounds = self.emulation_proxy.display_bounds();
                    let layout = self.emulation_proxy.display_layout();
                    refresh_topology_generation(
                        &mut last_topology,
                        &mut topology_generation,
                        &layout,
                    );
                    let addrs: Vec<(SocketAddr, ListenerSession)> = last_response
                        .iter()
                        .map(|(&addr, &(session, _))| (addr, session))
                        .collect();
                    for &(addr, session) in &addrs {
                        let pp = self.post_processing_for_addr(addr);
                        self.listener.reply(
                            addr,
                            session,
                            ProtoEvent::ReceiverSensitivity {
                                mouse_sensitivity: pp.mouse_sensitivity,
                            },
                        ).await;
                    }
                    if let Some((width, height)) = bounds {
                        for &(addr, session) in &addrs {
                            self.listener.reply(addr, session, ProtoEvent::Bounds { width, height }).await;
                        }
                    }
                    if let Some(layout) = layout {
                        for (addr, session) in addrs {
                            self.listener.reply(
                                addr,
                                session,
                                ProtoEvent::display_layout_generation(
                                    layout.clone(),
                                    topology_epoch,
                                    topology_generation,
                                ),
                            ).await;
                        }
                    }
                }
            }
        }
        self.end_all_controls("shutting down", crossings!()).await;
        self.listener.terminate().await;
        self.emulation_proxy.terminate().await;
    }
}

/// proxy handling the actual input emulation,
/// discarding events when it is disabled
pub(crate) struct EmulationProxy {
    emulation_active: Rc<Cell<bool>>,
    exit_requested: Rc<Cell<bool>>,
    request_tx: Sender<ProxyRequest>,
    event_rx: Receiver<EmulationEvent>,
    task: JoinHandle<()>,
    /// Cached display bounds. Refreshed each time the underlying
    /// InputEmulation is (re)created. `None` until the first
    /// successful query, or if the active backend doesn't report
    /// geometry.
    display_bounds: Rc<Cell<Option<(u32, u32)>>>,
    /// Cached full monitor topology paired with `display_bounds` from the same
    /// backend query. Refreshed every two seconds while emulation is active.
    display_layout: Rc<RefCell<Option<DisplayLayout>>>,
    /// Shared with the task, so that input already in its queue can be voided.
    gate: Rc<RefCell<AttemptGate>>,
}

/// What became of a [`Batch`]. `applied` comes before `failed`.
struct Report {
    /// [`ReceiveLog::id`]
    control: u64,
    attempt: Attempt,
    applied: Option<u64>,
    failed: bool,
}

/// Where the emulation comes from.
enum Source {
    System(Option<input_emulation::Backend>),
    #[cfg(test)]
    Test(Box<dyn Fn() -> Result<InputEmulation, InputEmulationError>>),
}

impl From<Option<input_emulation::Backend>> for Source {
    fn from(backend: Option<input_emulation::Backend>) -> Self {
        Self::System(backend)
    }
}

impl Source {
    async fn create(&self) -> Result<InputEmulation, InputEmulationError> {
        match self {
            Self::System(backend) => Ok(InputEmulation::new(*backend).await?),
            #[cfg(test)]
            Self::Test(create) => create(),
        }
    }
}

enum ProxyRequest {
    Input(Event, SocketAddr),
    /// Input of a [`Control`]; answered with a [`Report`] in any case, also
    /// while there is no emulation.
    Execute {
        control: u64,
        batch: Batch,
        post_processing: ReceivePostProcessing,
    },
    /// Release the mouse buttons a control holds without waiting for the host.
    ReleaseButtons(u64),
    /// Release everything a control holds.
    EndControl(u64),
    Remove(SocketAddr),
    /// Terminal DTLS teardown. Unlike `Remove`, also discard per-address
    /// settings because a reconnect normally arrives from a new ephemeral
    /// socket and must not leave one cache entry behind per old session.
    Forget(SocketAddr),
    Terminate,
    Reenable,
    /// Warp the local cursor to an absolute position. Used on
    /// `Enter` to seat the cursor at the entry edge so the
    /// capturing peer's wall-press model is synchronized.
    WarpToEdge(DisplayEdge, f64, oneshot::Sender<Option<EdgeWarpOutcome>>),
    /// Query and cache a fresh topology snapshot on the emulation task. Entry
    /// metadata uses this instead of the periodic cache so a hotplug cannot
    /// split cursor placement and advertised geometry across generations.
    RefreshDisplayLayout(oneshot::Sender<Option<DisplayLayout>>),
    /// Set the receive-side post-processing for events arriving
    /// from `addr`. Resolved by ListenTask from the persistent
    /// authorized-peers table; cached on the EmulationTask side
    /// keyed by addr until a handle exists, then pushed into
    /// InputEmulation by handle.
    SetPostProcessing(SocketAddr, ReceivePostProcessing),
}

impl EmulationProxy {
    fn new(backend: Source, report_tx: Sender<Report>) -> Self {
        let gate = Rc::new(RefCell::new(AttemptGate::default()));
        let (request_tx, request_rx) = channel();
        let (event_tx, event_rx) = channel();
        let emulation_active = Rc::new(Cell::new(false));
        let exit_requested = Rc::new(Cell::new(false));
        let display_bounds = Rc::new(Cell::new(None));
        let display_layout = Rc::new(RefCell::new(None));
        let emulation_task = EmulationTask {
            backend,
            exit_requested: exit_requested.clone(),
            display_bounds: display_bounds.clone(),
            display_layout: display_layout.clone(),
            post_processing: HashMap::new(),
            request_rx,
            event_tx,
            handles: Default::default(),
            next_id: 0,
            #[cfg(windows)]
            peer_buttons: Default::default(),
            executor: Executor {
                gate: gate.clone(),
                report_tx,
            },
            controls: HashMap::new(),
            retired: Vec::new(),
            refusing: false,
        };
        let task = spawn_local(emulation_task.run());
        Self {
            emulation_active,
            exit_requested,
            request_tx,
            task,
            event_rx,
            display_bounds,
            display_layout,
            gate,
        }
    }

    /// Display geometry of this device (cached). Refreshed each
    /// time the input emulation backend is (re)created.
    pub(crate) fn display_bounds(&self) -> Option<(u32, u32)> {
        self.display_bounds.get()
    }

    /// Full display topology paired with [`Self::display_bounds`].
    pub(crate) fn display_layout(&self) -> Option<DisplayLayout> {
        self.display_layout.borrow().clone()
    }

    /// Complete only after the active backend has applied the warp. The wire
    /// Ack for an atomic handover is held behind this completion so the sender
    /// cannot flush input while the cursor still belongs to the old screen.
    pub(crate) async fn warp_cursor_to_edge(
        &self,
        edge: DisplayEdge,
        cross_fraction: f64,
    ) -> Option<EdgeWarpOutcome> {
        if !self.emulation_active.get() {
            return None;
        }
        let (completion, completed) = oneshot::channel();
        if self
            .request_tx
            .send(ProxyRequest::WarpToEdge(edge, cross_fraction, completion))
            .is_err()
        {
            return None;
        }
        completed.await.unwrap_or(None)
    }

    /// Fetch geometry from the live backend rather than relying on the
    /// two-second cache used for background topology announcements.
    pub(crate) async fn refresh_display_layout(&self) -> Option<DisplayLayout> {
        if !self.emulation_active.get() {
            return None;
        }
        let (completion, completed) = oneshot::channel();
        if self
            .request_tx
            .send(ProxyRequest::RefreshDisplayLayout(completion))
            .is_err()
        {
            return None;
        }
        completed.await.unwrap_or(None)
    }

    /// Fire-and-forget per-addr post-processing update. Persists in
    /// the EmulationTask cache so settings survive backend respawns
    /// (CGEventTap timeout, portal session restart, etc.) and so a
    /// handle created later for this addr inherits the right values.
    pub(crate) fn set_post_processing(
        &self,
        addr: SocketAddr,
        post_processing: ReceivePostProcessing,
    ) {
        let _ = self
            .request_tx
            .send(ProxyRequest::SetPostProcessing(addr, post_processing));
    }

    async fn event(&mut self) -> EmulationEvent {
        let event = self.event_rx.recv().await.expect("channel closed");
        if let EmulationEvent::EmulationEnabled = event {
            self.emulation_active.replace(true);
        }
        if let EmulationEvent::EmulationDisabled = event {
            self.emulation_active.replace(false);
        }
        event
    }

    fn consume(&self, event: Event, addr: SocketAddr) {
        // ignore events if emulation is currently disabled
        if self.emulation_active.get() {
            self.request_tx
                .send(ProxyRequest::Input(event, addr))
                .expect("channel closed");
        }
    }

    /// Unlike [`Self::consume`] this never drops input silently.
    fn execute(&self, control: u64, batch: Batch, post_processing: ReceivePostProcessing) {
        self.request(ProxyRequest::Execute {
            control,
            batch,
            post_processing,
        });
    }

    /// Whatever is queued under `attempt` is not executed any more.
    fn void(&self, attempt: Attempt) {
        self.gate.borrow_mut().fail(attempt);
    }

    fn release_buttons(&self, control: u64) {
        self.request(ProxyRequest::ReleaseButtons(control));
    }

    fn end_control(&self, control: u64) {
        self.request(ProxyRequest::EndControl(control));
    }

    fn request(&self, request: ProxyRequest) {
        self.request_tx.send(request).expect("channel closed");
    }

    fn remove(&self, addr: SocketAddr) {
        self.request_tx
            .send(ProxyRequest::Remove(addr))
            .expect("channel closed");
    }

    fn forget(&self, addr: SocketAddr) {
        self.request_tx
            .send(ProxyRequest::Forget(addr))
            .expect("channel closed");
    }

    fn reenable(&self) {
        self.request_tx
            .send(ProxyRequest::Reenable)
            .expect("channel closed");
    }

    async fn terminate(&mut self) {
        self.exit_requested.replace(true);
        self.request_tx
            .send(ProxyRequest::Terminate)
            .expect("channel closed");
        let _ = (&mut self.task).await;
    }
}

/// Whether to act on a frame about dragged files. `current`: it belongs to the
/// crossing in progress and that one has had no drop yet. With receiving
/// turned off (not `allowed`) only the drop itself counts, to be refused
/// visibly.
#[cfg(any(target_os = "macos", windows))]
fn accepts_file_frame(event: &ProtoEvent, current: bool, allowed: bool) -> bool {
    current && (allowed || matches!(event, ProtoEvent::FileDrop { .. }))
}

/// Mouse buttons each peer holds down on this computer. The Windows backend
/// does not release them with the handle as the macOS one does, and the
/// button-up of files dragged back never arrives: the host keeps it. A button
/// left down would keep the cursor from leaving this computer again.
#[cfg(any(windows, test))]
#[derive(Default)]
struct PeerButtons(HashMap<SocketAddr, HashSet<u32>>);

#[cfg(any(windows, test))]
impl PeerButtons {
    fn track(&mut self, addr: SocketAddr, event: &Event) {
        let Event::Pointer(input_event::PointerEvent::Button { button, state, .. }) = event else {
            return;
        };
        let held = self.0.entry(addr).or_default();
        if *state == 0 {
            held.remove(button);
        } else {
            held.insert(*button);
        }
    }

    /// Forget `addr`; the events that release what it still held.
    fn release(&mut self, addr: SocketAddr) -> Vec<Event> {
        let held = self.0.remove(&addr).unwrap_or_default();
        held.into_iter()
            .map(|button| {
                Event::Pointer(input_event::PointerEvent::Button {
                    time: 0,
                    button,
                    state: 0,
                })
            })
            .collect()
    }

    /// Forget everyone; the events that release what they still held.
    fn release_all(
        &mut self,
        handles: &HashMap<SocketAddr, EmulationHandle>,
    ) -> Vec<(EmulationHandle, Event)> {
        let peers: Vec<SocketAddr> = self.0.keys().copied().collect();
        let mut events = Vec::new();
        for addr in peers {
            let held = self.release(addr);
            if let Some(&handle) = handles.get(&addr) {
                events.extend(held.into_iter().map(|event| (handle, event)));
            }
        }
        events
    }
}

/// Answers for the input of controls.
struct Executor {
    gate: Rc<RefCell<AttemptGate>>,
    report_tx: Sender<Report>,
}

impl Executor {
    fn admits(&self, attempt: Attempt) -> bool {
        self.gate.borrow().admits(attempt)
    }

    fn report(&self, control: u64, attempt: Attempt, applied: Option<u64>, failed: bool) {
        if failed {
            self.gate.borrow_mut().fail(attempt);
        }
        if applied.is_some() || failed {
            let _ = self.report_tx.send(Report {
                control,
                attempt,
                applied,
                failed,
            });
        }
    }

    /// There is no emulation that could execute `batch`.
    fn refuse(&self, control: u64, batch: &Batch) {
        if !batch.events.is_empty() && self.admits(batch.attempt) {
            self.report(control, batch.attempt, None, true);
        }
    }
}

/// What the emulation keeps for one [`Control`].
struct ControlInput {
    handle: EmulationHandle,
    post_processing: ReceivePostProcessing,
    /// Not every backend releases them together with the handle.
    buttons: HashSet<u32>,
    /// Released ahead of the host, whose own release is still to come.
    released_early: HashSet<u32>,
}

fn button_up(button: u32) -> Event {
    Event::Pointer(PointerEvent::Button {
        time: 0,
        button,
        state: 0,
    })
}

impl ControlInput {
    async fn consume(
        &mut self,
        emulation: &mut InputEmulation,
        event: Event,
    ) -> Result<(), EmulationError> {
        let Event::Pointer(PointerEvent::Button { button, state, .. }) = event else {
            return emulation.consume(event, self.handle).await;
        };
        if self.released_early.remove(&button) && state == 0 {
            return Ok(());
        }
        emulation.consume(event, self.handle).await?;
        if state == 0 {
            self.buttons.remove(&button);
        } else {
            self.buttons.insert(button);
        }
        Ok(())
    }

    async fn release_buttons(
        &mut self,
        emulation: &mut InputEmulation,
    ) -> Result<(), EmulationError> {
        for button in self.buttons.clone() {
            emulation.consume(button_up(button), self.handle).await?;
            self.buttons.remove(&button);
            self.released_early.insert(button);
        }
        Ok(())
    }
}

/// A handle nobody uses any more, with what still has to be released.
struct Retired {
    handle: EmulationHandle,
    buttons: Vec<Event>,
}

/// While a leased key is down its lease is checked at least this often.
const LEASE_CHECK: Duration = Duration::from_millis(50);
/// Something may block input for minutes (Windows: elevation prompt, lock
/// screen). A key left down would stay down.
const RELEASE_RETRY: Duration = Duration::from_millis(250);

struct EmulationTask {
    backend: Source,
    exit_requested: Rc<Cell<bool>>,
    /// Shared cache; refreshed each time we (re)create the inner
    /// InputEmulation. Read by `EmulationProxy::display_bounds`.
    display_bounds: Rc<Cell<Option<(u32, u32)>>>,
    /// Full topology cache from the same refresh as `display_bounds`.
    display_layout: Rc<RefCell<Option<DisplayLayout>>>,
    /// Per-addr receive-side post-processing snapshots. Pushed by
    /// ListenTask via `ProxyRequest::SetPostProcessing` whenever
    /// the underlying authorized-peers table changes. Re-applied to
    /// every newly created InputEmulation (handle by handle) so a
    /// backend respawn doesn't drop the user's settings.
    post_processing: HashMap<SocketAddr, ReceivePostProcessing>,
    request_rx: Receiver<ProxyRequest>,
    event_tx: Sender<EmulationEvent>,
    handles: HashMap<SocketAddr, EmulationHandle>,
    next_id: EmulationHandle,
    #[cfg(windows)]
    peer_buttons: PeerButtons,
    executor: Executor,
    /// By [`ReceiveLog::id`].
    controls: HashMap<u64, ControlInput>,
    retired: Vec<Retired>,
    /// The system refused the last event; logged once, not per event.
    refusing: bool,
}

impl EmulationTask {
    fn cache_display_layout(&self, layout: Option<DisplayLayout>) {
        self.display_bounds
            .set(layout.as_ref().and_then(DisplayLayout::size));
        self.display_layout.replace(layout);
    }

    /// `Ok(false)`: the system refused a single event, which is no reason to
    /// end the session.
    fn accepted(&mut self, result: Result<(), EmulationError>) -> Result<bool, EmulationError> {
        let refused = matches!(result, Err(EmulationError::Refused));
        if refused && !self.refusing {
            log::warn!("the system refuses input at the moment");
        } else if !refused && self.refusing {
            log::info!("the system takes input again");
        }
        self.refusing = refused;
        if refused {
            Ok(false)
        } else {
            result.map(|()| true)
        }
    }

    async fn execute(
        &mut self,
        emulation: &mut InputEmulation,
        control: u64,
        batch: Batch,
        post_processing: ReceivePostProcessing,
    ) -> Result<(), InputEmulationError> {
        let attempt = batch.attempt;
        if !self.executor.admits(attempt) {
            return Ok(()); // its failure was reported already
        }
        if let std::collections::hash_map::Entry::Vacant(entry) = self.controls.entry(control) {
            let handle = self.next_id;
            self.next_id += 1;
            emulation.create(handle).await;
            emulation.set_key_lease(handle, true);
            emulation.set_post_processing(handle, post_processing);
            entry.insert(ControlInput {
                handle,
                post_processing,
                buttons: HashSet::new(),
                released_early: HashSet::new(),
            });
        }
        let input = self.controls.get_mut(&control).expect("inserted above");
        if input.post_processing != post_processing {
            input.post_processing = post_processing;
            emulation.set_post_processing(input.handle, post_processing);
        }
        let handle = input.handle;

        let mut applied = None;
        let mut result = Ok(());
        for (seq, event) in batch.numbered() {
            // Voided meanwhile: the host gave the rest up.
            if result.is_err() || !self.executor.admits(attempt) {
                break;
            }
            if let Some(event) = event {
                result = input.consume(emulation, event.clone()).await;
            }
            if result.is_ok() {
                applied = Some(seq);
            }
        }
        self.executor
            .report(control, attempt, applied, result.is_err());
        if result.is_ok() {
            if let Some(held) = &batch.held {
                // Not tied to an item. The next frame renews again.
                result = emulation.renew_key_lease(handle, held).await;
            }
        }
        self.accepted(result)?;
        Ok(())
    }

    /// Release what `handle` holds and destroy it.
    async fn retire(
        &mut self,
        emulation: &mut InputEmulation,
        handle: EmulationHandle,
        buttons: Vec<Event>,
    ) -> Result<(), InputEmulationError> {
        self.retired.push(Retired { handle, buttons });
        self.release_retired(emulation).await
    }

    /// Those that the system refuses to release stay for another try.
    async fn release_retired(
        &mut self,
        emulation: &mut InputEmulation,
    ) -> Result<(), InputEmulationError> {
        for mut retired in std::mem::take(&mut self.retired) {
            let mut refused = false;
            for event in std::mem::take(&mut retired.buttons) {
                let result = emulation.consume(event.clone(), retired.handle).await;
                if !self.accepted(result)? {
                    refused = true;
                    retired.buttons.push(event);
                }
            }
            let result = emulation.release_keys(retired.handle).await;
            refused |= matches!(result, Err(EmulationError::Refused));
            if refused {
                self.retired.push(retired);
            } else {
                emulation.destroy(retired.handle).await;
            }
        }
        Ok(())
    }

    async fn run(mut self) {
        loop {
            if let Err(e) = self.do_emulation().await {
                log::warn!("input emulation exited: {e}");
            }
            if self.exit_requested.get() {
                break;
            }
            // wait for reenable request
            loop {
                match self.request_rx.recv().await.expect("channel closed") {
                    ProxyRequest::Reenable => break,
                    ProxyRequest::Terminate => return,
                    ProxyRequest::Input(..) => { /* emulation inactive => ignore */ }
                    ProxyRequest::Execute { control, batch, .. } => {
                        self.executor.refuse(control, &batch);
                    }
                    // Everything was released when the emulation ended.
                    ProxyRequest::ReleaseButtons(_) | ProxyRequest::EndControl(_) => {}
                    ProxyRequest::Remove(..) => { /* emulation inactive => ignore */ }
                    ProxyRequest::Forget(addr) => {
                        forget_peer_state(&mut self.handles, &mut self.post_processing, addr);
                    }
                    ProxyRequest::WarpToEdge(_, _, completion) => {
                        let _ = completion.send(None);
                    }
                    ProxyRequest::RefreshDisplayLayout(completion) => {
                        let _ = completion.send(None);
                    }
                    ProxyRequest::SetPostProcessing(addr, pp) => {
                        // No live backend yet, but cache the values so
                        // the next created backend picks them up the
                        // moment a handle is assigned for this addr.
                        self.post_processing.insert(addr, pp);
                    }
                }
            }
        }
    }

    async fn do_emulation(&mut self) -> Result<(), InputEmulationError> {
        log::info!("creating input emulation ...");
        let mut emulation = tokio::select! {
            r = self.backend.create() => r?,
            // Keep cache/handle teardown effective while the backend is being
            // requested; this branch returns only for Terminate.
            _ = wait_for_termination(
                &mut self.request_rx,
                &mut self.handles,
                &mut self.post_processing,
                &self.executor,
            ) => return Ok(()),
        };

        // Refresh the paired topology/bounds caches. Bounds are derived from
        // this exact layout snapshot so legacy and topology-aware peers never
        // initialize from two different monitor arrangements.
        let layout = emulation.display_layout();
        self.cache_display_layout(layout);

        // Re-apply per-handle post-processing for any handles we
        // already had before the backend was (re)created. New
        // handles created from `Input` will pick up their values
        // from the same cache.
        for (addr, &handle) in &self.handles {
            if let Some(&pp) = self.post_processing.get(addr) {
                emulation.set_post_processing(handle, pp);
            }
        }

        // used to send enabled and disabled events
        let _emulation_guard = DropGuard::new(
            self.event_tx.clone(),
            EmulationEvent::EmulationEnabled,
            EmulationEvent::EmulationDisabled,
        );

        // create active handles
        match self.create_clients(&mut emulation).await {
            Ok(true) => {
                emulation.terminate().await;
                return Ok(());
            }
            Ok(false) => {}
            Err(e) => {
                emulation.terminate().await;
                return Err(e);
            }
        }

        let res = self.do_emulation_session(&mut emulation).await;
        #[cfg(windows)]
        for (handle, event) in self.peer_buttons.release_all(&self.handles) {
            if let Err(e) = emulation.consume(event, handle).await {
                log::warn!("failed to release a mouse button: {e}");
            }
        }
        for (_, mut input) in std::mem::take(&mut self.controls) {
            if let Err(e) = input.release_buttons(&mut emulation).await {
                log::warn!("failed to release a mouse button: {e}");
            }
        }
        self.retired.clear();
        // FIXME replace with async drop when stabilized
        emulation.terminate().await;
        res
    }

    async fn create_clients(
        &mut self,
        emulation: &mut InputEmulation,
    ) -> Result<bool, InputEmulationError> {
        // Snapshot so a terminal Forget received while create() is pending can
        // remove the mapping without borrowing the map through the select.
        let clients: Vec<(SocketAddr, EmulationHandle)> = self
            .handles
            .iter()
            .map(|(&addr, &handle)| (addr, handle))
            .collect();
        for (addr, handle) in clients {
            if self.handles.get(&addr) != Some(&handle) {
                continue;
            }
            tokio::select! {
                _ = emulation.create(handle) => {
                    // Forget/Remove may have completed concurrently with
                    // create(). Do not leave an untracked backend handle.
                    if self.handles.get(&addr) != Some(&handle) {
                        emulation.destroy(handle).await;
                    } else if let Some(&pp) = self.post_processing.get(&addr) {
                        emulation.set_post_processing(handle, pp);
                    }
                },
                _ = wait_for_termination(
                    &mut self.request_rx,
                    &mut self.handles,
                    &mut self.post_processing,
                    &self.executor,
                ) => return Ok(true),
            }
        }
        Ok(false)
    }

    async fn do_emulation_session(
        &mut self,
        emulation: &mut InputEmulation,
    ) -> Result<(), InputEmulationError> {
        // Re-query display geometry periodically so a monitor
        // hot-plug/unplug, a resolution change, or a MacBook
        // lid-open-after-clamshell is picked up without restarting
        // the backend. The shared cache feeds both the
        // ProtoEvent::Bounds reply on Enter and the CursorPos warp
        // clamping — left stale, it pins the cursor to the old
        // display size until roamkey is quit.
        let mut bounds_poll = tokio::time::interval(Duration::from_secs(2));
        let mut lease_check: Option<Instant> = None;
        // Kept across iterations: steady input must not put the retry off.
        let mut release_retry: Option<Instant> = None;
        loop {
            release_retry = match self.retired.is_empty() {
                true => None,
                false => release_retry.or_else(|| Some(now() + RELEASE_RETRY)),
            };
            tokio::select! {
                _ = wait_until(lease_check) => {
                    let result = emulation.expire_key_leases().await;
                    let latest = now() + LEASE_CHECK;
                    lease_check = match result {
                        Ok(next) => next.map(|at| at.min(latest)),
                        Err(EmulationError::Refused) => Some(latest),
                        Err(e) => return Err(e.into()),
                    };
                }
                _ = wait_until(release_retry) => {
                    release_retry = None;
                    self.release_retired(emulation).await?;
                }
                _ = bounds_poll.tick() => {
                    let current_layout = emulation.display_layout();
                    let current_bounds = current_layout.as_ref().and_then(DisplayLayout::size);
                    if current_bounds != self.display_bounds.get()
                        || self.display_layout.borrow().as_ref() != current_layout.as_ref()
                    {
                        log::info!(
                            "display geometry changed: bounds {:?} -> {current_bounds:?}, rects {} -> {}",
                            self.display_bounds.get(),
                            self.display_layout.borrow().as_ref().map_or(0, DisplayLayout::len),
                            current_layout.as_ref().map_or(0, DisplayLayout::len),
                        );
                        self.cache_display_layout(current_layout);
                    }
                }
                e = self.request_rx.recv() => match e.expect("channel closed") {
                    ProxyRequest::Input(event, addr) => {
                        let handle = match self.handles.get(&addr) {
                            Some(&handle) => handle,
                            None => {
                                let handle = self.next_id;
                                self.next_id += 1;
                                emulation.create(handle).await;
                                self.handles.insert(addr, handle);
                                // Apply any cached post-processing
                                // (set when the DTLS Accept arrived,
                                // before the first Input).
                                if let Some(&pp) = self.post_processing.get(&addr) {
                                    emulation.set_post_processing(handle, pp);
                                }
                                handle
                            }
                        };
                        #[cfg(windows)]
                        self.peer_buttons.track(addr, &event);
                        let result = emulation.consume(event, handle).await;
                        self.accepted(result)?;
                    },
                    ProxyRequest::Execute { control, batch, post_processing } => {
                        self.execute(emulation, control, batch, post_processing).await?;
                        // It may have pressed a key, also after the last check
                        // found none.
                        let latest = now() + LEASE_CHECK;
                        lease_check = Some(lease_check.map_or(latest, |at| at.min(latest)));
                    }
                    ProxyRequest::ReleaseButtons(control) => {
                        if let Some(input) = self.controls.get_mut(&control) {
                            let result = input.release_buttons(emulation).await;
                            self.accepted(result)?;
                        }
                    }
                    ProxyRequest::EndControl(control) => {
                        if let Some(input) = self.controls.remove(&control) {
                            let buttons = input.buttons.into_iter().map(button_up).collect();
                            self.retire(emulation, input.handle, buttons).await?;
                        }
                    }
                    ProxyRequest::Remove(addr) => {
                        if let Some(handle) = self.handles.remove(&addr) {
                            #[cfg(windows)]
                            let buttons = self.peer_buttons.release(addr);
                            #[cfg(not(windows))]
                            let buttons = Vec::new();
                            self.retire(emulation, handle, buttons).await?;
                        }
                        // Intentionally keep `post_processing[addr]`
                        // alive across handle removal. `Remove` fires
                        // on every `ProtoEvent::Leave` (cross-back to
                        // the peer's screen) and on the 1-second
                        // heartbeat timeout, neither of which means
                        // the DTLS session is gone for good. The same
                        // SocketAddr keeps delivering Input events on
                        // the next cross; we want the user's per-pair
                        // settings to follow the addr, not the
                        // ephemeral handle that gets minted fresh on
                        // each cross. A real DTLS disconnect followed
                        // by a reconnect arrives with a new
                        // SocketAddr (new ephemeral port), so a stale
                        // entry doesn't shadow a fresh one.
                    }
                    ProxyRequest::Forget(addr) => {
                        if let Some(handle) = forget_peer_state(
                            &mut self.handles,
                            &mut self.post_processing,
                            addr,
                        ) {
                            #[cfg(windows)]
                            let buttons = self.peer_buttons.release(addr);
                            #[cfg(not(windows))]
                            let buttons = Vec::new();
                            self.retire(emulation, handle, buttons).await?;
                        }
                    }
                    ProxyRequest::WarpToEdge(edge, cross_fraction, completion) => {
                        let result = emulation.warp_cursor_to_edge(edge, cross_fraction).await;
                        let outcome = match result {
                            Ok(EdgeWarpOutcome::Applied(layout)) => {
                                // Preserve the exact snapshot used to calculate
                                // the warp for the metadata sent before Ack.
                                self.cache_display_layout(Some(layout.clone()));
                                Some(EdgeWarpOutcome::Applied(layout))
                            }
                            Ok(EdgeWarpOutcome::Unsupported) => {
                                Some(EdgeWarpOutcome::Unsupported)
                            }
                            #[cfg(target_os = "macos")]
                            Err(EmulationError::SessionLost) => {
                                crate::macos_session::exit_without_window_server()
                            }
                            Err(e) => {
                                log::warn!("edge cursor warp failed: {e}");
                                None
                            }
                        };
                        let _ = completion.send(outcome);
                    }
                    ProxyRequest::RefreshDisplayLayout(completion) => {
                        let layout = emulation.display_layout();
                        self.cache_display_layout(layout.clone());
                        let _ = completion.send(layout);
                    }
                    ProxyRequest::SetPostProcessing(addr, pp) => {
                        self.post_processing.insert(addr, pp);
                        if let Some(&handle) = self.handles.get(&addr) {
                            emulation.set_post_processing(handle, pp);
                        }
                    }
                    ProxyRequest::Terminate => break Ok(()),
                    ProxyRequest::Reenable => continue,
                },
            }
        }
    }
}

fn to_ipc_pos(pos: Position) -> roamkey_ipc::Position {
    match pos {
        Position::Left => roamkey_ipc::Position::Left,
        Position::Right => roamkey_ipc::Position::Right,
        Position::Top => roamkey_ipc::Position::Top,
        Position::Bottom => roamkey_ipc::Position::Bottom,
    }
}

fn to_proto_pos(pos: roamkey_ipc::Position) -> Position {
    match pos {
        roamkey_ipc::Position::Left => Position::Left,
        roamkey_ipc::Position::Right => Position::Right,
        roamkey_ipc::Position::Top => Position::Top,
        roamkey_ipc::Position::Bottom => Position::Bottom,
    }
}

/// Where to seat the local cursor when this device is entered.
/// `pos` is the protocol-level position in *this device's* frame
/// (already inverted from the host's perspective by the capture
/// side). For example, `Position::Left` means "the host is to my
/// left, the cursor entered from my left edge", so the cursor
/// should land at x=0. Y is centered along the entry edge for
/// Left/Right; X is centered for Top/Bottom.
async fn wait_for_termination(
    rx: &mut Receiver<ProxyRequest>,
    handles: &mut HashMap<SocketAddr, EmulationHandle>,
    post_processing: &mut HashMap<SocketAddr, ReceivePostProcessing>,
    executor: &Executor,
) {
    loop {
        match rx.recv().await.expect("channel closed") {
            ProxyRequest::Terminate => return,
            ProxyRequest::Input(_, _) => continue,
            ProxyRequest::Execute { control, batch, .. } => executor.refuse(control, &batch),
            ProxyRequest::ReleaseButtons(_) | ProxyRequest::EndControl(_) => continue,
            ProxyRequest::Remove(addr) => {
                handles.remove(&addr);
            }
            ProxyRequest::Forget(addr) => {
                forget_peer_state(handles, post_processing, addr);
            }
            ProxyRequest::WarpToEdge(_, _, completion) => {
                let _ = completion.send(None);
            }
            ProxyRequest::RefreshDisplayLayout(completion) => {
                let _ = completion.send(None);
            }
            ProxyRequest::SetPostProcessing(addr, pp) => {
                post_processing.insert(addr, pp);
            }
            ProxyRequest::Reenable => continue,
        }
    }
}

fn forget_peer_state(
    handles: &mut HashMap<SocketAddr, EmulationHandle>,
    post_processing: &mut HashMap<SocketAddr, ReceivePostProcessing>,
    addr: SocketAddr,
) -> Option<EmulationHandle> {
    post_processing.remove(&addr);
    handles.remove(&addr)
}

struct DropGuard<T> {
    tx: Sender<T>,
    on_drop: Option<T>,
}

impl<T> DropGuard<T> {
    fn new(tx: Sender<T>, on_new: T, on_drop: T) -> Self {
        tx.send(on_new).expect("channel closed");
        let on_drop = Some(on_drop);
        Self { tx, on_drop }
    }
}

impl<T> Drop for DropGuard<T> {
    fn drop(&mut self) {
        self.tx
            .send(self.on_drop.take().expect("item"))
            .expect("channel closed");
    }
}

#[cfg(test)]
mod reverse_clipboard_tests {
    use super::*;

    fn peer(clipboard_send: bool) -> IncomingPeerConfig {
        IncomingPeerConfig {
            clipboard_send,
            ..IncomingPeerConfig::default()
        }
    }

    #[test]
    fn selects_only_connected_peers_that_opted_in_to_send() {
        let hub: SocketAddr = "192.0.2.8:50000".parse().expect("address");
        let other: SocketAddr = "192.0.2.9:50001".parse().expect("address");
        let unknown: SocketAddr = "192.0.2.10:50002".parse().expect("address");
        let addr_to_fingerprint = HashMap::from([
            (hub, "fp-hub".to_owned()),
            (other, "fp-other".to_owned()),
            // Connected but no longer in the authorized table.
            (unknown, "fp-unknown".to_owned()),
        ]);
        let incoming_peers = HashMap::from([
            ("fp-hub".to_owned(), peer(true)),
            ("fp-other".to_owned(), peer(false)),
        ]);

        assert_eq!(
            reverse_clipboard_targets(
                &addr_to_fingerprint,
                &incoming_peers,
                &HashSet::new(),
                &text()
            ),
            vec![hub]
        );
    }

    #[test]
    fn skips_excluded_source_and_already_reached_ips() {
        let a: SocketAddr = "192.0.2.8:50000".parse().expect("address");
        let b: SocketAddr = "192.0.2.9:50001".parse().expect("address");
        let addr_to_fingerprint = HashMap::from([(a, "fp-a".to_owned()), (b, "fp-b".to_owned())]);
        let incoming_peers = HashMap::from([
            ("fp-a".to_owned(), peer(true)),
            ("fp-b".to_owned(), peer(true)),
        ]);

        // The exclusion is by IP: the source's inbound session uses a
        // different port than the address the frame arrived from.
        let exclude = HashSet::from(["192.0.2.8".parse::<IpAddr>().expect("ip")]);
        assert_eq!(
            reverse_clipboard_targets(&addr_to_fingerprint, &incoming_peers, &exclude, &text()),
            vec![b]
        );
    }

    fn text() -> ClipboardPayload {
        ClipboardPayload::Text("hello".into())
    }

    fn offer() -> ClipboardPayload {
        ClipboardPayload::FileOffer(roamkey_proto::FileOffer {
            id: 1,
            total_bytes: 1,
            file_count: 1,
            names: vec!["a".into()],
        })
    }

    fn long_text() -> ClipboardPayload {
        ClipboardPayload::TextOffer(roamkey_proto::TextOffer {
            id: 1,
            bytes: 5000,
            sha256: [0; 32],
            age_ms: 0,
        })
    }

    fn image() -> ClipboardPayload {
        ClipboardPayload::ImageOffer(roamkey_proto::ImageOffer {
            id: 2,
            bytes: 4,
            width: 1,
            height: 1,
            sha256: [0; 32],
            age_ms: 0,
        })
    }

    fn gates(clipboard: bool, files: bool) -> IncomingPeerConfig {
        IncomingPeerConfig {
            clipboard_send: clipboard,
            clipboard_receive: clipboard,
            file_send: files,
            file_receive: files,
            ..IncomingPeerConfig::default()
        }
    }

    #[test]
    fn reverse_targets_follow_the_gate_of_the_content_type() {
        let text_only: SocketAddr = "192.0.2.8:50000".parse().expect("address");
        let files_only: SocketAddr = "192.0.2.9:50001".parse().expect("address");
        let addr_to_fingerprint = HashMap::from([
            (text_only, "fp-text".to_owned()),
            (files_only, "fp-files".to_owned()),
        ]);
        let incoming_peers = HashMap::from([
            ("fp-text".to_owned(), gates(true, false)),
            ("fp-files".to_owned(), gates(false, true)),
        ]);
        let none = HashSet::new();
        for text in [text(), long_text(), image()] {
            assert_eq!(
                reverse_clipboard_targets(&addr_to_fingerprint, &incoming_peers, &none, &text),
                vec![text_only]
            );
        }
        assert_eq!(
            reverse_clipboard_targets(&addr_to_fingerprint, &incoming_peers, &none, &offer()),
            vec![files_only]
        );
    }

    #[test]
    fn long_text_needs_a_peer_that_announced_support() {
        let older = roamkey_proto::PROTOCOL_CAPABILITIES & !CAP_LARGE_TEXT_V1;
        let targets = long_text_targets([
            ("current", Some(roamkey_proto::PROTOCOL_CAPABILITIES)),
            ("older", Some(older)),
            ("oldest", Some(0)),
            ("no Hello yet", None),
        ]);
        assert_eq!(targets.capable, ["current"]);
        assert_eq!(targets.outdated, ["older", "oldest"]);
    }

    #[test]
    fn image_offer_needs_a_peer_that_announced_support() {
        let older = roamkey_proto::PROTOCOL_CAPABILITIES & !CAP_IMAGE_CLIPBOARD_V1;
        let targets = capability_targets(
            [
                ("current", Some(roamkey_proto::PROTOCOL_CAPABILITIES)),
                ("older", Some(older)),
                ("not connected", None),
            ],
            CAP_IMAGE_CLIPBOARD_V1,
        );
        assert_eq!(targets.capable, ["current"]);
        assert_eq!(targets.outdated, ["older"]);
    }

    #[test]
    fn each_direction_and_content_type_has_its_own_gate() {
        let pull = ClipboardPayload::FilePull {
            offer_id: 1,
            token: 2,
        };
        // Clipboard off, files on: files still flow both ways, text does not.
        let files_only = gates(false, true);
        assert!(!incoming_may_send(&files_only, &text()));
        assert!(!incoming_may_receive(&files_only, &text()));
        assert!(incoming_may_send(&files_only, &offer()));
        assert!(incoming_may_receive(&files_only, &offer()));
        assert!(incoming_may_send(&files_only, &pull));
        // Files off, clipboard on: text still flows both ways, files do not.
        let text_only = gates(true, false);
        assert!(incoming_may_send(&text_only, &text()));
        assert!(incoming_may_receive(&text_only, &text()));
        assert!(!incoming_may_send(&text_only, &offer()));
        assert!(!incoming_may_receive(&text_only, &offer()));
        // Long text goes with text, although it travels like files.
        assert!(incoming_may_send(&text_only, &long_text()));
        assert!(incoming_may_receive(&text_only, &long_text()));
        assert!(!incoming_may_send(&files_only, &long_text()));
        assert!(!incoming_may_receive(&files_only, &long_text()));
        // Send and receive are separate: send-only files.
        let send_only = IncomingPeerConfig {
            file_send: true,
            ..IncomingPeerConfig::default()
        };
        assert!(incoming_may_send(&send_only, &offer()));
        assert!(!incoming_may_receive(&send_only, &offer()));
    }
}

#[cfg(test)]
mod lock_state_tests {
    use super::*;

    #[test]
    fn confirmed_lock_gates_input_until_confirmed_unlock() {
        let addr: SocketAddr = "192.0.2.8:4252".parse().expect("address");
        let mut locked_hosts = HashSet::new();
        assert!(remote_input_allowed(&locked_hosts, addr));

        assert!(update_locked_host(
            &mut locked_hosts,
            addr,
            HostInputState::Locked
        ));
        assert!(!remote_input_allowed(&locked_hosts, addr));
        assert!(
            !update_locked_host(&mut locked_hosts, addr, HostInputState::Locked),
            "a retry must not repeat teardown"
        );

        assert!(!update_locked_host(
            &mut locked_hosts,
            addr,
            HostInputState::Unlocked
        ));
        assert!(remote_input_allowed(&locked_hosts, addr));
    }

    #[test]
    fn input_requires_current_handover_ownership_and_leave_revokes_it() {
        let addr: SocketAddr = "192.0.2.8:4252".parse().expect("address");
        let session = 9;
        let locked_hosts = HashSet::new();
        let mut owners = HashMap::new();

        assert!(!remote_session_owns_input(
            &locked_hosts,
            &owners,
            addr,
            session
        ));
        owners.insert((addr, session), 41);
        assert!(remote_session_owns_input(
            &locked_hosts,
            &owners,
            addr,
            session
        ));
        assert_eq!(
            classify_transactional_input(&locked_hosts, &owners, addr, session, 41),
            TransactionalInputDisposition::Consume
        );
        assert_eq!(
            classify_transactional_input(&locked_hosts, &owners, addr, session, 40),
            TransactionalInputDisposition::ReportOwnershipLost,
            "late input from the previous crossing must not enter the newer owner"
        );
        owners.remove(&(addr, session));
        assert!(
            !remote_session_owns_input(&locked_hosts, &owners, addr, session),
            "a delayed Input after Leave must not recreate an emulation handle"
        );
        assert_eq!(
            classify_transactional_input(&locked_hosts, &owners, addr, session, 41),
            TransactionalInputDisposition::ReportOwnershipLost,
            "heartbeat teardown must tell the still-sending owner to release"
        );
    }

    #[test]
    fn heartbeat_proactively_reports_only_the_exact_transactional_owner() {
        let addr: SocketAddr = "192.0.2.8:4252".parse().expect("address");
        let other_addr: SocketAddr = "192.0.2.9:4252".parse().expect("address");
        let session = 9;
        let mut capabilities = HashMap::from([
            ((addr, session), CAP_TRANSACTIONAL_HANDOVER),
            ((other_addr, session), 0),
        ]);
        let owners = HashMap::from([((addr, session), 41), ((other_addr, session), 42)]);

        assert!(matches!(
            heartbeat_ownership_loss(&capabilities, &owners, addr, session),
            Some(ProtoEvent::OwnershipLost { serial: 41 })
        ));
        assert!(
            heartbeat_ownership_loss(&capabilities, &owners, addr, session + 1).is_none(),
            "a replacement listener session must not inherit the old serial"
        );
        assert!(
            heartbeat_ownership_loss(&capabilities, &owners, other_addr, session).is_none(),
            "legacy peers must not receive transactional control frames"
        );

        capabilities.remove(&(addr, session));
        assert!(heartbeat_ownership_loss(&capabilities, &owners, addr, session).is_none());
    }

    #[test]
    fn serialled_leave_never_revokes_a_newer_handover() {
        assert!(handover_leave_revokes(Some(41), Some(41), 41));
        assert!(
            handover_leave_revokes(Some(41), Some(41), 42),
            "a leave reordered ahead of its newer Enter closes the old owner"
        );
        assert!(
            !handover_leave_revokes(Some(42), Some(42), 41),
            "a delayed old Leave must preserve the newer owner"
        );
        assert!(
            !handover_leave_revokes(Some(41), None, 41),
            "a duplicate Leave is idempotent once ownership was removed"
        );
    }

    #[test]
    fn lost_ack_reuses_the_exact_applied_topology_snapshot() {
        let applied = DisplayLayout::new([(0, 0, 1920, 1080)]);
        let hotplugged = DisplayLayout::new([(-1024, 0, 1024, 768), (0, 0, 1920, 1080)]);
        let completed = CompletedHandover {
            serial: 17,
            warp: HandoverWarpStatus::Applied,
            layout: Some(applied.clone()),
            topology_generation: 3,
        };

        assert_ne!(completed.layout.as_ref(), Some(&hotplugged));
        assert_eq!(completed.layout, Some(applied));
        assert_eq!(completed.topology_generation, 3);
    }

    #[test]
    fn terminal_forget_removes_only_the_disconnected_peers_cached_state() {
        let disconnected: SocketAddr = "192.0.2.8:4252".parse().expect("address");
        let current: SocketAddr = "192.0.2.9:4252".parse().expect("address");
        let mut handles = HashMap::from([(disconnected, 3), (current, 4)]);
        let mut post_processing = HashMap::from([
            (
                disconnected,
                ReceivePostProcessing {
                    natural_scroll: true,
                    mouse_sensitivity: 1.25,
                },
            ),
            (current, ReceivePostProcessing::default()),
        ]);

        assert_eq!(
            forget_peer_state(&mut handles, &mut post_processing, disconnected),
            Some(3)
        );
        assert!(!handles.contains_key(&disconnected));
        assert!(!post_processing.contains_key(&disconnected));
        assert_eq!(handles.get(&current), Some(&4));
        assert!(post_processing.contains_key(&current));
    }

    #[test]
    fn stale_lock_cannot_override_newer_unlock() {
        let addr: SocketAddr = "192.0.2.8:4252".parse().expect("address");
        let mut latest_states = HashMap::new();

        assert!(accept_host_input_state(
            &mut latest_states,
            addr,
            HostInputState::Locked,
            7,
        ));
        assert!(accept_host_input_state(
            &mut latest_states,
            addr,
            HostInputState::Unlocked,
            8,
        ));
        assert!(
            !accept_host_input_state(&mut latest_states, addr, HostInputState::Locked, 7,),
            "a delayed Locked retry must not override generation 8"
        );
        assert!(accept_host_input_state(
            &mut latest_states,
            addr,
            HostInputState::Unlocked,
            8,
        ));
        assert!(
            !accept_host_input_state(&mut latest_states, addr, HostInputState::Locked, 8,),
            "one generation cannot carry contradictory states"
        );
        assert_eq!(
            latest_states.get(&addr),
            Some(&(8, HostInputState::Unlocked))
        );
    }

    #[test]
    fn topology_generation_changes_once_per_complete_layout() {
        let first = DisplayLayout::new([(0, 0, 1920, 1080)]);
        let second = DisplayLayout::new([(-1024, 0, 1024, 600), (0, 0, 1920, 1080)]);
        let mut last = None;
        let mut generation = 0;

        refresh_topology_generation(&mut last, &mut generation, &Some(first.clone()));
        assert_eq!(generation, 1);
        refresh_topology_generation(&mut last, &mut generation, &Some(first));
        assert_eq!(generation, 1, "periodic resend retains its generation");
        refresh_topology_generation(&mut last, &mut generation, &None);
        assert_eq!(generation, 1, "transient unavailable query is ignored");
        refresh_topology_generation(&mut last, &mut generation, &Some(second.clone()));
        assert_eq!(generation, 2);
        assert_eq!(last, Some(second));
    }

    #[test]
    fn atomic_handover_retries_reack_without_reapplying_side_effects() {
        assert_eq!(classify_handover(None, 41), HandoverDisposition::Apply);
        assert_eq!(classify_handover(Some(41), 41), HandoverDisposition::Reack);
        assert_eq!(
            classify_handover(Some(41), 40),
            HandoverDisposition::DropStale
        );
        assert_eq!(classify_handover(Some(41), 42), HandoverDisposition::Apply);

        let addr: SocketAddr = "192.0.2.9:4242".parse().expect("address");
        let session = 7;
        let mut completed = HashMap::from([(
            (addr, session),
            CompletedHandover {
                serial: 41,
                warp: HandoverWarpStatus::Applied,
                layout: Some(DisplayLayout::new([(0, 0, 1920, 1080)])),
                topology_generation: 7,
            },
        )]);
        completed.remove(&(addr, session));
        assert_eq!(
            classify_handover(
                completed
                    .get(&(addr, session))
                    .map(|completed| completed.serial),
                41,
            ),
            HandoverDisposition::Apply,
            "heartbeat teardown must make a same-serial retry rebuild ownership"
        );
    }

    #[test]
    fn atomic_handover_serial_order_wraps_across_zero() {
        assert_eq!(
            classify_handover(Some(u32::MAX), 1),
            HandoverDisposition::Apply
        );
        assert_eq!(
            classify_handover(Some(1), u32::MAX),
            HandoverDisposition::DropStale
        );
    }
}

#[cfg(test)]
mod exit_edges_tests {
    use super::*;
    use roamkey_proto::{CAP_DRAG_PREVIEW_V1, CAP_FILE_DRAG_V1};

    const GRID: u32 = CAP_TRANSACTIONAL_HANDOVER | CAP_GRID_V1;

    fn stored(serial: u32, rev: u32) -> StoredExits {
        StoredExits {
            serial,
            rev,
            spec: ExitSpec::from_wire(0b0010, Some(Position::Left)),
        }
    }

    fn ack(store: bool, notify: bool) -> ExitEdgesDisposition {
        ExitEdgesDisposition::Ack { store, notify }
    }

    #[test]
    fn duplicate_exit_edges_is_still_acked() {
        let current = stored(41, 3);
        assert_eq!(
            classify_exit_edges(true, Some(GRID), Some(&current), Some(41), 41, 3),
            ack(false, false),
            "a duplicate is acknowledged but neither stored nor re-announced"
        );
        assert_eq!(
            classify_exit_edges(true, Some(GRID), Some(&current), Some(41), 41, 2),
            ack(false, false),
            "an older rev of the same serial is acknowledged too"
        );
        assert_eq!(
            classify_exit_edges(true, Some(GRID), Some(&current), Some(41), 40, 9),
            ack(false, false),
            "an older serial is acknowledged too"
        );
        assert_eq!(
            classify_exit_edges(true, Some(GRID), Some(&current), Some(41), 41, 4),
            ack(true, true),
            "a newer rev for the owning serial changes the live barriers"
        );
        assert_eq!(
            classify_exit_edges(true, Some(GRID), None, None, 42, 0),
            ack(true, false),
            "ahead of its HandoverEnter: stored for Entered, no change event"
        );
        assert_eq!(
            classify_exit_edges(true, Some(GRID), Some(&current), Some(41), 42, 0),
            ack(true, false),
            "a newer serial does not touch the crossing still owned by 41"
        );
    }

    #[test]
    fn old_or_non_grid_session_is_not_accepted() {
        assert_eq!(
            classify_exit_edges(false, Some(GRID), None, Some(41), 41, 0),
            ExitEdgesDisposition::Drop,
            "a replaced listener session neither stores nor acknowledges"
        );
        assert_eq!(
            classify_exit_edges(
                true,
                Some(CAP_TRANSACTIONAL_HANDOVER),
                None,
                Some(41),
                41,
                0
            ),
            ExitEdgesDisposition::Drop,
            "peer without CAP_GRID_V1"
        );
        assert_eq!(
            classify_exit_edges(true, Some(CAP_GRID_V1), None, Some(41), 41, 0),
            ExitEdgesDisposition::Drop,
            "non-transactional peer"
        );
        assert_eq!(
            classify_exit_edges(true, None, None, Some(41), 41, 0),
            ExitEdgesDisposition::Drop,
            "no Hello yet"
        );
    }

    #[test]
    fn entered_carries_only_the_spec_of_its_serial() {
        let current = stored(41, 3);
        assert_eq!(exits_for_entry(Some(&current), 41), Some(current.spec));
        assert_eq!(exits_for_entry(Some(&current), 42), None);
        assert_eq!(exits_for_entry(None, 41), None);
    }

    #[test]
    fn edge_exit_is_reported_only_while_owning() {
        use roamkey_ipc::Position as Side;
        assert!(
            edge_report_event(Some(GRID), None, Side::Right, Some(0.25)).is_none(),
            "no ownership"
        );
        assert!(
            edge_report_event(Some(GRID), Some(0), Side::Right, None).is_none(),
            "legacy Enter ownership has no serial for EdgeExit"
        );
        assert!(
            edge_report_event(
                Some(CAP_TRANSACTIONAL_HANDOVER),
                Some(41),
                Side::Right,
                None
            )
            .is_none(),
            "peer without CAP_GRID_V1"
        );
        assert!(matches!(
            edge_report_event(Some(GRID), Some(41), Side::Right, Some(0.25)),
            Some((
                41,
                ProtoEvent::EdgeExit {
                    serial: 41,
                    side: Position::Right,
                    fraction: Some(0.25),
                }
            ))
        ));
        assert!(
            matches!(
                edge_report_event(Some(GRID), Some(41), Side::Top, Some(f32::NAN)),
                Some((
                    41,
                    ProtoEvent::EdgeExit {
                        serial: 41,
                        side: Position::Top,
                        fraction: None,
                    }
                ))
            ),
            "an invalid fraction is dropped rather than the whole report"
        );
    }

    #[test]
    fn release_without_side_still_sends_handover_leave() {
        use roamkey_ipc::Position as Side;
        assert!(
            matches!(
                release_leave_event(41, false, GRID, None, None, None),
                ProtoEvent::HandoverLeave {
                    serial: 41,
                    mode: LEAVE_RELEASE_ONLY,
                }
            ),
            "no side: the 002 behaviour"
        );
        assert!(
            matches!(
                release_leave_event(
                    41,
                    false,
                    CAP_TRANSACTIONAL_HANDOVER,
                    None,
                    Some(Side::Left),
                    Some(0.5)
                ),
                ProtoEvent::HandoverLeave {
                    serial: 41,
                    mode: LEAVE_RELEASE_ONLY,
                }
            ),
            "peer without CAP_GRID_V1"
        );
        assert!(matches!(
            release_leave_event(41, false, GRID, None, Some(Side::Left), Some(0.5)),
            ProtoEvent::EdgeExit {
                serial: 41,
                side: Position::Left,
                fraction: Some(0.5),
            }
        ));
        assert!(
            matches!(
                release_leave_event(41, true, GRID, None, Some(Side::Left), None),
                ProtoEvent::HandoverLeave {
                    serial: 41,
                    mode: LEAVE_HANDOVER,
                }
            ),
            "only the plain release becomes an EdgeExit"
        );
        assert!(
            matches!(
                release_leave_event(
                    41,
                    false,
                    GRID | CAP_FILE_DRAG_V1,
                    Some((7, None)),
                    Some(Side::Left),
                    Some(0.5)
                ),
                ProtoEvent::FileReturn {
                    serial: 41,
                    offer_id: 7
                }
            ),
            "a returning file drag keeps its own frame"
        );
        assert!(matches!(
            release_leave_event(
                41,
                false,
                GRID | CAP_FILE_DRAG_V1 | CAP_DRAG_PREVIEW_V1,
                Some((
                    7,
                    Some(input_event::DragPreview {
                        name: "sample-file".into(),
                        folder: false,
                        count: 1,
                    })
                )),
                None,
                None
            ),
            ProtoEvent::FilePreview { serial: 41, .. }
        ));
    }
}

#[cfg(test)]
mod peer_button_tests {
    use super::*;
    use input_event::{BTN_LEFT, BTN_RIGHT, PointerEvent};

    fn button(button: u32, state: u32) -> Event {
        Event::Pointer(PointerEvent::Button {
            time: 0,
            button,
            state,
        })
    }

    #[test]
    fn leaving_releases_only_what_the_peer_still_holds() {
        let a: SocketAddr = "127.0.0.1:1".parse().unwrap();
        let b: SocketAddr = "127.0.0.1:2".parse().unwrap();
        let mut buttons = PeerButtons::default();
        buttons.track(a, &button(BTN_LEFT, 1));
        buttons.track(a, &button(BTN_RIGHT, 1));
        buttons.track(a, &button(BTN_RIGHT, 0));
        buttons.track(b, &button(BTN_RIGHT, 1));
        assert_eq!(buttons.release(a), [button(BTN_LEFT, 0)]);
        assert_eq!(buttons.release(a), []);
        assert_eq!(buttons.release(b), [button(BTN_RIGHT, 0)]);
    }

    #[test]
    fn ending_the_session_releases_the_buttons_of_every_peer() {
        let [a, b, c] = [1, 2, 3].map(|port| SocketAddr::from(([127, 0, 0, 1], port)));
        let handles = HashMap::from([(a, 10), (b, 20), (c, 30)]);
        let mut buttons = PeerButtons::default();
        buttons.track(a, &button(BTN_LEFT, 1));
        buttons.track(b, &button(BTN_LEFT, 1));
        buttons.track(b, &button(BTN_RIGHT, 1));
        buttons.track(c, &button(BTN_LEFT, 1));
        buttons.track(c, &button(BTN_LEFT, 0));
        let released = buttons.release_all(&handles);
        assert_eq!(released.len(), 3);
        for expected in [
            (10, button(BTN_LEFT, 0)),
            (20, button(BTN_LEFT, 0)),
            (20, button(BTN_RIGHT, 0)),
        ] {
            assert!(released.contains(&expected), "{expected:?}");
        }
        assert_eq!(buttons.release_all(&handles), []);
    }

    #[cfg(any(target_os = "macos", windows))]
    #[test]
    fn a_refused_drop_is_passed_on_once_and_previews_are_not() {
        let drop = ProtoEvent::FileDrop {
            serial: 1,
            offer_id: 2,
        };
        let hover = ProtoEvent::FileHover { serial: 1 };
        assert!(accepts_file_frame(&drop, true, false));
        assert!(!accepts_file_frame(&hover, true, false));
        assert!(accepts_file_frame(&hover, true, true));
        // Repeated, or of an earlier crossing.
        for allowed in [true, false] {
            assert!(!accepts_file_frame(&drop, false, allowed));
        }
    }
}

/// The whole controlled side: real codecs, tasks and key handling between a
/// simulated network and a recorded system, in virtual time.
#[cfg(test)]
mod reliable_control_tests {
    use super::*;
    use crate::listen::testing::{Network, listener};
    use crate::reliable_input::{Push, SendQueue};
    use input_emulation::SinkCall;
    use input_event::{BTN_LEFT, KeyboardEvent};
    use roamkey_proto::PROTOCOL_CAPABILITIES;
    use std::sync::{Arc, Mutex};

    const A: u32 = 30;
    const B: u32 = 48;
    const SHIFT: u32 = 42;
    const HOST: &str = "aa:aa:aa:aa:aa:aa:aa:aa:aa:aa:aa:aa:aa:aa:aa:aa:aa:aa:aa:aa:aa:aa:aa:aa:aa:aa:aa:aa:aa:aa:aa:aa";
    const OTHER: &str = "bb:bb:bb:bb:bb:bb:bb:bb:bb:bb:bb:bb:bb:bb:bb:bb:bb:bb:bb:bb:bb:bb:bb:bb:bb:bb:bb:bb:bb:bb:bb:bb";

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    fn addr(last: u8) -> SocketAddr {
        ([192, 0, 2, last], 4252).into()
    }

    fn key(key: u32, state: u8) -> Event {
        Event::Keyboard(KeyboardEvent::Key {
            time: 0,
            key,
            state,
        })
    }

    fn button(state: u32) -> Event {
        Event::Pointer(PointerEvent::Button {
            time: 0,
            button: BTN_LEFT,
            state,
        })
    }

    fn motion() -> Event {
        Event::Pointer(PointerEvent::Motion {
            time: 0,
            dx: 3.0,
            dy: 0.0,
        })
    }

    /// How the recorded system answers.
    #[derive(Clone, Copy, PartialEq)]
    enum System {
        Works,
        Refuses,
        Breaks,
        /// Takes that many more calls.
        BreaksAfter(u32),
        /// The emulation can't even be created.
        Absent,
        /// There is no display to place the cursor on until it was asked that
        /// many more times to turn on.
        Asleep(u32),
    }

    struct Rig {
        emulation: Emulation,
        net: Network,
        system: Arc<Mutex<System>>,
        calls: Arc<Mutex<Vec<SinkCall>>>,
        events: Vec<EmulationEvent>,
        /// This computer controls another one: its capture takes everything
        /// that is executed here and forwards it.
        capturing: bool,
        capture_stuck: bool,
    }

    impl Rig {
        async fn new(system: System) -> Self {
            let system = Arc::new(Mutex::new(system));
            let calls = Arc::new(Mutex::new(Vec::new()));
            let source = {
                let (system, calls) = (system.clone(), calls.clone());
                Source::Test(Box::new(move || {
                    if *system.lock().unwrap() == System::Absent {
                        return Err(EmulationError::EndOfStream.into());
                    }
                    let (system, calls) = (system.clone(), calls.clone());
                    Ok(InputEmulation::with_sink(move |call| {
                        let mut system = system.lock().unwrap();
                        if call == SinkCall::WakeDisplay {
                            match &mut *system {
                                System::Asleep(0) => *system = System::Works,
                                System::Asleep(left) => *left -= 1,
                                _ => {}
                            }
                            return Ok(());
                        }
                        match &mut *system {
                            System::Asleep(_) => {
                                return Err(EmulationError::DisplayTopologyUnavailable);
                            }
                            System::BreaksAfter(calls) if *calls == 0 => {
                                return Err(EmulationError::EndOfStream);
                            }
                            System::BreaksAfter(left) => {
                                *left -= 1;
                                calls.lock().unwrap().push(call);
                            }
                            System::Works => calls.lock().unwrap().push(call),
                            System::Refuses => return Err(EmulationError::Refused),
                            _ => return Err(EmulationError::EndOfStream),
                        }
                        Ok(())
                    }))
                }))
            };
            let (listener, net) = listener();
            let (report_tx, report_rx) = channel();
            let proxy = EmulationProxy::new(source, report_tx);
            let emulation = Emulation::with_proxy(proxy, report_rx, listener);
            let peers = [HOST, OTHER].map(|fp| (fp.to_owned(), IncomingPeerConfig::default()));
            emulation.set_incoming_peers(HashMap::from(peers));
            let mut rig = Self {
                emulation,
                net,
                system,
                calls,
                events: Vec::new(),
                capturing: false,
                capture_stuck: false,
            };
            rig.wait(ms(10)).await;
            rig
        }

        /// Let time pass; stands for the service meanwhile.
        async fn wait(&mut self, time: Duration) {
            let end = tokio::time::Instant::now() + time;
            loop {
                tokio::select! {
                    biased;
                    event = self.emulation.event() => match event {
                        EmulationEvent::ReleaseNotify(done) => {
                            self.capturing &= self.capture_stuck;
                            let _ = done.send(!self.capture_stuck);
                        }
                        event => self.events.push(event),
                    },
                    _ = tokio::time::sleep_until(end) => break,
                }
            }
        }

        async fn connect(&mut self, addr: SocketAddr, fp: &str, capabilities: u32) -> Link {
            let session = self.net.accept(addr, fp).await;
            let ProtoEvent::Hello { magic, commit, .. } = ProtoEvent::hello([0; 8]) else {
                unreachable!();
            };
            let hello = ProtoEvent::Hello {
                magic,
                commit,
                capabilities,
            };
            self.net.deliver(addr, session, hello);
            self.wait(ms(1)).await;
            (addr, session)
        }

        async fn send(&mut self, link: Link, event: ProtoEvent) {
            self.net.deliver(link.0, link.1, event);
            self.wait(ms(1)).await;
        }

        /// The peer enters from the left; its exits arrive first.
        async fn enter(&mut self, link: Link, serial: u32) -> bool {
            self.send(link, exits(serial)).await;
            let enter = ProtoEvent::HandoverEnter {
                serial,
                pos: Position::Left,
                cross_fraction: Some(0.5),
            };
            self.send(link, enter).await;
            self.answers(link)
                .iter()
                .any(|e| matches!(e, ProtoEvent::HandoverAck { serial: s, .. } if *s == serial))
        }

        async fn frame(&mut self, link: Link, serial: u32, first_seq: u64, items: Vec<Event>) {
            let frame = InputFrame {
                serial,
                first_seq,
                held_keys: Vec::new(),
                items,
            };
            self.send(link, ProtoEvent::InputFrame(frame)).await;
        }

        async fn leave(&mut self, link: Link, serial: u32, last_seq: u64) {
            let leave = ProtoEvent::InputLeave {
                serial,
                mode: LEAVE_HANDOVER,
                last_seq,
            };
            self.send(link, leave).await;
        }

        /// The local cursor hits the way back.
        async fn exit(&mut self, link: Link) {
            let side = Some(roamkey_ipc::Position::Left);
            self.emulation
                .send_leave_event(link.0, link.1, false, None, side, Some(0.5));
            self.wait(ms(1)).await;
        }

        /// What was sent to the peer about the control since the last call.
        fn answers(&self, link: Link) -> Vec<ProtoEvent> {
            let mut sent = self.net.take_sent(link.1);
            sent.retain(|event| {
                matches!(
                    event,
                    ProtoEvent::HandoverAck { .. }
                        | ProtoEvent::InputAck { .. }
                        | ProtoEvent::HandoverLeaveAck { .. }
                        | ProtoEvent::OwnershipLost { .. }
                        | ProtoEvent::EdgeExit { .. }
                        | ProtoEvent::FileReturn { .. }
                        | ProtoEvent::ExitEdgesAck { .. }
                )
            });
            sent
        }

        fn said(&self, link: Link) -> Vec<String> {
            self.answers(link).iter().map(|e| e.to_string()).collect()
        }

        /// What the system was given since the last call, without modifier
        /// states.
        fn executed(&self) -> Vec<Event> {
            let calls = std::mem::take(&mut *self.calls.lock().unwrap());
            calls
                .into_iter()
                .filter_map(|call| match call {
                    SinkCall::Consume(_, event) => Some(event),
                    SinkCall::Warp(..) | SinkCall::WakeDisplay => None,
                })
                .filter(|e| !matches!(e, Event::Keyboard(KeyboardEvent::Modifiers { .. })))
                .collect()
        }

        fn warps(&self) -> usize {
            let calls = self.calls.lock().unwrap();
            calls
                .iter()
                .filter(|call| matches!(call, SinkCall::Warp(..)))
                .count()
        }

        fn entered(&mut self) -> Vec<(Link, Option<ExitSpec>)> {
            std::mem::take(&mut self.events)
                .into_iter()
                .filter_map(|event| match event {
                    EmulationEvent::Entered {
                        addr,
                        session,
                        exits,
                        ..
                    } => Some(((addr, session), exits)),
                    _ => None,
                })
                .collect()
        }

        fn set(&self, system: System) {
            *self.system.lock().unwrap() = system;
        }
    }

    fn exits(serial: u32) -> ProtoEvent {
        ProtoEvent::ExitEdges {
            serial,
            rev: 1,
            report_mask: 0,
            host_side: Some(Position::Left),
        }
    }

    /// The end of a control that this side decided on.
    fn gave_back(serial: u32, applied_seq: u64) -> [String; 4] {
        let ack = || ack(serial, applied_seq);
        [ack(), ack(), ack(), lost(serial)]
    }

    fn presses(events: &[Event], wanted: u32) -> usize {
        let press = key(wanted, 1);
        events.iter().filter(|event| **event == press).count()
    }

    fn ack(serial: u32, applied_seq: u64) -> String {
        let ack = ProtoEvent::InputAck {
            serial,
            applied_seq,
        };
        ack.to_string()
    }

    fn lost(serial: u32) -> String {
        ProtoEvent::OwnershipLost { serial }.to_string()
    }

    fn leave_ack(serial: u32) -> String {
        ProtoEvent::HandoverLeaveAck { serial }.to_string()
    }

    /// The real sending half, step by step.
    struct Host {
        queue: SendQueue,
        link: Link,
        /// Packets to lose, counted from the next one.
        lose: Vec<usize>,
        offline: bool,
    }

    impl Host {
        fn new(link: Link, serial: u32) -> Self {
            let mut queue = SendQueue::new(serial, now());
            queue.on_entered(now(), Some);
            Self {
                queue,
                link,
                lose: Vec::new(),
                offline: false,
            }
        }

        fn transmit(&mut self, rig: &Rig, event: ProtoEvent) {
            let lost = self.lose.contains(&0);
            self.lose = self.lose.iter().filter_map(|n| n.checked_sub(1)).collect();
            if !lost && !self.offline {
                rig.net.deliver(self.link.0, self.link.1, event);
            }
        }

        async fn push(&mut self, rig: &mut Rig, event: Event) {
            assert_eq!(self.queue.push(event, now()), Push::Queued);
            self.step(rig).await;
        }

        async fn step(&mut self, rig: &mut Rig) {
            for frame in self.queue.poll_frames(now()) {
                self.transmit(rig, ProtoEvent::InputFrame(frame));
            }
            if let Some(last_seq) = self.queue.poll_leave(now()) {
                let leave = ProtoEvent::InputLeave {
                    serial: self.queue.serial(),
                    mode: LEAVE_HANDOVER,
                    last_seq,
                };
                self.transmit(rig, leave);
            }
            rig.wait(ms(2)).await;
            for answer in rig.answers(self.link) {
                if self.offline {
                    continue;
                }
                match answer {
                    ProtoEvent::InputAck { applied_seq, .. } => {
                        assert!(self.queue.on_ack(applied_seq, now()));
                    }
                    ProtoEvent::HandoverLeaveAck { .. } => self.queue.on_leave_acked(now()),
                    ProtoEvent::OwnershipLost { .. } => panic!("control was lost"),
                    _ => {}
                }
            }
        }

        async fn run(&mut self, rig: &mut Rig, time: Duration) {
            let end = now() + time;
            while now() < end {
                self.step(rig).await;
            }
        }
    }

    const OLD: u32 = PROTOCOL_CAPABILITIES & !CAP_RELIABLE_INPUT_V1;

    macro_rules! paused_test {
        ($(#[$meta:meta])* async fn $name:ident() $body:block) => {
            $(#[$meta])*
            #[tokio::test(start_paused = true)]
            async fn $name() {
                tokio::task::LocalSet::new().run_until(async $body).await;
            }
        };
    }

    paused_test! {
        /// The reported defect. One lost packet in "aaaa": the next press looks
        /// like a repetition of the last and is dropped.
        async fn a_lost_release_swallows_a_letter_without_numbered_input_only() {
            let mut rig = Rig::new(System::Works).await;
            let old = rig.connect(addr(1), HOST, OLD).await;
            assert!(rig.enter(old, 1).await);
            for (index, state) in [1, 0, 1, 0, 1, 0, 1, 0].into_iter().enumerate() {
                if index != 3 {
                    let event = key(A, state);
                    rig.send(old, ProtoEvent::HandoverInput { serial: 1, event }).await;
                }
            }
            assert_eq!(presses(&rig.executed(), A), 3);

            let mut rig = Rig::new(System::Works).await;
            let new = rig.connect(addr(1), HOST, PROTOCOL_CAPABILITIES).await;
            assert!(rig.enter(new, 1).await);
            let mut host = Host::new(new, 1);
            for index in 0..8 {
                host.lose = if index == 3 { vec![0] } else { Vec::new() };
                host.push(&mut rig, key(A, u8::from(index % 2 == 0))).await;
            }
            host.run(&mut rig, ms(100)).await;
            let executed = rig.executed();
            assert_eq!(presses(&executed, A), 4);
            assert_eq!(executed.len(), 8);
        }
    }

    paused_test! {
        /// Nothing follows that could carry the lost release along.
        async fn a_lost_last_release_leaves_the_key_down_without_numbered_input_only() {
            let mut rig = Rig::new(System::Works).await;
            let old = rig.connect(addr(1), HOST, OLD).await;
            assert!(rig.enter(old, 1).await);
            let event = key(A, 1);
            rig.send(old, ProtoEvent::HandoverInput { serial: 1, event }).await;
            for _ in 0..5 {
                rig.wait(ms(400)).await;
                rig.send(old, ProtoEvent::Ping).await;
            }
            assert_eq!(rig.executed(), [key(A, 1)]);

            let mut rig = Rig::new(System::Works).await;
            let new = rig.connect(addr(1), HOST, PROTOCOL_CAPABILITIES).await;
            assert!(rig.enter(new, 1).await);
            let mut host = Host::new(new, 1);
            host.push(&mut rig, key(A, 1)).await;
            host.lose = vec![0];
            host.push(&mut rig, key(A, 0)).await;
            host.run(&mut rig, ms(60)).await;
            assert_eq!(rig.executed(), [key(A, 1), key(A, 0)]);
        }
    }

    paused_test! {
        async fn only_executed_input_is_confirmed_and_refused_input_is_repeated() {
            let mut rig = Rig::new(System::Works).await;
            let link = rig.connect(addr(1), HOST, PROTOCOL_CAPABILITIES).await;
            assert!(rig.enter(link, 1).await);
            rig.frame(link, 1, 1, vec![key(A, 1), key(A, 0)]).await;
            assert_eq!(rig.said(link), [ack(1, 2)]);
            rig.set(System::Refuses);
            rig.frame(link, 1, 3, vec![key(B, 1)]).await;
            rig.frame(link, 1, 3, vec![key(B, 1), key(B, 0)]).await;
            assert!(!rig.said(link).contains(&ack(1, 3)));
            assert_eq!(rig.executed(), [key(A, 1), key(A, 0)]);
            rig.set(System::Works);
            rig.frame(link, 1, 3, vec![key(B, 1), key(B, 0)]).await;
            assert_eq!(rig.said(link), [ack(1, 4)]);
            assert_eq!(rig.executed(), [key(B, 1), key(B, 0)]);
        }
    }

    paused_test! {
        async fn a_broken_emulation_confirms_nothing_and_hands_the_control_back() {
            let mut rig = Rig::new(System::Works).await;
            let link = rig.connect(addr(1), HOST, PROTOCOL_CAPABILITIES).await;
            assert!(rig.enter(link, 1).await);
            rig.frame(link, 1, 1, vec![key(A, 1)]).await;
            rig.said(link);
            rig.set(System::Breaks);
            rig.frame(link, 1, 2, vec![key(A, 0)]).await;
            assert_eq!(rig.said(link), gave_back(1, 1));
            rig.frame(link, 1, 2, vec![key(A, 0)]).await;
            assert_eq!(rig.said(link), gave_back(1, 1));

            // There never was one; the host gives up by itself.
            let mut rig = Rig::new(System::Absent).await;
            let link = rig.connect(addr(1), HOST, PROTOCOL_CAPABILITIES).await;
            let enter = ProtoEvent::HandoverEnter {
                serial: 1,
                pos: Position::Left,
                cross_fraction: None,
            };
            rig.send(link, enter).await;
            rig.said(link);
            for _ in 0..3 {
                rig.frame(link, 1, 1, vec![key(A, 1)]).await;
            }
            assert!(!rig.said(link).contains(&ack(1, 1)));
        }
    }

    paused_test! {
        async fn a_refused_event_does_not_end_the_emulation_of_older_hosts() {
            let mut rig = Rig::new(System::Works).await;
            let link = rig.connect(addr(1), HOST, OLD).await;
            assert!(rig.enter(link, 1).await);
            rig.set(System::Refuses);
            let event = key(A, 1);
            rig.send(link, ProtoEvent::HandoverInput { serial: 1, event }).await;
            rig.set(System::Works);
            let event = key(B, 1);
            rig.send(link, ProtoEvent::HandoverInput { serial: 1, event }).await;
            assert_eq!(rig.executed(), [key(B, 1)]);
            assert!(!rig.events.iter().any(|e| matches!(e, EmulationEvent::EmulationDisabled)));
            // A release that is refused when the cursor leaves is made up for.
            rig.set(System::Refuses);
            let mode = LEAVE_HANDOVER;
            rig.send(link, ProtoEvent::HandoverLeave { serial: 1, mode }).await;
            rig.set(System::Works);
            rig.wait(ms(600)).await;
            assert_eq!(rig.executed(), [key(B, 0)]);
        }
    }

    paused_test! {
        async fn a_silent_host_keeps_the_control_but_not_its_keys() {
            let mut rig = Rig::new(System::Works).await;
            let link = rig.connect(addr(1), HOST, PROTOCOL_CAPABILITIES).await;
            assert!(rig.enter(link, 1).await);
            rig.events.clear();
            rig.frame(link, 1, 1, vec![key(A, 1)]).await;
            rig.said(link);
            rig.wait(ms(1100)).await;
            assert_eq!(rig.executed(), [key(A, 1), key(A, 0)]);
            // Longer than any heartbeat check.
            rig.wait(ms(6500)).await;
            assert!(rig.said(link).is_empty());
            assert!(rig.events.is_empty());
            // The release arrives at last: no second letter, nothing down.
            rig.frame(link, 1, 2, vec![key(A, 0), key(B, 1), key(B, 0)]).await;
            assert_eq!(rig.executed(), [key(B, 1), key(B, 0)]);
            assert_eq!(rig.said(link), [ack(1, 4)]);
            // Silent for good.
            rig.wait(ms(10_100)).await;
            assert_eq!(rig.said(link), gave_back(1, 4));
        }
    }

    paused_test! {
        async fn a_silent_older_host_loses_the_control_as_before() {
            let mut rig = Rig::new(System::Works).await;
            let link = rig.connect(addr(1), HOST, OLD).await;
            assert!(rig.enter(link, 1).await);
            rig.said(link);
            rig.events.clear();
            rig.wait(ms(6500)).await;
            assert_eq!(rig.said(link), [lost(1)]);
            assert!(matches!(
                rig.events[..],
                [EmulationEvent::Disconnected { fingerprint: None, .. }]
            ));
        }
    }

    paused_test! {
        async fn a_held_key_survives_as_long_as_the_host_confirms_it() {
            let mut rig = Rig::new(System::Works).await;
            let link = rig.connect(addr(1), HOST, PROTOCOL_CAPABILITIES).await;
            assert!(rig.enter(link, 1).await);
            let mut host = Host::new(link, 1);
            host.push(&mut rig, key(A, 1)).await;
            host.run(&mut rig, ms(3000)).await;
            assert_eq!(rig.executed(), [key(A, 1)]);
        }
    }

    paused_test! {
        async fn keys_on_their_way_arrive_after_the_cursor_left_but_motion_does_not() {
            let mut rig = Rig::new(System::Works).await;
            let link = rig.connect(addr(1), HOST, PROTOCOL_CAPABILITIES).await;
            assert!(rig.enter(link, 1).await);
            rig.frame(link, 1, 1, vec![motion(), button(1)]).await;
            rig.exit(link).await;
            rig.said(link);
            assert_eq!(rig.executed(), [motion(), button(1)]);
            rig.frame(link, 1, 3, vec![motion(), key(A, 1), key(A, 0), motion()]).await;
            assert_eq!(rig.executed(), [key(A, 1), key(A, 0)]);
            // Ahead of number 7, which releases the button, and repeated.
            rig.leave(link, 1, 7).await;
            rig.leave(link, 1, 7).await;
            assert!(!rig.said(link).contains(&leave_ack(1)));
            rig.frame(link, 1, 7, vec![button(0)]).await;
            assert_eq!(rig.executed(), [button(0)]);
            assert_eq!(rig.said(link), [ack(1, 7), leave_ack(1)]);
            // The answer was lost.
            rig.leave(link, 1, 7).await;
            assert_eq!(rig.said(link), [ack(1, 7), leave_ack(1)]);
            rig.frame(link, 1, 6, vec![motion(), button(0)]).await;
            assert_eq!(rig.said(link), [ack(1, 7)]);
            // The way out is not repeated any more, and nothing runs twice.
            rig.wait(ms(300)).await;
            assert!(rig.said(link).is_empty() && rig.executed().is_empty());
        }
    }

    paused_test! {
        async fn leaving_releases_what_the_host_still_holds() {
            let mut rig = Rig::new(System::Works).await;
            let link = rig.connect(addr(1), HOST, PROTOCOL_CAPABILITIES).await;
            assert!(rig.enter(link, 1).await);
            rig.frame(link, 1, 1, vec![key(A, 1), button(1)]).await;
            rig.executed();
            rig.leave(link, 1, 2).await;
            assert_eq!(rig.executed(), [button(0), key(A, 0)]);
        }
    }

    paused_test! {
        async fn a_host_that_gives_up_stops_what_is_still_queued() {
            let mut rig = Rig::new(System::Works).await;
            let link = rig.connect(addr(1), HOST, PROTOCOL_CAPABILITIES).await;
            assert!(rig.enter(link, 1).await);
            rig.frame(link, 1, 1, vec![key(A, 1), key(A, 0)]).await;
            rig.set(System::Refuses);
            rig.frame(link, 1, 3, vec![key(B, 1), key(B, 0)]).await;
            rig.leave(link, 1, 4).await;
            rig.said(link);
            rig.set(System::Works);
            rig.executed();
            // In one burst: queued for execution, then taken back.
            let frame = InputFrame {
                serial: 1,
                first_seq: 3,
                held_keys: Vec::new(),
                items: vec![key(B, 1), key(B, 0)],
            };
            rig.net.deliver(link.0, link.1, ProtoEvent::InputFrame(frame));
            rig.leave(link, 1, 2).await;
            // Whichever came first, the host learns what really happened.
            let applied = 2 + rig.executed().len() as u64;
            assert_eq!(rig.said(link).last_chunk(), Some(&[ack(1, applied), leave_ack(1)]));
            rig.frame(link, 1, 3, vec![key(B, 1), key(B, 0)]).await;
            assert!(rig.executed().is_empty());
        }
    }

    paused_test! {
        async fn a_new_connection_continues_without_moving_the_cursor() {
            let mut rig = Rig::new(System::Works).await;
            let first = rig.connect(addr(1), HOST, PROTOCOL_CAPABILITIES).await;
            assert!(rig.enter(first, 5).await);
            let before = rig.entered();
            assert_eq!(before.len(), 1);
            rig.frame(first, 5, 1, vec![key(SHIFT, 1), key(A, 1)]).await;
            assert_eq!(rig.warps(), 1);
            rig.executed();
            rig.net.disconnect(first.0, first.1).await;
            rig.wait(ms(500)).await;
            // Not released yet: that is up to the lease.
            assert!(rig.executed().is_empty());

            // Another address, as after a change of the network.
            let second = rig.connect(addr(2), HOST, PROTOCOL_CAPABILITIES).await;
            let items = vec![key(SHIFT, 1), key(A, 1), key(A, 0), key(SHIFT, 0)];
            rig.frame(second, 5, 1, items).await;
            assert_eq!(rig.warps(), 0);
            assert_eq!(rig.executed(), [key(A, 0), key(SHIFT, 0)]);
            assert!(rig.said(second).contains(&ack(5, 4)));
            // The way back exists again, with the same exits.
            assert_eq!(rig.entered(), [(second, before[0].1)]);
            assert!(before[0].1.is_some());
            rig.exit(second).await;
            rig.leave(second, 5, 4).await;
            let said = rig.said(second);
            assert!(said.contains(&leave_ack(5)) && !said.contains(&lost(5)));
        }
    }

    paused_test! {
        async fn exits_repeated_on_a_new_connection_are_confirmed_and_continue_it() {
            let mut rig = Rig::new(System::Works).await;
            let first = rig.connect(addr(1), HOST, PROTOCOL_CAPABILITIES).await;
            rig.emulation.set_capture_running(true);
            assert!(rig.enter(first, 5).await);
            rig.entered();
            // The old connection is not known to be dead yet.
            let second = rig.connect(addr(2), HOST, PROTOCOL_CAPABILITIES).await;
            rig.send(second, exits(5)).await;
            let said = rig.said(second);
            assert!(said.contains(&ProtoEvent::ExitEdgesAck { serial: 5, rev: 1 }.to_string()));
            assert!(rig.events.iter().any(|event| matches!(
                event,
                EmulationEvent::Disconnected { addr, fingerprint: None, .. } if *addr == first.0
            )));
            assert_eq!(rig.entered().len(), 1);
            // A straggler does not move it back, but counts.
            rig.frame(first, 5, 1, vec![key(A, 1)]).await;
            assert_eq!(rig.executed(), [key(A, 1)]);
            assert_eq!(rig.said(second), [ack(5, 1)]);
            assert!(rig.entered().is_empty());
        }
    }

    paused_test! {
        async fn a_connection_lost_while_leaving_still_delivers_the_rest() {
            let mut rig = Rig::new(System::Works).await;
            let first = rig.connect(addr(1), HOST, PROTOCOL_CAPABILITIES).await;
            assert!(rig.enter(first, 5).await);
            rig.exit(first).await;
            rig.net.disconnect(first.0, first.1).await;
            let second = rig.connect(addr(2), HOST, PROTOCOL_CAPABILITIES).await;
            rig.entered();
            rig.frame(second, 5, 1, vec![motion(), key(A, 1), key(A, 0)]).await;
            // The host may not have heard that the cursor left.
            assert!(rig.said(second).iter().any(|e| e.starts_with("EdgeExit")));
            assert_eq!(rig.executed(), [key(A, 1), key(A, 0)]);
            assert!(rig.entered().is_empty());
            rig.leave(second, 5, 3).await;
            assert!(rig.said(second).contains(&leave_ack(5)));
        }
    }

    paused_test! {
        async fn unknown_handovers_are_refused_and_a_late_enter_stays_without_effect() {
            let mut rig = Rig::new(System::Works).await;
            let link = rig.connect(addr(1), HOST, PROTOCOL_CAPABILITIES).await;
            rig.frame(link, 9, 1, vec![key(A, 1)]).await;
            assert_eq!(rig.said(link), [lost(9)]);
            rig.leave(link, 9, 3).await;
            assert_eq!(rig.said(link), [lost(9)]);
            // The user turned around before the enter request arrived.
            rig.leave(link, 10, 0).await;
            assert_eq!(rig.said(link), [leave_ack(10)]);
            assert!(!rig.enter(link, 10).await);
            assert!(rig.executed().is_empty() && rig.entered().is_empty());
        }
    }

    paused_test! {
        async fn another_host_takes_over_at_once() {
            let mut rig = Rig::new(System::Works).await;
            let first = rig.connect(addr(1), HOST, PROTOCOL_CAPABILITIES).await;
            let second = rig.connect(addr(2), OTHER, PROTOCOL_CAPABILITIES).await;
            assert!(rig.enter(first, 1).await);
            rig.frame(first, 1, 1, vec![key(A, 1)]).await;
            rig.said(first);
            rig.executed();
            // Both count their handovers on their own.
            assert!(rig.enter(second, 1).await);
            assert_eq!(rig.executed(), [key(A, 0)]);
            assert_eq!(rig.said(first), gave_back(1, 1));
            rig.frame(first, 1, 2, vec![key(B, 1)]).await;
            rig.frame(second, 1, 1, vec![key(A, 1), key(A, 0)]).await;
            assert_eq!(rig.executed(), [key(A, 1), key(A, 0)]);
            assert_eq!(rig.said(first), gave_back(1, 1));
            assert_eq!(rig.said(second), [ack(1, 2)]);
        }
    }

    paused_test! {
        async fn entering_again_waits_for_the_input_of_the_last_time() {
            let mut rig = Rig::new(System::Works).await;
            let link = rig.connect(addr(1), HOST, PROTOCOL_CAPABILITIES).await;
            assert!(rig.enter(link, 1).await);
            rig.exit(link).await;
            rig.leave(link, 1, 2).await;
            assert!(!rig.enter(link, 2).await);
            rig.frame(link, 1, 1, vec![key(A, 1), key(A, 0)]).await;
            assert!(rig.enter(link, 2).await);
            rig.frame(link, 2, 1, vec![key(B, 1)]).await;
            assert_eq!(rig.executed(), [key(A, 1), key(A, 0), key(B, 1)]);
            // But not forever.
            assert!(!rig.enter(link, 3).await);
            rig.wait(ms(300)).await;
            assert!(rig.enter(link, 3).await);
            rig.frame(link, 2, 2, vec![key(B, 0)]).await;
            assert!(rig.said(link).contains(&lost(2)));
        }
    }

    paused_test! {
        /// The report about executed input and the reason to end the control
        /// arrive in any order.
        async fn the_last_answer_counts_everything_that_was_executed() {
            for round in 0..200 {
                let mut rig = Rig::new(System::Works).await;
                let link = rig.connect(addr(1), HOST, PROTOCOL_CAPABILITIES).await;
                assert!(rig.enter(link, 1).await);
                rig.executed();
                let broken = round % 2 == 0;
                if broken {
                    rig.set(System::BreaksAfter(3));
                }
                let frame = InputFrame {
                    serial: 1,
                    first_seq: 1,
                    held_keys: Vec::new(),
                    items: vec![key(A, 1), key(A, 0), key(B, 1), key(B, 0)],
                };
                rig.net.deliver(link.0, link.1, ProtoEvent::InputFrame(frame));
                for _ in 0..round / 2 % 8 {
                    tokio::task::yield_now().await;
                }
                if !broken {
                    rig.emulation.set_incoming_peers(HashMap::new());
                }
                rig.wait(ms(1)).await;
                let applied = rig.executed().len() as u64;
                let said = rig.said(link);
                assert_eq!(said.last_chunk(), Some(&gave_back(1, applied)), "round {round}");
                rig.emulation.terminate().await;
            }
        }
    }

    paused_test! {
        async fn a_lost_last_confirmation_does_not_report_executed_keys_as_missing() {
            let mut rig = Rig::new(System::Works).await;
            let link = rig.connect(addr(1), HOST, PROTOCOL_CAPABILITIES).await;
            assert!(rig.enter(link, 1).await);
            let mut queue = SendQueue::new(1, now());
            queue.on_entered(now(), Some);
            assert_eq!(queue.push(key(A, 1), now()), Push::Queued);
            for frame in queue.poll_frames(now()) {
                rig.send(link, ProtoEvent::InputFrame(frame)).await;
            }
            assert_eq!(rig.said(link), [ack(1, 1)]); // lost
            let other = rig.connect(addr(2), OTHER, PROTOCOL_CAPABILITIES).await;
            assert!(rig.enter(other, 1).await);
            // Two more are lost.
            for answer in rig.answers(link).into_iter().skip(2) {
                match answer {
                    ProtoEvent::InputAck { applied_seq, .. } => {
                        assert!(queue.on_ack(applied_seq, now()));
                    }
                    ProtoEvent::OwnershipLost { .. } => break,
                    other => panic!("unexpected {other}"),
                }
            }
            assert_eq!(queue.finish().undelivered, 0);
        }
    }

    paused_test! {
        async fn a_mouse_button_is_released_once_the_host_can_not_come_back() {
            let mut rig = Rig::new(System::Works).await;
            let first = rig.connect(addr(1), HOST, PROTOCOL_CAPABILITIES).await;
            assert!(rig.enter(first, 5).await);
            rig.frame(first, 5, 1, vec![button(1)]).await;
            rig.net.disconnect(first.0, first.1).await;
            rig.executed();
            rig.wait(ms(5900)).await;
            assert!(rig.executed().is_empty());
            rig.wait(ms(200)).await;
            assert_eq!(rig.executed(), [button(0)]);
            // The record stays, and the button is not released twice.
            let second = rig.connect(addr(2), HOST, PROTOCOL_CAPABILITIES).await;
            rig.leave(second, 5, 2).await;
            rig.frame(second, 5, 2, vec![button(0)]).await;
            assert!(rig.executed().is_empty());
            assert!(rig.said(second).contains(&leave_ack(5)));

            // Back in time, twice: a drag goes on.
            let mut rig = Rig::new(System::Works).await;
            let mut link = rig.connect(addr(1), HOST, PROTOCOL_CAPABILITIES).await;
            assert!(rig.enter(link, 5).await);
            rig.frame(link, 5, 1, vec![button(1)]).await;
            rig.executed();
            for seq in 2..4 {
                rig.net.disconnect(link.0, link.1).await;
                rig.wait(ms(5800)).await;
                link = rig.connect(addr(seq as u8), HOST, PROTOCOL_CAPABILITIES).await;
                rig.frame(link, 5, seq, vec![motion()]).await;
                assert_eq!(rig.executed(), [motion()]);
            }
            rig.frame(link, 5, 4, vec![button(0)]).await;
            assert_eq!(rig.executed(), [button(0)]);
        }
    }

    paused_test! {
        /// Somebody used the mouse of this computer during the interruption
        /// and controls a third one now.
        async fn continuing_stops_the_control_of_another_computer_first() {
            for left in [false, true] {
                let mut rig = Rig::new(System::Works).await;
                let first = rig.connect(addr(1), HOST, PROTOCOL_CAPABILITIES).await;
                assert!(rig.enter(first, 5).await);
                if left {
                    rig.exit(first).await;
                }
                rig.net.disconnect(first.0, first.1).await;
                rig.wait(ms(500)).await;
                rig.entered();
                (rig.capturing, rig.capture_stuck) = (true, true);
                let second = rig.connect(addr(2), HOST, PROTOCOL_CAPABILITIES).await;
                rig.send(second, exits(5)).await;
                rig.frame(second, 5, 1, vec![key(A, 1), key(A, 0)]).await;
                if left {
                    rig.leave(second, 5, 2).await;
                }
                // Would go to the wrong computer. The host asks again.
                assert!(rig.executed().is_empty(), "left: {left}");
                assert!(rig.said(second).is_empty() && rig.entered().is_empty());
                rig.capture_stuck = false;
                rig.frame(second, 5, 1, vec![key(A, 1), key(A, 0)]).await;
                assert!(!rig.capturing);
                assert_eq!(rig.executed(), [key(A, 1), key(A, 0)]);
                assert!(rig.said(second).contains(&ack(5, 2)));
                assert_eq!(rig.entered().len(), usize::from(!left));
                // From now on it is a control like any other.
                rig.capturing = true;
                rig.frame(second, 5, 3, vec![key(B, 1), key(B, 0)]).await;
                assert!(rig.capturing);
                rig.emulation.terminate().await;
            }
        }
    }

    paused_test! {
        async fn a_leave_request_with_nothing_left_does_not_disturb_the_local_user() {
            let mut rig = Rig::new(System::Works).await;
            let first = rig.connect(addr(1), HOST, PROTOCOL_CAPABILITIES).await;
            assert!(rig.enter(first, 5).await);
            rig.frame(first, 5, 1, vec![key(A, 1), key(A, 0)]).await;
            rig.net.disconnect(first.0, first.1).await;
            rig.capturing = true;
            let second = rig.connect(addr(2), HOST, PROTOCOL_CAPABILITIES).await;
            rig.leave(second, 5, 2).await;
            assert!(rig.said(second).contains(&leave_ack(5)));
            assert!(rig.capturing);
        }
    }

    paused_test! {
        /// The host asks at once and then with its 100 ms timer, whatever
        /// that shows, and gives up after 600 ms.
        async fn waiting_for_the_last_input_does_not_cost_the_next_crossing() {
            for phase in [1, 50, 99] {
                for lost in 0..7 {
                    let mut rig = Rig::new(System::Works).await;
                    let link = rig.connect(addr(1), HOST, PROTOCOL_CAPABILITIES).await;
                    assert!(rig.enter(link, 1).await);
                    rig.exit(link).await;
                    let start = now();
                    let mut entered = None;
                    let timer = (0..6).map(|tick| phase + 100 * tick);
                    for (index, at) in std::iter::once(0).chain(timer).enumerate() {
                        let at = start + ms(at);
                        rig.wait(at.saturating_duration_since(now())).await;
                        if index != lost && rig.enter(link, 2).await {
                            entered.get_or_insert(now() - start);
                        }
                    }
                    // Something has to remain for the way there and back.
                    let in_time = entered.is_some_and(|after| after < ms(510));
                    assert!(in_time, "phase {phase}, lost {lost}: {entered:?}");
                    rig.emulation.terminate().await;
                }
            }
        }
    }

    paused_test! {
        async fn a_restarted_host_may_use_the_same_number_again() {
            let mut rig = Rig::new(System::Works).await;
            let link = rig.connect(addr(1), HOST, PROTOCOL_CAPABILITIES).await;
            assert!(rig.enter(link, 1).await);
            rig.frame(link, 1, 1, vec![key(A, 1)]).await;
            let link = rig.connect(addr(1), HOST, PROTOCOL_CAPABILITIES).await;
            assert!(rig.enter(link, 1).await);
            rig.frame(link, 1, 1, vec![key(B, 1)]).await;
            assert_eq!(rig.executed(), [key(A, 1), key(A, 0), key(B, 1)]);
            assert_eq!(rig.said(link), [ack(1, 1)]);
            // Both on the new connection: the exits of the restarted host count,
            // though they carry the number and revision of the old ones.
            let link = rig.connect(addr(1), HOST, PROTOCOL_CAPABILITIES).await;
            rig.entered();
            let moved = ProtoEvent::ExitEdges {
                serial: 1,
                rev: 1,
                report_mask: 1,
                host_side: None,
            };
            rig.send(link, moved).await;
            let enter = ProtoEvent::HandoverEnter {
                serial: 1,
                pos: Position::Left,
                cross_fraction: None,
            };
            rig.send(link, enter).await;
            let entered = rig.entered();
            let last = entered.last().expect("entered again");
            assert_eq!(*last, (link, Some(ExitSpec::from_wire(1, None))));
        }
    }

    paused_test! {
        async fn a_host_that_ignores_the_exit_is_told_after_two_seconds() {
            let mut rig = Rig::new(System::Works).await;
            let link = rig.connect(addr(1), HOST, PROTOCOL_CAPABILITIES).await;
            assert!(rig.enter(link, 1).await);
            rig.exit(link).await;
            for _ in 0..4 {
                rig.send(link, ProtoEvent::Ping).await;
                rig.wait(ms(400)).await;
            }
            assert!(!rig.said(link).contains(&lost(1)));
            for _ in 0..2 {
                rig.send(link, ProtoEvent::Ping).await;
                rig.wait(ms(400)).await;
            }
            assert!(rig.said(link).contains(&lost(1)));
        }
    }

    paused_test! {
        async fn a_locked_host_delivers_what_it_sent_before() {
            let mut rig = Rig::new(System::Works).await;
            let link = rig.connect(addr(1), HOST, PROTOCOL_CAPABILITIES).await;
            assert!(rig.enter(link, 1).await);
            let locked = ProtoEvent::HostInputState {
                state: HostInputState::Locked,
                generation: 1,
            };
            rig.send(link, locked).await;
            rig.frame(link, 1, 1, vec![key(A, 1), key(A, 0)]).await;
            rig.leave(link, 1, 2).await;
            assert_eq!(rig.executed(), [key(A, 1), key(A, 0)]);
            assert!(rig.said(link).contains(&leave_ack(1)));
            assert!(!rig.enter(link, 2).await);
        }
    }

    paused_test! {
        /// The host or RoamKey on it was restarted while this computer thought
        /// it was locked, so its unlock was never reported.
        async fn a_new_connection_of_a_host_starts_unlocked() {
            let mut rig = Rig::new(System::Works).await;
            let mut link = rig.connect(addr(1), HOST, PROTOCOL_CAPABILITIES).await;
            for address in [addr(1), addr(2)] {
                let locked = ProtoEvent::HostInputState {
                    state: HostInputState::Locked,
                    generation: 9,
                };
                rig.send(link, locked).await;
                assert!(!rig.enter(link, 1).await);
                link = rig.connect(address, HOST, PROTOCOL_CAPABILITIES).await;
                assert!(rig.enter(link, 1).await, "refused from {address}");
                rig.frame(link, 1, 1, vec![key(A, 1), key(A, 0)]).await;
                assert_eq!(rig.executed(), [key(A, 1), key(A, 0)]);
                rig.leave(link, 1, 2).await;
            }
        }
    }

    paused_test! {
        async fn a_host_that_reports_its_unlock_may_enter_again() {
            let mut rig = Rig::new(System::Works).await;
            let link = rig.connect(addr(1), HOST, PROTOCOL_CAPABILITIES).await;
            for (generation, state) in [(1, HostInputState::Locked), (2, HostInputState::Unlocked)] {
                rig.send(link, ProtoEvent::HostInputState { state, generation }).await;
                assert_eq!(
                    rig.enter(link, generation).await,
                    state == HostInputState::Unlocked
                );
            }
        }
    }

    paused_test! {
        /// While its display sleeps this computer can't place the cursor and
        /// must not confirm the entry. No input arrives before that, so the
        /// entry itself has to turn the display on.
        async fn an_entry_wakes_a_sleeping_display() {
            let mut rig = Rig::new(System::Asleep(2)).await;
            let link = rig.connect(addr(1), HOST, PROTOCOL_CAPABILITIES).await;
            assert!(!rig.enter(link, 1).await, "nowhere to put the cursor yet");
            assert!(!rig.enter(link, 1).await, "the display is still turning on");
            assert!(rig.enter(link, 1).await, "the repeated entry succeeds");
            assert_eq!(rig.warps(), 1);
            rig.frame(link, 1, 1, vec![key(A, 1), key(A, 0)]).await;
            assert_eq!(rig.executed(), [key(A, 1), key(A, 0)]);
        }
    }

    paused_test! {
        async fn revoking_and_quitting_release_the_keys_and_tell_the_host() {
            let mut rig = Rig::new(System::Works).await;
            let link = rig.connect(addr(1), HOST, PROTOCOL_CAPABILITIES).await;
            assert!(rig.enter(link, 1).await);
            rig.frame(link, 1, 1, vec![key(A, 1)]).await;
            rig.said(link);
            rig.emulation.set_incoming_peers(HashMap::new());
            rig.wait(ms(1)).await;
            assert_eq!(rig.executed(), [key(A, 1), key(A, 0)]);
            assert_eq!(rig.said(link), gave_back(1, 1));

            let mut rig = Rig::new(System::Works).await;
            let link = rig.connect(addr(1), HOST, PROTOCOL_CAPABILITIES).await;
            assert!(rig.enter(link, 1).await);
            rig.frame(link, 1, 1, vec![key(A, 1)]).await;
            rig.said(link);
            rig.emulation.terminate().await;
            assert_eq!(rig.executed(), [key(A, 1), key(A, 0)]);
            assert_eq!(rig.said(link), gave_back(1, 1));
        }
    }

    paused_test! {
        /// The host keeps the button of files it takes over.
        async fn files_taken_back_release_the_button_at_once_and_only_once() {
            let mut rig = Rig::new(System::Works).await;
            let caps = PROTOCOL_CAPABILITIES | roamkey_proto::CAP_FILE_DRAG_V1;
            let link = rig.connect(addr(1), HOST, caps).await;
            assert!(rig.enter(link, 1).await);
            rig.frame(link, 1, 1, vec![button(1)]).await;
            rig.emulation
                .send_leave_event(link.0, link.1, false, Some((7, None)), None, None);
            rig.wait(ms(1)).await;
            assert_eq!(rig.executed(), [button(1), button(0)]);
            rig.frame(link, 1, 2, vec![button(0)]).await;
            rig.leave(link, 1, 2).await;
            assert!(rig.executed().is_empty());
            assert!(rig.said(link).contains(&leave_ack(1)));
        }
    }
}
