use crate::config::local_commit;
use crate::exit_edges::{EdgeReportLimiter, accept_exit_edges, serial_is_newer};
use crate::file_transfer::paste_filter::{PasteFilter, PasteKey};
use crate::listen::{ListenEvent, ListenerCreationError, ListenerSession, RoamKeyListener};
use crate::route::ExitSpec;
use futures::StreamExt;
use input_emulation::{
    EdgeWarpOutcome, EmulationHandle, InputEmulation, InputEmulationError, ReceivePostProcessing,
};
use input_event::{
    Event,
    display::{DisplayEdge, DisplayLayout},
};
use local_channel::mpsc::{Receiver, Sender, channel};
use roamkey_ipc::IncomingPeerConfig;
use roamkey_proto::{
    CAP_GRID_V1, CAP_TRANSACTIONAL_HANDOVER, ClipboardPayload, HandoverWarpStatus, HostInputState,
    LEAVE_HANDOVER, LEAVE_RELEASE_ONLY, Position, ProtoEvent, encode_clipboard_event,
};
use std::{
    cell::{Cell, RefCell},
    collections::{HashMap, HashSet},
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
        ClipboardPayload::Text(_) => peer.clipboard_send,
        ClipboardPayload::FileOffer(_) | ClipboardPayload::FilePull { .. } => peer.file_send,
    }
}

/// Whether `content` from an authorized incoming peer may be accepted:
/// text follows its `clipboard_receive`, files its `file_receive`.
pub(crate) fn incoming_may_receive(peer: &IncomingPeerConfig, content: &ClipboardPayload) -> bool {
    match content {
        ClipboardPayload::Text(_) => peer.clipboard_receive,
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
        from_fingerprint: String,
        content: ClipboardPayload,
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
        let emulation_proxy = EmulationProxy::new(backend);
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
}

impl ListenTask {
    /// Hand peer input to emulation, unless it is a ⌘V that should first
    /// download a pending clipboard file offer.
    fn consume_input(&mut self, event: Event, addr: SocketAddr) {
        let armed = input_capture::paste_hook::is_armed();
        match self
            .paste_filters
            .entry(addr)
            .or_default()
            .classify(&event, armed)
        {
            PasteKey::Pass => self.emulation_proxy.consume(event, addr),
            PasteKey::Swallow => {}
            PasteKey::Intercept => {
                if input_capture::paste_hook::trigger() {
                    log::info!("intercepted ⌘V from {addr} for pending clipboard file offer");
                } else {
                    self.emulation_proxy.consume(event, addr);
                }
            }
        }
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
        loop {
            select! {
                e = self.listener.next() => {match e {
                    Some(ListenEvent::Msg { event, addr, session }) => {
                        log::trace!("{event} <-<-<-<-<- {addr} session {session}");
                        last_response.insert(addr, (session, Instant::now()));
                        match event {
                            ProtoEvent::Enter(pos) => {
                                if !remote_input_allowed(&self.locked_hosts, addr) {
                                    log::debug!("dropping Enter from locked host {addr}");
                                } else if let Some(fingerprint) = self.listener.get_certificate_fingerprint(addr, session).await {
                                    if !self.session_is_current(addr, session) {
                                        continue;
                                    }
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
                                completed_handovers.insert(
                                    key,
                                    CompletedHandover {
                                        serial,
                                        warp,
                                        layout: completed_layout,
                                        topology_generation,
                                    },
                                );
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
                            msg @ (ProtoEvent::GroupLayout(_) | ProtoEvent::GroupControl(_)) => {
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
                                        preview.show(&input_event::DragPreview { name: "文件".into(), folder: false, count: 1 });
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
                            ProtoEvent::HandoverInput { serial, event } => {
                                if classify_transactional_input(
                                    &self.locked_hosts,
                                    &input_owner_sessions,
                                    addr,
                                    session,
                                    serial,
                                ) == TransactionalInputDisposition::Consume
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
                                let receive_ok = self.addr_to_fingerprint
                                    .get(&addr)
                                    .and_then(|fp| self.incoming_peers.get(fp))
                                    .is_some_and(|peer| incoming_may_receive(peer, &content));
                                if !receive_ok {
                                    log::debug!(
                                        "dropping clipboard frame from {addr}: receive gate for this content disabled or unauthorized peer"
                                    );
                                } else {
                                    // Service writes the local clipboard
                                    // (independently of input emulation,
                                    // which may be unavailable without
                                    // Accessibility), suppresses the
                                    // monitor's self-echo, and forwards to
                                    // other peers honoring the
                                    // (originator, content) gate.
                                    self.event_tx.send(EmulationEvent::ClipboardReceived {
                                        addr,
                                        from_fingerprint,
                                        content,
                                    }).expect("channel closed");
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
                        let targets = reverse_clipboard_targets(
                            &self.addr_to_fingerprint,
                            &self.incoming_peers,
                            &exclude_ips,
                            &content,
                        );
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
                            None => log::debug!("no session to {addr}; dropping {event}"),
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
                            (instant.elapsed() > Duration::from_secs(1))
                                .then_some((addr, session))
                        })
                        .collect();
                    for (addr, session) in timed_out {
                        // The map is keyed by address, so verify the exact
                        // generation before removing a timeout snapshot that
                        // could have been superseded by a newer session.
                        if !last_response.get(&addr).is_some_and(|(current, instant)| {
                            *current == session
                                && instant.elapsed() > Duration::from_secs(1)
                        }) {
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
}

enum ProxyRequest {
    Input(Event, SocketAddr),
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
    fn new(backend: Option<input_emulation::Backend>) -> Self {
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

struct EmulationTask {
    backend: Option<input_emulation::Backend>,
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
}

impl EmulationTask {
    fn cache_display_layout(&self, layout: Option<DisplayLayout>) {
        self.display_bounds
            .set(layout.as_ref().and_then(DisplayLayout::size));
        self.display_layout.replace(layout);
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
            r = InputEmulation::new(self.backend) => r?,
            // Keep cache/handle teardown effective while the backend is being
            // requested; this branch returns only for Terminate.
            _ = wait_for_termination(
                &mut self.request_rx,
                &mut self.handles,
                &mut self.post_processing,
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
        loop {
            tokio::select! {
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
                        emulation.consume(event, handle).await?;
                    },
                    ProxyRequest::Remove(addr) => {
                        if let Some(handle) = self.handles.remove(&addr) {
                            #[cfg(windows)]
                            for event in self.peer_buttons.release(addr) {
                                emulation.consume(event, handle).await?;
                            }
                            emulation.destroy(handle).await;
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
                            for event in self.peer_buttons.release(addr) {
                                emulation.consume(event, handle).await?;
                            }
                            emulation.destroy(handle).await;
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
) {
    loop {
        match rx.recv().await.expect("channel closed") {
            ProxyRequest::Terminate => return,
            ProxyRequest::Input(_, _) => continue,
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
        assert_eq!(
            reverse_clipboard_targets(&addr_to_fingerprint, &incoming_peers, &none, &text()),
            vec![text_only]
        );
        assert_eq!(
            reverse_clipboard_targets(&addr_to_fingerprint, &incoming_peers, &none, &offer()),
            vec![files_only]
        );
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
