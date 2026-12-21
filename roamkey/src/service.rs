use crate::file_transfer::{
    FileTransfer, RemoteOffer, TransferEvent, Upstream, local_file_transfer_supported,
    peer_supports_file_transfer,
};
use crate::{
    capture::{Capture, CaptureType, ICaptureEvent},
    client::ClientManager,
    config::{Config, ConfigClient},
    connect::RoamKeyConnection,
    crypto,
    discovery::{Discovery, DiscoveryEvent, PrimaryCache},
    dns::{DnsEvent, DnsResolver},
    emulation::{Emulation, EmulationEvent},
    latency::{LatencyProber, ProbeResult},
    listen::{ListenerCreationError, ListenerSession, RoamKeyListener},
    network::current_network_id,
};
use futures::StreamExt;
use input_capture::clipboard::{ClipboardMonitor, SuppressionList};
use input_capture::frontmost_app;
use input_emulation::clipboard::ClipboardEmulation;
use input_event::{ClipboardEvent, Event as InputEvent};
use local_channel::mpsc::{Receiver, channel};
use log;
use roamkey_ipc::{
    AppIdent, AsyncFrontendListener, ClientHandle, ConnectionMode, FileTransferNotice,
    FrontendEvent, FrontendRequest, HostKind, IncomingPeerConfig, IpcError,
    IpcListenerCreationError, Position, RemoteHostState, Status,
};
use roamkey_proto::{ClipboardPayload, ProtoEvent};
use std::{
    collections::{HashMap, HashSet, VecDeque},
    hash::{DefaultHasher, Hash, Hasher},
    io,
    net::{IpAddr, SocketAddr},
    sync::{Arc, RwLock},
    time::{Duration, Instant},
};
use thiserror::Error;
use tokio::{process::Command, signal, sync::Notify};

async fn shutdown_signal() -> io::Result<()> {
    #[cfg(unix)]
    {
        let mut terminate = signal::unix::signal(signal::unix::SignalKind::terminate())?;
        tokio::select! {
            result = signal::ctrl_c() => result,
            _ = terminate.recv() => Ok(()),
        }
    }
    #[cfg(not(unix))]
    {
        signal::ctrl_c().await
    }
}

