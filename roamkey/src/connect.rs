use crate::client::ClientManager;
use crate::config::local_commit;
use crate::discovery::{PrimaryCache, normalize_mdns_name};
use input_event::{Event as InputEvent, KeyboardEvent};
use local_channel::mpsc::{Receiver, Sender, channel};
use roamkey_ipc::{ClientHandle, ConnectionMode, DEFAULT_PORT, group::normalize_fingerprint};
use roamkey_proto::{
    MAX_CLIPBOARD_SIZE, MAX_EVENT_SIZE, PROTOCOL_MAGIC, ProtoEvent, decode_clipboard_event,
    decode_display_layout_event, decode_fixed_event, encode_clipboard_event,
    encode_display_layout_event,
};
use std::{
    cell::{Cell, RefCell},
    collections::{HashMap, HashSet, VecDeque},
    hash::{DefaultHasher, Hash, Hasher},
    io,
    net::{IpAddr, SocketAddr},
    rc::Rc,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};
use thiserror::Error;
use tokio::{
    net::UdpSocket,
    sync::{Mutex, Notify},
    task::{JoinSet, spawn_local},
};
use webrtc_dtls::{
    config::{Config, ExtendedMasterSecretType},
    conn::DTLSConn,
    crypto::Certificate,
};
use webrtc_util::Conn;

type ArcConn = Arc<dyn Conn + Send + Sync>;
pub(crate) type ConnectionSession = u64;

#[derive(Clone)]
struct ConnectionSlot {
    handle: ClientHandle,
    session: ConnectionSession,
    conn: ArcConn,
}

#[derive(Clone, Default)]
struct SessionTracker {
    next: Rc<Cell<ConnectionSession>>,
    current: Rc<RefCell<HashMap<ClientHandle, ConnectionSession>>>,
    /// When anything arrived for the last time, and on which session. Outlives
    /// that session.
    heard: Rc<RefCell<HashMap<ClientHandle, (ConnectionSession, Instant)>>>,
}

impl SessionTracker {
    fn note_heard(&self, handle: ClientHandle, session: ConnectionSession) {
        let heard = (session, Instant::now());
        self.heard.borrow_mut().insert(handle, heard);
    }

    fn heard_since(&self, handle: ClientHandle, session: ConnectionSession, at: Instant) -> bool {
        let heard = self.heard.borrow();
        heard
            .get(&handle)
            .is_some_and(|(on, last)| *on == session && *last >= at)
    }

    fn allocate(&self, handle: ClientHandle) -> ConnectionSession {
        let mut session = self.next.get().wrapping_add(1);
        if session == 0 {
            session = 1;
        }
        self.next.set(session);
        self.current.borrow_mut().insert(handle, session);
        session
    }

    fn is_current(&self, handle: ClientHandle, session: ConnectionSession) -> bool {
        self.current.borrow().get(&handle).copied() == Some(session)
    }

    fn current(&self, handle: ClientHandle) -> Option<ConnectionSession> {
        self.current.borrow().get(&handle).copied()
    }

    fn remove_if_current(&self, handle: ClientHandle, session: ConnectionSession) -> bool {
        if !self.is_current(handle, session) {
            return false;
        }
        self.current.borrow_mut().remove(&handle);
        true
    }
}

#[derive(Debug, Error)]
pub(crate) enum RoamKeyConnectionError {
    #[error(transparent)]
    Bind(#[from] io::Error),
    #[error(transparent)]
    Dtls(#[from] webrtc_dtls::Error),
    #[error(transparent)]
    Webrtc(#[from] webrtc_util::Error),
    #[error("not connected")]
    NotConnected,
    #[error("emulation is disabled on the target device")]
    TargetEmulationDisabled,
    #[error("Connection timed out")]
    Timeout,
    #[error("peer presented an unexpected certificate fingerprint")]
    FingerprintMismatch,
}

/// Outcome of checking the certificate a dialed peer presented against
/// the fingerprint recorded on the client (contracts S03).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FingerprintCheck {
    /// The client records no fingerprint (legacy manual connection): the
    /// peer is not verified, as before.
    NotPinned,
    Match,
    /// Different, missing, or not comparable: the connection must go.
    Mismatch,
}

/// Compare the expected fingerprint of a client with the one its peer
/// presented. Both sides are normalized first; an expected value that is
/// not a valid fingerprint, or a peer without a valid one, never matches.
pub(crate) fn check_peer_fingerprint(
    expected: Option<&str>,
    presented: Option<&str>,
) -> FingerprintCheck {
    let Some(expected) = expected else {
        return FingerprintCheck::NotPinned;
    };
    match (
        normalize_fingerprint(expected),
        presented.and_then(normalize_fingerprint),
    ) {
        (Some(expected), Some(presented)) if expected == presented => FingerprintCheck::Match,
        _ => FingerprintCheck::Mismatch,
    }
}

/// Clients whose dial was refused because the peer's fingerprint did not
/// match, in order, until the service takes them. Shared by every clone of
/// [`RoamKeyConnection`].
#[derive(Clone, Default)]
struct MismatchQueue {
    handles: Rc<RefCell<VecDeque<ClientHandle>>>,
    notify: Rc<Notify>,
}

impl MismatchQueue {
    fn push(&self, handle: ClientHandle) {
        self.handles.borrow_mut().push_back(handle);
        self.notify.notify_one();
    }
}

/// Events delivered from the outbound connection tasks to the capture loop.
/// A disconnect is deliberately distinct from a wire `Leave`: the peer is no
/// longer reachable, so capture must be released locally without trying to
/// send cleanup events over (and potentially reconnect) the dead session.
#[derive(Debug)]
pub(crate) enum RoamKeyConnectionEvent {
    Received {
        handle: ClientHandle,
        addr: SocketAddr,
        session: ConnectionSession,
        event: ProtoEvent,
    },
    Disconnected {
        handle: ClientHandle,
        session: ConnectionSession,
    },
}

/// Events that don't drive the receiver's input emulation, so they are
/// still delivered to a peer whose latest Pong reported emulation disabled.
/// Numbered input is among them: a peer that can't execute it doesn't confirm
/// it, and what was queued before a reconnect must not wait for the first Pong.
fn sendable_without_emulation(event: &ProtoEvent) -> bool {
    matches!(
        event,
        ProtoEvent::HostInputState { .. }
            | ProtoEvent::Clipboard { .. }
            | ProtoEvent::GroupLayout(_)
            | ProtoEvent::GroupControl(_)
            | ProtoEvent::UpdateOrder(_)
            | ProtoEvent::UpdateReport(_)
            | ProtoEvent::InputFrame(_)
            | ProtoEvent::InputLeave { .. }
    )
}

/// Before a DTLS peer proves it speaks RoamKey, only its protocol `Hello`
/// may affect connection or input state. The caller still validates the
/// hello's magic and rejects a foreign value.
pub(crate) fn handshake_allows_event(hello_ok: bool, event: &ProtoEvent) -> bool {
    hello_ok || matches!(event, ProtoEvent::Hello { .. })
}

/// Cleanup already committed to an exact transport generation must remain
/// deliverable after Service removes or reconfigures the corresponding
/// `ClientManager` entry. Ordinary input is deliberately excluded: a stale
/// capture event must not gain permission merely because it still knows an old
/// session number.
fn is_session_cleanup_event(event: &ProtoEvent) -> bool {
    matches!(
        event,
        ProtoEvent::Leave(_)
            | ProtoEvent::HandoverLeave { .. }
            | ProtoEvent::InputLeave { .. }
            | ProtoEvent::Input(InputEvent::Keyboard(KeyboardEvent::Key { state: 0, .. }))
            | ProtoEvent::HandoverInput {
                event: InputEvent::Keyboard(KeyboardEvent::Key { state: 0, .. }),
                ..
            }
            | ProtoEvent::Input(InputEvent::Keyboard(KeyboardEvent::Modifiers {
                depressed: 0,
                latched: 0,
                locked: 0,
                group: 0,
            }))
            | ProtoEvent::HandoverInput {
                event: InputEvent::Keyboard(KeyboardEvent::Modifiers {
                    depressed: 0,
                    latched: 0,
                    locked: 0,
                    group: 0,
                }),
                ..
            }
    )
}

/// What the log shows of an event: of a keyboard event only that it is one.
fn log_label(event: &ProtoEvent) -> String {
    match event {
        ProtoEvent::Input(InputEvent::Keyboard(_)) => "keyboard event".into(),
        ProtoEvent::HandoverInput {
            serial,
            event: InputEvent::Keyboard(_),
        } => format!("HandoverInput({serial}, keyboard event)"),
        event => event.to_string(),
    }
}

const DEFAULT_CONNECTION_TIMEOUT: Duration = Duration::from_secs(5);

/// How patient one dial is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct DialPace {
    timeout: Duration,
    /// Time between two repetitions of an unanswered handshake message.
    flight_interval: Duration,
}

const NORMAL_DIAL: DialPace = DialPace {
    timeout: DEFAULT_CONNECTION_TIMEOUT,
    flight_interval: Duration::from_secs(1),
};

/// For a peer that was lost while being controlled. Short attempts, because
/// one started before this computer or the peer got its new address can't
/// succeed any more; frequent repetitions, so that a short attempt still copes
/// with packet loss.
const URGENT_DIAL: DialPace = DialPace {
    timeout: Duration::from_secs(2),
    flight_interval: Duration::from_millis(250),
};

/// Pause between two urgent dials, some of which fail at once (no network).
const URGENT_DIAL_PAUSE: Duration = Duration::from_millis(200);

/// Initial backoff between connect attempts that find no usable address
/// (no static IPs, no DNS-resolved IPs, no mDNS primary hint). Doubles
/// on each subsequent failure up to [`MAX_RETRY_BACKOFF`]. The backoff
/// is bypassed entirely when the input set changes (e.g. mDNS browse
/// resolves a primary, DNS lookup returns IPs) so a peer that comes
/// back online reconnects on the next mouse event without waiting.
const INITIAL_RETRY_BACKOFF: Duration = Duration::from_secs(1);
const MAX_RETRY_BACKOFF: Duration = Duration::from_secs(30);

/// Per-handle gate that throttles repeat connect attempts when nothing
/// new is available to dial. `signature` hashes the candidate set we
/// last attempted; if the current set differs we skip the gate and
/// retry immediately. Otherwise `next_attempt_at` enforces exponential
/// backoff capped at [`MAX_RETRY_BACKOFF`].
struct RetryState {
    next_attempt_at: Instant,
    backoff: Duration,
    signature: u64,
}

fn signature_of(ips: &HashSet<IpAddr>, port: u16, primary: Option<IpAddr>) -> u64 {
    let mut sorted: Vec<IpAddr> = ips.iter().copied().collect();
    sorted.sort();
    let mut hasher = DefaultHasher::new();
    sorted.hash(&mut hasher);
    port.hash(&mut hasher);
    primary.hash(&mut hasher);
    hasher.finish()
}

/// Update `retry_state[handle]` after a failed connect attempt: doubles
/// the backoff (capped at [`MAX_RETRY_BACKOFF`]) and stamps the
/// candidate-set signature so a later signature change can short-
/// circuit the gate.
fn record_retry_failure(
    retry_state: &Rc<RefCell<HashMap<ClientHandle, RetryState>>>,
    handle: ClientHandle,
    ips: &HashSet<IpAddr>,
    port: u16,
    primary: Option<IpAddr>,
) {
    let sig = signature_of(ips, port, primary);
    let mut map = retry_state.borrow_mut();
    let entry = map.entry(handle).or_insert(RetryState {
        next_attempt_at: Instant::now(),
        backoff: INITIAL_RETRY_BACKOFF,
        signature: sig,
    });
    entry.signature = sig;
    let next = entry.backoff;
    entry.next_attempt_at = Instant::now() + next;
    entry.backoff = (next * 2).min(MAX_RETRY_BACKOFF);
}

async fn connect(
    addr: SocketAddr,
    cert: Certificate,
    pace: DialPace,
    answered: Arc<AtomicBool>,
) -> Result<(Arc<dyn Conn + Sync + Send>, SocketAddr), (SocketAddr, RoamKeyConnectionError)> {
    log::info!("connecting to {addr} ...");
    // Bind family must match the target's: a 0.0.0.0 socket fails
    // `connect()` to a v6 peer with EAFNOSUPPORT, and vice versa.
    // On a v4-only kernel the `[::]:0` bind itself errors out and
    // the caller treats it as a normal per-address connect failure.
    let bind_addr: &str = match addr {
        SocketAddr::V4(_) => "0.0.0.0:0",
        SocketAddr::V6(_) => "[::]:0",
    };
    let conn = Arc::new(
        UdpSocket::bind(bind_addr)
            .await
            .map_err(|e| (addr, e.into()))?,
    );
    conn.connect(addr).await.map_err(|e| (addr, e.into()))?;
    let config = Config {
        certificates: vec![cert],
        server_name: "ignored".to_owned(),
        insecure_skip_verify: true,
        extended_master_secret: ExtendedMasterSecretType::Require,
        flight_interval: pace.flight_interval,
        // Only takes note of the answer. Which computer it is gets checked
        // after the handshake, by `connect_to_handle`.
        verify_peer_certificate: Some(Arc::new(move |_: &[Vec<u8>], _: &[_]| {
            answered.store(true, Ordering::Relaxed);
            Ok(())
        })),
        ..Default::default()
    };
    let timeout = tokio::time::sleep(pace.timeout);
    tokio::select! {
        _ = timeout => Err((addr, RoamKeyConnectionError::Timeout)),
        result = DTLSConn::new(conn, config, true, None) => match result {
            Ok(dtls_conn) => Ok((Arc::new(dtls_conn), addr)),
            Err(e) => Err((addr, e.into())),
        }
    }
}

/// Time the preferred address gets to handshake alone before the
/// rest of the candidate list joins the race. Modeled on RFC 8305
/// "happy eyeballs" v6→v4 fallback delay; long enough that a healthy
/// preferred address virtually always wins, short enough that a
/// broken preferred path only slightly delays connect.
const PREFERRED_ADDR_HEAD_START: Duration = Duration::from_millis(200);

async fn connect_any(
    addrs: &[SocketAddr],
    preferred: Option<SocketAddr>,
    cert: Certificate,
    pace: DialPace,
    answered: &Arc<AtomicBool>,
) -> Result<(Arc<dyn Conn + Send + Sync>, SocketAddr), RoamKeyConnectionError> {
    let mut joinset = JoinSet::new();
    if let Some(p) = preferred {
        // Dial the peer's mDNS-advertised primary first. If it
        // handshakes within `PREFERRED_ADDR_HEAD_START` we're done
        // before the others even start — the dialer biases toward
        // the OS-preferred interface (Mac service order, Linux
        // default route) without relying on RTT racing alone.
        joinset.spawn_local(connect(p, cert.clone(), pace, answered.clone()));
        let head_start = tokio::time::sleep(PREFERRED_ADDR_HEAD_START);
        tokio::pin!(head_start);
        loop {
            tokio::select! {
                _ = &mut head_start => break,
                Some(r) = joinset.join_next() => match r.expect("join error") {
                    Ok(conn) => return Ok(conn),
                    Err((a, e)) => log::warn!("failed to connect to {a}: `{e}`"),
                },
            }
        }
    }
    for &addr in addrs {
        if Some(addr) == preferred {
            // already racing; don't dial the same socket twice
            continue;
        }
        joinset.spawn_local(connect(addr, cert.clone(), pace, answered.clone()));
    }
    loop {
        match joinset.join_next().await {
            None => return Err(RoamKeyConnectionError::NotConnected),
            Some(r) => match r.expect("join error") {
                Ok(conn) => return Ok(conn),
                Err((a, e)) => {
                    log::warn!("failed to connect to {a}: `{e}`")
                }
            },
        };
    }
}

pub(crate) struct RoamKeyConnection {
    cert: Certificate,
    client_manager: ClientManager,
    conns: Rc<Mutex<HashMap<SocketAddr, ConnectionSlot>>>,
    sessions: SessionTracker,
    /// In-flight dial token per handle. The token is also the prospective DTLS
    /// session generation, so reset/delete can invalidate a dial before Slab
    /// reuses the numeric handle for another peer.
    connecting: Rc<Mutex<HashMap<ClientHandle, ConnectionSession>>>,
    recv_rx: Receiver<RoamKeyConnectionEvent>,
    recv_tx: Sender<RoamKeyConnectionEvent>,
    ping_response: Rc<RefCell<HashSet<(SocketAddr, ConnectionSession)>>>,
    /// Send timestamp of the most-recent keepalive ping per active
    /// address. `receive_loop` subtracts it on `Pong` to get the live
    /// round-trip latency of the *active* connection — measured over
    /// the real DTLS/UDP path, so it's accurate and works even where a
    /// host firewall drops the TCP probe (the active address is then
    /// excluded from TCP probing; see [`ClientManager::probe_targets`]).
    ping_sent_at: Rc<RefCell<HashMap<(SocketAddr, ConnectionSession), Instant>>>,
    /// Map of `peer_hostname -> primary_ipv4` populated by the
    /// `Discovery` mDNS browse task. Read on every `connect_to_handle`
    /// to bias which address gets the handshake head-start. Empty
    /// when discovery is disabled or no peer hint has arrived yet.
    primary_hints: PrimaryCache,
    /// Per-handle retry gate. Suppresses connect spawns when the
    /// previous attempt failed and nothing new is available to dial,
    /// so an offline peer doesn't trigger a fresh `connect_to_handle`
    /// (and the associated DNS / mDNS lookup churn) on every mouse
    /// event. Cleared on successful connect; bypassed automatically
    /// when the candidate-set signature changes.
    retry_state: Rc<RefCell<HashMap<ClientHandle, RetryState>>>,
    /// Clients dialed without backoff until the given time, see
    /// [`Self::redial_urgently`].
    urgent: UrgentDials,
    /// Dials refused because the peer's fingerprint did not match.
    mismatches: MismatchQueue,
}

impl RoamKeyConnection {
    pub(crate) fn new(
        cert: Certificate,
        client_manager: ClientManager,
        primary_hints: PrimaryCache,
    ) -> Self {
        let (recv_tx, recv_rx) = channel();
        Self {
            cert,
            client_manager,
            conns: Default::default(),
            sessions: Default::default(),
            connecting: Default::default(),
            recv_rx,
            recv_tx,
            ping_response: Default::default(),
            ping_sent_at: Default::default(),
            primary_hints,
            retry_state: Default::default(),
            urgent: Default::default(),
            mismatches: Default::default(),
        }
    }

