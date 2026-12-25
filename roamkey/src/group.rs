//! Host and member state logic (002 research R05, R07–R10; 003 research
//! R05–R07, R15).
//!
//! [`GroupState`] is a pure state machine: it never touches the
//! network, files, the OS or the clock. The daemon feeds it [`Input`]s
//! — LAN advertisements, the current outgoing clients, incoming
//! sessions, the authorized list, the peers' capabilities and group
//! frames, user requests (Q01–Q15, `UpdatePosition`) and periodic ticks,
//! each with the current monotonic time in milliseconds — and carries out
//! the [`Action`]s it returns, in order, without further checks.
//!
//! Driving it:
//!
//! 1. Build it with [`GroupState::new`] (or [`GroupState::with_store`])
//!    from the loaded configuration, then call [`GroupState::handle`]
//!    with [`Input::Tick`] once and execute the result (it publishes the
//!    initial advertisement).
//! 2. Call [`GroupState::handle`] for every input as it happens, and
//!    with [`Input::Tick`] every [`TICK_INTERVAL_MS`] (timers: the join
//!    observation window, the discovery round, the offline grace, the
//!    resends and time-outs of group frames).
//! 3. After executing actions that change the outgoing clients or the
//!    authorized list, report the new state back
//!    ([`Input::Clients`], [`Input::Authorized`]); the same applies to
//!    changes made elsewhere (settings window, CLI).
//! 4. On frontend sync call [`GroupState::sync`].
//!
//! Trust boundary: [`Action::Authorize`] is only produced for a host
//! the user chose (Q04), one picked by the automatic-join rule in
//! [`crate::roles`] (S01), or the new host the current one handed over to
//! (S08, S09, or this computer's own hand-over); and
//! [`Action::CreateClient`] only for a computer whose advertisement names
//! this computer as its owner and that counts as allowed (S02, S12): the
//! user allowed it on this host (Q14) during this run, or it was in the
//! arrangement this computer received when it took over as host
//! (`handover_approved`). A computer that already has a connection in the
//! configuration counts as allowed too: that connection is the record of
//! the decision, so it is only re-activated and re-addressed, never
//! created again. Every other computer naming this one as its owner is
//! only listed as [`DeviceStatus::WaitingApproval`]: no connection, no
//! cell, no data.

use std::collections::{BTreeMap, BTreeSet};
use std::net::IpAddr;

use roamkey_ipc::{
    ClientHandle, DeviceOs, DeviceStatus, DeviceTile, FrontendEvent, FrontendRequest, HostInfo,
    JoinPrompt, LocalIdentity, OwnerInfo, OwnerStatus, Position, Role, TakeOverBlock,
    TakeOverFailure, TakeOverStatus,
    arrangement::{Arrangement, Cell, DropKind, DropTarget},
    group::{fingerprint_bytes, fingerprint_text, normalize_fingerprint},
    thumb::Thumb,
};
use roamkey_proto::{
    GROUP_NAME_MAX, GroupControl, GroupLayoutEntry, GroupLayoutPart, GroupOp, GroupOs, ProtoEvent,
    TakeoverDenyReason, split_group_layout,
};

use crate::roles::{
    Follow, HostSighting, JoinContext, MAX_REMEMBERED_HOSTS, Millis, OBSERVATION_MS, OwnerAdvert,
    Verdict, decide_join, follow_offline, follow_transfer, newer_round,
};
use crate::route::RouteTable;

/// How often the caller should send [`Input::Tick`].
pub const TICK_INTERVAL_MS: Millis = 500;
/// A discovery round ends after this long at the latest (FR-009).
pub const DISCOVERY_MAX_MS: Millis = 15_000;
/// ...or this long after the last new computer, once one was found.
pub const DISCOVERY_QUIET_MS: Millis = 4_000;
/// How long after a newcomer appeared a round waits for it to decide where
/// it belongs before going by [`DISCOVERY_QUIET_MS`]: its observation
/// window ([`OBSERVATION_MS`]) plus the time for this host's advertisement
/// to reach it and for its answer to come back. A computer that never
/// decides looks the same, so this also bounds the delay it can cause.
pub const NEWCOMER_DECISION_MS: Millis = OBSERVATION_MS + 4_000;
/// A computer whose advertisement was withdrawn is shown offline only
/// after this long without an advertisement or a connection (R10).
pub const OFFLINE_GRACE_MS: Millis = 10_000;
/// How long a requested [`Action::CreateClient`] is not repeated while
/// waiting for the client to show up in [`Input::Clients`].
pub const PENDING_CREATE_MS: Millis = 5_000;
/// At most this many computers are remembered as allowed but not yet
/// connected; further "allow" requests are ignored (data-model E07).
pub const MAX_APPROVED: usize = 32;
/// Resend interval of unacknowledged group frames (contracts 5.5).
pub const GROUP_RESEND_MS: Millis = 500;
/// A take-over request without an answer fails after this long.
pub const TAKEOVER_REQUEST_MS: Millis = 3_000;
/// The old host withdraws a grant that is neither acknowledged nor
/// followed by the new host advertising the host role after this long.
pub const HANDOVER_CONFIRM_MS: Millis = 5_000;
/// The old host stops waiting for members' `OwnerTransferAck` after this
/// long and becomes a member of the new host.
pub const OWNER_TRANSFER_MS: Millis = 5_000;
/// `Dismiss` is resent for at most this long; the connection is deleted
/// once it is acknowledged or this has passed.
pub const DISMISS_MS: Millis = 5_000;
/// Seconds the identify window stays up (sender side, contracts 5.4).
pub const IDENTIFY_SECS: u8 = 4;
/// "The host is handing over to another computer" is shown this long
/// after a `TakeoverDeny { Busy }`.
pub const TAKEOVER_BUSY_MS: Millis = 5_000;
/// After following a hand-over, how long the new host may still advertise
/// its former role: the notice arrives over the session, usually before
/// the new advertisement.
const NEW_HOST_ADVERT_MS: Millis = 10_000;
/// An advertisement only counts as proof of a finished hand-over after its
/// claim stood undisputed and unchanged this long: advertisements are
/// unauthenticated, and one forged under the same service name replaces the
/// real one until that is announced again.
pub const ADVERT_SETTLE_MS: Millis = 2_000;
/// How long the owner's session must be gone and both adverts must agree
/// before a member that missed a hand-over follows it (S09).
pub const FOLLOW_SETTLE_MS: Millis = 3_000;
/// How often a computer whose take-over was never confirmed is asked about
/// it again while connected.
const GRANT_PROBE_MS: Millis = 5_000;
/// A computer advertising the host role this long without confirming the
/// grant did not get it: it became the host by itself.
const GRANT_UNANSWERED_MS: Millis = 60_000;
/// How long a host must advertise a lower round than the one it removed this
/// computer in before that counts as a new round: its counter started over.
/// Longer than an advertisement from before the removal stays around.
const ROUND_SETTLE_MS: Millis = 10_000;
/// After this many unacknowledged pushes of one version of the arrangement
/// the resends slow down to one every [`PUSH_SLOW_MS`].
pub const PUSH_FAST_TRIES: u32 = 30;
pub const PUSH_SLOW_MS: Millis = 30_000;
/// A request id from the same peer counts as a repeat for this long.
const SEEN_OPS_MS: Millis = 10_000;
/// Prefix of the run-time key of a connection without a fingerprint
/// (data-model E02).
const LEGACY_PREFIX: &str = "legacy:";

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

/// Name and OS last seen for a computer of the arrangement (data-model
/// E02), for display while it is offline.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct MemberInfo {
    pub name: String,
    pub os: Option<DeviceOs>,
}

/// The arrangement as saved (data-model E01, E02).
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct StoredArrangement {
    pub epoch: u32,
    pub seq: u32,
    /// Normalized fingerprint → cell, the host at the origin. Connections
    /// without a fingerprint are not part of it (data-model E03).
    pub cells: Arrangement,
    /// Name and OS per fingerprint in `cells`.
    pub info: BTreeMap<String, MemberInfo>,
}

/// The persisted part of the feature 003 state ([`Action::StoreArrangement`];
/// configuration keys in contracts section 7). All fingerprints normalized.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct GroupStore {
    /// `None`: no arrangement saved.
    pub arrangement: Option<StoredArrangement>,
    /// Host: removed (Q11), ignored (Q15) or deleted in the settings;
    /// not listed until the next discovery round (data-model E04).
    pub dismissed: BTreeSet<String>,
    /// Host: discovery round, advertised as `r`.
    pub discover_round: u32,
    /// Member: host → its round when it removed this computer (S10).
    pub declined_rounds: BTreeMap<String, u32>,
    /// Old host: the hand-over in progress (data-model E05), or one that
    /// was granted without a confirmation. Kept until it is known whether
    /// the other computer took over.
    pub handover_to: Option<String>,
    /// New host: members inherited with the hand-over that count as
    /// allowed until their connection exists (S12).
    pub handover_approved: BTreeSet<String>,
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
    /// Wallpaper colour blocks (`wp`), when advertised and valid.
    pub wallpaper: Option<Thumb>,
    /// Discovery round (`r`) of a host, when advertised.
    pub round: Option<u32>,
}

/// What this computer should put in its own advertisement, on top of
/// identity, name, OS and addresses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdvertContent {
    pub role: Role,
    pub owner: Option<String>,
    pub join: JoinMode,
    /// Discovery round (`r`); only a host advertises one.
    pub round: Option<u32>,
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
    /// Cell saved in the client's own entry: only for a connection
    /// without a fingerprint (data-model E03).
    pub cell: Option<Cell>,
}

/// User requests handled here (Q01–Q15, Q17, `UpdatePosition`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Request {
    BecomeHost,
    ExitHost,
    Discover,
    JoinHost(String),
    DeclineHost(String),
    DisconnectFromHost,
    SetRequireJoinConfirm(bool),
    /// Q14: allow a computer that is waiting for approval.
    AllowDevice(String),
    /// Q15: ignore a computer that is waiting for approval.
    IgnoreDevice(String),
    /// Q17: allow a computer that is waiting for approval and place it
    /// on `cell`; with `push`, between two computers.
    AllowDeviceAt {
        fingerprint: String,
        cell: Cell,
        push: Option<Position>,
    },
    /// Q09: drop `key` on `cell`; with `push`, between two computers.
    ArrangeDrop {
        key: String,
        cell: Cell,
        push: Option<Position>,
    },
    /// Q10: move `key` one step towards `dir`.
    ArrangeStep {
        key: String,
        dir: Position,
    },
    /// Q11: remove `key` from the group.
    RemoveDevice {
        key: String,
    },
    /// Q12: ask `key` to identify itself.
    IdentifyDevice {
        key: String,
    },
    /// Q13: take over as host.
    TakeOverHost,
    /// The settings window's and the CLI's position of a client: drop it
    /// on the cell next to the host on that side, swapping with whoever
    /// is there (research T12).
    UpdatePosition(ClientHandle, Position),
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
            FrontendRequest::AllowDevice(fp) => Self::AllowDevice(fp.clone()),
            FrontendRequest::IgnoreDevice(fp) => Self::IgnoreDevice(fp.clone()),
            FrontendRequest::AllowDeviceAt {
                fingerprint,
                cell,
                push,
            } => Self::AllowDeviceAt {
                fingerprint: fingerprint.clone(),
                cell: *cell,
                push: *push,
            },
            FrontendRequest::ArrangeDrop { key, cell, push } => Self::ArrangeDrop {
                key: key.clone(),
                cell: *cell,
                push: *push,
            },
            FrontendRequest::ArrangeStep { key, dir } => Self::ArrangeStep {
                key: key.clone(),
                dir: *dir,
            },
            FrontendRequest::RemoveDevice { key } => Self::RemoveDevice { key: key.clone() },
            FrontendRequest::IdentifyDevice { key } => Self::IdentifyDevice { key: key.clone() },
            FrontendRequest::TakeOverHost => Self::TakeOverHost,
            FrontendRequest::UpdatePosition(handle, side) => Self::UpdatePosition(*handle, *side),
            _ => return None,
        })
    }
}

