//! Host and member state logic (research R05, R07–R10).
//!
//! [`GroupState`] is a pure state machine: it never touches the
//! network, files, the OS or the clock. The daemon feeds it [`Input`]s
//! — LAN advertisements, the current outgoing clients, incoming
//! sessions, the authorized list, user requests (Q01–Q08, Q14, Q15) and periodic
//! ticks, each with the current monotonic time in milliseconds — and
//! carries out the [`Action`]s it returns, in order, without further
//! checks.
//!
//! Driving it:
//!
//! 1. Build it with [`GroupState::new`] from the loaded configuration,
//!    then call [`GroupState::handle`] with [`Input::Tick`] once and
//!    execute the result (it publishes the initial advertisement).
//! 2. Call [`GroupState::handle`] for every input as it happens, and
//!    with [`Input::Tick`] every [`TICK_INTERVAL_MS`] (timers: the join
//!    observation window, the discovery round, the offline grace).
//! 3. After executing actions that change the outgoing clients or the
//!    authorized list, report the new state back
//!    ([`Input::Clients`], [`Input::Authorized`]); the same applies to
//!    changes made elsewhere (settings window, CLI).
//! 4. On frontend sync call [`GroupState::sync`].
//!
//! Trust boundary: [`Action::Authorize`] is only produced for a host
//! the user chose (Q04) or one picked by the automatic-join rule in
//! [`crate::roles`] (S01), and [`Action::CreateClient`] only for a
//! computer whose advertisement names this computer as its owner and
//! that the user allowed on this host (Q14) during this run (S02). A
//! computer that already has a connection in the configuration counts as
//! allowed: that connection is the record of the decision, so it is only
//! re-activated and re-addressed, never created again. Every other
//! computer naming this one as its owner is only listed as
//! [`DeviceStatus::WaitingApproval`]: no connection, no side, no data.

use std::collections::{BTreeMap, BTreeSet};
use std::net::IpAddr;

use roamkey_ipc::{
    ClientHandle, DeviceOs, DeviceStatus, DeviceTile, FrontendEvent, FrontendRequest, HostInfo,
    JoinPrompt, LocalIdentity, OwnerInfo, OwnerStatus, Position, Role,
    group::{move_to_side, next_free_side, normalize_fingerprint},
};

use crate::roles::{HostSighting, JoinContext, MAX_REMEMBERED_HOSTS, Millis, Verdict, decide_join};

/// How often the caller should send [`Input::Tick`].
pub const TICK_INTERVAL_MS: Millis = 500;
/// A discovery round ends after this long at the latest (FR-009).
pub const DISCOVERY_MAX_MS: Millis = 15_000;
/// ...or this long after the last new computer, once one was found.
pub const DISCOVERY_QUIET_MS: Millis = 4_000;
/// A computer whose advertisement was withdrawn is shown offline only
/// after this long without an advertisement or a connection (R10).
pub const OFFLINE_GRACE_MS: Millis = 10_000;
/// How long a requested [`Action::CreateClient`] reserves its side
/// while waiting for the client to show up in [`Input::Clients`].
pub const PENDING_CREATE_MS: Millis = 5_000;
/// At most this many computers are remembered as allowed but not yet
/// connected; further "allow" requests are ignored (data-model E07).
pub const MAX_APPROVED: usize = 32;

/// Value of the `join` key in the LAN advertisement.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub enum JoinMode {
    /// May be joined automatically.
    #[default]
    Auto,
    /// Asks the user before joining.
    Ask,
    /// The user disconnected; joins nothing until they act.
    Off,
}

/// The persisted part of the state (data-model E01).
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct GroupSettings {
    pub role: Role,
    /// Fingerprint of the host this computer belongs to.
    pub owner: Option<String>,
    /// Computer name of `owner`, for display while it is offline.
    pub owner_name: Option<String>,
    pub require_join_confirm: bool,
    /// The user pressed "disconnect"; no automatic joining until they
    /// act on this computer.
    pub suspended: bool,
}

/// A parsed version-1 LAN advertisement of another computer
/// (data-model E04). Values are untrusted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Advert {
    pub fingerprint: String,
    pub name: String,
    /// Host name, used to recognize a legacy manual connection.
    pub hostname: Option<String>,
    pub os: Option<DeviceOs>,
    pub role: Role,
    pub owner: Option<String>,
    pub join: JoinMode,
    /// Advertised addresses, primary first.
    pub addresses: Vec<IpAddr>,
    /// Port from the SRV record.
    pub port: u16,
    /// Several advertisements on the network currently claim this
    /// fingerprint and contradict each other (role, owner, join, port or
    /// addresses). The fields above then come from one of them (one that
    /// claims the host role, if any). A host makes no connection changes
    /// based on a disputed fingerprint; see [`crate::discovery`].
    pub disputed: bool,
}

/// What this computer should put in its own advertisement, on top of
/// identity, name, OS and addresses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdvertContent {
    pub role: Role,
    pub owner: Option<String>,
    pub join: JoinMode,
}

/// One entry of the authorized list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthorizedEntry {
    pub fingerprint: String,
    /// The entry's description.
    pub name: String,
}

/// One outgoing client as the daemon currently knows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnownClient {
    pub handle: ClientHandle,
    /// Configured fingerprint ([`roamkey_ipc::ClientConfig::fingerprint`]).
    pub fingerprint: Option<String>,
    /// Fingerprint the peer presented on the current or last
    /// connection, if any.
    pub peer_fingerprint: Option<String>,
    pub managed: bool,
    pub hostname: Option<String>,
    pub addresses: Vec<IpAddr>,
    pub port: u16,
    pub side: Position,
    pub active: bool,
    /// A session with the peer is established.
    pub connected: bool,
}

/// User requests handled here (Q01–Q08, Q14, Q15).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Request {
    BecomeHost,
    ExitHost,
    Discover,
    JoinHost(String),
    DeclineHost(String),
    DisconnectFromHost,
    SetRequireJoinConfirm(bool),
    MoveDevice(ClientHandle, Position),
    /// Q14: allow a computer that is waiting for approval.
    AllowDevice(String),
    /// Q15: ignore a computer that is waiting for approval.
    IgnoreDevice(String),
}

impl Request {
    /// The group request carried by `request`, if it is one.
    pub fn from_frontend(request: &FrontendRequest) -> Option<Self> {
        Some(match request {
            FrontendRequest::BecomeHost => Self::BecomeHost,
            FrontendRequest::ExitHost => Self::ExitHost,
            FrontendRequest::Discover => Self::Discover,
            FrontendRequest::JoinHost(fp) => Self::JoinHost(fp.clone()),
            FrontendRequest::DeclineHost(fp) => Self::DeclineHost(fp.clone()),
            FrontendRequest::DisconnectFromHost => Self::DisconnectFromHost,
            FrontendRequest::SetRequireJoinConfirm(on) => Self::SetRequireJoinConfirm(*on),
            FrontendRequest::MoveDevice(handle, side) => Self::MoveDevice(*handle, *side),
            FrontendRequest::AllowDevice(fp) => Self::AllowDevice(fp.clone()),
            FrontendRequest::IgnoreDevice(fp) => Self::IgnoreDevice(fp.clone()),
            _ => return None,
        })
    }
}

/// Everything the state machine reacts to.
#[derive(Debug, Clone)]
pub enum Input {
    /// Time passed; send every [`TICK_INTERVAL_MS`].
    Tick,
    Request(Request),
    /// A version-1 advertisement was resolved or updated.
    AdvertSeen(Advert),
    /// Discovery reported the computer's advertisement as withdrawn.
    AdvertRemoved {
        fingerprint: String,
    },
    /// Full current list of outgoing clients.
    Clients(Vec<KnownClient>),
    /// Dialing `handle` failed because the peer presented a different
    /// fingerprint than expected (S03).
    ClientFingerprintMismatch {
        handle: ClientHandle,
    },
    /// An incoming session from `fingerprint` was established.
    IncomingConnected {
        fingerprint: String,
    },
    /// An incoming session from `fingerprint` ended.
    IncomingDisconnected {
        fingerprint: String,
    },
    /// Full current authorized list.
    Authorized(Vec<AuthorizedEntry>),
    /// This computer's name or address changed.
    LocalIdentity(LocalIdentity),
}

/// What the caller must do, in the order given.
#[derive(Debug, Clone)]
pub enum Action {
    /// Remove `fingerprint` from the authorized list.
    Unauthorize { fingerprint: String },
    /// Close every established incoming session (input and file
    /// transfer) whose peer presents `fingerprint` (S04).
    CloseIncoming { fingerprint: String },
    /// Add `fingerprint` to the authorized list as
    /// `IncomingPeerConfig::new_authorized(name)`.
    Authorize { fingerprint: String, name: String },
    /// Create and activate an outgoing client:
    /// `ClientConfig::new_connection()` with `fingerprint`,
    /// `managed = true`, `pos = side`, these addresses and port.
    CreateClient {
        fingerprint: String,
        name: String,
        hostname: Option<String>,
        addresses: Vec<IpAddr>,
        port: u16,
        side: Position,
    },
    /// Record `fingerprint` on an existing (legacy, manual) client so
    /// it is verified when dialing; nothing else about it changes.
    ClaimClient {
        handle: ClientHandle,
        fingerprint: String,
    },
    /// Replace the addresses and port of a managed client.
    UpdateClientAddress {
        handle: ClientHandle,
        addresses: Vec<IpAddr>,
        port: u16,
    },
    /// Activate or deactivate a client.
    SetClientActive { handle: ClientHandle, active: bool },
    /// Move a client to another side (like `UpdatePosition`).
    SetClientSide {
        handle: ClientHandle,
        side: Position,
    },
    /// Copy these values into the configuration.
    StoreSettings(GroupSettings),
    /// Write the configuration file.
    SaveConfig,
    /// Re-publish this computer's advertisement with this content.
    UpdateAdvert(AdvertContent),
    /// Send a fresh discovery query.
    RestartDiscoveryQuery,
    /// Send this event to the frontends (boxed: the event type is large).
    Notify(Box<FrontendEvent>),
}

impl PartialEq for Action {
    /// `FrontendEvent` has no `PartialEq` (some payloads lack it), so
    /// actions compare by their debug rendering, which covers every
    /// field. Meant for tests and de-duplication, not hot paths.
    fn eq(&self, other: &Self) -> bool {
        format!("{self:?}") == format!("{other:?}")
    }
}

#[derive(Debug, Clone)]
struct Peer {
    advert: Advert,
    present: bool,
    first_seen: Millis,
    /// Since when it has been advertising the host role.
    host_since: Option<Millis>,
    removed_at: Option<Millis>,
}

impl Peer {
    /// Advertising, or withdrawn less than [`OFFLINE_GRACE_MS`] ago.
    fn online(&self, now: Millis) -> bool {
        self.present
            || self
                .removed_at
                .is_some_and(|at| now < at.saturating_add(OFFLINE_GRACE_MS))
    }
}

#[derive(Debug, Clone, Copy)]
struct Pending {
    side: Position,
    since: Millis,
}

#[derive(Debug, Clone)]
struct Round {
    started: Millis,
    known: BTreeSet<String>,
    new: BTreeSet<String>,
    last_new: Millis,
}

/// See the module documentation.
#[derive(Debug, Clone)]
pub struct GroupState {
    local: LocalIdentity,
    me: String,
    settings: GroupSettings,
    stored: GroupSettings,
    /// Normalized fingerprint (or a value that matches nothing) → name.
    authorized: BTreeMap<String, String>,
    peers: BTreeMap<String, Peer>,
    clients: Vec<KnownClient>,
    pending: BTreeMap<String, Pending>,
    mismatched: BTreeSet<ClientHandle>,
    /// Computers not to list or connect until the next discovery round
    /// or "make this the host" (Q03, Q01), from two sources: the user
    /// deleted their managed client (which also withdraws the approval,
    /// so they wait for approval again afterwards), or the user ignored
    /// them while they waited for approval (Q15). Memory only.
    dismissed: BTreeSet<String>,
    /// Computers the user allowed (Q14) whose connection does not exist
    /// yet, at most [`MAX_APPROVED`]. Left as soon as the connection shows
    /// up in [`Input::Clients`] (from then on the connection is the
    /// record), when it is deleted, and when this computer stops being
    /// the host. Memory only.
    approved: BTreeSet<String>,
    incoming: BTreeMap<String, u32>,
    declined: BTreeSet<String>,
    /// Distinct other computers seen advertising the host role during
    /// this run, in any state of this computer (host, member, legacy
    /// trusted, nobody's), at most [`MAX_REMEMBERED_HOSTS`];
    /// `hosts_seen_full` once more turned up. Never forgotten during the
    /// run, so a forged withdrawal cannot make "two hosts" look like "one
    /// host" (see [`crate::roles`]). Only consulted while belonging to
    /// nobody.
    hosts_seen: BTreeSet<String>,
    hosts_seen_full: bool,
    /// Disputed fingerprints already warned about (one warning each per
    /// dispute).
    disputed_warned: BTreeSet<String>,
    prompt: JoinPrompt,
    order: Vec<String>,
    round: Option<Round>,
    now: Millis,
    dirty: bool,
    sent_advert: Option<AdvertContent>,
    sent_identity: Option<LocalIdentity>,
    sent_role: Option<(Role, Option<OwnerInfo>)>,
    sent_hosts: Option<(Vec<HostInfo>, JoinPrompt)>,
    sent_devices: Option<Vec<DeviceTile>>,
    sent_confirm: Option<bool>,
}

impl GroupState {
    /// `settings` is the configuration as loaded (with the role already
    /// inferred for legacy files, research R02); it is only written back
    /// once something changes.
    pub fn new(
        local: LocalIdentity,
        settings: GroupSettings,
        authorized: Vec<AuthorizedEntry>,
        clients: Vec<KnownClient>,
    ) -> Self {
        let me = untrusted_key(&local.fingerprint);
        let settings = GroupSettings {
            owner: settings.owner.as_deref().and_then(non_empty_key),
            ..settings
        };
        let mut state = Self {
            local,
            me,
            stored: settings.clone(),
            settings,
            authorized: BTreeMap::new(),
            peers: BTreeMap::new(),
            clients: Vec::new(),
            pending: BTreeMap::new(),
            mismatched: BTreeSet::new(),
            dismissed: BTreeSet::new(),
            approved: BTreeSet::new(),
            incoming: BTreeMap::new(),
            declined: BTreeSet::new(),
            hosts_seen: BTreeSet::new(),
            hosts_seen_full: false,
            disputed_warned: BTreeSet::new(),
            prompt: JoinPrompt::None,
            order: Vec::new(),
            round: None,
            now: 0,
            dirty: false,
            sent_advert: None,
            sent_identity: None,
            sent_role: None,
            sent_hosts: None,
            sent_devices: None,
            sent_confirm: None,
        };
        state.set_authorized(authorized);
        state.set_clients(clients);
        state
    }