    pub(crate) async fn recv(&mut self) -> RoamKeyConnectionEvent {
        loop {
            let event = self.recv_rx.recv().await.expect("channel closed");
            let is_current =
                match &event {
                    // Names its handover and stays true after the connection
                    // is gone: without it, executed keys count as undelivered.
                    RoamKeyConnectionEvent::Received {
                        event: ProtoEvent::InputAck { .. },
                        ..
                    } => true,
                    RoamKeyConnectionEvent::Received {
                        handle,
                        addr,
                        session,
                        ..
                    } => {
                        self.sessions.is_current(*handle, *session)
                            && self.conns.lock().await.get(addr).is_some_and(|slot| {
                                slot.handle == *handle && slot.session == *session
                            })
                    }
                    RoamKeyConnectionEvent::Disconnected {
                        handle, session, ..
                    } => self
                        .sessions
                        .current(*handle)
                        .is_none_or(|current| current == *session),
                };
            if is_current {
                return event;
            }
            log::debug!("dropping queued event from a replaced outbound DTLS session");
        }
    }

    /// Return the authenticated transport generation currently selected for
    /// `handle`. Capture pins a handover and every Ack-gated input event to
    /// this value so a reconnect cannot inherit an in-flight crossing.
    pub(crate) fn current_session(&self, handle: ClientHandle) -> Option<ConnectionSession> {
        self.client_manager.active_addr(handle)?;
        self.sessions.current(handle)
    }

    /// Certificate of the peer behind the last established session.
    pub(crate) fn peer_fingerprint(&self, handle: ClientHandle) -> Option<String> {
        self.client_manager.peer_fingerprint(handle)
    }

    /// When anything arrived on `session` for the last time. Unknown once
    /// something arrived on a later one.
    pub(crate) fn last_heard(
        &self,
        handle: ClientHandle,
        session: ConnectionSession,
    ) -> Option<Instant> {
        let heard = self.sessions.heard.borrow().get(&handle).copied();
        heard.and_then(|(on, at)| (on == session).then_some(at))
    }

    /// Whether `handle` answers an urgent dial that is still going on.
    pub(crate) fn answers_urgent_dial(&self, handle: ClientHandle) -> bool {
        let urgent = self.urgent.borrow();
        let dial = urgent.get(&handle);
        dial.is_some_and(|dial| dial.answered.load(Ordering::Relaxed))
    }

    #[cfg(any(target_os = "macos", windows))]
    pub(crate) fn may_send_drag(&self, handle: ClientHandle) -> bool {
        self.client_manager.file_send_enabled(handle)
    }

    #[cfg(any(target_os = "macos", windows))]
    pub(crate) fn may_receive_drag(&self, handle: ClientHandle) -> bool {
        self.client_manager.file_receive_enabled(handle)
    }

    /// Cheap send-only handle that shares all the dialer state with
    /// `self`. The clone's `recv_rx` is a dead stub — only the
    /// original [`RoamKeyConnection`] (held by Capture) drains the
    /// live receiver. Used by Service to fan clipboard frames out
    /// without routing through the capture session loop.
    pub(crate) fn sender_clone(&self) -> Self {
        let (_, dead_rx) = channel();
        Self {
            cert: self.cert.clone(),
            client_manager: self.client_manager.clone(),
            conns: self.conns.clone(),
            sessions: self.sessions.clone(),
            connecting: self.connecting.clone(),
            recv_rx: dead_rx,
            recv_tx: self.recv_tx.clone(),
            ping_response: self.ping_response.clone(),
            ping_sent_at: self.ping_sent_at.clone(),
            primary_hints: self.primary_hints.clone(),
            retry_state: self.retry_state.clone(),
            urgent: self.urgent.clone(),
            mismatches: self.mismatches.clone(),
        }
    }

    /// Wait for the next client whose dial was refused because the peer
    /// presented a different certificate fingerprint than the one
    /// recorded (S03), oldest first. Each refusal is reported once, to
    /// whichever clone takes it; feed it to
    /// `Input::ClientFingerprintMismatch`. Cancel-safe, so it can be a
    /// `select!` branch.
    pub(crate) async fn fingerprint_mismatch(&self) -> ClientHandle {
        loop {
            if let Some(handle) = self.mismatches.handles.borrow_mut().pop_front() {
                return handle;
            }
            self.mismatches.notify.notified().await;
        }
    }

    /// Start dialing `handle` if it is active and has neither an
    /// established session nor a dial in flight, subject to the same
    /// retry backoff as [`Self::send`]. Returns at once; the outcome shows
    /// up in the client state (and as a fingerprint refusal, if any).
    /// Lets the host connect to its members before any input is sent.
    pub(crate) async fn ensure_dialing(&self, handle: ClientHandle) {
        let Some((_, state)) = self.client_manager.get_state(handle) else {
            return;
        };
        if !state.active {
            return;
        }
        if let Some(addr) = state.active_addr {
            let established = self.conns.lock().await.get(&addr).is_some_and(|slot| {
                slot.handle == handle && self.sessions.is_current(handle, slot.session)
            });
            if established {
                return;
            }
        }
        self.start_dial(handle).await;
    }

    /// The connection to `handle` broke while input for it is waiting: dial
    /// again and again for `window`, ignoring the retry backoff and leaving it
    /// as it is. Ends early once there is a session or the client is disabled.
    pub(crate) fn redial_urgently(&self, handle: ClientHandle, window: Duration) {
        let until = Instant::now() + window;
        if let Some(dial) = self.urgent.borrow_mut().get_mut(&handle) {
            // Already at it, now with the new deadline.
            dial.until = until;
            return;
        }
        let dial = UrgentDial {
            until,
            answered: Default::default(),
        };
        self.urgent.borrow_mut().insert(handle, dial);
        let conn = self.sender_clone();
        spawn_local(async move {
            while is_urgent(&conn.urgent, handle)
                && conn.current_session(handle).is_none()
                && conn
                    .client_manager
                    .get_state(handle)
                    .is_some_and(|(_, state)| state.active)
            {
                conn.start_dial(handle).await;
                tokio::time::sleep(URGENT_DIAL_PAUSE).await;
            }
            conn.urgent.borrow_mut().remove(&handle);
        });
    }