#[derive(Debug, Error)]
pub enum ServiceError {
    #[error(transparent)]
    IpcListen(#[from] IpcListenerCreationError),
    #[error(transparent)]
    Io(#[from] io::Error),
    #[error(transparent)]
    ListenError(#[from] ListenerCreationError),
    #[error("failed to load certificate: `{0}`")]
    Certificate(#[from] crypto::Error),
}

pub struct Service {
    /// configuration
    config: Config,
    /// input capture
    capture: Capture,
    /// input emulation
    emulation: Emulation,
    /// dns resolver
    resolver: DnsResolver,
    /// background per-address latency prober. Feeds the GUI's
    /// per-candidate RTT display so the user can compare interfaces on
    /// a multi-homed peer before locking one.
    latency: LatencyProber,
    /// frontend listener
    frontend_listener: AsyncFrontendListener,
    /// authorized public key sha256 fingerprints
    authorized_keys: Arc<RwLock<HashMap<String, IncomingPeerConfig>>>,
    /// Shared mDNS browse cache. Used at DTLS-accept time to
    /// reverse-lookup the connecting peer's IP back to the system
    /// hostname they advertise via Bonjour, so the GUI can show a
    /// human-readable identity in the Incoming Connections list.
    primary_cache: PrimaryCache,
    /// (outgoing) client information
    client_manager: ClientManager,
    /// current port
    port: u16,
    /// the public key fingerprint for (D)TLS
    public_key_fingerprint: String,
    /// notify for pending frontend events
    frontend_event_pending: Notify,
    /// frontend events queued for sending
    pending_frontend_events: VecDeque<FrontendEvent>,
    /// status of input capture (enabled / disabled)
    capture_status: Status,
    /// status of input emulation (enabled / disabled)
    emulation_status: Status,
    /// keep track of registered connections to avoid duplicate barriers
    incoming_conns: HashSet<SocketAddr>,
    /// map from capture handle to connection info
    incoming_conn_info: HashMap<ClientHandle, Incoming>,
    /// Retained peer lock-recovery states, keyed by authenticated certificate
    /// fingerprint so a reconnect on a new source port keeps the same identity.
    remote_host_states: HashMap<String, RemoteHostRecovery>,
    next_trigger_handle: u64,
    /// mDNS-SD service registration + browse. Advertises our primary
    /// interface IP for peer dialers to bias toward; populates
    /// shared `PrimaryCache` (read by `RoamKeyConnection`) from
    /// peer announcements.
    discovery: Discovery,
    /// Stream of resolved peer advertisements from [`Discovery`]'s
    /// browse task — folded into client candidate sets + interface
    /// labels in the main loop.
    discovery_event_rx: Receiver<DiscoveryEvent>,
    /// Opaque fingerprint of the network the machine is currently on
    /// (default-gateway MAC, or subnet fallback). Drives per-network
    /// lock resolution; recomputed periodically and on interface
    /// changes. `None` when undeterminable (locks then don't apply).
    current_network: Option<String>,
    /// Outgoing connection handle to fan clipboard frames out from
    /// the capture / forwarding paths. Same handle Capture owns;
    /// cloned in `Service::new` so Service can call `send` directly
    /// without routing through the capture session loop.
    conn: RoamKeyConnection,
    /// Cross-platform clipboard poller. `None` when the platform
    /// clipboard couldn't be opened (headless CI, Wayland session
    /// without compositor support). Service drains it in the main
    /// loop and fans the resulting events out to peers whose
    /// `clipboard_send` is true.
    clipboard_monitor: Option<ClipboardMonitor>,
    /// Writes clipboard text received from peers, in either direction.
    /// Independent of input emulation, so a device without Accessibility
    /// still syncs its clipboard. `None` when the clipboard is unavailable.
    clipboard_sink: Option<ClipboardEmulation>,
    /// Recent forwards keyed on `(originator_fingerprint, hash)`.
    /// Used to break N-peer rebroadcast cycles: when this device
    /// receives a forwarded clipboard frame and would re-fan to
    /// other peers, the entry under (origin, content_hash) blocks
    /// the duplicate. Pruned lazily — entries older than
    /// `RECENT_FORWARD_TTL` are dropped on each clipboard event.
    recent_forwarded: HashMap<(String, u64), Instant>,
    /// Shared with [`ClipboardMonitor`]; mutations to the inner
    /// `HashSet` take effect on the next clipboard poll without
    /// rebuilding the monitor.
    clipboard_suppression: SuppressionList,
    /// Lazy clipboard file transfer (offers, TLS file channel, paste hook).
    file_transfer: FileTransfer,
    /// Per-client count of consecutive probe observations where a
    /// substantially-faster candidate beat the active path, gating the
    /// `Fastest`-mode auto-upgrade so noise can't trigger a switch.
    fastest_streak: HashMap<ClientHandle, u8>,
    /// File-transfer support of the incoming peers connected right now,
    /// from their Hello. Replayed to the GUI on Sync.
    incoming_file_transfer: IncomingFileSupport,
}

/// Consecutive probe observations a faster candidate must win before
/// `Fastest` mode actually switches to it. With the ~5 s probe cadence
/// this is ~15 s of sustained advantage — long enough that a transient
/// latency dip never causes a flap.
const FASTEST_UPGRADE_STREAK: u8 = 3;

const RECENT_FORWARD_TTL: Duration = Duration::from_secs(1);

/// Pick the outgoing clients a clipboard frame goes to, and the IPs the
/// reverse (incoming-session) fan-out must skip. `candidates` are the
/// `clipboard_send` clients with their current address. The source peer is
/// skipped by handle and by IP; every chosen client's IP is excluded from
/// the reverse fan-out so a peer linked both ways gets one copy.
fn select_clipboard_targets(
    candidates: &[(ClientHandle, Option<IpAddr>)],
    source_handle: Option<ClientHandle>,
    source_ip: Option<IpAddr>,
) -> (Vec<ClientHandle>, HashSet<IpAddr>) {
    let mut exclude_ips: HashSet<IpAddr> = source_ip.into_iter().collect();
    let mut targets = Vec::new();
    for &(handle, ip) in candidates {
        if Some(handle) == source_handle || (ip.is_some() && ip == source_ip) {
            continue;
        }
        exclude_ips.extend(ip);
        targets.push(handle);
    }
    (targets, exclude_ips)
}

fn clipboard_hash(content: &ClipboardPayload) -> u64 {
    let mut hasher = DefaultHasher::new();
    match content {
        ClipboardPayload::Text(text) => text.hash(&mut hasher),
        // Offer ids are unique per copy.
        ClipboardPayload::FileOffer(offer) => ("files", offer.id).hash(&mut hasher),
        ClipboardPayload::FilePull { offer_id, token } => {
            ("pull", offer_id, token).hash(&mut hasher)
        }
    }
    hasher.finish()
}

/// File-transfer support of the currently connected incoming peers,
/// keyed by certificate fingerprint (E03). Filled from each peer's Hello
/// on the listen side, cleared when its session closes.
#[derive(Debug, Default)]
struct IncomingFileSupport(HashMap<String, bool>);

impl IncomingFileSupport {
    /// The peer's Hello arrived: remember and announce its support.
    fn hello(&mut self, fingerprint: String, capabilities: u32) -> FrontendEvent {
        let supported = peer_supports_file_transfer(capabilities);
        self.0.insert(fingerprint.clone(), supported);
        FrontendEvent::IncomingPeerFileTransfer {
            fingerprint,
            supported: Some(supported),
        }
    }

    /// The peer's session closed: announce "unknown" once.
    fn disconnected(&mut self, fingerprint: String) -> Option<FrontendEvent> {
        self.0
            .remove(&fingerprint)
            .map(|_| FrontendEvent::IncomingPeerFileTransfer {
                fingerprint,
                supported: None,
            })
    }

    /// Whether the connected incoming peer supports file transfer; `None`
    /// while its Hello has not arrived (or it is not connected).
    #[cfg(target_os = "macos")]
    fn supported(&self, fingerprint: &str) -> Option<bool> {
        self.0.get(fingerprint).copied()
    }

    /// One event per connected peer, for a GUI that (re)synchronizes.
    /// Sorted by fingerprint for a stable order.
    fn sync_events(&self) -> Vec<FrontendEvent> {
        let mut peers: Vec<_> = self.0.iter().collect();
        peers.sort();
        peers
            .into_iter()
            .map(
                |(fingerprint, supported)| FrontendEvent::IncomingPeerFileTransfer {
                    fingerprint: fingerprint.clone(),
                    supported: Some(*supported),
                },
            )
            .collect()
    }
}

/// What to do with files being dragged back across the edge to an incoming
/// peer (the controlling machine) when capture begins for it.
#[cfg(target_os = "macos")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ReturningDrag {
    /// Register the drag and hand it to the leave event.
    Register,
    /// The peer is known not to support file transfer: tell the user
    /// (FR-005) instead of registering a drag nobody would fetch.
    PeerUnsupported,
    /// Nothing to do: no files, a handover, or file sending turned off.
    Ignore,
}

/// Decide [`ReturningDrag`]. `peer_supports` is `None` while the peer's
/// support is unknown; the drag is then registered as before and the
/// emulation side drops it if the peer lacks the capability.
#[cfg(target_os = "macos")]
fn returning_drag_action(
    has_files: bool,
    handover: bool,
    file_send: bool,
    peer_supports: Option<bool>,
) -> ReturningDrag {
    if !has_files || handover || !file_send {
        ReturningDrag::Ignore
    } else if peer_supports == Some(false) {
        ReturningDrag::PeerUnsupported
    } else {
        ReturningDrag::Register
    }
}

/// C07: authorize `fingerprint`. A new entry starts with clipboard and
/// file sharing on (F02); an existing entry keeps all its settings and
/// only takes the new description.
fn authorize_peer(
    keys: &mut HashMap<String, IncomingPeerConfig>,
    fingerprint: String,
    description: String,
) {
    match keys.get_mut(&fingerprint) {
        Some(existing) => existing.description = description,
        None => {
            keys.insert(fingerprint, IncomingPeerConfig::new_authorized(description));
        }
    }
}

/// E04 for a peer's file offer that this device cannot paste: once per
/// offer.
fn local_unsupported_notice(
    outcome: RemoteOffer,
    source: impl FnOnce() -> String,
) -> Option<FrontendEvent> {
    matches!(outcome, RemoteOffer::Unsupported { first: true }).then(|| {
        FrontendEvent::FileTransferNotice(FileTransferNotice::LocalUnsupported { source: source() })
    })
}

fn describe_payload(content: &ClipboardPayload) -> String {
    match content {
        ClipboardPayload::Text(text) => format!("{} bytes", text.len()),
        ClipboardPayload::FileOffer(offer) => offer.to_string(),
        ClipboardPayload::FilePull { offer_id, .. } => format!("pull {offer_id:016x}"),
    }
}

#[derive(Debug)]
struct Incoming {
    fingerprint: String,
    addr: SocketAddr,
    session: ListenerSession,
    pos: Position,
}

#[derive(Clone, Debug)]
struct RemoteHostRecovery {
    addr: SocketAddr,
    state: RemoteHostState,
}

fn mark_locked_remote_host_unavailable(
    states: &mut HashMap<String, RemoteHostRecovery>,
    addr: SocketAddr,
) -> Option<(String, SocketAddr)> {
    states
        .iter_mut()
        .find(|(_, recovery)| recovery.addr == addr && recovery.state == RemoteHostState::Locked)
        .map(|(fingerprint, recovery)| {
            recovery.state = RemoteHostState::Unavailable;
            (fingerprint.clone(), recovery.addr)
        })
}

fn record_remote_host_state(
    states: &mut HashMap<String, RemoteHostRecovery>,
    fingerprint: &str,
    addr: SocketAddr,
    state: RemoteHostState,
) -> bool {
    if state == RemoteHostState::Unlocked {
        return states.remove(fingerprint).is_some();
    }
    let changed = states
        .get(fingerprint)
        .is_none_or(|recovery| recovery.addr != addr || recovery.state != state);
    states.insert(fingerprint.to_owned(), RemoteHostRecovery { addr, state });
    changed
}

impl Service {
    pub async fn new(config: Config) -> Result<Self, ServiceError> {
        let client_manager = ClientManager::default();
        for client in config.clients() {
            client_manager.add_with_config(client);
        }

        // load certificate
        let cert = crypto::load_or_generate_key_and_cert(config.cert_path())?;
        let public_key_fingerprint = crypto::certificate_fingerprint(&cert);

        // create frontend communication adapter, exit if already running
        let frontend_listener = AsyncFrontendListener::new().await?;

        let authorized_keys = Arc::new(RwLock::new(config.authorized_fingerprints()));
        // listener + connection. The primary-IP cache is owned by
        // the dialer side so its references survive Discovery
        // toggles; Discovery writes peer hints into it as browse
        // events arrive.
        let listener =
            RoamKeyListener::new(config.port(), cert.clone(), authorized_keys.clone()).await?;
        // Check the login item against the stored setting on every start.
        // Done here, after both listeners exist (a second instance or a
        // busy port fails above and leaves the item alone) and before the
        // capture task is spawned, so this await cannot delay anything
        // that is already running concurrently (see `run()`).
        Self::apply_launch_at_login(config.launch_at_login()).await;

        let primary_cache: PrimaryCache = Default::default();
        let conn =
            RoamKeyConnection::new(cert.clone(), client_manager.clone(), primary_cache.clone());

        // input capture + emulation
        let capture_backend = config.capture_backend().map(|b| b.into());
        let conn_for_service = conn.sender_clone();
        let capture = Capture::new(
            capture_backend,
            conn,
            config.release_bind(),
            config.release_threshold_px(),
        );
        let emulation_backend = config.emulation_backend().map(|b| b.into());
        let emulation = Emulation::new(emulation_backend, listener);
        // Push the persisted authorized-peers table into the receive
        // pipeline so per-peer post-processing is applied from the
        // first incoming packet.
        emulation.set_incoming_peers(authorized_keys.read().expect("lock").clone());

        // create dns resolver
        let resolver = DnsResolver::new()?;

        // background latency prober — pulls candidate addresses from
        // the (shared) client manager itself, so no targets need to be
        // pushed in as clients/DNS change.
        let latency = LatencyProber::new(client_manager.clone());

        let port = config.port();
        let (discovery_event_tx, discovery_event_rx) = channel();
        let discovery = Discovery::new(
            port,
            config.mdns_discovery(),
            primary_cache.clone(),
            discovery_event_tx,
        );
        // Resolve the lock (if any) for the network we boot on, before
        // the first dial, so a locked client connects on the right
        // interface immediately.
        let current_network = current_network_id();
        for handle in client_manager.registered_clients() {
            client_manager.recompute_active_lock(handle, current_network.as_deref());
        }
        // ClipboardMonitor is best-effort: a headless CI environment
        // or a Wayland session without compositor support yields a
        // permanent error here. We log and proceed without clipboard
        // sync rather than tying daemon startup to clipboard
        // availability.
        let clipboard_suppression: SuppressionList = {
            let host = HostKind::current();
            let initial: HashSet<AppIdent> = config
                .clipboard_suppression()
                .host()
                .iter()
                .cloned()
                .map(|s| host.make_ident(s))
                .collect();
            Arc::new(std::sync::Mutex::new(initial))
        };
        let clipboard_monitor =
            match ClipboardMonitor::with_suppression(clipboard_suppression.clone()) {
                Ok(m) => Some(m),
                Err(e) => {
                    log::warn!("clipboard monitor unavailable: {e}; clipboard sync disabled");
                    None
                }
            };
        let clipboard_sink = match ClipboardEmulation::new() {
            Ok(sink) => Some(sink),
            Err(e) => {
                log::warn!("clipboard sink unavailable: {e}; reverse clipboard sync disabled");
                None
            }
        };
        let file_transfer = FileTransfer::new(cert.clone(), authorized_keys.clone(), port);
        let service = Self {
            file_transfer,
            config,
            capture,
            emulation,
            frontend_listener,
            resolver,
            latency,
            authorized_keys,
            primary_cache,
            public_key_fingerprint,
            client_manager,
            frontend_event_pending: Default::default(),
            port,
            pending_frontend_events: Default::default(),
            capture_status: Default::default(),
            emulation_status: Default::default(),
            incoming_conn_info: Default::default(),
            incoming_conns: Default::default(),
            remote_host_states: Default::default(),
            next_trigger_handle: 0,
            discovery,
            discovery_event_rx,
            current_network,
            conn: conn_for_service,
            clipboard_monitor,
            clipboard_sink,
            recent_forwarded: HashMap::new(),
            clipboard_suppression,
            fastest_streak: HashMap::new(),
            incoming_file_transfer: IncomingFileSupport::default(),
        };
        Ok(service)
    }

    pub async fn run(&mut self) -> Result<(), ServiceError> {
        // Invariant: there must be no `.await` between entering `run()` and
        // entering the main loop below (the interval's first tick is the one
        // exception: it completes immediately). The capture task spawned in `new()`
        // is already polling its backend, so the edges must be registered
        // (client activation) and the loop must be ready to handle what that
        // triggers (e.g. filling a client's addresses from DNS / discovery
        // before it is dialed). Startup work that must be awaited, like the
        // login item check, belongs in `new()` before the capture task exists.
        let active = self.client_manager.active_clients();
        for handle in active.iter() {
            // small hack: `activate_client()` checks, if the client
            // is already active in client_manager and does not create a
            // capture barrier in that case so we have to deactivate it first
            self.client_manager.deactivate_client(*handle);
        }

        for handle in active {
            self.activate_client(handle);
        }

        // Periodic refresh of the Discovery service registration so
        // its TXT record stays accurate when the OS-preferred
        // interface (default route) changes — e.g. user switches
        // off Wi-Fi and Mac falls back to Ethernet. Cheap: at most
        // one re-publish every 30s, and a no-op when the primary
        // hasn't moved. `Skip` so a long suspend doesn't backlog-
        // burst on resume.
        let mut discovery_refresh_tick = tokio::time::interval(Duration::from_secs(30));
        discovery_refresh_tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        // skip the immediate-fire of the first tick — Discovery
        // already published once at startup
        discovery_refresh_tick.tick().await;

        loop {
            tokio::select! {
                request = self.frontend_listener.next() => self.handle_frontend_request(request).await,
                _ = self.frontend_event_pending.notified() => self.handle_frontend_pending().await,
                event = self.emulation.event() => self.handle_emulation_event(event).await,
                event = self.capture.event() => match event {
                    ICaptureEvent::ClientClipboard { handle, addr, from_fingerprint, content } => {
                        self.handle_client_clipboard(handle, addr, from_fingerprint, content).await
                    }
                    #[cfg(target_os="macos")]
                    ICaptureEvent::FileDrop{files,target}=>self.drop_files(files,target).await,
                    event => self.handle_capture_event(event),
                },
                event = self.resolver.event() => self.handle_resolver_event(event),
                result = self.latency.event() => self.handle_probe_result(result).await,
                event = recv_discovery(&mut self.discovery_event_rx) => {
                    self.handle_discovery_event(event)
                }
                _ = self.config.changed() => self.handle_config_change().await,
                _ = discovery_refresh_tick.tick() => self.on_discovery_refresh().await,
                event = recv_clipboard(&mut self.clipboard_monitor) => {
                    self.handle_local_clipboard_event(event).await;
                }
                event = self.file_transfer.event() => self.handle_transfer_event(event).await,
                result = shutdown_signal() => break result?,
            }
        }

        log::info!("terminating service ...");
        log::debug!("terminating capture ...");
        self.capture.terminate().await;
        log::debug!("terminating emulation ...");
        self.emulation.terminate().await;
        log::debug!("terminating dns resolver ...");
        self.resolver.terminate().await;
        log::debug!("terminating latency prober ...");
        self.latency.terminate().await;

        Ok(())
    }

    async fn handle_frontend_request(
        &mut self,
        request: Option<Result<FrontendRequest, IpcError>>,
    ) {
        let request = match request.expect("frontend listener closed") {
            Ok(r) => r,
            Err(e) => return log::error!("error receiving request: {e}"),
        };
        match request {
            FrontendRequest::Activate(handle, active) => {
                self.set_client_active(handle, active);
                self.save_config().await;
            }
            FrontendRequest::AuthorizeKey(desc, fp) => {
                self.add_authorized_key(desc, fp);
                self.save_config().await;
            }
            FrontendRequest::ChangePort(port) => self.change_port(port),
            FrontendRequest::Create => {
                self.add_client();
                self.save_config().await;
            }
            FrontendRequest::Delete(handle) => {
                self.remove_client(handle).await;
                self.save_config().await;
            }
            FrontendRequest::EnableCapture => self.capture.reenable(),
            FrontendRequest::EnableEmulation => self.emulation.reenable(),
            FrontendRequest::Enumerate() => self.enumerate(),
            FrontendRequest::UpdateFixIps(handle, fix_ips) => {
                self.conn.reset_handle(handle).await;
                self.update_fix_ips(handle, fix_ips);
                self.save_config().await;
            }
            FrontendRequest::UpdateHostname(handle, host) => {
                self.conn.reset_handle(handle).await;
                self.update_hostname(handle, host);
                self.save_config().await;
            }
            FrontendRequest::UpdatePort(handle, port) => {
                self.conn.reset_handle(handle).await;
                self.update_port(handle, port);
                self.save_config().await;
            }
            FrontendRequest::UpdatePosition(handle, pos) => {
                self.update_pos(handle, pos);
                self.save_config().await;
            }
            FrontendRequest::ResolveDns(handle) => self.resolve(handle),
            FrontendRequest::Sync => self.sync_frontend(),
            FrontendRequest::RemoveAuthorizedKey(key) => {
                self.remove_authorized_key(key);
                self.save_config().await;
            }
            FrontendRequest::UpdateEnterHook(handle, enter_hook) => {
                self.update_enter_hook(handle, enter_hook)
            }
            FrontendRequest::SaveConfiguration => self.save_config().await,
            FrontendRequest::SetReleaseThreshold(threshold) => {
                self.config.set_release_threshold_px(threshold);
                self.capture.set_release_threshold(threshold);
                self.notify_frontend(FrontendEvent::ReleaseThreshold(threshold));
                self.save_config().await;
            }
            FrontendRequest::SetReleaseBind(bind) => {
                self.config.set_release_bind(bind);
                let canonical = self.config.release_bind();
                self.capture.set_release_bind(canonical.clone());
                self.notify_frontend(FrontendEvent::ReleaseBind(canonical));
                self.save_config().await;
            }
            FrontendRequest::SetIncomingPeerNaturalScroll(fp, natural_scroll) => {
                self.set_incoming_peer_natural_scroll(fp, natural_scroll);
                self.save_config().await;
            }
            FrontendRequest::SetIncomingPeerSensitivity(fp, sensitivity) => {
                self.set_incoming_peer_sensitivity(fp, sensitivity);
                self.save_config().await;
            }
            FrontendRequest::SetMdnsDiscovery(enabled) => {
                self.config.set_mdns_discovery(enabled);
                self.discovery.set_enabled(enabled);
                self.notify_frontend(FrontendEvent::MdnsDiscovery(enabled));
                self.save_config().await;
            }
            FrontendRequest::SetClientClipboardSend(handle, enabled) => {
                if self.client_manager.set_clipboard_send(handle, enabled) {
                    self.broadcast_client(handle);
                    self.save_config().await;
                }
            }
            FrontendRequest::SetClientClipboardReceive(handle, enabled) => {
                if self.client_manager.set_clipboard_receive(handle, enabled) {
                    self.broadcast_client(handle);
                    self.save_config().await;
                }
            }
            FrontendRequest::SetClientCommandAsCtrl(handle, enabled) => {
                if self.client_manager.set_command_as_ctrl(handle, enabled) {
                    self.capture.set_command_as_ctrl(handle, enabled);
                    self.broadcast_client(handle);
                    self.save_config().await;
                }
            }
            FrontendRequest::SetClientRequireCrossingModifier(handle, required) => {
                if self
                    .client_manager
                    .set_require_crossing_modifier(handle, required)
                {
                    let modifier = self.client_manager.required_crossing_modifier(handle);
                    self.capture.set_crossing_modifier(handle, modifier);
                    self.broadcast_client(handle);
                    self.save_config().await;
                }
            }
            FrontendRequest::SetClientCrossingModifier(handle, modifier) => {
                if self.client_manager.set_crossing_modifier(handle, modifier) {
                    let modifier = self.client_manager.required_crossing_modifier(handle);
                    self.capture.set_crossing_modifier(handle, modifier);
                    self.broadcast_client(handle);
                    self.save_config().await;
                }
            }
            FrontendRequest::SetConnectionMode(handle, mode) => {
                // Resolve the live network first: the user is acting on a
                // connected machine, so a stale cached `None` (from a
                // transient blip) must not leave this network's lock in
                // place to silently re-activate later.
                self.refresh_network().await;
                let net = self.current_network.clone();
                if self.client_manager.set_mode(handle, mode, net.as_deref()) {
                    // The mode change may have cleared this network's
                    // lock; re-resolve and re-dial so the new policy
                    // takes effect immediately.
                    self.client_manager
                        .recompute_active_lock(handle, net.as_deref());
                    self.conn.reset_handle(handle).await;
                    self.broadcast_client(handle);
                    self.save_config().await;
                }
            }
            FrontendRequest::SetNetworkLock(handle, ip) => {
                // Resolve the live network first (see SetConnectionMode).
                self.refresh_network().await;
                let Some(net) = self.current_network.clone() else {
                    log::warn!("cannot lock client {handle}: current network unknown");
                    return;
                };
                if self.client_manager.set_network_lock(handle, &net, ip) {
                    self.client_manager
                        .recompute_active_lock(handle, Some(&net));
                    // Drop any live connection so the lock takes effect
                    // on the next event instead of waiting for the
                    // current (possibly wrong-interface) path to drop.
                    self.conn.reset_handle(handle).await;
                    self.broadcast_client(handle);
                    self.save_config().await;
                }
            }
            FrontendRequest::SetIncomingPeerClipboardReceive(fp, enabled) => {
                self.set_incoming_peer_clipboard_receive(fp, enabled);
                self.save_config().await;
            }
            FrontendRequest::SetIncomingPeerClipboardSend(fp, enabled) => {
                self.set_incoming_peer_clipboard_send(fp, enabled);
                self.save_config().await;
            }
            FrontendRequest::AddSuppressedApp(value) => {
                self.add_suppressed_app(value);
                self.save_config().await;
            }
            FrontendRequest::RemoveSuppressedApp(value) => {
                self.remove_suppressed_app(value);
                self.save_config().await;
            }
            FrontendRequest::ListRunningApps => {
                let apps = frontmost_app::list_running_apps();
                self.notify_frontend(FrontendEvent::RunningApps(apps));
            }
            FrontendRequest::SetClientFileSend(handle, enabled) => {
                if self.client_manager.set_file_send(handle, enabled) {
                    self.broadcast_client(handle);
                    self.save_config().await;
                }
            }
            FrontendRequest::SetClientFileReceive(handle, enabled) => {
                if self.client_manager.set_file_receive(handle, enabled) {
                    self.broadcast_client(handle);
                    self.save_config().await;
                }
            }
            FrontendRequest::SetIncomingPeerFileSend(fp, enabled) => {
                // The TLS file channel reads the same shared table, so a
                // fetch is gated by the new value immediately.
                self.update_incoming_peer(&fp, |peer| peer.file_send = enabled);
                self.save_config().await;
            }
            FrontendRequest::SetIncomingPeerFileReceive(fp, enabled) => {
                self.update_incoming_peer(&fp, |peer| peer.file_receive = enabled);
                self.save_config().await;
            }
            FrontendRequest::SetLaunchAtLogin(enabled) => {
                self.config.set_launch_at_login(enabled);
                Self::apply_launch_at_login(enabled).await;
                self.notify_frontend(FrontendEvent::LaunchAtLogin(enabled));
                self.save_config().await;
            }
        }
    }

    fn add_suppressed_app(&mut self, value: String) {
        let value = value.trim().to_owned();
        if value.is_empty() {
            return;
        }
        let mut suppression = self.config.clipboard_suppression();
        let host = suppression.host_mut();
        if !host.iter().any(|v| v.eq_ignore_ascii_case(&value)) {
            host.push(value);
        }
        self.commit_suppression(suppression);
    }

    fn remove_suppressed_app(&mut self, value: String) {
        let mut suppression = self.config.clipboard_suppression();
        suppression
            .host_mut()
            .retain(|v| !v.eq_ignore_ascii_case(&value));
        self.commit_suppression(suppression);
    }

    /// Persist the per-OS struct, refresh the runtime `HashSet`
    /// shared with [`ClipboardMonitor`], and push the host slot to
    /// the GUI. Centralized so add/remove can't drift apart.
    fn commit_suppression(&mut self, suppression: roamkey_ipc::ClipboardSuppression) {
        let host = HostKind::current();
        let host_list = suppression.host().clone();
        {
            let mut guard = self.clipboard_suppression.lock().expect("lock");
            guard.clear();
            for s in &host_list {
                guard.insert(host.make_ident(s.clone()));
            }
        }
        self.config.set_clipboard_suppression(suppression);
        self.notify_frontend(FrontendEvent::SuppressedAppsUpdated(host_list));
    }

    /// Refresh `last_addr` / `last_hostname` for the authorized-peer
    /// entry matching `fingerprint` whenever a DTLS connect lands.
    /// Hostname comes from a reverse-lookup against the mDNS
    /// `hostname → primary_ip` cache; falls through to addr-only
    /// if discovery isn't running on either end or the peer's
    /// announced primary differs from the IP it actually connected
    /// from. Persists the update so the GUI keeps a useful
    /// identification across restarts.
    async fn update_incoming_peer_address(&mut self, addr: SocketAddr, fingerprint: &str) {
        let ip = addr.ip().to_string();
        let hostname = self.lookup_hostname_for_ip(addr.ip());
        // Scope the write guard to this block: `save_config().await`
        // below must not run while the non-async RwLock is held, or
        // the lock would span a suspension point. The block yields
        // the cloned snapshot and drops the guard before the await.
        let snapshot = {
            let mut keys = self.authorized_keys.write().expect("lock");
            let Some(peer) = keys.get_mut(fingerprint) else {
                return; // unauthorized peer; nothing to update
            };
            let mut changed = peer.last_addr.as_deref() != Some(&ip);
            if changed {
                peer.last_addr = Some(ip);
            }
            if let Some(h) = hostname {
                if peer.last_hostname.as_deref() != Some(h.as_str()) {
                    peer.last_hostname = Some(h);
                    changed = true;
                }
            }
            if !changed {
                return;
            }
            keys.clone()
        };
        // No need to push to InputEmulation — last_addr/last_hostname
        // are display-only; per-pair scroll/sensitivity is unaffected.
        self.notify_frontend(FrontendEvent::AuthorizedUpdated(snapshot));
        self.save_config().await;
    }

    fn lookup_hostname_for_ip(&self, target: std::net::IpAddr) -> Option<String> {
        self.primary_cache
            .borrow()
            .iter()
            .find_map(|(host, ip)| (*ip == target).then(|| host.clone()))
    }

    fn set_incoming_peer_natural_scroll(&mut self, fingerprint: String, natural_scroll: bool) {
        if let Some(peer) = self
            .authorized_keys
            .write()
            .expect("lock")
            .get_mut(&fingerprint)
        {
            peer.natural_scroll = natural_scroll;
        }
        let keys = self.authorized_keys.read().expect("lock").clone();
        self.emulation.set_incoming_peers(keys.clone());
        self.notify_frontend(FrontendEvent::AuthorizedUpdated(keys));
    }

    fn set_incoming_peer_sensitivity(&mut self, fingerprint: String, sensitivity: f64) {
        if let Some(peer) = self
            .authorized_keys
            .write()
            .expect("lock")
            .get_mut(&fingerprint)
        {
            peer.mouse_sensitivity = sensitivity;
        }
        let keys = self.authorized_keys.read().expect("lock").clone();
        self.emulation.set_incoming_peers(keys.clone());
        self.notify_frontend(FrontendEvent::AuthorizedUpdated(keys));
    }

    fn set_incoming_peer_clipboard_receive(
        &mut self,
        fingerprint: String,
        clipboard_receive: bool,
    ) {
        if let Some(peer) = self
            .authorized_keys
            .write()
            .expect("lock")
            .get_mut(&fingerprint)
        {
            peer.clipboard_receive = clipboard_receive;
        }
        let keys = self.authorized_keys.read().expect("lock").clone();
        // Emulation needs to know so the receive-side gate matches
        // the new value immediately, not after a config-change cycle.
        self.emulation.set_incoming_peers(keys.clone());
        self.notify_frontend(FrontendEvent::AuthorizedUpdated(keys));
    }

    fn set_incoming_peer_clipboard_send(&mut self, fingerprint: String, clipboard_send: bool) {
        if let Some(peer) = self
            .authorized_keys
            .write()
            .expect("lock")
            .get_mut(&fingerprint)
        {
            peer.clipboard_send = clipboard_send;
        }
        let keys = self.authorized_keys.read().expect("lock").clone();
        // The listen task owns the incoming sessions and selects reverse
        // clipboard targets from this table.
        self.emulation.set_incoming_peers(keys.clone());
        self.notify_frontend(FrontendEvent::AuthorizedUpdated(keys));
    }

    /// Change one authorized peer's settings, push the table to the
    /// receive pipeline and the GUI. Unknown fingerprints are left alone.
    fn update_incoming_peer(
        &mut self,
        fingerprint: &str,
        update: impl FnOnce(&mut IncomingPeerConfig),
    ) {
        if let Some(peer) = self
            .authorized_keys
            .write()
            .expect("lock")
            .get_mut(fingerprint)
        {
            update(peer);
        }
        let keys = self.authorized_keys.read().expect("lock").clone();
        self.emulation.set_incoming_peers(keys.clone());
        self.notify_frontend(FrontendEvent::AuthorizedUpdated(keys));
    }

    /// Make the system login item match `enabled` (see
    /// [`crate::autostart`]). Called once from [`Service::new`] with the
    /// stored setting, which also corrects an item pointing at a moved app,
    /// and after
    /// `SetLaunchAtLogin`. Awaited so successive toggles apply in order;
    /// failures are logged and leave the setting as chosen.
    async fn apply_launch_at_login(enabled: bool) {
        match tokio::task::spawn_blocking(move || crate::autostart::sync(enabled)).await {
            Ok(Ok(change)) => log::info!("launch at login = {enabled}: {change:?}"),
            Ok(Err(e)) => log::warn!("could not update the login item (enabled = {enabled}): {e}"),
            Err(e) => log::warn!("login item update task failed: {e}"),
        }
    }

    /// Human-readable name of a peer for notices: its authorization
    /// description or hostname, an outgoing client's hostname, else the
    /// address it talks to us from.
    fn peer_display_name(&self, fingerprint: &str, addr: Option<SocketAddr>) -> String {
        if let Some(peer) = self.authorized_keys.read().expect("lock").get(fingerprint) {
            if !peer.description.trim().is_empty() {
                return peer.description.clone();
            }
            if let Some(host) = peer.last_hostname.clone() {
                return host;
            }
        }
        let client_host = self
            .client_manager
            .registered_clients()
            .into_iter()
            .find(|h| self.client_manager.peer_fingerprint(*h).as_deref() == Some(fingerprint))
            .and_then(|h| self.client_manager.get_hostname(h));
        client_host
            .or_else(|| addr.map(|a| a.ip().to_string()))
            .unwrap_or_else(|| fingerprint[..fingerprint.len().min(8)].to_owned())
    }

    /// Name of an outgoing client for notices.
    #[cfg(target_os = "macos")]
    fn client_display_name(&self, handle: ClientHandle) -> String {
        self.client_manager
            .get_hostname(handle)
            .or_else(|| {
                self.client_manager
                    .active_addr(handle)
                    .map(|a| a.ip().to_string())
            })
            .unwrap_or_else(|| format!("client {handle}"))
    }

    async fn save_config(&mut self) {
        let clients = self.client_manager.clients();
        let clients = clients
            .into_iter()
            .map(|(c, s)| ConfigClient {
                ips: HashSet::from_iter(c.fix_ips),
                hostname: c.hostname,
                port: c.port,
                pos: c.pos,
                active: s.active,
                enter_hook: c.cmd,
                mode: c.mode,
                network_locks: c.network_locks,
                clipboard_send: c.clipboard_send,
                clipboard_receive: c.clipboard_receive,
                file_send: c.file_send,
                file_receive: c.file_receive,
                command_as_ctrl: c.command_as_ctrl,
                require_crossing_modifier: c.require_crossing_modifier,
                crossing_modifier: c.crossing_modifier,
            })
            .collect();
        self.config.set_clients(clients);
        let authorized_keys = self.authorized_keys.read().expect("lock").clone();
        self.config.set_authorized_keys(authorized_keys);
        if let Err(e) = self.config.write_back().await {
            log::warn!("failed to write config: {e}");
        }
    }

    async fn handle_config_change(&mut self) {
        for h in self.client_manager.registered_clients() {
            self.remove_client(h).await;
        }
        for c in self.config.clients() {
            let handle = self.client_manager.add_with_config(c);
            log::info!("added client {handle}");
            let (c, s) = self.client_manager.get_state(handle).unwrap();
            if s.active {
                self.client_manager.deactivate_client(handle);
                self.activate_client(handle);
            }
            self.notify_frontend(FrontendEvent::Created(handle, c, s));
        }
        let release_bind = self.config.release_bind();
        self.capture.set_release_bind(release_bind);
        let release_threshold = self.config.release_threshold_px();
        self.capture.set_release_threshold(release_threshold);
        self.notify_frontend(FrontendEvent::ReleaseThreshold(release_threshold));
        let authorized_keys = self.config.authorized_fingerprints();
        self.authorized_keys
            .write()
            .unwrap()
            .clone_from(&authorized_keys);
        self.emulation.set_incoming_peers(authorized_keys);
        self.sync_frontend();
    }

    async fn handle_frontend_pending(&mut self) {
        while let Some(event) = self.pending_frontend_events.pop_front() {
            self.frontend_listener.broadcast(event).await;
        }
    }

    async fn handle_emulation_event(&mut self, event: EmulationEvent) {
        match event {
            EmulationEvent::ConnectionAttempt { fingerprint } => {
                self.notify_frontend(FrontendEvent::ConnectionAttempt { fingerprint });
            }
            EmulationEvent::Entered {
                addr,
                session,
                pos,
                fingerprint,
            } => {
                // check if already registered
                if !self.incoming_conns.contains(&addr) {
                    self.add_incoming(addr, session, pos, fingerprint.clone());
                    self.notify_frontend(FrontendEvent::DeviceEntered {
                        fingerprint,
                        addr,
                        pos,
                    });
                } else {
                    self.update_incoming(addr, session, pos, fingerprint);
                }
            }
            EmulationEvent::Disconnected {
                addr,
                session,
                fingerprint,
            } => {
                if self
                    .incoming_session(addr)
                    .is_some_and(|current| current != session)
                {
                    log::debug!(
                        "ignoring disconnect for stale inbound session {session} from {addr}"
                    );
                    return;
                }
                if let Some(event) =
                    fingerprint.and_then(|fp| self.incoming_file_transfer.disconnected(fp))
                {
                    self.notify_frontend(event);
                }
                self.mark_remote_host_unavailable(addr);
                if let Some(addr) = self.remove_incoming(addr, session) {
                    self.notify_frontend(FrontendEvent::IncomingDisconnected(addr));
                }
            }
            EmulationEvent::PortChanged(port) => match port {
                Ok(port) => {
                    self.port = port;
                    self.file_transfer.set_port(port);
                    self.discovery.set_port(port);
                    self.notify_frontend(FrontendEvent::PortChanged(port, None));
                }
                Err(e) => self
                    .notify_frontend(FrontendEvent::PortChanged(self.port, Some(format!("{e}")))),
            },
            EmulationEvent::EmulationDisabled => {
                self.emulation_status = Status::Disabled;
                self.notify_frontend(FrontendEvent::EmulationStatus(self.emulation_status));
            }
            EmulationEvent::EmulationEnabled => {
                self.emulation_status = Status::Enabled;
                self.notify_frontend(FrontendEvent::EmulationStatus(self.emulation_status));
            }
            EmulationEvent::ReleaseNotify(completion) => {
                self.capture.release_for_handover(completion)
            }
            EmulationEvent::Connected {
                addr,
                session,
                fingerprint,
            } => {
                // Accept itself replaces an inbound transport generation. If
                // the previous generation had already created a return
                // barrier, retire it now rather than waiting for the new peer
                // to cross. The replacement may disconnect before Entered,
                // in which case retaining the old session would make its
                // terminal event look stale forever.
                if let Some(previous_session) = self
                    .incoming_session(addr)
                    .filter(|previous| *previous != session)
                {
                    if self.remove_incoming(addr, previous_session).is_some() {
                        self.notify_frontend(FrontendEvent::IncomingDisconnected(addr));
                    }
                }
                self.update_incoming_peer_address(addr, &fingerprint).await;
                if let Some(recovery) = self.remote_host_states.get_mut(&fingerprint) {
                    recovery.addr = addr;
                }
                self.notify_frontend(FrontendEvent::DeviceConnected { addr, fingerprint });
            }
            EmulationEvent::PeerHello {
                addr,
                commit,
                fingerprint,
                capabilities,
            } => {
                if let Some(fingerprint) = fingerprint {
                    let event = self.incoming_file_transfer.hello(fingerprint, capabilities);
                    self.notify_frontend(event);
                }
                // Map the peer's source addr back to its client handle
                // and stamp the commit. Skip if we don't have an
                // outgoing client configured for this peer (incoming-
                // only setup) — there's nowhere to display the version
                // in that case anyway.
                if let Some(handle) = self.client_manager.get_client(addr) {
                    self.client_manager.set_peer_commit(handle, Some(commit));
                    self.broadcast_client(handle);
                }
            }
            EmulationEvent::RemoteHostState {
                addr,
                fingerprint,
                state,
            } => {
                let state = match state {
                    roamkey_proto::HostInputState::Locked => RemoteHostState::Locked,
                    roamkey_proto::HostInputState::Unlocked => RemoteHostState::Unlocked,
                };
                let changed = record_remote_host_state(
                    &mut self.remote_host_states,
                    &fingerprint,
                    addr,
                    state,
                );
                if changed {
                    self.notify_frontend(FrontendEvent::RemoteHostState {
                        fingerprint,
                        addr,
                        state,
                    });
                }
            }
            #[cfg(target_os = "macos")]
            EmulationEvent::FileDrop {
                addr,
                session,
                offer_id,
            } => {
                if let Some(peer) = self
                    .incoming_conn_info
                    .values()
                    .find(|p| p.addr == addr && p.session == session)
                    .filter(|peer| {
                        self.authorized_keys
                            .read()
                            .unwrap()
                            .get(&peer.fingerprint)
                            .is_some_and(|p| p.file_receive)
                    })
                {
                    self.file_transfer.receive_drop(
                        offer_id,
                        Upstream::Incoming { addr },
                        Some(peer.fingerprint.clone()),
                        None,
                    );
                }
            }
            EmulationEvent::ClipboardReceived {
                addr,
                from_fingerprint,
                content,
            } => {
                self.handle_clipboard_received(addr, from_fingerprint, content)
                    .await;
            }
        }
    }

    /// Local clipboard change picked up by the polling
    /// [`ClipboardMonitor`]. Stamp the originator fingerprint on the
    /// wire frame and fan out to every opted-in peer in both
    /// directions (see [`Self::fan_out_clipboard`]). Records
    /// `(self_fp, hash)` in `recent_forwarded` so a later forwarded
    /// copy of the same content (re-arriving via another peer in an
    /// N-peer topology) won't be redundantly re-broadcast. Copied files
    /// are announced as an offer; their bytes move only on paste.
    async fn handle_local_clipboard_event(&mut self, event: Option<input_capture::CaptureEvent>) {
        let Some(input_capture::CaptureEvent::Input(InputEvent::Clipboard(event))) = event else {
            return;
        };
        let content = match event {
            ClipboardEvent::Text(text) => {
                self.file_transfer.local_copy();
                ClipboardPayload::Text(text)
            }
            ClipboardEvent::Files(paths) => {
                // Announced once summarized; see `TransferEvent::LocalOffer`.
                self.file_transfer.offer_local(paths);
                return;
            }
        };
        self.broadcast_local_clipboard(content).await;
    }

    /// Fan a clipboard payload that originated on this device out to peers.
    async fn broadcast_local_clipboard(&mut self, content: ClipboardPayload) {
        let from_fingerprint = self.public_key_fingerprint.clone();
        self.prune_recent_forwarded();
        self.recent_forwarded.insert(
            (from_fingerprint.clone(), clipboard_hash(&content)),
            Instant::now(),
        );
        let sent = self
            .fan_out_clipboard(&from_fingerprint, &content, None, None)
            .await;
        if sent > 0 {
            log::info!(
                "broadcasting local clipboard ({}) to {sent} outgoing peer(s)",
                describe_payload(&content)
            );
        }
    }

    /// Clipboard frame from an authorized incoming peer (its receive gate
    /// already passed in the listen task). Apply it locally and forward to
    /// other peers honoring the recent-forwarded gate.
    async fn handle_clipboard_received(
        &mut self,
        from_addr: SocketAddr,
        from_fingerprint: String,
        content: ClipboardPayload,
    ) {
        if from_fingerprint == self.public_key_fingerprint {
            log::debug!("dropping clipboard frame from {from_addr}: originated here");
            return;
        }
        match &content {
            ClipboardPayload::Text(text) => {
                self.file_transfer.disarm();
                self.apply_clipboard(text, &format!("incoming peer {from_addr}"))
                    .await;
            }
            ClipboardPayload::FileOffer(offer) => {
                let outcome = self
                    .file_transfer
                    .offer_remote(offer.clone(), Upstream::Incoming { addr: from_addr });
                if let Some(notice) = local_unsupported_notice(outcome, || {
                    self.peer_display_name(&from_fingerprint, Some(from_addr))
                }) {
                    self.notify_frontend(notice);
                }
            }
            ClipboardPayload::FilePull { .. } => return,
        }
        self.forward_clipboard(&from_fingerprint, &content, None, from_addr.ip())
            .await;
    }

    /// Write peer-supplied text to the local clipboard. The monitor's
    /// last-known content is refreshed first so its next poll can't see
    /// the write as a fresh local change and bounce it back.
    async fn apply_clipboard(&self, content: &str, source: &str) {
        if let Some(monitor) = self.clipboard_monitor.as_ref() {
            monitor.update_last_content(content.to_owned());
        }
        match self.clipboard_sink.as_ref() {
            Some(sink) => match sink.set(ClipboardEvent::Text(content.to_owned())).await {
                Ok(()) => log::info!("applied clipboard ({} bytes) from {source}", content.len()),
                Err(e) => log::warn!("failed to set clipboard from {source}: {e}"),
            },
            None => log::warn!("clipboard unavailable; ignoring frame from {source}"),
        }
    }

    /// An outgoing client sent a clipboard frame back over our connection
    /// (reverse direction). Apply it locally when that client's
    /// `clipboard_receive` is set, then forward to our other peers. A
    /// file pull asks us to push an offer we sent it.
    async fn handle_client_clipboard(
        &mut self,
        handle: ClientHandle,
        from_addr: SocketAddr,
        from_fingerprint: String,
        content: ClipboardPayload,
    ) {
        if let ClipboardPayload::FilePull { offer_id, token } = content {
            self.handle_file_pull(handle, from_addr, offer_id, token);
            return;
        }
        let receive_ok = match &content {
            ClipboardPayload::Text(_) => self.client_manager.clipboard_receive_enabled(handle),
            ClipboardPayload::FileOffer(_) | ClipboardPayload::FilePull { .. } => {
                self.client_manager.file_receive_enabled(handle)
            }
        };
        if !receive_ok {
            log::debug!(
                "dropping clipboard frame ({}) from client {handle}: receive gate disabled",
                describe_payload(&content)
            );
            return;
        }
        if from_fingerprint == self.public_key_fingerprint {
            // Our own copy echoed back through a peer; already applied
            // and distributed here.
            log::debug!("dropping clipboard frame from client {handle}: originated here");
            return;
        }
        match &content {
            ClipboardPayload::Text(text) => {
                self.file_transfer.disarm();
                self.apply_clipboard(text, &format!("client {handle}"))
                    .await;
            }
            ClipboardPayload::FileOffer(offer) => {
                let Some(fingerprint) = self.client_manager.peer_fingerprint(handle) else {
                    log::warn!(
                        "ignoring file offer from client {handle}: peer certificate unknown"
                    );
                    return;
                };
                let outcome = self.file_transfer.offer_remote(
                    offer.clone(),
                    Upstream::Client {
                        addr: from_addr,
                        fingerprint,
                    },
                );
                if let Some(notice) = local_unsupported_notice(outcome, || {
                    self.peer_display_name(&from_fingerprint, Some(from_addr))
                }) {
                    self.notify_frontend(notice);
                }
            }
            ClipboardPayload::FilePull { .. } => unreachable!("handled above"),
        }
        self.forward_clipboard(&from_fingerprint, &content, Some(handle), from_addr.ip())
            .await;
    }

    /// An outgoing client is pasting an offer we sent it and asks us to
    /// dial back and push the files.
    fn handle_file_pull(&self, handle: ClientHandle, addr: SocketAddr, offer_id: u64, token: u64) {
        if !self.client_manager.file_send_enabled(handle) {
            log::debug!("ignoring file pull from client {handle}: file_send disabled");
            return;
        }
        #[cfg(target_os = "macos")]
        if let Some(fp) = self.client_manager.peer_fingerprint(handle) {
            if self.file_transfer.push_drag(addr, &fp, offer_id, token) {
                return;
            }
        }
        if !self.file_transfer.knows(offer_id) {
            log::info!("ignoring file pull from client {handle}: unknown offer {offer_id:016x}");
            return;
        }
        let Some(fingerprint) = self.client_manager.peer_fingerprint(handle) else {
            log::warn!("ignoring file pull from client {handle}: peer certificate unknown");
            return;
        };
        log::info!("client {handle} pulls offer {offer_id:016x}");
        self.file_transfer
            .push_to_client(handle, addr, fingerprint, offer_id, token);
    }

    async fn handle_transfer_event(&mut self, event: TransferEvent) {
        match event {
            TransferEvent::PasteRequested => self.file_transfer.start_download(),
            TransferEvent::Failed { offer_id } => self.file_transfer.finished(offer_id),
            TransferEvent::LocalOffer { generation, offer } => {
                if self.file_transfer.is_current_local(generation) {
                    log::info!("local clipboard holds {offer}");
                    self.broadcast_local_clipboard(ClipboardPayload::FileOffer(offer))
                        .await;
                } else {
                    log::debug!("dropping stale local {offer}: clipboard changed since");
                }
            }
            TransferEvent::SendPull {
                addr,
                offer_id,
                token,
            } => self.emulation.send_to_peer(
                addr,
                ProtoEvent::Clipboard {
                    from_fingerprint: self.public_key_fingerprint.clone(),
                    content: ClipboardPayload::FilePull { offer_id, token },
                },
            ),
            TransferEvent::Staged {
                offer_id,
                paths,
                paste,
            } => {
                self.file_transfer.finished(offer_id);
                #[cfg(target_os = "macos")]
                {
                    if let Some(monitor) = self.clipboard_monitor.as_ref() {
                        monitor.update_last_files(paths.clone());
                    }
                    if let Err(e) = input_capture::pasteboard_files::write_file_urls(&paths) {
                        log::warn!("failed to put received files on the pasteboard: {e}");
                        return;
                    }
                    if paste {
                        if let Err(e) = input_capture::pasteboard_files::post_paste_shortcut() {
                            log::warn!("failed to replay ⌘V: {e}");
                        }
                    }
                }
                #[cfg(not(target_os = "macos"))]
                log::info!(
                    "received offer {offer_id:016x} into {paths:?} (paste={paste}); \
                     pasteboard file lists are macOS-only"
                );
            }
        }
    }

    /// Re-fan a clipboard frame received from a peer, unless the same
    /// `(originator, content)` was already forwarded within
    /// `RECENT_FORWARD_TTL`.
    async fn forward_clipboard(
        &mut self,
        from_fingerprint: &str,
        content: &ClipboardPayload,
        source_handle: Option<ClientHandle>,
        source_ip: IpAddr,
    ) {
        self.prune_recent_forwarded();
        let key = (from_fingerprint.to_owned(), clipboard_hash(content));
        if self.recent_forwarded.contains_key(&key) {
            log::debug!(
                "skipping clipboard re-fan-out: already forwarded ({}, {}) within {}ms",
                &from_fingerprint[..from_fingerprint.len().min(8)],
                describe_payload(content),
                RECENT_FORWARD_TTL.as_millis()
            );
            return;
        }
        self.recent_forwarded.insert(key, Instant::now());
        let sent = self
            .fan_out_clipboard(from_fingerprint, content, source_handle, Some(source_ip))
            .await;
        if sent > 0 {
            log::info!(
                "forwarding clipboard ({}, originator {}) to {sent} outgoing peer(s)",
                describe_payload(content),
                &from_fingerprint[..from_fingerprint.len().min(8)],
            );
        }
    }

    /// Send a clipboard frame to every peer that opted in, in both
    /// directions: outgoing clients with `clipboard_send`, then incoming
    /// peers with `clipboard_send` over their inbound session. The source
    /// peer is skipped by handle and by IP (a peer's outgoing and incoming
    /// sessions use different ports), and incoming peers already reached
    /// over an outgoing connection are not sent a second copy. Returns the
    /// number of outgoing clients sent to.
    async fn fan_out_clipboard(
        &mut self,
        from_fingerprint: &str,
        content: &ClipboardPayload,
        source_handle: Option<ClientHandle>,
        source_ip: Option<IpAddr>,
    ) -> usize {
        let candidates: Vec<(ClientHandle, Option<IpAddr>)> = self
            .client_manager
            .send_targets_for(content)
            .into_iter()
            .map(|h| (h, self.client_manager.active_addr(h).map(|a| a.ip())))
            .collect();
        let (targets, exclude_ips) =
            select_clipboard_targets(&candidates, source_handle, source_ip);
        for handle in &targets {
            let event = ProtoEvent::Clipboard {
                from_fingerprint: from_fingerprint.to_owned(),
                content: content.clone(),
            };
            if let Err(e) = self.conn.send(event, *handle).await {
                log::debug!("clipboard send to client {handle} failed: {e}");
            }
        }
        self.emulation
            .send_clipboard(from_fingerprint.to_owned(), content.clone(), exclude_ips);
        targets.len()
    }

    fn prune_recent_forwarded(&mut self) {
        self.recent_forwarded
            .retain(|_, ts| ts.elapsed() < RECENT_FORWARD_TTL);
    }

    #[cfg(target_os = "macos")]
    async fn drop_files(
        &self,
        files: input_capture::file_drag::Files,
        target: crate::capture::DropTarget,
    ) {
        use crate::capture::DropTarget;
        use crate::file_transfer::drag::Source;
        use input_capture::file_drag::Files;
        let source = match files {
            Files::Local(paths) => Source::Local(paths),
            Files::Peer {
                handle,
                session,
                offer_id,
            } => {
                if self.conn.current_session(handle) != Some(session)
                    || !self.client_manager.file_receive_enabled(handle)
                {
                    return;
                }
                let (Some(addr), Some(fingerprint)) = (
                    self.client_manager.active_addr(handle),
                    self.client_manager.peer_fingerprint(handle),
                ) else {
                    return;
                };
                let upstream = Upstream::Client { addr, fingerprint };
                if let DropTarget::Local(x, y) = target {
                    self.file_transfer
                        .receive_drop(offer_id, upstream, None, Some((x, y)));
                    return;
                }
                if matches!(target, DropTarget::Peer(other, _, _) if other == handle) {
                    return;
                }
                Source::Relay { offer_id, upstream }
            }
        };
        let DropTarget::Peer(handle, session, serial) = target else {
            return;
        };
        if self.conn.current_session(handle) != Some(session)
            || !self.client_manager.file_send_enabled(handle)
        {
            log::warn!("目标设备未连接或未允许发送文件");
            return;
        }
        let Some(fp) = self.client_manager.peer_fingerprint(handle) else {
            return;
        };
        let offer_id = self.file_transfer.register_drag(fp, source);
        // 低频控制消息重复发送，接收端按连接、交接和文件标识去重。
        for _ in 0..3 {
            if let Err(e) = self
                .conn
                .send_on_session(ProtoEvent::FileDrop { serial, offer_id }, handle, session)
                .await
            {
                log::warn!("发送文件落点失败，{e}");
                break;
            }
        }
    }

    fn handle_capture_event(&mut self, event: ICaptureEvent) {
        match event {
            #[cfg(target_os = "macos")]
            ICaptureEvent::FileDrop { .. } => unreachable!(),
            #[cfg(target_os = "macos")]
            ICaptureEvent::FileDragUnsupported(handle) => {
                let peer = self.client_display_name(handle);
                crate::notify::notify(&crate::notify::peer_unsupported_message(&peer));
                self.notify_frontend(FrontendEvent::FileTransferNotice(
                    FileTransferNotice::PeerUnsupported { peer },
                ));
            }
            ICaptureEvent::CaptureBegin {
                handle,
                handover,
                #[cfg(target_os = "macos")]
                returning_files,
            } => {
                // Set when files are dragged back to an incoming peer known
                // not to support file transfer; reported after the leave
                // event, once `incoming` no longer borrows `self`.
                #[cfg(target_os = "macos")]
                let mut unsupported_peer = None;
                // we entered the capture zone for an incoming connection
                // => notify it that its capture should be released
                if let Some(incoming) = self.incoming_conn_info.get(&handle) {
                    #[cfg(target_os = "macos")]
                    let drag = {
                        let file_send = self
                            .authorized_keys
                            .read()
                            .unwrap()
                            .get(&incoming.fingerprint)
                            .is_some_and(|p| p.file_send);
                        let action = returning_drag_action(
                            returning_files.is_some(),
                            handover,
                            file_send,
                            self.incoming_file_transfer.supported(&incoming.fingerprint),
                        );
                        match (action, returning_files) {
                            (ReturningDrag::Register, Some(selection)) => {
                                let id = self.file_transfer.register_drag(
                                    incoming.fingerprint.clone(),
                                    crate::file_transfer::drag::Source::Local(selection.paths),
                                );
                                Some((id, selection.preview))
                            }
                            (ReturningDrag::PeerUnsupported, _) => {
                                unsupported_peer =
                                    Some(self.peer_display_name(
                                        &incoming.fingerprint,
                                        Some(incoming.addr),
                                    ));
                                None
                            }
                            _ => None,
                        }
                    };
                    #[cfg(not(target_os = "macos"))]
                    let drag = None;
                    self.emulation.send_leave_event(
                        incoming.addr,
                        incoming.session,
                        handover,
                        drag,
                    );
                }
                #[cfg(target_os = "macos")]
                if let Some(peer) = unsupported_peer {
                    crate::notify::notify(&crate::notify::peer_unsupported_message(&peer));
                    self.notify_frontend(FrontendEvent::FileTransferNotice(
                        FileTransferNotice::PeerUnsupported { peer },
                    ));
                }
            }
            ICaptureEvent::CaptureDisabled => {
                self.capture_status = Status::Disabled;
                self.notify_frontend(FrontendEvent::CaptureStatus(self.capture_status));
            }
            ICaptureEvent::CaptureEnabled => {
                self.capture_status = Status::Enabled;
                self.notify_frontend(FrontendEvent::CaptureStatus(self.capture_status));
            }
            ICaptureEvent::ClientEntered(handle) => {
                log::info!("entering client {handle} ...");
                self.spawn_hook_command(handle);
            }
            ICaptureEvent::PeerCommitUpdated(handle) => {
                self.broadcast_client(handle);
            }
            // Needs async clipboard I/O; dispatched by the main loop to
            // `handle_client_clipboard` before reaching here.
            ICaptureEvent::ClientClipboard { .. } => {}
        }
    }

    fn handle_resolver_event(&mut self, event: DnsEvent) {
        let handle = match event {
            DnsEvent::Resolving(handle) => {
                self.client_manager.set_resolving(handle, true);
                handle
            }
            DnsEvent::Resolved(handle, hostname, ips) => {
                self.client_manager.set_resolving(handle, false);
                if let Err(e) = &ips {
                    log::warn!("could not resolve {hostname}: {e}");
                }
                let ips = ips.unwrap_or_default();
                self.client_manager.set_dns_ips(handle, ips);
                handle
            }
        };
        self.broadcast_client(handle);
    }

    fn resolve(&self, handle: ClientHandle) {
        if let Some(hostname) = self.client_manager.get_hostname(handle) {
            self.resolver.resolve(handle, hostname);
        }
    }

    /// Apply a background latency sample and re-broadcast the client
    /// only when the stored value actually moved. The reading is
    /// quantized to 100 µs buckets so ordinary sub-microsecond jitter
    /// on a stable link doesn't churn the frontend every probe cycle.
    /// Also feeds the `Fastest`-mode convergence check.
    async fn handle_probe_result(&mut self, result: ProbeResult) {
        let ProbeResult {
            handle,
            ip,
            rtt_micros,
        } = result;
        let bucketed = rtt_micros.map(|us| us - (us % 100));
        if self.client_manager.set_latency(handle, ip, bucketed) {
            self.broadcast_client(handle);
        }
        self.maybe_upgrade_fastest(handle).await;
    }

    /// In `Fastest` mode (and only when not locked), nudge the live
    /// connection toward the lowest-latency candidate — but only once a
    /// candidate has been *sustainedly and substantially* faster than
    /// the active path (see [`ClientManager::fastest_upgrade_candidate`]
    /// and [`FASTEST_UPGRADE_STREAK`]), so probe noise can't cause
    /// flapping. Tearing down the connection makes the next send
    /// re-dial, which picks the new fastest.
    async fn maybe_upgrade_fastest(&mut self, handle: ClientHandle) {
        let eligible = self.client_manager.get_active_lock(handle).is_none()
            && self.client_manager.get_mode(handle) == ConnectionMode::Fastest;
        if !eligible {
            self.fastest_streak.remove(&handle);
            return;
        }
        if self
            .client_manager
            .fastest_upgrade_candidate(handle)
            .is_some()
        {
            let streak = self.fastest_streak.entry(handle).or_insert(0);
            *streak += 1;
            if *streak >= FASTEST_UPGRADE_STREAK {
                self.fastest_streak.remove(&handle);
                log::info!("client {handle}: switching to a sustainedly-faster interface");
                self.conn.reset_handle(handle).await;
            }
        } else {
            self.fastest_streak.remove(&handle);
        }
    }

    /// Fold a resolved peer advertisement into every client whose
    /// configured hostname matches the mDNS instance: add the
    /// discovered addresses to the candidate set and record per-address
    /// interface kinds. Re-broadcasts only the clients that changed.
    fn handle_discovery_event(&mut self, event: DiscoveryEvent) {
        let DiscoveryEvent::Resolved {
            instance,
            addresses,
            interfaces,
        } = event;
        for handle in self.client_manager.registered_clients() {
            let matches = self
                .client_manager
                .get_hostname(handle)
                .is_some_and(|h| crate::discovery::normalize_mdns_name(&h) == instance);
            if !matches {
                continue;
            }
            // Discovered ips must land before interface labels so the
            // label filter (which keeps only current candidates) sees
            // the freshly-added addresses.
            let discovered_changed = self
                .client_manager
                .set_discovered_ips(handle, addresses.clone());
            let interfaces_changed = self
                .client_manager
                .set_interfaces(handle, interfaces.clone());
            if discovered_changed {
                // The candidate set moved, so any in-progress
                // Fastest-upgrade streak no longer describes the
                // current candidates — start it fresh.
                self.fastest_streak.remove(&handle);
            }
            if discovered_changed || interfaces_changed {
                self.broadcast_client(handle);
            }
        }
    }

    /// Periodic discovery housekeeping: re-publish our advertisement
    /// (primary interface may have changed) and re-evaluate which
    /// network we're on for per-network lock resolution.
    async fn on_discovery_refresh(&mut self) {
        self.discovery.refresh();
        self.refresh_network().await;
    }

    /// Recompute the current-network fingerprint. On change, re-resolve
    /// every client's active lock and re-dial those whose lock moved so
    /// the new network's pin (or its absence) takes effect at once.
    async fn refresh_network(&mut self) {
        let net = current_network_id();
        if net == self.current_network {
            return;
        }
        log::info!("network changed: {:?} -> {:?}", self.current_network, net);
        self.current_network = net;
        for handle in self.client_manager.registered_clients() {
            if self
                .client_manager
                .recompute_active_lock(handle, self.current_network.as_deref())
            {
                self.conn.reset_handle(handle).await;
                self.broadcast_client(handle);
            }
        }
    }

    fn sync_frontend(&mut self) {
        self.enumerate();
        self.notify_frontend(FrontendEvent::EmulationStatus(self.emulation_status));
        self.notify_frontend(FrontendEvent::CaptureStatus(self.capture_status));
        self.notify_frontend(FrontendEvent::PortChanged(self.port, None));
        self.notify_frontend(FrontendEvent::PublicKeyFingerprint(
            self.public_key_fingerprint.clone(),
        ));
        self.notify_frontend(FrontendEvent::ReleaseThreshold(
            self.config.release_threshold_px(),
        ));
        self.notify_frontend(FrontendEvent::ReleaseBind(self.config.release_bind()));
        self.notify_frontend(FrontendEvent::MdnsDiscovery(self.config.mdns_discovery()));
        let keys = self.authorized_keys.read().expect("lock").clone();
        self.notify_frontend(FrontendEvent::AuthorizedUpdated(keys));
        let host_list = self.config.clipboard_suppression().host().clone();
        self.notify_frontend(FrontendEvent::SuppressedAppsUpdated(host_list));
        self.notify_frontend(FrontendEvent::LaunchAtLogin(self.config.launch_at_login()));
        self.notify_frontend(FrontendEvent::LocalFileTransfer(
            local_file_transfer_supported(),
        ));
        // After AuthorizedUpdated, so the GUI already has the rows.
        for event in self.incoming_file_transfer.sync_events() {
            self.notify_frontend(event);
        }
        let recovery_events: Vec<_> = self
            .remote_host_states
            .iter()
            .map(|(fingerprint, recovery)| FrontendEvent::RemoteHostState {
                fingerprint: fingerprint.clone(),
                addr: recovery.addr,
                state: recovery.state,
            })
            .collect();
        for event in recovery_events {
            self.notify_frontend(event);
        }
    }

    const ENTER_HANDLE_BEGIN: u64 = u64::MAX / 2 + 1;

    fn add_incoming(
        &mut self,
        addr: SocketAddr,
        session: ListenerSession,
        pos: Position,
        fingerprint: String,
    ) {
        let handle = Self::ENTER_HANDLE_BEGIN + self.next_trigger_handle;
        self.next_trigger_handle += 1;
        self.capture
            .create(handle, pos, CaptureType::EnterOnly, false, None);
        self.incoming_conns.insert(addr);
        self.incoming_conn_info.insert(
            handle,
            Incoming {
                fingerprint,
                addr,
                session,
                pos,
            },
        );
    }

    fn update_incoming(
        &mut self,
        addr: SocketAddr,
        session: ListenerSession,
        pos: Position,
        fingerprint: String,
    ) {
        let incoming = self
            .incoming_conn_info
            .values()
            .find(|incoming| incoming.addr == addr)
            .expect("no such client");
        let previous_session = incoming.session;
        let changed = incoming.session != session
            || incoming.fingerprint != fingerprint
            || incoming.pos != pos;
        if changed {
            self.remove_incoming(addr, previous_session);
            self.add_incoming(addr, session, pos, fingerprint.clone());
            self.notify_frontend(FrontendEvent::IncomingDisconnected(addr));
            self.notify_frontend(FrontendEvent::DeviceEntered {
                fingerprint,
                addr,
                pos,
            });
        }
    }

    fn incoming_session(&self, addr: SocketAddr) -> Option<ListenerSession> {
        self.incoming_conn_info
            .values()
            .find(|incoming| incoming.addr == addr)
            .map(|incoming| incoming.session)
    }

    fn remove_incoming(
        &mut self,
        addr: SocketAddr,
        session: ListenerSession,
    ) -> Option<SocketAddr> {
        let handle = self
            .incoming_conn_info
            .iter()
            .find(|(_, incoming)| incoming.addr == addr && incoming.session == session)
            .map(|(k, _)| *k)?;
        self.capture.destroy(handle);
        self.incoming_conns.remove(&addr);
        self.incoming_conn_info
            .remove(&handle)
            .map(|incoming| incoming.addr)
    }

    fn mark_remote_host_unavailable(&mut self, addr: SocketAddr) {
        let update = mark_locked_remote_host_unavailable(&mut self.remote_host_states, addr);
        if let Some((fingerprint, addr)) = update {
            self.notify_frontend(FrontendEvent::RemoteHostState {
                fingerprint,
                addr,
                state: RemoteHostState::Unavailable,
            });
        }
    }

    fn notify_frontend(&mut self, event: FrontendEvent) {
        self.pending_frontend_events.push_back(event);
        self.frontend_event_pending.notify_one();
    }

    fn add_authorized_key(&mut self, desc: String, fp: String) {
        // New authorizations land with sharing on and default
        // post-processing; the user can tune both from the expanded row
        // in the Incoming Connections list.
        authorize_peer(&mut self.authorized_keys.write().expect("lock"), fp, desc);
        let keys = self.authorized_keys.read().expect("lock").clone();
        self.emulation.set_incoming_peers(keys.clone());
        self.notify_frontend(FrontendEvent::AuthorizedUpdated(keys));
    }

    fn remove_authorized_key(&mut self, fp: String) {
        self.authorized_keys.write().expect("lock").remove(&fp);
        let keys = self.authorized_keys.read().expect("lock").clone();
        self.emulation.set_incoming_peers(keys.clone());
        self.notify_frontend(FrontendEvent::AuthorizedUpdated(keys));
    }

    fn enumerate(&mut self) {
        let clients = self.client_manager.get_client_states();
        self.notify_frontend(FrontendEvent::Enumerate(clients));
    }

    fn add_client(&mut self) {
        let handle = self.client_manager.add_new_connection();
        log::info!("added client {handle}");
        let (c, s) = self.client_manager.get_state(handle).unwrap();
        self.notify_frontend(FrontendEvent::Created(handle, c, s));
    }

    fn set_client_active(&mut self, handle: ClientHandle, active: bool) {
        if active {
            self.activate_client(handle);
        } else {
            self.deactivate_client(handle);
        }
    }

    fn deactivate_client(&mut self, handle: ClientHandle) {
        log::debug!("deactivating client {handle}");
        if self.client_manager.deactivate_client(handle) {
            self.capture.destroy(handle);
            self.broadcast_client(handle);
            log::info!("deactivated client {handle}");
        }
    }

    fn activate_client(&mut self, handle: ClientHandle) {
        log::debug!("activating client {handle}");

        /* resolve dns on activate */
        self.resolve(handle);

        /* deactivate potential other client at this position */
        let Some(pos) = self.client_manager.get_pos(handle) else {
            return;
        };

        if let Some(other) = self.client_manager.client_at(pos) {
            if other != handle {
                self.deactivate_client(other);
            }
        }

        /* activate the client */
        if self.client_manager.activate_client(handle) {
            /* notify capture and frontends */
            let command_as_ctrl = self.client_manager.command_as_ctrl(handle);
            let crossing_modifier = self.client_manager.required_crossing_modifier(handle);
            self.capture.create(
                handle,
                pos,
                CaptureType::Default,
                command_as_ctrl,
                crossing_modifier,
            );
            self.broadcast_client(handle);
            log::info!("activated client {handle} ({pos})");
        }
    }

    fn change_port(&mut self, port: u16) {
        if self.port != port {
            self.emulation.request_port_change(port);
        } else {
            self.notify_frontend(FrontendEvent::PortChanged(self.port, None));
        }
    }

    async fn remove_client(&mut self, handle: ClientHandle) {
        // Retire the exact outbound DTLS generation before Slab can reuse this
        // numeric handle for a different configured peer. The remote side
        // releases its emulation handle on connection close, and Capture gets
        // the matching terminal event before any replacement can dial.
        self.conn.reset_handle(handle).await;
        if self
            .client_manager
            .remove_client(handle)
            .map(|(_, s)| s.active)
            .unwrap_or(false)
        {
            self.capture.destroy(handle);
        }
        self.notify_frontend(FrontendEvent::Deleted(handle));
    }

    fn update_fix_ips(&mut self, handle: ClientHandle, fix_ips: Vec<IpAddr>) {
        self.client_manager.set_fix_ips(handle, fix_ips);
        self.broadcast_client(handle);
    }

    fn update_hostname(&mut self, handle: ClientHandle, hostname: Option<String>) {
        log::info!("hostname changed: {hostname:?}");
        if self.client_manager.set_hostname(handle, hostname.clone()) {
            self.resolve(handle);
        }
        self.broadcast_client(handle);
    }

    fn update_port(&mut self, handle: ClientHandle, port: u16) {
        self.client_manager.set_port(handle, port);
        self.broadcast_client(handle);
    }

    fn update_pos(&mut self, handle: ClientHandle, pos: Position) {
        // update state in event input emulator & input capture
        if self.client_manager.set_pos(handle, pos) {
            self.deactivate_client(handle);
            self.activate_client(handle);
        }
        self.broadcast_client(handle);
    }

    fn update_enter_hook(&mut self, handle: ClientHandle, enter_hook: Option<String>) {
        self.client_manager.set_enter_hook(handle, enter_hook);
        self.broadcast_client(handle);
    }

    fn broadcast_client(&mut self, handle: ClientHandle) {
        let event = self
            .client_manager
            .get_state(handle)
            .map(|(c, s)| FrontendEvent::State(handle, c, s))
            .unwrap_or(FrontendEvent::NoSuchClient(handle));
        self.notify_frontend(event);
    }

    fn spawn_hook_command(&self, handle: ClientHandle) {
        let Some(cmd) = self.client_manager.get_enter_cmd(handle) else {
            return;
        };
        tokio::task::spawn_local(async move {
            log::info!("spawning command!");
            let mut child = match Command::new("sh").arg("-c").arg(cmd.as_str()).spawn() {
                Ok(c) => c,
                Err(e) => {
                    log::warn!("could not execute cmd: {e}");
                    return;
                }
            };
            match child.wait().await {
                Ok(s) => {
                    if s.success() {
                        log::info!("{cmd} exited successfully");
                    } else {
                        log::warn!("{cmd} exited with {s}");
                    }
                }
                Err(e) => log::warn!("{cmd}: {e}"),
            }
        });
    }
}

/// `tokio::select!` arm helper for the optional [`ClipboardMonitor`].
/// Resolves to `Some(event)` when the monitor surfaces a change and
/// to a never-completing future when no monitor is alive — keeping
/// the surrounding `select!` from busy-spinning when clipboard sync
/// is unavailable on the host.
async fn recv_clipboard(
    monitor: &mut Option<ClipboardMonitor>,
) -> Option<input_capture::CaptureEvent> {
    match monitor.as_mut() {
        Some(m) => m.recv().await,
        None => std::future::pending().await,
    }
}

/// `tokio::select!` arm helper for the discovery event stream. Pends
/// forever once the channel is closed so the `select!` doesn't
/// busy-spin during shutdown.
async fn recv_discovery(rx: &mut Receiver<DiscoveryEvent>) -> DiscoveryEvent {
    match rx.recv().await {
        Some(event) => event,
        None => std::future::pending().await,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn authorize_peer_turns_sharing_on_only_for_new_entries() {
        let mut keys = HashMap::new();
        authorize_peer(&mut keys, "fp-new".into(), "laptop".into());
        assert_eq!(
            keys["fp-new"],
            IncomingPeerConfig::new_authorized("laptop".into())
        );

        // An existing authorization keeps its (here: all-off) settings.
        let existing = IncomingPeerConfig {
            description: "old".into(),
            natural_scroll: true,
            ..IncomingPeerConfig::default()
        };
        keys.insert("fp-old".into(), existing.clone());
        authorize_peer(&mut keys, "fp-old".into(), "renamed".into());
        assert_eq!(
            keys["fp-old"],
            IncomingPeerConfig {
                description: "renamed".into(),
                ..existing
            }
        );
    }

    #[test]
    fn unsupported_offer_is_reported_once_per_offer() {
        let notice = |outcome| local_unsupported_notice(outcome, || "mac".to_owned());
        assert!(matches!(
            notice(RemoteOffer::Unsupported { first: true }),
            Some(FrontendEvent::FileTransferNotice(
                FileTransferNotice::LocalUnsupported { source }
            )) if source == "mac"
        ));
        assert!(notice(RemoteOffer::Unsupported { first: false }).is_none());
        assert!(notice(RemoteOffer::Armed).is_none());
        assert!(notice(RemoteOffer::Ignored).is_none());
    }

    #[test]
    fn incoming_file_support_is_announced_and_replayed_on_sync() {
        let mut support = IncomingFileSupport::default();
        assert!(support.sync_events().is_empty());
        assert!(matches!(
            support.hello("fp-mac".into(), roamkey_proto::CAP_FILE_DRAG_V1),
            FrontendEvent::IncomingPeerFileTransfer { fingerprint, supported: Some(true) }
                if fingerprint == "fp-mac"
        ));
        support.hello("fp-win".into(), 0);
        // A GUI opened later learns about every connected peer.
        let replay: Vec<_> = support
            .sync_events()
            .into_iter()
            .map(|e| match e {
                FrontendEvent::IncomingPeerFileTransfer {
                    fingerprint,
                    supported,
                } => (fingerprint, supported),
                other => panic!("unexpected {other:?}"),
            })
            .collect();
        assert_eq!(
            replay,
            vec![
                ("fp-mac".to_owned(), Some(true)),
                ("fp-win".to_owned(), Some(false))
            ]
        );
        // Disconnect: "unknown" once, then no longer replayed.
        assert!(matches!(
            support.disconnected("fp-win".into()),
            Some(FrontendEvent::IncomingPeerFileTransfer {
                supported: None,
                ..
            })
        ));
        assert!(support.disconnected("fp-win".into()).is_none());
        assert_eq!(support.sync_events().len(), 1);
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn returning_drag_action_covers_every_combination() {
        use ReturningDrag::*;
        for has_files in [false, true] {
            for handover in [false, true] {
                for file_send in [false, true] {
                    for support in [None, Some(false), Some(true)] {
                        let expected = if !has_files || handover || !file_send {
                            Ignore
                        } else if support == Some(false) {
                            PeerUnsupported
                        } else {
                            Register
                        };
                        assert_eq!(
                            returning_drag_action(has_files, handover, file_send, support),
                            expected,
                            "files={has_files} handover={handover} \
                             file_send={file_send} support={support:?}"
                        );
                    }
                }
            }
        }
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn returning_drag_to_unsupported_peer_is_reported_not_registered() {
        use ReturningDrag::*;
        // Known unsupported: tell the user instead of a silent failure.
        assert_eq!(
            returning_drag_action(true, false, true, Some(false)),
            PeerUnsupported
        );
        // Unknown support keeps the old behavior; emulation filters.
        assert_eq!(returning_drag_action(true, false, true, None), Register);
        assert_eq!(
            returning_drag_action(true, false, true, Some(true)),
            Register
        );
        // The user turned file sending off: no notice.
        assert_eq!(
            returning_drag_action(true, false, false, Some(false)),
            Ignore
        );
        // Handover and empty drags never notify.
        assert_eq!(returning_drag_action(true, true, true, Some(false)), Ignore);
        assert_eq!(
            returning_drag_action(false, false, true, Some(false)),
            Ignore
        );
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn incoming_file_support_lookup_distinguishes_unknown() {
        let mut support = IncomingFileSupport::default();
        assert_eq!(support.supported("fp-win"), None);
        support.hello("fp-win".into(), 0);
        support.hello("fp-mac".into(), roamkey_proto::CAP_FILE_DRAG_V1);
        assert_eq!(support.supported("fp-win"), Some(false));
        assert_eq!(support.supported("fp-mac"), Some(true));
        support.disconnected("fp-win".into());
        assert_eq!(support.supported("fp-win"), None);
    }

    #[test]
    fn clipboard_hash_is_deterministic_within_run() {
        let h1 = clipboard_hash(&"hello, world".into());
        let h2 = clipboard_hash(&"hello, world".into());
        assert_eq!(h1, h2);
    }

    #[test]
    fn clipboard_hash_distinguishes_different_inputs() {
        assert_ne!(clipboard_hash(&"foo".into()), clipboard_hash(&"bar".into()));
        assert_ne!(clipboard_hash(&"".into()), clipboard_hash(&"\0".into()));
    }

    fn ip(last: u8) -> IpAddr {
        IpAddr::from([192, 0, 2, last])
    }

    #[test]
    fn local_copy_goes_to_every_outgoing_target_and_excludes_them_from_reverse() {
        let candidates = [(0, Some(ip(7))), (1, Some(ip(28))), (2, None)];
        let (targets, exclude) = select_clipboard_targets(&candidates, None, None);
        assert_eq!(targets, vec![0, 1, 2]);
        // A peer we already reach over an outgoing connection must not
        // also get a reverse copy; an unconnected client has no IP yet.
        assert_eq!(exclude, HashSet::from([ip(7), ip(28)]));
    }

    #[test]
    fn frame_from_a_client_is_not_sent_back_to_it() {
        // Hub received the clipboard from client 0 (192.0.2.7).
        let candidates = [(0, Some(ip(7))), (1, Some(ip(28)))];
        let (targets, exclude) = select_clipboard_targets(&candidates, Some(0), Some(ip(7)));
        assert_eq!(targets, vec![1]);
        assert_eq!(exclude, HashSet::from([ip(7), ip(28)]));
    }

    #[test]
    fn frame_from_an_incoming_peer_skips_its_outgoing_client_by_ip() {
        // Same machine linked both ways: its outgoing client entry shares
        // the IP of the incoming session the frame arrived on.
        let candidates = [(0, Some(ip(7))), (1, Some(ip(28)))];
        let (targets, exclude) = select_clipboard_targets(&candidates, None, Some(ip(7)));
        assert_eq!(targets, vec![1]);
        assert!(exclude.contains(&ip(7)));
    }

    #[test]
    fn recent_forwarded_prune_evicts_expired_entries() {
        // Mirrors `Service::prune_recent_forwarded` so the eviction
        // contract is documented as code rather than implicit in
        // `HashMap::retain`.
        let mut map: HashMap<(String, u64), Instant> = HashMap::new();
        let now = Instant::now();
        let stale = now
            .checked_sub(Duration::from_secs(2))
            .expect("clock far enough from epoch for the test to subtract 2s");
        map.insert(("fp_a".into(), 1), stale);
        map.insert(("fp_b".into(), 2), now);
        map.retain(|_, ts| ts.elapsed() < RECENT_FORWARD_TTL);
        assert!(!map.contains_key(&("fp_a".to_string(), 1)));
        assert!(map.contains_key(&("fp_b".to_string(), 2)));
    }

    #[test]
    fn disconnect_downgrades_confirmed_lock_to_unavailable() {
        let addr: SocketAddr = "192.0.2.4:4252".parse().expect("address");
        let mut states = HashMap::from([(
            "peer-fingerprint".to_owned(),
            RemoteHostRecovery {
                addr,
                state: RemoteHostState::Locked,
            },
        )]);

        assert_eq!(
            mark_locked_remote_host_unavailable(&mut states, addr),
            Some(("peer-fingerprint".to_owned(), addr))
        );
        assert_eq!(
            states["peer-fingerprint"].state,
            RemoteHostState::Unavailable
        );
        assert_eq!(
            mark_locked_remote_host_unavailable(&mut states, addr),
            None,
            "an unavailable peer must not be reported as a fresh lock"
        );
    }

    #[test]
    fn repeated_wire_state_does_not_reopen_recovery_ui() {
        let addr: SocketAddr = "192.0.2.4:4252".parse().expect("address");
        let mut states = HashMap::new();
        assert!(record_remote_host_state(
            &mut states,
            "peer-fingerprint",
            addr,
            RemoteHostState::Locked,
        ));
        assert!(!record_remote_host_state(
            &mut states,
            "peer-fingerprint",
            addr,
            RemoteHostState::Locked,
        ));
        assert!(record_remote_host_state(
            &mut states,
            "peer-fingerprint",
            addr,
            RemoteHostState::Unlocked,
        ));
        assert!(!record_remote_host_state(
            &mut states,
            "peer-fingerprint",
            addr,
            RemoteHostState::Unlocked,
        ));
    }
}