    pub fn settings(&self) -> &GroupSettings {
        &self.settings
    }

    pub fn role(&self) -> Role {
        self.settings.role
    }

    /// Whether a discovery round is running.
    pub fn discovering(&self) -> bool {
        self.round.is_some()
    }

    /// Process one input at monotonic time `now`.
    pub fn handle(&mut self, input: Input, now: Millis) -> Vec<Action> {
        self.now = self.now.max(now);
        let mut out = Vec::new();
        match input {
            Input::Tick => {}
            Input::Request(request) => self.request(request, &mut out),
            Input::AdvertSeen(advert) => self.advert_seen(advert),
            Input::AdvertRemoved { fingerprint } => {
                let now = self.now;
                let peer = normalize_fingerprint(&fingerprint)
                    .and_then(|fp| self.peers.get_mut(&fp))
                    .filter(|p| p.present);
                if let Some(peer) = peer {
                    peer.present = false;
                    peer.host_since = None;
                    peer.removed_at = Some(now);
                }
            }
            Input::Clients(clients) => self.set_clients(clients),
            Input::ClientFingerprintMismatch { handle } => {
                log::warn!("client {handle} presented an unexpected certificate fingerprint");
                self.mismatched.insert(handle);
            }
            Input::IncomingConnected { fingerprint } => {
                if let Some(fp) = normalize_fingerprint(&fingerprint) {
                    *self.incoming.entry(fp).or_default() += 1;
                }
            }
            Input::IncomingDisconnected { fingerprint } => {
                if let Some(fp) = normalize_fingerprint(&fingerprint) {
                    let remaining = self.incoming.get(&fp).map_or(0, |n| n.saturating_sub(1));
                    if remaining == 0 {
                        self.incoming.remove(&fp);
                    } else {
                        self.incoming.insert(fp, remaining);
                    }
                }
            }
            Input::Authorized(entries) => self.set_authorized(entries),
            Input::LocalIdentity(local) => {
                self.me = untrusted_key(&local.fingerprint);
                // This computer's own advertisement never counts.
                self.hosts_seen.remove(&self.me);
                self.local = local;
            }
        }
        self.settle(&mut out);
        out
    }

    /// Every frontend event, for a frontend that just connected
    /// (V01–V04, V07, plus V05 while a round runs).
    pub fn sync(&mut self) -> Vec<Action> {
        let mut out = vec![
            notify(FrontendEvent::LocalIdentity(self.local.clone())),
            self.role_event(),
            self.hosts_event(),
            notify(FrontendEvent::Devices(self.tiles())),
            notify(FrontendEvent::RequireJoinConfirm(
                self.settings.require_join_confirm,
            )),
        ];
        if self.round.is_some() {
            out.push(notify(FrontendEvent::DiscoveryStarted));
        }
        self.sent_identity = Some(self.local.clone());
        self.sent_role = Some(self.role_value());
        self.sent_hosts = Some(self.hosts_value());
        self.sent_devices = Some(self.tiles());
        self.sent_confirm = Some(self.settings.require_join_confirm);
        out
    }

    // ----- inputs -----------------------------------------------------

    fn advert_seen(&mut self, advert: Advert) {
        let Some(fp) = normalize_fingerprint(&advert.fingerprint) else {
            log::debug!("ignoring advertisement with an invalid fingerprint");
            return;
        };
        if fp == self.me {
            return;
        }
        let name = display_name(&advert.name, &fp);
        let advert = Advert {
            fingerprint: fp.clone(),
            name,
            owner: advert.owner.as_deref().and_then(normalize_fingerprint),
            ..advert
        };
        if advert.disputed {
            if self.disputed_warned.insert(fp.clone()) {
                log::warn!(
                    "advertisements for {fp} contradict each other; not changing \
                     connections based on them until that ends"
                );
            }
        } else if self.disputed_warned.remove(&fp) {
            log::info!("advertisements for {fp} agree again");
        }
        if advert.role == Role::Host {
            self.remember_host(&fp);
        }
        let now = self.now;
        match self.peers.get_mut(&fp) {
            Some(peer) => {
                let was_host = peer.present && peer.advert.role == Role::Host;
                peer.host_since = match advert.role {
                    Role::Host if was_host => peer.host_since,
                    Role::Host => Some(now),
                    _ => None,
                };
                if !peer.present {
                    peer.first_seen = now;
                }
                peer.present = true;
                peer.removed_at = None;
                peer.advert = advert;
            }
            None => {
                let host_since = (advert.role == Role::Host).then_some(now);
                self.peers.insert(
                    fp,
                    Peer {
                        advert,
                        present: true,
                        first_seen: now,
                        host_since,
                        removed_at: None,
                    },
                );
            }
        }
    }

    /// Remember another computer advertising the host role, whatever this
    /// computer's own state: the memory must already hold every host by
    /// the time this computer comes to belong to nobody (stepping down as
    /// host, its last legacy authorization removed), or a forged
    /// withdrawal made earlier could leave only one host in it.
    fn remember_host(&mut self, fp: &str) {
        if self.hosts_seen.contains(fp) {
            return;
        }
        if self.hosts_seen.len() < MAX_REMEMBERED_HOSTS {
            self.hosts_seen.insert(fp.to_owned());
        } else {
            self.hosts_seen_full = true;
        }
    }

    fn set_clients(&mut self, clients: Vec<KnownClient>) {
        let previous: BTreeSet<String> = self
            .clients
            .iter()
            .filter(|c| c.managed)
            .filter_map(|c| c.fingerprint.clone())
            .collect();
        self.clients = clients
            .into_iter()
            .map(|c| KnownClient {
                fingerprint: c.fingerprint.as_deref().and_then(non_empty_key),
                peer_fingerprint: c
                    .peer_fingerprint
                    .as_deref()
                    .and_then(normalize_fingerprint),
                ..c
            })
            .collect();
        for client in &self.clients {
            if client.connected {
                self.mismatched.remove(&client.handle);
            }
            if let Some(fp) = &client.fingerprint {
                self.pending.remove(fp);
            }
            // Its connection now records the approval.
            for fp in [&client.fingerprint, &client.peer_fingerprint]
                .into_iter()
                .flatten()
            {
                self.approved.remove(fp);
            }
        }
        let current: BTreeSet<&String> = self
            .clients
            .iter()
            .filter_map(|c| c.fingerprint.as_ref())
            .collect();
        for fp in previous {
            if !current.contains(&fp) {
                // Deleted in the settings window, the CLI or the file:
                // that withdraws the approval too (asked again after the
                // next discovery round).
                self.approved.remove(&fp);
                self.dismissed.insert(fp);
            }
        }
        let handles: BTreeSet<ClientHandle> = self.clients.iter().map(|c| c.handle).collect();
        self.mismatched.retain(|h| handles.contains(h));
    }

    fn set_authorized(&mut self, entries: Vec<AuthorizedEntry>) {
        self.authorized = entries
            .into_iter()
            .filter_map(|e| non_empty_key(&e.fingerprint).map(|fp| (fp, e.name)))
            .collect();
    }

    // ----- requests ---------------------------------------------------

    fn request(&mut self, request: Request, out: &mut Vec<Action>) {
        let role = self.settings.role;
        match request {
            Request::BecomeHost if role == Role::Standby => {
                self.settings.role = Role::Host;
                self.settings.suspended = false;
                self.prompt = JoinPrompt::None;
                // Counted before the dismissed ones reappear, so they count
                // as new in this round.
                self.start_round(out);
                self.dismissed.clear();
            }
            Request::ExitHost if role == Role::Host => {
                for client in self.clients.iter_mut().filter(|c| c.managed && c.active) {
                    client.active = false;
                    out.push(Action::SetClientActive {
                        handle: client.handle,
                        active: false,
                    });
                }
                self.pending.clear();
                self.approved.clear();
                self.round = None;
                self.settings.role = Role::Standby;
                self.dirty = true;
            }
            Request::Discover if role == Role::Host => {
                self.start_round(out);
                self.dismissed.clear();
            }
            Request::JoinHost(raw) if role != Role::Host => {
                let host = normalize_fingerprint(&raw).and_then(|fp| {
                    self.peers
                        .get(&fp)
                        .filter(|p| p.present && p.advert.role == Role::Host)
                        .map(|p| (fp, p.advert.name.clone()))
                });
                match host {
                    Some((fp, name)) => self.join(fp, name, out),
                    None => log::info!("not joining: that host is not on the network"),
                }
            }
            Request::DeclineHost(raw) => {
                if let Some(fp) = normalize_fingerprint(&raw) {
                    self.declined.insert(fp);
                }
            }
            Request::DisconnectFromHost if role == Role::Member => self.disconnect(out),
            Request::SetRequireJoinConfirm(on) => {
                if self.settings.require_join_confirm != on {
                    self.settings.require_join_confirm = on;
                    self.dirty = true;
                }
            }
            Request::MoveDevice(handle, side) if role == Role::Host => {
                self.move_device(handle, side, out)
            }
            Request::AllowDevice(raw) => match self.waiting_for_approval(&raw) {
                Some(_) if self.approved.len() >= MAX_APPROVED => {
                    log::info!("not allowing: too many computers allowed but not yet connected");
                }
                Some(fp) => {
                    log::info!("allowed {}", self.peer_name(&fp));
                    self.approved.insert(fp);
                }
                None => log::info!("ignoring allow: that computer is not waiting for approval"),
            },
            Request::IgnoreDevice(raw) => match self.waiting_for_approval(&raw) {
                Some(fp) => {
                    log::info!("ignoring {} until the next discovery", self.peer_name(&fp));
                    self.dismissed.insert(fp);
                }
                None => log::info!("not ignoring: that computer is not waiting for approval"),
            },
            request => log::info!("ignoring {request:?}: not applicable as {role:?}"),
        }
    }

    fn start_round(&mut self, out: &mut Vec<Action>) {
        let mut known: BTreeSet<String> = self
            .tiles()
            .into_iter()
            .filter_map(|t| t.fingerprint)
            .collect();
        known.extend(
            self.clients
                .iter()
                .filter_map(|c| c.peer_fingerprint.clone()),
        );
        self.round = Some(Round {
            started: self.now,
            known,
            new: BTreeSet::new(),
            last_new: self.now,
        });
        out.push(Action::RestartDiscoveryQuery);
        out.push(notify(FrontendEvent::DiscoveryStarted));
    }

    /// Belong to `fp` from now on (S01: only called for a host the user
    /// chose, or one the join rule picked).
    fn join(&mut self, fp: String, name: String, out: &mut Vec<Action>) {
        if let Some(old) = self.settings.owner.clone().filter(|old| *old != fp) {
            // Switching hosts: the previous one loses access first.
            self.revoke(old, out);
        }
        out.push(Action::Authorize {
            fingerprint: fp.clone(),
            name: name.clone(),
        });
        self.authorized.insert(fp.clone(), name.clone());
        self.declined.remove(&fp);
        self.settings.owner = Some(fp);
        self.settings.owner_name = Some(name);
        self.settings.suspended = false;
        self.settings.role = Role::Member;
        self.prompt = JoinPrompt::None;
        self.dirty = true;
    }

    fn revoke(&mut self, fp: String, out: &mut Vec<Action>) {
        out.push(Action::Unauthorize {
            fingerprint: fp.clone(),
        });
        out.push(Action::CloseIncoming {
            fingerprint: fp.clone(),
        });
        self.authorized.remove(&fp);
    }

    fn disconnect(&mut self, out: &mut Vec<Action>) {
        let Some((fp, name)) = self.current_owner() else {
            log::info!("ignoring disconnect: no host to disconnect from");
            return;
        };
        self.revoke(fp.clone(), out);
        // Remember it so "reconnect" can be offered (R09).
        self.settings.owner = Some(fp);
        self.settings.owner_name = Some(name);
        self.settings.suspended = true;
        self.settings.role = Role::Standby;
        self.dirty = true;
    }

    fn move_device(&mut self, handle: ClientHandle, side: Position, out: &mut Vec<Action>) {
        if !self.clients.iter().any(|c| c.handle == handle) {
            log::info!("ignoring move of unknown client {handle}");
            return;
        }
        if self.pending.values().any(|p| p.side == side) {
            log::info!("ignoring move to {side}: a computer is being placed there");
            return;
        }
        let sides: Vec<(ClientHandle, Option<Position>)> = self
            .clients
            .iter()
            .map(|c| (c.handle, Some(c.side)))
            .collect();
        for (h, new_side) in move_to_side(&sides, &handle, side) {
            let Some(new_side) = new_side else { continue };
            let client = self
                .clients
                .iter_mut()
                .find(|c| c.handle == h)
                .filter(|c| c.side != new_side);
            if let Some(client) = client {
                client.side = new_side;
                out.push(Action::SetClientSide {
                    handle: h,
                    side: new_side,
                });
                self.dirty = true;
            }
        }
    }

    // ----- derived state ----------------------------------------------

    fn settle(&mut self, out: &mut Vec<Action>) {
        if self.settings.role == Role::Host {
            self.reconcile_host(out);
        } else {
            // Only a host dials managed clients (S02).
            for client in self.clients.iter_mut().filter(|c| c.managed && c.active) {
                client.active = false;
                out.push(Action::SetClientActive {
                    handle: client.handle,
                    active: false,
                });
                self.dirty = true;
            }
            self.pending.clear();
            self.approved.clear();
            self.round = None;
            // A join changes what the rules see; evaluate once more so
            // the prompt and role reflect the new owner.
            if self.evaluate_member(out) {
                self.evaluate_member(out);
            }
        }
        let now = self.now;
        self.pending
            .retain(|_, p| now < p.since.saturating_add(PENDING_CREATE_MS));
        let with_client: BTreeSet<String> = self
            .clients
            .iter()
            .flat_map(|c| [c.fingerprint.clone(), c.peer_fingerprint.clone()])
            .flatten()
            .collect();
        self.peers
            .retain(|fp, p| p.online(now) || with_client.contains(fp));
        let tiles = self.tiles();
        self.update_round(&tiles, out);
        self.flush(tiles, out);
    }