    /// Spawn a dial for `handle` unless one is in flight or the retry
    /// gate says not yet.
    async fn start_dial(&self, handle: ClientHandle) {
        let mut connecting = self.connecting.lock().await;
        let urgent = is_urgent(&self.urgent, handle);
        if !connecting.contains_key(&handle) && (urgent || self.should_attempt(handle)) {
            // A prospective session is not established yet. Clear any stale
            // address first so `current_session()` cannot expose the dial token
            // to Capture as a usable DTLS generation.
            self.client_manager.set_active_addr(handle, None);
            self.client_manager.set_alive(handle, false);
            let session = self.sessions.allocate(handle);
            connecting.insert(handle, session);
            // connect in the background
            spawn_local(connect_to_handle(
                self.client_manager.clone(),
                self.cert.clone(),
                handle,
                session,
                self.conns.clone(),
                self.sessions.clone(),
                self.connecting.clone(),
                self.recv_tx.clone(),
                self.ping_response.clone(),
                self.ping_sent_at.clone(),
                self.primary_hints.clone(),
                self.retry_state.clone(),
                self.mismatches.clone(),
                self.urgent.clone(),
            ));
        }
    }

    pub(crate) async fn send(
        &self,
        event: ProtoEvent,
        handle: ClientHandle,
    ) -> Result<(), RoamKeyConnectionError> {
        let event_label = log::log_enabled!(log::Level::Trace).then(|| log_label(&event));
        // Lock-recovery status is control-plane information, not input
        // emulation. It must still reach a peer whose latest Pong reported
        // emulation unavailable (including the reconnect window before the
        // first Pong), otherwise the recovery dialog can never explain why
        // forwarding stopped. Clipboard text likewise needs no input
        // emulation on the receiver (it may lack Accessibility and still
        // sync its clipboard). Group layout/control frames are control-plane
        // too (contracts 5.4).
        let send_when_emulation_inactive = sendable_without_emulation(&event);
        // Clipboard and display-topology frames are variable-length and can't
        // ride the fixed-size codec; route them through dedicated helpers. For
        // all other events the existing 21-byte path is faster.
        let bytes_owned: Option<Vec<u8>> = match &event {
            ProtoEvent::FilePreview { .. } => match roamkey_proto::encode_drag_preview(&event) {
                Ok(v) => Some(v),
                Err(e) => {
                    log::warn!("failed to encode file drag preview: {e}");
                    return Ok(());
                }
            },
            ProtoEvent::Clipboard { .. } => match encode_clipboard_event(&event) {
                Ok(v) => Some(v),
                Err(e) => {
                    log::warn!("dropping oversize clipboard event for client {handle}: {e}");
                    return Ok(());
                }
            },
            ProtoEvent::DisplayLayout { .. } => match encode_display_layout_event(&event) {
                Ok(v) => Some(v),
                Err(e) => {
                    log::warn!("dropping invalid display layout for client {handle}: {e}");
                    return Ok(());
                }
            },
            ProtoEvent::GroupLayout(_) => match roamkey_proto::encode_group_layout(&event) {
                Ok(v) => Some(v),
                Err(e) => {
                    log::warn!("dropping invalid group layout for client {handle}: {e}");
                    return Ok(());
                }
            },
            ProtoEvent::InputFrame(_) => match roamkey_proto::encode_input_frame(&event) {
                Ok(v) => Some(v),
                Err(e) => {
                    log::warn!("failed to encode input for client {handle}: {e}");
                    return Ok(());
                }
            },
            ProtoEvent::UpdateOrder(_) | ProtoEvent::UpdateReport(_) => {
                match roamkey_proto::encode_update(&event) {
                    Ok(v) => Some(v),
                    Err(e) => {
                        log::warn!("dropping invalid update frame for client {handle}: {e}");
                        return Ok(());
                    }
                }
            }
            ProtoEvent::GroupControl(_) => match roamkey_proto::encode_group_control(&event) {
                Ok(v) => Some(v),
                Err(e) => {
                    log::warn!("dropping invalid group control for client {handle}: {e}");
                    return Ok(());
                }
            },
            _ => None,
        };
        let bytes_fixed: ([u8; MAX_EVENT_SIZE], usize) = if bytes_owned.is_some() {
            ([0u8; MAX_EVENT_SIZE], 0)
        } else {
            event.into()
        };
        let buf: &[u8] = if let Some(v) = bytes_owned.as_deref() {
            v
        } else {
            &bytes_fixed.0[..bytes_fixed.1]
        };
        if let Some(addr) = self.client_manager.active_addr(handle) {
            let slot = {
                let conns = self.conns.lock().await;
                conns.get(&addr).cloned()
            };
            if let Some(slot) = slot {
                if slot.handle != handle || !self.sessions.is_current(handle, slot.session) {
                    return Err(RoamKeyConnectionError::NotConnected);
                }
                if !self.client_manager.alive(handle) && !send_when_emulation_inactive {
                    return Err(RoamKeyConnectionError::TargetEmulationDisabled);
                }
                match slot.conn.send(buf).await {
                    Ok(_) => {}
                    Err(e) => {
                        log::warn!("client {handle} failed to send: {e}");
                        let removed = disconnect(
                            &self.client_manager,
                            handle,
                            addr,
                            slot.session,
                            &self.conns,
                            &self.sessions,
                            &self.ping_response,
                            &self.ping_sent_at,
                            &self.recv_tx,
                        )
                        .await;
                        // Wake the receive/keepalive tasks even if this slot
                        // was replaced between lookup and the failed send.
                        let _ = slot.conn.close().await;
                        if let Some(removed) = removed {
                            if !Arc::ptr_eq(&removed, &slot.conn) {
                                let _ = removed.close().await;
                            }
                        }
                        return Err(e.into());
                    }
                }
                if let Some(label) = event_label {
                    log::trace!("{label} >->->->->- {addr}");
                }
                return Ok(());
            }
        }

        // not connected: dial unless already trying
        self.start_dial(handle).await;
        Err(RoamKeyConnectionError::NotConnected)
    }

    /// Send only on the exact already-established DTLS session. Unlike
    /// [`Self::send`], this never starts a connection and never falls through
    /// to a replacement session. It is used for atomic handover retries,
    /// Ack-gated input, and release cleanup whose meaning belongs to one
    /// particular transport generation.
    pub(crate) async fn send_on_session(
        &self,
        event: ProtoEvent,
        handle: ClientHandle,
        session: ConnectionSession,
    ) -> Result<(), RoamKeyConnectionError> {
        let event_label = log::log_enabled!(log::Level::Trace).then(|| log_label(&event));
        let send_when_emulation_inactive = sendable_without_emulation(&event);
        let session_cleanup = is_session_cleanup_event(&event);
        let bytes_owned: Option<Vec<u8>> = match &event {
            ProtoEvent::FilePreview { .. } => match roamkey_proto::encode_drag_preview(&event) {
                Ok(v) => Some(v),
                Err(e) => {
                    log::warn!("failed to encode file drag preview: {e}");
                    return Ok(());
                }
            },
            ProtoEvent::Clipboard { .. } => match encode_clipboard_event(&event) {
                Ok(v) => Some(v),
                Err(e) => {
                    log::warn!("dropping oversize clipboard event for client {handle}: {e}");
                    return Ok(());
                }
            },
            ProtoEvent::DisplayLayout { .. } => match encode_display_layout_event(&event) {
                Ok(v) => Some(v),
                Err(e) => {
                    log::warn!("dropping invalid display layout for client {handle}: {e}");
                    return Ok(());
                }
            },
            ProtoEvent::GroupLayout(_) => match roamkey_proto::encode_group_layout(&event) {
                Ok(v) => Some(v),
                Err(e) => {
                    log::warn!("dropping invalid group layout for client {handle}: {e}");
                    return Ok(());
                }
            },
            ProtoEvent::InputFrame(_) => match roamkey_proto::encode_input_frame(&event) {
                Ok(v) => Some(v),
                Err(e) => {
                    log::warn!("failed to encode input for client {handle}: {e}");
                    return Ok(());
                }
            },
            ProtoEvent::UpdateOrder(_) | ProtoEvent::UpdateReport(_) => {
                match roamkey_proto::encode_update(&event) {
                    Ok(v) => Some(v),
                    Err(e) => {
                        log::warn!("dropping invalid update frame for client {handle}: {e}");
                        return Ok(());
                    }
                }
            }
            ProtoEvent::GroupControl(_) => match roamkey_proto::encode_group_control(&event) {
                Ok(v) => Some(v),
                Err(e) => {
                    log::warn!("dropping invalid group control for client {handle}: {e}");
                    return Ok(());
                }
            },
            _ => None,
        };
        let bytes_fixed: ([u8; MAX_EVENT_SIZE], usize) = if bytes_owned.is_some() {
            ([0u8; MAX_EVENT_SIZE], 0)
        } else {
            event.into()
        };
        let buf: &[u8] = if let Some(v) = bytes_owned.as_deref() {
            v
        } else {
            &bytes_fixed.0[..bytes_fixed.1]
        };

        // Resolve the already-pinned transport directly. Client deletion and
        // hostname/port reconfiguration can clear or mutate active_addr before
        // Capture processes its asynchronous Destroy and sends key-up/Leave.
        // Looking up the exact (handle, session) slot lets that cleanup finish
        // without ever falling through to a replacement generation.
        let (addr, slot) = {
            let conns = self.conns.lock().await;
            conns.iter().find_map(|(&addr, slot)| {
                (slot.handle == handle && slot.session == session).then(|| (addr, slot.clone()))
            })
        }
        .ok_or(RoamKeyConnectionError::NotConnected)?;
        if !self.sessions.is_current(handle, session) {
            return Err(RoamKeyConnectionError::NotConnected);
        }
        if self.client_manager.active_addr(handle) != Some(addr) && !session_cleanup {
            return Err(RoamKeyConnectionError::NotConnected);
        }
        if !self.client_manager.alive(handle) && !send_when_emulation_inactive && !session_cleanup {
            return Err(RoamKeyConnectionError::TargetEmulationDisabled);
        }
        if let Err(e) = slot.conn.send(buf).await {
            log::warn!("client {handle} session {session} failed to send: {e}");
            let removed = disconnect(
                &self.client_manager,
                handle,
                addr,
                session,
                &self.conns,
                &self.sessions,
                &self.ping_response,
                &self.ping_sent_at,
                &self.recv_tx,
            )
            .await;
            let _ = slot.conn.close().await;
            if let Some(removed) = removed {
                if !Arc::ptr_eq(&removed, &slot.conn) {
                    let _ = removed.close().await;
                }
            }
            return Err(e.into());
        }
        if let Some(label) = event_label {
            log::trace!("{label} >->->->->- {addr} session {session}");
        }
        Ok(())
    }

    /// Tear down any live connection for `handle` and clear its retry
    /// gate so the next send re-dials from scratch. Called when the
    /// user changes the locked address: the path we're on may be the
    /// wrong interface now, so we drop it and let `connect_to_handle`
    /// re-evaluate (honoring the new lock) on the next event. Closing
    /// the connection after the shared disconnect teardown has notified
    /// capture, so the local pointer is released immediately rather than
    /// waiting for `receive_loop` to observe the close.
    pub(crate) async fn reset_handle(&self, handle: ClientHandle) {
        let session = self.sessions.current(handle);
        if let Some(session) = session {
            if let Some(addr) = self.client_manager.active_addr(handle) {
                let conn = disconnect(
                    &self.client_manager,
                    handle,
                    addr,
                    session,
                    &self.conns,
                    &self.sessions,
                    &self.ping_response,
                    &self.ping_sent_at,
                    &self.recv_tx,
                )
                .await;
                if let Some(conn) = conn {
                    let _ = conn.close().await;
                }
            } else {
                // No established address means this is an in-flight dial.
                // Invalidating its prospective session prevents it from
                // installing after config deletion/handle reuse.
                self.sessions.remove_if_current(handle, session);
            }
            remove_connecting_if_current(&self.connecting, handle, session).await;
        }
        self.retry_state.borrow_mut().remove(&handle);
        self.urgent.borrow_mut().remove(&handle);
    }

