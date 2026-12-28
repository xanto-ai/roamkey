use crate::file_transfer::{
    Audience, CopiedText, FileTransfer, ImageAnnouncement, ImageSource, RemoteOffer,
    TextAnnouncement, TextClipboard, TextSource, TransferEvent, Upstream, WallpaperAnswer,
    local_file_transfer_supported, peer_supports_file_transfer,
};
use crate::{
    capture::{Capture, CaptureType, ICaptureEvent, PeerSettings},
    client::ClientManager,
    config::{Config, ConfigClient},
    connect::{ConnectionSession, RoamKeyConnection},
    crypto,
    discovery::{
        Discovery, DiscoveryEvent, PrimaryCache, RequeryAfterGone, ResolvedPeer,
        normalize_mdns_name,
    },
    dns::{DnsEvent, DnsResolver},
    emulation::{
        Emulation, EmulationEvent, capability_targets, incoming_may_send, long_text_targets,
    },
    exit_edges::{BarrierKind, diff_barriers, fraction_for, plan_barriers},
    group::{
        self, Action, AdvertContent, AuthorizedEntry, GroupSettings, GroupState, GroupVia, Input,
        KnownClient, Request as GroupRequest, TICK_INTERVAL_MS,
    },
    identity::{self, LocalState},
    latency::{LatencyProber, ProbeResult},
    listen::{
        IncomingCloser, ListenerCreationError, ListenerSession, RoamKeyListener, is_authorized,
    },
    network::NetworkSnapshot,
    pictures::{Link, Outcome, Peer, Pictures},
    route::{ALL_SIDES, ExitSpec, Node, RouteTable},
    update::{
        group_run::Clock,
        local::System,
        store::Store,
        updater::{self, Output, Settings as UpdateSettings, Situation, Updater},
        version::Version,
    },
    wallpaper::{self, Wallpaper, WallpaperWatcher},
};
use futures::StreamExt;
use input_capture::clipboard::{ClipboardMonitor, SuppressionList};
use input_capture::frontmost_app;
use input_emulation::clipboard::ClipboardEmulation;
use input_event::{ClipboardEvent, Event as InputEvent};
use local_channel::mpsc::{Receiver, channel};
use log;
use roamkey_i18n::Choice;
use roamkey_ipc::{
    AppIdent, AsyncFrontendListener, ClientHandle, ConnectionMode, DeviceStatus,
    FileTransferNotice, FrontendEvent, FrontendRequest, HostKind, IncomingPeerConfig, IpcError,
    IpcListenerCreationError, LocalIdentity, Position, RemoteHostState, Role, Status,
    arrangement::{Arrangement, Cell},
    group::normalize_fingerprint,
    picture::Picture,
};
use roamkey_proto::{
    CAP_ATOMIC_HANDOVER, CAP_GRID_V1, CAP_GROUP_V1, CAP_IMAGE_CLIPBOARD_V1,
    CAP_TRANSACTIONAL_HANDOVER, CAP_UPDATE_V1, CAP_WALLPAPER_V1, ClipboardPayload, FileOffer,
    GroupControl, GroupLayoutEntry, GroupLayoutPart, GroupOp, ImageOffer, ProtoEvent, TextOffer,
    clipboard_text_fits,
};
use std::{
    collections::{BTreeMap, HashMap, HashSet, VecDeque},
    hash::{DefaultHasher, Hash, Hasher},
    io,
    net::{IpAddr, SocketAddr},
    path::Path,
    sync::{Arc, RwLock},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use thiserror::Error;
use tokio::{
    process::Command,
    signal,
    sync::{Notify, mpsc::UnboundedReceiver},
    task::JoinHandle,
};

/// Stop-signal listeners (SIGTERM / SIGINT, or Ctrl-C on Windows).
///
/// Must be created once and kept across main-loop iterations: tokio only
/// delivers signals that arrive after a listener was created, so a listener
/// rebuilt on every `select!` round misses any signal that arrives while a
/// different branch handler is running.
struct ShutdownSignal {
    #[cfg(unix)]
    terminate: signal::unix::Signal,
    #[cfg(unix)]
    interrupt: signal::unix::Signal,
    #[cfg(not(unix))]
    ctrl_c: signal::windows::CtrlC,
}

impl ShutdownSignal {
    /// Registers the listeners synchronously (no `.await`, see `run()`).
    fn new() -> io::Result<Self> {
        #[cfg(unix)]
        {
            Ok(Self {
                terminate: signal::unix::signal(signal::unix::SignalKind::terminate())?,
                interrupt: signal::unix::signal(signal::unix::SignalKind::interrupt())?,
            })
        }
        #[cfg(not(unix))]
        {
            Ok(Self {
                ctrl_c: signal::windows::ctrl_c()?,
            })
        }
    }

    /// Waits for any stop signal. Cancel-safe: signals received while this
    /// future is not being polled are remembered by the listeners.
    async fn recv(&mut self) -> io::Result<()> {
        #[cfg(unix)]
        {
            tokio::select! {
                _ = self.terminate.recv() => Ok(()),
                _ = self.interrupt.recv() => Ok(()),
            }
        }
        #[cfg(not(unix))]
        {
            self.ctrl_c.recv().await;
            Ok(())
        }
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
    /// Hosts that entered this computer, by session address, with the
    /// barriers their crossing needs here.
    incoming: HashMap<SocketAddr, Incoming>,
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
    /// Also writes clipboard text received from peers, of any length.
    file_transfer: FileTransfer,
    /// Per-client count of consecutive probe observations where a
    /// substantially-faster candidate beat the active path, gating the
    /// `Fastest`-mode auto-upgrade so noise can't trigger a switch.
    fastest_streak: HashMap<ClientHandle, u8>,
    /// When `Fastest` mode last tore down each client's connection to
    /// switch interfaces, for [`FASTEST_SWITCH_COOLDOWN`].
    fastest_last_switch: HashMap<ClientHandle, Instant>,
    /// The outgoing client capture last reported entering
    /// (`ClientEntered`), i.e. where the pointer most likely is now.
    /// Capture does not report its releases to the service, so this is
    /// cleared on the release paths the service can see and otherwise
    /// judged by [`pointer_on_client`] (session match, age cap).
    capture_target: Option<CaptureTarget>,
    /// File-transfer support of the incoming peers connected right now,
    /// from their Hello. Replayed to the GUI on Sync.
    incoming_file_transfer: IncomingFileSupport,
    /// Host/member state logic (feature 002), driven by `group_*` methods.
    group: GroupState,
    /// Origin of the monotonic milliseconds fed to `group`.
    group_epoch: Instant,
    /// Actions of the first `Tick`, computed in `new()` and run on the
    /// first loop iteration (`run()` must not await before its loop).
    group_startup: Vec<Action>,
    /// When to ask the network again after an advertisement was
    /// withdrawn (on the `group_epoch` clock, checked on the group tick).
    requery: RequeryAfterGone,
    /// Established incoming sessions and their peers, for the group's
    /// `IncomingConnected` / `IncomingDisconnected`.
    incoming_peers: IncomingPeers,
    /// Closes incoming sessions by peer fingerprint (S04); taken from the
    /// listener before it moved into emulation.
    incoming_closer: IncomingCloser,
    /// This computer's name, LAN address and fingerprint as published.
    local_identity: LocalIdentity,
    /// Content of the version-1 advertisement as last published.
    advert_content: Option<AdvertContent>,
    /// Identity, interface snapshot and network fingerprint refresh in
    /// flight on the blocking pool (it runs external commands and
    /// enumerates interfaces).
    identity_task: Option<JoinHandle<LocalState>>,
    /// Desktop notifications for the frontend to show (V11, Windows and Linux).
    desktop_notices: Option<UnboundedReceiver<String>>,
    /// `ROAMKEY_NO_CLIPBOARD` (L04): peers' file offers are ignored too.
    no_clipboard: bool,
    /// What the clipboard here holds as far as sharing knows, with its
    /// originator: the last local copy that was fanned out, or the last
    /// text / file offer accepted from a peer. Sent to a managed client
    /// when the pointer enters it for the first time (its sharing was
    /// held back until then, see `ClientConfig::entered`).
    last_clipboard: Option<(String, ClipboardPayload)>,
    /// The host's arrangement as last reported by the group logic; only
    /// used while this computer is the host.
    arrangement: Option<Arrangement>,
    /// What the capture task's route table was last built from.
    sent_routes: Option<RouteSource>,
    /// Parts of the arrangement the host is sending this computer.
    layout_parts: LayoutAssembler,
    /// This computer's wallpaper, whenever it changes.
    wallpaper_rx: Receiver<Option<Wallpaper>>,
    /// This computer's wallpaper picture as last read.
    own_picture: Option<Picture>,
    /// Wallpaper pictures of the other computers, while this one is the host.
    pictures: Pictures,
    /// The session on which a client last announced `CAP_WALLPAPER_V1`.
    picture_sessions: HashMap<ClientHandle, ConnectionSession>,
    /// The capabilities a client last announced, and on which session.
    client_capabilities: HashMap<ClientHandle, (ConnectionSession, u32)>,
    outdated_peers: OutdatedPeers,
    /// New versions, for this computer and the ones it controls (feature 015).
    updater: Updater,
    /// The computer whose update orders were refused last, to log it once.
    refused_orders: Option<String>,
    /// The new version takes over: leave the main loop.
    quit_for_update: bool,
}

/// What `Service::new` reads off the runtime before anything starts.
struct Startup {
    identity: LocalIdentity,
    /// `None` only when the background task failed.
    network: Option<NetworkSnapshot>,
    network_id: Option<String>,
}

/// How often this computer's name, LAN address and interfaces are
/// re-read (R03). A changed interface snapshot re-registers the mDNS
/// advertisement.
const IDENTITY_REFRESH: Duration = Duration::from_secs(5);

/// Rounds of "report the new clients / authorized list back" after
/// actions changed them, before giving up on the group settling.
const GROUP_FEEDBACK_ROUNDS: usize = 4;

/// What executing a group action requires afterwards.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
struct ActionEffects {
    /// The outgoing clients or the authorized list changed: report them.
    report: bool,
    /// A client was created, enabled or re-addressed: a host dials it.
    dial: bool,
}

fn action_effects(action: &Action) -> ActionEffects {
    let (report, dial) = match action {
        Action::Unauthorize { .. }
        | Action::Authorize { .. }
        | Action::ClaimClient { .. }
        | Action::ArrangementChanged(_)
        | Action::DeleteClient { .. } => (true, false),
        Action::SetClientActive { active, .. } => (true, *active),
        Action::CreateClient { .. } | Action::UpdateClientAddress { .. } => (true, true),
        Action::CloseIncoming { .. }
        | Action::StoreSettings(_)
        | Action::StoreArrangement(_)
        | Action::SendGroup { .. }
        | Action::ShowIdentify { .. }
        | Action::SaveConfig
        | Action::UpdateAdvert(_)
        | Action::RestartDiscoveryQuery
        | Action::Notify(_) => (false, false),
    };
    ActionEffects { report, dial }
}

/// Whether a new address list for a client must drop its live session.
///
/// Only a changed port does. The session already verified the peer's
/// certificate fingerprint when it was dialed, and the address list only
/// picks candidates for later redials. While an advertisement is being
/// re-resolved the list is briefly incomplete, so an IP missing from it is
/// no sign the session is bad. If the peer really moved, the connection
/// layer's ping timeout notices the dead path and the redial uses the new
/// list. A new port means the peer restarted or rebound, so the old session
/// is certainly dead and is dropped at once.
fn readdress_requires_reset(active: Option<SocketAddr>, new_port: u16) -> bool {
    active.is_some_and(|a| a.port() != new_port)
}

/// The connection for [`Action::CreateClient`]. That action is only
/// produced after the user allowed the computer (S02), which also agrees
/// to sharing: created as entered, without a first-entry gate (T18).
fn create_allowed_client(
    client_manager: &ClientManager,
    fingerprint: &str,
    hostname: Option<String>,
    addresses: Vec<IpAddr>,
    port: u16,
    side: Position,
) -> Option<ClientHandle> {
    client_manager.add_managed_connection(fingerprint, hostname, addresses, port, side, true)
}

/// Outgoing clients for `Input::Clients`. A managed client reports the
/// addresses taken from its advertisement, in advertised order
/// (`fixed`); the DNS and discovery results the dialer adds would
/// otherwise look like an address change on every report.
fn with_advertised_addresses(
    clients: Vec<KnownClient>,
    fixed: &HashMap<ClientHandle, Vec<IpAddr>>,
) -> Vec<KnownClient> {
    clients
        .into_iter()
        .map(|mut client| {
            if let Some(addresses) = fixed.get(&client.handle) {
                client.addresses.clone_from(addresses);
            }
            client
        })
        .collect()
}

/// The authorized list for `Input::Authorized`, in a stable order.
fn authorized_entries(keys: &HashMap<String, IncomingPeerConfig>) -> Vec<AuthorizedEntry> {
    let mut entries: Vec<AuthorizedEntry> = keys
        .iter()
        .map(|(fingerprint, peer)| AuthorizedEntry {
            fingerprint: fingerprint.clone(),
            name: peer.description.clone(),
        })
        .collect();
    entries.sort_by(|a, b| a.fingerprint.cmp(&b.fingerprint));
    entries
}

/// The key under which `fingerprint` is authorized, compared in
/// normalized form (the group logic hands out normalized fingerprints;
/// the configuration keeps whatever was written).
fn authorized_key_for(
    keys: &HashMap<String, IncomingPeerConfig>,
    fingerprint: &str,
) -> Option<String> {
    if keys.contains_key(fingerprint) {
        return Some(fingerprint.to_owned());
    }
    let wanted = normalize_fingerprint(fingerprint)?;
    keys.keys()
        .find(|key| normalize_fingerprint(key).as_deref() == Some(wanted.as_str()))
        .cloned()
}

/// Remove the authorization entry `key` (spelled as the settings list
/// shows it). `true` if the peer it names is no longer let in, judged by
/// [`is_authorized`] (the handshake's test) on what is left, so a
/// remaining entry in a spelling the handshake never accepts does not
/// keep the peer's established sessions open.
fn remove_authorized_entry(keys: &mut HashMap<String, IncomingPeerConfig>, key: &str) -> bool {
    keys.remove(key);
    !is_authorized(keys, key)
}

/// Fingerprints (normalized) that `old` let in and `new` no longer does,
/// judged by [`is_authorized`], the same test the handshake applies.
/// Sorted for a stable order.
fn revoked_fingerprints(
    old: &HashMap<String, IncomingPeerConfig>,
    new: &HashMap<String, IncomingPeerConfig>,
) -> Vec<String> {
    let mut revoked: Vec<String> = old
        .keys()
        .filter_map(|key| normalize_fingerprint(key))
        .filter(|fp| is_authorized(old, fp) && !is_authorized(new, fp))
        .collect();
    revoked.sort();
    revoked.dedup();
    revoked
}

/// Established incoming sessions by address, turned into the group's
/// per-peer connect / disconnect inputs. Only real session ends count:
/// the "not responding" pseudo-disconnect after an idle second keeps
/// the session and is not reported here.
#[derive(Debug, Default)]
struct IncomingPeers(HashMap<SocketAddr, (ListenerSession, String)>);

impl IncomingPeers {
    fn connected(
        &mut self,
        addr: SocketAddr,
        session: ListenerSession,
        fingerprint: &str,
    ) -> Vec<Input> {
        let connected = Input::IncomingConnected {
            fingerprint: fingerprint.to_owned(),
        };
        match self.0.insert(addr, (session, fingerprint.to_owned())) {
            // A new generation from the same peer replaces the old one.
            Some((_, previous)) if previous == fingerprint => Vec::new(),
            Some((_, previous)) => vec![
                Input::IncomingDisconnected {
                    fingerprint: previous,
                },
                connected,
            ],
            None => vec![connected],
        }
    }

    /// Addresses of the sessions from the peer with fingerprint
    /// `fingerprint` (normalized).
    fn addresses_of(&self, fingerprint: &str) -> Vec<SocketAddr> {
        self.0
            .iter()
            .filter(|(_, (_, fp))| normalize_fingerprint(fp).as_deref() == Some(fingerprint))
            .map(|(addr, _)| *addr)
            .collect()
    }

    /// Fingerprints of the peers with at least one session.
    fn fingerprints(&self) -> impl Iterator<Item = &str> {
        self.0.values().map(|(_, fingerprint)| fingerprint.as_str())
    }

    fn disconnected(&mut self, addr: SocketAddr, session: ListenerSession) -> Option<Input> {
        match self.0.get(&addr) {
            Some((current, _)) if *current == session => self
                .0
                .remove(&addr)
                .map(|(_, fingerprint)| Input::IncomingDisconnected { fingerprint }),
            _ => None,
        }
    }
}

/// Pull the advertisement content out of the first tick's actions so
/// discovery can start with it (see `Service::new`).
fn take_advert(actions: &mut Vec<Action>) -> Option<AdvertContent> {
    let mut content = None;
    actions.retain(|action| match action {
        Action::UpdateAdvert(c) => {
            content = Some(c.clone());
            false
        }
        _ => true,
    });
    content
}

/// Hello capabilities as [`Input::PeerCaps`] wants them: `(grid, group)`.
fn group_caps(capabilities: u32) -> (bool, bool) {
    const GRID: u32 = CAP_ATOMIC_HANDOVER | CAP_TRANSACTIONAL_HANDOVER | CAP_GRID_V1;
    (
        capabilities & GRID == GRID,
        capabilities & CAP_GROUP_V1 != 0,
    )
}

/// The kind of session a group frame leaves on: what a host sends goes
/// over the session it dialed, what a member sends goes back over the one
/// its host dialed. Decided by the frame, not by the current role: both
/// change sides in the middle of a hand-over.
fn group_frame_session(msg: &ProtoEvent) -> GroupVia {
    match msg {
        ProtoEvent::GroupControl(GroupControl { op, .. }) => match op {
            GroupOp::LayoutAck { .. }
            | GroupOp::TakeoverRequest
            | GroupOp::TakeoverGrantAck
            | GroupOp::OwnerTransferAck
            | GroupOp::DismissAck => GroupVia::Listen,
            GroupOp::Identify { .. }
            | GroupOp::TakeoverGrant { .. }
            | GroupOp::TakeoverDeny { .. }
            | GroupOp::OwnerTransfer { .. }
            | GroupOp::Dismiss { .. } => GroupVia::Dial,
        },
        ProtoEvent::UpdateReport(_) => GroupVia::Listen,
        _ => GroupVia::Dial,
    }
}

/// S06: whether a group frame from `from` (certificate fingerprint of an
/// incoming session) may reach the group logic. Only the host this
/// computer belongs to may send any; a computer that just took over as
/// host still accepts repeated grants from the former one.
fn accepts_host_frame(
    role: Role,
    owner: Option<&str>,
    handover_from: Option<&str>,
    from: &str,
    msg: &ProtoEvent,
) -> bool {
    if role != Role::Host {
        return owner == Some(from);
    }
    let grant = matches!(
        msg,
        ProtoEvent::GroupControl(GroupControl {
            op: GroupOp::TakeoverGrant { .. },
            ..
        })
    );
    grant && handover_from == Some(from)
}

/// S07: whether a group frame received on a dialed session may reach the
/// group logic (or the updates): a control frame or a report about updates
/// from a computer of the group. The session's
/// certificate was checked against the client's configured fingerprint
/// (S03), so a client without one (`None`) is not verified.
fn accepts_member_frame(
    configured: Option<&str>,
    has_member: impl FnOnce(&str) -> bool,
    msg: &ProtoEvent,
) -> bool {
    matches!(
        msg,
        ProtoEvent::GroupControl(_) | ProtoEvent::UpdateReport(_)
    ) && configured.is_some_and(has_member)
}

/// Puts the parts of a pushed arrangement together (contracts 5.4).
#[derive(Debug, Default)]
struct LayoutAssembler {
    /// Sender and first part received; its `entries` are unused.
    head: Option<(String, GroupLayoutPart)>,
    parts: BTreeMap<u16, Vec<GroupLayoutEntry>>,
}

impl LayoutAssembler {
    /// Add `part` from `from`. Returns the whole arrangement as a single
    /// part once complete. Parts of a newer version (or of another sender)
    /// drop an unfinished older one; older parts are ignored.
    fn add(&mut self, from: &str, part: GroupLayoutPart) -> Option<GroupLayoutPart> {
        let same = self.head.as_ref().is_some_and(|(sender, head)| {
            sender == from
                && (head.epoch, head.seq, head.parts, head.host_fp)
                    == (part.epoch, part.seq, part.parts, part.host_fp)
        });
        if !same {
            let older = self.head.as_ref().is_some_and(|(sender, head)| {
                sender == from && (part.epoch, part.seq) < (head.epoch, head.seq)
            });
            if older {
                log::debug!("ignoring a part of an older arrangement from {from}");
                return None;
            }
            self.parts.clear();
            let head = GroupLayoutPart {
                entries: Vec::new(),
                ..part.clone()
            };
            self.head = Some((from.to_owned(), head));
        }
        let total = usize::from(part.parts);
        self.parts.insert(part.part, part.entries);
        if self.parts.len() < total {
            return None;
        }
        let (_, head) = self.head.take()?;
        let entries = std::mem::take(&mut self.parts)
            .into_values()
            .flatten()
            .collect();
        Some(GroupLayoutPart {
            part: 0,
            parts: 1,
            entries,
            ..head
        })
    }

    /// The session of `from` ended.
    fn forget(&mut self, from: &str) {
        if self.head.as_ref().is_some_and(|(sender, _)| sender == from) {
            *self = Self::default();
        }
    }
}

/// What the capture task's route table depends on. A computer going on- or
/// offline changes the exits of the others, so it counts too.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
struct RouteSource {
    /// Clients with their cell, by handle.
    cells: Vec<(ClientHandle, Cell)>,
    /// Those that are enabled and connected.
    online: Vec<ClientHandle>,
}

impl RouteSource {
    fn new(arrangement: &Arrangement, clients: &[KnownClient]) -> Self {
        let mut cells: Vec<(ClientHandle, Cell)> = clients
            .iter()
            .filter_map(|c| Some((c.handle, arrangement.get(&group::client_key(c))?)))
            .collect();
        cells.sort_by_key(|(handle, _)| *handle);
        let online = cells
            .iter()
            .map(|(handle, _)| *handle)
            .filter(|h| {
                clients
                    .iter()
                    .any(|c| c.handle == *h && c.active && c.connected)
            })
            .collect();
        Self { cells, online }
    }

    fn table(&self) -> RouteTable {
        RouteTable::from_cells(self.cells.iter().copied())
    }

    /// The host's own barriers: for each side the nearest online computer
    /// in a straight line, skipping offline ones (T2).
    fn host_barriers(&self) -> Vec<(ClientHandle, Position)> {
        let table = self.table();
        let online = |handle| self.online.contains(&handle);
        ALL_SIDES
            .into_iter()
            .filter_map(|side| match table.neighbor(Node::Host, side, &online) {
                Some(Node::Peer(handle)) => Some((handle, side)),
                _ => None,
            })
            .collect()
    }
}

/// Barriers of a computer that is not a host: every enabled client on its
/// configured side, connected or not (dialed on first use), one per side.
fn plain_barriers(clients: &[KnownClient]) -> Vec<(ClientHandle, Position)> {
    ALL_SIDES
        .into_iter()
        .filter_map(|side| {
            clients
                .iter()
                .filter(|c| c.active && c.side == side)
                .map(|c| (c.handle, side))
                .min_by_key(|(handle, _)| *handle)
        })
        .collect()
}

/// Entries to remove and to add to get from `current` to `wanted`.
fn list_changes<T: Copy + PartialEq>(current: &[T], wanted: &[T]) -> (Vec<T>, Vec<T>) {
    let missing_in = |from: &[T], other: &[T]| {
        from.iter()
            .copied()
            .filter(|entry| !other.contains(entry))
            .collect()
    };
    (missing_in(current, wanted), missing_in(wanted, current))
}

/// The barriers an incoming crossing needs here (data-model 3.4). With a
/// grid peer they follow the exits it sent and nothing else (none yet: they
/// come with `ExitEdgesChanged`); otherwise the pointer returns through the
/// side it came in.
fn entry_barriers(
    grid: bool,
    entry: Position,
    exits: Option<&ExitSpec>,
) -> Vec<(Position, BarrierKind)> {
    if grid {
        exits.map(plan_barriers).unwrap_or_default()
    } else {
        vec![(entry, BarrierKind::Return)]
    }
}

/// Watch the wallpaper in a task of its own: looking it up belongs on this
/// (the main) thread on macOS, but reading and decoding it takes too long
/// to await in the main loop. Must be called within the `LocalSet`.
fn watch_wallpaper() -> Receiver<Option<Wallpaper>> {
    let (tx, rx) = channel();
    tokio::task::spawn_local(async move {
        let mut watcher = WallpaperWatcher::new();
        loop {
            if let Some(wallpaper) = watcher.poll().await {
                if tx.send(wallpaper).is_err() {
                    return;
                }
            }
            tokio::time::sleep(wallpaper::POLL_INTERVAL).await;
        }
    });
    rx
}

/// Consecutive probe observations a faster candidate must win before
/// `Fastest` mode actually switches to it. With the ~5 s probe cadence
/// this is ~15 s of sustained advantage — long enough that a transient
/// latency dip never causes a flap.
const FASTEST_UPGRADE_STREAK: u8 = 3;

/// Minimum time between two `Fastest`-mode interface switches of the
/// same client. Each switch drops the live connection, so two paths
/// that keep overtaking each other must not make it flap.
const FASTEST_SWITCH_COOLDOWN: Duration = Duration::from_secs(5 * 60);

/// How long after `ClientEntered` the pointer is still assumed to be on
/// that client when nothing visible to the service ended the capture.
/// Capture does not report a plain release (pointer pushed back, release
/// bind), so without this cap such a release would block `Fastest`
/// switches for good. Erring long only delays an upgrade; erring short
/// lets a switch bounce the pointer out of a client still in use.
const CAPTURE_TARGET_MAX_AGE: Duration = Duration::from_secs(60 * 60);

/// Where capture last entered: the client, the transport session that
/// was current then, and when.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct CaptureTarget {
    handle: ClientHandle,
    session: Option<ConnectionSession>,
    since: Instant,
}

/// Whether the pointer should be treated as being on `handle` now.
/// `current_session` is the client's transport session right now: capture
/// releases whenever the session it entered on closes or is replaced (or
/// reports [`ICaptureEvent::ControlResumed`]), so a different (or no) session
/// means the pointer has left. Past
/// [`CAPTURE_TARGET_MAX_AGE`] the entry is presumed released.
fn pointer_on_client(
    target: Option<&CaptureTarget>,
    handle: ClientHandle,
    current_session: Option<ConnectionSession>,
    now: Instant,
) -> bool {
    target.is_some_and(|t| {
        t.handle == handle
            && t.session.is_some()
            && t.session == current_session
            && now.saturating_duration_since(t.since) < CAPTURE_TARGET_MAX_AGE
    })
}

/// Whether `Fastest` mode may tear down a client's connection now: never
/// while the pointer is on that client (the reset releases capture and
/// throws the pointer back), and not within [`FASTEST_SWITCH_COOLDOWN`]
/// of its previous switch.
fn fastest_switch_allowed(
    on_this_client: bool,
    last_switch: Option<Instant>,
    now: Instant,
) -> bool {
    !on_this_client
        && last_switch.is_none_or(|t| now.saturating_duration_since(t) >= FASTEST_SWITCH_COOLDOWN)
}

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

/// The outgoing client a capture event says the pointer has really
/// entered. Only `ClientEntered` counts: capture sends it after the
/// client's session has passed the Hello negotiation and become the
/// active session. `CaptureBegin` is sent before that check, and a
/// session whose Hello never arrives releases the capture right after
/// it without sending any input, so a peer that withholds its Hello
/// must not open the first-entry gate with it. Incoming peers' return
/// edges are not clients (their handles are never in the client
/// manager), so they yield nothing further on.
fn entered_client(event: &ICaptureEvent) -> Option<ClientHandle> {
    match event {
        ICaptureEvent::ClientEntered(handle) => Some(*handle),
        _ => None,
    }
}

/// Lift the first-entry wait of `handle` when the pointer enters it with
/// its session up (`session_up`, only asked for a waiting client).
/// `true` exactly once per managed client: the caller then saves the
/// configuration and sends the current clipboard.
fn pass_entry_gate(
    client_manager: &ClientManager,
    handle: ClientHandle,
    session_up: impl FnOnce() -> bool,
) -> bool {
    client_manager.awaits_first_entry(handle) && session_up() && client_manager.mark_entered(handle)
}

/// Why the clipboard held here is not sent to a client entered for the
/// first time, or `None` to send it. `allowed`: the client is a send
/// target for this content type. An offer must still be served
/// here (`knows`); content is never sent back to the peer it came from.
fn catch_up_skip_reason(
    content: &ClipboardPayload,
    from_fingerprint: &str,
    peer_fingerprint: Option<&str>,
    allowed: bool,
    knows: impl FnOnce(u64) -> bool,
) -> Option<&'static str> {
    if !allowed {
        return Some("its sharing switch for this content is off");
    }
    let same_peer = peer_fingerprint
        .and_then(normalize_fingerprint)
        .is_some_and(|peer| normalize_fingerprint(from_fingerprint) == Some(peer));
    if same_peer {
        return Some("it came from that computer");
    }
    match content {
        ClipboardPayload::Text(_) => None,
        ClipboardPayload::TextOffer(TextOffer { id, .. })
        | ClipboardPayload::ImageOffer(ImageOffer { id, .. })
        | ClipboardPayload::FileOffer(FileOffer { id, .. }) => {
            (!knows(*id)).then_some("the offer is no longer available")
        }
        ClipboardPayload::FilePull { .. } => Some("a file pull is not clipboard content"),
    }
}