    /// Returns whether this computer joined a host.
    fn evaluate_member(&mut self, out: &mut Vec<Action>) -> bool {
        let hosts: Vec<HostSighting> = self
            .peers
            .iter()
            .filter(|(_, p)| p.present)
            .filter_map(|(fp, p)| {
                p.host_since.map(|since| HostSighting {
                    fingerprint: fp.clone(),
                    host_since: since,
                })
            })
            .collect();
        let legacy: BTreeSet<String> = if self.settings.owner.is_none() {
            self.authorized.keys().cloned().collect()
        } else {
            BTreeSet::new()
        };
        let hosts_seen = if self.hosts_seen_full {
            MAX_REMEMBERED_HOSTS + 1
        } else {
            self.hosts_seen.len()
        };
        let owner = self.settings.owner.clone();
        let decision = decide_join(&JoinContext {
            role: self.settings.role,
            suspended: self.settings.suspended,
            require_confirm: self.settings.require_join_confirm,
            owner: owner.as_deref(),
            owner_authorized: owner
                .as_ref()
                .is_some_and(|o| self.authorized.contains_key(o)),
            legacy_trusted: &legacy,
            declined: &self.declined,
            hosts_seen,
            hosts: &hosts,
            now: self.now,
        });
        self.prompt = match decision.verdict {
            Verdict::Prompt(prompt) => prompt,
            Verdict::AutoJoin { fingerprint } => {
                let name = self
                    .peers
                    .get(&fingerprint)
                    .map(|p| p.advert.name.clone())
                    .unwrap_or_else(|| display_name("", &fingerprint));
                log::info!("joining host {name} automatically");
                self.join(fingerprint, name, out);
                return true;
            }
            Verdict::Idle | Verdict::Wait { .. } => JoinPrompt::None,
        };
        match decision.owner_host {
            Some(fp) => {
                if self.settings.owner.is_none() && self.incoming.contains_key(&fp) {
                    // A legacy authorized computer showed up as a host and
                    // connected: it is the owner (research R02).
                    let name = self.peer_name(&fp);
                    self.settings.owner = Some(fp);
                    self.settings.owner_name = Some(name);
                    self.dirty = true;
                }
                if self.settings.role == Role::Standby {
                    self.settings.role = Role::Member;
                    self.dirty = true;
                }
            }
            None => {
                // The owner is on the network but no longer a host (it
                // stepped down): back to the home screen, still owned.
                let stepped_down = self.trusted().iter().any(|fp| {
                    self.peers
                        .get(fp)
                        .is_some_and(|p| p.present && p.advert.role != Role::Host)
                });
                if self.settings.role == Role::Member && stepped_down {
                    self.settings.role = Role::Standby;
                    self.dirty = true;
                }
            }
        }
        false
    }

    fn reconcile_host(&mut self, out: &mut Vec<Action>) {
        self.prompt = JoinPrompt::None;
        let me = self.me.clone();
        let mut owned: Vec<(usize, Millis, String)> = self
            .peers
            .iter()
            .filter(|(_, p)| p.advert.role != Role::Host && p.advert.owner.as_ref() == Some(&me))
            // Disputed: neither create, claim, re-address nor deactivate
            // based on it; an existing connection stays as it is.
            .filter(|(_, p)| !p.advert.disputed)
            .map(|(fp, p)| (self.order_index(fp), p.first_seen, fp.clone()))
            .collect();
        owned.sort();

        for (_, _, fp) in owned {
            let peer = self.peers[&fp].clone();
            let advert = &peer.advert;
            if let Some(idx) = self.client_index(&fp) {
                let client = &mut self.clients[idx];
                if client.fingerprint.is_none() {
                    client.fingerprint = Some(fp.clone());
                    out.push(Action::ClaimClient {
                        handle: client.handle,
                        fingerprint: fp.clone(),
                    });
                    self.dirty = true;
                }
                if client.managed {
                    if peer.present
                        && !advert.addresses.is_empty()
                        && (client.addresses != advert.addresses || client.port != advert.port)
                    {
                        client.addresses = advert.addresses.clone();
                        client.port = advert.port;
                        out.push(Action::UpdateClientAddress {
                            handle: client.handle,
                            addresses: advert.addresses.clone(),
                            port: advert.port,
                        });
                        self.dirty = true;
                    }
                    let active = advert.join != JoinMode::Off;
                    if client.active != active {
                        client.active = active;
                        out.push(Action::SetClientActive {
                            handle: client.handle,
                            active,
                        });
                        self.dirty = true;
                    }
                }
                continue;
            }
            // S02: a new connection only for a computer the user allowed;
            // the others wait for approval (see `awaits_approval`).
            if !self.approved.contains(&fp)
                || !peer.present
                || advert.join == JoinMode::Off
                || self.pending.contains_key(&fp)
                || self.dismissed.contains(&fp)
                || self.legacy_candidate(advert).is_some()
            {
                continue;
            }
            let occupied = self
                .clients
                .iter()
                .map(|c| c.side)
                .chain(self.pending.values().map(|p| p.side));
            let Some(side) = next_free_side(occupied) else {
                // Shown as waiting to be arranged (FR-021).
                continue;
            };
            self.pending.insert(
                fp.clone(),
                Pending {
                    side,
                    since: self.now,
                },
            );
            out.push(Action::CreateClient {
                fingerprint: fp,
                name: advert.name.clone(),
                hostname: advert.hostname.clone(),
                addresses: advert.addresses.clone(),
                port: advert.port,
                side,
            });
            self.dirty = true;
        }

        // Stop dialing managed clients that no longer belong here (S02).
        for client in self.clients.iter_mut().filter(|c| c.managed && c.active) {
            let foreign = client
                .fingerprint
                .as_ref()
                .and_then(|fp| self.peers.get(fp))
                .is_some_and(|p| {
                    p.present
                        && !p.advert.disputed
                        && (p.advert.role == Role::Host || p.advert.owner.as_ref() != Some(&me))
                });
            if foreign {
                client.active = false;
                out.push(Action::SetClientActive {
                    handle: client.handle,
                    active: false,
                });
                self.dirty = true;
            }
        }
    }

    fn update_round(&mut self, tiles: &[DeviceTile], out: &mut Vec<Action>) {
        let now = self.now;
        let Some(round) = self.round.as_mut() else {
            return;
        };
        for fp in tiles.iter().filter_map(|t| t.fingerprint.as_ref()) {
            if !round.known.contains(fp) && round.new.insert(fp.clone()) {
                round.last_new = now;
            }
        }
        let elapsed = now.saturating_sub(round.started);
        let quiet = now.saturating_sub(round.last_new);
        if elapsed >= DISCOVERY_MAX_MS || (!round.new.is_empty() && quiet >= DISCOVERY_QUIET_MS) {
            // Only new computers still listed now: one ignored or gone
            // since it turned up is not reported as found.
            let listed_new = |waiting_only: bool| {
                tiles
                    .iter()
                    .filter(|t| !waiting_only || t.status == DeviceStatus::WaitingApproval)
                    .filter_map(|t| t.fingerprint.as_ref())
                    .filter(|fp| round.new.contains(*fp))
                    .collect::<BTreeSet<_>>()
                    .len()
            };
            let new_devices = u32::try_from(listed_new(false)).unwrap_or(u32::MAX);
            let awaiting = listed_new(true);
            let awaiting_approval = u32::try_from(awaiting).unwrap_or(u32::MAX);
            self.round = None;
            out.push(notify(FrontendEvent::DiscoveryFinished {
                new_devices,
                awaiting_approval,
            }));
        }
    }

    fn flush(&mut self, tiles: Vec<DeviceTile>, out: &mut Vec<Action>) {
        if self.settings != self.stored {
            self.stored = self.settings.clone();
            out.push(Action::StoreSettings(self.settings.clone()));
            self.dirty = true;
        }
        if std::mem::take(&mut self.dirty) {
            out.push(Action::SaveConfig);
        }
        let advert = self.advert_content();
        if self.sent_advert.as_ref() != Some(&advert) {
            self.sent_advert = Some(advert.clone());
            out.push(Action::UpdateAdvert(advert));
        }
        if self.sent_identity.as_ref() != Some(&self.local) {
            self.sent_identity = Some(self.local.clone());
            out.push(notify(FrontendEvent::LocalIdentity(self.local.clone())));
        }
        let role = self.role_value();
        if self.sent_role.as_ref() != Some(&role) {
            out.push(self.role_event());
            self.sent_role = Some(role);
        }
        let hosts = self.hosts_value();
        if self.sent_hosts.as_ref() != Some(&hosts) {
            out.push(self.hosts_event());
            self.sent_hosts = Some(hosts);
        }
        if self.sent_devices.as_ref() != Some(&tiles) {
            out.push(notify(FrontendEvent::Devices(tiles.clone())));
            self.sent_devices = Some(tiles);
        }
        let confirm = self.settings.require_join_confirm;
        if self.sent_confirm != Some(confirm) {
            self.sent_confirm = Some(confirm);
            out.push(notify(FrontendEvent::RequireJoinConfirm(confirm)));
        }
    }

    // ----- views ------------------------------------------------------

    fn advert_content(&self) -> AdvertContent {
        let join = if self.settings.suspended {
            JoinMode::Off
        } else if self.settings.require_join_confirm {
            JoinMode::Ask
        } else {
            JoinMode::Auto
        };
        let owner = match self.settings.role {
            // A host belongs to nobody (E01).
            Role::Host => None,
            _ => self.settings.owner.clone(),
        };
        AdvertContent {
            role: self.settings.role,
            owner,
            join,
        }
    }

    fn role_value(&self) -> (Role, Option<OwnerInfo>) {
        let owner = (self.settings.role == Role::Member)
            .then(|| self.current_owner())
            .flatten()
            .map(|(fp, name)| {
                let peer = self.peers.get(&fp);
                let status = if self.incoming.contains_key(&fp) {
                    OwnerStatus::Connected
                } else if peer.is_some_and(|p| p.online(self.now)) {
                    OwnerStatus::Online
                } else {
                    OwnerStatus::Offline
                };
                OwnerInfo {
                    address: peer.and_then(|p| p.advert.addresses.first().copied()),
                    fingerprint: fp,
                    name,
                    status,
                }
            });
        (self.settings.role, owner)
    }

    fn role_event(&self) -> Action {
        let (role, owner) = self.role_value();
        notify(FrontendEvent::Role { role, owner })
    }

    fn hosts_value(&self) -> (Vec<HostInfo>, JoinPrompt) {
        if self.settings.role == Role::Host {
            return (Vec::new(), JoinPrompt::None);
        }
        let hosts = self
            .peers
            .iter()
            .filter(|(_, p)| p.present && p.advert.role == Role::Host)
            .map(|(fp, p)| HostInfo {
                fingerprint: fp.clone(),
                name: p.advert.name.clone(),
                address: p.advert.addresses.first().copied(),
                os: p.advert.os,
            })
            .collect();
        (hosts, self.prompt.clone())
    }

    fn hosts_event(&self) -> Action {
        let (hosts, prompt) = self.hosts_value();
        notify(FrontendEvent::NearbyHosts { hosts, prompt })
    }

    /// The host's device list (empty unless this computer is the host),
    /// in the order the devices first appeared.
    fn tiles(&mut self) -> Vec<DeviceTile> {
        if self.settings.role != Role::Host {
            return Vec::new();
        }
        let now = self.now;
        let me = self.me.clone();
        let mut tiles = Vec::new();
        for client in &self.clients {
            let fp = client
                .fingerprint
                .clone()
                .or_else(|| client.peer_fingerprint.clone());
            let peer = fp.as_ref().and_then(|fp| self.peers.get(fp));
            let online = peer.filter(|p| p.online(now));
            let status = if self.mismatched.contains(&client.handle) {
                DeviceStatus::Offline
            } else if client.connected {
                DeviceStatus::Connected
            } else if let Some(p) = online {
                let foreign = p.advert.role == Role::Host
                    || p.advert.owner.as_ref() != Some(&me)
                    || p.advert.join == JoinMode::Off;
                if client.managed && foreign {
                    DeviceStatus::Disconnected
                } else if !client.active {
                    if client.managed {
                        DeviceStatus::Disconnected
                    } else {
                        DeviceStatus::Offline
                    }
                } else {
                    DeviceStatus::Connecting
                }
            } else {
                DeviceStatus::Offline
            };
            let name = peer
                .map(|p| p.advert.name.clone())
                .or_else(|| client.hostname.clone())
                .or_else(|| client.addresses.first().map(IpAddr::to_string))
                .unwrap_or_else(|| format!("#{}", client.handle));
            tiles.push(DeviceTile {
                key: client
                    .fingerprint
                    .clone()
                    .unwrap_or_else(|| handle_key(client.handle)),
                handle: Some(client.handle),
                fingerprint: fp,
                name,
                os: peer.and_then(|p| p.advert.os),
                address: peer
                    .and_then(|p| p.advert.addresses.first().copied())
                    .or_else(|| client.addresses.first().copied()),
                side: Some(client.side),
                status,
            });
        }
        // Rows without a connection outlive a withdrawal by the offline
        // grace: the mDNS library sometimes reports computers that are
        // still there as gone and resolves them again a moment later.
        for (fp, peer) in &self.peers {
            if !peer.online(now)
                || peer.advert.role == Role::Host
                || self.client_index(fp).is_some()
                || self.legacy_candidate(&peer.advert).is_some()
            {
                continue;
            }
            let advert = &peer.advert;
            let (side, status) = if advert.owner.as_ref() == Some(&me) {
                if advert.join == JoinMode::Off || self.dismissed.contains(fp) {
                    continue;
                }
                if self.awaits_approval(fp, peer) {
                    (None, DeviceStatus::WaitingApproval)
                } else {
                    match self.pending.get(fp) {
                        Some(p) => (Some(p.side), DeviceStatus::Connecting),
                        // Allowed, but disputed: no connection until that
                        // ends (T20). Or withdrawn within the grace: the
                        // connection is made once it advertises again.
                        None if advert.disputed || !peer.present => {
                            (None, DeviceStatus::Connecting)
                        }
                        // Allowed, but every side is taken (T19).
                        None => (None, DeviceStatus::WaitingArrangement),
                    }
                }
            } else if advert.owner.is_none()
                && advert.role == Role::Standby
                && advert.join != JoinMode::Off
            {
                (None, DeviceStatus::WaitingConfirm)
            } else {
                continue;
            };
            tiles.push(DeviceTile {
                key: fp.clone(),
                handle: None,
                fingerprint: Some(fp.clone()),
                name: advert.name.clone(),
                os: advert.os,
                address: advert.addresses.first().copied(),
                side,
                status,
            });
        }
        // Stable order: first appearance. A claimed legacy client keeps
        // the slot it had under its handle key.
        for tile in &tiles {
            if self.order.contains(&tile.key) {
                continue;
            }
            let old = tile.handle.map(handle_key);
            match old.and_then(|old| self.order.iter().position(|k| *k == old)) {
                Some(idx) => self.order[idx] = tile.key.clone(),
                None => self.order.push(tile.key.clone()),
            }
        }
        tiles.sort_by_key(|t| self.order_index(&t.key));
        tiles
    }