    /// Decide whether to spawn another `connect_to_handle` for `handle`.
    /// Returns true (and refreshes the recorded signature) when:
    ///   - we have no prior attempt for this handle, or
    ///   - the candidate-set signature has changed since the last
    ///     attempt (new IP from DNS, or new mDNS primary), or
    ///   - the recorded backoff has elapsed.
    ///
    /// Otherwise returns false; the caller treats this as "still in
    /// cooldown, keep returning NotConnected silently."
    fn should_attempt(&self, handle: ClientHandle) -> bool {
        let ips = self.client_manager.get_ips(handle).unwrap_or_default();
        let port = self.client_manager.get_port(handle).unwrap_or(DEFAULT_PORT);
        let primary = self.client_manager.get_hostname(handle).and_then(|h| {
            let key = normalize_mdns_name(&h);
            self.primary_hints.borrow().get(&key).copied()
        });
        let sig = signature_of(&ips, port, primary);
        let mut state = self.retry_state.borrow_mut();
        match state.get_mut(&handle) {
            None => true,
            Some(s) if s.signature != sig => {
                s.signature = sig;
                s.next_attempt_at = Instant::now();
                s.backoff = INITIAL_RETRY_BACKOFF;
                true
            }
            Some(s) => Instant::now() >= s.next_attempt_at,
        }
    }
}

struct UrgentDial {
    until: Instant,
    /// The peer has answered the handshake that is going on now.
    answered: Arc<AtomicBool>,
}

type UrgentDials = Rc<RefCell<HashMap<ClientHandle, UrgentDial>>>;

fn is_urgent(urgent: &UrgentDials, handle: ClientHandle) -> bool {
    urgent
        .borrow()
        .get(&handle)
        .is_some_and(|dial| Instant::now() < dial.until)
}

async fn remove_connecting_if_current(
    connecting: &Mutex<HashMap<ClientHandle, ConnectionSession>>,
    handle: ClientHandle,
    session: ConnectionSession,
) {
    let mut connecting = connecting.lock().await;
    if connecting.get(&handle) == Some(&session) {
        connecting.remove(&handle);
    }
}

async fn finish_failed_dial(
    connecting: &Mutex<HashMap<ClientHandle, ConnectionSession>>,
    sessions: &SessionTracker,
    handle: ClientHandle,
    session: ConnectionSession,
) {
    sessions.remove_if_current(handle, session);
    remove_connecting_if_current(connecting, handle, session).await;
}

#[allow(clippy::too_many_arguments)]
async fn connect_to_handle(
    client_manager: ClientManager,
    cert: Certificate,
    handle: ClientHandle,
    session: ConnectionSession,
    conns: Rc<Mutex<HashMap<SocketAddr, ConnectionSlot>>>,
    sessions: SessionTracker,
    connecting: Rc<Mutex<HashMap<ClientHandle, ConnectionSession>>>,
    tx: Sender<RoamKeyConnectionEvent>,
    ping_response: Rc<RefCell<HashSet<(SocketAddr, ConnectionSession)>>>,
    ping_sent_at: Rc<RefCell<HashMap<(SocketAddr, ConnectionSession), Instant>>>,
    primary_hints: PrimaryCache,
    retry_state: Rc<RefCell<HashMap<ClientHandle, RetryState>>>,
    mismatches: MismatchQueue,
    urgent_dials: UrgentDials,
) -> Result<(), RoamKeyConnectionError> {
    let urgent = is_urgent(&urgent_dials, handle);
    log::info!("client {handle} connecting ...");
    // sending did not work, figure out active conn.
    if let Some(ips_set) = client_manager.get_ips(handle) {
        let port = client_manager.get_port(handle).unwrap_or(DEFAULT_PORT);
        let addrs = ips_set
            .iter()
            .copied()
            .map(|a| SocketAddr::new(a, port))
            .collect::<Vec<_>>();
        // mDNS-advertised primary IP for this peer, if known. Used
        // by `connect_any` as a head-start address: the dialer races
        // it alone for ~200ms before joining the rest of the list,
        // so a healthy primary almost always wins regardless of
        // raw RTT ordering.
        let primary_ip = client_manager.get_hostname(handle).and_then(|h| {
            let key = normalize_mdns_name(&h);
            primary_hints.borrow().get(&key).copied()
        });
        let primary_preferred = primary_ip.map(|ip| SocketAddr::new(ip, port));
        // Resolve the connection policy for this peer:
        //  * a per-network lock (already resolved against the current
        //    LAN in `active_lock`) pins the dial set to one address, so
        //    a dual-homed peer stops flapping between interfaces. Sticky
        //    — an unreachable locked address fails rather than silently
        //    falling back to another interface.
        //  * otherwise the base mode decides: `Auto` races every
        //    candidate biased to the mDNS primary; `Fastest` biases the
        //    head-start toward the lowest-latency reachable candidate
        //    (falling back to the mDNS primary before any probe lands).
        let (addrs, preferred) = match client_manager.get_active_lock(handle) {
            Some(ip) => {
                let sa = SocketAddr::new(ip, port);
                (vec![sa], Some(sa))
            }
            None => match client_manager.get_mode(handle) {
                ConnectionMode::Auto => (addrs, primary_preferred),
                ConnectionMode::Fastest => {
                    let fastest = client_manager
                        .lowest_latency_addr(handle)
                        .map(|ip| SocketAddr::new(ip, port));
                    (addrs, fastest.or(primary_preferred))
                }
            },
        };
        log::info!("client ({handle}) connecting ... (ips: {addrs:?}, preferred: {preferred:?})");
        if addrs.is_empty() && preferred.is_none() {
            // Nothing to dial. Bump backoff and bail without spawning
            // DTLS work or spamming logs on every subsequent mouse
            // event — `should_attempt` will keep gating until either
            // the backoff elapses or new info arrives.
            if !urgent {
                record_retry_failure(&retry_state, handle, &ips_set, port, primary_ip);
            }
            finish_failed_dial(&connecting, &sessions, handle, session).await;
            return Err(RoamKeyConnectionError::NotConnected);
        }
        let pace = if urgent { URGENT_DIAL } else { NORMAL_DIAL };
        let answered = Arc::new(AtomicBool::new(false));
        if let Some(dial) = urgent_dials.borrow_mut().get_mut(&handle) {
            dial.answered = answered.clone();
        }
        let res = connect_any(&addrs, preferred, cert, pace, &answered).await;
        // From now on there is a session, or the attempt failed.
        answered.store(false, Ordering::Relaxed);
        let (conn, addr) = match res {
            Ok(c) => c,
            Err(e) => {
                if !urgent {
                    record_retry_failure(&retry_state, handle, &ips_set, port, primary_ip);
                }
                finish_failed_dial(&connecting, &sessions, handle, session).await;
                return Err(e);
            }
        };
        // The certificate the peer presented. Read before the session is
        // registered: a peer that does not match the recorded fingerprint
        // must never become the active address.
        let presented = match conn.as_any().downcast_ref::<DTLSConn>() {
            Some(dtls_conn) => dtls_conn
                .connection_state()
                .await
                .peer_certificates
                .first()
                .map(|c| crate::crypto::generate_fingerprint(c)),
            None => None,
        };
        let expected = client_manager
            .get_state(handle)
            .and_then(|(c, _)| c.fingerprint);
        if check_peer_fingerprint(expected.as_deref(), presented.as_deref())
            == FingerprintCheck::Mismatch
        {
            let _ = conn.close().await;
            log::warn!(
                "client {handle} @ {addr}: peer presented certificate fingerprint {} instead of {} — closing connection",
                presented.as_deref().unwrap_or("(none)"),
                expected.as_deref().unwrap_or("(none)"),
            );
            client_manager.set_peer_fingerprint(handle, None);
            // Another computer answers there: no use in hurrying.
            urgent_dials.borrow_mut().remove(&handle);
            record_retry_failure(&retry_state, handle, &ips_set, port, primary_ip);
            let current = sessions.is_current(handle, session);
            finish_failed_dial(&connecting, &sessions, handle, session).await;
            // A dial already superseded by a reset is not reported.
            if current {
                mismatches.push(handle);
            }
            return Err(RoamKeyConnectionError::FingerprintMismatch);
        }
        let mut conns_guard = conns.lock().await;
        if !sessions.is_current(handle, session) || client_manager.get_state(handle).is_none() {
            drop(conns_guard);
            finish_failed_dial(&connecting, &sessions, handle, session).await;
            let _ = conn.close().await;
            log::debug!(
                "discarding completed dial for reset/replaced client {handle} session {session}"
            );
            return Err(RoamKeyConnectionError::NotConnected);
        }
        log::info!("client ({handle}) connected @ {addr}");
        // Remember the peer's certificate so the TLS file channel can pin it.
        client_manager.set_peer_fingerprint(handle, presented);
        // `alive` belongs to the authenticated protocol session, not merely
        // this client handle. A reconnect can otherwise inherit `true` from
        // the previous connection and send input before the new peer has
        // completed Hello/Pong validation.
        client_manager.set_alive(handle, false);
        client_manager.set_active_addr(handle, Some(addr));
        // Known again only once this session's Hello arrives.
        client_manager.set_file_transfer_supported(handle, None);
        let replaced = conns_guard.insert(
            addr,
            ConnectionSlot {
                handle,
                session,
                conn: conn.clone(),
            },
        );
        drop(conns_guard);
        if let Some(replaced) = replaced {
            ping_response.borrow_mut().remove(&(addr, replaced.session));
            ping_sent_at.borrow_mut().remove(&(addr, replaced.session));
            log::info!(
                "replacing prior outbound DTLS session {} for {addr}",
                replaced.session
            );
            let _ = replaced.conn.close().await;
            if replaced.handle != handle
                && sessions.is_current(replaced.handle, replaced.session)
                && client_manager.active_addr(replaced.handle) == Some(addr)
            {
                client_manager.set_alive(replaced.handle, false);
                client_manager.set_active_addr(replaced.handle, None);
                client_manager.set_peer_commit(replaced.handle, None);
                client_manager.set_file_transfer_supported(replaced.handle, None);
                sessions.remove_if_current(replaced.handle, replaced.session);
                let _ = tx.send(RoamKeyConnectionEvent::Disconnected {
                    handle: replaced.handle,
                    session: replaced.session,
                });
            }
        }
        remove_connecting_if_current(&connecting, handle, session).await;
        retry_state.borrow_mut().remove(&handle);

        // Protocol handshake. roamkey refuses any peer that does not
        // present a valid `Hello` (carrying `PROTOCOL_MAGIC`) shortly
        // after the DTLS connection authenticates — a deliberate hard
        // cut-over so roamkey never silently half-interoperates with
        // lan-mouse. `receive_loop` flips `hello_ok` once the peer's
        // echoed Hello validates; `hello_handshake` retransmits until
        // then and tears the connection down if the window elapses.
        let hello_ok = Rc::new(Cell::new(false));
        spawn_local(hello_handshake(addr, conn.clone(), hello_ok.clone()));

        // poll connection for active
        spawn_local(ping_pong(
            client_manager.clone(),
            handle,
            addr,
            session,
            conn.clone(),
            conns.clone(),
            sessions.clone(),
            tx.clone(),
            ping_response.clone(),
            ping_sent_at.clone(),
        ));

        // receiver
        spawn_local(receive_loop(
            client_manager,
            handle,
            addr,
            session,
            conn,
            conns,
            sessions,
            tx,
            ping_response.clone(),
            ping_sent_at,
            hello_ok,
        ));
        return Ok(());
    }
    finish_failed_dial(&connecting, &sessions, handle, session).await;
    Err(RoamKeyConnectionError::NotConnected)
}

/// Number of times the connect side retransmits its `Hello` while
/// waiting for the peer to echo a valid one back, and the gap
/// between attempts. Their product is the effective handshake
/// deadline: if `hello_ok` is still unset after the final attempt
/// the peer never spoke a valid roamkey handshake and the
/// connection is closed.
const HELLO_MAX_ATTEMPTS: u32 = 8;
const HELLO_RETRY_INTERVAL: Duration = Duration::from_millis(750);

/// Drive the protocol handshake on a freshly-connected outbound DTLS
/// link. Retransmits our [`ProtoEvent::hello`] until `receive_loop`
/// flips `hello_ok` (the peer echoed a `PROTOCOL_MAGIC`-stamped
/// Hello) or the attempt budget runs out. A peer that never returns
/// a valid Hello — a stock lan-mouse, or anything that is not
/// roamkey — has its connection refused here. This is the
/// connect-side half of the deliberate hard cut-over from lan-mouse.
async fn hello_handshake(
    addr: SocketAddr,
    conn: Arc<dyn Conn + Send + Sync>,
    hello_ok: Rc<Cell<bool>>,
) {
    let (buf, len): ([u8; MAX_EVENT_SIZE], usize) = ProtoEvent::hello(local_commit()).into();
    for _ in 0..HELLO_MAX_ATTEMPTS {
        if hello_ok.get() {
            return;
        }
        if let Err(e) = conn.send(&buf[..len]).await {
            log::debug!("hello send to {addr} failed: {e}");
        }
        tokio::time::sleep(HELLO_RETRY_INTERVAL).await;
    }
    if !hello_ok.get() {
        log::warn!(
            "refusing {addr}: peer did not complete the roamkey handshake \
             (no valid Hello) — closing connection"
        );
        let _ = conn.close().await;
    }
}

#[allow(clippy::too_many_arguments)]
async fn ping_pong(
    client_manager: ClientManager,
    handle: ClientHandle,
    addr: SocketAddr,
    session: ConnectionSession,
    conn: ArcConn,
    conns: Rc<Mutex<HashMap<SocketAddr, ConnectionSlot>>>,
    sessions: SessionTracker,
    tx: Sender<RoamKeyConnectionEvent>,
    ping_response: Rc<RefCell<HashSet<(SocketAddr, ConnectionSession)>>>,
    ping_sent_at: Rc<RefCell<HashMap<(SocketAddr, ConnectionSession), Instant>>>,
) {
    loop {
        if client_manager.get_state(handle).is_none()
            || !connection_is_current(&conns, &sessions, handle, addr, session).await
        {
            disconnect(
                &client_manager,
                handle,
                addr,
                session,
                &conns,
                &sessions,
                &ping_response,
                &ping_sent_at,
                &tx,
            )
            .await;
            let _ = conn.close().await;
            return;
        }
        let (buf, len) = ProtoEvent::Ping.into();
        let round = Instant::now();

        // send 4 pings, at least one must be answered
        for _ in 0..4 {
            if client_manager.get_state(handle).is_none()
                || !connection_is_current(&conns, &sessions, handle, addr, session).await
            {
                disconnect(
                    &client_manager,
                    handle,
                    addr,
                    session,
                    &conns,
                    &sessions,
                    &ping_response,
                    &ping_sent_at,
                    &tx,
                )
                .await;
                let _ = conn.close().await;
                return;
            }
            // Stamp the send time so `receive_loop` can derive the live
            // RTT from the matching Pong. On a LAN the Pong returns well
            // within the 500 ms inter-ping gap, so the most-recent stamp
            // is the one being answered.
            ping_sent_at
                .borrow_mut()
                .insert((addr, session), Instant::now());
            if let Err(e) = conn.send(&buf[..len]).await {
                log::warn!("{addr}: send error `{e}`, closing connection");
                disconnect(
                    &client_manager,
                    handle,
                    addr,
                    session,
                    &conns,
                    &sessions,
                    &ping_response,
                    &ping_sent_at,
                    &tx,
                )
                .await;
                let _ = conn.close().await;
                return;
            }
            log::trace!("PING >->->->->- {addr}");

            tokio::time::sleep(Duration::from_millis(500)).await;
        }

        // On a lossy link all four may get lost while the acknowledgements of
        // input keep arriving: anything received shows that the peer is there.
        let answered = ping_response.borrow_mut().remove(&(addr, session));
        if !answered && !sessions.heard_since(handle, session, round) {
            log::warn!("{addr} did not respond, closing connection");
            disconnect(
                &client_manager,
                handle,
                addr,
                session,
                &conns,
                &sessions,
                &ping_response,
                &ping_sent_at,
                &tx,
            )
            .await;
            let _ = conn.close().await;
            return;
        }
    }
}

#[allow(clippy::too_many_arguments)]
async fn receive_loop(
    client_manager: ClientManager,
    handle: ClientHandle,
    addr: SocketAddr,
    session: ConnectionSession,
    conn: ArcConn,
    conns: Rc<Mutex<HashMap<SocketAddr, ConnectionSlot>>>,
    sessions: SessionTracker,
    tx: Sender<RoamKeyConnectionEvent>,
    ping_response: Rc<RefCell<HashSet<(SocketAddr, ConnectionSession)>>>,
    ping_sent_at: Rc<RefCell<HashMap<(SocketAddr, ConnectionSession), Instant>>>,
    hello_ok: Rc<Cell<bool>>,
) {
    // Buffer sized for the largest legal variable-length frame so a single
    // DTLS recv never gets truncated. Fixed events use only the first
    // MAX_EVENT_SIZE bytes; topology remains below the clipboard cap.
    let mut buf = [0u8; MAX_CLIPBOARD_SIZE];
    while let Ok(n) = conn.recv(&mut buf).await {
        if n == 0 {
            continue;
        }
        let datagram = &buf[..n];
        let event = match decode_proto_datagram(datagram) {
            Some(event) => event,
            // Skip undecodable datagrams without dropping the
            // connection. Each DTLS recv is one framed message, so
            // skipping is safe and keeps us forward-compatible with
            // peers that send event types we don't yet know about.
            None => {
                log::debug!("ignoring undecodable {n}-byte event from {addr}");
                continue;
            }
        };
        log::trace!("{addr} <==<==<== {}", log_label(&event));
        if client_manager.get_state(handle).is_none()
            || !connection_is_current(&conns, &sessions, handle, addr, session).await
        {
            log::debug!("ending replaced outbound DTLS receive session {session} for {addr}");
            break;
        }
        sessions.note_heard(handle, session);
        if !handshake_allows_event(hello_ok.get(), &event) {
            log::debug!(
                "ignoring pre-Hello event from {addr}: {}",
                log_label(&event)
            );
            continue;
        }
        match event {
            ProtoEvent::Pong(b) => {
                client_manager.set_active_addr(handle, Some(addr));
                client_manager.set_alive(handle, b);
                ping_response.borrow_mut().insert((addr, session));
                // Live RTT of the active connection over the real DTLS
                // path — accurate and firewall-proof (unlike the TCP
                // probe). Quantize to 100 µs to match the prober.
                if let Some(sent) = ping_sent_at.borrow_mut().remove(&(addr, session)) {
                    let us = sent.elapsed().as_micros().min(u32::MAX as u128) as u32;
                    client_manager.set_latency(handle, addr.ip(), Some(us - (us % 100)));
                }
            }
            ProtoEvent::Hello {
                magic,
                commit,
                capabilities,
            } => {
                if magic != PROTOCOL_MAGIC {
                    log::warn!(
                        "refusing {addr}: peer presented a foreign protocol \
                         handshake (not roamkey) — closing connection"
                    );
                    let _ = conn.close().await;
                    break;
                }
                hello_ok.set(true);
                record_peer_hello(&client_manager, handle, commit, capabilities);
                // Forward to capture.rs so Service can
                // broadcast — without this the GUI's
                // version-status indicator only updates when
                // the listen-side `PeerHello` happens to
                // match `get_client(addr)`, which fails when
                // Mac dials in before Linux's outbound dial
                // has populated `active_addr`.
                tx.send(RoamKeyConnectionEvent::Received {
                    handle,
                    addr,
                    session,
                    event: ProtoEvent::Hello {
                        magic,
                        commit,
                        capabilities,
                    },
                })
                .expect("channel closed");
            }
            event => tx
                .send(RoamKeyConnectionEvent::Received {
                    handle,
                    addr,
                    session,
                    event,
                })
                .expect("channel closed"),
        }
    }
    log::debug!("{addr}: receive loop ended");
    disconnect(
        &client_manager,
        handle,
        addr,
        session,
        &conns,
        &sessions,
        &ping_response,
        &ping_sent_at,
        &tx,
    )
    .await;
}

/// Classify the first byte of a DTLS datagram and dispatch through
/// a variable-length codec or the fixed-buffer `try_into` path. Returns
/// `None` on any decode failure (bad tag, truncated payload, oversize frame).
fn decode_proto_datagram(bytes: &[u8]) -> Option<ProtoEvent> {
    use roamkey_proto::EventType;
    let tag = *bytes.first()?;
    if EventType::try_from(tag).is_ok_and(EventType::is_clipboard) {
        return decode_clipboard_event(bytes).ok();
    }
    if tag == EventType::FilePreview as u8 {
        return roamkey_proto::decode_drag_preview(bytes).ok();
    }
    if tag == EventType::DisplayLayout as u8 {
        return decode_display_layout_event(bytes).ok();
    }
    // Group layout/control frames; unknown op, wrong version or truncation count as undecodable and the caller skips them.
    if tag == EventType::GroupLayout as u8 {
        return roamkey_proto::decode_group_layout(bytes).ok();
    }
    if tag == EventType::GroupControl as u8 {
        return roamkey_proto::decode_group_control(bytes).ok();
    }
    if tag == EventType::UpdateOrder as u8 || tag == EventType::UpdateReport as u8 {
        return roamkey_proto::decode_update(bytes).ok();
    }
    if tag == EventType::InputFrame as u8 {
        return roamkey_proto::decode_input_frame(bytes).ok();
    }
    decode_fixed_event(bytes).ok()
}

async fn connection_is_current(
    conns: &Mutex<HashMap<SocketAddr, ConnectionSlot>>,
    sessions: &SessionTracker,
    handle: ClientHandle,
    addr: SocketAddr,
    session: ConnectionSession,
) -> bool {
    sessions.is_current(handle, session)
        && conns
            .lock()
            .await
            .get(&addr)
            .is_some_and(|slot| slot.handle == handle && slot.session == session)
}

/// Record what an outgoing peer's Hello tells us: its build commit and
/// whether it takes part in file transfer (S03).
fn record_peer_hello(
    client_manager: &ClientManager,
    handle: ClientHandle,
    commit: [u8; 8],
    capabilities: u32,
) {
    client_manager.set_peer_commit(handle, Some(commit));
    client_manager.set_file_transfer_supported(
        handle,
        Some(crate::file_transfer::peer_supports_file_transfer(
            capabilities,
        )),
    );
}

#[allow(clippy::too_many_arguments)]
async fn disconnect(
    client_manager: &ClientManager,
    handle: ClientHandle,
    addr: SocketAddr,
    session: ConnectionSession,
    conns: &Mutex<HashMap<SocketAddr, ConnectionSlot>>,
    sessions: &SessionTracker,
    ping_response: &RefCell<HashSet<(SocketAddr, ConnectionSession)>>,
    ping_sent_at: &RefCell<HashMap<(SocketAddr, ConnectionSession), Instant>>,
    tx: &Sender<RoamKeyConnectionEvent>,
) -> Option<ArcConn> {
    log::warn!("client ({handle}) @ {addr} session {session} connection closed");
    clear_session_ping_state(ping_response, ping_sent_at, addr, session);
    let mut conns = conns.lock().await;
    let removed = match conns.get(&addr) {
        Some(slot) if slot.handle == handle && slot.session == session => {
            conns.remove(&addr).map(|slot| slot.conn)
        }
        Some(_) => {
            log::debug!(
                "ignoring stale disconnect for client ({handle}) @ {addr}: session {session} was replaced"
            );
            return None;
        }
        None => None,
    };
    let active: Vec<SocketAddr> = conns.keys().copied().collect();
    drop(conns);

    // A receive task from an older address can finish after a replacement
    // connection has already become active. Only the task that owned the
    // current address may clear client state or release capture.
    let manager_removed = client_manager.get_state(handle).is_none();
    if sessions.is_current(handle, session)
        && (manager_removed || client_manager.active_addr(handle) == Some(addr))
    {
        if !manager_removed {
            client_manager.set_alive(handle, false);
            client_manager.set_active_addr(handle, None);
            client_manager.set_peer_commit(handle, None);
            client_manager.set_file_transfer_supported(handle, None);
        }
        sessions.remove_if_current(handle, session);
        let _ = tx.send(RoamKeyConnectionEvent::Disconnected { handle, session });
    }
    log::info!("active connections: {active:?}");
    removed
}

fn clear_session_ping_state(
    ping_response: &RefCell<HashSet<(SocketAddr, ConnectionSession)>>,
    ping_sent_at: &RefCell<HashMap<(SocketAddr, ConnectionSession), Instant>>,
    addr: SocketAddr,
    session: ConnectionSession,
) {
    ping_response.borrow_mut().remove(&(addr, session));
    ping_sent_at.borrow_mut().remove(&(addr, session));
}

/// Sessions over a transport the test provides instead of DTLS.
#[cfg(test)]
impl RoamKeyConnection {
    pub(crate) async fn open_test_session(
        &self,
        handle: ClientHandle,
        addr: SocketAddr,
        conn: ArcConn,
    ) -> ConnectionSession {
        let session = self.sessions.allocate(handle);
        let slot = ConnectionSlot {
            handle,
            session,
            conn,
        };
        self.conns.lock().await.insert(addr, slot);
        self.client_manager.set_active_addr(handle, Some(addr));
        self.client_manager.set_alive(handle, true);
        session
    }