fn clipboard_hash(content: &ClipboardPayload) -> u64 {
    let mut hasher = DefaultHasher::new();
    match content {
        ClipboardPayload::Text(text) => text.hash(&mut hasher),
        // Offer ids are unique per copy.
        ClipboardPayload::TextOffer(offer) => ("text", offer.id).hash(&mut hasher),
        ClipboardPayload::ImageOffer(offer) => ("image", offer.id).hash(&mut hasher),
        ClipboardPayload::FileOffer(offer) => ("files", offer.id).hash(&mut hasher),
        ClipboardPayload::FilePull { offer_id, token } => {
            ("pull", offer_id, token).hash(&mut hasher)
        }
    }
    hasher.finish()
}

/// Computers the user was told about because they can't take the long text
/// copied last. It is announced several times, but told once.
#[derive(Debug, Default)]
struct OutdatedPeers {
    offer_id: u64,
    told: HashSet<String>,
}

impl OutdatedPeers {
    /// `true` the first time for this text and computer.
    fn first(&mut self, offer_id: u64, fingerprint: &str) -> bool {
        if self.offer_id != offer_id {
            self.offer_id = offer_id;
            self.told.clear();
        }
        let key = normalize_fingerprint(fingerprint).unwrap_or_else(|| fingerprint.to_owned());
        self.told.insert(key)
    }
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
    #[cfg(any(target_os = "macos", windows))]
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
#[cfg(any(target_os = "macos", windows))]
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
#[cfg(any(target_os = "macos", windows))]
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
        ClipboardPayload::TextOffer(offer) => offer.to_string(),
        ClipboardPayload::ImageOffer(offer) => offer.to_string(),
        ClipboardPayload::FileOffer(offer) => offer.to_string(),
        ClipboardPayload::FilePull { offer_id, .. } => format!("pull {offer_id:016x}"),
    }
}

#[derive(Debug)]
struct Incoming {
    fingerprint: String,
    addr: SocketAddr,
    session: ListenerSession,
    /// Side the pointer came in through.
    pos: Position,
    barriers: Vec<IncomingBarrier>,
}

/// A barrier on this computer for a crossing by an incoming peer.
#[derive(Clone, Copy, Debug)]
struct IncomingBarrier {
    handle: ClientHandle,
    side: Position,
    kind: BarrierKind,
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

fn update_settings(config: &Config) -> UpdateSettings {
    UpdateSettings {
        auto_check: config.update_check(),
        skip: config.update_skip(),
    }
}

/// Unix seconds.
fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs())
}

/// The stored `ui_language`; an unknown one counts as following the system.
fn ui_language_choice(value: Option<&str>) -> Choice {
    let choice = Choice::from_config(value);
    if let (Some(value), Choice::System) = (value, choice) {
        log::warn!("unknown ui_language {value:?} in the configuration; following the system");
    }
    choice
}

impl Service {
    pub async fn new(mut config: Config) -> Result<Self, ServiceError> {
        roamkey_i18n::init(ui_language_choice(config.ui_language().as_deref()), None);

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
        let incoming_closer = listener.closer();
        // Upgrade a host configuration without an arrangement, once, before
        // anything reads the clients. After the listeners exist, so a second
        // instance never touches the file.
        if config.migrate_legacy_arrangement(&public_key_fingerprint) {
            log::info!("built the arrangement from the connections' positions");
            if let Err(e) = config.write_back().await {
                log::warn!("failed to write config: {e}");
            }
        }
        let client_manager = ClientManager::default();
        for client in config.clients() {
            client_manager.add_with_config(client);
        }
        // Check the login item against the stored setting on every start.
        // Done here, after both listeners exist (a second instance or a
        // busy port fails above and leaves the item alone) and before the
        // capture task is spawned, so this await cannot delay anything
        // that is already running concurrently (see `run()`).
        Self::apply_launch_at_login(config.launch_at_login()).await;
        // What is known about new versions, and what became of an update that
        // was being installed. For the same reason here: this reads files.
        let store = Store::new(config.config_path().parent().unwrap_or(Path::new(".")));
        let updater = Updater::new(
            System::new(store),
            Version::current(),
            update_settings(&config),
            Clock {
                ms: 0,
                unix: unix_now(),
            },
        )
        .await;
        // Same reason: read the computer name, LAN address, interfaces and
        // network fingerprint before the capture task exists, off the
        // runtime thread (each interface query can take about a second
        // on some Windows machines).
        let Startup {
            identity: local_identity,
            network,
            network_id: current_network,
        } = Self::read_startup_network(public_key_fingerprint.clone()).await;
        let mut group = GroupState::with_store(
            local_identity.clone(),
            config.group_settings(),
            config.group_store(),
            authorized_entries(&authorized_keys.read().expect("lock")),
            Self::group_clients(&client_manager),
        );
        let group_epoch = Instant::now();
        let mut group_startup = group.handle(Input::Tick, 0);
        let advert_content = take_advert(&mut group_startup);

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
        // Created inert and enabled once the version-1 content and the
        // first interface snapshot are set, so the first announcement
        // already carries them instead of a legacy one that is replaced
        // (and withdrawn) right after. Without a snapshot (its task
        // failed) the first registration follows the next identity
        // refresh.
        let mut discovery = Discovery::new(port, primary_cache.clone(), discovery_event_tx);
        if let Some(content) = advert_content.as_ref() {
            discovery.set_advert(&local_identity, content);
        }
        if let Some(network) = network {
            discovery.set_network(network);
        }
        if config.mdns_discovery() {
            discovery.set_enabled(true);
        } else {
            log::info!("mdns discovery disabled by config");
        }
        // Resolve the lock (if any) for the network we boot on, before
        // the first dial, so a locked client connects on the right
        // interface immediately.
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
        let fingerprint = public_key_fingerprint.clone();
        let is_long = move |text: &str| !clipboard_text_fits(&fingerprint, text);
        let clipboard_monitor =
            match ClipboardMonitor::with_suppression(clipboard_suppression.clone(), is_long) {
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
        let file_transfer = FileTransfer::new(
            cert.clone(),
            authorized_keys.clone(),
            port,
            TextClipboard::new(clipboard_sink, clipboard_monitor.as_ref()),
        );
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
            incoming: Default::default(),
            remote_host_states: Default::default(),
            next_trigger_handle: 0,
            discovery,
            discovery_event_rx,
            current_network,
            conn: conn_for_service,
            clipboard_monitor,
            recent_forwarded: HashMap::new(),
            clipboard_suppression,
            fastest_streak: HashMap::new(),
            fastest_last_switch: HashMap::new(),
            capture_target: None,
            incoming_file_transfer: IncomingFileSupport::default(),
            group,
            group_epoch,
            group_startup,
            requery: RequeryAfterGone::default(),
            incoming_peers: IncomingPeers::default(),
            incoming_closer,
            local_identity,
            advert_content,
            identity_task: None,
            desktop_notices: desktop_notices(),
            no_clipboard: input_emulation::clipboard::clipboard_disabled_by_env(),
            last_clipboard: None,
            arrangement: None,
            sent_routes: None,
            layout_parts: LayoutAssembler::default(),
            wallpaper_rx: watch_wallpaper(),
            own_picture: None,
            pictures: Pictures::default(),
            picture_sessions: HashMap::new(),
            client_capabilities: HashMap::new(),
            outdated_peers: OutdatedPeers::default(),
            updater,
            refused_orders: None,
            quit_for_update: false,
        };
        Ok(service)
    }