    // ----- helpers ----------------------------------------------------

    /// Fingerprints this computer trusts as its host: the owner, or the
    /// legacy authorized list while no owner is recorded.
    fn trusted(&self) -> Vec<String> {
        match &self.settings.owner {
            Some(owner) => vec![owner.clone()],
            None => self.authorized.keys().cloned().collect(),
        }
    }

    /// The host shown on the member screen and targeted by "disconnect":
    /// the owner; for a legacy configuration without one, the trusted
    /// computer that is connected, else the one advertising as host,
    /// else the first authorized entry (research R02).
    fn current_owner(&self) -> Option<(String, String)> {
        let fp = match &self.settings.owner {
            Some(owner) => owner.clone(),
            None => {
                let trusted = self.trusted();
                trusted
                    .iter()
                    .find(|fp| self.incoming.contains_key(*fp))
                    .or_else(|| {
                        trusted.iter().find(|fp| {
                            self.peers
                                .get(*fp)
                                .is_some_and(|p| p.present && p.advert.role == Role::Host)
                        })
                    })
                    .or_else(|| trusted.first())?
                    .clone()
            }
        };
        let name = self.peer_name(&fp);
        Some((fp, name))
    }

    fn peer_name(&self, fp: &str) -> String {
        if let Some(peer) = self.peers.get(fp) {
            return peer.advert.name.clone();
        }
        if self.settings.owner.as_deref() == Some(fp) {
            if let Some(name) = &self.settings.owner_name {
                return name.clone();
            }
        }
        match self.authorized.get(fp) {
            Some(name) if !name.trim().is_empty() => name.clone(),
            _ => display_name("", fp),
        }
    }

    fn client_index(&self, fp: &str) -> Option<usize> {
        self.clients.iter().position(|c| {
            c.fingerprint.as_deref() == Some(fp) || c.peer_fingerprint.as_deref() == Some(fp)
        })
    }

    /// Whether `fp` (normalized, with advertisement `peer`) is a computer
    /// the host lists as waiting for the user to allow it (research R19.4
    /// item 1): this computer is the host; the peer is advertising (or was
    /// withdrawn less than [`OFFLINE_GRACE_MS`] ago), is not a host, names this computer as its owner and has not switched
    /// joining off; no client exists for it, it is not the candidate for
    /// claiming a legacy manual client, and the user has neither ignored
    /// nor allowed it. Disputed computers are included.
    fn awaits_approval(&self, fp: &str, peer: &Peer) -> bool {
        let advert = &peer.advert;
        self.settings.role == Role::Host
            && peer.online(self.now)
            && advert.role != Role::Host
            && advert.owner.as_deref() == Some(self.me.as_str())
            && advert.join != JoinMode::Off
            && self.client_index(fp).is_none()
            && self.legacy_candidate(advert).is_none()
            && !self.dismissed.contains(fp)
            && !self.approved.contains(fp)
    }

    /// The normalized fingerprint in a Q14/Q15 request, if it names a
    /// computer that is waiting for approval right now (T26).
    fn waiting_for_approval(&self, raw: &str) -> Option<String> {
        let fp = normalize_fingerprint(raw)?;
        let peer = self.peers.get(&fp)?;
        self.awaits_approval(&fp, peer).then_some(fp)
    }

    /// An active manual client without any fingerprint that looks like
    /// the advertised computer (same host name or a shared address). It
    /// is given the chance to connect and be claimed instead of creating
    /// a second connection to the same computer (research R02).
    fn legacy_candidate(&self, advert: &Advert) -> Option<ClientHandle> {
        let hostname = advert.hostname.as_deref().map(normalize_hostname);
        self.clients
            .iter()
            .filter(|c| {
                c.active && !c.managed && c.fingerprint.is_none() && c.peer_fingerprint.is_none()
            })
            .find(|c| {
                let same_name =
                    hostname.is_some() && c.hostname.as_deref().map(normalize_hostname) == hostname;
                let shared_address = c.addresses.iter().any(|a| advert.addresses.contains(a));
                same_name || shared_address
            })
            .map(|c| c.handle)
    }

    fn order_index(&self, key: &str) -> usize {
        self.order
            .iter()
            .position(|k| k == key)
            .unwrap_or(usize::MAX)
    }
}

fn notify(event: FrontendEvent) -> Action {
    Action::Notify(Box::new(event))
}

fn handle_key(handle: ClientHandle) -> String {
    format!("handle:{handle}")
}

/// Key for a fingerprint from local configuration: the normalized form
/// when valid; otherwise a lowercase copy that can never equal a valid
/// advertised fingerprint (so a damaged value trusts nobody new).
fn untrusted_key(raw: &str) -> String {
    normalize_fingerprint(raw).unwrap_or_else(|| raw.trim().to_lowercase())
}

fn non_empty_key(raw: &str) -> Option<String> {
    Some(untrusted_key(raw)).filter(|k| !k.is_empty())
}

fn normalize_hostname(name: &str) -> String {
    let name = name.trim().trim_end_matches('.').to_lowercase();
    match name.strip_suffix(".local") {
        Some(stripped) => stripped.to_owned(),
        None => name,
    }
}