    pub(crate) async fn close_test_session(&self, handle: ClientHandle) {
        let addr = self.client_manager.active_addr(handle).expect("connected");
        let session = self.sessions.current(handle).expect("connected");
        disconnect(
            &self.client_manager,
            handle,
            addr,
            session,
            &self.conns,
            &self.sessions,
            &self.ping_response,
            &self.ping_sent_at,
            &self.recv_tx,
        )
        .await;
    }

    /// As if `event` had arrived on the current session of `handle`.
    pub(crate) fn receive_in_test(&self, handle: ClientHandle, event: ProtoEvent) {
        let addr = self.client_manager.active_addr(handle).expect("connected");
        let session = self.sessions.current(handle).expect("connected");
        self.sessions.note_heard(handle, session);
        let received = RoamKeyConnectionEvent::Received {
            handle,
            addr,
            session,
            event,
        };
        self.recv_tx.send(received).expect("channel");
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn clipboard_and_lock_state_bypass_the_emulation_gate_but_input_does_not() {
        use super::sendable_without_emulation;
        use input_event::{Event, PointerEvent};
        assert!(sendable_without_emulation(&ProtoEvent::Clipboard {
            from_fingerprint: "fp".into(),
            content: "text".into(),
        }));
        assert!(sendable_without_emulation(&ProtoEvent::HostInputState {
            state: roamkey_proto::HostInputState::Unlocked,
            generation: 1,
        }));
        // Anything that drives the cursor must still be refused, or a sender
        // could cross into a device that cannot inject input.
        assert!(!sendable_without_emulation(&ProtoEvent::Input(
            Event::Pointer(PointerEvent::Motion {
                time: 0,
                dx: 1.0,
                dy: 0.0
            })
        )));
        assert!(!sendable_without_emulation(&ProtoEvent::Enter(
            roamkey_proto::Position::Left
        )));
    }

    use super::*;
    use input_event::{Event, KeyboardEvent, PointerEvent, display::DisplayLayout};

    fn connection_map() -> Mutex<HashMap<SocketAddr, ConnectionSlot>> {
        Mutex::new(HashMap::new())
    }

    async fn test_conn() -> ArcConn {
        Arc::new(UdpSocket::bind("127.0.0.1:0").await.expect("test socket"))
    }

    async fn connected_test_conn() -> (ArcConn, UdpSocket, SocketAddr) {
        let receiver = UdpSocket::bind("127.0.0.1:0")
            .await
            .expect("receiver socket");
        let addr = receiver.local_addr().expect("receiver address");
        let sender = UdpSocket::bind("127.0.0.1:0").await.expect("sender socket");
        sender.connect(addr).await.expect("connect sender");
        (Arc::new(sender), receiver, addr)
    }

    fn sample_group_layout() -> ProtoEvent {
        ProtoEvent::GroupLayout(roamkey_proto::GroupLayoutPart {
            epoch: 3,
            seq: 7,
            part: 0,
            parts: 1,
            host_fp: [0xAB; 32],
            entries: vec![roamkey_proto::GroupLayoutEntry {
                fp: [0xCD; 32],
                x: -1,
                y: 0,
                os: roamkey_proto::GroupOs::Macos,
                name: "sample-a".into(),
            }],
        })
    }

    fn sample_group_control() -> ProtoEvent {
        ProtoEvent::GroupControl(roamkey_proto::GroupControl {
            id: 42,
            op: roamkey_proto::GroupOp::Dismiss { round: 5 },
        })
    }

    #[test]
    fn connect_group_frames_decode_through_variable_codecs() {
        let layout = sample_group_layout();
        let bytes = roamkey_proto::encode_group_layout(&layout).expect("encode layout");
        assert_eq!(
            format!("{:?}", decode_proto_datagram(&bytes)),
            format!("{:?}", Some(layout))
        );

        let control = sample_group_control();
        let bytes = roamkey_proto::encode_group_control(&control).expect("encode control");
        assert_eq!(
            format!("{:?}", decode_proto_datagram(&bytes)),
            format!("{:?}", Some(control))
        );
    }

    #[test]
    fn connect_unknown_group_op_is_skipped_without_error() {
        let mut bytes =
            roamkey_proto::encode_group_control(&sample_group_control()).expect("encode control");
        // Byte 3 is the op; 200 is not a known op, so it is skipped as undecodable instead of panicking.
        bytes[2] = 200;
        assert!(decode_proto_datagram(&bytes).is_none());
        // A truncated frame is likewise just skipped.
        let layout = roamkey_proto::encode_group_layout(&sample_group_layout()).expect("encode");
        assert!(decode_proto_datagram(&layout[..layout.len() - 1]).is_none());
    }

    #[test]
    fn group_frames_bypass_the_emulation_gate() {
        // Group frames stay sendable when the peer disabled emulation (its Pong reports it unavailable).
        assert!(sendable_without_emulation(&sample_group_layout()));
        assert!(sendable_without_emulation(&sample_group_control()));
    }

    #[test]
    fn variable_topology_datagram_routes_through_display_codec() {
        let layout = DisplayLayout::new([(-1024, 0, 1024, 600), (0, 0, 3072, 1728)]);
        let bytes = encode_display_layout_event(&ProtoEvent::display_layout(layout.clone()))
            .expect("encode topology");
        assert!(matches!(
            decode_proto_datagram(&bytes),
            Some(ProtoEvent::DisplayLayout { layout: decoded, .. }) if decoded == layout
        ));

        let mut malformed = bytes;
        malformed[1] = roamkey_proto::DISPLAY_LAYOUT_VERSION.wrapping_add(1);
        assert!(decode_proto_datagram(&malformed).is_none());
    }

    #[test]
    fn handshake_rejects_all_non_hello_events_until_validated() {
        let input = ProtoEvent::Input(Event::Pointer(PointerEvent::Motion {
            time: 1,
            dx: 2.0,
            dy: 3.0,
        }));
        for event in [ProtoEvent::Ack(0), ProtoEvent::Pong(true), input] {
            assert!(!handshake_allows_event(false, &event));
            assert!(handshake_allows_event(true, &event));
        }
        assert!(handshake_allows_event(
            false,
            &ProtoEvent::hello(*b"deadbeef")
        ));
    }

    #[tokio::test]
    async fn active_disconnect_notifies_capture_even_if_map_was_already_drained() {
        let client_manager = ClientManager::default();
        let handle = client_manager.add_client();
        let addr: SocketAddr = "127.0.0.1:4242".parse().expect("test address");
        client_manager.set_active_addr(handle, Some(addr));
        client_manager.set_alive(handle, true);
        record_peer_hello(
            &client_manager,
            handle,
            *b"deadbeef",
            roamkey_proto::CAP_FILE_DRAG_V1,
        );
        let conns = connection_map();
        let sessions = SessionTracker::default();
        let session = sessions.allocate(handle);
        let ping_response = RefCell::new(HashSet::from([(addr, session)]));
        let ping_sent_at = RefCell::new(HashMap::from([((addr, session), Instant::now())]));
        let (tx, mut rx) = channel();

        let removed = disconnect(
            &client_manager,
            handle,
            addr,
            session,
            &conns,
            &sessions,
            &ping_response,
            &ping_sent_at,
            &tx,
        )
        .await;

        assert!(removed.is_none());
        assert!(matches!(
            rx.recv().await,
            Some(RoamKeyConnectionEvent::Disconnected { handle: disconnected, session: disconnected_session })
                if disconnected == handle && disconnected_session == session
        ));
        assert_eq!(client_manager.active_addr(handle), None);
        assert!(!client_manager.alive(handle));
        assert_eq!(sessions.current(handle), None);
        assert!(ping_response.borrow().is_empty());
        assert!(ping_sent_at.borrow().is_empty());
        assert_eq!(
            client_manager
                .get_state(handle)
                .expect("client state")
                .1
                .peer_commit,
            None
        );
        assert_eq!(
            client_manager
                .get_state(handle)
                .expect("client state")
                .1
                .file_transfer_supported,
            None,
            "file transfer support is unknown again after disconnect"
        );
    }

    #[test]
    fn hello_records_whether_the_peer_supports_file_transfer() {
        let client_manager = ClientManager::default();
        let handle = client_manager.add_client();
        let supported =
            |cm: &ClientManager| cm.get_state(handle).unwrap().1.file_transfer_supported;
        assert_eq!(supported(&client_manager), None);
        record_peer_hello(&client_manager, handle, *b"deadbeef", 0);
        assert_eq!(supported(&client_manager), Some(false));
        record_peer_hello(
            &client_manager,
            handle,
            *b"deadbeef",
            roamkey_proto::CAP_TRANSACTIONAL_HANDOVER | roamkey_proto::CAP_FILE_DRAG_V1,
        );
        assert_eq!(supported(&client_manager), Some(true));
        assert_eq!(
            client_manager.get_state(handle).unwrap().1.peer_commit,
            Some(*b"deadbeef")
        );
    }

    #[cfg(any(target_os = "macos", windows))]
    #[test]
    fn drag_permissions_follow_the_file_gates() {
        let cert = webrtc_dtls::crypto::Certificate::generate_self_signed([
            "roamkey-drag-gate-test".to_owned(),
        ])
        .expect("test certificate");
        let client_manager = ClientManager::default();
        let handle = client_manager.add_client();
        let conn = RoamKeyConnection::new(cert, client_manager.clone(), Default::default());
        // Clipboard on, files off: no drag either way.
        client_manager.set_clipboard_send(handle, true);
        client_manager.set_clipboard_receive(handle, true);
        assert!(!conn.may_send_drag(handle));
        assert!(!conn.may_receive_drag(handle));
        // Files on, clipboard off: drags follow the file gates per direction.
        client_manager.set_clipboard_send(handle, false);
        client_manager.set_clipboard_receive(handle, false);
        client_manager.set_file_send(handle, true);
        assert!(conn.may_send_drag(handle));
        assert!(!conn.may_receive_drag(handle));
        client_manager.set_file_receive(handle, true);
        assert!(conn.may_receive_drag(handle));
    }

    #[tokio::test]
    async fn matching_connection_identity_removes_and_notifies() {
        let client_manager = ClientManager::default();
        let handle = client_manager.add_client();
        let addr: SocketAddr = "127.0.0.1:4242".parse().expect("test address");
        let current = test_conn().await;
        let conns = connection_map();
        let sessions = SessionTracker::default();
        let session = sessions.allocate(handle);
        let ping_response = RefCell::new(HashSet::from([(addr, session)]));
        let ping_sent_at = RefCell::new(HashMap::from([((addr, session), Instant::now())]));
        conns.lock().await.insert(
            addr,
            ConnectionSlot {
                handle,
                session,
                conn: current.clone(),
            },
        );
        client_manager.set_active_addr(handle, Some(addr));
        client_manager.set_alive(handle, true);
        let (tx, mut rx) = channel();

        let removed = disconnect(
            &client_manager,
            handle,
            addr,
            session,
            &conns,
            &sessions,
            &ping_response,
            &ping_sent_at,
            &tx,
        )
        .await;

        assert!(removed.is_some_and(|conn| Arc::ptr_eq(&conn, &current)));
        assert!(matches!(
            rx.recv().await,
            Some(RoamKeyConnectionEvent::Disconnected { handle: disconnected, session: disconnected_session })
                if disconnected == handle && disconnected_session == session
        ));
        assert_eq!(client_manager.active_addr(handle), None);
        assert!(!client_manager.alive(handle));
        assert_eq!(sessions.current(handle), None);
        assert!(ping_response.borrow().is_empty());
        assert!(ping_sent_at.borrow().is_empty());
        assert!(conns.lock().await.get(&addr).is_none());
    }

    #[tokio::test]
    async fn stale_disconnect_does_not_clear_replacement_connection() {
        let client_manager = ClientManager::default();
        let handle = client_manager.add_client();
        let old_addr: SocketAddr = "127.0.0.1:4242".parse().expect("test address");
        let new_addr: SocketAddr = "127.0.0.2:4242".parse().expect("test address");
        let commit = *b"cafebabe";
        client_manager.set_active_addr(handle, Some(new_addr));
        client_manager.set_alive(handle, true);
        client_manager.set_peer_commit(handle, Some(commit));
        let conns = connection_map();
        let sessions = SessionTracker::default();
        let session = sessions.allocate(handle);
        let ping_response = RefCell::new(HashSet::from([(old_addr, session)]));
        let ping_sent_at = RefCell::new(HashMap::from([((old_addr, session), Instant::now())]));
        let (tx, _rx) = channel();

        let removed = disconnect(
            &client_manager,
            handle,
            old_addr,
            session,
            &conns,
            &sessions,
            &ping_response,
            &ping_sent_at,
            &tx,
        )
        .await;

        assert!(removed.is_none());
        assert_eq!(client_manager.active_addr(handle), Some(new_addr));
        assert!(client_manager.alive(handle));
        assert!(ping_response.borrow().is_empty());
        assert!(ping_sent_at.borrow().is_empty());
        assert_eq!(
            client_manager
                .get_state(handle)
                .expect("client state")
                .1
                .peer_commit,
            Some(commit)
        );
    }

    #[tokio::test]
    async fn stale_same_address_disconnect_preserves_replacement_connection() {
        let client_manager = ClientManager::default();
        let handle = client_manager.add_client();
        let addr: SocketAddr = "127.0.0.1:4242".parse().expect("test address");
        let replacement = test_conn().await;
        let conns = connection_map();
        let sessions = SessionTracker::default();
        let old_session = sessions.allocate(handle);
        let replacement_session = sessions.allocate(handle);
        let ping_response = RefCell::new(HashSet::from([
            (addr, old_session),
            (addr, replacement_session),
        ]));
        let ping_sent_at = RefCell::new(HashMap::from([
            ((addr, old_session), Instant::now()),
            ((addr, replacement_session), Instant::now()),
        ]));
        conns.lock().await.insert(
            addr,
            ConnectionSlot {
                handle,
                session: replacement_session,
                conn: replacement.clone(),
            },
        );
        client_manager.set_active_addr(handle, Some(addr));
        client_manager.set_alive(handle, true);
        let commit = *b"cafebabe";
        client_manager.set_peer_commit(handle, Some(commit));
        let (tx, _rx) = channel();

        let removed = disconnect(
            &client_manager,
            handle,
            addr,
            old_session,
            &conns,
            &sessions,
            &ping_response,
            &ping_sent_at,
            &tx,
        )
        .await;

        assert!(removed.is_none());
        assert_eq!(client_manager.active_addr(handle), Some(addr));
        assert!(client_manager.alive(handle));
        assert_eq!(
            ping_response.borrow().iter().copied().collect::<Vec<_>>(),
            vec![(addr, replacement_session)]
        );
        assert_eq!(ping_sent_at.borrow().len(), 1);
        assert!(
            ping_sent_at
                .borrow()
                .contains_key(&(addr, replacement_session))
        );
        assert_eq!(
            client_manager
                .get_state(handle)
                .expect("client state")
                .1
                .peer_commit,
            Some(commit)
        );
        let current = conns
            .lock()
            .await
            .get(&addr)
            .cloned()
            .expect("replacement remains");
        assert_eq!(current.session, replacement_session);
        assert!(Arc::ptr_eq(&current.conn, &replacement));
    }

    #[tokio::test]
    async fn queued_old_session_is_rejected_after_replacement() {
        let handle = 7;
        let addr: SocketAddr = "127.0.0.1:4242".parse().expect("test address");
        let sessions = SessionTracker::default();
        let old_session = sessions.allocate(handle);
        let current_session = sessions.allocate(handle);
        let conns = connection_map();
        let current_conn = test_conn().await;
        conns.lock().await.insert(
            addr,
            ConnectionSlot {
                handle,
                session: current_session,
                conn: current_conn,
            },
        );

        assert!(!sessions.is_current(handle, old_session));
        assert!(!connection_is_current(&conns, &sessions, handle, addr, old_session).await);
        assert!(connection_is_current(&conns, &sessions, handle, addr, current_session).await);
    }

    #[tokio::test]
    async fn deleted_client_terminal_disconnect_removes_slot_and_tracker() {
        let client_manager = ClientManager::default();
        let handle = client_manager.add_client();
        let addr: SocketAddr = "127.0.0.1:4242".parse().expect("test address");
        let current = test_conn().await;
        let conns = Rc::new(connection_map());
        let sessions = SessionTracker::default();
        let session = sessions.allocate(handle);
        conns.lock().await.insert(
            addr,
            ConnectionSlot {
                handle,
                session,
                conn: current.clone(),
            },
        );
        let ping_response = Rc::new(RefCell::new(HashSet::from([(addr, session)])));
        let ping_sent_at = Rc::new(RefCell::new(HashMap::from([(
            (addr, session),
            Instant::now(),
        )])));
        let (tx, mut rx) = channel();
        client_manager
            .remove_client(handle)
            .expect("remove configured client");

        ping_pong(
            client_manager,
            handle,
            addr,
            session,
            current,
            conns.clone(),
            sessions.clone(),
            tx,
            ping_response.clone(),
            ping_sent_at.clone(),
        )
        .await;

        assert!(conns.lock().await.is_empty());
        assert_eq!(sessions.current(handle), None);
        assert!(ping_response.borrow().is_empty());
        assert!(ping_sent_at.borrow().is_empty());
        assert!(matches!(
            rx.recv().await,
            Some(RoamKeyConnectionEvent::Disconnected {
                handle: disconnected,
                session: disconnected_session,
            }) if disconnected == handle && disconnected_session == session
        ));
    }

    #[tokio::test]
    async fn reset_handle_invalidates_inflight_dial_before_handle_reuse() {
        let client_manager = ClientManager::default();
        let handle = client_manager.add_client();
        let cert = Certificate::generate_self_signed(["roamkey-dial-reset-test".to_owned()])
            .expect("test certificate");
        let connection =
            RoamKeyConnection::new(cert, client_manager.clone(), PrimaryCache::default());
        let session = connection.sessions.allocate(handle);
        connection.connecting.lock().await.insert(handle, session);

        connection.reset_handle(handle).await;

        assert_eq!(connection.sessions.current(handle), None);
        assert!(!connection.connecting.lock().await.contains_key(&handle));
    }

    #[tokio::test]
    async fn old_dial_completion_cannot_clear_replacement_attempt_token() {
        let handle = 7;
        let connecting = Mutex::new(HashMap::new());
        let sessions = SessionTracker::default();
        let old_session = sessions.allocate(handle);
        let replacement_session = sessions.allocate(handle);
        connecting.lock().await.insert(handle, replacement_session);

        finish_failed_dial(&connecting, &sessions, handle, old_session).await;

        assert_eq!(sessions.current(handle), Some(replacement_session));
        assert_eq!(
            connecting.lock().await.get(&handle).copied(),
            Some(replacement_session)
        );
    }

    #[tokio::test]
    async fn session_pinned_send_never_falls_through_to_replacement() {
        let client_manager = ClientManager::default();
        let handle = client_manager.add_client();
        let addr: SocketAddr = "127.0.0.1:4242".parse().expect("test address");
        let cert = Certificate::generate_self_signed(["roamkey-session-send-test".to_owned()])
            .expect("test certificate");
        let connection =
            RoamKeyConnection::new(cert, client_manager.clone(), PrimaryCache::default());
        let old_session = connection.sessions.allocate(handle);
        let replacement_session = connection.sessions.allocate(handle);
        connection.conns.lock().await.insert(
            addr,
            ConnectionSlot {
                handle,
                session: replacement_session,
                conn: test_conn().await,
            },
        );
        client_manager.set_active_addr(handle, Some(addr));
        client_manager.set_alive(handle, true);

        assert!(matches!(
            connection
                .send_on_session(ProtoEvent::Ack(17), handle, old_session)
                .await,
            Err(RoamKeyConnectionError::NotConnected)
        ));
        assert_eq!(
            connection.current_session(handle),
            Some(replacement_session)
        );
    }

    #[tokio::test]
    async fn pinned_release_cleanup_survives_client_manager_removal() {
        let client_manager = ClientManager::default();
        let handle = client_manager.add_client();
        let cert = Certificate::generate_self_signed(["roamkey-release-cleanup-test".to_owned()])
            .expect("test certificate");
        let connection =
            RoamKeyConnection::new(cert, client_manager.clone(), PrimaryCache::default());
        let session = connection.sessions.allocate(handle);
        let (conn, receiver, addr) = connected_test_conn().await;
        connection.conns.lock().await.insert(
            addr,
            ConnectionSlot {
                handle,
                session,
                conn,
            },
        );
        client_manager.set_active_addr(handle, Some(addr));
        client_manager.set_alive(handle, true);
        client_manager
            .remove_client(handle)
            .expect("remove configured client before asynchronous capture cleanup");

        let cleanup = [
            ProtoEvent::Input(Event::Keyboard(KeyboardEvent::Key {
                time: 0,
                key: 30,
                state: 0,
            })),
            ProtoEvent::Input(Event::Keyboard(KeyboardEvent::Modifiers {
                depressed: 0,
                latched: 0,
                locked: 0,
                group: 0,
            })),
            ProtoEvent::Leave(0),
            ProtoEvent::HandoverInput {
                serial: 47,
                event: Event::Keyboard(KeyboardEvent::Key {
                    time: 0,
                    key: 30,
                    state: 0,
                }),
            },
            ProtoEvent::HandoverInput {
                serial: 47,
                event: Event::Keyboard(KeyboardEvent::Modifiers {
                    depressed: 0,
                    latched: 0,
                    locked: 0,
                    group: 0,
                }),
            },
            ProtoEvent::HandoverLeave {
                serial: 47,
                mode: roamkey_proto::LEAVE_HANDOVER,
            },
        ];
        for expected in cleanup {
            connection
                .send_on_session(expected.clone(), handle, session)
                .await
                .expect("exact-session cleanup remains deliverable");
            let mut bytes = [0u8; MAX_EVENT_SIZE];
            let n = tokio::time::timeout(Duration::from_secs(1), receiver.recv(&mut bytes))
                .await
                .expect("cleanup datagram timeout")
                .expect("receive cleanup datagram");
            let decoded = decode_fixed_event(&bytes[..n]).expect("decode cleanup datagram");
            assert_eq!(format!("{decoded}"), format!("{expected}"));
        }

        let stale_key_down = ProtoEvent::Input(Event::Keyboard(KeyboardEvent::Key {
            time: 1,
            key: 30,
            state: 1,
        }));
        assert!(matches!(
            connection
                .send_on_session(stale_key_down, handle, session)
                .await,
            Err(RoamKeyConnectionError::NotConnected)
        ));

        let stale_transactional_key_down = ProtoEvent::HandoverInput {
            serial: 47,
            event: Event::Keyboard(KeyboardEvent::Key {
                time: 1,
                key: 30,
                state: 1,
            }),
        };
        assert!(matches!(
            connection
                .send_on_session(stale_transactional_key_down, handle, session)
                .await,
            Err(RoamKeyConnectionError::NotConnected)
        ));
    }

    const FP_A: &str = "0a:1b:2c:3d:4e:5f:60:71:82:93:a4:b5:c6:d7:e8:f9:0a:1b:2c:3d:4e:5f:60:71:82:93:a4:b5:c6:d7:e8:f9";
    const FP_B: &str = "f0:e1:d2:c3:b4:a5:96:87:78:69:5a:4b:3c:2d:1e:0f:f0:e1:d2:c3:b4:a5:96:87:78:69:5a:4b:3c:2d:1e:0f";

    #[test]
    fn matching_fingerprint_passes() {
        assert_eq!(
            check_peer_fingerprint(Some(FP_A), Some(FP_A)),
            FingerprintCheck::Match
        );
        // Both sides are normalized before comparing.
        let upper = format!("  {}\n", FP_A.to_uppercase());
        assert_eq!(
            check_peer_fingerprint(Some(&upper), Some(FP_A)),
            FingerprintCheck::Match
        );
        assert_eq!(
            check_peer_fingerprint(Some(FP_A), Some(&upper)),
            FingerprintCheck::Match
        );
    }

    #[test]
    fn different_fingerprint_is_refused() {
        assert_eq!(
            check_peer_fingerprint(Some(FP_A), Some(FP_B)),
            FingerprintCheck::Mismatch
        );
        assert_eq!(
            check_peer_fingerprint(Some(FP_A), None),
            FingerprintCheck::Mismatch,
            "a peer without a certificate cannot match"
        );
        assert_eq!(
            check_peer_fingerprint(Some(FP_A), Some("garbage")),
            FingerprintCheck::Mismatch
        );
    }

    #[test]
    fn invalid_expected_fingerprint_counts_as_mismatch() {
        for bad in ["", "zz", "0a:1b", &FP_A.replace(':', "-")] {
            assert_eq!(
                check_peer_fingerprint(Some(bad), Some(FP_A)),
                FingerprintCheck::Mismatch,
                "expected {bad:?}"
            );
            assert_eq!(
                check_peer_fingerprint(Some(bad), Some(bad)),
                FingerprintCheck::Mismatch,
                "identical invalid values {bad:?}"
            );
        }
    }

    #[test]
    fn no_expected_fingerprint_is_not_checked() {
        assert_eq!(
            check_peer_fingerprint(None, Some(FP_B)),
            FingerprintCheck::NotPinned
        );
        assert_eq!(
            check_peer_fingerprint(None, None),
            FingerprintCheck::NotPinned
        );
    }

    #[test]
    fn retry_gate_reopens_when_the_port_changes() {
        let ips = HashSet::from([IpAddr::V4(std::net::Ipv4Addr::new(192, 0, 2, 1))]);
        assert_ne!(
            signature_of(&ips, 4252, None),
            signature_of(&ips, 4335, None)
        );
    }

    #[tokio::test(flavor = "current_thread")]
    async fn fingerprint_mismatches_are_shared_by_clones_and_reported_once() {
        let local = tokio::task::LocalSet::new();
        local
            .run_until(async {
                let cert = Certificate::generate_self_signed(["ignored".to_owned()]).unwrap();
                let conn =
                    RoamKeyConnection::new(cert, ClientManager::default(), PrimaryCache::default());
                let service_side = conn.sender_clone();
                assert!(service_side.mismatches.handles.borrow().is_empty());
                conn.mismatches.push(3);
                conn.mismatches.push(5);
                assert_eq!(service_side.fingerprint_mismatch().await, 3);
                assert_eq!(conn.fingerprint_mismatch().await, 5);
                assert!(conn.mismatches.handles.borrow().is_empty());
                assert!(service_side.mismatches.handles.borrow().is_empty());

                // A waiter is woken by a later refusal.
                let waiter = service_side.sender_clone();
                let wait =
                    tokio::task::spawn_local(async move { waiter.fingerprint_mismatch().await });
                tokio::task::yield_now().await;
                conn.mismatches.push(7);
                assert_eq!(wait.await.unwrap(), 7);
            })
            .await;
    }

    #[tokio::test(flavor = "current_thread")]
    async fn ensure_dialing_skips_inactive_and_unknown_clients() {
        let local = tokio::task::LocalSet::new();
        local
            .run_until(async {
                let cert = Certificate::generate_self_signed(["ignored".to_owned()]).unwrap();
                let client_manager = ClientManager::default();
                let inactive = client_manager.add_client();
                let conn =
                    RoamKeyConnection::new(cert, client_manager.clone(), PrimaryCache::default());
                conn.ensure_dialing(inactive).await;
                conn.ensure_dialing(999).await;
                assert!(conn.connecting.lock().await.is_empty());
                assert_eq!(conn.sessions.current(inactive), None);

                // An active client without any address starts a dial that
                // ends at once and arms the retry gate.
                client_manager.activate_client(inactive);
                conn.ensure_dialing(inactive).await;
                for _ in 0..10 {
                    tokio::task::yield_now().await;
                }
                assert!(conn.connecting.lock().await.is_empty());
                assert!(conn.retry_state.borrow().contains_key(&inactive));
                assert!(!conn.should_attempt(inactive), "backoff applies");
            })
            .await;
    }

    #[tokio::test(flavor = "current_thread")]
    async fn an_urgent_redial_ignores_the_backoff_and_leaves_it_alone() {
        let local = tokio::task::LocalSet::new();
        local
            .run_until(async {
                let cert = Certificate::generate_self_signed(["ignored".to_owned()]).unwrap();
                let client_manager = ClientManager::default();
                let handle = client_manager.add_client();
                client_manager.activate_client(handle);
                let conn =
                    RoamKeyConnection::new(cert, client_manager.clone(), PrimaryCache::default());
                // Without an address every dial ends at once.
                conn.ensure_dialing(handle).await;
                tokio::time::sleep(Duration::from_millis(20)).await;
                let gate = |conn: &RoamKeyConnection| {
                    let state = conn.retry_state.borrow();
                    (state[&handle].next_attempt_at, state[&handle].backoff)
                };
                let armed = gate(&conn);
                let dials = || conn.sessions.next.get();
                let before = dials();
                conn.ensure_dialing(handle).await;
                assert_eq!(dials(), before, "backoff applies");

                conn.redial_urgently(handle, Duration::from_millis(700));
                conn.redial_urgently(handle, Duration::from_millis(700));
                tokio::time::sleep(Duration::from_millis(1200)).await;
                let made = dials() - before;
                assert!((2..=5).contains(&made), "{made} dials, by one loop");
                assert!(conn.urgent.borrow().is_empty(), "over in time");
                assert_eq!(gate(&conn), armed);

                // Disabling the client ends it early.
                conn.redial_urgently(handle, Duration::from_secs(60));
                tokio::time::sleep(Duration::from_millis(50)).await;
                client_manager.deactivate_client(handle);
                tokio::time::sleep(URGENT_DIAL_PAUSE * 2).await;
                assert!(conn.urgent.borrow().is_empty());
            })
            .await;
    }

    #[tokio::test]
    async fn a_confirmation_still_counts_after_the_connection_broke() {
        let cert = Certificate::generate_self_signed(["ignored".to_owned()]).unwrap();
        let client_manager = ClientManager::default();
        let handle = client_manager.add_client();
        let mut conn =
            RoamKeyConnection::new(cert, client_manager.clone(), PrimaryCache::default());
        let (transport, _receiver, addr) = connected_test_conn().await;
        conn.open_test_session(handle, addr, transport).await;
        conn.receive_in_test(handle, ProtoEvent::Ping);
        conn.receive_in_test(
            handle,
            ProtoEvent::InputAck {
                serial: 4,
                applied_seq: 9,
            },
        );
        conn.close_test_session(handle).await;
        assert!(matches!(
            conn.recv().await,
            RoamKeyConnectionEvent::Received {
                event: ProtoEvent::InputAck { applied_seq: 9, .. },
                ..
            }
        ));
        assert!(matches!(
            conn.recv().await,
            RoamKeyConnectionEvent::Disconnected { .. }
        ));
    }

    #[test]
    fn input_frames_are_decoded_and_no_log_line_names_a_key() {
        use input_event::{Event, KeyboardEvent};
        let key = |key| {
            Event::Keyboard(KeyboardEvent::Key {
                time: 0,
                key,
                state: 1,
            })
        };
        let frame = ProtoEvent::InputFrame(roamkey_proto::InputFrame {
            serial: 3,
            first_seq: 5,
            held_keys: vec![7919],
            items: vec![key(7919)],
        });
        let bytes = roamkey_proto::encode_input_frame(&frame).unwrap();
        let Some(ProtoEvent::InputFrame(decoded)) = decode_proto_datagram(&bytes) else {
            panic!("not decoded");
        };
        assert_eq!((decoded.serial, decoded.first_seq), (3, 5));
        assert_eq!(decoded.items, [key(7919)]);
        assert!(decode_proto_datagram(&bytes[..bytes.len() - 1]).is_none());

        for event in [
            frame,
            ProtoEvent::Input(key(7919)),
            ProtoEvent::HandoverInput {
                serial: 3,
                event: key(7919),
            },
        ] {
            let label = log_label(&event);
            assert!(!label.contains("7919"), "{label}");
        }
    }

    /// Dials `addr` urgently and returns whether it answered before `time`.
    async fn urgent_dial_is_answered(addr: SocketAddr, time: Duration) -> bool {
        let cert = Certificate::generate_self_signed(["ignored".to_owned()]).unwrap();
        let client_manager = ClientManager::default();
        let handle = client_manager.add_client();
        client_manager.set_fix_ips(handle, vec![addr.ip()]);
        client_manager.set_port(handle, addr.port());
        client_manager.activate_client(handle);
        let conn = RoamKeyConnection::new(cert, client_manager, PrimaryCache::default());
        assert!(!conn.answers_urgent_dial(handle));
        conn.redial_urgently(handle, time);
        let until = Instant::now() + time;
        while Instant::now() < until {
            // `answered` holds only during the handshake; then there is a session.
            if conn.answers_urgent_dial(handle) || conn.current_session(handle).is_some() {
                return true;
            }
            tokio::time::sleep(Duration::from_millis(1)).await;
        }
        false
    }

    #[tokio::test(flavor = "current_thread")]
    async fn only_a_peer_that_answers_counts_as_coming_back() {
        let local = tokio::task::LocalSet::new();
        local
            .run_until(async {
                let silent = UdpSocket::bind("127.0.0.1:0").await.unwrap();
                let addr = silent.local_addr().unwrap();
                assert!(!urgent_dial_is_answered(addr, Duration::from_millis(600)).await);

                let cert = Certificate::generate_self_signed(["ignored".to_owned()]).unwrap();
                let config = Config {
                    certificates: vec![cert],
                    extended_master_secret: ExtendedMasterSecretType::Require,
                    ..Default::default()
                };
                let listener = webrtc_dtls::listener::listen("127.0.0.1:0", config)
                    .await
                    .unwrap();
                let addr = webrtc_util::conn::Listener::addr(&listener).await.unwrap();
                spawn_local(async move {
                    let accepted = webrtc_util::conn::Listener::accept(&listener).await;
                    tokio::time::sleep(Duration::from_secs(5)).await;
                    drop(accepted);
                });
                assert!(urgent_dial_is_answered(addr, Duration::from_secs(3)).await);
            })
            .await;
    }

    #[tokio::test]
    async fn lost_pongs_do_not_end_a_connection_that_still_receives() {
        let client_manager = ClientManager::default();
        let handle = client_manager.add_client();
        let (current, _receiver, addr) = connected_test_conn().await;
        let conns = Rc::new(connection_map());
        let sessions = SessionTracker::default();
        let session = sessions.allocate(handle);
        let slot = ConnectionSlot {
            handle,
            session,
            conn: current.clone(),
        };
        conns.lock().await.insert(addr, slot);
        let (tx, _rx) = channel();
        let started = Instant::now();
        let watch = ping_pong(
            client_manager,
            handle,
            addr,
            session,
            current,
            conns.clone(),
            sessions.clone(),
            tx,
            Default::default(),
            Default::default(),
        );
        let receive = async {
            tokio::time::sleep(Duration::from_millis(1500)).await;
            sessions.note_heard(handle, session);
        };
        tokio::join!(watch, receive);

        // One round of two seconds with a sign of life, one without.
        assert!(started.elapsed() >= Duration::from_millis(3900));
        assert!(conns.lock().await.is_empty());
    }

    #[tokio::test]
    async fn the_last_sign_of_life_outlives_its_session_only() {
        let cert = Certificate::generate_self_signed(["ignored".to_owned()]).unwrap();
        let client_manager = ClientManager::default();
        let handle = client_manager.add_client();
        let conn = RoamKeyConnection::new(cert, client_manager, PrimaryCache::default());
        let (transport, _receiver, addr) = connected_test_conn().await;
        let old = conn
            .open_test_session(handle, addr, transport.clone())
            .await;
        assert_eq!(conn.last_heard(handle, old), None);
        conn.receive_in_test(handle, ProtoEvent::Ping);
        let heard = conn.last_heard(handle, old);
        assert!(heard.is_some());
        conn.close_test_session(handle).await;
        assert_eq!(conn.last_heard(handle, old), heard);
        let new = conn.open_test_session(handle, addr, transport).await;
        conn.receive_in_test(handle, ProtoEvent::Ping);
        assert_eq!(conn.last_heard(handle, old), None);
        assert!(conn.last_heard(handle, new).is_some());
    }
}