    /// This computer's identity, interface snapshot and network
    /// fingerprint, read off the async runtime.
    async fn read_startup_network(fingerprint: String) -> Startup {
        let fallback = Startup {
            identity: LocalIdentity {
                name: String::new(),
                address: None,
                fingerprint: fingerprint.clone(),
                os: identity::local_os(),
                wallpaper: None,
            },
            network: None,
            network_id: None,
        };
        match identity::spawn_local_state(fingerprint).await {
            Ok(state) => Startup {
                identity: state.identity,
                network: Some(state.network),
                network_id: state.network_id,
            },
            Err(e) => {
                log::warn!("could not read the computer name and address: {e}");
                fallback
            }
        }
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
        // Also hands the capture task its first (possibly empty) route
        // table: grid peers only get return barriers from the exits sent
        // along with one, whatever this computer's role.
        self.sync_barriers();

        // Periodic discovery housekeeping. Interface changes (e.g. user
        // switches off Wi-Fi and the Mac falls back to Ethernet) and
        // network changes reach the advertisement and the per-network
        // locks through the 5 s identity refresh, which reads the
        // interface snapshot and the network fingerprint off the
        // runtime; this tick only retries a registration from that
        // snapshot (no system query). `Skip` so a long suspend doesn't
        // backlog-burst on resume.
        let mut discovery_refresh_tick = tokio::time::interval(Duration::from_secs(30));
        discovery_refresh_tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        // skip the immediate-fire of the first tick — Discovery
        // already published once at startup
        discovery_refresh_tick.tick().await;
        // Group clock. Its first tick completes at once, inside the loop;
        // the startup actions computed in `new()` run on whichever comes
        // first, that tick or any other group input (`run_group_startup`).
        let mut group_tick = tokio::time::interval(Duration::from_millis(TICK_INTERVAL_MS));
        group_tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        // The identity was read in `new()`; the first refresh is due later.
        let mut identity_tick = tokio::time::interval_at(
            tokio::time::Instant::now() + IDENTITY_REFRESH,
            IDENTITY_REFRESH,
        );
        identity_tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        // Created once, outside the loop (see `ShutdownSignal`).
        let mut shutdown = ShutdownSignal::new()?;

        loop {
            tokio::select! {
                request = self.frontend_listener.next() => self.handle_frontend_request(request).await,
                _ = self.frontend_event_pending.notified() => self.handle_frontend_pending(),
                event = self.emulation.event() => self.handle_emulation_event(event).await,
                event = self.capture.event() => match event {
                    ICaptureEvent::ClientClipboard { handle, addr, from_fingerprint, content } => {
                        self.handle_client_clipboard(handle, addr, from_fingerprint, content).await
                    }
                    ICaptureEvent::Group { handle, msg } => {
                        self.on_member_frame(handle, msg).await
                    }
                    ICaptureEvent::PeerCaps { handle, capabilities } => {
                        self.note_picture_support(handle, capabilities);
                        if let Some(session) = self.conn.current_session(handle) {
                            self.client_capabilities.insert(handle, (session, capabilities));
                        }
                        if let Some(fingerprint) = self.verified_fingerprint(handle) {
                            self.on_peer_caps(fingerprint, capabilities).await;
                        }
                    }
                    ICaptureEvent::PeerCommitUpdated(handle) => {
                        self.broadcast_client(handle);
                        self.report_clients().await;
                    }
                    #[cfg(any(target_os = "macos", windows))]
                    ICaptureEvent::FileDrop{files,target}=>self.drop_files(files,target).await,
                    event => {
                        let entered = entered_client(&event);
                        self.handle_capture_event(event);
                        if let Some(handle) = entered {
                            self.on_client_entry(handle).await;
                        }
                    }
                },
                event = self.resolver.event() => self.handle_resolver_event(event),
                result = self.latency.event() => self.handle_probe_result(result).await,
                event = recv_discovery(&mut self.discovery_event_rx) => {
                    self.handle_discovery_event(event).await
                }
                _ = self.config.changed() => self.handle_config_change().await,
                _ = discovery_refresh_tick.tick() => self.on_discovery_refresh(),
                event = recv_clipboard(&mut self.clipboard_monitor) => {
                    self.handle_local_clipboard_event(event).await;
                }
                event = self.file_transfer.event() => self.handle_transfer_event(event).await,
                _ = group_tick.tick() => self.on_group_tick().await,
                _ = identity_tick.tick() => self.start_identity_refresh(),
                identity = recv_identity(&mut self.identity_task) => {
                    self.on_local_identity(identity).await
                }
                text = recv_desktop_notice(&mut self.desktop_notices) => {
                    self.on_desktop_notice(text)
                }
                wallpaper = recv_wallpaper(&mut self.wallpaper_rx) => {
                    self.on_wallpaper(wallpaper).await
                }
                handle = self.conn.fingerprint_mismatch() => {
                    self.group_input(Input::ClientFingerprintMismatch { handle }).await
                }
                event = self.updater.event() => {
                    self.updater.on_event(event, self.clock());
                    self.run_updates().await;
                }
                result = shutdown.recv() => break result?,
            }
            if self.quit_for_update {
                break;
            }
        }

        log::info!("terminating service ...");
        // First, so that they have time to clean up.
        #[cfg(target_os = "macos")]
        self.file_transfer.cancel_transfers();
        log::debug!("terminating capture ...");
        self.capture.terminate().await;
        log::debug!("terminating emulation ...");
        self.emulation.terminate().await;
        log::debug!("terminating dns resolver ...");
        self.resolver.terminate().await;
        log::debug!("terminating latency prober ...");
        self.latency.terminate().await;
        // Not earlier: on Windows the frontend ends this process with it.
        if self.quit_for_update {
            self.handle_frontend_pending();
            self.frontend_listener
                .broadcast(FrontendEvent::QuitForUpdate);
        }
        // Events sent just before the stop signal still reach the frontends.
        self.frontend_listener
            .flush(Duration::from_millis(500))
            .await;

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
                self.set_client_active(handle, active).await;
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
                self.report_clients().await;
            }
            FrontendRequest::EnableCapture => {
                // Re-enabling releases an active capture.
                self.capture_target = None;
                self.capture.reenable()
            }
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
            // On a host this moves the computer in the arrangement (T12),
            // see the last arm.
            FrontendRequest::UpdatePosition(handle, pos) if self.group.role() != Role::Host => {
                self.update_pos(handle, pos);
                self.save_config().await;
            }
            FrontendRequest::ResolveDns(handle) => self.resolve(handle),
            FrontendRequest::Sync => self.sync_frontend(),
            FrontendRequest::RemoveAuthorizedKey(key) => {
                let lost_access = self.remove_authorized_key(key.clone());
                self.save_config().await;
                // Like a disconnect: what the peer already has open ends
                // now, not when it next drops on its own.
                if lost_access {
                    self.revoke_access(&key).await;
                }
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
                if !enabled {
                    self.requery.cancel();
                }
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
                // The network fingerprint is the one read by the latest
                // identity refresh (at most `IDENTITY_REFRESH` old); it is
                // never queried here, on the runtime thread. A refresh is
                // started so a network change is picked up promptly.
                self.start_identity_refresh();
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
                // The cached network fingerprint (see SetConnectionMode).
                // When it is unknown the lock cannot be scoped: refuse, as
                // before, and let the started refresh fill it in for a
                // retry.
                self.start_identity_refresh();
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
            FrontendRequest::SetUiLanguage(value) => {
                self.stage_config(self.group.settings().clone());
                if let Err(e) = self.config.save_ui_language(value.as_deref()).await {
                    log::warn!("could not save the language: {e}");
                }
                // The previous one if saving failed.
                self.apply_ui_language();
                self.notify_frontend(FrontendEvent::UiLanguage {
                    language: self.config.ui_language(),
                    answer: true,
                });
            }
            FrontendRequest::CheckForUpdate => {
                self.updater.check_now(self.clock());
                self.run_updates().await;
            }
            FrontendRequest::StartUpdate { version } => {
                let situation = self.update_situation();
                self.updater.start(&version, situation, self.clock());
                self.run_updates().await;
            }
            FrontendRequest::RetryUpdate => {
                self.updater.retry(self.clock());
                self.run_updates().await;
            }
            FrontendRequest::UpdateWithoutFailed => {
                self.updater.without_failed(self.clock());
                self.run_updates().await;
            }
            FrontendRequest::CancelUpdate => {
                self.updater.cancel(self.clock());
                self.run_updates().await;
            }
            FrontendRequest::DismissUpdateResult => {
                self.updater.dismiss(self.clock());
                self.run_updates().await;
            }
            FrontendRequest::SkipUpdate { version } => {
                self.config.set_update_skip(Some(&version));
                self.apply_update_settings().await;
                self.save_config().await;
            }
            FrontendRequest::SetUpdateCheck(enabled) => {
                self.config.set_update_check(enabled);
                self.apply_update_settings().await;
                self.save_config().await;
            }
            FrontendRequest::UpdateSeen { version } => self.updater.seen(&version),
            // Everything else is a host/member request (Q01–Q15, and
            // `UpdatePosition` on a host) for the group logic.
            request => match GroupRequest::from_frontend(&request) {
                Some(group_request) => {
                    self.group_input(Input::Request(group_request)).await;
                    if let FrontendRequest::UpdatePosition(handle, _) = request {
                        // Answered even when nothing moved.
                        self.broadcast_client(handle);
                    }
                }
                None => log::warn!("unhandled frontend request: {request:?}"),
            },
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

    /// Use the configured language for this process' notifications.
    fn apply_ui_language(&self) {
        let choice = ui_language_choice(self.config.ui_language().as_deref());
        if roamkey_i18n::set_choice(choice) {
            log::info!("language is now {}", roamkey_i18n::current_language().tag());
        }
    }

    /// Human-readable name of a peer for notices: its authorization
    /// description or hostname, an outgoing client's hostname, else the
    /// address it talks to us from.
    fn peer_display_name(&self, fingerprint: &str, addr: Option<SocketAddr>) -> String {
        self.known_name(fingerprint)
            .or_else(|| addr.map(|a| a.ip().to_string()))
            .unwrap_or_else(|| fingerprint[..fingerprint.len().min(8)].to_owned())
    }

    /// Name of the computer with the certificate `fingerprint`, if this one
    /// has a connection with it.
    fn known_name(&self, fingerprint: &str) -> Option<String> {
        if let Some(peer) = self.authorized_keys.read().expect("lock").get(fingerprint) {
            if !peer.description.trim().is_empty() {
                return Some(peer.description.clone());
            }
            if let Some(host) = peer.last_hostname.clone() {
                return Some(host);
            }
        }
        self.client_manager
            .registered_clients()
            .into_iter()
            .find(|h| self.client_manager.peer_fingerprint(*h).as_deref() == Some(fingerprint))
            .and_then(|h| self.client_manager.get_hostname(h))
    }

    /// Name of an outgoing client for notices; empty if it has none, which
    /// the notices put into words.
    fn client_display_name(&self, handle: ClientHandle) -> String {
        self.client_manager
            .get_hostname(handle)
            .or_else(|| {
                self.client_manager
                    .active_addr(handle)
                    .map(|a| a.ip().to_string())
            })
            .unwrap_or_default()
    }

    async fn save_config(&mut self) {
        self.stage_config(self.group.settings().clone());
        if let Err(e) = self.config.write_back().await {
            log::warn!("failed to write config: {e}");
        }
    }

    /// Put the clients, the authorized list and then the group settings
    /// into the configuration, without writing it. In this order:
    /// whether `role` is written depends on what the clients and the
    /// authorized list imply.
    fn stage_config(&mut self, settings: GroupSettings) {
        let clients = self.client_manager.get_client_states();
        let clients = clients
            .into_iter()
            .map(|(handle, c, s)| ConfigClient {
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
                fingerprint: c.fingerprint,
                managed: c.managed,
                entered: c.entered,
                cell: self.client_manager.cell(handle),
            })
            .collect();
        self.config.set_clients(clients);
        let authorized_keys = self.authorized_keys.read().expect("lock").clone();
        self.config.set_authorized_keys(authorized_keys);
        self.config.set_group_settings(settings);
    }

    async fn handle_config_change(&mut self) {
        self.apply_ui_language();
        // Last one first, so the reused handles come back in file order and
        // connections without a fingerprint keep their key.
        for h in self.client_manager.registered_clients().into_iter().rev() {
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
        self.sync_barriers();
        let release_bind = self.config.release_bind();
        self.capture.set_release_bind(release_bind);
        let release_threshold = self.config.release_threshold_px();
        self.capture.set_release_threshold(release_threshold);
        self.notify_frontend(FrontendEvent::ReleaseThreshold(release_threshold));
        let authorized_keys = self.config.authorized_fingerprints();
        let revoked = revoked_fingerprints(
            &self.authorized_keys.read().expect("lock"),
            &authorized_keys,
        );
        self.authorized_keys
            .write()
            .unwrap()
            .clone_from(&authorized_keys);
        self.emulation.set_incoming_peers(authorized_keys);
        // Removed from the file: end what those peers have open, as when
        // removed in the settings.
        for fingerprint in revoked {
            self.revoke_access(&fingerprint).await;
        }
        self.apply_update_settings().await;
        self.sync_frontend();
    }

    fn handle_frontend_pending(&mut self) {
        while let Some(event) = self.pending_frontend_events.pop_front() {
            self.frontend_listener.broadcast(event);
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
                exits,
                grid,
            } => {
                let barriers = entry_barriers(grid, pos, exits.as_ref());
                log::info!("entered by {addr} from the {pos}; barriers: {barriers:?}");
                self.enter_incoming(addr, session, pos, fingerprint, &barriers);
            }
            EmulationEvent::Disconnected {
                addr,
                session,
                fingerprint,
            } => {
                // Without a fingerprint it is the "not responding" release,
                // not the end of the session.
                if let Some(fingerprint) = &fingerprint {
                    if let Some(fp) = normalize_fingerprint(fingerprint) {
                        self.layout_parts.forget(&fp);
                    }
                    if let Some(input) = self.incoming_peers.disconnected(addr, session) {
                        // First: the wallpaper is only for connected peers.
                        self.file_transfer
                            .set_connected_peers(self.incoming_peers.fingerprints());
                        self.group_input(input).await;
                    }
                }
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
                // An incoming peer is taking the pointer over.
                self.capture_target = None;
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
                let inputs = self.incoming_peers.connected(addr, session, &fingerprint);
                self.file_transfer
                    .set_connected_peers(self.incoming_peers.fingerprints());
                for input in inputs {
                    self.group_input(input).await;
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
                    let event = self
                        .incoming_file_transfer
                        .hello(fingerprint.clone(), capabilities);
                    self.notify_frontend(event);
                    self.on_peer_caps(fingerprint, capabilities).await;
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
            #[cfg(any(target_os = "macos", windows))]
            EmulationEvent::FileDrop {
                addr,
                session,
                offer_id,
            } => {
                let fingerprint = self.incoming.get(&addr).map(|p| p.fingerprint.clone());
                let name = fingerprint
                    .as_ref()
                    .map(|fp| self.peer_display_name(fp, Some(addr)))
                    .unwrap_or_default();
                let connected = self
                    .incoming
                    .get(&addr)
                    .is_some_and(|p| p.session == session);
                let allowed = fingerprint.as_ref().is_some_and(|fp| {
                    let keys = self.authorized_keys.read().unwrap();
                    keys.get(fp).is_some_and(|p| p.file_receive)
                });
                if connected && allowed {
                    let upstream = Upstream::Incoming { addr };
                    self.file_transfer
                        .receive_drop(offer_id, upstream, fingerprint, None, name);
                } else {
                    self.file_transfer.drop_refused(connected, name);
                }
            }
            EmulationEvent::ClipboardReceived {
                addr,
                peer,
                from_fingerprint,
                content,
            } => {
                self.handle_clipboard_received(addr, peer, from_fingerprint, content)
                    .await;
            }
            EmulationEvent::TextPeerOutdated {
                addr,
                fingerprint,
                offer_id,
            } => {
                let name = self.peer_display_name(&fingerprint, Some(addr));
                self.on_text_peer_outdated(offer_id, &fingerprint, name);
            }
            EmulationEvent::ExitEdgesChanged {
                addr,
                session,
                exits,
            } => {
                self.change_exits(addr, session, &exits);
            }
            EmulationEvent::Group {
                addr,
                session,
                fingerprint,
                msg,
            } => {
                log::debug!("group frame {msg} from {addr} session {session}");
                self.on_host_frame(&fingerprint, msg).await;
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
            ClipboardEvent::Text(text)
                if !clipboard_text_fits(&self.public_key_fingerprint, &text) =>
            {
                return self.on_long_text_copied(text);
            }
            ClipboardEvent::Text(text) => {
                self.file_transfer.local_copy();
                ClipboardPayload::Text(text)
            }
            ClipboardEvent::Files(paths) => {
                // Announced once summarized; see `TransferEvent::LocalOffer`.
                self.file_transfer.offer_local(paths);
                return;
            }
            ClipboardEvent::Image(image) => {
                self.file_transfer
                    .offer_image(image, &self.public_key_fingerprint);
                return;
            }
        };
        self.broadcast_local_clipboard(content).await;
    }

    /// Text that no clipboard frame can carry was copied here. Announced once
    /// hashed; see `TransferEvent::AnnounceText`.
    fn on_long_text_copied(&mut self, text: String) {
        let bytes = text.len();
        let outcome = self
            .file_transfer
            .offer_text(text, &self.public_key_fingerprint);
        if outcome == CopiedText::Outdated {
            return;
        }
        // Whatever happens to the new text, the previous content is gone.
        self.last_clipboard = None;
        if outcome == CopiedText::TooLong && self.shares_text() {
            self.file_transfer.notify_text_too_long(bytes);
        }
    }

    /// Whether a connected computer gets the text copied here.
    fn shares_text(&self) -> bool {
        let text = ClipboardPayload::Text(String::new());
        let outgoing = self.client_manager.send_targets_for(&text);
        if outgoing
            .into_iter()
            .any(|handle| self.conn.current_session(handle).is_some())
        {
            return true;
        }
        let keys = self.authorized_keys.read().expect("lock");
        let mut incoming = self.incoming_peers.fingerprints();
        incoming.any(|fp| {
            keys.get(fp)
                .is_some_and(|peer| incoming_may_send(peer, &text))
        })
    }

    /// Fan a clipboard payload that originated on this device out to peers.
    async fn broadcast_local_clipboard(&mut self, content: ClipboardPayload) {
        let from_fingerprint = self.public_key_fingerprint.clone();
        self.last_clipboard = Some((from_fingerprint.clone(), content.clone()));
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
        peer: String,
        from_fingerprint: String,
        content: ClipboardPayload,
    ) {
        if from_fingerprint == self.public_key_fingerprint {
            log::debug!("dropping clipboard frame from {from_addr}: originated here");
            return;
        }
        match &content {
            ClipboardPayload::Text(text) => {
                let source = format!("incoming peer {from_addr}");
                self.file_transfer.apply_text(text.clone(), source);
            }
            ClipboardPayload::TextOffer(offer) => {
                let source = TextSource {
                    upstream: Upstream::Incoming { addr: from_addr },
                    expected: Some(peer.clone()),
                };
                return self.on_peer_text(
                    *offer,
                    source,
                    from_fingerprint,
                    (&peer, from_addr),
                    None,
                );
            }
            ClipboardPayload::ImageOffer(offer) => {
                let source = ImageSource {
                    upstream: Upstream::Incoming { addr: from_addr },
                    expected: Some(peer.clone()),
                };
                self.on_peer_image(*offer, source, from_fingerprint, (&peer, from_addr), None);
                return;
            }
            ClipboardPayload::FileOffer(_) if self.ignores_peer_files(from_addr) => return,
            ClipboardPayload::FileOffer(offer) => {
                self.on_peer_files(
                    offer,
                    Upstream::Incoming { addr: from_addr },
                    &from_fingerprint,
                    from_addr,
                );
            }
            ClipboardPayload::FilePull { .. } => return,
        }
        self.last_clipboard = Some((from_fingerprint.clone(), content.clone()));
        self.forward_clipboard(&from_fingerprint, &content, None, from_addr.ip())
            .await;
    }

    /// Files were copied on the computer `origin`; `upstream` at `from_addr`,
    /// not necessarily the same one, passes them on.
    fn on_peer_files(
        &mut self,
        offer: &roamkey_proto::FileOffer,
        upstream: Upstream,
        origin: &str,
        from_addr: SocketAddr,
    ) {
        let source = self.peer_display_name(origin, Some(from_addr));
        let outcome = self
            .file_transfer
            .offer_remote(offer.clone(), upstream, source.clone());
        if let Some(notice) = local_unsupported_notice(outcome, || source) {
            self.notify_frontend(notice);
        }
    }

    /// Text too long for a frame was copied on the computer `origin`, and
    /// `via`, certificate and address of a peer, announced it. It becomes our
    /// clipboard content once it was fetched. `handle` is the peer's if this
    /// computer dialed it.
    fn on_peer_text(
        &mut self,
        offer: TextOffer,
        source: TextSource,
        origin: String,
        via: (&str, SocketAddr),
        handle: Option<ClientHandle>,
    ) {
        let (peer, addr) = via;
        // The address is only that of the origin if it is the peer itself.
        let name = if peer == origin {
            self.peer_display_name(&origin, Some(addr))
        } else {
            self.known_name(&origin).unwrap_or_default()
        };
        let audience = Audience::Everyone(Some((handle, addr.ip())));
        self.file_transfer
            .fetch_text(offer, source, origin, audience, name);
    }

    /// An image offer arrived from `origin`. Pixels are fetched over the
    /// authenticated TLS channel before the image is applied or relayed.
    fn on_peer_image(
        &mut self,
        offer: ImageOffer,
        source: ImageSource,
        origin: String,
        via: (&str, SocketAddr),
        handle: Option<ClientHandle>,
    ) {
        let (peer, addr) = via;
        let name = if peer == origin {
            self.peer_display_name(&origin, Some(addr))
        } else {
            self.known_name(&origin).unwrap_or_default()
        };
        let audience = Audience::Everyone(Some((handle, addr.ip())));
        self.file_transfer
            .fetch_image(offer, source, origin, audience);
        log::info!("fetching clipboard image from {name}");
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
        // A connection made from an (unauthenticated) advertisement gets
        // no data until the pointer entered it once: its clipboard text
        // and file offers are not applied, its file pulls not served.
        if self.client_manager.awaits_first_entry(handle) {
            log::debug!(
                "ignoring clipboard frame ({}) from client {handle}: not entered yet",
                describe_payload(&content)
            );
            return;
        }
        if let ClipboardPayload::FilePull { offer_id, token } = content {
            self.handle_file_pull(handle, from_addr, offer_id, token);
            return;
        }
        let receive_ok = match &content {
            ClipboardPayload::Text(_)
            | ClipboardPayload::TextOffer(_)
            | ClipboardPayload::ImageOffer(_) => {
                self.client_manager.clipboard_receive_enabled(handle)
            }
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
                let source = format!("client {handle}");
                self.file_transfer.apply_text(text.clone(), source);
            }
            ClipboardPayload::TextOffer(offer) => {
                let Some(fingerprint) = self.client_manager.peer_fingerprint(handle) else {
                    log::warn!("ignoring {offer} from client {handle}: peer certificate unknown");
                    return;
                };
                let source = TextSource {
                    upstream: Upstream::Client {
                        addr: from_addr,
                        fingerprint: fingerprint.clone(),
                    },
                    expected: None,
                };
                return self.on_peer_text(
                    *offer,
                    source,
                    from_fingerprint,
                    (&fingerprint, from_addr),
                    Some(handle),
                );
            }
            ClipboardPayload::ImageOffer(offer) => {
                let Some(fingerprint) = self.client_manager.peer_fingerprint(handle) else {
                    log::warn!("ignoring {offer} from client {handle}: peer certificate unknown");
                    return;
                };
                let source = ImageSource {
                    upstream: Upstream::Client {
                        addr: from_addr,
                        fingerprint: fingerprint.clone(),
                    },
                    expected: None,
                };
                self.on_peer_image(
                    *offer,
                    source,
                    from_fingerprint,
                    (&fingerprint, from_addr),
                    Some(handle),
                );
                return;
            }
            ClipboardPayload::FileOffer(_) if self.ignores_peer_files(from_addr) => return,
            ClipboardPayload::FileOffer(offer) => {
                let Some(fingerprint) = self.client_manager.peer_fingerprint(handle) else {
                    log::warn!(
                        "ignoring file offer from client {handle}: peer certificate unknown"
                    );
                    return;
                };
                let upstream = Upstream::Client {
                    addr: from_addr,
                    fingerprint,
                };
                self.on_peer_files(offer, upstream, &from_fingerprint, from_addr);
            }
            ClipboardPayload::FilePull { .. } => unreachable!("handled above"),
        }
        self.last_clipboard = Some((from_fingerprint.clone(), content.clone()));
        self.forward_clipboard(&from_fingerprint, &content, Some(handle), from_addr.ip())
            .await;
    }

    /// An outgoing client is pasting an offer we sent it, or received the
    /// announcement of a long text, and asks us to dial back and push it.
    fn handle_file_pull(&self, handle: ClientHandle, addr: SocketAddr, offer_id: u64, token: u64) {
        let clients = &self.client_manager;
        if self
            .file_transfer
            .answer_image_pull(clients, handle, addr, offer_id, token)
        {
            return;
        }
        if self
            .file_transfer
            .answer_text_pull(clients, handle, addr, offer_id, token)
        {
            return;
        }
        if !self.client_manager.file_send_enabled(handle) {
            log::debug!("ignoring file pull from client {handle}: file_send disabled");
            return;
        }
        #[cfg(any(target_os = "macos", windows))]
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
            TransferEvent::AnnounceText(announcement) => self.announce_text(announcement).await,
            TransferEvent::AnnounceImage(announcement) => self.announce_image(announcement).await,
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
            TransferEvent::Staged { offer_id, files } => {
                if !self.file_transfer.claim(offer_id) {
                    log::info!(
                        "not publishing received offer {offer_id:016x}: something else was copied since"
                    );
                    return;
                }
                // Offers are not armed under L04; never touch the pasteboard.
                if self.no_clipboard {
                    log::info!(
                        "not publishing received files: clipboard disabled (test isolation)"
                    );
                    return;
                }
                self.file_transfer.publish(files);
            }
            TransferEvent::Wallpaper {
                fingerprint,
                result,
            } => self.on_wallpaper_answer(fingerprint, result),
        }
    }

    /// Announce a long text, unless the clipboard changed since.
    async fn announce_text(&mut self, announcement: TextAnnouncement) {
        if !self.file_transfer.is_current_text(&announcement) {
            return;
        }
        let offer = announcement.offer();
        let TextAnnouncement {
            origin,
            audience,
            first,
            ..
        } = announcement;
        let content = ClipboardPayload::TextOffer(offer);
        match audience {
            Audience::Client(handle) => {
                let candidates = self.client_manager.send_targets_for(&content);
                let candidates = candidates.into_iter().filter(|h| *h == handle);
                for handle in self.long_text_clients(offer.id, candidates.collect()) {
                    self.send_clipboard_frame(handle, &origin, &content).await;
                }
            }
            // See `send_current_clipboard`.
            Audience::Later => self.last_clipboard = Some((origin, content)),
            Audience::Everyone(None) if first => self.broadcast_local_clipboard(content).await,
            Audience::Everyone(Some((handle, ip))) if first => {
                self.last_clipboard = Some((origin.clone(), content.clone()));
                self.forward_clipboard(&origin, &content, handle, ip).await;
            }
            Audience::Everyone(source) => {
                let (handle, ip) = source.unzip();
                self.fan_out_clipboard(&origin, &content, handle.flatten(), ip)
                    .await;
            }
        }
    }

    async fn announce_image(&mut self, announcement: ImageAnnouncement) {
        if !self.file_transfer.is_current_image(announcement.generation) {
            return;
        }
        let offer = announcement.offer();
        let ImageAnnouncement {
            origin,
            audience,
            first,
            ..
        } = announcement;
        let content = ClipboardPayload::ImageOffer(offer);
        match audience {
            Audience::Client(handle) => {
                let candidates = self.client_manager.send_targets_for(&content);
                let candidates = candidates.into_iter().filter(|h| *h == handle);
                for handle in self.image_clients(candidates.collect()) {
                    self.send_clipboard_frame(handle, &origin, &content).await;
                }
            }
            Audience::Later => self.last_clipboard = Some((origin, content)),
            Audience::Everyone(None) if first => self.broadcast_local_clipboard(content).await,
            Audience::Everyone(Some((handle, ip))) if first => {
                self.last_clipboard = Some((origin.clone(), content.clone()));
                self.forward_clipboard(&origin, &content, handle, ip).await;
            }
            Audience::Everyone(source) => {
                let (handle, ip) = source.unzip();
                self.fan_out_clipboard(&origin, &content, handle.flatten(), ip)
                    .await;
            }
        }
    }

    /// Those of `clients` that take long text. The user is told about the ones
    /// with an older version.
    fn long_text_clients(
        &mut self,
        offer_id: u64,
        clients: Vec<ClientHandle>,
    ) -> Vec<ClientHandle> {
        let targets = long_text_targets(clients.into_iter().map(|handle| {
            let session = self.conn.current_session(handle);
            let announced = self.client_capabilities.get(&handle);
            let capabilities = announced.filter(|(on, _)| Some(*on) == session);
            (handle, capabilities.map(|(_, c)| *c))
        }));
        for handle in targets.outdated {
            if let Some(fingerprint) = self.client_manager.peer_fingerprint(handle) {
                let name = self.client_display_name(handle);
                self.on_text_peer_outdated(offer_id, &fingerprint, name);
            }
        }
        targets.capable
    }

    fn image_clients(&self, clients: Vec<ClientHandle>) -> Vec<ClientHandle> {
        capability_targets(
            clients.into_iter().map(|handle| {
                let session = self.conn.current_session(handle);
                let announced = self.client_capabilities.get(&handle);
                let capabilities = announced.filter(|(on, _)| Some(*on) == session);
                (handle, capabilities.map(|(_, c)| *c))
            }),
            CAP_IMAGE_CLIPBOARD_V1,
        )
        .capable
    }

    /// The computer called `name` did not get the text `offer_id`: its version
    /// is too old.
    fn on_text_peer_outdated(&mut self, offer_id: u64, fingerprint: &str, name: String) {
        if !self.outdated_peers.first(offer_id, fingerprint) {
            return;
        }
        log::info!("{fingerprint} is too old for text {offer_id:016x}");
        self.file_transfer.notify_text_peer_outdated(name);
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
        let withheld = self.client_manager.withheld_targets_for(content);
        if !withheld.is_empty() {
            log::debug!(
                "not sending clipboard ({}) to client(s) {withheld:?}: not entered yet",
                describe_payload(content)
            );
        }
        let mut candidates = self.client_manager.send_targets_for(content);
        if let ClipboardPayload::TextOffer(offer) = content {
            // Sending would do that too, but needs a Hello first.
            for handle in &candidates {
                self.conn.ensure_dialing(*handle).await;
            }
            candidates = self.long_text_clients(offer.id, candidates);
        } else if matches!(content, ClipboardPayload::ImageOffer(_)) {
            for handle in &candidates {
                self.conn.ensure_dialing(*handle).await;
            }
            candidates = self.image_clients(candidates);
        }
        let candidates: Vec<(ClientHandle, Option<IpAddr>)> = candidates
            .into_iter()
            .map(|h| (h, self.client_manager.active_addr(h).map(|a| a.ip())))
            .collect();
        let (targets, exclude_ips) =
            select_clipboard_targets(&candidates, source_handle, source_ip);
        for handle in &targets {
            self.send_clipboard_frame(*handle, from_fingerprint, content)
                .await;
        }
        self.emulation
            .send_clipboard(from_fingerprint.to_owned(), content.clone(), exclude_ips);
        targets.len()
    }

    /// `false` if it could not be sent.
    async fn send_clipboard_frame(
        &self,
        handle: ClientHandle,
        from_fingerprint: &str,
        content: &ClipboardPayload,
    ) -> bool {
        let event = ProtoEvent::Clipboard {
            from_fingerprint: from_fingerprint.to_owned(),
            content: content.clone(),
        };
        let result = self.conn.send(event, handle).await;
        if let Err(e) = &result {
            log::debug!("clipboard send to client {handle} failed: {e}");
        }
        result.is_ok()
    }

    fn prune_recent_forwarded(&mut self) {
        self.recent_forwarded
            .retain(|_, ts| ts.elapsed() < RECENT_FORWARD_TTL);
    }

    #[cfg(any(target_os = "macos", windows))]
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
                if matches!(target, DropTarget::Peer(other, _, _) if other == handle) {
                    log::info!("files dropped on the computer they come from; nothing to do");
                    return;
                }
                let name = self.client_display_name(handle);
                let peer = self
                    .client_manager
                    .active_addr(handle)
                    .zip(self.client_manager.peer_fingerprint(handle))
                    .filter(|_| self.conn.current_session(handle) == Some(session));
                let Some((addr, fingerprint)) = peer else {
                    return self.file_transfer.drop_refused(false, name);
                };
                if !self.client_manager.file_receive_enabled(handle) {
                    return self.file_transfer.drop_refused(true, name);
                }
                let upstream = Upstream::Client { addr, fingerprint };
                if let DropTarget::Local(x, y) = target {
                    self.file_transfer
                        .receive_drop(offer_id, upstream, None, Some((x, y)), name);
                    return;
                }
                Source::Relay { offer_id, upstream }
            }
        };
        let DropTarget::Peer(handle, session, serial) = target else {
            return;
        };
        let subject = source.subject();
        let name = self.client_display_name(handle);
        let peer = self
            .client_manager
            .peer_fingerprint(handle)
            .filter(|_| self.conn.current_session(handle) == Some(session))
            .filter(|_| self.client_manager.file_send_enabled(handle));
        let Some(fp) = peer else {
            return self.file_transfer.drop_not_sent(subject, name);
        };
        let offer_id = self.file_transfer.register_drag(fp, source);
        // Sent repeatedly since frames may be lost; the receiver drops
        // duplicates by connection, hand-over and offer.
        let mut sent = false;
        for _ in 0..3 {
            if let Err(e) = self
                .conn
                .send_on_session(ProtoEvent::FileDrop { serial, offer_id }, handle, session)
                .await
            {
                log::warn!("could not send the file drop: {e}");
                break;
            }
            sent = true;
        }
        // Once one is out, the other computer reports what goes wrong.
        if !sent {
            self.file_transfer.drop_not_sent(subject, name);
        }
    }

    fn handle_capture_event(&mut self, event: ICaptureEvent) {
        match event {
            #[cfg(any(target_os = "macos", windows))]
            ICaptureEvent::FileDrop { .. } => unreachable!(),
            #[cfg(any(target_os = "macos", windows))]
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
                #[cfg(any(target_os = "macos", windows))]
                returning_files,
                normalized_cursor,
            } => {
                // Set when files are dragged back to an incoming peer known
                // not to support file transfer; reported after the leave
                // event, once `incoming` no longer borrows `self`.
                #[cfg(any(target_os = "macos", windows))]
                let mut unsupported_peer = None;
                // we entered the capture zone for an incoming connection
                // => notify it that its capture should be released
                if let Some((incoming, barrier)) = self.incoming_barrier(handle) {
                    #[cfg(any(target_os = "macos", windows))]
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
                    #[cfg(not(any(target_os = "macos", windows)))]
                    let drag = None;
                    self.emulation.send_leave_event(
                        incoming.addr,
                        incoming.session,
                        handover,
                        drag,
                        Some(barrier.side),
                        normalized_cursor.and_then(|at| fraction_for(barrier.side, at)),
                    );
                }
                #[cfg(any(target_os = "macos", windows))]
                if let Some(peer) = unsupported_peer {
                    crate::notify::notify(&crate::notify::peer_unsupported_message(&peer));
                    self.notify_frontend(FrontendEvent::FileTransferNotice(
                        FileTransferNotice::PeerUnsupported { peer },
                    ));
                }
            }
            ICaptureEvent::CaptureDisabled => {
                // The capture backend is gone, and with it any grab.
                self.capture_target = None;
                self.capture_status = Status::Disabled;
                self.emulation.set_capture_running(false);
                self.notify_frontend(FrontendEvent::CaptureStatus(self.capture_status));
            }
            ICaptureEvent::CaptureEnabled => {
                self.capture_status = Status::Enabled;
                self.emulation.set_capture_running(true);
                self.notify_frontend(FrontendEvent::CaptureStatus(self.capture_status));
            }
            ICaptureEvent::ClientEntered(handle) => {
                log::info!("entering client {handle} ...");
                self.capture_target = Some(CaptureTarget {
                    handle,
                    session: self.conn.current_session(handle),
                    since: Instant::now(),
                });
                self.spawn_hook_command(handle);
            }
            ICaptureEvent::ControlResumed(handle) => {
                // Still the same visit, so `Fastest` keeps its hands off.
                if let Some(target) = self.capture_target.as_mut() {
                    if target.handle == handle {
                        target.session = self.conn.current_session(handle);
                    }
                }
            }
            ICaptureEvent::InputUndelivered { handle, count } => {
                crate::notify::keys_undelivered(count, &self.client_display_name(handle));
            }
            // Need async work; dispatched by the main loop before reaching
            // here.
            ICaptureEvent::ClientClipboard { .. }
            | ICaptureEvent::PeerCaps { .. }
            | ICaptureEvent::PeerCommitUpdated(_)
            | ICaptureEvent::Group { .. } => {}
            ICaptureEvent::EdgeReport {
                handle,
                side,
                normalized_cursor,
            } => {
                let Some((incoming, _)) = self.incoming_barrier(handle) else {
                    log::debug!("ignoring edge report from removed barrier {handle}");
                    return;
                };
                let fraction = normalized_cursor.and_then(|at| fraction_for(side, at));
                log::debug!(
                    "{side} edge hit at {fraction:?}; reporting to {}",
                    incoming.addr
                );
                self.emulation
                    .report_edge(incoming.addr, incoming.session, side, fraction);
            }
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
    ///
    /// The teardown releases capture, so it never happens while the
    /// pointer is on this client (that would throw the pointer back
    /// mid-use), and at most once per [`FASTEST_SWITCH_COOLDOWN`] so two
    /// paths overtaking each other can't make it flap. While either
    /// blocks, the streak is reset: a switch needs a fresh full streak
    /// once allowed again (see [`fastest_switch_allowed`]).
    async fn maybe_upgrade_fastest(&mut self, handle: ClientHandle) {
        let eligible = self.client_manager.get_active_lock(handle).is_none()
            && self.client_manager.get_mode(handle) == ConnectionMode::Fastest;
        if !eligible {
            self.fastest_streak.remove(&handle);
            return;
        }
        let now = Instant::now();
        let on_this_client = pointer_on_client(
            self.capture_target.as_ref(),
            handle,
            self.conn.current_session(handle),
            now,
        );
        let last_switch = self.fastest_last_switch.get(&handle).copied();
        if !fastest_switch_allowed(on_this_client, last_switch, now) {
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
                self.fastest_last_switch.insert(handle, now);
                self.conn.reset_handle(handle).await;
            }
        } else {
            self.fastest_streak.remove(&handle);
        }
    }

    /// Fold a resolved peer advertisement into the clients it is about
    /// (see [`apply_resolved`]) and re-broadcast only those that changed.
    async fn handle_discovery_event(&mut self, event: DiscoveryEvent) {
        let peer = match event {
            DiscoveryEvent::Resolved(peer) => peer,
            // Version-1 advertisements drive the group logic (a `Resolved`
            // for the same computer follows separately).
            DiscoveryEvent::Advert(advert) => {
                return self.group_input(Input::AdvertSeen(advert)).await;
            }
            DiscoveryEvent::Gone { fingerprint } => {
                // The library may report computers that are still there
                // as gone (see `RequeryAfterGone`): ask again shortly.
                // Not when discovery is off (switching it off reports
                // everything gone).
                if self.discovery.enabled() {
                    self.requery.gone(self.group_now());
                }
                return self.group_input(Input::AdvertRemoved { fingerprint }).await;
            }
        };
        for (handle, addresses_changed) in
            apply_resolved(&self.client_manager, &self.primary_cache, &peer)
        {
            if addresses_changed {
                // The candidate set moved, so any in-progress
                // Fastest-upgrade streak no longer describes the
                // current candidates — start it fresh.
                self.fastest_streak.remove(&handle);
            }
            self.broadcast_client(handle);
        }
    }

    /// Periodic discovery housekeeping: retry our advertisement from the
    /// stored snapshot. Which network we are on arrives with every
    /// identity refresh (see [`Self::apply_network_id`]); nothing here
    /// queries the system.
    fn on_discovery_refresh(&mut self) {
        self.discovery.refresh();
    }

    /// Take the current-network fingerprint read by the latest identity
    /// refresh (off the runtime thread, every [`IDENTITY_REFRESH`]). On
    /// change, re-resolve every client's active lock and re-dial those
    /// whose lock moved so the new network's pin (or its absence) takes
    /// effect at once.
    async fn apply_network_id(&mut self, net: Option<String>) {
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
        self.notify_frontend(FrontendEvent::UiLanguage {
            language: self.config.ui_language(),
            answer: false,
        });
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
        let updates = self.updater.view(self.clock());
        self.notify_frontend(FrontendEvent::Update(Box::new(updates)));
        // V01–V04, V07 (and V05 during a discovery round).
        for action in self.group.sync() {
            match action {
                Action::Notify(event) => self.notify_frontend(*event),
                other => log::warn!("unexpected group action on sync: {other:?}"),
            }
        }
        // V13, and see whether any of them changed since.
        let own = (
            self.public_key_fingerprint.clone(),
            self.own_picture.clone(),
        );
        let held = self.pictures.held();
        let pictures: Vec<_> = std::iter::once(own)
            .chain(held.map(|(fp, picture)| (fp.to_owned(), Some(picture.clone()))))
            .collect();
        for (fingerprint, picture) in pictures {
            self.show_picture(fingerprint, picture);
        }
        self.pictures.frontend_joined();
    }

    // ----- host / member state logic (feature 002) --------------------

    fn group_now(&self) -> u64 {
        u64::try_from(self.group_epoch.elapsed().as_millis()).unwrap_or(u64::MAX)
    }

    /// Outgoing clients as the group logic sees them.
    fn group_clients(client_manager: &ClientManager) -> Vec<KnownClient> {
        let fixed: HashMap<ClientHandle, Vec<IpAddr>> = client_manager
            .get_client_states()
            .into_iter()
            .filter(|(_, config, _)| config.managed)
            .map(|(handle, config, _)| (handle, config.fix_ips))
            .collect();
        with_advertised_addresses(client_manager.known_clients(), &fixed)
    }

    /// Full `Clients` and `Authorized` reports, then `extra` (if any).
    fn group_report(&mut self, extra: Option<Input>) -> Vec<Action> {
        let now = self.group_now();
        let clients = Self::group_clients(&self.client_manager);
        let authorized = authorized_entries(&self.authorized_keys.read().expect("lock"));
        let mut actions = self.group.handle(Input::Clients(clients), now);
        actions.extend(self.group.handle(Input::Authorized(authorized), now));
        if let Some(input) = extra {
            actions.extend(self.group.handle(input, now));
        }
        actions
    }

    /// Run the startup actions computed in `new()`, once. Every path that
    /// feeds the group state calls this first, so a notification computed
    /// at startup can never be sent after one from a later input.
    async fn run_group_startup(&mut self) {
        // Take before running: re-entrant calls then see an empty list.
        let startup = std::mem::take(&mut self.group_startup);
        if !startup.is_empty() {
            self.run_group_actions(startup).await;
        }
    }

    /// Every [`TICK_INTERVAL_MS`]: the startup actions if nothing has run
    /// them yet, then the current clients and authorized list (so changes
    /// made in the settings window or the CLI and connections coming and
    /// going show up) and the tick itself. A host keeps its clients
    /// connected. Also runs a re-query due after a withdrawal.
    async fn on_group_tick(&mut self) {
        self.run_group_startup().await;
        if self.requery.poll(self.group_now()) && self.discovery.enabled() {
            log::debug!("mdns: asking the network again after a withdrawal");
            self.discovery.rediscover();
        }
        let actions = self.group_report(Some(Input::Tick));
        self.run_group_actions(actions).await;
        self.sync_barriers();
        self.keep_clients_connected().await;
        self.refresh_pictures();
        let situation = self.update_situation();
        self.updater.tick(situation, self.clock());
        self.run_updates().await;
    }

    // ----- updates (feature 015) --------------------------------------

    fn clock(&self) -> Clock {
        Clock {
            ms: self.group_now(),
            unix: unix_now(),
        }
    }

    /// What the updates have to know about the rest of the service.
    fn update_situation(&self) -> Situation {
        let role = self.group.role();
        // Those that left the group or were not let in yet do not take part.
        let joined = |status| {
            use DeviceStatus::{Connected, Connecting, Offline};
            matches!(status, Connected | Connecting | Offline)
        };
        let members = self.group.devices().iter().filter(|d| joined(d.status));
        let members = members
            .map(|device| {
                let session = device
                    .handle
                    .filter(|_| device.status == DeviceStatus::Connected)
                    .and_then(|handle| Some((handle, self.conn.current_session(handle)?)));
                let link = session.and_then(|(handle, session)| {
                    let (_, capabilities) = self
                        .client_capabilities
                        .get(&handle)
                        .filter(|(announced_on, _)| *announced_on == session)?;
                    // One whose certificate is not configured cannot report
                    // (S07) and has to be updated by hand.
                    let verified = self.group.has_member(&device.key);
                    Some(updater::Link {
                        session,
                        updates: capabilities & CAP_UPDATE_V1 != 0 && verified,
                    })
                });
                updater::Member {
                    key: device.key.clone(),
                    name: device.name.clone(),
                    link,
                }
            })
            .collect();
        let needed = match role {
            Role::Host => self.capture_status,
            _ => self.emulation_status,
        };
        Situation {
            name: self.local_identity.name.clone(),
            fingerprint: self.public_key_fingerprint.clone(),
            members,
            host: self.group.host(),
            transferring: self.file_transfer.transferring(),
            denied: needed == Status::Disabled,
            frontends: self.frontend_listener.connections(),
        }
    }

    /// The settings changed, here or in the file.
    async fn apply_update_settings(&mut self) {
        let settings = update_settings(&self.config);
        self.updater.set_settings(settings, self.clock());
        self.run_updates().await;
    }

    /// Carry out what the updates want done.
    async fn run_updates(&mut self) {
        while let Some(output) = self.updater.output() {
            match output {
                Output::Order { to, order } => {
                    self.send_group_frame(&to, ProtoEvent::UpdateOrder(order))
                        .await;
                }
                Output::Report { to, report } => {
                    self.send_group_frame(&to, ProtoEvent::UpdateReport(report))
                        .await;
                }
                Output::View(view) => self.notify_frontend(FrontendEvent::Update(view)),
                Output::Notify { version, host } => {
                    crate::notify::update_available(&version, host.as_deref());
                }
                Output::Quit => self.quit_for_update = true,
            }
        }
    }

    /// The clients or their connections changed: let the group logic know
    /// now rather than on its next tick, and follow up with the barriers
    /// and routes.
    async fn report_clients(&mut self) {
        self.run_group_startup().await;
        let actions = self.group_report(None);
        self.run_group_actions(actions).await;
        self.sync_barriers();
    }

    async fn group_input(&mut self, input: Input) {
        // The loop may handle a request before its first tick.
        self.run_group_startup().await;
        let now = self.group_now();
        let actions = self.group.handle(input, now);
        self.run_group_actions(actions).await;
    }

    /// Execute `actions` in order. After actions that changed the clients
    /// or the authorized list, report them back and execute what that
    /// yields, for a bounded number of rounds.
    async fn run_group_actions(&mut self, actions: Vec<Action>) {
        if actions.is_empty() {
            return;
        }
        self.run_group_rounds(actions).await;
        // The role may have changed, too.
        self.sync_barriers();
    }

    async fn run_group_rounds(&mut self, mut actions: Vec<Action>) {
        for round in 0.. {
            let mut effects = ActionEffects::default();
            for action in actions {
                let e = action_effects(&action);
                effects.report |= e.report;
                effects.dial |= e.dial;
                self.run_group_action(action).await;
            }
            if effects.dial {
                self.keep_clients_connected().await;
            }
            if !effects.report {
                return;
            }
            if round == GROUP_FEEDBACK_ROUNDS {
                log::warn!("group state did not settle after {round} reports");
                return;
            }
            actions = self.group_report(None);
            if actions.is_empty() {
                return;
            }
        }
    }

    async fn run_group_action(&mut self, action: Action) {
        log::debug!("group action: {action:?}");
        match action {
            Action::Unauthorize { fingerprint } => {
                let key =
                    authorized_key_for(&self.authorized_keys.read().expect("lock"), &fingerprint);
                match key {
                    Some(key) => {
                        self.remove_authorized_key(key);
                    }
                    None => log::debug!("{fingerprint} is not authorized; nothing to remove"),
                }
            }
            Action::CloseIncoming { fingerprint } => {
                // An acknowledgement queued just before goes out first.
                self.emulation.flush().await;
                self.revoke_access(&fingerprint).await
            }
            Action::Authorize { fingerprint, name } => {
                let key =
                    authorized_key_for(&self.authorized_keys.read().expect("lock"), &fingerprint)
                        .unwrap_or(fingerprint);
                self.add_authorized_key(name, key);
            }
            Action::CreateClient {
                fingerprint,
                name,
                hostname,
                addresses,
                port,
                cell,
            } => {
                // The saved side, for older versions (data-model section 4).
                let side = group::legacy_side(cell);
                let Some(handle) = create_allowed_client(
                    &self.client_manager,
                    &fingerprint,
                    hostname,
                    addresses,
                    port,
                    side,
                ) else {
                    log::warn!("could not add a connection for {name} ({fingerprint})");
                    return;
                };
                log::info!("added client {handle} for {name} ({side}, cell {cell:?})");
                let (c, s) = self.client_manager.get_state(handle).expect("just added");
                self.notify_frontend(FrontendEvent::Created(handle, c, s));
                self.activate_client(handle);
            }
            Action::ClaimClient {
                handle,
                fingerprint,
            } => {
                if self.client_manager.claim_client(handle, &fingerprint) {
                    log::info!("client {handle} is {fingerprint}");
                    self.broadcast_client(handle);
                }
            }
            Action::UpdateClientAddress {
                handle,
                addresses,
                port,
            } => {
                if self
                    .client_manager
                    .set_managed_address(handle, addresses.clone(), port)
                {
                    let stale =
                        readdress_requires_reset(self.client_manager.active_addr(handle), port);
                    if stale {
                        self.conn.reset_handle(handle).await;
                    }
                    self.broadcast_client(handle);
                }
            }
            Action::SetClientActive { handle, active } => {
                self.set_client_active(handle, active).await
            }
            Action::DeleteClient { handle } => {
                log::info!("deleting client {handle} (removed from the group)");
                self.remove_client(handle).await;
            }
            Action::ArrangementChanged(arrangement) => self.apply_arrangement(arrangement),
            Action::StoreArrangement(store) => {
                self.config.set_group_store(store);
            }
            Action::SendGroup { to, msg } => self.send_group_frame(&to, msg).await,
            Action::ShowIdentify { name, secs } => {
                if self.frontend_listener.connections() > 0 {
                    log::info!("identifying as {name} for {secs} s");
                    self.notify_frontend(FrontendEvent::Identify { name, secs });
                } else {
                    log::info!("identifying as {name} by notification: no frontend");
                    crate::notify::notify(&name);
                }
            }
            Action::StoreSettings(settings) => self.stage_config(settings),
            Action::SaveConfig => self.save_config().await,
            Action::UpdateAdvert(content) => {
                self.discovery.set_advert(&self.local_identity, &content);
                self.advert_content = Some(content);
            }
            Action::RestartDiscoveryQuery => {
                self.discovery.rediscover();
                self.start_identity_refresh();
            }
            Action::Notify(event) => self.notify_frontend(*event),
        }
    }

    /// `fingerprint` is no longer authorized: close its incoming sessions
    /// and abort its file transfers (both match the normalized form).
    async fn revoke_access(&mut self, fingerprint: &str) {
        let sessions = self.incoming_closer.close_fingerprint(fingerprint).await;
        let transfers = self.file_transfer.abort_peer(fingerprint);
        log::info!(
            "peer {fingerprint} lost access: closed {sessions} incoming session(s), \
             aborted {transfers} file transfer stream(s)"
        );
    }

    /// The pointer has entered outgoing client `handle` (capture switched
    /// to it after its session's Hello was negotiated; see
    /// [`entered_client`]).
    /// The first time this happens for a managed client, sharing with it
    /// opens for good: record and save that, then send it what the
    /// clipboard holds now, so a copy made before the first move across
    /// can be pasted there. Nothing to do for any other client.
    async fn on_client_entry(&mut self, handle: ClientHandle) {
        let session_up = || self.conn.current_session(handle).is_some();
        if !pass_entry_gate(&self.client_manager, handle, session_up) {
            return;
        }
        log::info!("first entry into client {handle}: clipboard and file sharing open");
        self.broadcast_client(handle);
        self.save_config().await;
        self.send_current_clipboard(handle).await;
    }

    /// Send [`Self::last_clipboard`] to `handle` alone, under the same
    /// per-type send switch as any fan-out.
    async fn send_current_clipboard(&mut self, handle: ClientHandle) {
        let Some((from_fingerprint, content)) = self.last_clipboard.clone() else {
            log::debug!("nothing on the clipboard to send to client {handle}");
            return;
        };
        let peer = self.client_manager.peer_fingerprint(handle);
        let reason = catch_up_skip_reason(
            &content,
            &from_fingerprint,
            peer.as_deref(),
            self.client_manager
                .send_targets_for(&content)
                .contains(&handle),
            |id| {
                self.file_transfer.knows(id)
                    || self.file_transfer.knows_text(id)
                    || self.file_transfer.knows_image(id)
            },
        );
        if let Some(reason) = reason {
            log::debug!(
                "not sending the clipboard ({}) to client {handle}: {reason}",
                describe_payload(&content)
            );
            return;
        }
        if let ClipboardPayload::TextOffer(offer) = content {
            self.file_transfer
                .announce_text_to(handle, offer.id, from_fingerprint);
            return;
        }
        if let ClipboardPayload::ImageOffer(offer) = content {
            self.file_transfer
                .announce_image_to(handle, offer.id, from_fingerprint);
            return;
        }
        if self
            .send_clipboard_frame(handle, &from_fingerprint, &content)
            .await
        {
            log::info!(
                "sent the current clipboard ({}) to client {handle}",
                describe_payload(&content)
            );
        }
    }

    /// A host dials every enabled client that is not connected (T12),
    /// within the dialer's retry backoff; elsewhere clients are dialed
    /// on first use as before.
    async fn keep_clients_connected(&self) {
        if self.group.role() != Role::Host {
            return;
        }
        for handle in self.client_manager.active_clients() {
            self.conn.ensure_dialing(handle).await;
        }
    }

    /// Re-read the computer name, address and interfaces in the
    /// background.
    fn start_identity_refresh(&mut self) {
        if self.identity_task.is_none() {
            let fingerprint = self.public_key_fingerprint.clone();
            self.identity_task = Some(identity::spawn_local_state(fingerprint));
        }
    }

    async fn on_local_identity(&mut self, refreshed: Option<LocalState>) {
        let Some(LocalState {
            identity,
            network,
            network_id,
        }) = refreshed
        else {
            return;
        };
        let changed = identity != self.local_identity;
        if changed {
            log::info!("local identity changed");
            self.local_identity = identity.clone();
        }
        // The advertised primary address comes from the identity, the
        // other addresses from the snapshot; re-registers only when the
        // resulting content changed.
        let advert = match self.advert_content.as_ref() {
            Some(content) if changed => Some((&self.local_identity, content)),
            _ => None,
        };
        self.discovery.update(network, advert);
        self.apply_network_id(network_id).await;
        if changed {
            self.group_input(Input::LocalIdentity(identity)).await;
        }
    }

    /// L04: with the clipboard disabled, a peer's file offer is dropped
    /// (not armed, not downloaded, not forwarded).
    fn ignores_peer_files(&self, from: SocketAddr) -> bool {
        if self.no_clipboard {
            log::info!("ignoring file offer from {from}: clipboard disabled (test isolation)");
        }
        self.no_clipboard
    }

    /// The fingerprint a client's sessions were checked against, or for a
    /// connection without a configured one what the peer presented.
    fn verified_fingerprint(&self, handle: ClientHandle) -> Option<String> {
        let (config, _) = self.client_manager.get_state(handle)?;
        config
            .fingerprint
            .or_else(|| self.client_manager.peer_fingerprint(handle))
    }

    async fn on_peer_caps(&mut self, fingerprint: String, capabilities: u32) {
        let (grid, group) = group_caps(capabilities);
        log::info!("{fingerprint} supports multi-hop: {grid}, group frames: {group}");
        self.group_input(Input::PeerCaps {
            fingerprint,
            grid,
            group,
        })
        .await;
    }

    /// A group frame on a session this computer dialed (S07).
    async fn on_member_frame(&mut self, handle: ClientHandle, msg: ProtoEvent) {
        let configured = self
            .client_manager
            .get_state(handle)
            .and_then(|(c, _)| c.fingerprint)
            .and_then(|fp| normalize_fingerprint(&fp));
        if !accepts_member_frame(configured.as_deref(), |fp| self.group.has_member(fp), &msg) {
            log::warn!("dropping {msg} from client {handle}: not a member of the group (S07)");
            return;
        }
        log::debug!("group frame from client {handle}: {msg}");
        let from = configured.unwrap_or_default();
        if let ProtoEvent::UpdateReport(report) = msg {
            self.updater.on_report(&from, report, self.clock());
            return self.run_updates().await;
        }
        self.group_input(Input::GroupFrame {
            from,
            via: GroupVia::Dial,
            msg,
        })
        .await;
    }

    /// A group frame on a session another computer dialed (S06).
    async fn on_host_frame(&mut self, fingerprint: &str, msg: ProtoEvent) {
        let Some(from) = normalize_fingerprint(fingerprint) else {
            return;
        };
        if !accepts_host_frame(
            self.group.role(),
            self.group.settings().owner.as_deref(),
            self.group.handover_from(),
            &from,
            &msg,
        ) {
            // These are repeated every second.
            let repeated = matches!(msg, ProtoEvent::UpdateOrder(_))
                && self.refused_orders.replace(from.clone()).as_ref() == Some(&from);
            let level = if repeated {
                log::Level::Trace
            } else {
                log::Level::Warn
            };
            log::log!(
                level,
                "dropping {msg} from {from}: not this computer's host (S06)"
            );
            return;
        }
        let msg = match msg {
            ProtoEvent::GroupLayout(part) => match self.layout_parts.add(&from, part) {
                Some(whole) => ProtoEvent::GroupLayout(whole),
                None => return,
            },
            ProtoEvent::UpdateOrder(order) => {
                self.updater.on_order(&from, &order, self.clock());
                return self.run_updates().await;
            }
            // Only from the computers this one controls.
            ProtoEvent::UpdateReport(_) => return,
            msg => msg,
        };
        self.group_input(Input::GroupFrame {
            from,
            via: GroupVia::Listen,
            msg,
        })
        .await;
    }

    /// Send a group frame to the computer with fingerprint `to`, if the
    /// session it belongs on is up; the group logic resends as needed.
    async fn send_group_frame(&mut self, to: &str, msg: ProtoEvent) {
        match group_frame_session(&msg) {
            GroupVia::Dial => {
                let client = self
                    .client_manager
                    .client_by_fingerprint(to)
                    .and_then(|h| Some((h, self.conn.current_session(h)?)));
                let Some((handle, session)) = client else {
                    log::debug!("no session with {to}; dropping {msg}");
                    return;
                };
                log::debug!("sending {msg} to client {handle}");
                if let Err(e) = self.conn.send_on_session(msg, handle, session).await {
                    log::debug!("group frame to client {handle} failed: {e}");
                }
            }
            GroupVia::Listen => {
                let addrs = self.incoming_peers.addresses_of(to);
                if addrs.is_empty() {
                    log::debug!("no session from {to}; dropping {msg}");
                }
                // More than one while an old session is still timing out;
                // repeated frames are harmless.
                for addr in addrs {
                    log::debug!("sending {msg} to {addr}");
                    self.emulation.send_to_peer(addr, msg.clone());
                }
            }
        }
    }

    /// This computer's wallpaper changed: advertise its colours, keep the
    /// picture for connected hosts and show it.
    async fn on_wallpaper(&mut self, wallpaper: Option<Wallpaper>) {
        let (thumb, picture) = wallpaper.map(|w| (w.thumb, w.picture)).unzip();
        if picture != self.own_picture {
            self.own_picture.clone_from(&picture);
            self.file_transfer.set_wallpaper(picture.clone());
            self.show_picture(self.public_key_fingerprint.clone(), picture);
        }
        log::info!(
            "publishing the wallpaper colours: {}",
            if thumb.is_some() { "yes" } else { "none" }
        );
        self.discovery.set_wallpaper(thumb.clone());
        self.group_input(Input::Wallpaper(thumb)).await;
    }

    /// V13.
    fn show_picture(&mut self, fingerprint: String, picture: Option<Picture>) {
        self.notify_frontend(FrontendEvent::WallpaperPicture {
            fingerprint,
            picture,
        });
    }

    /// The Hello on the current session with client `handle` arrived.
    fn note_picture_support(&mut self, handle: ClientHandle, capabilities: u32) {
        let session = self.conn.current_session(handle);
        match session.filter(|_| capabilities & CAP_WALLPAPER_V1 != 0) {
            Some(session) => self.picture_sessions.insert(handle, session),
            None => self.picture_sessions.remove(&handle),
        };
    }

    /// The computers this one has connections for, as [`Pictures`] sees
    /// them. A picture belongs to the certificate the session presented.
    fn picture_peers(&self) -> Vec<Peer> {
        let known = self.client_manager.known_clients().into_iter();
        known
            .filter_map(|client| {
                let presented = client
                    .peer_fingerprint
                    .as_deref()
                    .and_then(normalize_fingerprint);
                let session = self
                    .conn
                    .current_session(client.handle)
                    .filter(|s| self.picture_sessions.get(&client.handle) == Some(s));
                let addr = self.client_manager.active_addr(client.handle);
                let link = match (session, addr) {
                    (Some(session), Some(addr)) if client.connected && presented.is_some() => {
                        Some(Link { session, addr })
                    }
                    _ => None,
                };
                let fingerprint =
                    presented.or_else(|| normalize_fingerprint(&client.fingerprint?))?;
                let thumb = self.group.advertised_wallpaper(&fingerprint).cloned();
                Some(Peer {
                    fingerprint,
                    link,
                    thumb,
                })
            })
            .collect()
    }

    /// Drop the pictures this computer should no longer have and ask for
    /// those that are due. Only starts requests, on the transfer runtime.
    fn refresh_pictures(&mut self) {
        let peers = self.picture_peers();
        let plan = self.pictures.plan(
            self.group_now(),
            self.group.role() == Role::Host,
            self.frontend_listener.connections() > 0,
            &peers,
        );
        for fingerprint in plan.dropped {
            self.show_picture(fingerprint, None);
        }
        for ask in plan.ask {
            self.file_transfer
                .fetch_wallpaper(ask.addr, ask.fingerprint, ask.known);
        }
    }

    fn on_wallpaper_answer(&mut self, fingerprint: String, result: io::Result<WallpaperAnswer>) {
        // The computer may have been removed, or this one may have stopped
        // being the host, since the request was made.
        self.refresh_pictures();
        let (answer, error) = match result {
            Ok(answer) => (Some(answer), None),
            Err(e) => (None, Some(e)),
        };
        match self.pictures.answered(&fingerprint, answer) {
            Outcome::Same => {}
            Outcome::Changed(picture) => {
                log::info!("wallpaper of {fingerprint}: {picture:?}");
                self.show_picture(fingerprint, picture);
            }
            Outcome::Failed => log::info!(
                "could not get the wallpaper of {fingerprint}: {}; will keep trying",
                error.map(|e| e.to_string()).unwrap_or_default()
            ),
        }
    }

    const ENTER_HANDLE_BEGIN: u64 = u64::MAX / 2 + 1;

    /// An incoming peer moved its pointer here: bring its barriers in line
    /// with `wanted`.
    fn enter_incoming(
        &mut self,
        addr: SocketAddr,
        session: ListenerSession,
        pos: Position,
        fingerprint: String,
        wanted: &[(Position, BarrierKind)],
    ) {
        let known = self
            .incoming
            .get(&addr)
            .map(|i| (i.session, i.fingerprint.as_str()));
        let entry = Entry::of(known, session, &fingerprint);
        let same_session = entry == Entry::Again;
        if entry == Entry::Replaced {
            self.notify_frontend(FrontendEvent::IncomingDisconnected(addr));
        }
        if !same_session {
            // Events of the old barriers must not act on the new session.
            if let Some(previous) = self.incoming_session(addr) {
                self.remove_incoming(addr, previous);
            }
            self.incoming.insert(
                addr,
                Incoming {
                    fingerprint: fingerprint.clone(),
                    addr,
                    session,
                    pos,
                    barriers: Vec::new(),
                },
            );
        }
        if let Some(incoming) = self.incoming.get_mut(&addr) {
            incoming.pos = pos;
        }
        // The pointer was elsewhere until now: nothing to preserve.
        self.set_incoming_barriers(addr, wanted, false);
        if !same_session {
            self.notify_frontend(FrontendEvent::DeviceEntered {
                fingerprint,
                addr,
                pos,
            });
        }
    }

    /// The exits of the crossing in progress changed (`ExitEdges`).
    fn change_exits(&mut self, addr: SocketAddr, session: ListenerSession, exits: &ExitSpec) {
        if self.incoming_session(addr) != Some(session) {
            log::debug!("ignoring exits for {addr} session {session}: not entered");
            return;
        }
        let wanted = plan_barriers(exits);
        log::info!("exits changed for {addr}; barriers: {wanted:?}");
        self.set_incoming_barriers(addr, &wanted, true);
    }

    fn set_incoming_barriers(
        &mut self,
        addr: SocketAddr,
        wanted: &[(Position, BarrierKind)],
        cursor_here: bool,
    ) {
        let Some(incoming) = self.incoming.get_mut(&addr) else {
            return;
        };
        let current: Vec<_> = incoming.barriers.iter().map(|b| (b.side, b.kind)).collect();
        let diff = diff_barriers(&current, wanted, cursor_here);
        incoming.barriers.retain(|b| {
            let keep = !diff.destroy.contains(&(b.side, b.kind));
            if !keep {
                self.capture.destroy(b.handle);
            }
            keep
        });
        for (side, kind) in diff.create {
            let handle = Self::ENTER_HANDLE_BEGIN + self.next_trigger_handle;
            self.next_trigger_handle += 1;
            let capture_type = match kind {
                BarrierKind::Return => CaptureType::EnterOnly,
                BarrierKind::ReportOnly => CaptureType::ExitReport,
            };
            self.capture.create(handle, side, capture_type, false, None);
            incoming
                .barriers
                .push(IncomingBarrier { handle, side, kind });
        }
    }

    /// The incoming peer whose crossing the capture barrier `handle`
    /// belongs to.
    fn incoming_barrier(&self, handle: ClientHandle) -> Option<(&Incoming, IncomingBarrier)> {
        self.incoming.values().find_map(|incoming| {
            let barrier = incoming.barriers.iter().find(|b| b.handle == handle)?;
            Some((incoming, *barrier))
        })
    }

    fn incoming_session(&self, addr: SocketAddr) -> Option<ListenerSession> {
        self.incoming.get(&addr).map(|incoming| incoming.session)
    }

    fn remove_incoming(
        &mut self,
        addr: SocketAddr,
        session: ListenerSession,
    ) -> Option<SocketAddr> {
        if self.incoming_session(addr) != Some(session) {
            return None;
        }
        let incoming = self.incoming.remove(&addr)?;
        for barrier in incoming.barriers {
            self.capture.destroy(barrier.handle);
        }
        Some(addr)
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

    /// Have the frontend show `text` (V11). Without one it is dropped; the text
    /// can contain file and computer names, so it is not logged.
    fn on_desktop_notice(&mut self, text: String) {
        if self.frontend_listener.connections() > 0 {
            self.notify_frontend(FrontendEvent::DesktopNotice(text));
        } else {
            log::info!("desktop notice not shown: no frontend connected");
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

    /// Remove the entry `fp` (as written). `true` if the peer it named is
    /// no longer let in at all, see [`remove_authorized_entry`].
    fn remove_authorized_key(&mut self, fp: String) -> bool {
        let lost_access =
            remove_authorized_entry(&mut self.authorized_keys.write().expect("lock"), &fp);
        let keys = self.authorized_keys.read().expect("lock").clone();
        self.emulation.set_incoming_peers(keys.clone());
        self.notify_frontend(FrontendEvent::AuthorizedUpdated(keys));
        lost_access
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

    async fn set_client_active(&mut self, handle: ClientHandle, active: bool) {
        if active {
            self.activate_client(handle);
        } else if self.deactivate_client(handle) {
            // Being enabled is what keeps a client connected.
            self.conn.reset_handle(handle).await;
        }
        self.sync_barriers();
    }

    /// Returns whether it was enabled. The caller syncs the barriers.
    fn deactivate_client(&mut self, handle: ClientHandle) -> bool {
        log::debug!("deactivating client {handle}");
        if self.capture_target.is_some_and(|t| t.handle == handle) {
            self.capture_target = None;
        }
        let deactivated = self.client_manager.deactivate_client(handle);
        if deactivated {
            // Removing the barrier does not end a control in progress.
            self.capture.peer_removed(handle);
            self.broadcast_client(handle);
            log::info!("deactivated client {handle}");
        }
        deactivated
    }

    /// Enable a client: a host then keeps it connected. Whether it also
    /// gets a barrier here is up to [`Self::sync_barriers`], which the
    /// caller runs afterwards.
    fn activate_client(&mut self, handle: ClientHandle) {
        log::debug!("activating client {handle}");

        /* resolve dns on activate */
        self.resolve(handle);

        let Some(pos) = self.client_manager.get_pos(handle) else {
            return;
        };
        // Outside a group a side belongs to one client; on a host the
        // arrangement decides.
        if self.group.role() != Role::Host {
            self.deactivate_others_at(handle, pos);
        }

        /* activate the client */
        if self.client_manager.activate_client(handle) {
            // Needed before any barrier exists: the client may be entered
            // through another computer.
            self.capture.set_peer_settings(
                handle,
                PeerSettings {
                    command_as_ctrl: self.client_manager.command_as_ctrl(handle),
                    crossing_modifier: self.client_manager.required_crossing_modifier(handle),
                },
            );
            self.broadcast_client(handle);
            log::info!("activated client {handle}");
        }
    }

    fn deactivate_others_at(&mut self, handle: ClientHandle, pos: Position) {
        for other in self.client_manager.active_clients() {
            if other != handle && self.client_manager.get_pos(other) == Some(pos) {
                self.deactivate_client(other);
            }
        }
    }

    /// Bring this computer's own barriers and the capture task's route
    /// table in line with the clients: on a host with the arrangement and
    /// who is online, elsewhere with the configured sides. Only changes are
    /// applied, and none of them ends a control in progress.
    fn sync_barriers(&mut self) {
        let clients = self.client_manager.known_clients();
        let (wanted, source) = match &self.arrangement {
            Some(arrangement) if self.group.role() == Role::Host => {
                let source = RouteSource::new(arrangement, &clients);
                (source.host_barriers(), source)
            }
            // A host whose first arrangement is still to come.
            None if self.group.role() == Role::Host => Default::default(),
            _ => (plain_barriers(&clients), RouteSource::default()),
        };
        let (gone, new) = list_changes(&self.client_manager.barriers(), &wanted);
        for (handle, side) in gone {
            log::info!("removing the {side} barrier (client {handle})");
            self.capture.destroy(handle);
            self.client_manager.set_barrier(handle, None);
        }
        for (handle, side) in new {
            log::info!("the {side} edge now leads to client {handle}");
            self.capture.create(
                handle,
                side,
                CaptureType::Default,
                self.client_manager.command_as_ctrl(handle),
                self.client_manager.required_crossing_modifier(handle),
            );
            self.client_manager.set_barrier(handle, Some(side));
        }
        if self.sent_routes.as_ref() != Some(&source) {
            log::info!("routes: {source:?}");
            self.capture.set_routes(source.table());
            self.sent_routes = Some(source);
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
        // The handle may be reused for a different peer: drop its
        // `Fastest` switching state and any capture entry with it.
        self.fastest_streak.remove(&handle);
        self.fastest_last_switch.remove(&handle);
        if self.capture_target.is_some_and(|t| t.handle == handle) {
            self.capture_target = None;
        }
        // Also drops its barrier record, so take the barrier down here.
        if let Some((_, state)) = self.client_manager.remove_client(handle) {
            self.capture.destroy(handle);
            if state.active {
                self.capture.peer_removed(handle);
            }
        }
        self.sync_barriers();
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

    /// Move a client to another side on a computer that is not a host.
    fn update_pos(&mut self, handle: ClientHandle, pos: Position) {
        if self.client_manager.set_pos(handle, pos) {
            self.deactivate_others_at(handle, pos);
            self.sync_barriers();
        }
        self.broadcast_client(handle);
    }

    /// The host's arrangement changed: rebuild routes and barriers. The
    /// clients' saved `position` follows for those next to the host (what
    /// an older version would start from), and connections without a
    /// fingerprint take their cell into their own entry.
    fn apply_arrangement(&mut self, arrangement: Arrangement) {
        let started = Instant::now();
        for client in self.client_manager.known_clients() {
            let cell = arrangement.get(&group::client_key(&client));
            self.client_manager.set_cell(client.handle, cell);
            if let Some(side) = cell
                .and_then(group::host_side)
                .filter(|s| *s != client.side)
            {
                self.client_manager.set_pos(client.handle, side);
                self.broadcast_client(client.handle);
            }
        }
        self.arrangement = Some(arrangement);
        self.sync_barriers();
        log::info!("arrangement applied in {:?}", started.elapsed());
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

/// Where [`crate::notify::notify`] sends its texts from now on, if this
/// process can't show notifications itself.
fn desktop_notices() -> Option<UnboundedReceiver<String>> {
    #[cfg(not(target_os = "macos"))]
    {
        let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
        crate::notify::set_frontend_sink(tx);
        Some(rx)
    }
    #[cfg(target_os = "macos")]
    None
}

/// `tokio::select!` arm helper for [`desktop_notices`].
async fn recv_desktop_notice(rx: &mut Option<UnboundedReceiver<String>>) -> String {
    if let Some(rx) = rx.as_mut() {
        if let Some(text) = rx.recv().await {
            return text;
        }
    }
    std::future::pending().await
}

/// `tokio::select!` arm helper for an identity refresh in flight. Pends
/// forever while none runs; `None` if the task failed.
async fn recv_identity(task: &mut Option<JoinHandle<LocalState>>) -> Option<LocalState> {
    let Some(handle) = task.as_mut() else {
        return std::future::pending().await;
    };
    let result = handle.await;
    *task = None;
    match result {
        Ok(identity) => Some(identity),
        Err(e) => {
            log::warn!("could not re-read the computer name and address: {e}");
            None
        }
    }
}

/// `tokio::select!` arm helper for the wallpaper watcher. Pends forever
/// once its task has ended.
async fn recv_wallpaper(rx: &mut Receiver<Option<Wallpaper>>) -> Option<Wallpaper> {
    match rx.recv().await {
        Some(wallpaper) => wallpaper,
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

/// Whether a resolved peer is the computer a client connects to. `own` is
/// the client's fingerprint, `same_name` whether the host names match.
/// The certificate decides when both sides have one — a host name can
/// change with the network, or be used by two computers — and the name
/// alone when one is missing. A disputed fingerprint proves nothing, so
/// the name has to match as well.
fn is_peer_of_client(own: Option<&str>, same_name: bool, peer: &ResolvedPeer) -> bool {
    match (own, peer.fingerprint.as_deref()) {
        (Some(own), Some(advertised)) => own == advertised && (same_name || !peer.disputed),
        _ => same_name,
    }
}

/// Fold a resolved peer into every client it is about
/// ([`is_peer_of_client`]): replace the discovered addresses (never the
/// ones the user entered) and record the interface kinds. Returns the
/// clients that changed, and whether their address set did.
pub(crate) fn apply_resolved(
    clients: &ClientManager,
    primary_hints: &PrimaryCache,
    peer: &ResolvedPeer,
) -> Vec<(ClientHandle, bool)> {
    let mut changed = Vec::new();
    for handle in clients.registered_clients() {
        let Some((config, _)) = clients.get_state(handle) else {
            continue;
        };
        let own = config
            .fingerprint
            .as_deref()
            .and_then(normalize_fingerprint);
        let name = config.hostname.as_deref().map(normalize_mdns_name);
        let same_name = name.as_ref() == Some(&peer.instance);
        let matches = is_peer_of_client(own.as_deref(), same_name, peer);
        // The dialer looks its head-start address up by name. Where name
        // and certificate disagree, that address is an outdated one of
        // this computer or belongs to another: dial all candidates alike.
        if let Some(name) = name.filter(|_| matches != same_name) {
            primary_hints.borrow_mut().remove(&name);
        }
        if !matches {
            continue;
        }
        // Discovered ips must land before interface labels so the
        // label filter (which keeps only current candidates) sees
        // the freshly-added addresses.
        let addresses_changed = clients.set_discovered_ips(handle, peer.addresses.clone());
        let interfaces_changed = clients.set_interfaces(handle, peer.interfaces.clone());
        if addresses_changed || interfaces_changed {
            changed.push((handle, addresses_changed));
        }
    }
    changed
}

/// What a pointer moving in from another computer means for its connection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Entry {
    /// The first time on this connection.
    First,
    /// The same connection as before. A computer between two others is entered
    /// from both sides in turn, so the side says nothing about the connection.
    Again,
    /// Another connection has taken over the address.
    Replaced,
}

impl Entry {
    fn of(
        known: Option<(ListenerSession, &str)>,
        session: ListenerSession,
        fingerprint: &str,
    ) -> Self {
        match known {
            None => Self::First,
            Some(known) if known == (session, fingerprint) => Self::Again,
            Some(_) => Self::Replaced,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(unix)]
    #[tokio::test]
    async fn shutdown_signal_survives_being_unpolled() {
        let mut shutdown = ShutdownSignal::new().unwrap();
        // The listener exists, so SIGTERM no longer kills the process.
        assert_eq!(unsafe { libc::raise(libc::SIGTERM) }, 0);
        // Let the runtime process the signal while `recv()` is not polled.
        tokio::time::sleep(Duration::from_millis(50)).await;
        tokio::time::timeout(Duration::from_secs(2), shutdown.recv())
            .await
            .expect("signal delivered while unpolled must not be lost")
            .unwrap();
    }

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

    /// A valid fingerprint made of one repeated byte.
    fn sample_fp(byte: u8) -> String {
        vec![format!("{byte:02x}"); 32].join(":")
    }

    fn known_client(handle: ClientHandle, managed: bool, addresses: Vec<IpAddr>) -> KnownClient {
        KnownClient {
            handle,
            fingerprint: managed.then(|| sample_fp(0xaa)),
            peer_fingerprint: None,
            managed,
            hostname: Some("sample-host".into()),
            addresses,
            port: 4342,
            side: Position::Right,
            active: true,
            connected: false,
            cell: None,
        }
    }

    #[test]
    fn group_actions_that_change_clients_or_trust_are_reported_back() {
        let effects = |action: Action| action_effects(&action);
        let report = ActionEffects {
            report: true,
            dial: false,
        };
        let dial = ActionEffects {
            report: true,
            dial: true,
        };
        let fp = sample_fp(0xaa);
        assert_eq!(
            effects(Action::Authorize {
                fingerprint: fp.clone(),
                name: "sample-a".into()
            }),
            report
        );
        assert_eq!(
            effects(Action::Unauthorize {
                fingerprint: fp.clone()
            }),
            report
        );
        assert_eq!(
            effects(Action::ClaimClient {
                handle: 1,
                fingerprint: fp.clone()
            }),
            report
        );
        assert_eq!(
            effects(Action::ArrangementChanged(
                roamkey_ipc::arrangement::Arrangement::new(&fp)
            )),
            report
        );
        assert_eq!(effects(Action::DeleteClient { handle: 1 }), report);
        assert_eq!(
            effects(Action::SetClientActive {
                handle: 1,
                active: false
            }),
            report
        );
        // Creating, enabling and re-addressing make a host dial.
        assert_eq!(
            effects(Action::SetClientActive {
                handle: 1,
                active: true
            }),
            dial
        );
        assert_eq!(
            effects(Action::UpdateClientAddress {
                handle: 1,
                addresses: vec![ip(5)],
                port: 4342
            }),
            dial
        );
        assert_eq!(
            effects(Action::CreateClient {
                fingerprint: fp.clone(),
                name: "sample-b".into(),
                hostname: None,
                addresses: vec![ip(5)],
                port: 4342,
                cell: roamkey_ipc::arrangement::Cell::new(1, 0),
            }),
            dial
        );
        for quiet in [
            Action::StoreArrangement(Default::default()),
            Action::SendGroup {
                to: fp.clone(),
                msg: ProtoEvent::Ping,
            },
            Action::ShowIdentify {
                name: "sample-b".into(),
                secs: 4,
            },
            Action::CloseIncoming { fingerprint: fp },
            Action::SaveConfig,
            Action::RestartDiscoveryQuery,
            Action::Notify(Box::new(FrontendEvent::DiscoveryStarted)),
        ] {
            assert_eq!(effects(quiet), ActionEffects::default());
        }
    }

    #[test]
    fn readdress_without_session_does_not_reset() {
        assert!(!readdress_requires_reset(None, 4342));
    }

    #[test]
    fn readdress_same_port_does_not_reset_even_if_ip_is_not_listed() {
        // The IP may be missing from a half-resolved address list.
        let v4: SocketAddr = "192.0.2.10:4342".parse().unwrap();
        let v6: SocketAddr = "[2001:db8::10]:4342".parse().unwrap();
        assert!(!readdress_requires_reset(Some(v4), 4342));
        assert!(!readdress_requires_reset(Some(v6), 4342));
    }

    #[test]
    fn readdress_different_port_resets() {
        let v4: SocketAddr = "192.0.2.10:4342".parse().unwrap();
        let v6: SocketAddr = "[2001:db8::10]:4342".parse().unwrap();
        assert!(readdress_requires_reset(Some(v4), 4343));
        assert!(readdress_requires_reset(Some(v6), 4343));
    }

    #[test]
    fn managed_clients_report_their_advertised_addresses_only() {
        // The dialer added a DNS result and sorted; the advertisement had
        // 192.0.2.9 first.
        let managed = known_client(0, true, vec![ip(3), ip(9)]);
        let manual = known_client(1, false, vec![ip(4), ip(7)]);
        let fixed = HashMap::from([(0, vec![ip(9)])]);
        let clients = with_advertised_addresses(vec![managed, manual.clone()], &fixed);
        assert_eq!(clients[0].addresses, vec![ip(9)]);
        assert_eq!(clients[1], manual);
    }

    #[test]
    fn authorized_list_is_matched_by_normalized_fingerprint() {
        let upper = sample_fp(0xab).to_uppercase();
        let keys = HashMap::from([
            (
                upper.clone(),
                IncomingPeerConfig::new_authorized("sample-b".into()),
            ),
            (
                sample_fp(0x01),
                IncomingPeerConfig::new_authorized("sample-a".into()),
            ),
        ]);
        assert_eq!(
            authorized_key_for(&keys, &sample_fp(0xab)),
            Some(upper.clone())
        );
        assert_eq!(authorized_key_for(&keys, &upper), Some(upper));
        assert_eq!(authorized_key_for(&keys, &sample_fp(0xcd)), None);
        assert_eq!(authorized_key_for(&keys, "not a fingerprint"), None);
        let entries = authorized_entries(&keys);
        let names: Vec<&str> = entries.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(names, ["sample-a", "sample-b"]);
    }

    /// Passing through a computer in the middle used to show "disconnected" and
    /// "moved in" on every crossing, although the connection never dropped.
    #[test]
    fn entering_again_is_not_a_reconnect() {
        let (a, b) = (sample_fp(0xaa), sample_fp(0xbb));
        assert_eq!(Entry::of(None, 1, &a), Entry::First);
        assert_eq!(Entry::of(Some((1, &a)), 1, &a), Entry::Again);
        assert_eq!(Entry::of(Some((1, &a)), 2, &a), Entry::Replaced);
        assert_eq!(Entry::of(Some((1, &a)), 1, &b), Entry::Replaced);
    }

    #[test]
    fn incoming_peers_report_each_session_start_and_end_once() {
        let addr: SocketAddr = "192.0.2.4:4252".parse().expect("address");
        let (a, b) = (sample_fp(0xaa), sample_fp(0xbb));
        let fps = |inputs: Vec<Input>| -> Vec<(bool, String)> {
            inputs
                .into_iter()
                .map(|input| match input {
                    Input::IncomingConnected { fingerprint } => (true, fingerprint),
                    Input::IncomingDisconnected { fingerprint } => (false, fingerprint),
                    other => panic!("unexpected {other:?}"),
                })
                .collect()
        };
        let mut peers = IncomingPeers::default();
        assert_eq!(fps(peers.connected(addr, 1, &a)), [(true, a.clone())]);
        // A new generation of the same peer is not a new connection.
        assert!(peers.connected(addr, 2, &a).is_empty());
        // The old generation's end is stale.
        assert!(peers.disconnected(addr, 1).is_none());
        // Another peer taking over the address replaces the first.
        assert_eq!(
            fps(peers.connected(addr, 3, &b)),
            [(false, a.clone()), (true, b.clone())]
        );
        assert_eq!(
            fps(peers.disconnected(addr, 3).into_iter().collect()),
            [(false, b)]
        );
        assert!(peers.disconnected(addr, 3).is_none());
    }

    /// These are the peers that get this computer's wallpaper.
    #[test]
    fn a_peer_counts_as_connected_until_its_last_session_ends() {
        let addr = |last| SocketAddr::new(ip(last), 4252);
        let (a, b) = (sample_fp(0xaa), sample_fp(0xbb));
        let now = |peers: &IncomingPeers| -> HashSet<String> {
            peers.fingerprints().map(str::to_owned).collect()
        };
        let mut peers = IncomingPeers::default();
        assert!(now(&peers).is_empty());
        // It reconnects from another address before the old session ends.
        let _ = peers.connected(addr(1), 1, &a);
        let _ = peers.connected(addr(2), 2, &a);
        let _ = peers.disconnected(addr(1), 1);
        assert_eq!(now(&peers), HashSet::from([a.clone()]));
        // Another computer takes over the address.
        let _ = peers.connected(addr(2), 3, &b);
        assert_eq!(now(&peers), HashSet::from([b]));
        let _ = peers.disconnected(addr(2), 3);
        assert!(now(&peers).is_empty());
    }

    #[test]
    fn startup_advertisement_is_taken_out_of_the_first_tick() {
        let content = AdvertContent {
            role: Role::Standby,
            owner: None,
            join: crate::group::JoinMode::Auto,
            round: None,
        };
        let mut actions = vec![
            Action::UpdateAdvert(content.clone()),
            Action::Notify(Box::new(FrontendEvent::DiscoveryStarted)),
        ];
        assert_eq!(take_advert(&mut actions), Some(content));
        assert_eq!(
            actions,
            vec![Action::Notify(Box::new(FrontendEvent::DiscoveryStarted))]
        );
        assert_eq!(take_advert(&mut actions), None);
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

    #[cfg(any(target_os = "macos", windows))]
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

    #[cfg(any(target_os = "macos", windows))]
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

    #[cfg(any(target_os = "macos", windows))]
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
    fn an_outdated_computer_is_reported_once_per_text() {
        let mut outdated = OutdatedPeers::default();
        let (a, b) = (sample_fp(0xab), sample_fp(2));
        assert!(outdated.first(1, &a));
        // Announced again, and on the session in the other direction.
        assert!(!outdated.first(1, &a));
        assert!(!outdated.first(1, &a.to_uppercase()));
        assert!(outdated.first(1, &b));
        assert!(outdated.first(2, &a));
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

    // ----- first entry into a managed client ----------------------------

    #[test]
    fn first_entry_opens_sharing_once_and_only_with_a_session() {
        let cm = ClientManager::default();
        let managed = cm
            .add_managed_connection(
                &sample_fp(1),
                None,
                vec![ip(10)],
                4335,
                Position::Right,
                false,
            )
            .unwrap();
        cm.activate_client(managed);
        let manual = cm.add_new_connection();
        cm.activate_client(manual);
        let text = ClipboardPayload::Text("hello".into());
        assert_eq!(cm.send_targets_for(&text), vec![manual]);

        // Crossing before the session is up lifts nothing.
        assert!(!pass_entry_gate(&cm, managed, || false));
        assert!(cm.awaits_first_entry(managed));
        // The first real entry lifts the wait, once (one save, one catch-up).
        assert!(pass_entry_gate(&cm, managed, || true));
        assert!(!pass_entry_gate(&cm, managed, || true));
        assert!(cm.get_state(managed).unwrap().0.entered);
        let mut targets = cm.send_targets_for(&text);
        targets.sort();
        assert_eq!(targets, vec![managed, manual]);
        // Manual clients and incoming return edges never trigger it, and
        // the session is not even looked at for them.
        assert!(!pass_entry_gate(&cm, manual, || unreachable!()));
        assert!(!pass_entry_gate(&cm, Service::ENTER_HANDLE_BEGIN, || {
            unreachable!()
        }));
    }

    #[test]
    fn create_client_action_makes_an_entered_connection() {
        // The path `Action::CreateClient` takes (T18).
        let cm = ClientManager::default();
        let handle = create_allowed_client(
            &cm,
            &sample_fp(1),
            Some("sample-b.local".into()),
            vec![ip(10)],
            4335,
            Position::Right,
        )
        .unwrap();
        let (config, _) = cm.get_state(handle).unwrap();
        assert!(config.entered);
        assert!(config.managed);
        assert!(!cm.awaits_first_entry(handle));
    }

    #[test]
    fn allowed_connection_has_no_gate_and_no_catch_up() {
        // Created after "Allow": entered from the start, so the first entry
        // neither saves nor re-sends the clipboard (T18).
        let cm = ClientManager::default();
        let allowed = cm
            .add_managed_connection(
                &sample_fp(1),
                None,
                vec![ip(10)],
                4335,
                Position::Right,
                true,
            )
            .unwrap();
        cm.activate_client(allowed);
        assert!(!cm.awaits_first_entry(allowed));
        assert!(!pass_entry_gate(&cm, allowed, || unreachable!()));
        assert!(!gate_opened_by(
            &cm,
            &[ICaptureEvent::ClientEntered(allowed)]
        ));
        let text = ClipboardPayload::Text("hello".into());
        assert!(cm.send_targets_for(&text).contains(&allowed));

        // A connection from before the allow step still waits (T072 rules).
        let legacy = cm
            .add_managed_connection(
                &sample_fp(2),
                None,
                vec![ip(11)],
                4336,
                Position::Left,
                false,
            )
            .unwrap();
        cm.activate_client(legacy);
        assert!(cm.awaits_first_entry(legacy));
        assert!(!cm.send_targets_for(&text).contains(&legacy));
        assert!(!pass_entry_gate(&cm, legacy, || false));
        assert!(!gate_opened_by(&cm, &[capture_begin(legacy)]));
        assert!(gate_opened_by(&cm, &[ICaptureEvent::ClientEntered(legacy)]));
        assert!(cm.send_targets_for(&text).contains(&legacy));
    }

    fn capture_begin(handle: ClientHandle) -> ICaptureEvent {
        ICaptureEvent::CaptureBegin {
            handle,
            handover: false,
            normalized_cursor: None,
            #[cfg(any(target_os = "macos", windows))]
            returning_files: None,
        }
    }

    #[test]
    fn only_client_entered_counts_as_entering() {
        // Capture sends `CaptureBegin` before it checks the peer's Hello,
        // so it is not an entry; `ClientEntered` comes after that check.
        assert_eq!(entered_client(&capture_begin(3)), None);
        assert_eq!(entered_client(&ICaptureEvent::ClientEntered(4)), Some(4));
        assert_eq!(entered_client(&ICaptureEvent::CaptureEnabled), None);
        assert_eq!(entered_client(&ICaptureEvent::PeerCommitUpdated(3)), None);
    }

    /// Feed capture events through the same steps as the main loop:
    /// `entered_client`, then the gate. `true` if any of them opened it.
    fn gate_opened_by(cm: &ClientManager, events: &[ICaptureEvent]) -> bool {
        let mut opened = false;
        for event in events {
            if let Some(handle) = entered_client(event) {
                opened |= pass_entry_gate(cm, handle, || true);
            }
        }
        opened
    }

    #[test]
    fn capture_begin_without_client_entered_keeps_the_gate_closed() {
        let cm = ClientManager::default();
        let managed = cm
            .add_managed_connection(
                &sample_fp(1),
                None,
                vec![ip(10)],
                4335,
                Position::Right,
                false,
            )
            .unwrap();
        cm.activate_client(managed);

        // A peer whose session is up but which never sends its Hello: every
        // crossing yields `CaptureBegin` and then an immediate release.
        let begins = [
            capture_begin(managed),
            ICaptureEvent::CaptureEnabled,
            capture_begin(managed),
        ];
        assert!(!gate_opened_by(&cm, &begins));
        assert!(cm.awaits_first_entry(managed));
        assert!(!cm.get_state(managed).unwrap().0.entered);
        let text = ClipboardPayload::Text("hello".into());
        assert!(!cm.send_targets_for(&text).contains(&managed));

        // Once its Hello is negotiated the crossing yields `ClientEntered`.
        let entered = [
            capture_begin(managed),
            ICaptureEvent::ClientEntered(managed),
        ];
        assert!(gate_opened_by(&cm, &entered));
        assert!(cm.get_state(managed).unwrap().0.entered);
    }

    #[test]
    fn catch_up_sends_what_the_rules_allow() {
        let me = sample_fp(1);
        let peer = sample_fp(2);
        let text = ClipboardPayload::Text("hello".into());
        let offer = ClipboardPayload::FileOffer(roamkey_proto::FileOffer {
            id: 7,
            total_bytes: 3,
            file_count: 1,
            names: vec!["a.txt".into()],
        });
        let known = |id| id == 7;
        assert_eq!(
            catch_up_skip_reason(&text, &me, Some(&peer), true, known),
            None
        );
        assert_eq!(
            catch_up_skip_reason(&offer, &me, Some(&peer), true, known),
            None
        );
        // Text from a third computer is passed on like any forward.
        assert_eq!(
            catch_up_skip_reason(&text, &sample_fp(3), Some(&peer), true, known),
            None
        );
        // The per-type switch is off.
        assert!(catch_up_skip_reason(&text, &me, Some(&peer), false, known).is_some());
        let long = ClipboardPayload::TextOffer(TextOffer {
            id: 7,
            bytes: 5000,
            sha256: [0; 32],
            age_ms: 0,
        });
        assert_eq!(
            catch_up_skip_reason(&long, &me, Some(&peer), true, known),
            None
        );
        // An offer this computer no longer serves.
        for offer in [&offer, &long] {
            assert!(catch_up_skip_reason(offer, &me, Some(&peer), true, |_| false).is_some());
        }
        // Never back to where it came from (compared normalized).
        assert!(
            catch_up_skip_reason(&text, &peer.to_uppercase(), Some(&peer), true, known).is_some()
        );
        let pull = ClipboardPayload::FilePull {
            offer_id: 7,
            token: 1,
        };
        assert!(catch_up_skip_reason(&pull, &me, Some(&peer), true, known).is_some());
    }

    // ----- revoking access ---------------------------------------------

    #[test]
    fn fingerprints_removed_from_the_file_are_revoked() {
        let entry = || IncomingPeerConfig::new_authorized("sample".into());
        // Letters, so the upper-case spelling differs.
        let (a, b, c) = (sample_fp(0xab), sample_fp(0x02), sample_fp(0xcd));
        let old = HashMap::from([(a.clone(), entry()), (b.clone(), entry())]);
        // b removed, a kept, c added.
        let new = HashMap::from([(a.clone(), entry()), (c.clone(), entry())]);
        assert_eq!(revoked_fingerprints(&old, &new), vec![b.clone()]);
        assert!(revoked_fingerprints(&old, &old).is_empty());
        // Sorted.
        assert_eq!(
            revoked_fingerprints(&old, &HashMap::new()),
            vec![b.clone(), a.clone()]
        );
        // Re-cased in the file: the handshake no longer lets a in, so its
        // sessions do not stay either.
        let recased = HashMap::from([(a.to_uppercase(), entry()), (b.clone(), entry())]);
        assert_eq!(revoked_fingerprints(&old, &recased), vec![a.clone()]);
        // An upper-case entry that never let anyone in revokes nothing.
        let upper_only = HashMap::from([(c.to_uppercase(), entry())]);
        assert!(revoked_fingerprints(&upper_only, &HashMap::new()).is_empty());
        // Twins of one fingerprint are revoked once, in normalized form.
        let twins = HashMap::from([(a.clone(), entry()), (a.to_uppercase(), entry())]);
        assert_eq!(revoked_fingerprints(&twins, &HashMap::new()), vec![a]);
    }

    #[test]
    fn removing_one_of_two_spellings_revokes_as_the_handshake_judges() {
        let entry = || IncomingPeerConfig::new_authorized("sample".into());
        let lower = sample_fp(0xab);
        let upper = lower.to_uppercase();
        let twins = || HashMap::from([(lower.clone(), entry()), (upper.clone(), entry())]);

        // Removing the upper-case entry: the lower-case one still lets the
        // peer in, so its sessions stay.
        let mut keys = twins();
        assert!(!remove_authorized_entry(&mut keys, &upper));
        assert!(is_authorized(&keys, &lower));

        // Removing the lower-case entry: the upper-case one left over is
        // never accepted by the handshake, so the peer has lost access and
        // its sessions are closed (instead of staying while every new
        // connection is refused).
        let mut keys = twins();
        assert!(remove_authorized_entry(&mut keys, &lower));
        assert!(keys.contains_key(&upper));
        assert!(!is_authorized(&keys, &lower));

        // The only entry: plainly revoked; an unknown key revokes too
        // (closing nothing, since no session can match it).
        let mut keys = HashMap::from([(lower.clone(), entry())]);
        assert!(remove_authorized_entry(&mut keys, &lower));
        assert!(keys.is_empty());
        assert!(remove_authorized_entry(&mut keys, "not a fingerprint"));
    }

    // ----- nothing blocking on the runtime thread ------------------------

    /// The service's main loop shares one thread with capture, the
    /// listener and the frontend; an interface or gateway query there
    /// stalls everything (about a second per call on some Windows
    /// machines). Outside the tests they only run through
    /// `identity::spawn_local_state`, on the blocking pool.
    #[test]
    fn main_loop_makes_no_network_queries() {
        let source = include_str!("service.rs");
        let code = source.split(concat!("#[cfg(", "test)]")).next().unwrap();
        for forbidden in [
            concat!("netdev", "::"),
            concat!("if_addrs", "::"),
            concat!("current_network_id", "("),
            concat!("NetworkSnapshot::", "capture"),
            concat!("local_addresses_with_kind", "("),
            concat!("lan_primary_address", "("),
            concat!("local_identity_and_network", "("),
            concat!("identity::local_identity", "("),
            concat!("computer_name", "("),
        ] {
            assert!(!code.contains(forbidden), "service.rs calls {forbidden}");
        }
    }

    // ----- group startup ordering ----------------------------------------

    /// The startup actions were computed from the state at `new()`. If a
    /// request is handled before the first tick, they must still run
    /// first, or a stale `Role` notification overwrites the newer one.
    /// `Service` cannot be built in a unit test, so this checks the
    /// call order in the source.
    #[test]
    fn group_startup_runs_before_any_other_group_input() {
        let source = include_str!("service.rs");
        let code = source.split(concat!("#[cfg(", "test)]")).next().unwrap();
        let body = |signature: &str| {
            let start = code.find(signature).expect(signature);
            let rest = &code[start..];
            let end = rest.find("\n    }\n").expect("end of fn");
            rest[..end].to_string()
        };
        let input = body("async fn group_input(");
        let startup = input
            .find("run_group_startup().await")
            .expect("startup call");
        let handle = input.find("self.group.handle(").expect("handle call");
        assert!(startup < handle, "group_input must run startup first");
        let tick = body("async fn on_group_tick(");
        let startup = tick
            .find("run_group_startup().await")
            .expect("startup call");
        let report = tick.find("self.group_report(").expect("report call");
        assert!(startup < report, "on_group_tick must run startup first");
        // The list is emptied before anything runs.
        let run = body("async fn run_group_startup(");
        let take = run
            .find("std::mem::take(&mut self.group_startup)")
            .expect("take");
        assert!(take < run.find("run_group_actions").expect("run"));
        // `group_report` (3 calls) and `group_input` (1) are the only entry points.
        assert_eq!(code.matches("self.group.handle(").count(), 4);
    }

    #[test]
    fn fastest_switch_blocked_while_pointer_on_client() {
        // Count forward: on Windows an `Instant` cannot go back past the last boot.
        let long_ago = Instant::now();
        let now = long_ago + FASTEST_SWITCH_COOLDOWN * 2;
        assert!(!fastest_switch_allowed(true, None, now));
        assert!(!fastest_switch_allowed(true, Some(long_ago), now));
    }

    #[test]
    fn fastest_switch_allowed_when_never_switched() {
        assert!(fastest_switch_allowed(false, None, Instant::now()));
    }

    #[test]
    fn fastest_switch_respects_cooldown() {
        let last = Instant::now();
        let just_short = last + FASTEST_SWITCH_COOLDOWN - Duration::from_millis(1);
        assert!(!fastest_switch_allowed(false, Some(last), last));
        assert!(!fastest_switch_allowed(false, Some(last), just_short));
        assert!(fastest_switch_allowed(
            false,
            Some(last),
            last + FASTEST_SWITCH_COOLDOWN
        ));
        assert!(fastest_switch_allowed(
            false,
            Some(last),
            last + FASTEST_SWITCH_COOLDOWN + Duration::from_secs(1)
        ));
    }

    #[test]
    fn pointer_on_client_follows_entry_session_and_age() {
        let since = Instant::now();
        let target = CaptureTarget {
            handle: 3,
            session: Some(7),
            since,
        };
        let soon = since + Duration::from_secs(1);
        // Entered on the session that is still current.
        assert!(pointer_on_client(Some(&target), 3, Some(7), soon));
        // Nothing entered, or a different client entered.
        assert!(!pointer_on_client(None, 3, Some(7), soon));
        assert!(!pointer_on_client(Some(&target), 4, Some(7), soon));
        // The session it entered on closed or was replaced: capture
        // released with it.
        assert!(!pointer_on_client(Some(&target), 3, None, soon));
        assert!(!pointer_on_client(Some(&target), 3, Some(8), soon));
        // An entry without a session can't hold a capture.
        let no_session = CaptureTarget {
            session: None,
            ..target
        };
        assert!(!pointer_on_client(Some(&no_session), 3, None, soon));
        // Past the age cap an unreported release is presumed.
        let almost = since + CAPTURE_TARGET_MAX_AGE - Duration::from_millis(1);
        assert!(pointer_on_client(Some(&target), 3, Some(7), almost));
        assert!(!pointer_on_client(
            Some(&target),
            3,
            Some(7),
            since + CAPTURE_TARGET_MAX_AGE
        ));
    }

    fn control(op: GroupOp) -> ProtoEvent {
        ProtoEvent::GroupControl(GroupControl { id: 7, op })
    }

    #[test]
    fn member_takes_group_frames_only_from_its_host() {
        let (host, other) = (sample_fp(1), sample_fp(2));
        let identify = control(GroupOp::Identify { secs: 4 });
        let grant = control(GroupOp::TakeoverGrant { epoch: 1 });
        let accepts = |role, owner: Option<&str>, former: Option<&str>, from: &str, msg| {
            accepts_host_frame(role, owner, former, from, msg)
        };
        assert!(accepts(Role::Member, Some(&host), None, &host, &identify));
        assert!(!accepts(Role::Member, Some(&host), None, &other, &identify));
        assert!(!accepts(Role::Standby, None, None, &host, &identify));
        // Updates, too (US2-10).
        let order = ProtoEvent::UpdateOrder(roamkey_proto::UpdateOrder {
            run: 1,
            attempt: 1,
            step: roamkey_proto::UpdateStep::Install,
            secs: 0,
            can_lead: true,
            version: "9.9.9".into(),
        });
        assert!(accepts(Role::Member, Some(&host), None, &host, &order));
        assert!(!accepts(Role::Member, Some(&host), None, &other, &order));
        assert!(!accepts(Role::Member, None, None, &host, &order));
        assert!(!accepts(Role::Standby, None, None, &host, &order));
        assert!(!accepts(Role::Host, None, Some(&host), &host, &order));
        // An order from below is never followed either.
        assert!(!accepts_member_frame(Some(&host), |_| true, &order));
        assert_eq!(group_frame_session(&order), GroupVia::Dial);
        // A new host: only repeated grants, only from the former host.
        assert!(accepts(Role::Host, Some(&host), Some(&host), &host, &grant));
        assert!(!accepts(
            Role::Host,
            Some(&host),
            Some(&host),
            &host,
            &identify
        ));
        assert!(!accepts(Role::Host, None, Some(&host), &other, &grant));
        assert!(!accepts(Role::Host, Some(&host), None, &host, &grant));
    }

    #[test]
    fn host_takes_control_frames_only_from_verified_members() {
        let member = sample_fp(1);
        let ack = control(GroupOp::LayoutAck { epoch: 0, seq: 1 });
        let is_member = |fp: &str| fp == member;
        assert!(accepts_member_frame(Some(&member), is_member, &ack));
        assert!(!accepts_member_frame(Some(&sample_fp(2)), is_member, &ack));
        assert!(!accepts_member_frame(None, |_| true, &ack));
        let layout = ProtoEvent::GroupLayout(layout_part(0, 1, 0, 1));
        assert!(!accepts_member_frame(Some(&member), is_member, &layout));
        let report = ProtoEvent::UpdateReport(roamkey_proto::UpdateReport {
            run: 0,
            attempt: 0,
            rev: 1,
            version: "0.20.0".into(),
            support: 0,
            state: 0,
            percent: 0,
            error: 0,
            flags: 0,
        });
        assert!(accepts_member_frame(Some(&member), is_member, &report));
        assert!(!accepts_member_frame(
            Some(&sample_fp(2)),
            is_member,
            &report
        ));
        assert!(!accepts_member_frame(None, |_| true, &report));
        assert_eq!(group_frame_session(&report), GroupVia::Listen);
    }

    #[test]
    fn answers_go_back_over_the_session_the_question_came_on() {
        for op in [
            GroupOp::TakeoverRequest,
            GroupOp::TakeoverGrantAck,
            GroupOp::OwnerTransferAck,
            GroupOp::DismissAck,
            GroupOp::LayoutAck { epoch: 0, seq: 0 },
        ] {
            assert_eq!(group_frame_session(&control(op)), GroupVia::Listen);
        }
        for op in [
            GroupOp::Identify { secs: 4 },
            GroupOp::TakeoverGrant { epoch: 1 },
            GroupOp::Dismiss { round: 1 },
        ] {
            assert_eq!(group_frame_session(&control(op)), GroupVia::Dial);
        }
        let layout = ProtoEvent::GroupLayout(layout_part(0, 1, 0, 1));
        assert_eq!(group_frame_session(&layout), GroupVia::Dial);
    }

    fn layout_part(epoch: u32, seq: u32, part: u16, parts: u16) -> GroupLayoutPart {
        GroupLayoutPart {
            epoch,
            seq,
            part,
            parts,
            host_fp: [1; 32],
            entries: vec![GroupLayoutEntry {
                fp: [part as u8; 32],
                x: part as i16,
                y: 0,
                os: roamkey_proto::GroupOs::Unknown,
                name: String::new(),
            }],
        }
    }

    #[test]
    fn layout_parts_are_assembled_in_any_order() {
        let mut a = LayoutAssembler::default();
        assert_eq!(a.add("h", layout_part(1, 5, 2, 3)), None);
        assert_eq!(a.add("h", layout_part(1, 5, 0, 3)), None);
        assert_eq!(a.add("h", layout_part(1, 5, 0, 3)), None, "repeated");
        let whole = a.add("h", layout_part(1, 5, 1, 3)).expect("complete");
        assert_eq!((whole.part, whole.parts), (0, 1));
        assert_eq!((whole.epoch, whole.seq), (1, 5));
        let xs: Vec<i16> = whole.entries.iter().map(|e| e.x).collect();
        assert_eq!(xs, [0, 1, 2]);
        // A resend is assembled again, so it is acknowledged again.
        assert!(a.add("h", layout_part(1, 6, 0, 1)).is_some());
        assert!(a.add("h", layout_part(1, 6, 0, 1)).is_some());
    }

    #[test]
    fn newer_layout_version_replaces_an_unfinished_one() {
        let mut a = LayoutAssembler::default();
        assert_eq!(a.add("h", layout_part(1, 5, 0, 2)), None);
        assert_eq!(a.add("h", layout_part(1, 6, 1, 2)), None);
        assert_eq!(a.add("h", layout_part(1, 5, 1, 2)), None, "older");
        let whole = a.add("h", layout_part(1, 6, 0, 2)).expect("complete");
        assert_eq!(whole.seq, 6);
        // Another sender, or the same one after its session ended, starts
        // over even with a lower version.
        assert_eq!(a.add("h", layout_part(9, 0, 0, 2)), None);
        assert!(a.add("i", layout_part(0, 1, 0, 1)).is_some());
        assert_eq!(a.add("h", layout_part(9, 0, 0, 2)), None);
        a.forget("h");
        assert!(a.add("h", layout_part(0, 1, 0, 1)).is_some());
    }

    /// Clients 0.. at `cells`, enabled, connected as given.
    fn arranged(cells: &[((i32, i32), bool)]) -> (Arrangement, Vec<KnownClient>) {
        let clients: Vec<KnownClient> = cells
            .iter()
            .enumerate()
            .map(|(i, (_, connected))| KnownClient {
                fingerprint: Some(sample_fp(i as u8 + 1)),
                connected: *connected,
                ..known_client(i as ClientHandle, true, Vec::new())
            })
            .collect();
        let arrangement = std::iter::once((sample_fp(0xff), Cell::ORIGIN))
            .chain(
                cells
                    .iter()
                    .enumerate()
                    .map(|(i, ((x, y), _))| (sample_fp(i as u8 + 1), Cell::new(*x, *y))),
            )
            .collect();
        (arrangement, clients)
    }

    #[test]
    fn host_barriers_lead_to_the_nearest_online_computer() {
        // 0 right of the host, 1 beyond it, 2 below 1 (never adjacent).
        let cells = |zero| [((1, 0), zero), ((2, 0), true), ((2, 1), true)];
        let (arrangement, clients) = arranged(&cells(true));
        let source = RouteSource::new(&arrangement, &clients);
        assert_eq!(source.host_barriers(), vec![(0, Position::Right)]);
        assert_eq!(source.cells.len(), 3);

        // Offline: skipped in a straight line, and the routes are rebuilt.
        let (arrangement, clients) = arranged(&cells(false));
        let offline = RouteSource::new(&arrangement, &clients);
        assert_ne!(offline, source);
        assert_eq!(offline.host_barriers(), vec![(1, Position::Right)]);

        // Disabled counts as offline.
        let (arrangement, mut clients) = arranged(&cells(true));
        clients[0].active = false;
        let disabled = RouteSource::new(&arrangement, &clients);
        assert_eq!(disabled.host_barriers(), vec![(1, Position::Right)]);
    }

    #[test]
    fn plain_barriers_follow_the_sides_of_enabled_clients() {
        let mut clients = vec![
            known_client(3, false, Vec::new()),
            known_client(1, false, Vec::new()),
            known_client(2, false, Vec::new()),
        ];
        clients[2].side = Position::Left;
        // Offline ones too; a side leads to one client only.
        assert_eq!(
            plain_barriers(&clients),
            vec![(2, Position::Left), (1, Position::Right)]
        );
        clients[2].active = false;
        assert_eq!(plain_barriers(&clients), vec![(1, Position::Right)]);
    }

    #[test]
    fn barrier_changes_are_only_the_difference() {
        let current = [(1, Position::Right), (2, Position::Left)];
        let wanted = [(1, Position::Right), (2, Position::Top)];
        assert_eq!(
            list_changes(&current, &wanted),
            (vec![(2, Position::Left)], vec![(2, Position::Top)])
        );
        assert_eq!(list_changes(&current, &current), (vec![], vec![]));
    }

    #[test]
    fn grid_crossings_follow_the_exits_and_others_the_entry_side() {
        let exits = ExitSpec {
            report_mask: crate::route::mask_bit(Position::Right),
            host_side: Some(Position::Top),
        };
        assert_eq!(
            entry_barriers(true, Position::Left, Some(&exits)),
            vec![
                (Position::Right, BarrierKind::ReportOnly),
                (Position::Top, BarrierKind::Return)
            ]
        );
        assert!(entry_barriers(true, Position::Left, None).is_empty());
        assert_eq!(
            entry_barriers(false, Position::Left, None),
            vec![(Position::Left, BarrierKind::Return)]
        );
    }

    #[test]
    fn grid_needs_all_hand_over_capabilities() {
        assert_eq!(
            group_caps(roamkey_proto::PROTOCOL_CAPABILITIES),
            (true, true)
        );
        assert_eq!(
            group_caps(CAP_GRID_V1 | CAP_ATOMIC_HANDOVER),
            (false, false)
        );
        assert_eq!(group_caps(CAP_GROUP_V1), (false, true));
    }

    // ----- which connection a discovered computer belongs to -------------

    fn resolved_peer(name: &str, fp: Option<u8>, address: u8) -> ResolvedPeer {
        ResolvedPeer {
            instance: normalize_mdns_name(name),
            addresses: vec![ip(address)],
            interfaces: HashMap::from([(ip(address), roamkey_ipc::IfaceKind::Wired)]),
            fingerprint: fp.map(sample_fp),
            disputed: false,
        }
    }

    /// A connection added by hand to `old-name`, last seen at address 10
    /// and with the user's own address 5.
    fn manual_connection(fp: Option<u8>) -> (ClientManager, ClientHandle, PrimaryCache) {
        let clients = ClientManager::default();
        let handle = clients.add_client();
        clients.set_config(
            handle,
            roamkey_ipc::ClientConfig {
                hostname: Some("Old-Name.local".into()),
                // Upper case, as a hand-edited file may have it.
                fingerprint: fp.map(|b| sample_fp(b).to_uppercase()),
                fix_ips: vec![ip(5)],
                ..Default::default()
            },
        );
        clients.set_fix_ips(handle, vec![ip(5)]);
        clients.set_discovered_ips(handle, vec![ip(10)]);
        let hints = PrimaryCache::default();
        hints.borrow_mut().insert("old-name".into(), ip(10));
        (clients, handle, hints)
    }

    fn dialed(clients: &ClientManager, handle: ClientHandle) -> Vec<IpAddr> {
        let mut ips: Vec<IpAddr> = clients.get_ips(handle).unwrap().into_iter().collect();
        ips.sort();
        ips
    }

    /// D02: the host name can change together with the network.
    #[test]
    fn same_certificate_under_a_new_name_updates_the_address() {
        let (clients, handle, hints) = manual_connection(Some(0xaa));
        let peer = resolved_peer("new-name", Some(0xaa), 20);
        hints.borrow_mut().insert("new-name".into(), ip(20));
        assert_eq!(
            apply_resolved(&clients, &hints, &peer),
            vec![(handle, true)]
        );
        assert_eq!(dialed(&clients, handle), vec![ip(5), ip(20)]);
        let (config, state) = clients.get_state(handle).unwrap();
        assert_eq!(config.fix_ips, vec![ip(5)]);
        assert_eq!(config.hostname.as_deref(), Some("Old-Name.local"));
        assert!(state.interfaces.contains_key(&ip(20)));
        // The old address no longer gets a head start.
        assert_eq!(hints.borrow().get("old-name"), None);
        assert_eq!(hints.borrow().get("new-name"), Some(&ip(20)));
        // The same advertisement again changes nothing.
        assert!(apply_resolved(&clients, &hints, &peer).is_empty());
    }

    #[test]
    fn same_name_with_another_certificate_does_not_touch_the_connection() {
        let (clients, handle, hints) = manual_connection(Some(0xaa));
        for disputed in [false, true] {
            // Discovery files the hint under the name before this runs.
            hints.borrow_mut().insert("old-name".into(), ip(66));
            let peer = ResolvedPeer {
                disputed,
                ..resolved_peer("old-name", Some(0xbb), 66)
            };
            assert!(apply_resolved(&clients, &hints, &peer).is_empty());
            assert_eq!(dialed(&clients, handle), vec![ip(5), ip(10)]);
            assert_eq!(hints.borrow().get("old-name"), None, "never dialed first");
        }
    }

    #[test]
    fn disputed_certificate_counts_only_together_with_the_name() {
        let (clients, handle, hints) = manual_connection(Some(0xaa));
        let elsewhere = ResolvedPeer {
            disputed: true,
            ..resolved_peer("new-name", Some(0xaa), 20)
        };
        assert!(apply_resolved(&clients, &hints, &elsewhere).is_empty());
        assert_eq!(dialed(&clients, handle), vec![ip(5), ip(10)]);
        assert_eq!(hints.borrow().get("old-name"), Some(&ip(10)));

        let same_name = ResolvedPeer {
            disputed: true,
            ..resolved_peer("old-name", Some(0xaa), 20)
        };
        assert_eq!(
            apply_resolved(&clients, &hints, &same_name),
            vec![(handle, true)]
        );
        assert_eq!(dialed(&clients, handle), vec![ip(5), ip(20)]);
    }

    #[test]
    fn without_a_certificate_on_both_sides_the_name_decides() {
        for (own, advertised) in [(None, Some(0xaa)), (Some(0xaa), None), (None, None)] {
            let (clients, handle, hints) = manual_connection(own);
            let other = resolved_peer("new-name", advertised, 20);
            assert!(apply_resolved(&clients, &hints, &other).is_empty());
            let same = resolved_peer("old-name", advertised, 30);
            assert_eq!(
                apply_resolved(&clients, &hints, &same),
                vec![(handle, true)]
            );
            assert_eq!(dialed(&clients, handle), vec![ip(5), ip(30)]);
            assert_eq!(hints.borrow().get("old-name"), Some(&ip(10)));
        }
    }
}