/// The advertised name, or a short form of the fingerprint when the
/// name is blank.
fn display_name(name: &str, fp: &str) -> String {
    let name = name.trim();
    if name.is_empty() {
        fp.chars().filter(char::is_ascii_hexdigit).take(8).collect()
    } else {
        name.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::roles::{MAX_REMEMBERED_HOSTS, OBSERVATION_MS};
    use Position::*;

    fn fp(n: u8) -> String {
        vec![format!("{n:02x}"); 32].join(":")
    }

    fn ip(n: u8) -> IpAddr {
        IpAddr::from([192, 0, 2, n])
    }

    fn identity(n: u8) -> LocalIdentity {
        LocalIdentity {
            name: format!("sample-{n}"),
            address: Some(ip(n)),
            fingerprint: fp(n),
            os: DeviceOs::Macos,
        }
    }

    fn advert(n: u8, role: Role, owner: Option<u8>) -> Advert {
        Advert {
            fingerprint: fp(n),
            name: format!("sample-{n}"),
            hostname: Some(format!("sample-{n}.local")),
            os: Some(DeviceOs::Linux),
            role,
            owner: owner.map(fp),
            join: JoinMode::Auto,
            addresses: vec![ip(n)],
            port: 4300 + u16::from(n),
            disputed: false,
        }
    }

    /// Plays the daemon: executes actions against a fake client list
    /// and authorized list and reports changes back, like `service.rs`.
    struct Harness {
        state: GroupState,
        clients: Vec<KnownClient>,
        authorized: Vec<AuthorizedEntry>,
        next_handle: ClientHandle,
        now: Millis,
        log: Vec<Action>,
        stored: Option<GroupSettings>,
    }

    impl Harness {
        fn new(me: u8, settings: GroupSettings) -> Self {
            Self::with(me, settings, Vec::new(), Vec::new())
        }

        fn with(
            me: u8,
            settings: GroupSettings,
            authorized: Vec<AuthorizedEntry>,
            clients: Vec<KnownClient>,
        ) -> Self {
            let state =
                GroupState::new(identity(me), settings, authorized.clone(), clients.clone());
            let next_handle = clients.iter().map(|c| c.handle + 1).max().unwrap_or(0);
            let mut h = Self {
                state,
                clients,
                authorized,
                next_handle,
                now: 0,
                log: Vec::new(),
                stored: None,
            };
            h.run(Input::Tick);
            h
        }

        fn standby(me: u8) -> Self {
            Self::new(me, GroupSettings::default())
        }

        fn host(me: u8) -> Self {
            let mut h = Self::standby(me);
            h.request(Request::BecomeHost);
            h
        }

        /// Run an input; returns the actions it produced, including
        /// those caused by reporting changes back.
        fn run(&mut self, input: Input) -> Vec<Action> {
            let mut produced = Vec::new();
            let mut queue = vec![input];
            while let Some(input) = queue.pop() {
                let actions = self.state.handle(input, self.now);
                let (clients_changed, auth_changed) = self.apply(&actions);
                produced.extend(actions);
                if clients_changed {
                    queue.push(Input::Clients(self.clients.clone()));
                }
                if auth_changed {
                    queue.push(Input::Authorized(self.authorized.clone()));
                }
            }
            self.log.extend(produced.clone());
            produced
        }

        fn apply(&mut self, actions: &[Action]) -> (bool, bool) {
            let (mut clients, mut auth) = (false, false);
            for action in actions {
                match action.clone() {
                    Action::Authorize { fingerprint, name } => {
                        self.authorized.retain(|e| e.fingerprint != fingerprint);
                        self.authorized.push(AuthorizedEntry { fingerprint, name });
                        auth = true;
                    }
                    Action::Unauthorize { fingerprint } => {
                        self.authorized.retain(|e| e.fingerprint != fingerprint);
                        auth = true;
                    }
                    Action::CreateClient {
                        fingerprint,
                        hostname,
                        addresses,
                        port,
                        side,
                        ..
                    } => {
                        self.clients.push(KnownClient {
                            handle: self.next_handle,
                            fingerprint: Some(fingerprint),
                            peer_fingerprint: None,
                            managed: true,
                            hostname,
                            addresses,
                            port,
                            side,
                            active: true,
                            connected: false,
                        });
                        self.next_handle += 1;
                        clients = true;
                    }
                    Action::ClaimClient {
                        handle,
                        fingerprint,
                    } => {
                        self.client(handle).fingerprint = Some(fingerprint);
                        clients = true;
                    }
                    Action::UpdateClientAddress {
                        handle,
                        addresses,
                        port,
                    } => {
                        let c = self.client(handle);
                        c.addresses = addresses;
                        c.port = port;
                        clients = true;
                    }
                    Action::SetClientActive { handle, active } => {
                        let c = self.client(handle);
                        c.active = active;
                        if !active {
                            c.connected = false;
                        }
                        clients = true;
                    }
                    Action::SetClientSide { handle, side } => {
                        self.client(handle).side = side;
                        clients = true;
                    }
                    Action::StoreSettings(s) => self.stored = Some(s),
                    _ => {}
                }
            }
            (clients, auth)
        }

        fn client(&mut self, handle: ClientHandle) -> &mut KnownClient {
            self.clients
                .iter_mut()
                .find(|c| c.handle == handle)
                .expect("client")
        }

        fn request(&mut self, request: Request) -> Vec<Action> {
            self.run(Input::Request(request))
        }

        fn see(&mut self, advert: Advert) -> Vec<Action> {
            self.run(Input::AdvertSeen(advert))
        }

        fn remove(&mut self, n: u8) -> Vec<Action> {
            self.run(Input::AdvertRemoved { fingerprint: fp(n) })
        }

        /// The user clicks "Allow" for computer `n` (Q14).
        fn allow(&mut self, n: u8) -> Vec<Action> {
            self.request(Request::AllowDevice(fp(n)))
        }

        /// The user clicks "Ignore" for computer `n` (Q15).
        fn ignore(&mut self, n: u8) -> Vec<Action> {
            self.request(Request::IgnoreDevice(fp(n)))
        }

        /// Computer `n` shows up as owned by this host and the user
        /// allows it.
        fn see_and_allow(&mut self, advert: Advert) -> Vec<Action> {
            let n = self.number_of(&advert);
            let mut actions = self.see(advert);
            actions.extend(self.allow(n));
            actions
        }

        fn number_of(&self, advert: &Advert) -> u8 {
            (0..=u8::MAX)
                .find(|n| fp(*n) == advert.fingerprint)
                .expect("test fingerprint")
        }

        fn status_of(&mut self, n: u8) -> Option<DeviceStatus> {
            self.tile(n).map(|t| t.status)
        }

        fn advance(&mut self, ms: Millis) -> Vec<Action> {
            self.now += ms;
            self.run(Input::Tick)
        }

        fn connect_client(&mut self, n: u8, connected: bool) -> Vec<Action> {
            let fp = fp(n);
            let c = self
                .clients
                .iter_mut()
                .find(|c| c.fingerprint.as_ref() == Some(&fp))
                .expect("client");
            c.connected = connected;
            c.peer_fingerprint = Some(fp);
            let clients = self.clients.clone();
            self.run(Input::Clients(clients))
        }

        fn side_of(&self, n: u8) -> Option<Position> {
            let fp = fp(n);
            self.clients
                .iter()
                .find(|c| c.fingerprint.as_ref() == Some(&fp))
                .map(|c| c.side)
        }

        fn tile(&mut self, n: u8) -> Option<DeviceTile> {
            let fp = fp(n);
            self.state
                .tiles()
                .into_iter()
                .find(|t| t.fingerprint.as_ref() == Some(&fp))
        }

        fn is_authorized(&self, n: u8) -> bool {
            self.authorized.iter().any(|e| e.fingerprint == fp(n))
        }
    }

    fn authorizes(actions: &[Action]) -> Vec<String> {
        actions
            .iter()
            .filter_map(|a| match a {
                Action::Authorize { fingerprint, .. } => Some(fingerprint.clone()),
                _ => None,
            })
            .collect()
    }

    fn creates(actions: &[Action]) -> Vec<String> {
        actions
            .iter()
            .filter_map(|a| match a {
                Action::CreateClient { fingerprint, .. } => Some(fingerprint.clone()),
                _ => None,
            })
            .collect()
    }

    fn events(actions: &[Action]) -> Vec<FrontendEvent> {
        actions
            .iter()
            .filter_map(|a| match a {
                Action::Notify(e) => Some((**e).clone()),
                _ => None,
            })
            .collect()
    }

    fn prompt_of(h: &Harness) -> JoinPrompt {
        h.state.prompt.clone()
    }

    fn finished(actions: &[Action]) -> Option<u32> {
        finished_counts(actions).map(|(new_devices, _)| new_devices)
    }

    /// `(new_devices, awaiting_approval)` of a finished round.
    fn finished_counts(actions: &[Action]) -> Option<(u32, u32)> {
        events(actions).into_iter().find_map(|e| match e {
            FrontendEvent::DiscoveryFinished {
                new_devices,
                awaiting_approval,
            } => Some((new_devices, awaiting_approval)),
            _ => None,
        })
    }

    /// Standby computer 2 sees host 1 long enough to decide.
    fn joined_member() -> Harness {
        let mut b = Harness::standby(2);
        b.see(advert(1, Role::Host, None));
        b.advance(OBSERVATION_MS);
        assert_eq!(b.state.role(), Role::Member);
        b
    }

    // ===== member side =================================================

    #[test]
    fn startup_publishes_advert_and_needs_no_save() {
        let h = Harness::standby(2);
        assert!(h.log.iter().any(|a| matches!(
            a,
            Action::UpdateAdvert(AdvertContent {
                role: Role::Standby,
                owner: None,
                join: JoinMode::Auto
            })
        )));
        assert!(!h.log.contains(&Action::SaveConfig));
        assert!(h.stored.is_none());
    }

    #[test]
    fn auto_join_authorizes_and_records_owner() {
        let mut b = Harness::standby(2);
        b.see(advert(1, Role::Host, None));
        // Observation window: nothing decided yet.
        assert!(authorizes(&b.advance(OBSERVATION_MS - 1)).is_empty());
        let actions = b.advance(1);
        assert_eq!(authorizes(&actions), vec![fp(1)]);
        assert!(b.is_authorized(1));
        let settings = b.stored.clone().expect("stored");
        assert_eq!(settings.role, Role::Member);
        assert_eq!(settings.owner, Some(fp(1)));
        assert_eq!(settings.owner_name.as_deref(), Some("sample-1"));
        assert!(actions.contains(&Action::SaveConfig));
        assert!(actions.contains(&Action::UpdateAdvert(AdvertContent {
            role: Role::Member,
            owner: Some(fp(1)),
            join: JoinMode::Auto,
        })));
        assert!(events(&actions).iter().any(|e| matches!(
            e,
            FrontendEvent::Role {
                role: Role::Member,
                owner: Some(OwnerInfo {
                    status: OwnerStatus::Online,
                    ..
                })
            }
        )));
        // The owner connecting shows as connected.
        let actions = b.run(Input::IncomingConnected { fingerprint: fp(1) });
        assert!(events(&actions).iter().any(|e| matches!(
            e,
            FrontendEvent::Role {
                owner: Some(OwnerInfo {
                    status: OwnerStatus::Connected,
                    ..
                }),
                ..
            }
        )));
    }

    #[test]
    fn two_hosts_never_auto_join() {
        let mut b = Harness::standby(2);
        b.see(advert(1, Role::Host, None));
        b.advance(OBSERVATION_MS - 100);
        b.see(advert(3, Role::Host, None));
        b.advance(10_000);
        assert!(authorizes(&b.log).is_empty());
        assert_eq!(b.state.role(), Role::Standby);
        assert_eq!(prompt_of(&b), JoinPrompt::Choose);
    }

    #[test]
    fn require_confirm_asks_and_joins_only_on_request() {
        let mut b = Harness::new(
            2,
            GroupSettings {
                require_join_confirm: true,
                ..GroupSettings::default()
            },
        );
        b.see(advert(1, Role::Host, None));
        b.advance(10_000);
        assert!(authorizes(&b.log).is_empty());
        assert_eq!(prompt_of(&b), JoinPrompt::Confirm { fingerprint: fp(1) });
        let actions = b.request(Request::JoinHost(fp(1)));
        assert_eq!(authorizes(&actions), vec![fp(1)]);
        assert_eq!(b.state.role(), Role::Member);
        assert_eq!(prompt_of(&b), JoinPrompt::None);
    }

    #[test]
    fn stranger_host_only_prompts_and_declining_stops_asking() {
        let mut b = joined_member();
        b.see(advert(9, Role::Host, None));
        b.advance(10_000);
        assert_eq!(authorizes(&b.log), vec![fp(1)], "stranger was authorized");
        assert_eq!(prompt_of(&b), JoinPrompt::Confirm { fingerprint: fp(9) });
        b.request(Request::DeclineHost(fp(9)));
        assert_eq!(prompt_of(&b), JoinPrompt::None);
        // It keeps advertising; still no prompt and no authorization.
        b.see(advert(9, Role::Host, None));
        b.advance(10_000);
        assert_eq!(prompt_of(&b), JoinPrompt::None);
        assert!(!b.is_authorized(9));
        assert_eq!(b.state.settings().owner, Some(fp(1)));
    }

    #[test]
    fn switching_to_stranger_revokes_old_owner_first() {
        let mut b = joined_member();
        b.see(advert(9, Role::Host, None));
        b.advance(OBSERVATION_MS);
        let actions = b.request(Request::JoinHost(fp(9)));
        let unauth = actions
            .iter()
            .position(|a| *a == Action::Unauthorize { fingerprint: fp(1) })
            .expect("old owner unauthorized");
        let close = actions
            .iter()
            .position(|a| *a == Action::CloseIncoming { fingerprint: fp(1) })
            .expect("old owner closed");
        let auth = actions
            .iter()
            .position(
                |a| matches!(a, Action::Authorize { fingerprint, .. } if *fingerprint == fp(9)),
            )
            .expect("new owner authorized");
        assert!(unauth < auth && close < auth);
        assert!(!b.is_authorized(1));
        assert_eq!(b.state.settings().owner, Some(fp(9)));
    }

    #[test]
    fn join_request_for_absent_or_non_host_is_ignored() {
        let mut b = Harness::standby(2);
        b.see(advert(5, Role::Standby, None));
        for target in [fp(7), fp(5), "sample-not-a-fingerprint".to_string(), fp(2)] {
            let actions = b.request(Request::JoinHost(target));
            assert!(authorizes(&actions).is_empty());
        }
        assert_eq!(b.state.role(), Role::Standby);
    }

    #[test]
    fn disconnect_revokes_and_never_rejoins_automatically() {
        let mut b = joined_member();
        b.run(Input::IncomingConnected { fingerprint: fp(1) });
        let actions = b.request(Request::DisconnectFromHost);
        assert!(actions.contains(&Action::Unauthorize { fingerprint: fp(1) }));
        assert!(actions.contains(&Action::CloseIncoming { fingerprint: fp(1) }));
        assert!(!b.is_authorized(1));
        let s = b.state.settings().clone();
        assert_eq!(s.role, Role::Standby);
        assert!(s.suspended);
        assert_eq!(s.owner, Some(fp(1)), "owner is remembered");
        assert!(actions.contains(&Action::UpdateAdvert(AdvertContent {
            role: Role::Standby,
            owner: Some(fp(1)),
            join: JoinMode::Off,
        })));

        // The host keeps advertising, others appear: nothing is granted.
        b.see(advert(1, Role::Host, None));
        b.see(advert(9, Role::Host, None));
        b.advance(60_000);
        b.remove(9);
        b.advance(60_000);
        assert_eq!(authorizes(&b.log), vec![fp(1)], "only the original join");
        assert_eq!(b.state.role(), Role::Standby);
        assert_eq!(prompt_of(&b), JoinPrompt::Reconnect { fingerprint: fp(1) });

        // Also after a restart with the stored settings.
        let mut restarted = Harness::with(2, s, b.authorized.clone(), Vec::new());
        restarted.see(advert(1, Role::Host, None));
        restarted.advance(60_000);
        assert!(authorizes(&restarted.log).is_empty());
        assert_eq!(restarted.state.role(), Role::Standby);

        // Only the user brings it back.
        let actions = b.request(Request::JoinHost(fp(1)));
        assert_eq!(authorizes(&actions), vec![fp(1)]);
        assert!(!b.state.settings().suspended);
        assert_eq!(b.state.role(), Role::Member);
    }

    #[test]
    fn host_stepping_down_returns_member_to_standby_and_back() {
        let mut b = joined_member();
        b.see(advert(1, Role::Standby, None));
        assert_eq!(b.state.role(), Role::Standby);
        assert_eq!(b.state.settings().owner, Some(fp(1)));
        // A different host now only prompts (T4).
        b.see(advert(9, Role::Host, None));
        b.advance(OBSERVATION_MS);
        assert_eq!(prompt_of(&b), JoinPrompt::Confirm { fingerprint: fp(9) });
        // The owner becoming host again restores membership without a
        // new authorization.
        b.see(advert(1, Role::Host, None));
        assert_eq!(b.state.role(), Role::Member);
        assert_eq!(authorizes(&b.log), vec![fp(1)]);
    }

    #[test]
    fn owner_vanishing_shows_offline_after_grace() {
        let mut b = joined_member();
        b.remove(1);
        assert_eq!(b.state.role(), Role::Member);
        let (_, owner) = b.state.role_value();
        assert_eq!(owner.unwrap().status, OwnerStatus::Online);
        b.advance(OFFLINE_GRACE_MS);
        let (role, owner) = b.state.role_value();
        assert_eq!(role, Role::Member);
        let owner = owner.unwrap();
        assert_eq!(owner.status, OwnerStatus::Offline);
        assert_eq!(owner.name, "sample-1");
        // Coming back restores it; nothing new is granted.
        b.see(advert(1, Role::Host, None));
        assert_eq!(b.state.role_value().1.unwrap().status, OwnerStatus::Online);
        assert_eq!(authorizes(&b.log), vec![fp(1)]);
    }

    #[test]
    fn owner_with_removed_authorization_asks_to_reconnect() {
        let mut b = joined_member();
        // Removed in the settings window.
        b.authorized.clear();
        b.run(Input::Authorized(Vec::new()));
        b.advance(10_000);
        assert_eq!(prompt_of(&b), JoinPrompt::Reconnect { fingerprint: fp(1) });
        assert_eq!(authorizes(&b.log), vec![fp(1)]);
    }

    #[test]
    fn legacy_authorization_blocks_auto_join_and_claims_owner() {
        let legacy = vec![AuthorizedEntry {
            fingerprint: fp(1).to_uppercase(),
            name: "sample-desk".into(),
        }];
        let settings = GroupSettings {
            role: Role::Member,
            ..GroupSettings::default()
        };
        // A stranger is only asked about.
        let mut b = Harness::with(2, settings.clone(), legacy.clone(), Vec::new());
        b.see(advert(9, Role::Host, None));
        b.advance(10_000);
        assert!(authorizes(&b.log).is_empty());
        assert_eq!(prompt_of(&b), JoinPrompt::Confirm { fingerprint: fp(9) });
        // The legacy peer shows up as host and connects: it becomes the
        // owner, without touching the authorized list.
        b.see(advert(1, Role::Host, None));
        assert_eq!(b.state.settings().owner, None);
        b.run(Input::IncomingConnected { fingerprint: fp(1) });
        assert_eq!(b.state.settings().owner, Some(fp(1)));
        assert_eq!(b.state.role(), Role::Member);
        assert!(authorizes(&b.log).is_empty());
        assert!(
            !b.log
                .iter()
                .any(|a| matches!(a, Action::Unauthorize { .. }))
        );
    }

    #[test]
    fn legacy_member_shows_entry_name_while_nobody_is_around() {
        let legacy = vec![AuthorizedEntry {
            fingerprint: fp(1),
            name: "sample-desk".into(),
        }];
        let mut b = Harness::with(
            2,
            GroupSettings {
                role: Role::Member,
                ..GroupSettings::default()
            },
            legacy,
            Vec::new(),
        );
        let owner = b.state.role_value().1.unwrap();
        assert_eq!(owner.name, "sample-desk");
        assert_eq!(owner.status, OwnerStatus::Offline);
        // Disconnect targets that entry.
        let actions = b.request(Request::DisconnectFromHost);
        assert!(actions.contains(&Action::Unauthorize { fingerprint: fp(1) }));
        assert!(b.state.settings().suspended);
    }

    #[test]
    fn host_never_joins_and_never_authorizes() {
        let mut a = Harness::host(1);
        a.see(advert(9, Role::Host, None));
        a.advance(60_000);
        let actions = a.request(Request::JoinHost(fp(9)));
        assert!(authorizes(&a.log).is_empty());
        assert!(authorizes(&actions).is_empty());
        assert_eq!(a.state.role(), Role::Host);
        assert_eq!(a.state.hosts_value(), (Vec::new(), JoinPrompt::None));
    }

    #[test]
    fn invalid_and_own_adverts_are_ignored() {
        let mut b = Harness::standby(2);
        let mut bad = advert(1, Role::Host, None);
        bad.fingerprint = "sample-fingerprint".into();
        b.see(bad);
        b.see(advert(2, Role::Host, None));
        b.advance(60_000);
        assert!(authorizes(&b.log).is_empty());
        assert_eq!(b.state.hosts_value().0, Vec::new());
    }

    // ===== forged advertisements (sticky memory, disputes) =============

    /// Standby computer 2 that has seen hosts 1 and 3 and was asked to
    /// choose.
    fn saw_two_hosts() -> Harness {
        let mut b = Harness::standby(2);
        b.see(advert(1, Role::Host, None));
        b.see(advert(3, Role::Host, None));
        b.advance(OBSERVATION_MS);
        assert_eq!(prompt_of(&b), JoinPrompt::Choose);
        b
    }

    #[test]
    fn host_withdrawn_after_two_were_seen_leaves_a_confirm_not_a_join() {
        let mut b = saw_two_hosts();
        // Possibly a forged goodbye for host 1.
        b.remove(1);
        b.advance(60_000);
        assert!(authorizes(&b.log).is_empty());
        assert_eq!(b.state.role(), Role::Standby);
        assert_eq!(prompt_of(&b), JoinPrompt::Confirm { fingerprint: fp(3) });
        // The user may still join it.
        let actions = b.request(Request::JoinHost(fp(3)));
        assert_eq!(authorizes(&actions), vec![fp(3)]);
        assert_eq!(b.state.role(), Role::Member);
    }

    #[test]
    fn host_relabelled_standby_after_two_were_seen_leaves_a_confirm() {
        let mut b = saw_two_hosts();
        b.see(advert(1, Role::Standby, None));
        b.advance(60_000);
        assert!(authorizes(&b.log).is_empty());
        assert_eq!(prompt_of(&b), JoinPrompt::Confirm { fingerprint: fp(3) });
    }

    #[test]
    fn host_seen_only_briefly_still_counts() {
        // Host 3 appears and vanishes within the observation window.
        let mut b = Harness::standby(2);
        b.see(advert(1, Role::Host, None));
        b.see(advert(3, Role::Host, None));
        b.remove(3);
        b.advance(60_000);
        assert!(authorizes(&b.log).is_empty());
        assert_eq!(prompt_of(&b), JoinPrompt::Confirm { fingerprint: fp(1) });
    }

    #[test]
    fn hosts_seen_while_owned_are_remembered_too() {
        // Remembered in every state, so they still count once this
        // computer comes to belong to nobody.
        let mut b = joined_member();
        b.see(advert(9, Role::Host, None));
        b.advance(OBSERVATION_MS);
        assert_eq!(b.state.hosts_seen, BTreeSet::from([fp(1), fp(9)]));
        // Its own advertisement never counts, nor a computer that is not
        // advertising the host role.
        b.see(advert(2, Role::Host, None));
        b.see(advert(5, Role::Standby, None));
        assert_eq!(b.state.hosts_seen, BTreeSet::from([fp(1), fp(9)]));
    }

    #[test]
    fn host_that_saw_two_hosts_asks_after_stepping_down() {
        // Computer 2 is a host while hosts 1 and 3 are around.
        let mut b = Harness::host(2);
        b.see(advert(1, Role::Host, None));
        b.see(advert(3, Role::Host, None));
        b.advance(60_000);
        // Possibly a forged goodbye for host 1, long before stepping down.
        b.remove(1);
        b.advance(60_000);
        b.request(Request::ExitHost);
        b.advance(60_000);
        assert!(authorizes(&b.log).is_empty());
        assert_eq!(b.state.role(), Role::Standby);
        assert_eq!(prompt_of(&b), JoinPrompt::Confirm { fingerprint: fp(3) });
    }

    #[test]
    fn host_that_saw_one_other_host_joins_it_after_stepping_down() {
        // Two hosts, 1 and 2; computer 2 steps down. Apart from itself it
        // only ever saw host 1, so it joins host 1 as before.
        let mut b = Harness::host(2);
        b.see(advert(2, Role::Host, None)); // its own advertisement
        b.see(advert(1, Role::Host, None));
        b.advance(60_000);
        b.request(Request::ExitHost);
        b.advance(OBSERVATION_MS);
        assert_eq!(authorizes(&b.log), vec![fp(1)]);
        assert_eq!(b.state.role(), Role::Member);
        assert_eq!(b.state.settings().owner, Some(fp(1)));
    }

    #[test]
    fn last_legacy_authorization_removed_after_two_hosts_asks() {
        let legacy = vec![AuthorizedEntry {
            fingerprint: fp(9),
            name: "sample-old".into(),
        }];
        let settings = GroupSettings {
            role: Role::Member,
            ..GroupSettings::default()
        };
        let mut b = Harness::with(2, settings, legacy, Vec::new());
        b.see(advert(1, Role::Host, None));
        b.see(advert(3, Role::Host, None));
        b.advance(60_000);
        // Possibly a forged goodbye for host 1; then the user removes the
        // last legacy authorization in the settings.
        b.remove(1);
        b.advance(60_000);
        b.authorized.clear();
        b.run(Input::Authorized(Vec::new()));
        b.advance(60_000);
        assert!(authorizes(&b.log).is_empty());
        assert_eq!(prompt_of(&b), JoinPrompt::Confirm { fingerprint: fp(3) });
    }

    #[test]
    fn last_legacy_authorization_removed_after_one_host_joins_it() {
        let legacy = vec![AuthorizedEntry {
            fingerprint: fp(9),
            name: "sample-old".into(),
        }];
        let settings = GroupSettings {
            role: Role::Member,
            ..GroupSettings::default()
        };
        let mut b = Harness::with(2, settings, legacy, Vec::new());
        b.see(advert(3, Role::Host, None));
        b.advance(60_000);
        assert!(authorizes(&b.log).is_empty());
        b.authorized.clear();
        b.run(Input::Authorized(Vec::new()));
        b.advance(1);
        assert_eq!(authorizes(&b.log), vec![fp(3)]);
    }

    #[test]
    fn remembered_hosts_are_capped_and_overflow_counts_as_several() {
        let mut b = Harness::standby(2);
        for n in 100..=140 {
            b.see(advert(n, Role::Host, None));
        }
        assert_eq!(b.state.hosts_seen.len(), MAX_REMEMBERED_HOSTS);
        assert!(b.state.hosts_seen_full);
        for n in 100..=140 {
            b.remove(n);
        }
        b.advance(60_000);
        b.see(advert(1, Role::Host, None));
        b.advance(60_000);
        assert!(authorizes(&b.log).is_empty());
        assert_eq!(prompt_of(&b), JoinPrompt::Confirm { fingerprint: fp(1) });
    }

    fn disputed(mut a: Advert) -> Advert {
        a.disputed = true;
        a
    }

    #[test]
    fn host_ignores_disputed_computer_until_the_dispute_ends() {
        let mut a = Harness::host(1);
        // Disputed from the start: no connection is created.
        a.see(disputed(advert(2, Role::Member, Some(1))));
        a.allow(2);
        a.advance(10_000);
        assert!(creates(&a.log).is_empty());
        // The dispute ends: normal handling resumes.
        let actions = a.see(advert(2, Role::Member, Some(1)));
        assert_eq!(creates(&actions), vec![fp(2)]);
        a.connect_client(2, true);
        let handle = a.clients[0].handle;

        // Disputed again, with every kind of contradiction: nothing about
        // the existing connection changes.
        let mut moved = disputed(advert(2, Role::Member, Some(1)));
        moved.addresses = vec![ip(77)];
        moved.port = 4999;
        let mut off = disputed(advert(2, Role::Standby, Some(1)));
        off.join = JoinMode::Off;
        for forged in [
            moved,
            off,
            disputed(advert(2, Role::Member, Some(9))),
            disputed(advert(2, Role::Host, None)),
        ] {
            let actions = a.see(forged);
            a.advance(1_000);
            assert!(
                !actions.iter().any(|act| matches!(
                    act,
                    Action::SetClientActive { .. }
                        | Action::UpdateClientAddress { .. }
                        | Action::CreateClient { .. }
                        | Action::ClaimClient { .. }
                )),
                "{actions:?}"
            );
            assert!(a.clients[0].active && a.clients[0].connected);
            assert_eq!(a.clients[0].addresses, vec![ip(2)]);
            assert_eq!(a.tile(2).unwrap().status, DeviceStatus::Connected);
        }

        // Resolved with a real address change: applied.
        let mut moved = advert(2, Role::Member, Some(1));
        moved.addresses = vec![ip(77)];
        let actions = a.see(moved);
        assert!(actions.iter().any(|act| matches!(
            act,
            Action::UpdateClientAddress { handle: h, .. } if *h == handle
        )));
        // Resolved as "joined someone else": deactivated as usual.
        a.see(advert(2, Role::Member, Some(9)));
        assert!(!a.clients[0].active);
    }

    // ===== host side ===================================================

    #[test]
    fn host_creates_clients_only_for_computers_it_owns() {
        let mut a = Harness::host(1);
        // Standby, owned by someone else, owner field garbage, another
        // host claiming to belong to us: no connection.
        a.see(advert(2, Role::Standby, None));
        a.see(advert(3, Role::Member, Some(9)));
        let mut garbage = advert(4, Role::Member, None);
        garbage.owner = Some("sample-owner".into());
        a.see(garbage);
        a.see(advert(5, Role::Host, Some(1)));
        a.advance(20_000);
        for n in 2..=5 {
            a.allow(n);
        }
        assert!(creates(&a.log).is_empty());
        assert_eq!(a.tile(2).unwrap().status, DeviceStatus::WaitingConfirm);
        assert!(a.tile(3).is_none());
        assert!(a.tile(5).is_none());

        // It joins us: now it gets a connection once allowed.
        let actions = a.see_and_allow(advert(2, Role::Member, Some(1)));
        assert_eq!(creates(&actions), vec![fp(2)]);
        assert!(actions.iter().any(|act| matches!(
            act,
            Action::CreateClient { side: Right, port: 4302, addresses, .. } if *addresses == vec![ip(2)]
        )));
        a.connect_client(2, true);
        assert_eq!(a.tile(2).unwrap().status, DeviceStatus::Connected);
    }

    #[test]
    fn host_places_right_left_bottom_top_then_waits() {
        let mut a = Harness::host(1);
        for n in 2..=6 {
            a.see_and_allow(advert(n, Role::Member, Some(1)));
        }
        assert_eq!(creates(&a.log).len(), 4);
        assert_eq!(
            [a.side_of(2), a.side_of(3), a.side_of(4), a.side_of(5)],
            [Some(Right), Some(Left), Some(Bottom), Some(Top)]
        );
        let fifth = a.tile(6).unwrap();
        assert_eq!(fifth.status, DeviceStatus::WaitingArrangement);
        assert_eq!(fifth.side, None);
        assert_eq!(fifth.handle, None);
        // Order of appearance is kept.
        let keys: Vec<String> = a.state.tiles().into_iter().map(|t| t.key).collect();
        assert_eq!(keys, (2..=6).map(fp).collect::<Vec<_>>());
    }

    #[test]
    fn manual_clients_count_as_taken_sides() {
        let manual = KnownClient {
            handle: 0,
            fingerprint: None,
            peer_fingerprint: None,
            managed: false,
            hostname: Some("sample-manual".into()),
            addresses: vec![ip(50)],
            port: 4252,
            side: Right,
            active: true,
            connected: false,
        };
        let mut a = Harness::with(
            1,
            GroupSettings {
                role: Role::Host,
                ..GroupSettings::default()
            },
            Vec::new(),
            vec![manual],
        );
        a.see_and_allow(advert(2, Role::Member, Some(1)));
        assert_eq!(a.side_of(2), Some(Left));
    }

    #[test]
    fn address_change_updates_address_and_keeps_side() {
        let mut a = Harness::host(1);
        a.see_and_allow(advert(2, Role::Member, Some(1)));
        a.see_and_allow(advert(3, Role::Member, Some(1)));
        let mut moved = advert(2, Role::Member, Some(1));
        moved.addresses = vec![ip(77)];
        moved.port = 4999;
        let actions = a.see(moved);
        assert!(creates(&actions).is_empty());
        assert!(actions.iter().any(|act| matches!(
            act,
            Action::UpdateClientAddress { addresses, port: 4999, .. } if *addresses == vec![ip(77)]
        )));
        assert_eq!(a.side_of(2), Some(Right));
        assert_eq!(a.clients.len(), 2);
    }

    #[test]
    fn move_device_swaps_and_saves() {
        let mut a = Harness::host(1);
        a.see_and_allow(advert(2, Role::Member, Some(1)));
        a.see_and_allow(advert(3, Role::Member, Some(1)));
        let h2 = a.clients[0].handle;
        let actions = a.request(Request::MoveDevice(h2, Left));
        assert_eq!(a.side_of(2), Some(Left));
        assert_eq!(a.side_of(3), Some(Right));
        assert!(actions.contains(&Action::SaveConfig));
        // Free side: only the mover moves.
        a.request(Request::MoveDevice(h2, Top));
        assert_eq!(a.side_of(2), Some(Top));
        assert_eq!(a.side_of(3), Some(Right));
        // Unknown handle: nothing.
        let actions = a.request(Request::MoveDevice(99, Bottom));
        assert!(
            !actions
                .iter()
                .any(|a| matches!(a, Action::SetClientSide { .. }))
        );
    }

    #[test]
    fn exit_host_deactivates_managed_clients_and_keeps_sides() {
        let mut a = Harness::host(1);
        a.see_and_allow(advert(2, Role::Member, Some(1)));
        a.see_and_allow(advert(3, Role::Member, Some(1)));
        let actions = a.request(Request::ExitHost);
        assert!(a.clients.iter().all(|c| !c.active));
        assert_eq!(a.clients.len(), 2, "kept in the configuration");
        assert_eq!(a.state.role(), Role::Standby);
        assert!(actions.contains(&Action::SaveConfig));
        assert!(events(&actions).contains_devices_empty());
        // Still advertised as ours, but nothing dials while standby.
        a.see(advert(2, Role::Member, Some(1)));
        assert!(a.clients.iter().all(|c| !c.active));
        // Becoming host again restores them in place.
        let before = a.log.len();
        a.request(Request::BecomeHost);
        a.see(advert(2, Role::Member, Some(1)));
        a.see(advert(3, Role::Standby, Some(1)));
        assert!(a.clients.iter().all(|c| c.active));
        assert_eq!((a.side_of(2), a.side_of(3)), (Some(Right), Some(Left)));
        assert_eq!(creates(&a.log).len(), 2);
        // Their connections are the approval: not asked about again.
        assert!(!ever_waiting_for_approval(&a.log[before..], 2));
        assert!(!ever_waiting_for_approval(&a.log[before..], 3));
    }

    trait DevicesEmpty {
        fn contains_devices_empty(&self) -> bool;
    }

    impl DevicesEmpty for Vec<FrontendEvent> {
        fn contains_devices_empty(&self) -> bool {
            self.iter()
                .any(|e| matches!(e, FrontendEvent::Devices(d) if d.is_empty()))
        }
    }

    #[test]
    fn member_disconnecting_or_switching_stops_the_host_dialing() {
        let mut a = Harness::host(1);
        a.see_and_allow(advert(2, Role::Member, Some(1)));
        a.see_and_allow(advert(3, Role::Member, Some(1)));
        a.connect_client(2, true);
        let mut off = advert(2, Role::Standby, Some(1));
        off.join = JoinMode::Off;
        a.see(off);
        assert!(!a.clients[0].active);
        assert_eq!(a.tile(2).unwrap().status, DeviceStatus::Disconnected);
        // Joined another host.
        a.see(advert(3, Role::Member, Some(9)));
        assert!(!a.clients[1].active);
        assert_eq!(a.tile(3).unwrap().status, DeviceStatus::Disconnected);
    }

    #[test]
    fn host_shows_offline_only_after_grace_and_mismatch_as_offline() {
        let mut a = Harness::host(1);
        a.see_and_allow(advert(2, Role::Member, Some(1)));
        a.remove(2);
        assert_eq!(a.tile(2).unwrap().status, DeviceStatus::Connecting);
        a.advance(OFFLINE_GRACE_MS);
        assert_eq!(a.tile(2).unwrap().status, DeviceStatus::Offline);
        assert!(a.clients[0].active, "keeps trying so it reconnects");
        a.see(advert(2, Role::Member, Some(1)));
        assert_eq!(a.tile(2).unwrap().status, DeviceStatus::Connecting);
        let handle = a.clients[0].handle;
        a.run(Input::ClientFingerprintMismatch { handle });
        assert_eq!(a.tile(2).unwrap().status, DeviceStatus::Offline);
    }

    #[test]
    fn deleted_managed_client_waits_for_approval_after_discover() {
        let mut a = Harness::host(1);
        a.see_and_allow(advert(2, Role::Member, Some(1)));
        a.clients.clear();
        a.run(Input::Clients(Vec::new()));
        a.see(advert(2, Role::Member, Some(1)));
        a.advance(10_000);
        assert_eq!(creates(&a.log).len(), 1);
        assert!(a.tile(2).is_none());
        // Deleting withdrew the approval: it is asked about again, not
        // re-created (T16).
        let actions = a.request(Request::Discover);
        assert!(creates(&actions).is_empty());
        a.advance(10_000);
        assert_eq!(creates(&a.log).len(), 1);
        assert_eq!(a.status_of(2), Some(DeviceStatus::WaitingApproval));
        assert_eq!(creates(&a.allow(2)), vec![fp(2)]);
    }

    // ===== allow and ignore (User Story 7) ==============================

    /// Actions that create, re-address, claim or (de)activate a client.
    fn connection_changes(actions: &[Action]) -> Vec<Action> {
        actions
            .iter()
            .filter(|a| {
                matches!(
                    a,
                    Action::CreateClient { .. }
                        | Action::ClaimClient { .. }
                        | Action::UpdateClientAddress { .. }
                        | Action::SetClientActive { .. }
                        | Action::SetClientSide { .. }
                )
            })
            .cloned()
            .collect()
    }

    fn ever_waiting_for_approval(actions: &[Action], n: u8) -> bool {
        events(actions).iter().any(|e| {
            matches!(e, FrontendEvent::Devices(d) if d.iter().any(|t| {
                t.status == DeviceStatus::WaitingApproval && t.fingerprint == Some(fp(n))
            }))
        })
    }

    #[test]
    fn new_owned_computer_waits_for_approval_and_takes_no_side() {
        let mut a = Harness::host(1);
        a.see(advert(2, Role::Member, Some(1)));
        a.advance(10_000);
        assert!(connection_changes(&a.log).is_empty());
        assert!(a.clients.is_empty());
        let tile = a.tile(2).unwrap();
        assert_eq!(tile.status, DeviceStatus::WaitingApproval);
        assert_eq!((tile.handle, tile.side), (None, None));
        assert_eq!(tile.name, "sample-2");
        assert_eq!(tile.address, Some(ip(2)));
        // Another one allowed later still lands on the right.
        a.see(advert(3, Role::Member, Some(1)));
        let actions = a.allow(3);
        assert!(actions.iter().any(|act| matches!(
            act,
            Action::CreateClient { fingerprint, side: Right, .. } if *fingerprint == fp(3)
        )));
        assert_eq!(a.status_of(2), Some(DeviceStatus::WaitingApproval));
    }

    #[test]
    fn allow_creates_on_the_first_free_side_then_connects() {
        let mut a = Harness::host(1);
        a.see(advert(2, Role::Member, Some(1)));
        let actions = a.allow(2);
        assert_eq!(creates(&actions), vec![fp(2)]);
        assert!(actions.contains(&Action::SaveConfig));
        assert_eq!(a.side_of(2), Some(Right));
        // The connection now records the approval.
        assert!(a.state.approved.is_empty());
        let shown = events(&actions).into_iter().rev().find_map(|e| match e {
            FrontendEvent::Devices(d) => Some(d),
            _ => None,
        });
        let shown = shown.expect("device list sent");
        assert_eq!(shown.len(), 1);
        assert_eq!(shown[0].status, DeviceStatus::Connecting);
        assert_eq!(shown[0].side, Some(Right));
        a.connect_client(2, true);
        assert_eq!(a.status_of(2), Some(DeviceStatus::Connected));
        // Allowing again changes nothing.
        assert!(connection_changes(&a.allow(2)).is_empty());
    }

    #[test]
    fn ignored_computer_stays_hidden_until_discover_or_become_host() {
        let mut a = Harness::host(1);
        a.advance(DISCOVERY_MAX_MS);
        a.see(advert(2, Role::Member, Some(1)));
        let actions = a.ignore(2);
        assert!(connection_changes(&actions).is_empty());
        assert_eq!(a.tile(2), None);
        // Leaving and coming back, or a new address: still hidden.
        a.remove(2);
        a.advance(OFFLINE_GRACE_MS + 1_000);
        let mut moved = advert(2, Role::Member, Some(1));
        moved.addresses = vec![ip(77)];
        moved.port = 4999;
        a.see(moved);
        a.advance(20_000);
        assert_eq!(a.tile(2), None);
        // Q03: asked about again, and counted as new.
        a.request(Request::Discover);
        assert_eq!(a.status_of(2), Some(DeviceStatus::WaitingApproval));
        assert_eq!(
            finished_counts(&a.advance(DISCOVERY_QUIET_MS)),
            Some((1, 1))
        );
        // Q02 then Q01: the same.
        a.ignore(2);
        assert_eq!(a.tile(2), None);
        a.request(Request::ExitHost);
        a.request(Request::BecomeHost);
        assert_eq!(a.status_of(2), Some(DeviceStatus::WaitingApproval));
        assert!(connection_changes(&a.log).is_empty());
        assert!(a.clients.is_empty());
    }

    #[test]
    fn unanswered_prompt_never_times_out() {
        let mut a = Harness::host(1);
        a.see(advert(2, Role::Member, Some(1)));
        for _ in 0..10 {
            a.advance(60_000);
            assert_eq!(a.status_of(2), Some(DeviceStatus::WaitingApproval));
        }
        assert!(connection_changes(&a.log).is_empty());
        assert!(a.clients.is_empty());
    }

    #[test]
    fn waiting_computer_leaving_disappears_and_is_asked_about_again() {
        let mut a = Harness::host(1);
        a.see(advert(2, Role::Member, Some(1)));
        a.remove(2);
        a.advance(OFFLINE_GRACE_MS);
        assert_eq!(a.tile(2), None);
        // Gone, so "allow" no longer applies.
        assert!(connection_changes(&a.allow(2)).is_empty());
        a.see(advert(2, Role::Member, Some(1)));
        assert_eq!(a.status_of(2), Some(DeviceStatus::WaitingApproval));
        assert!(a.clients.is_empty());
    }

    #[test]
    fn computer_with_a_configured_connection_is_not_asked_about() {
        let existing = KnownClient {
            handle: 0,
            fingerprint: Some(fp(2)),
            peer_fingerprint: None,
            managed: true,
            hostname: Some("sample-2.local".into()),
            addresses: vec![ip(2)],
            port: 4302,
            side: Left,
            active: false,
            connected: false,
        };
        let mut a = Harness::with(
            1,
            GroupSettings {
                role: Role::Host,
                ..GroupSettings::default()
            },
            Vec::new(),
            vec![existing],
        );
        let actions = a.see(advert(2, Role::Member, Some(1)));
        assert_eq!(
            connection_changes(&actions),
            vec![Action::SetClientActive {
                handle: 0,
                active: true
            }]
        );
        assert_eq!(a.status_of(2), Some(DeviceStatus::Connecting));
        let mut moved = advert(2, Role::Member, Some(1));
        moved.addresses = vec![ip(77)];
        moved.port = 4999;
        let actions = a.see(moved);
        assert_eq!(
            connection_changes(&actions),
            vec![Action::UpdateClientAddress {
                handle: 0,
                addresses: vec![ip(77)],
                port: 4999
            }]
        );
        assert_eq!(a.side_of(2), Some(Left));
        assert!(creates(&a.log).is_empty());
        assert!(!ever_waiting_for_approval(&a.log, 2));
    }

    #[test]
    fn exit_host_forgets_approvals_without_a_connection() {
        let mut a = Harness::host(1);
        for n in 2..=5 {
            a.see_and_allow(advert(n, Role::Member, Some(1)));
        }
        a.see_and_allow(advert(6, Role::Member, Some(1)));
        assert_eq!(a.status_of(6), Some(DeviceStatus::WaitingArrangement));
        assert_eq!(a.state.approved, BTreeSet::from([fp(6)]));
        a.request(Request::ExitHost);
        assert!(a.state.approved.is_empty());
        assert!(a.state.tiles().is_empty());
        a.request(Request::BecomeHost);
        assert_eq!(a.status_of(6), Some(DeviceStatus::WaitingApproval));
        // The four with connections are back without asking.
        for n in 2..=5 {
            assert_ne!(a.status_of(n), Some(DeviceStatus::WaitingApproval));
        }
        assert_eq!(creates(&a.log).len(), 4);
    }

    #[test]
    fn allow_and_ignore_apply_only_to_waiting_computers() {
        let mut a = Harness::host(1);
        a.see_and_allow(advert(2, Role::Member, Some(1)));
        a.connect_client(2, true);
        a.see(advert(3, Role::Member, Some(9)));
        a.see(advert(4, Role::Standby, None));
        a.see(advert(5, Role::Host, Some(1)));
        let mut off = advert(6, Role::Standby, Some(1));
        off.join = JoinMode::Off;
        a.see(off);
        let before = a.log.len();
        for target in [
            fp(2),
            fp(3),
            fp(4),
            fp(5),
            fp(6),
            fp(7),
            "sample-not-a-fingerprint".to_string(),
            fp(1),
        ] {
            a.request(Request::AllowDevice(target.clone()));
            a.request(Request::IgnoreDevice(target));
        }
        a.advance(10_000);
        assert!(connection_changes(&a.log[before..]).is_empty());
        assert!(a.state.approved.is_empty());
        assert!(a.state.dismissed.is_empty());
        assert_eq!(a.status_of(2), Some(DeviceStatus::Connected));

        // Not the host: nothing either.
        let mut b = Harness::standby(1);
        b.see(advert(2, Role::Member, Some(1)));
        b.allow(2);
        b.ignore(2);
        assert!(connection_changes(&b.log).is_empty());
        assert!(b.state.dismissed.is_empty());
        // The "allow" left nothing behind: once host, it is asked about.
        b.request(Request::ExitHost);
        let actions = b.request(Request::BecomeHost);
        assert!(creates(&actions).is_empty());
        assert_eq!(b.status_of(2), Some(DeviceStatus::WaitingApproval));
    }

    #[test]
    fn allow_and_ignore_accept_any_case_and_surrounding_spaces() {
        let mut a = Harness::host(1);
        a.see(advert(0xab, Role::Member, Some(1)));
        a.see(advert(0xcd, Role::Member, Some(1)));
        let shouted = |n: u8| format!("  {}\t", fp(n).to_uppercase());
        let actions = a.request(Request::AllowDevice(shouted(0xab)));
        assert_eq!(creates(&actions), vec![fp(0xab)]);
        let actions = a.request(Request::IgnoreDevice(shouted(0xcd)));
        assert!(connection_changes(&actions).is_empty());
        assert_eq!(a.tile(0xcd), None);
        assert!(a.state.dismissed.contains(&fp(0xcd)));
    }

    /// Host 1 with computer 2 allowed but held back by a dispute, so the
    /// approval is remembered without a connection.
    fn allowed_without_connection() -> Harness {
        let mut a = Harness::host(1);
        a.see(disputed(advert(2, Role::Member, Some(1))));
        a.allow(2);
        assert_eq!(a.state.approved, BTreeSet::from([fp(2)]));
        assert!(a.clients.is_empty());
        a
    }

    #[test]
    fn allowed_computer_switching_owner_and_back_connects_without_asking() {
        let mut a = allowed_without_connection();
        a.see(advert(2, Role::Member, Some(9)));
        assert_eq!(a.tile(2), None);
        assert!(a.clients.is_empty());
        let actions = a.see(advert(2, Role::Member, Some(1)));
        assert_eq!(creates(&actions), vec![fp(2)]);
        assert!(!ever_waiting_for_approval(&actions, 2));
    }

    #[test]
    fn allowed_computer_back_after_the_grace_connects_without_asking() {
        let mut a = allowed_without_connection();
        a.remove(2);
        a.advance(OFFLINE_GRACE_MS);
        assert_eq!(a.tile(2), None);
        assert_eq!(a.state.approved, BTreeSet::from([fp(2)]));
        let actions = a.see(advert(2, Role::Member, Some(1)));
        assert_eq!(creates(&actions), vec![fp(2)]);
        assert!(!ever_waiting_for_approval(&actions, 2));
    }

    // ----- short withdrawals (mDNS cache flushes) -----------------------

    fn device_lists(actions: &[Action]) -> Vec<Vec<DeviceTile>> {
        events(actions)
            .into_iter()
            .filter_map(|e| match e {
                FrontendEvent::Devices(d) => Some(d),
                _ => None,
            })
            .collect()
    }

    /// Host 1, round over, computers 2 and 3 waiting for approval.
    fn two_waiting() -> Harness {
        let mut a = Harness::host(1);
        a.advance(DISCOVERY_MAX_MS);
        a.see(advert(2, Role::Member, Some(1)));
        a.see(advert(3, Role::Member, Some(1)));
        assert_eq!(a.status_of(2), Some(DeviceStatus::WaitingApproval));
        assert_eq!(a.status_of(3), Some(DeviceStatus::WaitingApproval));
        a
    }

    #[test]
    fn waiting_rows_survive_a_short_withdrawal_without_any_event() {
        let mut a = two_waiting();
        let before = a.log.len();
        a.remove(2);
        a.remove(3);
        for _ in 0..(OFFLINE_GRACE_MS / TICK_INTERVAL_MS - 1) {
            a.advance(TICK_INTERVAL_MS);
            assert_eq!(a.status_of(2), Some(DeviceStatus::WaitingApproval));
        }
        a.see(advert(3, Role::Member, Some(1)));
        a.see(advert(2, Role::Member, Some(1)));
        a.advance(OFFLINE_GRACE_MS);
        let actions = &a.log[before..];
        assert!(device_lists(actions).is_empty(), "{actions:?}");
        assert!(connection_changes(actions).is_empty());
        assert_eq!(a.status_of(2), Some(DeviceStatus::WaitingApproval));
        assert_eq!(a.status_of(3), Some(DeviceStatus::WaitingApproval));
    }

    #[test]
    fn waiting_row_disappears_once_the_grace_is_over() {
        let mut a = two_waiting();
        a.remove(2);
        let actions = a.advance(OFFLINE_GRACE_MS - TICK_INTERVAL_MS);
        assert!(device_lists(&actions).is_empty());
        assert_eq!(a.status_of(2), Some(DeviceStatus::WaitingApproval));
        let actions = a.advance(TICK_INTERVAL_MS);
        let lists = device_lists(&actions);
        assert_eq!(lists.len(), 1, "the tick sends the shorter list");
        assert_eq!(lists[0].len(), 1);
        assert_eq!(lists[0][0].fingerprint, Some(fp(3)));
        assert_eq!(a.tile(2), None);
    }

    #[test]
    fn allow_during_the_grace_connects_only_once_it_advertises_again() {
        let mut a = two_waiting();
        a.remove(2);
        a.advance(2_000);
        let actions = a.allow(2);
        assert!(connection_changes(&actions).is_empty());
        assert_eq!(a.state.approved, BTreeSet::from([fp(2)]));
        let tile = a.tile(2).unwrap();
        assert_eq!(tile.status, DeviceStatus::Connecting);
        assert_eq!((tile.handle, tile.side), (None, None));
        // Still withdrawn: no connection.
        assert!(connection_changes(&a.advance(5_000)).is_empty());
        assert!(a.clients.is_empty());
        // Back: connected (`CreateClient` makes an entered connection,
        // see `service::create_allowed_client`).
        let actions = a.see(advert(2, Role::Member, Some(1)));
        assert_eq!(creates(&actions), vec![fp(2)]);
        assert_eq!(a.side_of(2), Some(Right));
        assert_eq!(a.status_of(2), Some(DeviceStatus::Connecting));
        assert_eq!(a.status_of(3), Some(DeviceStatus::WaitingApproval));
    }

    #[test]
    fn ignore_during_the_grace_applies() {
        let mut a = two_waiting();
        a.remove(2);
        a.advance(1_000);
        let actions = a.ignore(2);
        assert!(connection_changes(&actions).is_empty());
        assert_eq!(a.tile(2), None);
        a.see(advert(2, Role::Member, Some(1)));
        a.advance(OFFLINE_GRACE_MS);
        assert_eq!(a.tile(2), None);
        assert!(creates(&a.log).is_empty());
    }

    #[test]
    fn short_withdrawal_during_a_round_counts_once() {
        let mut a = Harness::host(1);
        a.see(advert(2, Role::Member, Some(1)));
        a.advance(1_000);
        a.remove(2);
        a.advance(1_000);
        a.see(advert(2, Role::Member, Some(1)));
        assert_eq!(
            finished_counts(&a.advance(DISCOVERY_QUIET_MS)),
            Some((1, 1))
        );
    }

    #[test]
    fn round_counts_only_computers_still_listed() {
        // One ignored and one gone during the round: nothing found.
        let mut a = Harness::host(1);
        a.see(advert(2, Role::Member, Some(1)));
        a.see(advert(3, Role::Member, Some(1)));
        a.ignore(2);
        a.remove(3);
        let actions = a.advance(OFFLINE_GRACE_MS);
        assert_eq!(finished_counts(&actions), Some((0, 0)));
        // One of two ignored: one found, waiting.
        let mut a = Harness::host(1);
        a.see(advert(2, Role::Member, Some(1)));
        a.see(advert(3, Role::Member, Some(1)));
        a.ignore(2);
        assert_eq!(
            finished_counts(&a.advance(DISCOVERY_QUIET_MS)),
            Some((1, 1))
        );
    }

    #[test]
    fn allowed_with_every_side_taken_waits_for_a_free_side() {
        let mut a = Harness::host(1);
        for n in 2..=5 {
            a.see_and_allow(advert(n, Role::Member, Some(1)));
        }
        a.see(advert(6, Role::Member, Some(1)));
        let actions = a.allow(6);
        assert!(creates(&actions).is_empty());
        let tile = a.tile(6).unwrap();
        assert_eq!(tile.status, DeviceStatus::WaitingArrangement);
        assert_eq!((tile.handle, tile.side), (None, None));
        // A side frees up: it is connected without asking again.
        a.clients.retain(|c| c.fingerprint != Some(fp(2)));
        let clients = a.clients.clone();
        let actions = a.run(Input::Clients(clients));
        assert!(actions.iter().any(|act| matches!(
            act,
            Action::CreateClient { fingerprint, side: Right, .. } if *fingerprint == fp(6)
        )));
        assert!(a.state.approved.is_empty());
    }

    #[test]
    fn allowed_but_disputed_connects_only_after_the_dispute() {
        let mut a = Harness::host(1);
        a.see(disputed(advert(2, Role::Member, Some(1))));
        assert_eq!(a.status_of(2), Some(DeviceStatus::WaitingApproval));
        let actions = a.allow(2);
        assert!(creates(&actions).is_empty());
        a.advance(10_000);
        let tile = a.tile(2).unwrap();
        assert_eq!(tile.status, DeviceStatus::Connecting);
        assert_eq!((tile.handle, tile.side), (None, None));
        assert!(creates(&a.log).is_empty());
        let actions = a.see(advert(2, Role::Member, Some(1)));
        assert_eq!(creates(&actions), vec![fp(2)]);
    }

    #[test]
    fn round_counts_computers_still_waiting_for_approval() {
        // Both waiting.
        let mut a = Harness::host(1);
        a.see(advert(2, Role::Member, Some(1)));
        a.see(advert(3, Role::Member, Some(1)));
        assert_eq!(
            finished_counts(&a.advance(DISCOVERY_QUIET_MS)),
            Some((2, 2))
        );
        // One allowed during the round.
        let mut a = Harness::host(1);
        a.see(advert(2, Role::Member, Some(1)));
        a.see(advert(3, Role::Member, Some(1)));
        a.allow(2);
        assert_eq!(
            finished_counts(&a.advance(DISCOVERY_QUIET_MS)),
            Some((2, 1))
        );
        // A standby computer without an owner counts as new only.
        a.request(Request::Discover);
        a.see(advert(4, Role::Standby, None));
        a.see(advert(5, Role::Member, Some(1)));
        assert_eq!(a.status_of(4), Some(DeviceStatus::WaitingConfirm));
        assert_eq!(
            finished_counts(&a.advance(DISCOVERY_QUIET_MS)),
            Some((2, 1))
        );
    }

    #[test]
    fn approvals_without_a_connection_are_capped() {
        let mut a = Harness::host(1);
        // Disputed, so allowed ones stay without a connection.
        for n in 100..133 {
            a.see(disputed(advert(n, Role::Member, Some(1))));
            a.allow(n);
        }
        assert_eq!(a.state.approved.len(), MAX_APPROVED);
        assert_eq!(a.status_of(132), Some(DeviceStatus::WaitingApproval));
        assert_eq!(a.status_of(131), Some(DeviceStatus::Connecting));
    }

    #[test]
    fn two_waiting_computers_are_decided_separately() {
        let mut a = Harness::host(1);
        a.see(advert(2, Role::Member, Some(1)));
        a.see(advert(3, Role::Member, Some(1)));
        assert_eq!(creates(&a.allow(2)), vec![fp(2)]);
        assert_eq!(a.status_of(3), Some(DeviceStatus::WaitingApproval));
        assert!(connection_changes(&a.ignore(3)).is_empty());
        assert_eq!(a.tile(3), None);
        assert_eq!(a.status_of(2), Some(DeviceStatus::Connecting));
        assert_eq!(a.side_of(2), Some(Right));
        assert_eq!(a.clients.len(), 1);
    }

    #[test]
    fn legacy_manual_client_is_claimed_not_duplicated() {
        let manual = KnownClient {
            handle: 4,
            fingerprint: None,
            peer_fingerprint: None,
            managed: false,
            hostname: Some("Sample-2.local.".into()),
            addresses: vec![],
            port: 4252,
            side: Left,
            active: true,
            connected: false,
        };
        let mut a = Harness::with(
            1,
            GroupSettings {
                role: Role::Host,
                ..GroupSettings::default()
            },
            Vec::new(),
            vec![manual],
        );
        a.see(advert(2, Role::Member, Some(1)));
        assert!(
            creates(&a.log).is_empty(),
            "waits for the manual connection"
        );
        // Not offered for approval, and "allow" does not apply to it.
        assert!(a.tile(2).is_none());
        a.allow(2);
        assert!(creates(&a.log).is_empty());
        // It connects and presents the advertised fingerprint.
        a.clients[0].connected = true;
        a.clients[0].peer_fingerprint = Some(fp(2));
        let clients = a.clients.clone();
        let actions = a.run(Input::Clients(clients));
        assert!(actions.contains(&Action::ClaimClient {
            handle: 4,
            fingerprint: fp(2)
        }));
        assert!(creates(&a.log).is_empty());
        assert!(
            !a.log
                .iter()
                .any(|act| matches!(act, Action::UpdateClientAddress { .. }))
        );
        let tiles = a.state.tiles();
        assert_eq!(tiles.len(), 1);
        assert_eq!(tiles[0].key, fp(2));
        assert_eq!(tiles[0].status, DeviceStatus::Connected);
    }

    #[test]
    fn manual_client_to_a_different_computer_does_not_block_creation() {
        let manual = KnownClient {
            handle: 4,
            fingerprint: None,
            peer_fingerprint: Some(fp(8)),
            managed: false,
            hostname: Some("sample-2".into()),
            addresses: vec![ip(2)],
            port: 4252,
            side: Left,
            active: true,
            connected: true,
        };
        let mut a = Harness::with(
            1,
            GroupSettings {
                role: Role::Host,
                ..GroupSettings::default()
            },
            Vec::new(),
            vec![manual],
        );
        a.see_and_allow(advert(2, Role::Member, Some(1)));
        assert_eq!(creates(&a.log), vec![fp(2)]);
        assert_eq!(a.side_of(2), Some(Right));
    }

    #[test]
    fn host_advertises_no_owner() {
        let mut b = joined_member();
        b.request(Request::DisconnectFromHost);
        let actions = b.request(Request::BecomeHost);
        assert!(actions.contains(&Action::UpdateAdvert(AdvertContent {
            role: Role::Host,
            owner: None,
            join: JoinMode::Auto,
        })));
        assert!(!b.state.settings().suspended);
    }

    #[test]
    fn requests_outside_their_role_change_nothing() {
        let mut b = Harness::standby(2);
        for request in [
            Request::ExitHost,
            Request::Discover,
            Request::MoveDevice(0, Left),
            Request::DisconnectFromHost,
        ] {
            let actions = b.request(request);
            assert!(actions.is_empty(), "{actions:?}");
        }
        let mut b = joined_member();
        let actions = b.request(Request::BecomeHost);
        assert!(actions.is_empty());
        assert_eq!(b.state.role(), Role::Member);
    }

    // ===== discovery round =============================================

    #[test]
    fn round_without_anyone_ends_after_fifteen_seconds() {
        let mut a = Harness::standby(1);
        let actions = a.request(Request::BecomeHost);
        assert!(actions.contains(&Action::RestartDiscoveryQuery));
        assert!(
            events(&actions)
                .iter()
                .any(|e| matches!(e, FrontendEvent::DiscoveryStarted))
        );
        assert_eq!(finished(&a.advance(DISCOVERY_MAX_MS - 1)), None);
        assert_eq!(finished(&a.advance(1)), Some(0));
        assert!(!a.state.discovering());
    }

    #[test]
    fn round_ends_four_seconds_after_last_new_device() {
        let mut a = Harness::host(1);
        a.advance(1_000);
        a.see(advert(2, Role::Member, Some(1)));
        a.advance(3_000);
        a.see(advert(3, Role::Standby, None));
        assert_eq!(finished(&a.advance(DISCOVERY_QUIET_MS - 1)), None);
        assert_eq!(finished(&a.advance(1)), Some(2));
    }

    #[test]
    fn later_round_counts_only_new_devices() {
        let mut a = Harness::host(1);
        a.see_and_allow(advert(2, Role::Member, Some(1)));
        a.advance(DISCOVERY_MAX_MS);
        a.request(Request::Discover);
        a.see(advert(2, Role::Member, Some(1)));
        assert_eq!(finished(&a.advance(DISCOVERY_MAX_MS)), Some(0));
        assert_eq!(a.side_of(2), Some(Right), "existing device untouched");
        a.request(Request::Discover);
        a.see_and_allow(advert(3, Role::Member, Some(1)));
        assert_eq!(finished(&a.advance(DISCOVERY_QUIET_MS)), Some(1));
        assert_eq!(a.side_of(3), Some(Left));
    }

    #[test]
    fn sync_reports_everything_and_round_in_progress() {
        let mut a = Harness::host(1);
        let evs: Vec<FrontendEvent> = events(&a.state.sync());
        assert!(matches!(evs[0], FrontendEvent::LocalIdentity(_)));
        assert!(matches!(
            evs[1],
            FrontendEvent::Role {
                role: Role::Host,
                owner: None
            }
        ));
        assert!(
            matches!(&evs[2], FrontendEvent::NearbyHosts { hosts, prompt: JoinPrompt::None } if hosts.is_empty())
        );
        assert!(matches!(evs[3], FrontendEvent::Devices(_)));
        assert!(matches!(evs[4], FrontendEvent::RequireJoinConfirm(false)));
        assert!(matches!(evs[5], FrontendEvent::DiscoveryStarted));
    }

    #[test]
    fn require_confirm_setting_is_saved_and_advertised() {
        let mut b = Harness::standby(2);
        let actions = b.request(Request::SetRequireJoinConfirm(true));
        assert!(actions.contains(&Action::SaveConfig));
        assert!(
            events(&actions)
                .iter()
                .any(|e| matches!(e, FrontendEvent::RequireJoinConfirm(true)))
        );
        assert!(actions.contains(&Action::UpdateAdvert(AdvertContent {
            role: Role::Standby,
            owner: None,
            join: JoinMode::Ask,
        })));
    }

    #[test]
    fn request_from_frontend_maps_only_group_requests() {
        assert_eq!(
            Request::from_frontend(&FrontendRequest::MoveDevice(3, Top)),
            Some(Request::MoveDevice(3, Top))
        );
        assert_eq!(
            Request::from_frontend(&FrontendRequest::JoinHost("x".into())),
            Some(Request::JoinHost("x".into()))
        );
        assert_eq!(
            Request::from_frontend(&FrontendRequest::AllowDevice("x".into())),
            Some(Request::AllowDevice("x".into()))
        );
        assert_eq!(
            Request::from_frontend(&FrontendRequest::IgnoreDevice("x".into())),
            Some(Request::IgnoreDevice("x".into()))
        );
        assert_eq!(Request::from_frontend(&FrontendRequest::Sync), None);
    }
}