/// The kind of session a group frame arrived on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GroupVia {
    /// A session this computer dialed (it is the host of the peer).
    Dial,
    /// A session the peer dialed (the peer is this computer's host).
    Listen,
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
    /// This computer's name or address changed. Its `wallpaper` is
    /// ignored: [`Input::Wallpaper`] owns that field.
    LocalIdentity(LocalIdentity),
    /// A session with `fingerprint` (incoming or outgoing) finished its
    /// `Hello`: `grid` when it announced `CAP_GRID_V1` together with both
    /// hand-over capabilities, `group` for `CAP_GROUP_V1`.
    PeerCaps {
        fingerprint: String,
        grid: bool,
        group: bool,
    },
    /// A `GroupControl`, or a complete `GroupLayout` (all parts merged
    /// into one with `part = 0`, `parts = 1`), from `from`. The caller
    /// filters by S06 and S07 first; they are checked again here.
    GroupFrame {
        from: String,
        via: GroupVia,
        msg: ProtoEvent,
    },
    /// This computer's wallpaper colour blocks changed.
    Wallpaper(Option<Thumb>),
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
    /// Create and enable an outgoing client:
    /// `ClientConfig::new_connection()` with `fingerprint`,
    /// `managed = true`, `entered = true`, these addresses and port, on
    /// `cell` of the arrangement.
    CreateClient {
        fingerprint: String,
        name: String,
        hostname: Option<String>,
        addresses: Vec<IpAddr>,
        port: u16,
        cell: Cell,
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
    /// Delete a managed client (removal, Q11). The connection is the
    /// record of the approval, so this withdraws it as well.
    DeleteClient { handle: ClientHandle },
    /// The host's arrangement changed (keys: fingerprints, or `legacy:<n>`
    /// for a connection without one; the host at the origin): rebuild the
    /// routes and the host's own barriers, and push it to the members.
    ArrangementChanged(Arrangement),
    /// Copy these values into the configuration.
    StoreArrangement(GroupStore),
    /// Send this group frame (`GroupControl` or one `GroupLayout` part)
    /// over the session with `to`. Resends come as further actions.
    SendGroup { to: String, msg: ProtoEvent },
    /// Show `name` on this screen for `secs` seconds (V08, or a system
    /// notification without a frontend).
    ShowIdentify { name: String, secs: u8 },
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

/// The side of the host `cell` touches, if any. Fills
/// [`DeviceTile::side`] (until T054) and a client's saved `position`.
pub fn host_side(cell: Cell) -> Option<Position> {
    [
        Position::Right,
        Position::Left,
        Position::Bottom,
        Position::Top,
    ]
    .into_iter()
    .find(|side| Cell::ORIGIN.step(*side) == cell)
}

/// The side written into a client's configuration for `cell` (research
/// R14.9 item 9): the side it touches, otherwise the one its larger
/// coordinate points to (ties go to left or right).
pub fn legacy_side(cell: Cell) -> Position {
    host_side(cell).unwrap_or(if cell.x.abs() >= cell.y.abs() {
        if cell.x >= 0 {
            Position::Right
        } else {
            Position::Left
        }
    } else if cell.y >= 0 {
        Position::Bottom
    } else {
        Position::Top
    })
}

#[derive(Debug, Clone)]
struct Peer {
    advert: Advert,
    present: bool,
    first_seen: Millis,
    /// Since when it has been advertising the host role.
    host_since: Option<Millis>,
    /// Since when role, owner and "disputed" are as they are now.
    claim_since: Millis,
    /// Like `claim_since`, but an absence shorter than [`OFFLINE_GRACE_MS`]
    /// does not restart it: the network reports services as gone for a moment
    /// every now and then. For long waits only, never as proof of a claim.
    unchanged_since: Millis,
    /// Since when the discovery round is as it is now, undisputed.
    round_since: Millis,
    removed_at: Option<Millis>,
}

impl Peer {
    /// Its claim stands undisputed for [`ADVERT_SETTLE_MS`].
    fn settled(&self, now: Millis) -> bool {
        self.present
            && !self.advert.disputed
            && now >= self.claim_since.saturating_add(ADVERT_SETTLE_MS)
    }

    /// It undisputedly belongs to somebody other than `me`, or is a host.
    fn foreign_to(&self, me: &str) -> bool {
        !self.advert.disputed
            && (self.advert.role == Role::Host || self.advert.owner.as_deref() != Some(me))
    }

    /// Advertising, or withdrawn less than [`OFFLINE_GRACE_MS`] ago.
    fn online(&self, now: Millis) -> bool {
        self.present
            || self
                .removed_at
                .is_some_and(|at| now < at.saturating_add(OFFLINE_GRACE_MS))
    }
}

#[derive(Debug, Clone)]
struct Round {
    started: Millis,
    known: BTreeSet<String>,
    new: BTreeSet<String>,
    last_new: Millis,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Caps {
    grid: bool,
    group: bool,
}

/// Arrangement push to one member (data-model E10).
#[derive(Debug, Clone, Copy, Default)]
struct Push {
    sent: Option<(u32, u32)>,
    acked: Option<(u32, u32)>,
    /// How often `sent` was sent.
    tries: u32,
    next: Millis,
}

/// A group control frame resent until acknowledged or `deadline`.
#[derive(Debug, Clone)]
struct Outgoing {
    to: String,
    id: u64,
    op: GroupOp,
    deadline: Millis,
    next: Millis,
}

/// The old host's side of a hand-over (data-model 3.1, A1–A3).
#[derive(Debug, Clone, Default)]
enum Handover {
    #[default]
    Idle,
    /// A1: granted to `to`. Without a confirmation in time this goes back
    /// to `Idle` while [`GroupState::handover_to`] stays set.
    Granting {
        to: String,
        id: u64,
        since: Millis,
        acked: bool,
    },
    /// A2: telling the other members.
    Notifying {
        to: String,
        since: Millis,
        waiting: BTreeSet<String>,
    },
}

/// The requesting member's side of a hand-over (B0, B1).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
enum Takeover {
    #[default]
    Idle,
    Requesting {
        id: u64,
        since: Millis,
    },
    Failed(TakeOverFailure),
    Busy {
        until: Millis,
    },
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
    /// Fingerprint → when its `CreateClient` was sent.
    pending: BTreeMap<String, Millis>,
    mismatched: BTreeSet<ClientHandle>,
    /// Computers not to list or connect until the next discovery round
    /// or "make this the host" (Q03, Q01), from three sources: the user
    /// removed them (Q11), deleted their managed client (both also
    /// withdraw the approval, so they wait for approval again afterwards),
    /// or ignored them while they waited for approval (Q15). Persisted.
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

    // ----- feature 003 -----
    /// On a host: every computer of the group, keys as in
    /// [`Action::ArrangementChanged`], this computer at the origin. On a
    /// member: the arrangement its host pushed (the host at the origin).
    arrangement: Arrangement,
    epoch: u32,
    seq: u32,
    info: BTreeMap<String, MemberInfo>,
    discover_round: u32,
    declined_rounds: BTreeMap<String, u32>,
    handover_to: Option<String>,
    /// Third source of "allowed" (S12), see [`GroupStore::handover_approved`].
    handover_approved: BTreeSet<String>,
    stored_group: GroupStore,
    sent_arrangement: Option<Arrangement>,
    /// Clients whose side was changed outside the arrangement (settings
    /// window, CLI) since the last report: applied like Q08 (T12).
    side_moves: Vec<(String, Position)>,
    caps: BTreeMap<String, Caps>,
    push: BTreeMap<String, Push>,
    outbox: Vec<Outgoing>,
    /// `(peer, id, op)` of requests already carried out → when.
    seen_ops: BTreeMap<(String, u64, u8), Millis>,
    next_id: u64,
    /// Removed computers whose connection is kept until they acknowledge
    /// `Dismiss` (fingerprint → handle, deadline).
    removing: BTreeMap<String, (ClientHandle, Millis)>,
    handover: Handover,
    /// When to ask about an unconfirmed grant again ([`GRANT_PROBE_MS`]).
    next_probe: Millis,
    /// When the grant was given; what the new host advertised before says
    /// nothing about it. 0 after a restart: every advertisement is newer.
    granted_at: Millis,
    /// Computers whose manual connection was switched off when handing over
    /// to them; on again once they are members of this computer.
    resume: BTreeSet<String>,
    takeover: Takeover,
    /// New host (B2): the old host whose authorization is kept until it
    /// advertises "member of this computer".
    handover_from: Option<String>,
    /// S08 with "ask before joining" on: the new host to ask about.
    follow_ask: Option<String>,
    /// The new host just followed, until it is seen advertising the host
    /// role or this time has passed ([`NEW_HOST_ADVERT_MS`]).
    expected_host: Option<(String, Millis)>,
    /// S09: the new host the adverts have named without interruption while
    /// the owner's session was gone, and since when.
    follow_seen: Option<(String, Millis)>,
    sent_takeover: Option<TakeOverStatus>,
}

impl GroupState {
    /// `settings` is the configuration as loaded (with the role already
    /// inferred for legacy files, research R02); it is only written back
    /// once something changes. No feature 003 state is loaded.
    pub fn new(
        local: LocalIdentity,
        settings: GroupSettings,
        authorized: Vec<AuthorizedEntry>,
        clients: Vec<KnownClient>,
    ) -> Self {
        Self::with_store(local, settings, GroupStore::default(), authorized, clients)
    }

    /// Like [`GroupState::new`], with the saved feature 003 state.
    pub fn with_store(
        local: LocalIdentity,
        settings: GroupSettings,
        store: GroupStore,
        authorized: Vec<AuthorizedEntry>,
        clients: Vec<KnownClient>,
    ) -> Self {
        let me = untrusted_key(&local.fingerprint);
        let settings = GroupSettings {
            owner: settings.owner.as_deref().and_then(non_empty_key),
            ..settings
        };
        let stored_arrangement = store.arrangement.clone().unwrap_or_default();
        let is_host = settings.role == Role::Host;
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
            dismissed: store.dismissed.clone(),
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
            arrangement: stored_arrangement.cells,
            epoch: stored_arrangement.epoch,
            seq: stored_arrangement.seq,
            info: stored_arrangement.info,
            discover_round: store.discover_round,
            declined_rounds: store.declined_rounds.clone(),
            // Restarted during a hand-over (data-model E05): completed once
            // the new host answers, dropped when it turns out not to have
            // taken over. Only a host has one.
            handover_to: store.handover_to.clone().filter(|_| is_host),
            handover_approved: store.handover_approved.clone(),
            stored_group: store,
            sent_arrangement: None,
            side_moves: Vec::new(),
            caps: BTreeMap::new(),
            push: BTreeMap::new(),
            outbox: Vec::new(),
            seen_ops: BTreeMap::new(),
            next_id: 1,
            removing: BTreeMap::new(),
            handover: Handover::Idle,
            next_probe: 0,
            granted_at: 0,
            resume: BTreeSet::new(),
            takeover: Takeover::Idle,
            handover_from: None,
            follow_ask: None,
            expected_host: None,
            follow_seen: None,
            sent_takeover: None,
        };
        state.set_authorized(authorized);
        state.set_clients(clients);
        // Restarted between taking over and seeing the old host as a member:
        // only then a host has a former owner that is authorized and in the
        // arrangement.
        state.handover_from = state.settings.owner.clone().filter(|old| {
            is_host && state.arrangement.contains(old) && state.authorized.contains_key(old)
        });
        state
    }

    pub fn settings(&self) -> &GroupSettings {
        &self.settings
    }

    pub fn role(&self) -> Role {
        self.settings.role
    }

    /// The old host whose repeated grants this new host still answers
    /// (exception to S06).
    pub fn handover_from(&self) -> Option<&str> {
        self.handover_from.as_deref()
    }

    /// Whether `fingerprint` (normalized) is in the arrangement, or was
    /// just removed and still has to acknowledge that (S07).
    pub fn has_member(&self, fingerprint: &str) -> bool {
        self.arrangement.contains(fingerprint) || self.removing.contains_key(fingerprint)
    }

    /// The wallpaper colour blocks the computer `fingerprint` (normalized)
    /// advertises.
    pub fn advertised_wallpaper(&self, fingerprint: &str) -> Option<&Thumb> {
        self.peers.get(fingerprint)?.advert.wallpaper.as_ref()
    }

    /// The computers of this host as the frontends see them; empty unless
    /// this computer is a host.
    pub fn devices(&self) -> &[DeviceTile] {
        self.sent_devices.as_deref().unwrap_or_default()
    }

    /// Fingerprint and name of the host this computer belongs to.
    pub fn host(&self) -> Option<(String, String)> {
        (self.settings.role == Role::Member)
            .then(|| self.current_owner())
            .flatten()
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
                let wallpaper = self.local.wallpaper.take();
                self.local = LocalIdentity { wallpaper, ..local };
            }
            Input::PeerCaps {
                fingerprint,
                grid,
                group,
            } => {
                if let Some(fp) = normalize_fingerprint(&fingerprint) {
                    self.caps.insert(fp.clone(), Caps { grid, group });
                    // A member that just finished its Hello gets the
                    // arrangement again (data-model E10).
                    self.push.remove(&fp);
                }
            }
            Input::GroupFrame { from, via, msg } => self.group_frame(&from, via, msg, &mut out),
            Input::Wallpaper(thumb) => self.local.wallpaper = thumb,
        }
        self.settle(&mut out);
        out
    }

    /// Every frontend event, for a frontend that just connected
    /// (V01–V04, V07, V09 on a member, plus V05 while a round runs).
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
        let takeover = self.takeover_status();
        if self.settings.role == Role::Member {
            out.push(notify(FrontendEvent::TakeOver(takeover)));
        }
        self.sent_identity = Some(self.local.clone());
        self.sent_role = Some(self.role_value());
        self.sent_hosts = Some(self.hosts_value());
        self.sent_devices = Some(self.tiles());
        self.sent_confirm = Some(self.settings.require_join_confirm);
        self.sent_takeover = Some(takeover);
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
                let changed = peer.advert.role != advert.role
                    || peer.advert.owner != advert.owner
                    || peer.advert.disputed != advert.disputed;
                if changed || !peer.present {
                    peer.claim_since = now;
                }
                if changed || !peer.online(now) {
                    peer.unchanged_since = now;
                }
                if !peer.present
                    || peer.advert.role != advert.role
                    || peer.advert.round != advert.round
                    || peer.advert.disputed != advert.disputed
                {
                    peer.round_since = now;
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
                        claim_since: now,
                        unchanged_since: now,
                        round_since: now,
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
        // By key: handles change hands when the configuration is reloaded.
        let previous_sides: BTreeMap<String, Position> = self
            .clients
            .iter()
            .map(|c| (client_key(c), c.side))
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
                self.handover_approved.remove(fp);
            }
            // A side changed outside the arrangement (settings window,
            // CLI): applied like Q08 (T12). A change the arrangement asked
            // for already matches the side next to the host.
            let key = client_key(client);
            let wanted = self.arrangement.get(&key).and_then(host_side);
            if previous_sides
                .get(&key)
                .is_some_and(|old| *old != client.side)
                && wanted != Some(client.side)
            {
                self.side_moves.push((key, client.side));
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
        self.removing.retain(|_, (h, _)| handles.contains(h));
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
                self.handover_to = None;
                // Counted before the dismissed ones reappear, so they count
                // as new in this round.
                self.start_round(out);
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
                // Choosing a role here settles an unconfirmed hand-over; one
                // the new host confirmed still completes.
                if !matches!(self.handover, Handover::Notifying { .. }) {
                    self.drop_grant();
                }
                self.dirty = true;
            }
            Request::Discover if role == Role::Host => self.start_round(out),
            Request::JoinHost(raw) if role != Role::Host => {
                let host = normalize_fingerprint(&raw).and_then(|fp| {
                    self.peers
                        .get(&fp)
                        .filter(|p| p.present && p.advert.role == Role::Host)
                        .map(|p| (fp, p.advert.name.clone()))
                });
                // The host this computer was asked to follow may not have
                // advertised its new role yet: the old host vouched for it.
                let follow = normalize_fingerprint(&raw)
                    .filter(|fp| host.is_none() && self.follow_ask.as_ref() == Some(fp));
                match (host, follow) {
                    (Some((fp, name)), _) => self.join(fp, name, out),
                    (None, Some(fp)) => {
                        self.expect_host(&fp);
                        let name = self.peer_name(&fp);
                        self.join(fp, name, out);
                    }
                    (None, None) => log::info!("not joining: that host is not on the network"),
                }
            }
            Request::DeclineHost(raw) => {
                if let Some(fp) = normalize_fingerprint(&raw) {
                    if self.follow_ask.as_ref() == Some(&fp) {
                        self.follow_ask = None;
                    }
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
            Request::UpdatePosition(handle, side) if role == Role::Host => {
                match self.clients.iter().find(|c| c.handle == handle) {
                    Some(client) => {
                        let key = client_key(client);
                        self.drop_on(&key, DropTarget::cell(Cell::ORIGIN.step(side)));
                    }
                    None => log::info!("ignoring move of unknown client {handle}"),
                }
            }
            Request::AllowDevice(raw) => {
                if let Some(fp) = self.allowable(&raw) {
                    // Placed right away, in the order allowed (FR-014).
                    let placed = self.arrangement.insert(&self.me, &fp);
                    self.allow(fp, placed);
                }
            }
            Request::AllowDeviceAt {
                fingerprint,
                cell,
                push,
            } => {
                if let Some(fp) = self.allowable(&fingerprint) {
                    // Placed where the card was dropped; a target that does
                    // not fit this arrangement is replaced (contracts 1.2 of
                    // feature 013).
                    let target = DropTarget { cell, push };
                    let placed = self.arrangement.apply_entry(&self.me, &fp, target);
                    self.allow(fp, placed);
                }
            }
            Request::IgnoreDevice(raw) => match self.waiting_for_approval(&raw) {
                Some(fp) => {
                    log::info!("ignoring {} until the next discovery", self.peer_name(&fp));
                    self.dismissed.insert(fp);
                }
                None => log::info!("not ignoring: that computer is not waiting for approval"),
            },
            Request::ArrangeDrop { key, cell, push } if role == Role::Host => {
                if self.arranged_key(&key) {
                    self.drop_on(&key, DropTarget { cell, push });
                }
                // Replied with V04 even when nothing moved (the frontend
                // drops its preview on it).
                self.sent_devices = None;
            }
            Request::ArrangeStep { key, dir } if role == Role::Host => {
                if self.arranged_key(&key) {
                    match self.arrangement.apply_step(&self.me, &key, dir) {
                        Some(moved) => self.set_arrangement(moved),
                        None => {
                            log::info!("no place for {key} towards {dir}");
                            out.push(notify(FrontendEvent::ArrangeRejected { key }));
                        }
                    }
                }
                self.sent_devices = None;
            }
            Request::RemoveDevice { key } if role == Role::Host => {
                self.remove_device(&key, out);
                self.sent_devices = None;
            }
            Request::IdentifyDevice { key } if role == Role::Host => self.identify(&key, out),
            Request::TakeOverHost if role == Role::Member => self.request_takeover(out),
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
        // A new round (E04): the dismissed computers may show up again,
        // and a computer removed in the previous round sees the change.
        self.dismissed.clear();
        self.discover_round = self.discover_round.wrapping_add(1);
        out.push(Action::RestartDiscoveryQuery);
        out.push(notify(FrontendEvent::DiscoveryStarted));
    }

    /// Belong to `fp` from now on (S01: only called for a host the user
    /// chose, one the join rule picked, or the new host of a hand-over).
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
        self.declined_rounds.remove(&fp);
        if self.follow_ask.as_ref() == Some(&fp) {
            self.follow_ask = None;
        }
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

    // ----- arrangement (host) -----------------------------------------

    /// The normalized fingerprint in a Q14/Q17 request, if that computer
    /// may be allowed right now: it is waiting for approval and fewer than
    /// [`MAX_APPROVED`] computers are allowed without a connection yet.
    /// Otherwise the reason is logged and nothing may change.
    fn allowable(&self, raw: &str) -> Option<String> {
        match self.waiting_for_approval(raw) {
            Some(_) if self.approved.len() >= MAX_APPROVED => {
                log::info!("not allowing: too many computers allowed but not yet connected");
                None
            }
            Some(fp) => Some(fp),
            None => {
                log::info!("ignoring allow: that computer is not waiting for approval");
                None
            }
        }
    }

    /// Allow `fp` (from [`Self::allowable`]) with `placed`, the
    /// arrangement that holds its cell (Q14: auto placed, Q17: where it
    /// was dropped). The connection, the saving and the sharing follow
    /// from the approval, the same way for both.
    fn allow(&mut self, fp: String, placed: Arrangement) {
        log::info!("allowed {}", self.peer_name(&fp));
        self.set_arrangement(placed);
        self.approved.insert(fp);
    }

    /// Whether `key` may be arranged by a request: part of the
    /// arrangement. A computer waiting for approval is not (1.3.1).
    fn arranged_key(&self, key: &str) -> bool {
        let ok = self.arrangement.contains(key);
        if !ok {
            log::info!("ignoring arrangement request for {key}: not part of the arrangement");
        }
        ok
    }

    /// Drop `key` as `target` says (Q09, `UpdatePosition` without
    /// `push`); a cell that is not a drop candidate is replaced by
    /// `pick_target` with its centre, an illegal `push` is ignored
    /// (`apply_target`, contracts 1.3.2).
    fn drop_on(&mut self, key: &str, target: DropTarget) {
        let (moved, kind) = self.arrangement.apply_target(&self.me, key, target);
        if target.push.is_some() && kind != DropKind::Insert {
            log::info!("ignoring the push of the drop of {key}: not between two computers");
        }
        self.set_arrangement(moved);
    }

    /// Take `arrangement` as the host's new arrangement; a change counts
    /// as a new version (`seq` + 1).
    fn set_arrangement(&mut self, arrangement: Arrangement) {
        if arrangement != self.arrangement {
            self.arrangement = arrangement;
            self.seq = self.seq.wrapping_add(1);
        }
    }

    /// Bring the host's arrangement in line with the clients and the
    /// approvals: every client and every allowed computer has a cell,
    /// nothing else does (data-model E01, contracts 1.3.1).
    fn sync_arrangement(&mut self) {
        let me = self.me.clone();
        let sides: Vec<(String, Position)> = self
            .live_clients()
            .map(|c| (client_key(c), c.side))
            .collect();
        let mut arr = self.arrangement.clone();
        if arr.contains(&me) {
            arr.normalize(&me);
        } else {
            // First time as host (or the saved one is a member's view
            // without this computer): from the clients' sides (data-model
            // section 4).
            arr = Arrangement::from_legacy_sides(&me, &sides);
        }
        // A legacy client that was claimed keeps its cell under its
        // fingerprint.
        for client in self.live_clients() {
            if let Some(fp) = &client.fingerprint {
                let old = legacy_key(client.handle);
                if let (Some(cell), false) = (arr.get(&old), arr.contains(fp)) {
                    arr = arr
                        .iter()
                        .map(|(k, c)| {
                            if k == old {
                                (fp.clone(), cell)
                            } else {
                                (k.to_owned(), c)
                            }
                        })
                        .collect();
                }
            }
        }
        arr = self.with_saved_legacy_cells(arr);
        // Only allowed computers have a cell.
        let keys: Vec<String> = arr.iter().map(|(k, _)| k.to_owned()).collect();
        for key in keys {
            if key != me && !self.allowed_key(&key) {
                arr = arr.remove(&me, &key).unwrap_or(arr);
            }
        }
        // Every client has one: a returning one goes back to its cell.
        let missing: Vec<(String, Cell)> = self
            .live_clients()
            .map(|c| {
                let cell = c.cell.unwrap_or_else(|| Cell::ORIGIN.step(c.side));
                (client_key(c), cell)
            })
            .chain(
                self.approved
                    .iter()
                    .chain(&self.handover_approved)
                    .map(|fp| (fp.clone(), Cell::ORIGIN)),
            )
            .filter(|(k, _)| !arr.contains(k))
            .collect();
        for (key, cell) in missing {
            arr = if cell == Cell::ORIGIN {
                arr.insert(&me, &key)
            } else {
                arr.insert_at(&me, &key, cell)
            };
        }
        if !arr.is_valid(&me) {
            // A saved arrangement that only held together through a
            // connection without fingerprint, or a damaged one.
            arr.heal(&me);
            arr.normalize(&me);
            if !arr.is_valid(&me) {
                log::warn!("arrangement was invalid; rebuilt from the clients' sides");
                arr = Arrangement::from_legacy_sides(&me, &sides);
            }
        }
        // Applied after the others so a swap sees the current cells.
        for (key, side) in std::mem::take(&mut self.side_moves) {
            if arr.contains(&key) {
                log::info!("{key} was moved to {side} outside the arrangement");
                arr = arr.apply_drop(&me, &key, Cell::ORIGIN.step(side)).0;
            }
        }
        self.set_arrangement(arr);
        self.info.insert(
            me,
            MemberInfo {
                name: self.local.name.clone(),
                os: Some(self.local.os),
            },
        );
        let names: Vec<(String, MemberInfo)> = self
            .arrangement
            .iter()
            .filter_map(|(k, _)| {
                self.peers.get(k).map(|p| {
                    (
                        k.to_owned(),
                        MemberInfo {
                            name: p.advert.name.clone(),
                            os: p.advert.os,
                        },
                    )
                })
            })
            .collect();
        self.info.extend(names);
        let arrangement = &self.arrangement;
        self.info.retain(|k, _| arrangement.contains(k));
    }

    /// Put the connections without a fingerprint back on the cells saved in
    /// their own entries. The saved arrangement may only hold together with
    /// all of them, so they are added at once; returned unchanged when the
    /// result is not valid (they are then placed one by one).
    fn with_saved_legacy_cells(&self, arr: Arrangement) -> Arrangement {
        let saved: Vec<(String, Cell)> = self
            .live_clients()
            .filter(|c| c.fingerprint.is_none())
            .filter_map(|c| Some((client_key(c), c.cell?)))
            .filter(|(k, _)| !arr.contains(k))
            .collect();
        if saved.is_empty() {
            return arr;
        }
        let whole: Arrangement = arr
            .iter()
            .map(|(k, c)| (k.to_owned(), c))
            .chain(saved)
            .collect();
        if whole.is_valid(&self.me) { whole } else { arr }
    }

    /// A key that may have a cell on the host: its own, a client's, or an
    /// allowed computer's (the three sources of "allowed", S02, S12).
    fn allowed_key(&self, key: &str) -> bool {
        self.live_clients().any(|c| client_key(c) == key)
            || self.approved.contains(key)
            || self.handover_approved.contains(key)
    }

    /// Clients that are not being removed.
    fn live_clients(&self) -> impl Iterator<Item = &KnownClient> {
        self.clients
            .iter()
            .filter(|c| !self.removing.values().any(|(h, _)| *h == c.handle))
    }

    fn remove_device(&mut self, key: &str, out: &mut Vec<Action>) {
        if key == self.me {
            log::info!("ignoring removal of this computer itself");
            return;
        }
        if is_legacy_key(key) || !self.arrangement.contains(key) {
            // Connections without a fingerprint are only deleted in the
            // settings (data-model 3.3).
            log::info!("ignoring removal of {key}: not a removable member");
            return;
        }
        log::info!("removing {}", self.peer_name(key));
        let fp = key.to_owned();
        let removed = self
            .arrangement
            .remove(&self.me, &fp)
            .unwrap_or_else(|_| self.arrangement.clone());
        self.set_arrangement(removed);
        self.dismissed.insert(fp.clone());
        self.approved.remove(&fp);
        self.handover_approved.remove(&fp);
        self.pending.remove(&fp);
        self.push.remove(&fp);
        if matches!(self.handover, Handover::Idle) && self.handover_to.as_ref() == Some(&fp) {
            self.handover_to = None;
        }
        let client = self
            .clients
            .iter()
            .find(|c| c.fingerprint.as_ref() == Some(&fp))
            .map(|c| (c.handle, c.connected));
        let reachable = self.caps.get(&fp).is_some_and(|c| c.group);
        match client {
            // Tell it first; the connection carries the resends and is
            // deleted once it answered (or gave up).
            Some((handle, true)) if reachable => {
                let id = self.new_id();
                let round = self.discover_round;
                self.send_with_retry(&fp, id, GroupOp::Dismiss { round }, DISMISS_MS, out);
                self.removing
                    .insert(fp, (handle, self.now.saturating_add(DISMISS_MS)));
            }
            Some((handle, _)) => self.delete_client(handle, out),
            None => {}
        }
    }

    fn delete_client(&mut self, handle: ClientHandle, out: &mut Vec<Action>) {
        out.push(Action::DeleteClient { handle });
        // Gone from now on, even before the next report.
        self.clients.retain(|c| c.handle != handle);
        self.removing.retain(|_, (h, _)| *h != handle);
        // Otherwise the saved connection comes back with the next start.
        self.dirty = true;
    }

    fn identify(&mut self, key: &str, out: &mut Vec<Action>) {
        let reachable = self.arrangement.contains(key)
            && self.connected_member(key)
            && self.caps.get(key).is_some_and(|c| c.group);
        if !reachable {
            log::info!("ignoring identify for {key}: not an online member with group support");
            return;
        }
        let id = self.new_id();
        out.push(send_group(
            key,
            id,
            GroupOp::Identify {
                secs: IDENTIFY_SECS,
            },
        ));
    }

    /// `key` is a member with an established outgoing session.
    fn connected_member(&self, key: &str) -> bool {
        self.live_clients()
            .any(|c| c.connected && c.fingerprint.as_deref() == Some(key))
    }

    // ----- group frames -------------------------------------------------

    fn group_frame(&mut self, from: &str, via: GroupVia, msg: ProtoEvent, out: &mut Vec<Action>) {
        let Some(from) = normalize_fingerprint(from) else {
            log::warn!("dropping a group frame from an invalid fingerprint");
            return;
        };
        match (via, msg) {
            (GroupVia::Listen, ProtoEvent::GroupLayout(layout)) => {
                self.layout_received(&from, layout, out)
            }
            (GroupVia::Listen, ProtoEvent::GroupControl(control)) => {
                self.control_from_host(&from, control, out)
            }
            (GroupVia::Dial, ProtoEvent::GroupControl(control)) => {
                self.control_from_member(&from, control, out)
            }
            (via, msg) => {
                let kind = match msg {
                    ProtoEvent::GroupLayout(_) => "an arrangement",
                    ProtoEvent::GroupControl(_) => "a group notice",
                    _ => "a non-group event",
                };
                log::warn!("dropping {kind} from {from} on a {via:?} session (S06, S07)");
            }
        }
    }

    /// A request already carried out (same peer, id and operation within
    /// [`SEEN_OPS_MS`]) is only acknowledged again.
    fn first_time(&mut self, from: &str, id: u64, op: &GroupOp) -> bool {
        let key = (from.to_owned(), id, op_kind(op));
        let first = !self.seen_ops.contains_key(&key);
        self.seen_ops.insert(key, self.now);
        first
    }

    /// S06: on a member, frames from the host it belongs to.
    fn control_from_host(&mut self, from: &str, control: GroupControl, out: &mut Vec<Action>) {
        let GroupControl { id, op } = control;
        if self.settings.role == Role::Host {
            // B after taking over: the grant may arrive again. The epoch it
            // began tells it from having become the host by itself.
            if matches!(op, GroupOp::TakeoverGrant { epoch } if epoch == self.epoch)
                && self.handover_from.as_deref() == Some(from)
            {
                out.push(send_group(from, id, GroupOp::TakeoverGrantAck));
            } else {
                log::info!("ignoring {op} from {from}: this computer is the host");
            }
            return;
        }
        if self.settings.owner.as_deref() != Some(from) {
            log::warn!("ignoring {op} from {from}: not the host this computer belongs to (S06)");
            return;
        }
        match op {
            GroupOp::Identify { secs } => {
                if self.first_time(from, id, &op) {
                    out.push(Action::ShowIdentify {
                        name: self.local.name.clone(),
                        secs,
                    });
                }
            }
            GroupOp::TakeoverGrant { epoch } => self.takeover_granted(from, id, epoch, out),
            GroupOp::TakeoverDeny { reason } => self.takeover_denied(id, reason),
            GroupOp::OwnerTransfer { new_fp, name } => {
                self.owner_transfer(from, id, &new_fp, &name, out)
            }
            GroupOp::Dismiss { round } => self.dismissed_by_host(from, id, round, out),
            other => log::info!("ignoring {other} from the host"),
        }
    }

    /// S07: on a host, frames from computers in the arrangement.
    fn control_from_member(&mut self, from: &str, control: GroupControl, out: &mut Vec<Action>) {
        let GroupControl { id, op } = control;
        if self.settings.role != Role::Host {
            log::info!("ignoring {op} from {from}: this computer is not the host");
            if op == GroupOp::TakeoverRequest {
                let reason = TakeoverDenyReason::NotHost;
                out.push(send_group(from, id, GroupOp::TakeoverDeny { reason }));
            }
            return;
        }
        if !self.arrangement.contains(from) && !self.removing.contains_key(from) {
            log::warn!("ignoring {op} from {from}: not part of the arrangement (S07)");
            return;
        }
        match op {
            GroupOp::LayoutAck { epoch, seq } => {
                if let Some(push) = self.push.get_mut(from) {
                    push.acked = Some((epoch, seq));
                }
                // Granting began a new epoch, which only a computer that is
                // still a member acknowledges.
                if matches!(self.handover, Handover::Idle)
                    && self.handover_to.as_deref() == Some(from)
                    && epoch == self.epoch
                {
                    log::info!("{from} did not take over; it is still a member");
                    self.handover_to = None;
                    self.dirty = true;
                }
            }
            GroupOp::TakeoverRequest => self.takeover_requested(from, id, out),
            GroupOp::TakeoverGrantAck => {
                if let Handover::Granting {
                    to,
                    id: granted,
                    acked,
                    ..
                } = &mut self.handover
                {
                    if to == from && *granted == id {
                        *acked = true;
                    }
                } else if matches!(self.handover, Handover::Idle)
                    && self.handover_to.as_deref() == Some(from)
                {
                    self.notify_members(from.to_owned(), out);
                }
                self.acknowledged(from, id);
            }
            GroupOp::OwnerTransferAck => {
                if let Handover::Notifying { waiting, .. } = &mut self.handover {
                    waiting.remove(from);
                }
                self.acknowledged(from, id);
            }
            GroupOp::DismissAck => {
                self.acknowledged(from, id);
                if let Some((handle, _)) = self.removing.get(from).copied() {
                    self.delete_client(handle, out);
                }
            }
            other => log::info!("ignoring {other} from {from}"),
        }
    }

    /// A member: a new version of the arrangement from the host.
    fn layout_received(&mut self, from: &str, layout: GroupLayoutPart, out: &mut Vec<Action>) {
        if self.settings.role == Role::Host || self.settings.owner.as_deref() != Some(from) {
            log::warn!(
                "ignoring an arrangement from {from}: not the host this computer belongs to (S06)"
            );
            return;
        }
        if fingerprint_bytes(from) != Some(layout.host_fp) {
            log::warn!("ignoring an arrangement from {from}: it names another host");
            return;
        }
        let mut cells = BTreeMap::new();
        let mut info = BTreeMap::new();
        for entry in &layout.entries {
            let key = fingerprint_text(&entry.fp);
            let cell = Cell::new(i32::from(entry.x), i32::from(entry.y));
            if cells.insert(key.clone(), cell).is_some() {
                log::warn!("ignoring an arrangement from {from}: {key} appears twice");
                return;
            }
            info.insert(
                key,
                MemberInfo {
                    name: entry.name.clone(),
                    os: device_os(entry.os),
                },
            );
        }
        let arrangement: Arrangement = cells.into_iter().collect();
        if !arrangement.is_valid(from) {
            log::warn!(
                "ignoring an arrangement from {from}: overlapping, split or host not at the origin"
            );
            return;
        }
        let version = (layout.epoch, layout.seq);
        // Versions only compare between arrangements of the same host: the
        // one held may come from a former host with a higher version.
        let current =
            (self.arrangement.get(from) == Some(Cell::ORIGIN)).then_some((self.epoch, self.seq));
        if current.is_some_and(|current| version < current) {
            log::info!("ignoring an older arrangement {version:?} from {from}");
            return;
        }
        if current != Some(version) {
            log::info!("arrangement {version:?} from {from}");
            self.arrangement = arrangement;
            (self.epoch, self.seq) = version;
            self.info = info;
        }
        out.push(send_group(
            from,
            0,
            GroupOp::LayoutAck {
                epoch: version.0,
                seq: version.1,
            },
        ));
    }

    /// C (data-model 3.1 step 6): acknowledge first, then follow.
    fn owner_transfer(
        &mut self,
        from: &str,
        id: u64,
        new_fp: &[u8; 32],
        name: &str,
        out: &mut Vec<Action>,
    ) {
        // Before anything else: following closes the session with the old
        // host, after which the acknowledgement could not be sent.
        out.push(send_group(from, id, GroupOp::OwnerTransferAck));
        let op = GroupOp::OwnerTransfer {
            new_fp: *new_fp,
            name: name.to_owned(),
        };
        if !self.first_time(from, id, &op) {
            return;
        }
        let new_host = fingerprint_text(new_fp);
        if new_host == self.me {
            log::info!("hand-over to this computer arrives as a grant, not as a transfer");
            return;
        }
        let verdict = self.with_join_context(|ctx| follow_transfer(ctx, from, &new_host));
        match verdict {
            Follow::Join { fingerprint } => {
                let name = display_name(name, &fingerprint);
                log::info!("the host handed over to {name}; following");
                self.expect_host(&fingerprint);
                self.join(fingerprint, name, out);
            }
            Follow::Ask { fingerprint } => {
                log::info!("the host handed over; asking whether to follow");
                self.follow_ask = Some(fingerprint);
            }
            Follow::No => log::info!("the host handed over; not following (S08)"),
        }
    }

    /// Removed by the host (data-model 3.3): acknowledge, then leave.
    fn dismissed_by_host(&mut self, from: &str, id: u64, round: u32, out: &mut Vec<Action>) {
        out.push(send_group(from, id, GroupOp::DismissAck));
        if !self.first_time(from, id, &GroupOp::Dismiss { round }) {
            return;
        }
        log::info!("removed by the host; back to the home screen");
        self.declined_rounds.insert(from.to_owned(), round);
        if let Some(peer) = self.peers.get_mut(from) {
            // What it advertised until now is from before the removal.
            peer.round_since = self.now;
        }
        self.revoke(from.to_owned(), out);
        self.settings.owner = None;
        self.settings.owner_name = None;
        self.settings.role = Role::Standby;
        self.settings.suspended = false;
        self.prompt = JoinPrompt::None;
        self.arrangement = Arrangement::default();
        self.info.clear();
        (self.epoch, self.seq) = (0, 0);
        self.dirty = true;
    }

    // ----- hand-over: the member asking (B) ---------------------------

    fn request_takeover(&mut self, out: &mut Vec<Action>) {
        let status = self.takeover_status();
        if !matches!(
            status,
            TakeOverStatus::Available | TakeOverStatus::Failed(_)
        ) {
            log::info!("not taking over: {status:?}");
            return;
        }
        let Some(owner) = self.settings.owner.clone() else {
            return;
        };
        log::info!("asking {} to hand over", self.peer_name(&owner));
        let id = self.new_id();
        self.takeover = Takeover::Requesting {
            id,
            since: self.now,
        };
        self.send_with_retry(
            &owner,
            id,
            GroupOp::TakeoverRequest,
            TAKEOVER_REQUEST_MS,
            out,
        );
    }

    /// B1 → B2 (data-model 3.1 step 1): save, acknowledge, advertise as
    /// host. Neither `revoke`, `disconnect` nor `join`: their
    /// `CloseIncoming` would cut the old host's session, so its resends and
    /// acknowledgements could not arrive (step 2).
    fn takeover_granted(&mut self, from: &str, id: u64, epoch: u32, out: &mut Vec<Action>) {
        match self.takeover {
            Takeover::Requesting { id: asked, .. } if asked == id => {}
            _ => {
                log::info!("ignoring a grant that answers no request of this computer");
                return;
            }
        }
        log::info!(
            "{} handed over; this computer is the host now",
            self.peer_name(from)
        );
        self.acknowledged(from, id);
        let me = self.me.clone();
        let mut arr = self.arrangement.clone();
        if !arr.contains(&me) || !arr.is_valid(from) {
            arr = Arrangement::new(from).insert(from, &me);
        }
        arr.normalize(&me);
        self.handover_approved = arr
            .iter()
            .map(|(k, _)| k.to_owned())
            .filter(|k| *k != me && !is_legacy_key(k))
            .collect();
        self.arrangement = arr;
        (self.epoch, self.seq) = (epoch, 0);
        // Becoming the host starts a new round (E04): whoever this computer
        // removed or ignored when it was the host before is let in again,
        // and sees the round change.
        self.dismissed.clear();
        self.discover_round = self.discover_round.wrapping_add(1);
        self.settings.role = Role::Host;
        self.settings.suspended = false;
        self.prompt = JoinPrompt::None;
        self.takeover = Takeover::Idle;
        self.handover_from = Some(from.to_owned());
        self.dirty = true;
        self.flush_store(out);
        out.push(send_group(from, id, GroupOp::TakeoverGrantAck));
        // The host advertisement follows in `flush`.
    }

    fn takeover_denied(&mut self, id: u64, reason: TakeoverDenyReason) {
        let Takeover::Requesting { id: asked, .. } = self.takeover else {
            return;
        };
        if asked != id {
            return;
        }
        log::info!("the host declined the take-over: {reason:?}");
        self.outbox.retain(|o| o.id != id);
        self.takeover = match reason {
            TakeoverDenyReason::Busy => Takeover::Busy {
                until: self.now.saturating_add(TAKEOVER_BUSY_MS),
            },
            _ => Takeover::Failed(TakeOverFailure::Denied),
        };
    }

    /// V09 on a member.
    fn takeover_status(&self) -> TakeOverStatus {
        match self.takeover {
            Takeover::Requesting { .. } => return TakeOverStatus::InProgress,
            Takeover::Busy { until } if self.now < until => {
                return TakeOverStatus::Unavailable(TakeOverBlock::Busy);
            }
            _ => {}
        }
        let owner = match (&self.settings.owner, self.settings.role) {
            (Some(owner), Role::Member) => owner,
            _ => return TakeOverStatus::Unavailable(TakeOverBlock::NotMember),
        };
        if !self.incoming.contains_key(owner) {
            // S11: the host must be online and connected.
            return TakeOverStatus::Unavailable(TakeOverBlock::HostOffline);
        }
        if !self.caps.get(owner).is_some_and(|c| c.group) {
            return TakeOverStatus::Unavailable(TakeOverBlock::HostTooOld);
        }
        match self.takeover {
            Takeover::Failed(failure) => TakeOverStatus::Failed(failure),
            _ => TakeOverStatus::Available,
        }
    }

    // ----- hand-over: the old host (A) ----------------------------------

    fn takeover_requested(&mut self, from: &str, id: u64, out: &mut Vec<Action>) {
        let busy = match &self.handover {
            Handover::Idle => false,
            Handover::Granting { to, .. } | Handover::Notifying { to, .. } => to != from,
        };
        let reason = if !self.connected_member(from) {
            Some(TakeoverDenyReason::NotMember)
        } else if busy {
            Some(TakeoverDenyReason::Busy)
        } else {
            None
        };
        if let Some(reason) = reason {
            log::info!("declining take-over by {from}: {reason:?}");
            out.push(send_group(from, id, GroupOp::TakeoverDeny { reason }));
            return;
        }
        if let Handover::Granting {
            to, id: granted, ..
        } = &mut self.handover
        {
            // Asked again while granting: answer this request too.
            debug_assert_eq!(to.as_str(), from);
            *granted = id;
        } else if matches!(self.handover, Handover::Notifying { .. }) {
            // Already handed over; the new host acknowledges again.
        } else {
            log::info!("handing over to {}", self.peer_name(from));
            // A1: saved before answering (data-model E05).
            self.epoch = self.epoch.wrapping_add(1);
            self.seq = 0;
            self.handover_to = Some(from.to_owned());
            self.granted_at = self.now;
            self.handover = Handover::Granting {
                to: from.to_owned(),
                id,
                since: self.now,
                acked: false,
            };
            self.dirty = true;
            self.flush_store(out);
        }
        let epoch = self.epoch;
        self.outbox
            .retain(|o| !matches!(o.op, GroupOp::TakeoverGrant { .. }));
        self.send_with_retry(
            from,
            id,
            GroupOp::TakeoverGrant { epoch },
            HANDOVER_CONFIRM_MS,
            out,
        );
    }

    /// Forget a grant the new host has not confirmed.
    fn drop_grant(&mut self) {
        self.outbox
            .retain(|o| !matches!(o.op, GroupOp::TakeoverGrant { .. }));
        self.handover = Handover::Idle;
        self.handover_to = None;
    }

    /// A1 → A2 → A3, and withdrawing a grant (data-model 3.1 steps 3–4).
    fn progress_handover(&mut self, out: &mut Vec<Action>) {
        let now = self.now;
        match self.handover.clone() {
            Handover::Idle => {
                let Some(to) = self
                    .handover_to
                    .clone()
                    .filter(|_| self.settings.role == Role::Host)
                else {
                    return;
                };
                // Advertisements do not complete it any more, however long
                // they stand: only the new host's own answer does.
                if self.grant_is_void(&to) {
                    log::info!("{to} did not take over; staying the host");
                    self.handover_to = None;
                    self.dirty = true;
                } else if now >= self.next_probe
                    && self.connected_member(&to)
                    && self.caps.get(&to).is_some_and(|c| c.group)
                {
                    // Acknowledged if it took over. A member ignores it (id 0
                    // answers no request) and acknowledges the arrangement.
                    self.next_probe = now.saturating_add(GRANT_PROBE_MS);
                    let epoch = self.epoch;
                    out.push(send_group(&to, 0, GroupOp::TakeoverGrant { epoch }));
                }
            }
            Handover::Granting {
                to, since, acked, ..
            } => {
                // Seeing the new host advertise as host counts as its
                // acknowledgement (research R14.9 item 2).
                if acked || self.hosting(&to) {
                    self.notify_members(to, out);
                } else if now >= since.saturating_add(HANDOVER_CONFIRM_MS) {
                    log::info!(
                        "hand-over to {to} not confirmed; staying the host until it is known \
                         to have taken over"
                    );
                    self.outbox
                        .retain(|o| !matches!(o.op, GroupOp::TakeoverGrant { .. }));
                    self.handover = Handover::Idle;
                    self.next_probe = now.saturating_add(GROUP_RESEND_MS);
                }
            }
            Handover::Notifying {
                to,
                since,
                mut waiting,
            } => {
                // Following closes the session with this computer, so the
                // acknowledgement may be lost; the advertisement tells too,
                // but not while that session is still up.
                waiting.retain(|m| self.session_up(m) || !self.advertises_owner(m, &to));
                if waiting.is_empty() || now >= since.saturating_add(OWNER_TRANSFER_MS) {
                    self.finish_handover(to, out);
                }
            }
        }
    }

    /// Whether the unconfirmed grant to `to` can be forgotten: `to` is seen
    /// as something other than a host since, or as a host that does not
    /// confirm the grant (it became one by itself), or no connection is left
    /// to ask it through.
    fn grant_is_void(&self, to: &str) -> bool {
        if self.client_index(to).is_none() {
            return true;
        }
        let Some(peer) = self.peers.get(to).filter(|p| p.settled(self.now)) else {
            return false;
        };
        if peer.advert.role == Role::Host {
            let since = peer.unchanged_since.max(self.granted_at);
            self.now >= since.saturating_add(GRANT_UNANSWERED_MS)
        } else {
            peer.unchanged_since > self.granted_at
        }
    }

    /// `fp` credibly advertises the host role (see [`ADVERT_SETTLE_MS`]).
    fn hosting(&self, fp: &str) -> bool {
        self.peers
            .get(fp)
            .is_some_and(|p| p.advert.role == Role::Host && p.settled(self.now))
    }

    /// `fp` currently advertises, undisputed, `owner` as the host it
    /// belongs to.
    fn advertises_owner(&self, fp: &str, owner: &str) -> bool {
        self.peers.get(fp).is_some_and(|p| {
            p.present && !p.advert.disputed && p.advert.owner.as_deref() == Some(owner)
        })
    }

    /// A session dialed to `fp` is established.
    fn session_up(&self, fp: &str) -> bool {
        self.clients
            .iter()
            .any(|c| c.connected && c.fingerprint.as_deref() == Some(fp))
    }

    /// A2: tell every other online member; the automatic connections stay
    /// enabled meanwhile, or the notices could not be sent (step 3).
    fn notify_members(&mut self, to: String, out: &mut Vec<Action>) {
        self.outbox
            .retain(|o| !matches!(o.op, GroupOp::TakeoverGrant { .. }));
        let Some(new_fp) = fingerprint_bytes(&to) else {
            return;
        };
        let name = truncate_name(&self.peer_name(&to));
        let members: Vec<String> = self
            .arrangement
            .iter()
            .map(|(k, _)| k.to_owned())
            .filter(|k| *k != to && *k != self.me)
            .filter(|k| self.connected_member(k) && self.caps.get(k).is_some_and(|c| c.group))
            .collect();
        for member in &members {
            let id = self.new_id();
            let op = GroupOp::OwnerTransfer {
                new_fp,
                name: name.clone(),
            };
            self.send_with_retry(member, id, op, OWNER_TRANSFER_MS, out);
        }
        self.handover = Handover::Notifying {
            to: to.clone(),
            since: self.now,
            waiting: members.into_iter().collect(),
        };
        if matches!(&self.handover, Handover::Notifying { waiting, .. } if waiting.is_empty()) {
            self.finish_handover(to, out);
        }
    }

    /// A3 (step 4): belong to the new host. The automatic connections are
    /// disabled by the next settle, as when stepping down.
    fn finish_handover(&mut self, to: String, out: &mut Vec<Action>) {
        log::info!("handed over to {to}; this computer is a member now");
        self.outbox
            .retain(|o| !matches!(o.op, GroupOp::OwnerTransfer { .. }));
        let mut arr = self.arrangement.clone();
        for key in arr
            .iter()
            .map(|(k, _)| k.to_owned())
            .filter(|k| is_legacy_key(k))
            .collect::<Vec<_>>()
        {
            arr = arr.remove(&self.me, &key).unwrap_or(arr);
        }
        arr.normalize(&to);
        self.arrangement = arr;
        self.handover = Handover::Idle;
        self.handover_to = None;
        self.round = None;
        // A manual connection to the new host would dial it at the next
        // crossing, and ask its user to authorize this computer.
        for client in self.clients.iter_mut().filter(|c| {
            !c.managed
                && c.active
                && [&c.fingerprint, &c.peer_fingerprint]
                    .into_iter()
                    .any(|fp| fp.as_ref() == Some(&to))
        }) {
            client.active = false;
            self.resume.insert(to.clone());
            out.push(Action::SetClientActive {
                handle: client.handle,
                active: false,
            });
        }
        let name = self.peer_name(&to);
        self.expect_host(&to);
        self.join(to, name, out);
    }

    fn expect_host(&mut self, fp: &str) {
        self.expected_host = Some((fp.to_owned(), self.now.saturating_add(NEW_HOST_ADVERT_MS)));
    }

    /// The host just followed has not advertised its new role yet. Its old
    /// advertisement must neither look like "the host stepped down" nor
    /// like a hand-over back to the former host (S09).
    fn awaiting_new_host(&mut self) -> bool {
        let awaiting = self.expected_host.as_ref().is_some_and(|(fp, until)| {
            self.now < *until
                && self.settings.role == Role::Member
                && self.settings.owner.as_ref() == Some(fp)
                && !self
                    .peers
                    .get(fp)
                    .is_some_and(|p| p.present && p.advert.role == Role::Host)
        });
        if !awaiting {
            self.expected_host = None;
        }
        awaiting
    }

    /// B2 → B3 (step 5): once the old host advertises "member of this
    /// computer", its authorization goes. Its session normally ended by
    /// then; one that stays (a manual connection) is closed too, after the
    /// advertisement stood for a moment.
    fn finish_takeover(&mut self, out: &mut Vec<Action>) {
        let Some(old) = self.handover_from.clone() else {
            return;
        };
        let connected = self.incoming.contains_key(&old);
        let done = self.peers.get(&old).is_some_and(|p| {
            p.present
                && !p.advert.disputed
                && p.advert.role == Role::Member
                && p.advert.owner.as_deref() == Some(self.me.as_str())
                && (!connected || p.settled(self.now))
        });
        if done {
            log::info!("{} is a member now", self.peer_name(&old));
            out.push(Action::Unauthorize {
                fingerprint: old.clone(),
            });
            if connected {
                out.push(Action::CloseIncoming {
                    fingerprint: old.clone(),
                });
            }
            self.authorized.remove(&old);
            self.handover_from = None;
            if self.settings.owner.as_ref() == Some(&old) {
                self.settings.owner = None;
                self.settings.owner_name = None;
            }
            self.dirty = true;
        }
    }

    // ----- sending ------------------------------------------------------

    fn new_id(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id = self.next_id.wrapping_add(1).max(1);
        id
    }

    fn send_with_retry(
        &mut self,
        to: &str,
        id: u64,
        op: GroupOp,
        for_ms: Millis,
        out: &mut Vec<Action>,
    ) {
        out.push(send_group(to, id, op.clone()));
        self.outbox.push(Outgoing {
            to: to.to_owned(),
            id,
            op,
            deadline: self.now.saturating_add(for_ms),
            next: self.now.saturating_add(GROUP_RESEND_MS),
        });
    }

    fn acknowledged(&mut self, from: &str, id: u64) {
        self.outbox.retain(|o| !(o.to == from && o.id == id));
    }

    fn resend(&mut self, out: &mut Vec<Action>) {
        let now = self.now;
        self.outbox.retain(|o| now < o.deadline);
        for o in &mut self.outbox {
            if now >= o.next {
                o.next = now.saturating_add(GROUP_RESEND_MS);
                out.push(send_group(&o.to, o.id, o.op.clone()));
            }
        }
        self.seen_ops
            .retain(|_, at| now < at.saturating_add(SEEN_OPS_MS));
        let expired: Vec<ClientHandle> = self
            .removing
            .values()
            .filter(|(_, deadline)| now >= *deadline)
            .map(|(h, _)| *h)
            .chain(self.removing.iter().filter_map(|(fp, (h, _))| {
                // It left without its `DismissAck` arriving (leaving closes
                // the session that carries it).
                let left = !self.session_up(fp)
                    && self
                        .peers
                        .get(fp)
                        .is_some_and(|p| p.present && p.foreign_to(&self.me));
                left.then_some(*h)
            }))
            .collect();
        for handle in expired {
            self.delete_client(handle, out);
        }
    }

    /// Push the arrangement to every connected member with group support
    /// until it acknowledges this version (data-model E10). A connection to
    /// a host or to somebody else's member gets none: it would not take it.
    fn push_layouts(&mut self, out: &mut Vec<Action>) {
        if self.settings.role != Role::Host || !matches!(self.handover, Handover::Idle) {
            return;
        }
        let targets: BTreeSet<String> = self
            .arrangement
            .iter()
            .map(|(k, _)| k.to_owned())
            .filter(|k| self.connected_member(k) && self.caps.get(k).is_some_and(|c| c.group))
            .filter(|k| !self.peers.get(k).is_some_and(|p| p.foreign_to(&self.me)))
            .collect();
        self.push.retain(|k, _| targets.contains(k));
        let version = (self.epoch, self.seq);
        let now = self.now;
        let due: Vec<String> = targets
            .into_iter()
            .filter(|k| {
                let push = self.push.get(k).copied().unwrap_or_default();
                push.acked != Some(version) && (push.sent != Some(version) || now >= push.next)
            })
            .collect();
        if due.is_empty() {
            return;
        }
        let Some(parts) = self.layout_parts() else {
            return;
        };
        for key in due {
            for part in &parts {
                out.push(Action::SendGroup {
                    to: key.clone(),
                    msg: part.clone(),
                });
            }
            let push = self.push.entry(key).or_default();
            push.tries = if push.sent == Some(version) {
                push.tries.saturating_add(1)
            } else {
                1
            };
            push.sent = Some(version);
            push.next = now.saturating_add(if push.tries < PUSH_FAST_TRIES {
                GROUP_RESEND_MS
            } else {
                PUSH_SLOW_MS
            });
        }
    }

    /// The arrangement as pushed: computers with a fingerprint only (the
    /// rest healed around the host), split into parts.
    fn layout_parts(&self) -> Option<Vec<ProtoEvent>> {
        let mut arr = self.arrangement.clone();
        for key in arr
            .iter()
            .map(|(k, _)| k.to_owned())
            .filter(|k| is_legacy_key(k))
            .collect::<Vec<_>>()
        {
            arr = arr.remove(&self.me, &key).unwrap_or(arr);
        }
        let host_fp = fingerprint_bytes(&self.me)?;
        let mut entries = Vec::new();
        for (key, cell) in arr.iter() {
            let fp = fingerprint_bytes(key)?;
            let (Ok(x), Ok(y)) = (i16::try_from(cell.x), i16::try_from(cell.y)) else {
                log::warn!("not pushing the arrangement: {key} is beyond the wire's range");
                return None;
            };
            let info = self.info.get(key);
            let name = if key == self.me {
                self.local.name.clone()
            } else {
                info.map(|i| i.name.clone())
                    .unwrap_or_else(|| self.peer_name(key))
            };
            let os = if key == self.me {
                Some(self.local.os)
            } else {
                info.and_then(|i| i.os)
            };
            entries.push(GroupLayoutEntry {
                fp,
                x,
                y,
                os: group_os(os),
                name: truncate_name(&name),
            });
        }
        Some(split_group_layout(self.epoch, self.seq, host_fp, entries))
    }

    // ----- derived state ----------------------------------------------

    fn settle(&mut self, out: &mut Vec<Action>) {
        self.resend(out);
        self.progress_handover(out);
        if self.settings.role == Role::Host {
            self.finish_takeover(out);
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
            for (handle, _) in std::mem::take(&mut self.removing).into_values() {
                self.delete_client(handle, out);
            }
            self.pending.clear();
            self.approved.clear();
            self.push.clear();
            self.side_moves.clear();
            self.round = None;
            self.forget_old_rounds();
            // A join changes what the rules see; evaluate once more so
            // the prompt and role reflect the new owner.
            if self.evaluate_member(out) {
                self.evaluate_member(out);
            }
        }
        if let Takeover::Requesting { id, since } = self.takeover {
            if self.settings.role != Role::Member {
                self.takeover = Takeover::Idle;
            } else if self.now >= since.saturating_add(TAKEOVER_REQUEST_MS) {
                log::info!("the host did not answer the take-over request");
                self.outbox.retain(|o| o.id != id);
                self.takeover = Takeover::Failed(TakeOverFailure::NoAnswer);
            }
        }
        let now = self.now;
        self.pending
            .retain(|_, since| now < since.saturating_add(PENDING_CREATE_MS));
        let with_client: BTreeSet<String> = self
            .clients
            .iter()
            .flat_map(|c| [c.fingerprint.clone(), c.peer_fingerprint.clone()])
            .flatten()
            .collect();
        self.peers
            .retain(|fp, p| p.online(now) || with_client.contains(fp));
        self.push_layouts(out);
        let tiles = self.tiles();
        self.update_round(&tiles, out);
        self.flush(tiles, out);
    }

    /// S10: a host that removed this computer and has started a new
    /// discovery round since is a candidate again. So is one whose counter
    /// started over (its configuration was reset), see [`ROUND_SETTLE_MS`].
    fn forget_old_rounds(&mut self) {
        let peers = &self.peers;
        let now = self.now;
        let before = self.declined_rounds.len();
        self.declined_rounds.retain(|fp, round| {
            peers
                .get(fp)
                .filter(|p| p.present && p.advert.role == Role::Host)
                .is_none_or(|p| {
                    let started_over = p.advert.round.is_some_and(|seen| seen != *round)
                        && !p.advert.disputed
                        && now >= p.round_since.saturating_add(ROUND_SETTLE_MS);
                    !newer_round(p.advert.round, *round) && !started_over
                })
        });
        if self.declined_rounds.len() != before {
            self.dirty = true;
        }
    }

    /// Run `f` on the context the join rules look at.
    fn with_join_context<T>(&self, f: impl FnOnce(&JoinContext<'_>) -> T) -> T {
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
        let host_rounds: BTreeMap<String, u32> = self
            .peers
            .iter()
            .filter(|(_, p)| p.present && p.advert.role == Role::Host)
            .filter_map(|(fp, p)| p.advert.round.map(|r| (fp.clone(), r)))
            .collect();
        let legacy: BTreeSet<String> = if self.settings.owner.is_none() {
            self.authorized.keys().cloned().collect()
        } else {
            BTreeSet::new()
        };
        let members: BTreeSet<String> =
            self.arrangement.iter().map(|(k, _)| k.to_owned()).collect();
        let hosts_seen = if self.hosts_seen_full {
            MAX_REMEMBERED_HOSTS + 1
        } else {
            self.hosts_seen.len()
        };
        let owner = self.settings.owner.as_deref();
        let owner_advert = owner
            .and_then(|o| self.peers.get(o))
            .filter(|p| p.present)
            .map(|p| OwnerAdvert {
                role: p.advert.role,
                owner: p.advert.owner.as_deref(),
            });
        f(&JoinContext {
            role: self.settings.role,
            suspended: self.settings.suspended,
            require_confirm: self.settings.require_join_confirm,
            owner,
            owner_authorized: owner.is_some_and(|o| self.authorized.contains_key(o)),
            legacy_trusted: &legacy,
            declined: &self.declined,
            hosts_seen,
            hosts: &hosts,
            now: self.now,
            owner_advert,
            arrangement_members: &members,
            host_rounds: &host_rounds,
            declined_rounds: &self.declined_rounds,
        })
    }

    /// S09, once it is credible: the adverts are unauthenticated, so
    /// they count only while the owner has no session with this computer
    /// (it would say so itself, S08) and after they agreed, undisputed, for
    /// [`FOLLOW_SETTLE_MS`]. `None` while that time runs.
    fn follow_while_away(&mut self) -> Option<Follow> {
        let credible = |fp: &str| self.peers.get(fp).is_some_and(|p| !p.advert.disputed);
        let follow = self.with_join_context(follow_offline);
        let new_host = match &follow {
            Follow::Join { fingerprint } | Follow::Ask { fingerprint } => Some(fingerprint.clone()),
            Follow::No => None,
        }
        .filter(|new| credible(new))
        .filter(|_| {
            self.settings
                .owner
                .as_ref()
                .is_some_and(|old| credible(old) && !self.incoming.contains_key(old))
        });
        let Some(new_host) = new_host else {
            self.follow_seen = None;
            return Some(Follow::No);
        };
        let since = match &self.follow_seen {
            Some((seen, since)) if *seen == new_host => *since,
            _ => {
                self.follow_seen = Some((new_host, self.now));
                self.now
            }
        };
        (self.now >= since.saturating_add(FOLLOW_SETTLE_MS)).then_some(follow)
    }

    /// Returns whether this computer joined a host.
    fn evaluate_member(&mut self, out: &mut Vec<Action>) -> bool {
        if self.awaiting_new_host() {
            self.prompt = JoinPrompt::None;
            return false;
        }
        // S09 first, apart from the automatic join.
        let Some(follow) = self.follow_while_away() else {
            // Neither a stranger to ask about nor a host that stepped down.
            self.prompt = JoinPrompt::None;
            return false;
        };
        let ask = match follow {
            Follow::Join { fingerprint } => {
                let name = self.peer_name(&fingerprint);
                log::info!(
                    "the host handed over to {name} while this computer was away; following"
                );
                self.join(fingerprint, name, out);
                return true;
            }
            Follow::Ask { fingerprint } => Some(fingerprint),
            Follow::No => self.follow_ask.clone(),
        };
        let decision = self.with_join_context(decide_join);
        self.prompt = match (ask, decision.verdict) {
            // S08/S09 with confirmation on take precedence over other
            // questions.
            (Some(fingerprint), _) => JoinPrompt::Confirm {
                fingerprint,
                handed_over: true,
            },
            (None, Verdict::Prompt(prompt)) => prompt,
            (None, Verdict::AutoJoin { fingerprint }) => {
                let name = self
                    .peers
                    .get(&fingerprint)
                    .map(|p| p.advert.name.clone())
                    .unwrap_or_else(|| display_name("", &fingerprint));
                log::info!("joining host {name} automatically");
                self.join(fingerprint, name, out);
                return true;
            }
            (None, Verdict::Idle | Verdict::Wait { .. }) => JoinPrompt::None,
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
        self.follow_ask = None;
        self.sync_arrangement();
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
            if self.removing.contains_key(&fp) {
                // Keeps its session until it acknowledged `Dismiss`.
                continue;
            }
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
                } else if peer.present && self.resume.remove(&fp) && !client.active {
                    client.active = true;
                    out.push(Action::SetClientActive {
                        handle: client.handle,
                        active: true,
                    });
                    self.dirty = true;
                }
                continue;
            }
            // S02, S12: a new connection only for a computer that is
            // allowed; the others wait for approval (see `awaits_approval`).
            let allowed = self.approved.contains(&fp) || self.handover_approved.contains(&fp);
            if !allowed
                || !peer.present
                || advert.join == JoinMode::Off
                || self.pending.contains_key(&fp)
                || self.dismissed.contains(&fp)
                || self.legacy_candidate(advert).is_some()
            {
                continue;
            }
            if !self.arrangement.contains(&fp) {
                let placed = self.arrangement.insert(&me, &fp);
                self.set_arrangement(placed);
            }
            let Some(cell) = self.arrangement.get(&fp) else {
                continue;
            };
            self.pending.insert(fp.clone(), self.now);
            out.push(Action::CreateClient {
                fingerprint: fp,
                name: advert.name.clone(),
                hostname: advert.hostname.clone(),
                addresses: advert.addresses.clone(),
                port: advert.port,
                cell,
            });
            self.dirty = true;
        }

        // Stop dialing managed clients that no longer belong here (S02).
        // The computer being handed over to keeps its session until the
        // hand-over completes (data-model 3.1 step 3) or is dropped.
        // The members being told about it, and removed computers, end their
        // sessions themselves; until then an advertisement proves nothing.
        if matches!(self.handover, Handover::Notifying { .. }) {
            return;
        }
        let handing_to = self.handover_to.clone();
        let removing: Vec<ClientHandle> = self.removing.values().map(|(h, _)| *h).collect();
        for client in self
            .clients
            .iter_mut()
            .filter(|c| c.managed && c.active && !removing.contains(&c.handle))
        {
            let foreign = client
                .fingerprint
                .as_ref()
                .filter(|fp| handing_to.as_ref() != Some(*fp))
                .and_then(|fp| self.peers.get(fp))
                .is_some_and(|p| p.present && p.foreign_to(&me));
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

    /// Computers that appeared less than [`NEWCOMER_DECISION_MS`] ago,
    /// belong to nobody and may still join this host by themselves: they
    /// observe the network first, so ending a round now would miss that
    /// they end up waiting for approval. Those that ask their user first,
    /// or see several hosts, never decide on their own.
    fn undecided_newcomers(&self) -> BTreeSet<String> {
        let other_host = self
            .peers
            .values()
            .any(|p| p.present && p.advert.role == Role::Host);
        if other_host {
            return BTreeSet::new();
        }
        self.peers
            .iter()
            .filter(|(_, p)| {
                p.present
                    && p.advert.role == Role::Standby
                    && p.advert.owner.is_none()
                    && p.advert.join == JoinMode::Auto
                    && self.now < p.first_seen.saturating_add(NEWCOMER_DECISION_MS)
            })
            .map(|(fp, _)| fp.clone())
            .collect()
    }

    fn update_round(&mut self, tiles: &[DeviceTile], out: &mut Vec<Action>) {
        let now = self.now;
        let undecided = self.undecided_newcomers();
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
        let settled = !round.new.is_empty()
            && quiet >= DISCOVERY_QUIET_MS
            && round.new.is_disjoint(&undecided);
        if elapsed >= DISCOVERY_MAX_MS || settled {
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

    /// The persisted part of the feature 003 state as it is now.
    fn store_value(&self) -> GroupStore {
        // Connections without a fingerprint keep their cell in their own
        // entry instead (E03); the saved arrangement may be split until
        // they are placed again.
        let cells: Arrangement = self
            .arrangement
            .iter()
            .filter(|(k, _)| !is_legacy_key(k))
            .map(|(k, c)| (k.to_owned(), c))
            .collect();
        let arrangement = (!cells.is_empty()).then(|| StoredArrangement {
            epoch: self.epoch,
            seq: self.seq,
            info: self
                .info
                .iter()
                .filter(|(k, _)| cells.contains(k))
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect(),
            cells,
        });
        GroupStore {
            arrangement,
            dismissed: self.dismissed.clone(),
            discover_round: self.discover_round,
            declined_rounds: self.declined_rounds.clone(),
            handover_to: self.handover_to.clone(),
            handover_approved: self.handover_approved.clone(),
        }
    }

    /// Emit what changed in the persisted state right away (when an
    /// action must follow the write, data-model 3.1).
    fn flush_store(&mut self, out: &mut Vec<Action>) {
        if self.settings != self.stored {
            self.stored = self.settings.clone();
            out.push(Action::StoreSettings(self.settings.clone()));
            self.dirty = true;
        }
        let store = self.store_value();
        if store != self.stored_group {
            self.stored_group = store.clone();
            out.push(Action::StoreArrangement(store));
            self.dirty = true;
        }
        if std::mem::take(&mut self.dirty) {
            out.push(Action::SaveConfig);
        }
    }

    fn flush(&mut self, tiles: Vec<DeviceTile>, out: &mut Vec<Action>) {
        if self.settings.role == Role::Host
            && self.sent_arrangement.as_ref() != Some(&self.arrangement)
        {
            self.sent_arrangement = Some(self.arrangement.clone());
            out.push(Action::ArrangementChanged(self.arrangement.clone()));
        }
        if self.settings.role != Role::Host {
            self.sent_arrangement = None;
        }
        self.flush_store(out);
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
        let takeover = self.takeover_status();
        if self.sent_takeover != Some(takeover) {
            self.sent_takeover = Some(takeover);
            out.push(notify(FrontendEvent::TakeOver(takeover)));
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
            round: (self.settings.role == Role::Host).then_some(self.discover_round),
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

    /// Keys of the arrangement the cursor can get to from the host right
    /// now (E06 `reachable`): straight lines over offline computers
    /// (`route.rs`), plus any connected computer next to the host (an old
    /// version is entered through the host's own barrier).
    fn reachable_keys(&self) -> BTreeSet<String> {
        let keys: Vec<(&str, Cell)> = self
            .arrangement
            .iter()
            .filter(|(k, _)| *k != self.me)
            .collect();
        let connected = |key: &str| {
            self.live_clients()
                .any(|c| c.connected && client_key(c) == key)
        };
        let table = RouteTable::from_cells(
            keys.iter()
                .enumerate()
                .map(|(i, (_, cell))| (i as u64, *cell)),
        );
        let routable = |i: u64| {
            keys.get(i as usize)
                .is_some_and(|(k, _)| connected(k) && self.caps.get(*k).is_some_and(|c| c.grid))
        };
        let mut out: BTreeSet<String> = table
            .reachable_from_host(&routable)
            .into_iter()
            .filter_map(|i| keys.get(i as usize).map(|(k, _)| (*k).to_owned()))
            .collect();
        out.extend(
            keys.iter()
                .filter(|(k, c)| host_side(*c).is_some() && connected(k))
                .map(|(k, _)| (*k).to_owned()),
        );
        out
    }

    /// The host's device list (empty unless this computer is the host):
    /// computers with a cell in `(y, x)` order, then the others in the
    /// order they first appeared (E06).
    fn tiles(&mut self) -> Vec<DeviceTile> {
        if self.settings.role != Role::Host {
            return Vec::new();
        }
        let now = self.now;
        let me = self.me.clone();
        let reachable = self.reachable_keys();
        let mut tiles = Vec::new();
        for client in self.live_clients() {
            let key = client_key(client);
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
                .or_else(|| self.info.get(&key).map(|i| i.name.clone()))
                .or_else(|| client.hostname.clone())
                .or_else(|| client.addresses.first().map(IpAddr::to_string))
                .unwrap_or_else(|| format!("#{}", client.handle));
            tiles.push(DeviceTile {
                handle: Some(client.handle),
                fingerprint: fp.clone(),
                name,
                os: peer.and_then(|p| p.advert.os),
                address: peer
                    .and_then(|p| p.advert.addresses.first().copied())
                    .or_else(|| client.addresses.first().copied()),
                status,
                cell: self.arrangement.get(&key),
                wallpaper: peer.and_then(|p| p.advert.wallpaper.clone()),
                reachable: !client.connected || reachable.contains(&key),
                group: fp
                    .as_ref()
                    .and_then(|fp| self.caps.get(fp))
                    .is_some_and(|c| c.group),
                key,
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
            let status = if advert.owner.as_ref() == Some(&me) {
                if advert.join == JoinMode::Off || self.dismissed.contains(fp) {
                    continue;
                }
                if self.awaits_approval(fp, peer) {
                    DeviceStatus::WaitingApproval
                } else {
                    // Allowed: being connected; or disputed (T20), or
                    // withdrawn within the grace, until that ends.
                    DeviceStatus::Connecting
                }
            } else if advert.owner.is_none()
                && advert.role == Role::Standby
                && advert.join != JoinMode::Off
                && !self.arrangement.contains(fp)
            {
                if self.dismissed.contains(fp) {
                    continue;
                }
                DeviceStatus::WaitingConfirm
            } else if self.arrangement.contains(fp) {
                // Inherited with a hand-over, not following yet.
                DeviceStatus::Disconnected
            } else {
                continue;
            };
            // Neither waiting kind has a cell (1.3.1).
            let cell = match status {
                DeviceStatus::WaitingApproval | DeviceStatus::WaitingConfirm => None,
                _ => self.arrangement.get(fp),
            };
            tiles.push(DeviceTile {
                key: fp.clone(),
                handle: None,
                fingerprint: Some(fp.clone()),
                name: advert.name.clone(),
                os: advert.os,
                address: advert.addresses.first().copied(),
                status,
                cell,
                wallpaper: advert.wallpaper.clone(),
                reachable: cell.is_some(),
                group: false,
            });
        }
        // Allowed computers of the arrangement that are not around.
        let listed: BTreeSet<String> = tiles.iter().map(|t| t.key.clone()).collect();
        for (key, cell) in self.arrangement.iter() {
            if key == me || listed.contains(key) || is_legacy_key(key) {
                continue;
            }
            let info = self.info.get(key);
            tiles.push(DeviceTile {
                key: key.to_owned(),
                handle: None,
                fingerprint: Some(key.to_owned()),
                name: info
                    .map(|i| i.name.clone())
                    .unwrap_or_else(|| display_name("", key)),
                os: info.and_then(|i| i.os),
                address: None,
                status: DeviceStatus::Offline,
                cell: Some(cell),
                wallpaper: None,
                reachable: true,
                group: false,
            });
        }
        // Stable order: first appearance. A claimed legacy client keeps
        // the slot it had under its handle key.
        for tile in &tiles {
            if self.order.contains(&tile.key) {
                continue;
            }
            let old = tile.handle.map(legacy_key);
            match old.and_then(|old| self.order.iter().position(|k| *k == old)) {
                Some(idx) => self.order[idx] = tile.key.clone(),
                None => self.order.push(tile.key.clone()),
            }
        }
        tiles.sort_by_key(|t| {
            (
                t.cell.is_none(),
                t.cell.map(|c| (c.y, c.x)),
                self.order_index(&t.key),
            )
        });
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
        if let Some(info) = self.info.get(fp).filter(|i| !i.name.trim().is_empty()) {
            return info.name.clone();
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
    /// withdrawn less than [`OFFLINE_GRACE_MS`] ago), is not a host, names
    /// this computer as its owner and has not switched joining off; no
    /// client exists for it, it is not the candidate for claiming a legacy
    /// manual client, the user has neither ignored nor allowed it, and it
    /// was not inherited with a hand-over (S12). Disputed computers are
    /// included.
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
            && !self.handover_approved.contains(fp)
    }

    /// The normalized fingerprint in a Q14/Q15/Q17 request, if it names a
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

fn send_group(to: &str, id: u64, op: GroupOp) -> Action {
    Action::SendGroup {
        to: to.to_owned(),
        msg: ProtoEvent::GroupControl(GroupControl { id, op }),
    }
}

/// Discriminant of `op` for recognizing repeated requests.
fn op_kind(op: &GroupOp) -> u8 {
    match op {
        GroupOp::Identify { .. } => 1,
        GroupOp::LayoutAck { .. } => 2,
        GroupOp::TakeoverRequest => 3,
        GroupOp::TakeoverGrant { .. } => 4,
        GroupOp::TakeoverGrantAck => 5,
        GroupOp::TakeoverDeny { .. } => 6,
        GroupOp::OwnerTransfer { .. } => 7,
        GroupOp::OwnerTransferAck => 8,
        GroupOp::Dismiss { .. } => 9,
        GroupOp::DismissAck => 10,
    }
}

fn group_os(os: Option<DeviceOs>) -> GroupOs {
    match os {
        Some(DeviceOs::Macos) => GroupOs::Macos,
        Some(DeviceOs::Windows) => GroupOs::Windows,
        Some(DeviceOs::Linux) => GroupOs::Linux,
        None => GroupOs::Unknown,
    }
}

fn device_os(os: GroupOs) -> Option<DeviceOs> {
    match os {
        GroupOs::Macos => Some(DeviceOs::Macos),
        GroupOs::Windows => Some(DeviceOs::Windows),
        GroupOs::Linux => Some(DeviceOs::Linux),
        GroupOs::Unknown => None,
    }
}

/// At most [`GROUP_NAME_MAX`] bytes, cut at a character boundary.
fn truncate_name(name: &str) -> String {
    let mut end = name.len().min(GROUP_NAME_MAX);
    while !name.is_char_boundary(end) {
        end -= 1;
    }
    name[..end].to_owned()
}

fn legacy_key(handle: ClientHandle) -> String {
    format!("{LEGACY_PREFIX}{handle}")
}

fn is_legacy_key(key: &str) -> bool {
    key.starts_with(LEGACY_PREFIX)
}

/// The run-time key of a client (data-model E02): its fingerprint, or
/// `legacy:<handle>` without one.
pub(crate) fn client_key(client: &KnownClient) -> String {
    client
        .fingerprint
        .clone()
        .unwrap_or_else(|| legacy_key(client.handle))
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
    use roamkey_ipc::group::fingerprint_bytes;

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
            wallpaper: None,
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
            wallpaper: None,
            round: None,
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
            Self::with_store(me, settings, GroupStore::default(), authorized, clients)
        }

        fn with_store(
            me: u8,
            settings: GroupSettings,
            store: GroupStore,
            authorized: Vec<AuthorizedEntry>,
            clients: Vec<KnownClient>,
        ) -> Self {
            let state = GroupState::with_store(
                identity(me),
                settings,
                store,
                authorized.clone(),
                clients.clone(),
            );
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
                    // Like `service.rs`.
                    Action::CreateClient {
                        fingerprint,
                        hostname,
                        addresses,
                        port,
                        cell,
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
                            side: legacy_side(cell),
                            active: true,
                            connected: false,
                            cell: None,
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
                    Action::ArrangementChanged(arrangement) => {
                        for c in &mut self.clients {
                            let key = client_key(c);
                            if let Some(side) = arrangement.get(&key).and_then(host_side) {
                                if c.side != side {
                                    c.side = side;
                                    clients = true;
                                }
                            }
                        }
                    }
                    Action::DeleteClient { handle } => {
                        self.clients.retain(|c| c.handle != handle);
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

        /// The user chooses "Add" for computer `n` without dragging (Q14).
        fn allow(&mut self, n: u8) -> Vec<Action> {
            self.request(Request::AllowDevice(fp(n)))
        }

        /// The user clicks "Ignore" for computer `n` (Q15).
        fn ignore(&mut self, n: u8) -> Vec<Action> {
            self.request(Request::IgnoreDevice(fp(n)))
        }

        /// The user drags the card of computer `n` into the arrangement
        /// and releases it as `cell` and `push` say (Q17).
        fn allow_at(&mut self, n: u8, cell: Cell, push: Option<Position>) -> Vec<Action> {
            self.request(Request::AllowDeviceAt {
                fingerprint: fp(n),
                cell,
                push,
            })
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

        /// Cell of computer `n` in the host's arrangement.
        fn cell_of(&self, n: u8) -> Option<Cell> {
            self.state.arrangement.get(&fp(n))
        }

        /// Computer `n` delivers a group control frame.
        fn control(&mut self, n: u8, via: GroupVia, id: u64, op: GroupOp) -> Vec<Action> {
            self.run(Input::GroupFrame {
                from: fp(n),
                via,
                msg: ProtoEvent::GroupControl(GroupControl { id, op }),
            })
        }

        fn caps(&mut self, n: u8, group: bool) -> Vec<Action> {
            self.run(Input::PeerCaps {
                fingerprint: fp(n),
                grid: group,
                group,
            })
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
                join: JoinMode::Auto,
                round: None,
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
            round: None,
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
        assert_eq!(
            prompt_of(&b),
            JoinPrompt::Confirm {
                fingerprint: fp(1),
                handed_over: false
            }
        );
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
        assert_eq!(
            prompt_of(&b),
            JoinPrompt::Confirm {
                fingerprint: fp(9),
                handed_over: false
            }
        );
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
            round: None,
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
        assert_eq!(
            prompt_of(&b),
            JoinPrompt::Confirm {
                fingerprint: fp(9),
                handed_over: false
            }
        );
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
        assert_eq!(
            prompt_of(&b),
            JoinPrompt::Confirm {
                fingerprint: fp(9),
                handed_over: false
            }
        );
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
        assert_eq!(
            prompt_of(&b),
            JoinPrompt::Confirm {
                fingerprint: fp(3),
                handed_over: false
            }
        );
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
        assert_eq!(
            prompt_of(&b),
            JoinPrompt::Confirm {
                fingerprint: fp(3),
                handed_over: false
            }
        );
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
        assert_eq!(
            prompt_of(&b),
            JoinPrompt::Confirm {
                fingerprint: fp(1),
                handed_over: false
            }
        );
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
        assert_eq!(
            prompt_of(&b),
            JoinPrompt::Confirm {
                fingerprint: fp(3),
                handed_over: false
            }
        );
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
        assert_eq!(
            prompt_of(&b),
            JoinPrompt::Confirm {
                fingerprint: fp(3),
                handed_over: false
            }
        );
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
        assert_eq!(
            prompt_of(&b),
            JoinPrompt::Confirm {
                fingerprint: fp(1),
                handed_over: false
            }
        );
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
            Action::CreateClient { cell, port: 4302, addresses, .. }
                if *addresses == vec![ip(2)] && *cell == Cell::new(1, 0)
        )));
        a.connect_client(2, true);
        assert_eq!(a.tile(2).unwrap().status, DeviceStatus::Connected);
    }

    #[test]
    fn host_places_by_ring_and_places_the_fifth_and_later_too() {
        let mut a = Harness::host(1);
        for n in 2..=10 {
            a.see_and_allow(advert(n, Role::Member, Some(1)));
        }
        // Every allowed computer gets a cell and a connection (no more
        // "waiting to be arranged" for lack of a side, G08).
        assert_eq!(creates(&a.log).len(), 9);
        let cells: Vec<Option<Cell>> = (2..=10).map(|n| a.cell_of(n)).collect();
        let expected = [
            (1, 0),
            (-1, 0),
            (0, 1),
            (0, -1),
            (1, 1),
            (1, -1),
            (-1, 1),
            (-1, -1),
            (2, 0),
        ]
        .map(|(x, y)| Some(Cell::new(x, y)));
        assert_eq!(cells, expected);
        assert_eq!(
            [a.side_of(2), a.side_of(3), a.side_of(4), a.side_of(5)],
            [Some(Right), Some(Left), Some(Bottom), Some(Top)]
        );
        let fifth = a.tile(6).unwrap();
        assert_eq!(fifth.cell, Some(Cell::new(1, 1)));
        assert!(fifth.handle.is_some());
        // Enabled (kept connected) although it does not touch the host.
        assert_eq!(fifth.status, DeviceStatus::Connecting);
        assert!(
            a.clients
                .iter()
                .find(|c| c.fingerprint == Some(fp(6)))
                .unwrap()
                .active
        );
        assert!(a.state.approved.is_empty());
        // Ordered by cell: (y, x).
        let keys: Vec<String> = a.state.tiles().into_iter().map(|t| t.key).collect();
        let by_cell: Vec<String> = [9, 5, 7, 3, 2, 10, 8, 4, 6].map(fp).to_vec();
        assert_eq!(keys[..by_cell.len()].to_vec(), by_cell[..9].to_vec());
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
            cell: None,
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
    fn update_position_swaps_and_saves() {
        let mut a = Harness::host(1);
        a.see_and_allow(advert(2, Role::Member, Some(1)));
        a.see_and_allow(advert(3, Role::Member, Some(1)));
        let h2 = a.clients[0].handle;
        let actions = a.request(Request::UpdatePosition(h2, Left));
        assert_eq!(a.side_of(2), Some(Left));
        assert_eq!(a.side_of(3), Some(Right));
        assert!(actions.contains(&Action::SaveConfig));
        // Free side: only the mover moves.
        a.request(Request::UpdatePosition(h2, Top));
        assert_eq!(a.side_of(2), Some(Top));
        assert_eq!(a.side_of(3), Some(Right));
        assert_eq!(a.cell_of(2), Some(Cell::new(0, -1)));
        // Unknown handle: nothing.
        let actions = a.request(Request::UpdatePosition(99, Bottom));
        assert!(
            !actions
                .iter()
                .any(|a| matches!(a, Action::ArrangementChanged(_)))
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
                        | Action::DeleteClient { .. }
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
        assert_eq!((tile.handle, tile.cell), (None, None));
        assert!(!tile.reachable && !tile.group);
        assert_eq!(tile.name, "sample-2");
        assert_eq!(tile.address, Some(ip(2)));
        // Another one allowed later still lands on the right.
        a.see(advert(3, Role::Member, Some(1)));
        let actions = a.allow(3);
        assert!(actions.iter().any(|act| matches!(
            act,
            Action::CreateClient { fingerprint, cell, .. }
                if *fingerprint == fp(3) && *cell == Cell::new(1, 0)
        )));
        assert_eq!(a.status_of(2), Some(DeviceStatus::WaitingApproval));
        assert_eq!(a.tile(2).unwrap().cell, None);
        assert!(!a.state.arrangement.contains(&fp(2)));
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
        assert_eq!(shown[0].cell, Some(Cell::new(1, 0)));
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
            cell: None,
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
        // Disputed, so the approval is held without a connection.
        a.see(disputed(advert(6, Role::Member, Some(1))));
        a.allow(6);
        assert_eq!(a.status_of(6), Some(DeviceStatus::Connecting));
        assert_eq!(a.state.approved, BTreeSet::from([fp(6)]));
        a.request(Request::ExitHost);
        assert!(a.state.approved.is_empty());
        assert!(a.state.tiles().is_empty());
        a.request(Request::BecomeHost);
        assert_eq!(a.status_of(6), Some(DeviceStatus::WaitingApproval));
        assert_eq!(a.cell_of(6), None, "its cell went with the approval");
        // The four with connections are back without asking.
        for n in 2..=5 {
            assert_ne!(a.status_of(n), Some(DeviceStatus::WaitingApproval));
            assert!(a.cell_of(n).is_some());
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
        // Allowed, so it keeps its cell; shown as not belonging here.
        let tile = a.tile(2).unwrap();
        assert_eq!(tile.status, DeviceStatus::Disconnected);
        assert_eq!(tile.cell, Some(Cell::new(1, 0)));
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
        // Allowed, so it keeps its cell while away.
        let tile = a.tile(2).unwrap();
        assert_eq!(tile.status, DeviceStatus::Offline);
        assert_eq!(tile.cell, Some(Cell::new(1, 0)));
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
        // Placed when allowed, before any connection exists.
        assert_eq!(tile.handle, None);
        assert_eq!(tile.cell, Some(Cell::new(1, 0)));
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
    fn allowed_with_every_side_taken_is_placed_all_the_same() {
        let mut a = Harness::host(1);
        for n in 2..=5 {
            a.see_and_allow(advert(n, Role::Member, Some(1)));
        }
        a.see(advert(6, Role::Member, Some(1)));
        let actions = a.allow(6);
        assert!(actions.iter().any(|act| matches!(
            act,
            Action::CreateClient { fingerprint, cell, .. }
                if *fingerprint == fp(6) && *cell == Cell::new(1, 1)
        )));
        let tile = a.tile(6).unwrap();
        assert_eq!(tile.cell, Some(Cell::new(1, 1)));
        assert!(tile.handle.is_some());
        assert!(a.state.approved.is_empty());
        // A side frees up: the arrangement heals around the host, nothing
        // is asked again and nothing is created twice.
        let before = a.log.len();
        a.clients.retain(|c| c.fingerprint != Some(fp(2)));
        let clients = a.clients.clone();
        a.run(Input::Clients(clients));
        assert_eq!(a.cell_of(2), None);
        assert_eq!(creates(&a.log).len(), 5);
        assert!(!ever_waiting_for_approval(&a.log[before..], 6));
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
        assert_eq!(tile.handle, None);
        assert_eq!(tile.cell, Some(Cell::new(1, 0)));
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
            finished_counts(&a.advance(NEWCOMER_DECISION_MS)),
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
            cell: None,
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
            cell: None,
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
            round: Some(1),
        })));
        assert!(!b.state.settings().suspended);
    }

    #[test]
    fn requests_outside_their_role_change_nothing() {
        let mut b = Harness::standby(2);
        for request in [
            Request::ExitHost,
            Request::Discover,
            Request::UpdatePosition(0, Left),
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
        // It asks its user first, so there is no decision to wait for.
        a.see(Advert {
            join: JoinMode::Ask,
            ..advert(3, Role::Standby, None)
        });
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
            round: None,
        })));
    }

    #[test]
    fn request_from_frontend_maps_only_group_requests() {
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
        for push in [None, Some(Right)] {
            assert_eq!(
                Request::from_frontend(&FrontendRequest::AllowDeviceAt {
                    fingerprint: "x".into(),
                    cell: Cell::new(-1, 0),
                    push,
                }),
                Some(Request::AllowDeviceAt {
                    fingerprint: "x".into(),
                    cell: Cell::new(-1, 0),
                    push,
                })
            );
        }
        assert_eq!(
            Request::from_frontend(&FrontendRequest::ArrangeDrop {
                key: "x".into(),
                cell: Cell::new(1, 2),
                push: None,
            }),
            Some(Request::ArrangeDrop {
                key: "x".into(),
                cell: Cell::new(1, 2),
                push: None,
            })
        );
        assert_eq!(
            Request::from_frontend(&FrontendRequest::ArrangeDrop {
                key: "x".into(),
                cell: Cell::new(0, 0),
                push: Some(Left),
            }),
            Some(Request::ArrangeDrop {
                key: "x".into(),
                cell: Cell::new(0, 0),
                push: Some(Left),
            })
        );
        assert_eq!(
            Request::from_frontend(&FrontendRequest::ArrangeStep {
                key: "x".into(),
                dir: Top
            }),
            Some(Request::ArrangeStep {
                key: "x".into(),
                dir: Top
            })
        );
        assert_eq!(
            Request::from_frontend(&FrontendRequest::RemoveDevice { key: "x".into() }),
            Some(Request::RemoveDevice { key: "x".into() })
        );
        assert_eq!(
            Request::from_frontend(&FrontendRequest::IdentifyDevice { key: "x".into() }),
            Some(Request::IdentifyDevice { key: "x".into() })
        );
        assert_eq!(
            Request::from_frontend(&FrontendRequest::TakeOverHost),
            Some(Request::TakeOverHost)
        );
        assert_eq!(
            Request::from_frontend(&FrontendRequest::UpdatePosition(3, Left)),
            Some(Request::UpdatePosition(3, Left))
        );
        assert_eq!(Request::from_frontend(&FrontendRequest::Sync), None);
    }

    // ===== feature 003: arrangement, removal, hand-over ================

    fn host_advert(n: u8, round: u32) -> Advert {
        Advert {
            round: Some(round),
            ..advert(n, Role::Host, None)
        }
    }

    fn host_settings() -> GroupSettings {
        GroupSettings {
            role: Role::Host,
            ..GroupSettings::default()
        }
    }

    /// Group control frames in `actions` addressed to computer `n`.
    fn controls_to(actions: &[Action], n: u8) -> Vec<GroupControl> {
        actions
            .iter()
            .filter_map(|a| match a {
                Action::SendGroup {
                    to,
                    msg: ProtoEvent::GroupControl(c),
                } if *to == fp(n) => Some(c.clone()),
                _ => None,
            })
            .collect()
    }

    /// Arrangement parts in `actions` addressed to computer `n`.
    fn layouts_to(actions: &[Action], n: u8) -> Vec<GroupLayoutPart> {
        actions
            .iter()
            .filter_map(|a| match a {
                Action::SendGroup {
                    to,
                    msg: ProtoEvent::GroupLayout(p),
                } if *to == fp(n) => Some(p.clone()),
                _ => None,
            })
            .collect()
    }

    fn position(actions: &[Action], pred: impl Fn(&Action) -> bool) -> Option<usize> {
        actions.iter().position(pred)
    }

    fn last_store(actions: &[Action]) -> Option<GroupStore> {
        actions.iter().rev().find_map(|a| match a {
            Action::StoreArrangement(s) => Some(s.clone()),
            _ => None,
        })
    }

    fn cuts_sessions(actions: &[Action]) -> bool {
        actions
            .iter()
            .any(|a| matches!(a, Action::Unauthorize { .. } | Action::CloseIncoming { .. }))
    }

    fn arrangement(cells: &[(u8, i32, i32)]) -> Arrangement {
        cells
            .iter()
            .map(|(n, x, y)| (fp(*n), Cell::new(*x, *y)))
            .collect()
    }

    /// Host 1 with these members allowed, connected and with group
    /// support.
    fn host_with_members(members: &[u8]) -> Harness {
        let mut a = Harness::host(1);
        for &n in members {
            a.see_and_allow(advert(n, Role::Member, Some(1)));
            a.connect_client(n, true);
            a.caps(n, true);
        }
        a
    }

    /// Hand the latest arrangement `a` pushed to `m` (computer `n`) and its
    /// acknowledgement back.
    fn deliver_layout(a: &mut Harness, m: &mut Harness, n: u8) {
        let part = layouts_to(&a.log, n).pop().expect("arrangement pushed");
        let replies = m.run(Input::GroupFrame {
            from: fp(1),
            via: GroupVia::Listen,
            msg: ProtoEvent::GroupLayout(part),
        });
        for c in controls_to(&replies, 1) {
            a.control(n, GroupVia::Dial, c.id, c.op);
        }
    }

    /// Member `n` of host 1, connected, holding the host's arrangement.
    fn member_of(a: &mut Harness, n: u8) -> Harness {
        let mut m = Harness::standby(n);
        m.see(advert(1, Role::Host, None));
        m.advance(OBSERVATION_MS);
        assert_eq!(m.state.role(), Role::Member);
        m.run(Input::IncomingConnected { fingerprint: fp(1) });
        m.caps(1, true);
        deliver_layout(a, &mut m, n);
        m
    }

    /// Host 1 (A) with members 2 (B) and 3 (C), all holding the
    /// arrangement 3 – 1 – 2.
    fn group_of_three() -> (Harness, Harness, Harness) {
        let mut a = host_with_members(&[2, 3]);
        let b = member_of(&mut a, 2);
        let c = member_of(&mut a, 3);
        assert_eq!(
            b.state.arrangement,
            arrangement(&[(1, 0, 0), (2, 1, 0), (3, -1, 0)])
        );
        (a, b, c)
    }

    /// B asks, A grants: the grant frame and A's actions.
    fn grant(a: &mut Harness, b: &mut Harness) -> (GroupControl, Vec<Action>) {
        let asked = b.request(Request::TakeOverHost);
        let request = controls_to(&asked, 1).pop().expect("request sent");
        assert_eq!(request.op, GroupOp::TakeoverRequest);
        let granted = a.control(2, GroupVia::Dial, request.id, request.op);
        let grant = controls_to(&granted, 2).pop().expect("grant sent");
        (grant, granted)
    }

    // ----- placing on cells --------------------------------------------

    #[test]
    fn waiting_computer_has_no_cell_until_allowed_then_is_placed_and_saved() {
        let mut a = Harness::host(1);
        a.see(advert(2, Role::Member, Some(1)));
        a.advance(10_000);
        assert!(!a.state.arrangement.contains(&fp(2)));
        assert_eq!(a.tile(2).unwrap().cell, None);
        let seq = a.state.seq;
        let actions = a.allow(2);
        assert_eq!(a.state.seq, seq + 1);
        assert_eq!(a.cell_of(2), Some(Cell::new(1, 0)));
        let stored = last_store(&actions).expect("saved");
        let saved = stored.arrangement.expect("arrangement saved");
        assert_eq!(saved.cells.get(&fp(2)), Some(Cell::new(1, 0)));
        assert_eq!(saved.seq, a.state.seq);
        assert!(actions.contains(&Action::SaveConfig));
        assert!(
            actions
                .iter()
                .any(|act| matches!(act, Action::ArrangementChanged(arr) if arr.contains(&fp(2))))
        );
    }

    #[test]
    fn computers_are_placed_in_the_order_they_are_allowed() {
        let mut a = Harness::host(1);
        for n in 2..=4 {
            a.see(advert(n, Role::Member, Some(1)));
        }
        for n in [4, 2, 3] {
            a.allow(n);
        }
        assert_eq!(a.cell_of(4), Some(Cell::new(1, 0)));
        assert_eq!(a.cell_of(2), Some(Cell::new(-1, 0)));
        assert_eq!(a.cell_of(3), Some(Cell::new(0, 1)));
    }

    #[test]
    fn returning_computers_go_back_to_their_cells() {
        // Saved: 2 below the host, 3 on its right. The configuration of 2
        // still names another side; a client 4 that is not in the saved
        // arrangement goes to the cell of its side.
        let store = GroupStore {
            arrangement: Some(StoredArrangement {
                epoch: 2,
                seq: 5,
                cells: arrangement(&[(1, 0, 0), (2, 0, 1), (3, 1, 0)]),
                info: BTreeMap::new(),
            }),
            ..GroupStore::default()
        };
        let client = |handle: ClientHandle, n: u8, side: Position| KnownClient {
            handle,
            fingerprint: Some(fp(n)),
            peer_fingerprint: None,
            managed: true,
            hostname: None,
            addresses: vec![ip(n)],
            port: 4300 + u16::from(n),
            side,
            active: false,
            connected: false,
            cell: None,
        };
        let clients = vec![client(0, 2, Left), client(1, 3, Right), client(2, 4, Top)];
        let mut a = Harness::with_store(1, host_settings(), store, Vec::new(), clients);
        assert_eq!(a.cell_of(2), Some(Cell::new(0, 1)));
        assert_eq!(a.cell_of(3), Some(Cell::new(1, 0)));
        assert_eq!(a.cell_of(4), Some(Cell::new(0, -1)));
        assert_eq!(a.side_of(2), Some(Bottom), "the side follows the cell");
        // Away: keeps its cell, shown offline.
        let tile = a.tile(3).unwrap();
        assert_eq!(
            (tile.status, tile.cell),
            (DeviceStatus::Offline, Some(Cell::new(1, 0)))
        );
        // Back after a while: same cell, nothing created.
        a.see(advert(3, Role::Member, Some(1)));
        a.remove(3);
        a.advance(OFFLINE_GRACE_MS + 1_000);
        a.see(advert(3, Role::Member, Some(1)));
        assert_eq!(a.cell_of(3), Some(Cell::new(1, 0)));
        assert!(creates(&a.log).is_empty());
        assert!(!ever_waiting_for_approval(&a.log, 3));
    }

    #[test]
    fn side_changed_in_the_settings_drops_on_that_cell() {
        let mut a = Harness::host(1);
        a.see_and_allow(advert(2, Role::Member, Some(1)));
        a.see_and_allow(advert(3, Role::Member, Some(1)));
        // The settings window moved 2 to the left, where 3 is (T12).
        a.client(0).side = Left;
        let clients = a.clients.clone();
        a.run(Input::Clients(clients));
        assert_eq!(a.cell_of(2), Some(Cell::new(-1, 0)));
        assert_eq!(a.cell_of(3), Some(Cell::new(1, 0)));
        assert_eq!((a.side_of(2), a.side_of(3)), (Some(Left), Some(Right)));
        // The same through the request.
        let h3 = a.clients[1].handle;
        a.request(Request::UpdatePosition(h3, Bottom));
        assert_eq!(a.cell_of(3), Some(Cell::new(0, 1)));
        assert_eq!(a.side_of(3), Some(Bottom));
    }

    #[test]
    fn arrange_requests_move_cells_and_report_when_there_is_no_room() {
        let mut a = Harness::host(1);
        a.see_and_allow(advert(2, Role::Member, Some(1)));
        // Only the host and 2 (on its right): up, right, up (contracts
        // 1.3.2).
        let key = fp(2);
        a.request(Request::ArrangeStep {
            key: key.clone(),
            dir: Top,
        });
        assert_eq!(a.cell_of(2), Some(Cell::new(0, -1)));
        a.request(Request::ArrangeStep {
            key: key.clone(),
            dir: Right,
        });
        assert_eq!(a.cell_of(2), Some(Cell::new(1, 0)));
        a.request(Request::ArrangeStep {
            key: key.clone(),
            dir: Top,
        });
        let seq = a.state.seq;
        let actions = a.request(Request::ArrangeStep {
            key: key.clone(),
            dir: Top,
        });
        assert!(
            events(&actions)
                .iter()
                .any(|e| matches!(e, FrontendEvent::ArrangeRejected { key: k } if *k == key))
        );
        assert_eq!(a.state.seq, seq);
        // Dropping: on an empty cell, far away (snaps), on the host itself.
        a.request(Request::ArrangeDrop {
            key: key.clone(),
            cell: Cell::new(0, 1),
            push: None,
        });
        assert_eq!(a.cell_of(2), Some(Cell::new(0, 1)));
        a.request(Request::ArrangeDrop {
            key: key.clone(),
            cell: Cell::new(9, 9),
            push: None,
        });
        assert!(a.state.arrangement.is_valid(&fp(1)));
        assert_eq!(a.cell_of(2), Some(Cell::new(0, 1)), "snapped back");
        a.request(Request::ArrangeDrop {
            key: fp(1),
            cell: Cell::new(0, 1),
            push: None,
        });
        assert_eq!(a.cell_of(1), Some(Cell::ORIGIN));
        assert_eq!(a.cell_of(2), Some(Cell::new(0, -1)));
        // A computer waiting for approval is not on the grid: ignored,
        // but the list is sent again for the frontend's preview.
        a.see(advert(4, Role::Member, Some(1)));
        let seq = a.state.seq;
        let actions = a.request(Request::ArrangeDrop {
            key: fp(4),
            cell: Cell::new(1, 0),
            push: None,
        });
        assert_eq!(a.state.seq, seq);
        assert!(!a.state.arrangement.contains(&fp(4)));
        assert!(!device_lists(&actions).is_empty());
        for request in [
            Request::ArrangeStep {
                key: fp(4),
                dir: Left,
            },
            Request::RemoveDevice { key: fp(4) },
            Request::IdentifyDevice { key: fp(4) },
        ] {
            let actions = a.request(request);
            assert!(connection_changes(&actions).is_empty());
            assert!(controls_to(&actions, 4).is_empty());
        }
        assert_eq!(a.status_of(4), Some(DeviceStatus::WaitingApproval));
    }

    #[test]
    fn arrange_drop_between_two_computers_inserts_and_checks_push() {
        // Contracts 1.3.2: the host, 2 and 3 in a row, 4 under 2.
        let mut a = host_with_members(&[2, 3, 4]);
        for (n, x, y) in [(3, 2, 0), (4, 1, 1)] {
            a.request(Request::ArrangeDrop {
                key: fp(n),
                cell: Cell::new(x, y),
                push: None,
            });
        }
        let cells = |a: &Harness| [1, 2, 3, 4].map(|n| a.cell_of(n).unwrap());
        assert_eq!(
            cells(&a),
            [(0, 0), (1, 0), (2, 0), (1, 1)].map(|(x, y)| Cell::new(x, y))
        );
        // 4 between the host and 2: the host's side makes room.
        let seq = a.state.seq;
        let actions = a.request(Request::ArrangeDrop {
            key: fp(4),
            cell: Cell::ORIGIN,
            push: Some(Left),
        });
        assert_eq!(a.state.seq, seq + 1);
        assert_eq!(
            cells(&a),
            [(0, 0), (2, 0), (3, 0), (1, 0)].map(|(x, y)| Cell::new(x, y))
        );
        let saved = last_store(&actions).unwrap().arrangement.unwrap();
        assert_eq!(saved.cells.get(&fp(4)), Some(Cell::new(1, 0)));
        assert_eq!(saved.seq, a.state.seq);
        // An illegal push (nobody behind 3 against Left) is dropped: a
        // plain swap of 2 and 3.
        let before = a.state.arrangement.clone();
        let seq = a.state.seq;
        a.request(Request::ArrangeDrop {
            key: fp(2),
            cell: Cell::new(3, 0),
            push: Some(Left),
        });
        assert_eq!(a.state.seq, seq + 1);
        assert_eq!(
            a.state.arrangement,
            before.apply_drop(&fp(1), &fp(2), Cell::new(3, 0)).0
        );
        assert_eq!(a.cell_of(2), Some(Cell::new(3, 0)));
        assert_eq!(a.cell_of(3), Some(Cell::new(2, 0)));
        // Pushing onto its own cell: nothing changes.
        let seq = a.state.seq;
        a.request(Request::ArrangeDrop {
            key: fp(2),
            cell: Cell::new(3, 0),
            push: Some(Right),
        });
        assert_eq!(a.state.seq, seq);
    }

    // ----- removing, ignoring, persistence -----------------------------

    #[test]
    fn removal_dismisses_deletes_after_the_ack_and_discover_asks_again() {
        let mut a = host_with_members(&[2, 3]);
        let round = a.state.discover_round;
        let handle = a.clients[0].handle;
        let actions = a.request(Request::RemoveDevice { key: fp(2) });
        let dismiss = controls_to(&actions, 2).pop().expect("told");
        assert_eq!(dismiss.op, GroupOp::Dismiss { round });
        assert!(!a.state.arrangement.contains(&fp(2)));
        assert_eq!(a.cell_of(3), Some(Cell::new(-1, 0)));
        assert!(last_store(&actions).unwrap().dismissed.contains(&fp(2)));
        assert_eq!(a.tile(2), None);
        // The connection carries the resends until the answer.
        assert!(connection_changes(&actions).is_empty());
        let resent = a.advance(GROUP_RESEND_MS);
        assert_eq!(controls_to(&resent, 2), vec![dismiss.clone()]);
        let actions = a.control(2, GroupVia::Dial, dismiss.id, GroupOp::DismissAck);
        assert_eq!(
            connection_changes(&actions),
            vec![Action::DeleteClient { handle }]
        );
        // Saved after the deletion: a restart must not bring it back.
        let deleted = position(&actions, |x| matches!(x, Action::DeleteClient { .. }));
        let saved = position(&actions, |x| *x == Action::SaveConfig);
        assert!(saved.is_some() && deleted < saved, "{actions:?}");
        assert!(controls_to(&a.advance(GROUP_RESEND_MS), 2).is_empty());
        // Back in standby it stays hidden until the next round.
        a.see(advert(2, Role::Standby, None));
        a.advance(10_000);
        assert_eq!(a.tile(2), None);
        // It goes on advertising us as its owner: not listed, not created.
        a.see(advert(2, Role::Member, Some(1)));
        a.advance(10_000);
        assert_eq!(a.tile(2), None);
        assert_eq!(creates(&a.log).len(), 2);
        // Next round: it waits for approval again (no automatic re-add).
        let actions = a.request(Request::Discover);
        assert_eq!(a.state.discover_round, round + 1);
        let stored = last_store(&actions).unwrap();
        assert!(stored.dismissed.is_empty());
        assert_eq!(stored.discover_round, round + 1);
        assert!(actions.iter().any(|act| matches!(
            act,
            Action::UpdateAdvert(AdvertContent { round: Some(r), .. }) if *r == round + 1
        )));
        assert_eq!(a.status_of(2), Some(DeviceStatus::WaitingApproval));
        assert!(creates(&actions).is_empty());
        let actions = a.allow(2);
        assert_eq!(creates(&actions), vec![fp(2)]);
        assert_eq!(a.cell_of(2), Some(Cell::new(1, 0)), "auto placed anew");
    }

    #[test]
    fn removal_without_an_answer_deletes_after_five_seconds_or_at_once() {
        // Connected with group support but silent: resent, then deleted.
        let mut a = host_with_members(&[2]);
        let actions = a.request(Request::RemoveDevice { key: fp(2) });
        assert_eq!(controls_to(&actions, 2).len(), 1);
        let mut sent = 1;
        for _ in 0..(DISMISS_MS / GROUP_RESEND_MS - 1) {
            let actions = a.advance(GROUP_RESEND_MS);
            sent += controls_to(&actions, 2).len();
            assert!(connection_changes(&actions).is_empty());
        }
        let actions = a.advance(GROUP_RESEND_MS);
        assert!(matches!(
            connection_changes(&actions)[..],
            [Action::DeleteClient { .. }]
        ));
        assert_eq!(sent, (DISMISS_MS / GROUP_RESEND_MS) as usize);
        // Not connected: deleted at once, nothing sent.
        let mut a = Harness::host(1);
        a.see_and_allow(advert(2, Role::Member, Some(1)));
        let actions = a.request(Request::RemoveDevice { key: fp(2) });
        assert!(controls_to(&actions, 2).is_empty());
        assert!(matches!(
            connection_changes(&actions)[..],
            [Action::DeleteClient { .. }]
        ));
        assert!(a.state.dismissed.contains(&fp(2)));
    }

    #[test]
    fn removal_of_the_host_or_a_manual_connection_is_ignored() {
        let manual = KnownClient {
            handle: 7,
            fingerprint: None,
            peer_fingerprint: None,
            managed: false,
            hostname: Some("sample-manual".into()),
            addresses: vec![ip(50)],
            port: 4252,
            side: Right,
            active: true,
            connected: false,
            cell: None,
        };
        let mut a = Harness::with(1, host_settings(), Vec::new(), vec![manual]);
        assert_eq!(a.state.arrangement.get("legacy:7"), Some(Cell::new(1, 0)));
        for key in [fp(1), "legacy:7".to_string(), fp(9)] {
            let actions = a.request(Request::RemoveDevice { key });
            assert!(connection_changes(&actions).is_empty());
        }
        assert!(a.state.arrangement.contains("legacy:7"));
        assert!(a.state.dismissed.is_empty());
    }

    #[test]
    fn ignore_is_saved_sends_nothing_and_survives_a_restart() {
        let mut a = Harness::host(1);
        a.see(advert(2, Role::Member, Some(1)));
        let actions = a.ignore(2);
        let stored = last_store(&actions).expect("saved");
        assert_eq!(stored.dismissed, BTreeSet::from([fp(2)]));
        assert!(actions.contains(&Action::SaveConfig));
        assert!(controls_to(&actions, 2).is_empty());
        assert!(connection_changes(&actions).is_empty());
        // Restarted with what was saved: still not asked about.
        let mut b = Harness::with_store(1, host_settings(), stored.clone(), Vec::new(), Vec::new());
        b.see(advert(2, Role::Member, Some(1)));
        b.advance(10_000);
        assert_eq!(b.tile(2), None);
        assert!(b.log.iter().any(|act| matches!(
            act,
            Action::UpdateAdvert(AdvertContent { round: Some(r), .. }) if *r == stored.discover_round
        )));
        // ...until the next round.
        b.request(Request::Discover);
        assert_eq!(b.status_of(2), Some(DeviceStatus::WaitingApproval));
        assert_eq!(b.state.discover_round, stored.discover_round + 1);
    }

    #[test]
    fn managed_client_deleted_in_the_settings_is_saved_as_dismissed() {
        let mut a = Harness::host(1);
        a.see_and_allow(advert(2, Role::Member, Some(1)));
        a.clients.clear();
        let actions = a.run(Input::Clients(Vec::new()));
        assert!(last_store(&actions).unwrap().dismissed.contains(&fp(2)));
        assert!(!a.state.arrangement.contains(&fp(2)));
    }

    #[test]
    fn member_removed_by_its_host_goes_home_until_the_next_round() {
        let mut b = joined_member();
        b.see(host_advert(1, 3));
        b.run(Input::IncomingConnected { fingerprint: fp(1) });
        let actions = b.control(1, GroupVia::Listen, 5, GroupOp::Dismiss { round: 3 });
        let ack = position(&actions, |a| matches!(a, Action::SendGroup { .. })).unwrap();
        let close = position(&actions, |a| {
            *a == Action::CloseIncoming { fingerprint: fp(1) }
        })
        .expect("session closed");
        assert!(ack < close, "acknowledged before the session goes");
        assert!(actions.contains(&Action::Unauthorize { fingerprint: fp(1) }));
        assert_eq!(controls_to(&actions, 1)[0].op, GroupOp::DismissAck);
        assert_eq!(b.state.role(), Role::Standby);
        assert_eq!(b.state.settings().owner, None);
        let stored = last_store(&actions).unwrap();
        assert_eq!(stored.declined_rounds, BTreeMap::from([(fp(1), 3)]));
        // Repeated (the session is gone, it is no longer the owner): nothing.
        let again = b.control(1, GroupVia::Listen, 5, GroupOp::Dismiss { round: 3 });
        assert!(again.is_empty());
        // Same round: no join, no question (S10).
        b.see(host_advert(1, 3));
        b.advance(60_000);
        assert_eq!(authorizes(&b.log), vec![fp(1)], "only the first join");
        assert_eq!(prompt_of(&b), JoinPrompt::None);
        // The host started a round: a candidate again.
        b.see(host_advert(1, 4));
        b.advance(OBSERVATION_MS);
        assert_eq!(authorizes(&b.log), vec![fp(1), fp(1)]);
        assert!(b.state.declined_rounds.is_empty());
    }

    #[test]
    fn group_frames_from_anyone_but_the_owner_or_a_member_are_dropped() {
        // Member side (S06): only the owner, only over its own session.
        let mut b = joined_member();
        for (from, via) in [(9, GroupVia::Listen), (1, GroupVia::Dial)] {
            let actions = b.control(from, via, 1, GroupOp::Dismiss { round: 1 });
            assert!(actions.is_empty(), "{actions:?}");
        }
        assert_eq!(b.state.role(), Role::Member);
        // Host side (S07): only computers of the arrangement.
        let mut a = host_with_members(&[2]);
        a.see(advert(4, Role::Member, Some(1)));
        for from in [4, 9] {
            let actions = a.control(from, GroupVia::Dial, 1, GroupOp::TakeoverRequest);
            assert!(controls_to(&actions, from).is_empty());
        }
        let layout = layouts_to(&a.log, 2).pop().unwrap();
        let actions = a.run(Input::GroupFrame {
            from: fp(2),
            via: GroupVia::Dial,
            msg: ProtoEvent::GroupLayout(layout),
        });
        assert!(actions.is_empty(), "{actions:?}");
    }

    // ----- pushing the arrangement --------------------------------------

    #[test]
    fn arrangement_is_pushed_until_the_matching_ack() {
        let mut a = Harness::host(1);
        a.see_and_allow(advert(2, Role::Member, Some(1)));
        a.connect_client(2, true);
        let actions = a.caps(2, true);
        let parts = layouts_to(&actions, 2);
        assert_eq!(parts.len(), 1);
        let part = &parts[0];
        assert_eq!((part.epoch, part.seq), (0, a.state.seq));
        assert_eq!((part.part, part.parts), (0, 1));
        assert_eq!(part.host_fp, fingerprint_bytes(&fp(1)).unwrap());
        let entries: Vec<(String, i16, i16, &str)> = part
            .entries
            .iter()
            .map(|e| (fingerprint_text(&e.fp), e.x, e.y, e.name.as_str()))
            .collect();
        assert_eq!(
            entries,
            vec![(fp(1), 0, 0, "sample-1"), (fp(2), 1, 0, "sample-2")]
        );
        assert!(layouts_to(&a.advance(GROUP_RESEND_MS - 1), 2).is_empty());
        assert_eq!(layouts_to(&a.advance(1), 2).len(), 1);
        // An acknowledgement of another version does not stop it.
        let seq = a.state.seq;
        a.control(
            2,
            GroupVia::Dial,
            0,
            GroupOp::LayoutAck {
                epoch: 0,
                seq: seq - 1,
            },
        );
        assert_eq!(layouts_to(&a.advance(GROUP_RESEND_MS), 2).len(), 1);
        a.control(2, GroupVia::Dial, 0, GroupOp::LayoutAck { epoch: 0, seq });
        assert!(layouts_to(&a.advance(5_000), 2).is_empty());
        // A change is pushed at once; nothing to a member not connected.
        let actions = a.see_and_allow(advert(3, Role::Member, Some(1)));
        let parts = layouts_to(&actions, 2);
        assert_eq!(parts.last().unwrap().seq, a.state.seq);
        assert!(layouts_to(&a.log, 3).is_empty());
        // Reconnecting starts over.
        a.control(
            2,
            GroupVia::Dial,
            0,
            GroupOp::LayoutAck {
                epoch: 0,
                seq: a.state.seq,
            },
        );
        assert_eq!(layouts_to(&a.caps(2, true), 2).len(), 1);
        // Old versions get nothing.
        a.connect_client(3, true);
        assert!(layouts_to(&a.caps(3, false), 3).is_empty());
    }

    #[test]
    fn member_keeps_newer_arrangements_and_acknowledges() {
        let mut a = host_with_members(&[2]);
        let mut b = member_of(&mut a, 2);
        let stored = last_store(&b.log).expect("saved").arrangement.unwrap();
        assert_eq!(stored.cells, arrangement(&[(1, 0, 0), (2, 1, 0)]));
        assert_eq!(stored.info[&fp(1)].name, "sample-1");
        let version = (stored.epoch, stored.seq);
        let entry = |n: u8, x: i16, y: i16| GroupLayoutEntry {
            fp: fingerprint_bytes(&fp(n)).unwrap(),
            x,
            y,
            os: GroupOs::Linux,
            name: format!("sample-{n}"),
        };
        let part = |seq: u32, from: u8, entries: Vec<GroupLayoutEntry>| GroupLayoutPart {
            epoch: version.0,
            seq,
            part: 0,
            parts: 1,
            host_fp: fingerprint_bytes(&fp(from)).unwrap(),
            entries,
        };
        let deliver = |b: &mut Harness, from: u8, p: GroupLayoutPart| {
            b.run(Input::GroupFrame {
                from: fp(from),
                via: GroupVia::Listen,
                msg: ProtoEvent::GroupLayout(p),
            })
        };
        // Same version: acknowledged again, unchanged.
        let actions = deliver(
            &mut b,
            1,
            part(version.1, 1, vec![entry(1, 0, 0), entry(2, 0, 1)]),
        );
        assert_eq!(
            controls_to(&actions, 1),
            vec![GroupControl {
                id: 0,
                op: GroupOp::LayoutAck {
                    epoch: version.0,
                    seq: version.1
                }
            }]
        );
        assert_eq!(b.state.arrangement.get(&fp(2)), Some(Cell::new(1, 0)));
        // Older: neither taken nor acknowledged.
        let actions = deliver(
            &mut b,
            1,
            part(version.1 - 1, 1, vec![entry(1, 0, 0), entry(2, 0, 1)]),
        );
        assert!(actions.is_empty());
        // Broken ones: host not at the origin, split, duplicate, another
        // host's fingerprint, another sender.
        for (from, p) in [
            (
                1,
                part(version.1 + 1, 1, vec![entry(1, 1, 0), entry(2, 0, 0)]),
            ),
            (
                1,
                part(version.1 + 1, 1, vec![entry(1, 0, 0), entry(2, 2, 0)]),
            ),
            (
                1,
                part(version.1 + 1, 1, vec![entry(1, 0, 0), entry(1, 1, 0)]),
            ),
            (
                1,
                part(version.1 + 1, 9, vec![entry(9, 0, 0), entry(2, 1, 0)]),
            ),
            (
                9,
                part(version.1 + 1, 9, vec![entry(9, 0, 0), entry(2, 1, 0)]),
            ),
        ] {
            let actions = deliver(&mut b, from, p);
            assert!(actions.is_empty(), "{actions:?}");
        }
        // Newer: taken, saved, acknowledged.
        let actions = deliver(
            &mut b,
            1,
            part(version.1 + 1, 1, vec![entry(1, 0, 0), entry(2, 0, 1)]),
        );
        assert_eq!(b.state.arrangement.get(&fp(2)), Some(Cell::new(0, 1)));
        assert_eq!(
            last_store(&actions).unwrap().arrangement.unwrap().seq,
            version.1 + 1
        );
        assert_eq!(controls_to(&actions, 1).len(), 1);
    }

    // ----- identify ------------------------------------------------------

    #[test]
    fn identify_reaches_the_members_screen() {
        let mut a = host_with_members(&[2]);
        let actions = a.request(Request::IdentifyDevice { key: fp(2) });
        let sent = controls_to(&actions, 2);
        assert_eq!(sent.len(), 1);
        assert_eq!(
            sent[0].op,
            GroupOp::Identify {
                secs: IDENTIFY_SECS
            }
        );
        assert!(a.tile(2).unwrap().group);
        let mut b = member_of(&mut a, 2);
        let actions = b.control(1, GroupVia::Listen, sent[0].id, sent[0].op.clone());
        assert_eq!(
            actions,
            vec![Action::ShowIdentify {
                name: "sample-2".into(),
                secs: IDENTIFY_SECS
            }]
        );
        // From another computer: nothing.
        assert!(
            b.control(9, GroupVia::Listen, 3, GroupOp::Identify { secs: 4 })
                .is_empty()
        );
    }

    #[test]
    fn old_versions_get_no_identify_and_cannot_take_over() {
        // Host side: the member's Hello has no group support.
        let mut a = Harness::host(1);
        a.see_and_allow(advert(2, Role::Member, Some(1)));
        a.connect_client(2, true);
        a.caps(2, false);
        assert!(!a.tile(2).unwrap().group);
        assert!(controls_to(&a.request(Request::IdentifyDevice { key: fp(2) }), 2).is_empty());
        // Offline (no session): not either.
        a.see_and_allow(advert(3, Role::Member, Some(1)));
        a.caps(3, true);
        assert!(controls_to(&a.request(Request::IdentifyDevice { key: fp(3) }), 3).is_empty());
        // Member side: the host is too old to hand over.
        let mut b = joined_member();
        b.run(Input::IncomingConnected { fingerprint: fp(1) });
        b.caps(1, false);
        assert_eq!(
            b.state.takeover_status(),
            TakeOverStatus::Unavailable(TakeOverBlock::HostTooOld)
        );
        assert!(controls_to(&b.request(Request::TakeOverHost), 1).is_empty());
    }

    // ----- hand-over -------------------------------------------------------

    #[test]
    fn take_over_status_follows_the_host_and_the_answers() {
        let mut b = joined_member();
        let status = |b: &Harness| b.state.takeover_status();
        assert_eq!(
            status(&b),
            TakeOverStatus::Unavailable(TakeOverBlock::HostOffline)
        );
        b.run(Input::IncomingConnected { fingerprint: fp(1) });
        b.caps(1, true);
        assert_eq!(status(&b), TakeOverStatus::Available);
        // No answer within three seconds.
        let actions = b.request(Request::TakeOverHost);
        assert!(events(&actions).contains_take_over(TakeOverStatus::InProgress));
        assert_eq!(
            controls_to(&b.advance(GROUP_RESEND_MS), 1).len(),
            1,
            "resent"
        );
        b.advance(TAKEOVER_REQUEST_MS - GROUP_RESEND_MS - 1);
        assert_eq!(status(&b), TakeOverStatus::InProgress);
        let actions = b.advance(1);
        assert!(
            events(&actions).contains_take_over(TakeOverStatus::Failed(TakeOverFailure::NoAnswer))
        );
        assert!(
            controls_to(&b.advance(GROUP_RESEND_MS), 1).is_empty(),
            "no more resends"
        );
        // Declined because busy, then for another reason.
        let request = controls_to(&b.request(Request::TakeOverHost), 1)
            .pop()
            .unwrap();
        b.control(
            1,
            GroupVia::Listen,
            request.id,
            GroupOp::TakeoverDeny {
                reason: TakeoverDenyReason::Busy,
            },
        );
        assert_eq!(status(&b), TakeOverStatus::Unavailable(TakeOverBlock::Busy));
        b.advance(TAKEOVER_BUSY_MS);
        assert_eq!(status(&b), TakeOverStatus::Available);
        let request = controls_to(&b.request(Request::TakeOverHost), 1)
            .pop()
            .unwrap();
        b.control(
            1,
            GroupVia::Listen,
            request.id,
            GroupOp::TakeoverDeny {
                reason: TakeoverDenyReason::NotMember,
            },
        );
        assert_eq!(status(&b), TakeOverStatus::Failed(TakeOverFailure::Denied));
        // The host goes away: not possible (S11).
        b.run(Input::IncomingDisconnected { fingerprint: fp(1) });
        assert_eq!(
            status(&b),
            TakeOverStatus::Unavailable(TakeOverBlock::HostOffline)
        );
        // Sync carries V09 on a member only.
        assert!(events(&b.state.sync()).contains_take_over(status(&b)));
        let mut a = Harness::host(1);
        assert!(
            !events(&a.state.sync())
                .iter()
                .any(|e| matches!(e, FrontendEvent::TakeOver(_)))
        );
    }

    trait TakeOverEvents {
        fn contains_take_over(&self, status: TakeOverStatus) -> bool;
    }

    impl TakeOverEvents for Vec<FrontendEvent> {
        fn contains_take_over(&self, status: TakeOverStatus) -> bool {
            self.iter()
                .any(|e| matches!(e, FrontendEvent::TakeOver(s) if *s == status))
        }
    }

    #[test]
    fn host_declines_a_take_over_it_cannot_grant() {
        let mut a = host_with_members(&[2, 3]);
        // Not connected any more.
        a.connect_client(3, false);
        let actions = a.control(3, GroupVia::Dial, 7, GroupOp::TakeoverRequest);
        assert_eq!(
            controls_to(&actions, 3)[0].op,
            GroupOp::TakeoverDeny {
                reason: TakeoverDenyReason::NotMember
            }
        );
        // Busy with another hand-over.
        a.connect_client(3, true);
        a.control(2, GroupVia::Dial, 8, GroupOp::TakeoverRequest);
        let actions = a.control(3, GroupVia::Dial, 9, GroupOp::TakeoverRequest);
        assert_eq!(
            controls_to(&actions, 3)[0].op,
            GroupOp::TakeoverDeny {
                reason: TakeoverDenyReason::Busy
            }
        );
    }

    #[test]
    fn hand_over_from_a_to_b_with_c_following() {
        let (mut a, mut b, mut c) = group_of_three();
        // Step 1–2 on A: saved before answering, epoch + 1.
        let (grant, granted) = grant(&mut a, &mut b);
        let saved = position(
            &granted,
            |x| matches!(x, Action::StoreArrangement(s) if s.handover_to == Some(fp(2))),
        )
        .expect("hand-over saved");
        let sent = position(&granted, |x| matches!(x, Action::SendGroup { .. })).unwrap();
        assert!(saved < sent);
        assert_eq!(grant.op, GroupOp::TakeoverGrant { epoch: 1 });
        assert_eq!(b.state.takeover_status(), TakeOverStatus::InProgress);

        // Step 1 on B: saved, acknowledged, then advertised as host.
        let before = b.log.len();
        let took = b.control(1, GroupVia::Listen, grant.id, grant.op.clone());
        let store = position(&took, |x| {
            matches!(x, Action::StoreArrangement(s)
                if s.handover_approved == BTreeSet::from([fp(1), fp(3)]))
        })
        .expect("members saved as allowed");
        let settings = position(
            &took,
            |x| matches!(x, Action::StoreSettings(s) if s.role == Role::Host),
        )
        .expect("role saved");
        let ack = position(&took, |x| matches!(x, Action::SendGroup { .. })).unwrap();
        let advertised = position(
            &took,
            |x| matches!(x, Action::UpdateAdvert(c) if c.role == Role::Host),
        )
        .expect("advertised as host");
        assert!(store < ack && settings < ack && ack < advertised);
        assert_eq!(controls_to(&took, 1)[0].op, GroupOp::TakeoverGrantAck);
        assert_eq!(b.state.role(), Role::Host);
        assert_eq!(
            b.state.arrangement,
            arrangement(&[(2, 0, 0), (1, -1, 0), (3, -2, 0)])
        );
        assert_eq!((b.state.epoch, b.state.seq), (1, 0));
        // A repeated grant is acknowledged again.
        let again = b.control(1, GroupVia::Listen, grant.id, grant.op.clone());
        assert_eq!(controls_to(&again, 1)[0].op, GroupOp::TakeoverGrantAck);

        // Step 3 on A: the acknowledgement makes it tell C; it stays the
        // host with its connections meanwhile.
        let ack = controls_to(&took, 1).pop().unwrap();
        let told = a.control(2, GroupVia::Dial, ack.id, ack.op);
        a.see(advert(2, Role::Host, None));
        let transfer = controls_to(&told, 3).pop().expect("C told");
        assert_eq!(
            transfer.op,
            GroupOp::OwnerTransfer {
                new_fp: fingerprint_bytes(&fp(2)).unwrap(),
                name: "sample-2".into()
            }
        );
        assert!(controls_to(&told, 2).is_empty());
        assert_eq!(a.state.role(), Role::Host);
        assert!(a.clients.iter().all(|c| c.active));

        // Step 6 on C: acknowledged, then switched.
        let followed = c.control(1, GroupVia::Listen, transfer.id, transfer.op.clone());
        let acked = position(&followed, |x| matches!(x, Action::SendGroup { .. })).unwrap();
        let closed = position(&followed, |x| {
            *x == Action::CloseIncoming { fingerprint: fp(1) }
        })
        .unwrap();
        assert!(acked < closed);
        assert_eq!(authorizes(&followed), vec![fp(2)]);
        assert_eq!(c.state.settings().owner, Some(fp(2)));

        // Step 4 on A: everyone answered, a member of B now.
        let c_ack = controls_to(&followed, 1).pop().unwrap();
        let done = a.control(3, GroupVia::Dial, c_ack.id, c_ack.op);
        assert_eq!(authorizes(&done), vec![fp(2)]);
        assert_eq!(a.state.role(), Role::Member);
        assert_eq!(a.state.settings().owner, Some(fp(2)));
        assert!(a.clients.iter().all(|c| !c.active));
        assert_eq!(last_store(&done).unwrap().handover_to, None);
        assert_eq!(a.state.arrangement.get(&fp(2)), Some(Cell::ORIGIN));

        // Step 5 on B: only A's authorization goes, once A is a member.
        b.see(advert(3, Role::Member, Some(2)));
        assert!(!cuts_sessions(&b.log[before..]));
        b.run(Input::IncomingDisconnected { fingerprint: fp(1) });
        let fin = b.see(advert(1, Role::Member, Some(2)));
        let cut: Vec<&Action> = fin
            .iter()
            .filter(|x| matches!(x, Action::Unauthorize { .. } | Action::CloseIncoming { .. }))
            .collect();
        assert_eq!(cut, vec![&Action::Unauthorize { fingerprint: fp(1) }]);

        // Step 7 on B: both connected in their cells, without asking.
        let created: Vec<(String, Cell)> = b
            .log
            .iter()
            .filter_map(|x| match x {
                Action::CreateClient {
                    fingerprint, cell, ..
                } => Some((fingerprint.clone(), *cell)),
                _ => None,
            })
            .collect();
        assert_eq!(
            created,
            vec![(fp(3), Cell::new(-2, 0)), (fp(1), Cell::new(-1, 0))]
        );
        assert!(!ever_waiting_for_approval(&b.log, 1));
        assert!(!ever_waiting_for_approval(&b.log, 3));
        // Their connections are the record from now on.
        assert!(b.state.handover_approved.is_empty());
        assert!(last_store(&b.log).unwrap().handover_approved.is_empty());
        // Anyone new still waits for approval.
        b.see(advert(4, Role::Member, Some(2)));
        assert_eq!(b.status_of(4), Some(DeviceStatus::WaitingApproval));
    }

    #[test]
    fn new_host_cuts_no_session_before_the_old_host_is_a_member() {
        let (mut a, mut b, _) = group_of_three();
        let (grant, _) = grant(&mut a, &mut b);
        let before = b.log.len();
        b.control(1, GroupVia::Listen, grant.id, grant.op);
        // A still advertises the host role, comes and goes, connects.
        b.see(advert(1, Role::Host, None));
        b.run(Input::IncomingConnected { fingerprint: fp(1) });
        b.remove(1);
        b.advance(60_000);
        b.see(advert(1, Role::Host, None));
        b.advance(60_000);
        assert!(!cuts_sessions(&b.log[before..]), "{:?}", &b.log[before..]);
        assert!(b.is_authorized(1));
        // A member of somebody else is no reason either.
        b.see(advert(1, Role::Member, Some(9)));
        assert!(!cuts_sessions(&b.log[before..]));
        for _ in 0..2 {
            b.run(Input::IncomingDisconnected { fingerprint: fp(1) });
        }
        let fin = b.see(advert(1, Role::Member, Some(2)));
        assert!(fin.contains(&Action::Unauthorize { fingerprint: fp(1) }));
        assert!(
            !fin.iter()
                .any(|x| matches!(x, Action::CloseIncoming { .. }))
        );
        assert!(!b.is_authorized(1));
    }

    #[test]
    fn member_acknowledges_owner_transfer_before_closing_the_old_session() {
        let (_, _, mut c) = group_of_three();
        let op = GroupOp::OwnerTransfer {
            new_fp: fingerprint_bytes(&fp(2)).unwrap(),
            name: "sample-2".into(),
        };
        let actions = c.control(1, GroupVia::Listen, 42, op.clone());
        let acked = position(&actions, |x| {
            matches!(
                x,
                Action::SendGroup {
                    msg: ProtoEvent::GroupControl(GroupControl {
                        id: 42,
                        op: GroupOp::OwnerTransferAck
                    }),
                    ..
                }
            )
        })
        .unwrap();
        let closed = position(&actions, |x| {
            *x == Action::CloseIncoming { fingerprint: fp(1) }
        })
        .unwrap();
        let unauth = position(&actions, |x| {
            *x == Action::Unauthorize { fingerprint: fp(1) }
        })
        .unwrap();
        assert!(acked < closed && acked < unauth);
        // Repeated (the old host is no longer the owner): carried out once.
        let again = c.control(1, GroupVia::Listen, 42, op);
        assert!(authorizes(&again).is_empty());
        assert_eq!(authorizes(&c.log), vec![fp(1), fp(2)]);
    }

    #[test]
    fn owner_transfer_is_not_followed_without_its_conditions() {
        let op = |n: u8| GroupOp::OwnerTransfer {
            new_fp: fingerprint_bytes(&fp(n)).unwrap(),
            name: format!("sample-{n}"),
        };
        // To a computer outside the saved arrangement.
        let (_, _, mut c) = group_of_three();
        let actions = c.control(1, GroupVia::Listen, 1, op(9));
        assert_eq!(controls_to(&actions, 1)[0].op, GroupOp::OwnerTransferAck);
        assert!(authorizes(&actions).is_empty());
        assert_eq!(c.state.settings().owner, Some(fp(1)));
        // From another computer: not even acknowledged.
        let actions = c.control(2, GroupVia::Listen, 2, op(2));
        assert!(actions.is_empty());
        // Disconnected by the user: no owner, nothing applies.
        c.request(Request::DisconnectFromHost);
        let actions = c.control(1, GroupVia::Listen, 3, op(2));
        assert!(authorizes(&actions).is_empty());
    }

    #[test]
    fn following_asks_when_confirmation_is_on() {
        let (_, _, mut c) = group_of_three();
        c.request(Request::SetRequireJoinConfirm(true));
        let actions = c.control(
            1,
            GroupVia::Listen,
            1,
            GroupOp::OwnerTransfer {
                new_fp: fingerprint_bytes(&fp(2)).unwrap(),
                name: "sample-2".into(),
            },
        );
        assert_eq!(controls_to(&actions, 1)[0].op, GroupOp::OwnerTransferAck);
        assert!(authorizes(&actions).is_empty());
        assert_eq!(
            prompt_of(&c),
            JoinPrompt::Confirm {
                fingerprint: fp(2),
                handed_over: true
            }
        );
        c.see(advert(2, Role::Host, None));
        c.advance(10_000);
        assert_eq!(
            prompt_of(&c),
            JoinPrompt::Confirm {
                fingerprint: fp(2),
                handed_over: true
            }
        );
        c.see(advert(1, Role::Member, Some(2)));
        let actions = c.request(Request::JoinHost(fp(2)));
        assert_eq!(authorizes(&actions), vec![fp(2)]);
        assert_eq!(prompt_of(&c), JoinPrompt::None);
    }

    #[test]
    fn agreeing_to_follow_counts_before_the_new_host_advertises_itself() {
        let (_, _, mut c) = group_of_three();
        c.request(Request::SetRequireJoinConfirm(true));
        c.see(advert(2, Role::Member, Some(1)));
        let op = GroupOp::OwnerTransfer {
            new_fp: fingerprint_bytes(&fp(2)).unwrap(),
            name: "sample-2".into(),
        };
        c.control(1, GroupVia::Listen, 1, op);
        // Any other computer still has to be a visible host.
        assert!(authorizes(&c.request(Request::JoinHost(fp(3)))).is_empty());
        let actions = c.request(Request::JoinHost(fp(2)));
        assert_eq!(authorizes(&actions), vec![fp(2)]);
        // The old adverts still on the way do not undo it.
        c.see(advert(1, Role::Host, None));
        c.advance(1_000);
        assert_eq!(c.state.settings().owner, Some(fp(2)));
        assert_eq!(c.state.settings().role, Role::Member);
        assert_eq!(prompt_of(&c), JoinPrompt::None);
    }

    /// Member 4 of host 1 that missed the hand-over to 2.
    fn away_during_handover(confirm: bool, members: &[(u8, i32, i32)]) -> Harness {
        let store = GroupStore {
            arrangement: Some(StoredArrangement {
                epoch: 0,
                seq: 3,
                cells: arrangement(members),
                info: BTreeMap::new(),
            }),
            ..GroupStore::default()
        };
        let settings = GroupSettings {
            role: Role::Member,
            owner: Some(fp(1)),
            owner_name: Some("sample-1".into()),
            require_join_confirm: confirm,
            suspended: false,
        };
        let authorized = vec![AuthorizedEntry {
            fingerprint: fp(1),
            name: "sample-1".into(),
        }];
        Harness::with_store(4, settings, store, authorized, Vec::new())
    }

    #[test]
    fn member_back_after_the_handover_follows_the_new_host() {
        let members = [(1, 0, 0), (2, 1, 0), (4, -1, 0)];
        let mut d = away_during_handover(false, &members);
        // It saw several hosts this run: following does not care (S09).
        d.see(advert(8, Role::Host, None));
        d.see(advert(9, Role::Host, None));
        d.remove(8);
        d.remove(9);
        d.see(advert(1, Role::Member, Some(2)));
        d.see(advert(2, Role::Host, None));
        let actions = d.advance(FOLLOW_SETTLE_MS);
        assert_eq!(authorizes(&actions), vec![fp(2)]);
        assert!(actions.contains(&Action::Unauthorize { fingerprint: fp(1) }));
        assert_eq!(d.state.settings().owner, Some(fp(2)));
        assert_eq!(d.state.role(), Role::Member);
        // With confirmation on: asked instead.
        let mut d = away_during_handover(true, &members);
        d.see(advert(1, Role::Member, Some(2)));
        d.see(advert(2, Role::Host, None));
        d.advance(FOLLOW_SETTLE_MS);
        assert!(authorizes(&d.log).is_empty());
        assert_eq!(
            prompt_of(&d),
            JoinPrompt::Confirm {
                fingerprint: fp(2),
                handed_over: true
            }
        );
        // The new host is not in its arrangement: the 002 rules (asked
        // about only after the observation window).
        let mut d = away_during_handover(false, &[(1, 0, 0), (4, -1, 0)]);
        d.see(advert(1, Role::Member, Some(2)));
        d.see(advert(2, Role::Host, None));
        assert!(authorizes(&d.log).is_empty());
        d.advance(OBSERVATION_MS);
        assert!(authorizes(&d.log).is_empty());
        assert_eq!(
            prompt_of(&d),
            JoinPrompt::Confirm {
                fingerprint: fp(2),
                handed_over: false
            }
        );
    }

    #[test]
    fn old_host_counts_the_new_host_advertising_as_its_acknowledgement() {
        let (mut a, mut b, _) = group_of_three();
        let (_, _) = grant(&mut a, &mut b);
        // Every acknowledgement lost; B is seen advertising as host.
        a.see(advert(2, Role::Host, None));
        let actions = a.advance(ADVERT_SETTLE_MS);
        assert_eq!(controls_to(&actions, 3).len(), 1, "C told");
        assert!(
            controls_to(&a.advance(GROUP_RESEND_MS), 2).is_empty(),
            "grant no longer resent"
        );
        // C never answers: a member of B after five seconds.
        a.advance(OWNER_TRANSFER_MS - GROUP_RESEND_MS - 1);
        assert_eq!(a.state.role(), Role::Host);
        let actions = a.advance(1);
        assert_eq!(authorizes(&actions), vec![fp(2)]);
        assert_eq!(a.state.role(), Role::Member);
    }

    #[test]
    fn old_host_withdraws_an_unconfirmed_grant_after_five_seconds() {
        let (mut a, mut b, _) = group_of_three();
        let (grant, _) = grant(&mut a, &mut b);
        let mut resent = 0;
        for _ in 0..(HANDOVER_CONFIRM_MS / GROUP_RESEND_MS - 1) {
            let actions = a.advance(GROUP_RESEND_MS);
            resent += controls_to(&actions, 2)
                .iter()
                .filter(|c| c.op == grant.op)
                .count();
            assert_eq!(a.state.handover_to, Some(fp(2)));
        }
        assert!(resent >= 8);
        a.advance(GROUP_RESEND_MS);
        // Remembered: B may have taken over without being heard of.
        assert_eq!(a.state.handover_to, Some(fp(2)));
        assert_eq!(a.state.role(), Role::Host);
        assert!(authorizes(&a.log).is_empty());
        // Back to pushing the arrangement, in the new epoch.
        let parts = layouts_to(&a.advance(GROUP_RESEND_MS), 3);
        assert_eq!(parts.last().map(|p| (p.epoch, p.seq)), Some((1, 0)));
    }

    #[test]
    fn old_host_restarted_mid_handover_asks_the_new_host_whenever_it_shows_up() {
        let (mut a, mut b, _) = group_of_three();
        grant(&mut a, &mut b);
        let mut a = restarted(&a, 1);
        a.advance(3_600_000);
        assert_eq!(a.state.role(), Role::Host);
        a.see(advert(2, Role::Host, None));
        a.advance(ADVERT_SETTLE_MS);
        assert_eq!(a.state.role(), Role::Host, "an advertisement is no proof");
        a.connect_client(2, true);
        a.caps(2, true);
        let probe = probe_to(&a.log, 2).expect("asked");
        let actions = a.control(2, GroupVia::Dial, probe.id, GroupOp::TakeoverGrantAck);
        assert_eq!(authorizes(&actions), vec![fp(2)]);
        assert_eq!(a.state.role(), Role::Member);
        assert_eq!(last_store(&actions).unwrap().handover_to, None);
    }

    #[test]
    fn new_host_restarted_still_connects_inherited_members_without_asking() {
        let store = GroupStore {
            arrangement: Some(StoredArrangement {
                epoch: 1,
                seq: 0,
                cells: arrangement(&[(2, 0, 0), (1, -1, 0), (3, 1, 0)]),
                info: BTreeMap::new(),
            }),
            handover_approved: BTreeSet::from([fp(1), fp(3)]),
            ..GroupStore::default()
        };
        let mut b = Harness::with_store(2, host_settings(), store, Vec::new(), Vec::new());
        // Away members keep their cells meanwhile.
        assert_eq!(b.tile(3).unwrap().cell, Some(Cell::new(1, 0)));
        let actions = b.see(advert(3, Role::Member, Some(2)));
        assert!(actions.iter().any(|x| matches!(
            x,
            Action::CreateClient { fingerprint, cell, .. }
                if *fingerprint == fp(3) && *cell == Cell::new(1, 0)
        )));
        assert!(!ever_waiting_for_approval(&b.log, 3));
        assert_eq!(b.state.handover_approved, BTreeSet::from([fp(1)]));
        assert_eq!(
            last_store(&actions).unwrap().handover_approved,
            BTreeSet::from([fp(1)])
        );
        // Removing one also drops it from the list.
        b.request(Request::RemoveDevice { key: fp(1) });
        assert!(b.state.handover_approved.is_empty());
        b.see(advert(1, Role::Member, Some(2)));
        assert_eq!(b.tile(1), None);
        assert_eq!(creates(&b.log), vec![fp(3)]);
    }

    #[test]
    fn wallpaper_shows_in_the_identity_and_on_the_tiles() {
        let mut b = Harness::standby(2);
        let thumb = Thumb::new([7; 120]);
        let actions = b.run(Input::Wallpaper(Some(thumb.clone())));
        assert!(events(&actions).iter().any(|e| matches!(
            e,
            FrontendEvent::LocalIdentity(id) if id.wallpaper.as_ref() == Some(&thumb)
        )));
        // A new name or address does not drop it.
        let renamed = LocalIdentity {
            name: "sample-renamed".into(),
            ..identity(2)
        };
        let actions = b.run(Input::LocalIdentity(renamed));
        assert!(events(&actions).iter().any(|e| matches!(
            e,
            FrontendEvent::LocalIdentity(id)
                if id.name == "sample-renamed" && id.wallpaper.as_ref() == Some(&thumb)
        )));
        // The host shows the members' wallpaper.
        let mut a = Harness::host(1);
        a.see(Advert {
            wallpaper: Some(thumb.clone()),
            ..advert(3, Role::Member, Some(1))
        });
        assert_eq!(a.tile(3).unwrap().wallpaper, Some(thumb));
    }

    #[test]
    fn reachable_is_false_only_around_an_offline_computer() {
        // Host 1; 2 at (1,0); 3 at (1,1) below 2. With 2 offline, 3 can only
        // be reached around a corner.
        let store = GroupStore {
            arrangement: Some(StoredArrangement {
                epoch: 0,
                seq: 1,
                cells: arrangement(&[(1, 0, 0), (2, 1, 0), (3, 1, 1)]),
                info: BTreeMap::new(),
            }),
            ..GroupStore::default()
        };
        let client = |handle: ClientHandle, n: u8, side: Position| KnownClient {
            handle,
            fingerprint: Some(fp(n)),
            peer_fingerprint: None,
            managed: true,
            hostname: None,
            addresses: vec![ip(n)],
            port: 4300 + u16::from(n),
            side,
            active: true,
            connected: false,
            cell: None,
        };
        let clients = vec![client(0, 2, Right), client(1, 3, Right)];
        let mut a = Harness::with_store(1, host_settings(), store, Vec::new(), clients);
        a.see(advert(2, Role::Member, Some(1)));
        a.see(advert(3, Role::Member, Some(1)));
        a.connect_client(3, true);
        a.caps(3, true);
        assert!(!a.tile(3).unwrap().reachable);
        assert!(a.tile(2).unwrap().reachable, "offline counts as reachable");
        a.connect_client(2, true);
        a.caps(2, true);
        assert!(a.tile(3).unwrap().reachable);
    }

    /// Undecided newcomer: it is on the network, belongs to nobody yet and
    /// is still observing before it joins this host.
    #[test]
    fn a_round_waits_for_a_newcomer_that_has_not_decided_yet() {
        let mut a = Harness::host(1);
        a.advance(1_000);
        a.see(advert(2, Role::Standby, None));
        for _ in 0..9 {
            assert_eq!(finished_counts(&a.advance(500)), None);
        }
        // 4.5 s after it appeared it names this host as its owner.
        let mut actions = a.see(advert(2, Role::Member, Some(1)));
        actions.extend(a.advance(500));
        assert_eq!(finished_counts(&actions), Some((1, 1)));
    }

    #[test]
    fn a_newcomer_that_never_decides_delays_a_round_only_briefly() {
        let mut a = Harness::host(1);
        a.advance(1_000);
        a.see(advert(2, Role::Standby, None));
        assert_eq!(finished(&a.advance(NEWCOMER_DECISION_MS - 1)), None);
        assert_eq!(finished_counts(&a.advance(1)), Some((1, 0)));

        // With another host around it will ask rather than decide.
        let mut a = Harness::host(1);
        a.see(advert(9, Role::Host, None));
        a.see(advert(2, Role::Standby, None));
        assert_eq!(finished(&a.advance(DISCOVERY_QUIET_MS)), Some(1));

        // The overall limit holds for one that shows up late.
        let mut a = Harness::host(1);
        a.advance(DISCOVERY_MAX_MS - 1_000);
        a.see(advert(2, Role::Standby, None));
        assert_eq!(finished(&a.advance(1_000)), Some(1));
    }

    fn legacy_client(handle: ClientHandle, side: Position, cell: Cell) -> KnownClient {
        KnownClient {
            handle,
            fingerprint: None,
            peer_fingerprint: None,
            managed: false,
            hostname: Some(format!("sample-legacy-{handle}")),
            addresses: Vec::new(),
            port: 4252,
            side,
            active: true,
            connected: false,
            cell: Some(cell),
        }
    }

    #[test]
    fn saved_arrangement_is_whole_again_with_the_legacy_cells() {
        // 1 - legacy:1 - legacy:0 - 2: split without the two connections.
        let store = GroupStore {
            arrangement: Some(StoredArrangement {
                epoch: 0,
                seq: 1,
                cells: arrangement(&[(1, 0, 0), (2, 3, 0)]),
                info: BTreeMap::new(),
            }),
            ..GroupStore::default()
        };
        let managed = KnownClient {
            handle: 2,
            fingerprint: Some(fp(2)),
            managed: true,
            cell: None,
            ..legacy_client(2, Right, Cell::ORIGIN)
        };
        let a = Harness::with_store(
            1,
            GroupSettings {
                role: Role::Host,
                ..GroupSettings::default()
            },
            store,
            Vec::new(),
            vec![
                legacy_client(0, Right, Cell::new(2, 0)),
                legacy_client(1, Right, Cell::new(1, 0)),
                managed,
            ],
        );
        assert_eq!(a.cell_of(2), Some(Cell::new(3, 0)));
        let arr = &a.state.arrangement;
        assert_eq!(arr.get("legacy:0"), Some(Cell::new(2, 0)));
        assert_eq!(arr.get("legacy:1"), Some(Cell::new(1, 0)));
    }

    #[test]
    fn reloaded_clients_with_swapped_handles_do_not_move() {
        let mut a = Harness::host(1);
        for n in 2..=6 {
            a.see_and_allow(advert(n, Role::Member, Some(1)));
        }
        let before = a.state.arrangement.clone();
        let count = a.clients.len() as ClientHandle;
        for c in &mut a.clients {
            c.handle = count - 1 - c.handle;
        }
        let clients = a.clients.clone();
        a.run(Input::Clients(clients));
        assert_eq!(a.state.arrangement, before);
    }

    #[test]
    fn arrangement_of_a_new_host_replaces_a_higher_version_of_the_old_one() {
        let (_, _, mut c) = group_of_three();
        (c.state.epoch, c.state.seq) = (7, 40);
        c.request(Request::JoinHost(fp(1)));
        c.see(advert(2, Role::Host, None));
        c.request(Request::JoinHost(fp(2)));
        let entries = arrangement(&[(2, 0, 0), (3, 1, 0)])
            .iter()
            .map(|(k, cell)| GroupLayoutEntry {
                fp: fingerprint_bytes(k).unwrap(),
                x: cell.x as i16,
                y: cell.y as i16,
                os: GroupOs::Unknown,
                name: String::new(),
            })
            .collect();
        let msg = split_group_layout(0, 3, fingerprint_bytes(&fp(2)).unwrap(), entries).remove(0);
        let replies = c.run(Input::GroupFrame {
            from: fp(2),
            via: GroupVia::Listen,
            msg,
        });
        assert_eq!(
            controls_to(&replies, 2)[0].op,
            GroupOp::LayoutAck { epoch: 0, seq: 3 }
        );
        assert_eq!(c.state.arrangement, arrangement(&[(2, 0, 0), (3, 1, 0)]));
    }

    #[test]
    fn hand_over_completes_when_a_member_advertises_the_new_owner() {
        let (mut a, mut b, _) = group_of_three();
        let (grant, _) = grant(&mut a, &mut b);
        a.control(2, GroupVia::Dial, grant.id, GroupOp::TakeoverGrantAck);
        assert_eq!(a.state.role(), Role::Host, "waits for member 3");
        a.see(advert(3, Role::Member, Some(2)));
        assert_eq!(a.state.role(), Role::Host, "its session is still up");
        a.connect_client(3, false);
        assert_eq!(a.state.role(), Role::Member);
    }

    #[test]
    fn follower_ignores_the_new_hosts_outdated_advertisement() {
        let (_, _, mut c) = group_of_three();
        // The notice overtakes the new advertisement: 2 still looks like a
        // member of 1, and 1 still advertises the host role.
        c.see(advert(2, Role::Member, Some(1)));
        let op = GroupOp::OwnerTransfer {
            new_fp: fingerprint_bytes(&fp(2)).unwrap(),
            name: "sample-2".into(),
        };
        c.control(1, GroupVia::Listen, 42, op);
        c.advance(1_000);
        assert_eq!(c.state.settings().owner, Some(fp(2)));
        assert_eq!(c.state.role(), Role::Member);
        c.see(advert(2, Role::Host, None));
        c.see(advert(1, Role::Member, Some(2)));
        assert_eq!(c.state.settings().owner, Some(fp(2)));
        // Once seen as host the usual rules apply again.
        c.see(advert(2, Role::Standby, None));
        assert_eq!(c.state.role(), Role::Standby);
    }

    // ----- independent review of the hand-over (D2–D6, D9, D13, D14) -----

    #[test]
    fn d2_member_with_a_live_session_ignores_a_forged_hand_over() {
        let (_, _, mut c) = group_of_three();
        // Same instance name, so not even disputed.
        c.see(advert(1, Role::Member, Some(2)));
        c.see(advert(2, Role::Host, None));
        c.advance(60_000);
        assert!(!cuts_sessions(&c.log), "{:?}", c.log);
        assert!(c.is_authorized(1));
        assert_eq!(c.state.settings().owner, Some(fp(1)));
    }

    #[test]
    fn d2_following_while_away_needs_undisputed_adverts_for_a_while() {
        let members = [(1, 0, 0), (2, 1, 0), (4, -1, 0)];
        for (old, new) in [(true, false), (false, true)] {
            let mut d = away_during_handover(false, &members);
            let a = advert(1, Role::Member, Some(2));
            let b = advert(2, Role::Host, None);
            d.see(if old { disputed(a) } else { a });
            d.see(if new { disputed(b) } else { b });
            d.advance(60_000);
            assert!(authorizes(&d.log).is_empty());
        }
        let mut d = away_during_handover(false, &members);
        d.see(advert(1, Role::Member, Some(2)));
        d.see(advert(2, Role::Host, None));
        d.advance(FOLLOW_SETTLE_MS - 1);
        assert!(authorizes(&d.log).is_empty());
        // The old host answers with its real advertisement: starts over.
        d.see(advert(1, Role::Host, None));
        d.see(advert(1, Role::Member, Some(2)));
        d.advance(FOLLOW_SETTLE_MS - 1);
        assert!(authorizes(&d.log).is_empty());
        assert_eq!(prompt_of(&d), JoinPrompt::None, "no question meanwhile");
        assert_eq!(authorizes(&d.advance(1)), vec![fp(2)]);
    }

    /// Computer `n` started again with what it saved.
    fn restarted(h: &Harness, n: u8) -> Harness {
        let mut clients = h.clients.clone();
        for c in &mut clients {
            c.connected = false;
            c.peer_fingerprint = None;
        }
        Harness::with_store(
            n,
            h.stored.clone().expect("settings saved"),
            last_store(&h.log).expect("store saved"),
            h.authorized.clone(),
            clients,
        )
    }

    /// The latest question whether computer `n` took over.
    fn probe_to(actions: &[Action], n: u8) -> Option<GroupControl> {
        controls_to(actions, n)
            .into_iter()
            .rfind(|c| c.id == 0 && matches!(c.op, GroupOp::TakeoverGrant { .. }))
    }

    #[test]
    fn d3_old_host_completes_the_hand_over_when_the_new_host_answers_late() {
        for restart in [false, true] {
            let (mut a, mut b, _) = group_of_three();
            let (grant, _) = grant(&mut a, &mut b);
            b.control(1, GroupVia::Listen, grant.id, grant.op);
            assert_eq!(b.state.role(), Role::Host);
            // Its acknowledgement and advertisement got lost.
            a.connect_client(2, false);
            a.advance(HANDOVER_CONFIRM_MS);
            assert_eq!(last_store(&a.log).unwrap().handover_to, Some(fp(2)));
            a.remove(2);
            a.advance(3_600_000);
            if restart {
                b = restarted(&b, 2);
            }
            a.see(advert(2, Role::Host, None));
            a.advance(ADVERT_SETTLE_MS);
            assert_eq!(a.state.role(), Role::Host, "asks first");
            assert!(a.clients[0].active, "keeps dialing it meanwhile");
            a.connect_client(2, true);
            let mut actions = a.caps(2, true);
            actions.extend(a.advance(GRANT_PROBE_MS));
            let probe = probe_to(&actions, 2).expect("asked");
            let ack = controls_to(&b.control(1, GroupVia::Listen, probe.id, probe.op), 1)
                .pop()
                .expect("answered");
            a.control(2, GroupVia::Dial, ack.id, ack.op);
            a.advance(OWNER_TRANSFER_MS);
            assert_eq!(a.state.settings().owner, Some(fp(2)));
            assert_eq!(a.state.role(), Role::Member);
            assert_eq!(a.state.handover_to, None);
        }
    }

    #[test]
    fn n1_a_computer_that_becomes_host_weeks_later_does_not_get_the_group() {
        // The grant got lost and the user took B away.
        let lost = || {
            let (mut a, mut b, _) = group_of_three();
            grant(&mut a, &mut b);
            a.connect_client(2, false);
            a.advance(HANDOVER_CONFIRM_MS);
            a.remove(2);
            a.advance(14 * 24 * 3_600_000);
            assert_eq!(a.state.handover_to, Some(fp(2)));
            a
        };
        let settled_for_good = |a: &mut Harness| {
            assert_eq!(a.state.role(), Role::Host);
            assert_eq!(a.state.handover_to, None);
            assert_eq!(last_store(&a.log).unwrap().handover_to, None);
            a.see(advert(2, Role::Host, None));
            a.advance(3_600_000);
            assert_eq!(a.state.role(), Role::Host);
            assert!(!a.clients[0].active, "not dialed any more");
            assert!(authorizes(&a.log).is_empty());
            assert!(
                !controls_to(&a.log, 3)
                    .iter()
                    .any(|c| matches!(c.op, GroupOp::OwnerTransfer { .. }))
            );
        };
        // Back as the host its own user made it.
        let mut a = lost();
        a.see(advert(2, Role::Host, None));
        a.advance(ADVERT_SETTLE_MS);
        assert_eq!(a.state.role(), Role::Host);
        a.advance(GRANT_UNANSWERED_MS - ADVERT_SETTLE_MS - 1);
        assert_eq!(a.state.handover_to, Some(fp(2)));
        a.advance(1);
        settled_for_good(&mut a);
        // Seen as anything else first.
        for (role, owner) in [
            (Role::Standby, None),
            (Role::Standby, Some(1)),
            (Role::Member, Some(1)),
            (Role::Member, Some(9)),
        ] {
            let mut a = lost();
            a.see(disputed(advert(2, role, owner)));
            a.advance(ADVERT_SETTLE_MS);
            assert_eq!(a.state.handover_to, Some(fp(2)), "disputed");
            a.see(advert(2, role, owner));
            a.advance(ADVERT_SETTLE_MS - 1);
            assert_eq!(a.state.handover_to, Some(fp(2)));
            a.advance(1);
            settled_for_good(&mut a);
        }
        // No connection left to ask through.
        let mut a = lost();
        a.clients.remove(0);
        let clients = a.clients.clone();
        a.run(Input::Clients(clients));
        assert_eq!(a.state.handover_to, None);
        assert_eq!(a.state.role(), Role::Host);
    }

    #[test]
    fn n1_brief_absences_do_not_restart_the_wait_for_a_confirmation() {
        // The grant got lost; 2 is a host its own user made.
        let hosting = || {
            let (mut a, mut b, _) = group_of_three();
            grant(&mut a, &mut b);
            a.connect_client(2, false);
            a.advance(HANDOVER_CONFIRM_MS);
            a.remove(2);
            a.advance(3_600_000);
            a.see(advert(2, Role::Host, None));
            a
        };
        // The network reports every service as gone for a second every 30 s.
        let blink = |a: &mut Harness| {
            a.advance(29_000);
            a.remove(2);
            a.advance(1_000);
            a.see(advert(2, Role::Host, None));
        };
        let mut a = hosting();
        blink(&mut a);
        blink(&mut a);
        assert_eq!(a.state.handover_to, Some(fp(2)), "just back: not credible");
        a.advance(ADVERT_SETTLE_MS);
        assert_eq!(a.state.handover_to, None);
        assert_eq!(last_store(&a.log).unwrap().handover_to, None);
        assert_eq!(a.state.role(), Role::Host);
        assert!(authorizes(&a.log).is_empty());

        // Away for long, or something else in between: starts over.
        let long_absence = |a: &mut Harness| {
            a.remove(2);
            a.advance(OFFLINE_GRACE_MS);
            a.see(advert(2, Role::Host, None));
        };
        let other_claim = |a: &mut Harness| {
            a.remove(2);
            a.advance(500);
            a.see(advert(2, Role::Standby, None));
            a.advance(500);
            a.see(advert(2, Role::Host, None));
        };
        let dispute = |a: &mut Harness| {
            a.see(disputed(advert(2, Role::Host, None)));
            a.see(advert(2, Role::Host, None));
        };
        let interruptions: [&dyn Fn(&mut Harness); 3] = [&long_absence, &other_claim, &dispute];
        for interrupt in interruptions {
            let mut a = hosting();
            a.advance(GRANT_UNANSWERED_MS - 1_000);
            interrupt(&mut a);
            a.advance(GRANT_UNANSWERED_MS - 1);
            assert_eq!(a.state.handover_to, Some(fp(2)));
            a.advance(1);
            assert_eq!(a.state.handover_to, None);
            assert_eq!(a.state.role(), Role::Host);
        }
    }

    #[test]
    fn n1_an_advert_from_before_the_grant_does_not_end_it() {
        let (mut a, mut b, _) = group_of_three();
        a.advance(60_000);
        grant(&mut a, &mut b);
        a.connect_client(2, false);
        a.advance(HANDOVER_CONFIRM_MS + 60_000);
        assert_eq!(a.state.handover_to, Some(fp(2)));
        // Nor when it comes back unchanged after a moment.
        a.remove(2);
        a.advance(1_000);
        a.see(advert(2, Role::Member, Some(1)));
        a.advance(60_000);
        assert_eq!(a.state.handover_to, Some(fp(2)));
    }

    #[test]
    fn n1_only_a_host_that_got_the_grant_confirms_it() {
        // 2 belongs to 1, has a connection to it from an earlier turn as
        // host, became the host by itself and restarted.
        let store = GroupStore {
            arrangement: Some(StoredArrangement {
                epoch: 4,
                seq: 1,
                cells: arrangement(&[(2, 0, 0), (1, 1, 0)]),
                info: BTreeMap::new(),
            }),
            ..GroupStore::default()
        };
        let settings = GroupSettings {
            owner: Some(fp(1)),
            ..host_settings()
        };
        let authorized = vec![AuthorizedEntry {
            fingerprint: fp(1),
            name: "sample-1".into(),
        }];
        let client = KnownClient {
            fingerprint: Some(fp(1)),
            managed: true,
            cell: None,
            ..legacy_client(0, Right, Cell::ORIGIN)
        };
        let mut b = Harness::with_store(2, settings, store, authorized, vec![client]);
        let answers = |b: &mut Harness, epoch| {
            let op = GroupOp::TakeoverGrant { epoch };
            controls_to(&b.control(1, GroupVia::Listen, 0, op), 1).len()
        };
        assert_eq!(answers(&mut b, 5), 0, "never got the grant of epoch 5");
        assert_eq!(answers(&mut b, 4), 1);
    }

    #[test]
    fn n2_a_round_counter_that_started_over_counts_after_a_while() {
        let removed = || {
            let mut b = joined_member();
            b.see(host_advert(1, 7));
            b.advance(60_000);
            b.run(Input::IncomingConnected { fingerprint: fp(1) });
            b.control(1, GroupVia::Listen, 5, GroupOp::Dismiss { round: 7 });
            b
        };
        let mut b = removed();
        b.see(host_advert(1, 1));
        b.advance(ROUND_SETTLE_MS - 1);
        assert_eq!(authorizes(&b.log).len(), 1);
        b.advance(1);
        b.advance(OBSERVATION_MS);
        assert_eq!(authorizes(&b.log).len(), 2);
        assert!(b.state.declined_rounds.is_empty());
        // Disputed, the round of the removal, or none at all: never.
        for never in [
            disputed(host_advert(1, 1)),
            host_advert(1, 7),
            advert(1, Role::Host, None),
        ] {
            let mut b = removed();
            b.see(never);
            b.advance(3_600_000);
            assert_eq!(authorizes(&b.log).len(), 1);
        }
    }

    #[test]
    fn n3_manual_connection_to_the_new_host_is_switched_off() {
        let (mut a, mut b, _) = group_of_three();
        let handle = a.clients[0].handle;
        a.clients[0].managed = false;
        let clients = a.clients.clone();
        a.run(Input::Clients(clients));
        let (grant, _) = grant(&mut a, &mut b);
        a.control(2, GroupVia::Dial, grant.id, GroupOp::TakeoverGrantAck);
        assert!(a.clients[0].active, "needed until the hand-over is done");
        a.advance(OWNER_TRANSFER_MS);
        assert_eq!(a.state.role(), Role::Member);
        let off = Action::SetClientActive {
            handle,
            active: false,
        };
        assert_eq!(a.log.iter().filter(|x| **x == off).count(), 1);
        assert!(!a.clients[0].active);

        // Taking the group back: on again once 2 is its member.
        a.see(advert(2, Role::Host, None));
        a.run(Input::IncomingConnected { fingerprint: fp(2) });
        a.run(Input::PeerCaps {
            fingerprint: fp(2),
            grid: true,
            group: true,
        });
        let asked = a.request(Request::TakeOverHost);
        let request = controls_to(&asked, 2).pop().expect("request sent");
        let op = GroupOp::TakeoverGrant { epoch: 2 };
        a.control(2, GroupVia::Listen, request.id, op);
        assert_eq!(a.state.role(), Role::Host);
        assert!(!a.clients[0].active, "2 does not accept it yet");
        a.see(advert(2, Role::Member, Some(1)));
        assert!(a.clients[0].active);
    }

    #[test]
    fn d3_a_live_session_settles_an_unconfirmed_hand_over_either_way() {
        // B never got the grant: it still acknowledges the arrangement.
        let (mut a, mut b, _) = group_of_three();
        grant(&mut a, &mut b);
        a.advance(HANDOVER_CONFIRM_MS);
        assert_eq!(a.state.handover_to, Some(fp(2)));
        let part = layouts_to(&a.advance(GROUP_RESEND_MS), 2).pop().unwrap();
        // A grant repeated without a request does nothing on a member.
        b.control(1, GroupVia::Listen, 0, GroupOp::TakeoverGrant { epoch: 1 });
        assert_eq!(b.state.role(), Role::Member);
        for ack in controls_to(
            &b.run(Input::GroupFrame {
                from: fp(1),
                via: GroupVia::Listen,
                msg: ProtoEvent::GroupLayout(part),
            }),
            1,
        ) {
            a.control(2, GroupVia::Dial, ack.id, ack.op);
        }
        assert_eq!(a.state.handover_to, None);
        assert_eq!(last_store(&a.log).unwrap().handover_to, None);
        a.see(advert(2, Role::Host, None));
        a.advance(60_000);
        assert_eq!(a.state.role(), Role::Host, "no standing permission left");

        // B took over but every acknowledgement got lost: asked again.
        let (mut a, mut b, _) = group_of_three();
        let (grant, _) = grant(&mut a, &mut b);
        b.control(1, GroupVia::Listen, grant.id, grant.op);
        let asked = a.advance(HANDOVER_CONFIRM_MS);
        let again = controls_to(&asked, 2)
            .into_iter()
            .chain(controls_to(&a.advance(GROUP_RESEND_MS), 2))
            .find(|c| matches!(c.op, GroupOp::TakeoverGrant { .. }))
            .expect("asked again");
        let ack = controls_to(&b.control(1, GroupVia::Listen, again.id, again.op), 1)
            .pop()
            .expect("answered");
        a.control(2, GroupVia::Dial, ack.id, ack.op);
        a.advance(OWNER_TRANSFER_MS);
        assert_eq!(a.state.settings().owner, Some(fp(2)));
    }

    #[test]
    fn d3_choosing_a_role_on_the_old_host_ends_the_pending_hand_over() {
        let (mut a, mut b, _) = group_of_three();
        grant(&mut a, &mut b);
        a.advance(HANDOVER_CONFIRM_MS);
        a.request(Request::ExitHost);
        assert_eq!(a.state.handover_to, None);
        a.request(Request::BecomeHost);
        a.see(advert(2, Role::Host, None));
        a.advance(60_000);
        assert_eq!(a.state.role(), Role::Host);
        // Removing the computer ends it as well.
        let (mut a, mut b, _) = group_of_three();
        grant(&mut a, &mut b);
        a.advance(HANDOVER_CONFIRM_MS);
        a.request(Request::RemoveDevice { key: fp(2) });
        assert_eq!(a.state.handover_to, None);
    }

    #[test]
    fn d4_taking_over_forgets_old_removals_of_the_inherited_members() {
        let (mut a, mut b, mut c) = group_of_three();
        b.state.dismissed = BTreeSet::from([fp(3)]);
        b.state.discover_round = 7;
        c.state.declined_rounds = BTreeMap::from([(fp(2), 7)]);
        let (grant, _) = grant(&mut a, &mut b);
        b.control(1, GroupVia::Listen, grant.id, grant.op);
        assert!(!b.state.dismissed.contains(&fp(3)));
        let round = b.state.discover_round;
        assert!(round > 7);
        // C follows the notice even before it sees the new round...
        let op = GroupOp::OwnerTransfer {
            new_fp: fingerprint_bytes(&fp(2)).unwrap(),
            name: "sample-2".into(),
        };
        assert_eq!(
            authorizes(&c.control(1, GroupVia::Listen, 9, op)),
            vec![fp(2)]
        );
        let actions = b.see(advert(3, Role::Member, Some(2)));
        assert_eq!(creates(&actions), vec![fp(3)]);
        // ...and one that was away follows by the adverts.
        let mut d = away_during_handover(false, &[(1, 0, 0), (2, 1, 0), (4, -1, 0)]);
        d.state.declined_rounds = BTreeMap::from([(fp(2), 7)]);
        d.see(advert(1, Role::Member, Some(2)));
        d.see(host_advert(2, round));
        assert_eq!(authorizes(&d.advance(FOLLOW_SETTLE_MS)), vec![fp(2)]);
    }

    #[test]
    fn d5_new_host_restarted_early_still_withdraws_the_old_hosts_access() {
        let (mut a, mut b, _) = group_of_three();
        let (grant, _) = grant(&mut a, &mut b);
        b.control(1, GroupVia::Listen, grant.id, grant.op.clone());
        let mut b = Harness::with_store(
            2,
            b.stored.clone().unwrap(),
            last_store(&b.log).unwrap(),
            b.authorized.clone(),
            Vec::new(),
        );
        assert!(b.is_authorized(1));
        assert_eq!(b.state.handover_from(), Some(fp(1).as_str()));
        b.see(advert(1, Role::Member, Some(2)));
        assert!(!b.is_authorized(1));
        assert_eq!(b.state.settings().owner, None);
        // A host that merely remembers a former owner has none.
        let settings = GroupSettings {
            owner: Some(fp(1)),
            ..host_settings()
        };
        let h = Harness::with(3, settings, Vec::new(), Vec::new());
        assert_eq!(h.state.handover_from(), None);
    }

    #[test]
    fn d6_session_the_old_host_keeps_open_is_closed_once_it_is_a_member() {
        let (mut a, mut b, _) = group_of_three();
        let (grant, _) = grant(&mut a, &mut b);
        b.control(1, GroupVia::Listen, grant.id, grant.op);
        let before = b.log.len();
        // Still connected (a manual connection), so watched for a moment.
        b.see(advert(1, Role::Member, Some(2)));
        assert!(!cuts_sessions(&b.log[before..]));
        let fin = b.advance(ADVERT_SETTLE_MS);
        assert!(fin.contains(&Action::Unauthorize { fingerprint: fp(1) }));
        assert!(fin.contains(&Action::CloseIncoming { fingerprint: fp(1) }));
    }

    #[test]
    fn d9_arrangement_goes_to_own_members_only_and_resends_back_off() {
        let mut a = host_with_members(&[2]);
        let mut sent = 0;
        for _ in 0..PUSH_FAST_TRIES * 2 {
            sent += layouts_to(&a.advance(GROUP_RESEND_MS), 2).len();
        }
        assert!(sent <= PUSH_FAST_TRIES as usize + 2, "{sent}");
        assert_eq!(layouts_to(&a.advance(PUSH_SLOW_MS), 2).len(), 1);
        // A change is sent at once and at the usual pace again.
        let changed = a.see_and_allow(advert(3, Role::Member, Some(1)));
        assert!(!layouts_to(&changed, 2).is_empty());
        assert_eq!(layouts_to(&a.advance(GROUP_RESEND_MS), 2).len(), 1);
        // Somebody else's member, or a host, behind a manual connection.
        for other in [
            advert(2, Role::Member, Some(9)),
            advert(2, Role::Host, None),
        ] {
            a.clients[0].managed = false;
            let clients = a.clients.clone();
            a.run(Input::Clients(clients));
            a.see(other);
            assert!(a.clients[0].connected);
            assert!(layouts_to(&a.advance(PUSH_SLOW_MS), 2).is_empty());
        }
    }

    #[test]
    fn d13_an_advert_from_before_the_removal_is_no_new_round() {
        let mut b = joined_member();
        b.see(host_advert(1, 3));
        b.run(Input::IncomingConnected { fingerprint: fp(1) });
        b.control(1, GroupVia::Listen, 5, GroupOp::Dismiss { round: 4 });
        // The advertisement of round 3 is still around, or has no round.
        for old in [host_advert(1, 3), advert(1, Role::Host, None)] {
            b.see(old);
            b.advance(ROUND_SETTLE_MS - 1);
            assert_eq!(authorizes(&b.log), vec![fp(1)]);
            assert_eq!(b.state.declined_rounds, BTreeMap::from([(fp(1), 4)]));
        }
        b.see(host_advert(1, 5));
        b.advance(OBSERVATION_MS);
        assert_eq!(authorizes(&b.log).len(), 2);
    }

    #[test]
    fn d14_forged_adverts_do_not_finish_a_hand_over_or_removal() {
        // Granting: a disputed or momentary "B is the host".
        let (mut a, mut b, _) = group_of_three();
        grant(&mut a, &mut b);
        a.see(disputed(advert(2, Role::Host, None)));
        a.advance(ADVERT_SETTLE_MS);
        assert!(matches!(a.state.handover, Handover::Granting { .. }));
        a.see(advert(2, Role::Host, None));
        a.see(advert(2, Role::Member, Some(1)));
        assert!(matches!(a.state.handover, Handover::Granting { .. }));

        // Notifying: C's session is up, so it has not followed yet.
        let (mut a, mut b, _) = group_of_three();
        let (grant, _) = grant(&mut a, &mut b);
        a.control(2, GroupVia::Dial, grant.id, GroupOp::TakeoverGrantAck);
        a.see(advert(3, Role::Member, Some(2)));
        a.advance(GROUP_RESEND_MS);
        assert_eq!(a.state.role(), Role::Host);
        a.see(disputed(advert(3, Role::Member, Some(2))));
        a.connect_client(3, false);
        assert_eq!(a.state.role(), Role::Host);

        // Removing: likewise.
        let mut a = host_with_members(&[2]);
        a.request(Request::RemoveDevice { key: fp(2) });
        let actions = a.see(advert(2, Role::Standby, None));
        assert!(connection_changes(&actions).is_empty());
    }

    // ===== feature 013: a card dragged into the arrangement (Q17) =======

    /// The connection `actions` create for computer `n`, without its cell.
    fn created_without_cell(actions: &[Action], n: u8) -> Vec<Action> {
        actions
            .iter()
            .filter_map(|a| match a {
                Action::CreateClient {
                    fingerprint,
                    name,
                    hostname,
                    addresses,
                    port,
                    ..
                } if *fingerprint == fp(n) => Some(Action::CreateClient {
                    fingerprint: fingerprint.clone(),
                    name: name.clone(),
                    hostname: hostname.clone(),
                    addresses: addresses.clone(),
                    port: *port,
                    cell: Cell::ORIGIN,
                }),
                _ => None,
            })
            .collect()
    }

    /// Whether anything in `actions` reaches out to computer `n`: a
    /// connection, an entry in the authorized list, a group frame, or a
    /// place in an arrangement that is applied or saved.
    fn anything_for(actions: &[Action], n: u8) -> bool {
        let fp = fp(n);
        actions.iter().any(|a| match a {
            Action::CreateClient { fingerprint, .. }
            | Action::ClaimClient { fingerprint, .. }
            | Action::Authorize { fingerprint, .. } => *fingerprint == fp,
            Action::SendGroup { to, .. } => *to == fp,
            Action::ArrangementChanged(arr) => arr.contains(&fp),
            Action::StoreArrangement(store) => store
                .arrangement
                .as_ref()
                .is_some_and(|saved| saved.cells.contains(&fp)),
            _ => false,
        })
    }

    #[test]
    fn card_dropped_left_of_the_host_is_allowed_and_placed_there() {
        let mut a = Harness::host(1);
        a.see(advert(2, Role::Member, Some(1)));
        assert_eq!(a.status_of(2), Some(DeviceStatus::WaitingApproval));
        assert_eq!(a.tile(2).unwrap().cell, None);
        let seq = a.state.seq;
        let actions = a.allow_at(2, Cell::new(-1, 0), None);
        // Allowed and on the cell it was dropped on (G13-03).
        assert_eq!(a.cell_of(2), Some(Cell::new(-1, 0)));
        assert_eq!(a.state.seq, seq + 1);
        assert!(actions.iter().any(|act| matches!(
            act,
            Action::CreateClient { fingerprint, cell, .. }
                if *fingerprint == fp(2) && *cell == Cell::new(-1, 0)
        )));
        assert_eq!(a.side_of(2), Some(Left));
        // The connection now records the approval.
        assert!(a.state.approved.is_empty());
        // The device list sent right away carries the cell (G13-04).
        let shown = device_lists(&actions).pop().expect("device list sent");
        assert_eq!(shown.len(), 1);
        assert_eq!(shown[0].status, DeviceStatus::Connecting);
        assert_eq!(shown[0].cell, Some(Cell::new(-1, 0)));
        // Saved like any other cell.
        let saved = last_store(&actions)
            .and_then(|s| s.arrangement)
            .expect("arrangement saved");
        assert_eq!(saved.cells.get(&fp(2)), Some(Cell::new(-1, 0)));
        assert_eq!(saved.seq, a.state.seq);
        assert!(actions.contains(&Action::SaveConfig));
        assert!(
            actions
                .iter()
                .any(|act| matches!(act, Action::ArrangementChanged(arr) if arr.contains(&fp(2))))
        );
        a.connect_client(2, true);
        assert_eq!(a.status_of(2), Some(DeviceStatus::Connected));

        // The same connection as a click on "Allow" makes (`CreateClient`
        // makes an entered, sharing connection, see
        // `service::create_allowed_client`); only the cell differs.
        let mut clicked = Harness::host(1);
        clicked.see(advert(2, Role::Member, Some(1)));
        let clicked_actions = clicked.allow(2);
        assert_eq!(connection_changes(&actions).len(), 1);
        assert_eq!(connection_changes(&clicked_actions).len(), 1);
        assert_eq!(
            created_without_cell(&actions, 2),
            created_without_cell(&clicked_actions, 2)
        );
        assert_eq!(clicked.cell_of(2), Some(Cell::new(1, 0)));

        // Dragging it in again, or allowing it again, changes nothing.
        let seq = a.state.seq;
        let again = a.allow_at(2, Cell::new(1, 0), None);
        assert!(connection_changes(&again).is_empty());
        assert!(connection_changes(&a.allow(2)).is_empty());
        assert_eq!(a.cell_of(2), Some(Cell::new(-1, 0)));
        assert_eq!(a.state.seq, seq);
    }

    #[test]
    fn card_dropped_between_the_host_and_a_computer_makes_that_one_move_over() {
        // host – 2, both connected; 3 is dragged onto the edge they share
        // (US1 scenario 4).
        let mut a = host_with_members(&[2]);
        assert_eq!(a.cell_of(2), Some(Cell::new(1, 0)));
        a.see(advert(3, Role::Member, Some(1)));
        let target = a.state.arrangement.pick_entry((1.0, 0.5));
        assert_eq!(
            target,
            DropTarget {
                cell: Cell::new(1, 0),
                push: Some(Right)
            }
        );
        let actions = a.allow_at(3, target.cell, target.push);
        assert_eq!(
            a.state.arrangement,
            arrangement(&[(1, 0, 0), (3, 1, 0), (2, 2, 0)])
        );
        // Only the newcomer's connection is touched: 2 moved one cell over
        // and is still connected.
        assert_eq!(
            connection_changes(&actions),
            actions
                .iter()
                .filter(|act| matches!(
                    act,
                    Action::CreateClient { fingerprint, cell, .. }
                        if *fingerprint == fp(3) && *cell == Cell::new(1, 0)
                ))
                .cloned()
                .collect::<Vec<_>>()
        );
        assert_eq!(creates(&actions), vec![fp(3)]);
        let tile = a.tile(2).unwrap();
        assert_eq!(
            (tile.status, tile.cell),
            (DeviceStatus::Connected, Some(Cell::new(2, 0)))
        );
        assert!(
            a.clients
                .iter()
                .any(|c| c.connected && c.fingerprint == Some(fp(2)))
        );
        assert_eq!(a.tile(3).unwrap().cell, Some(Cell::new(1, 0)));
        // The member is told about the new arrangement.
        assert!(!layouts_to(&actions, 2).is_empty());
    }

    #[test]
    fn two_cards_dropped_one_after_another_do_not_affect_each_other() {
        let mut a = Harness::host(1);
        a.see(advert(2, Role::Member, Some(1)));
        a.see(advert(3, Role::Member, Some(1)));
        // 2 to the right of the host; 3's card is untouched meanwhile.
        let actions = a.allow_at(2, Cell::new(1, 0), None);
        assert_eq!(creates(&actions), vec![fp(2)]);
        assert_eq!(a.status_of(3), Some(DeviceStatus::WaitingApproval));
        assert_eq!(a.tile(3).unwrap().cell, None);
        assert!(!a.state.arrangement.contains(&fp(3)));
        // Then 3 above the host; 2 keeps its cell and its connection.
        let actions = a.allow_at(3, Cell::new(0, -1), None);
        assert_eq!(creates(&actions), vec![fp(3)]);
        assert_eq!(connection_changes(&actions).len(), 1);
        assert_eq!(
            a.state.arrangement,
            arrangement(&[(1, 0, 0), (2, 1, 0), (3, 0, -1)])
        );
        assert_eq!((a.side_of(2), a.side_of(3)), (Some(Right), Some(Top)));
        assert_eq!(a.clients.len(), 2);
        for n in [2, 3] {
            a.connect_client(n, true);
            assert_eq!(a.status_of(n), Some(DeviceStatus::Connected));
        }
    }

    #[test]
    fn allow_at_applies_only_to_waiting_computers() {
        let mut a = Harness::host(1);
        // Already allowed and connected.
        a.see_and_allow(advert(2, Role::Member, Some(1)));
        a.connect_client(2, true);
        // Never waiting: another owner, no owner, a host, joining off.
        a.see(advert(3, Role::Member, Some(9)));
        a.see(advert(4, Role::Standby, None));
        a.see(advert(5, Role::Host, Some(1)));
        let mut off = advert(6, Role::Standby, Some(1));
        off.join = JoinMode::Off;
        a.see(off);
        // Ignored.
        a.see(advert(8, Role::Member, Some(1)));
        a.ignore(8);
        // Left the network for longer than the grace: its card is gone.
        a.see(advert(9, Role::Member, Some(1)));
        a.remove(9);
        a.advance(OFFLINE_GRACE_MS);
        assert_eq!(a.tile(9), None);

        let before = a.log.len();
        let (arranged, seq) = (a.state.arrangement.clone(), a.state.seq);
        for target in [
            fp(2),
            fp(3),
            fp(4),
            fp(5),
            fp(6),
            // Not on the network at all, not a fingerprint, this computer.
            fp(7),
            "sample-not-a-fingerprint".to_string(),
            fp(1),
            fp(8),
            fp(9),
        ] {
            for (cell, push) in [
                (Cell::new(-1, 0), None),
                (Cell::new(1, 0), Some(Right)),
                (Cell::new(0, 0), None),
            ] {
                a.request(Request::AllowDeviceAt {
                    fingerprint: target.clone(),
                    cell,
                    push,
                });
            }
        }
        a.advance(10_000);
        assert!(connection_changes(&a.log[before..]).is_empty());
        assert!(a.state.approved.is_empty());
        assert_eq!(a.state.dismissed, BTreeSet::from([fp(8)]));
        assert_eq!((a.state.arrangement.clone(), a.state.seq), (arranged, seq));
        assert_eq!(a.status_of(2), Some(DeviceStatus::Connected));
        assert_eq!(a.cell_of(2), Some(Cell::new(1, 0)));
        assert_eq!(a.tile(8), None);
        assert_eq!(a.clients.len(), 1);
    }

    #[test]
    fn allow_at_does_nothing_unless_this_computer_is_the_host() {
        // Standby.
        let mut b = Harness::standby(1);
        b.see(advert(2, Role::Member, Some(1)));
        b.allow_at(2, Cell::new(-1, 0), None);
        assert!(connection_changes(&b.log).is_empty());
        assert!(b.state.approved.is_empty());
        assert!(!b.state.arrangement.contains(&fp(2)));
        // Nothing was left behind: once host, it is asked about.
        b.request(Request::ExitHost);
        let actions = b.request(Request::BecomeHost);
        assert!(creates(&actions).is_empty());
        assert_eq!(b.status_of(2), Some(DeviceStatus::WaitingApproval));
        assert_eq!(b.tile(2).unwrap().cell, None);

        // A member of another host.
        let mut m = joined_member();
        m.see(advert(3, Role::Member, Some(2)));
        let before = m.log.len();
        let arranged = m.state.arrangement.clone();
        m.allow_at(3, Cell::new(-1, 0), None);
        m.advance(10_000);
        assert_eq!(m.state.role(), Role::Member);
        assert!(connection_changes(&m.log[before..]).is_empty());
        assert!(!anything_for(&m.log[before..], 3));
        assert!(m.state.approved.is_empty());
        assert_eq!(m.state.arrangement, arranged);
        assert!(m.clients.is_empty());
    }

    #[test]
    fn allow_at_is_capped_like_allow() {
        let mut a = Harness::host(1);
        // Disputed, so allowed ones stay without a connection. Every drop
        // names the same cell; all but the first are placed nearby.
        for n in 100..132 {
            a.see(disputed(advert(n, Role::Member, Some(1))));
            a.allow_at(n, Cell::new(-1, 0), None);
            assert_eq!(a.status_of(n), Some(DeviceStatus::Connecting));
            assert!(a.cell_of(n).is_some());
        }
        assert_eq!(a.state.approved.len(), MAX_APPROVED);
        assert_eq!(a.cell_of(100), Some(Cell::new(-1, 0)));
        assert!(a.state.arrangement.is_valid(&fp(1)));
        // One more: neither a drop nor a click allows it.
        a.see(disputed(advert(132, Role::Member, Some(1))));
        let (arranged, seq) = (a.state.arrangement.clone(), a.state.seq);
        let actions = a.allow_at(132, Cell::new(0, -1), None);
        assert!(connection_changes(&actions).is_empty());
        assert_eq!(a.status_of(132), Some(DeviceStatus::WaitingApproval));
        assert_eq!(a.tile(132).unwrap().cell, None);
        assert_eq!(a.state.approved.len(), MAX_APPROVED);
        assert_eq!((a.state.arrangement.clone(), a.state.seq), (arranged, seq));
        a.allow(132);
        assert_eq!(a.status_of(132), Some(DeviceStatus::WaitingApproval));
    }

    #[test]
    fn allow_at_with_a_cell_that_does_not_fit_still_allows_and_places() {
        let mut a = host_with_members(&[2]);
        // On top of 2, as a frontend with an outdated picture would send
        // it: allowed, on the nearest empty cell; 2 is not moved.
        a.see(advert(3, Role::Member, Some(1)));
        let actions = a.allow_at(3, Cell::new(1, 0), None);
        assert_eq!(creates(&actions), vec![fp(3)]);
        assert_eq!(
            a.state.arrangement,
            arrangement(&[(1, 0, 0), (2, 1, 0), (3, 1, -1)])
        );
        assert_eq!(a.tile(3).unwrap().cell, Some(Cell::new(1, -1)));
        assert_eq!(a.status_of(2), Some(DeviceStatus::Connected));
        // Far away from everybody, with a `push` that makes no sense.
        a.see(advert(4, Role::Member, Some(1)));
        let actions = a.allow_at(4, Cell::new(40, -7), Some(Top));
        assert_eq!(creates(&actions), vec![fp(4)]);
        assert_eq!(a.cell_of(4), Some(Cell::new(2, -1)));
        assert_eq!(a.tile(4).unwrap().cell, Some(Cell::new(2, -1)));
        // A `push` with nobody behind the cell, and a cell at the very edge
        // of the coordinate range.
        a.see(advert(5, Role::Member, Some(1)));
        a.see(advert(6, Role::Member, Some(1)));
        let actions = a.allow_at(5, Cell::new(1, 0), Some(Left));
        assert_eq!(creates(&actions), vec![fp(5)]);
        let actions = a.allow_at(6, Cell::new(i32::MAX, i32::MIN), Some(Right));
        assert_eq!(creates(&actions), vec![fp(6)]);
        for n in 3..=6 {
            assert_ne!(a.status_of(n), Some(DeviceStatus::WaitingApproval));
            assert!(a.tile(n).unwrap().cell.is_some());
        }
        // The ones that were there keep their cells throughout.
        assert_eq!(a.cell_of(2), Some(Cell::new(1, 0)));
        assert_eq!(a.cell_of(3), Some(Cell::new(1, -1)));
        assert_eq!(a.state.arrangement.len(), 6);
        assert!(a.state.arrangement.is_valid(&fp(1)));
    }

    #[test]
    fn computer_that_was_not_dragged_in_gets_nothing_when_another_one_is() {
        let mut a = Harness::host(1);
        // 3 advertises that it belongs to this host just like 2 does; only
        // 2 is dragged in.
        a.see(advert(2, Role::Member, Some(1)));
        a.see(advert(3, Role::Member, Some(1)));
        a.allow_at(2, Cell::new(-1, 0), None);
        a.connect_client(2, true);
        a.caps(2, true);
        // Its card just stays there, for ten minutes and longer.
        for _ in 0..12 {
            a.advance(60_000);
            assert_eq!(a.status_of(3), Some(DeviceStatus::WaitingApproval));
        }
        let tile = a.tile(3).unwrap();
        assert_eq!((tile.handle, tile.cell), (None, None));
        assert!(!tile.reachable && !tile.group);
        assert!(!a.state.arrangement.contains(&fp(3)));
        assert!(a.clients.iter().all(|c| c.fingerprint != Some(fp(3))));
        assert!(!anything_for(&a.log, 3), "{:?}", a.log);
        // While the one that was dragged in got all of it.
        assert!(anything_for(&a.log, 2));
        assert_eq!(creates(&a.log), vec![fp(2)]);
        assert_eq!(a.status_of(2), Some(DeviceStatus::Connected));
    }

    #[test]
    fn card_dropped_during_the_grace_connects_only_once_it_advertises_again() {
        let mut a = two_waiting();
        a.remove(2);
        a.advance(2_000);
        let actions = a.allow_at(2, Cell::new(0, 1), None);
        assert!(connection_changes(&actions).is_empty());
        assert_eq!(a.state.approved, BTreeSet::from([fp(2)]));
        let tile = a.tile(2).unwrap();
        assert_eq!(tile.status, DeviceStatus::Connecting);
        // Placed when dropped, before any connection exists.
        assert_eq!(tile.handle, None);
        assert_eq!(tile.cell, Some(Cell::new(0, 1)));
        // Still withdrawn: no connection.
        assert!(connection_changes(&a.advance(5_000)).is_empty());
        assert!(a.clients.is_empty());
        // Back: connected, on the cell it was dropped on.
        let actions = a.see(advert(2, Role::Member, Some(1)));
        assert!(actions.iter().any(|act| matches!(
            act,
            Action::CreateClient { fingerprint, cell, .. }
                if *fingerprint == fp(2) && *cell == Cell::new(0, 1)
        )));
        assert_eq!(a.side_of(2), Some(Bottom));
        assert_eq!(a.status_of(3), Some(DeviceStatus::WaitingApproval));
    }

    #[test]
    fn dropped_cells_survive_the_computer_leaving_and_a_host_restart() {
        let mut a = Harness::host(1);
        a.see(advert(2, Role::Member, Some(1)));
        a.see(advert(3, Role::Member, Some(1)));
        // 2 above the host, then 3 between the host and 2.
        a.allow_at(2, Cell::new(0, -1), None);
        a.allow_at(3, Cell::new(0, -1), Some(Top));
        let placed = arrangement(&[(1, 0, 0), (3, 0, -1), (2, 0, -2)]);
        assert_eq!(a.state.arrangement, placed);
        a.connect_client(2, true);
        a.connect_client(3, true);

        // 3 goes away for longer than the grace: it keeps its cell.
        let before = a.log.len();
        a.remove(3);
        a.connect_client(3, false);
        a.advance(OFFLINE_GRACE_MS + 1_000);
        let tile = a.tile(3).unwrap();
        assert_eq!(
            (tile.status, tile.cell),
            (DeviceStatus::Offline, Some(Cell::new(0, -1)))
        );
        // Back under another address: same cell, same connection, no card.
        let mut moved = advert(3, Role::Member, Some(1));
        moved.addresses = vec![ip(77)];
        moved.port = 4999;
        a.see(moved);
        a.connect_client(3, true);
        assert_eq!(a.state.arrangement, placed);
        assert_eq!(a.status_of(3), Some(DeviceStatus::Connected));
        assert!(creates(&a.log[before..]).is_empty());
        assert!(!ever_waiting_for_approval(&a.log[before..], 3));
        assert_eq!(a.clients.len(), 2);

        // The host starts again with what it saved.
        let saved = last_store(&a.log)
            .and_then(|s| s.arrangement)
            .expect("arrangement saved");
        assert_eq!(saved.cells, placed);
        let mut b = restarted(&a, 1);
        assert_eq!(b.state.role(), Role::Host);
        assert_eq!(b.state.arrangement, placed);
        b.see(advert(2, Role::Member, Some(1)));
        b.see(advert(3, Role::Member, Some(1)));
        b.advance(10_000);
        assert_eq!(b.state.arrangement, placed);
        for n in [2, 3] {
            assert!(!ever_waiting_for_approval(&b.log, n));
            assert_eq!(b.status_of(n), Some(DeviceStatus::Connecting));
            b.connect_client(n, true);
            assert_eq!(b.status_of(n), Some(DeviceStatus::Connected));
        }
        assert!(creates(&b.log).is_empty());
        assert_eq!(b.clients.len(), 2);
    }
}
