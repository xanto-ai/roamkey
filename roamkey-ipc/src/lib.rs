use std::{
    collections::{HashMap, HashSet},
    env::VarError,
    fmt::Display,
    io,
    net::{IpAddr, SocketAddr},
    str::FromStr,
};
use thiserror::Error;

#[cfg(unix)]
use std::{
    env,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};

pub use input_event::{CrossingModifier, scancode};

use arrangement::Cell;
use picture::Picture;
use update::UpdateView;

pub mod arrangement;
mod connect;
mod connect_async;
pub mod group;
mod listen;
pub mod picture;
pub mod thumb;
pub mod update;

pub use group::{
    DeviceOs, DeviceStatus, DeviceTile, HostInfo, JoinPrompt, LocalIdentity, OwnerInfo,
    OwnerStatus, Role, TakeOverBlock, TakeOverFailure, TakeOverStatus,
};

pub use connect::{FrontendEventReader, FrontendRequestWriter, connect, connect_once};
pub use connect_async::{AsyncFrontendEventReader, AsyncFrontendRequestWriter, connect_async};
pub use listen::AsyncFrontendListener;

#[derive(Debug, Error)]
pub enum ConnectionError {
    #[error(transparent)]
    SocketPath(#[from] SocketPathError),
    #[error(transparent)]
    Io(#[from] io::Error),
    #[error("connection timed out")]
    Timeout,
}

#[derive(Debug, Error)]
pub enum IpcListenerCreationError {
    #[error("could not determine socket-path: `{0}`")]
    SocketPath(#[from] SocketPathError),
    #[error("service already running!")]
    AlreadyRunning,
    #[error("failed to bind roamkey socket: `{0}`")]
    Bind(io::Error),
}

#[derive(Debug, Error)]
pub enum IpcError {
    #[error("io error occurred: `{0}`")]
    Io(#[from] io::Error),
    #[error("invalid json: `{0}`")]
    Json(#[from] serde_json::Error),
    #[error(transparent)]
    Connection(#[from] ConnectionError),
    #[error(transparent)]
    Listen(#[from] IpcListenerCreationError),
}

pub const DEFAULT_PORT: u16 = 4252;

/// Cross-platform identifier for an application whose clipboard
/// should not be shared with peers. The variant captures the
/// platform-specific string the OS surfaces for "this is app X":
/// macOS bundle ID, Windows executable basename, X11 `WM_CLASS`,
/// Wayland `xdg-toplevel.app_id`. Comparison is case-insensitive
/// within the same variant; cross-variant comparisons are always
/// `false` so a `LinuxX11("Chromium")` entry does not unexpectedly
/// suppress a Mac peer's `MacBundle("org.chromium.Chromium")`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "kind", content = "value", rename_all = "snake_case")]
pub enum AppIdent {
    /// macOS bundle identifier, e.g. `com.1password.1password7`.
    MacBundle(String),
    /// Windows executable basename (lowercased), e.g.
    /// `1password.exe`.
    WindowsExe(String),
    /// X11 `WM_CLASS` instance/name (lowercased), e.g. `firefox`.
    LinuxX11(String),
    /// Wayland `xdg-toplevel.app_id` (lowercased), e.g.
    /// `org.mozilla.firefox`.
    LinuxWayland(String),
}

impl AppIdent {
    /// Case-insensitive equality within the same variant.
    pub fn matches(&self, other: &AppIdent) -> bool {
        match (self, other) {
            (AppIdent::MacBundle(a), AppIdent::MacBundle(b))
            | (AppIdent::WindowsExe(a), AppIdent::WindowsExe(b))
            | (AppIdent::LinuxX11(a), AppIdent::LinuxX11(b))
            | (AppIdent::LinuxWayland(a), AppIdent::LinuxWayland(b)) => a.eq_ignore_ascii_case(b),
            _ => false,
        }
    }

    /// Human-readable rendering: `value (kind)` so the GUI can show
    /// `1password.exe (Windows)` rather than the raw enum.
    pub fn label(&self) -> String {
        match self {
            AppIdent::MacBundle(v) => format!("{v} (macOS bundle)"),
            AppIdent::WindowsExe(v) => format!("{v} (Windows)"),
            AppIdent::LinuxX11(v) => format!("{v} (X11)"),
            AppIdent::LinuxWayland(v) => format!("{v} (Wayland)"),
        }
    }
}

/// Per-OS clipboard suppression lists. Each host machine reads and
/// writes only the field that matches its own OS (`host()` /
/// `host_mut()`); the remaining fields round-trip through
/// `config.toml` untouched, so a single config file shipped across
/// machines (dotfiles, Syncthing, …) keeps each machine's
/// suppressed-app list intact. Strings are opaque platform
/// identifiers in the section's natural shape — bundle ID for
/// macOS, exe basename for Windows, etc.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClipboardSuppression {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub macos: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub windows: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub linux_wayland: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub linux_x11: Vec<String>,
}

impl ClipboardSuppression {
    /// Borrow the host machine's slot — the only one the GUI/CLI on
    /// this device ever interacts with. On Linux the choice between
    /// `linux_wayland` and `linux_x11` is decided at runtime via
    /// `WAYLAND_DISPLAY` so a single binary serves both session
    /// types correctly.
    pub fn host(&self) -> &Vec<String> {
        match HostKind::current() {
            HostKind::MacBundle => &self.macos,
            HostKind::WindowsExe => &self.windows,
            HostKind::LinuxWayland => &self.linux_wayland,
            HostKind::LinuxX11 => &self.linux_x11,
        }
    }

    /// Mutable borrow of [`Self::host`] for add/remove operations.
    pub fn host_mut(&mut self) -> &mut Vec<String> {
        match HostKind::current() {
            HostKind::MacBundle => &mut self.macos,
            HostKind::WindowsExe => &mut self.windows,
            HostKind::LinuxWayland => &mut self.linux_wayland,
            HostKind::LinuxX11 => &mut self.linux_x11,
        }
    }

    /// True when every per-OS slot is empty — used by the config
    /// writer to drop the key entirely instead of writing an empty
    /// table on save.
    pub fn is_empty(&self) -> bool {
        self.macos.is_empty()
            && self.windows.is_empty()
            && self.linux_wayland.is_empty()
            && self.linux_x11.is_empty()
    }
}

/// The [`AppIdent`] variant that this binary's host OS produces.
/// Computed once per call (cheap) so a Wayland session that
/// starts/stops mid-process picks up the change at the next
/// suppression check.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HostKind {
    MacBundle,
    WindowsExe,
    LinuxWayland,
    LinuxX11,
}

impl HostKind {
    pub fn current() -> Self {
        #[cfg(target_os = "macos")]
        {
            HostKind::MacBundle
        }
        #[cfg(windows)]
        {
            HostKind::WindowsExe
        }
        #[cfg(all(unix, not(target_os = "macos")))]
        {
            if std::env::var_os("WAYLAND_DISPLAY")
                .map(|v| !v.is_empty())
                .unwrap_or(false)
            {
                HostKind::LinuxWayland
            } else {
                HostKind::LinuxX11
            }
        }
    }

    /// Wrap a host-OS identifier string in the matching [`AppIdent`]
    /// variant for the runtime suppression check.
    pub fn make_ident(self, value: String) -> AppIdent {
        match self {
            HostKind::MacBundle => AppIdent::MacBundle(value),
            HostKind::WindowsExe => AppIdent::WindowsExe(value),
            HostKind::LinuxWayland => AppIdent::LinuxWayland(value),
            HostKind::LinuxX11 => AppIdent::LinuxX11(value),
        }
    }

    /// Short noun used in GUI prompts ("Bundle ID", "Executable
    /// name", "WM_CLASS", …).
    pub fn entry_noun(self) -> &'static str {
        match self {
            HostKind::MacBundle => "Bundle ID",
            HostKind::WindowsExe => "Executable name",
            HostKind::LinuxWayland => "App ID",
            HostKind::LinuxX11 => "WM_CLASS",
        }
    }

    /// Placeholder shown inside the GUI's add-an-app text field.
    pub fn placeholder(self) -> &'static str {
        match self {
            HostKind::MacBundle => "e.g. com.1password.1password7",
            HostKind::WindowsExe => "e.g. 1Password.exe",
            HostKind::LinuxWayland => "e.g. org.keepassxc.KeePassXC",
            HostKind::LinuxX11 => "e.g. KeePassXC",
        }
    }
}

/// Convenience: wrap `value` in the host-OS [`AppIdent`] variant.
/// Equivalent to `HostKind::current().make_ident(value)`.
pub fn host_app_ident(value: String) -> AppIdent {
    HostKind::current().make_ident(value)
}

#[derive(Debug, Default, Eq, Hash, PartialEq, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Position {
    #[default]
    Left,
    Right,
    Top,
    Bottom,
}

impl Position {
    pub fn opposite(&self) -> Self {
        match self {
            Position::Left => Position::Right,
            Position::Right => Position::Left,
            Position::Top => Position::Bottom,
            Position::Bottom => Position::Top,
        }
    }
}

#[derive(Debug, Error)]
#[error("not a valid position: {pos}")]
pub struct PositionParseError {
    pos: String,
}

impl FromStr for Position {
    type Err = PositionParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "left" => Ok(Self::Left),
            "right" => Ok(Self::Right),
            "top" => Ok(Self::Top),
            "bottom" => Ok(Self::Bottom),
            _ => Err(PositionParseError { pos: s.into() }),
        }
    }
}

impl Display for Position {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                Position::Left => "left",
                Position::Right => "right",
                Position::Top => "top",
                Position::Bottom => "bottom",
            }
        )
    }
}

impl TryFrom<&str> for Position {
    type Error = ();

    fn try_from(s: &str) -> Result<Self, Self::Error> {
        match s {
            "left" => Ok(Position::Left),
            "right" => Ok(Position::Right),
            "top" => Ok(Position::Top),
            "bottom" => Ok(Position::Bottom),
            _ => Err(()),
        }
    }
}

/// Base outbound-connection policy for a peer. Portable — it applies
/// on every network, and is the fallback whenever the current network
/// has no explicit lock in [`ClientConfig::network_locks`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ConnectionMode {
    /// Race every candidate address; first DTLS handshake wins
    /// (biased toward the mDNS-advertised primary interface). The
    /// historical behavior — predictable and never auto-switches,
    /// but doesn't account for measured latency.
    Auto,
    /// Prefer the lowest-latency reachable candidate and stay on it
    /// (sticky). Only re-evaluates when the active path dies or
    /// another candidate is *sustainedly and substantially* faster.
    /// The default: for latency-sensitive input it's a strict
    /// improvement on Auto, and portable (no hand-pinned IPs).
    #[default]
    Fastest,
}

/// Physical kind of the network interface an address lives on, as
/// classified by the *advertising* peer (interface type is invisible
/// from L3, so the peer publishes it via mDNS TXT). Used purely for a
/// human-readable label in the address picker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum IfaceKind {
    /// Ethernet / wired.
    Wired,
    /// Wi-Fi (802.11).
    WiFi,
    /// Anything else — VPN/tunnel, cellular, bridge, unknown.
    Other,
}

#[derive(Debug, Eq, PartialEq, Clone, Serialize, Deserialize)]
pub struct ClientConfig {
    /// hostname of this client
    pub hostname: Option<String>,
    /// fix ips, determined by the user
    pub fix_ips: Vec<IpAddr>,
    /// both active_addr and addrs can be None / empty so port needs to be stored seperately
    pub port: u16,
    /// position of a client on screen
    pub pos: Position,
    /// enter hook
    pub cmd: Option<String>,
    /// Base connection policy (see [`ConnectionMode`]). Used on any
    /// network without an explicit per-network lock. Defaults to
    /// `Auto`.
    #[serde(default)]
    pub mode: ConnectionMode,
    /// Per-network address locks for a multi-homed peer, keyed by an
    /// opaque network fingerprint (default-gateway MAC, or a subnet
    /// fallback — see the daemon's `network` module). When the
    /// machine is on a network present in this map, the dialer
    /// connects *only* to the mapped IP — the lever to stop a
    /// dual-homed peer from flapping, scoped so it doesn't break
    /// connectivity on other networks (a different LAN simply isn't
    /// in the map → falls back to `mode`). Sticky: a locked address
    /// that goes unreachable does *not* silently fail over. Empty in
    /// legacy configs and by default.
    #[serde(default)]
    pub network_locks: HashMap<String, IpAddr>,
    /// Whether changes to this device's clipboard should be
    /// propagated to this peer. Per-pair gate on the *send* side;
    /// the receiving peer's `IncomingPeerConfig::clipboard_receive`
    /// is the matching gate on the receive side. Both must be true
    /// for clipboard text to flow. Defaults to `false` — clipboard
    /// is a meaningfully different trust scope than mouse/keyboard.
    #[serde(default)]
    pub clipboard_send: bool,
    /// Whether clipboard text this client sends back over our outgoing
    /// connection should be applied to the local clipboard (and fanned
    /// out to our other peers). Receive-side gate for the reverse
    /// direction; the client's `IncomingPeerConfig::clipboard_send` is
    /// the matching send-side gate. Lets a controlled device share its
    /// clipboard without also configuring this device as a client.
    /// Defaults to `false`.
    #[serde(default)]
    pub clipboard_receive: bool,
    /// Whether files (drag-and-drop and copied files) may be sent to
    /// this peer. Independent of [`Self::clipboard_send`], which only
    /// gates clipboard text. In `config.toml` an absent key inherits
    /// `clipboard_send` (files used to follow the clipboard gate); the
    /// IPC wire format simply defaults to `false`.
    #[serde(default)]
    pub file_send: bool,
    /// Whether files offered by this peer over our outgoing connection
    /// may be received. Receive-side counterpart of [`Self::file_send`];
    /// independent of [`Self::clipboard_receive`].
    #[serde(default)]
    pub file_receive: bool,
    /// On a macOS sender, translate this outgoing peer's Command keys
    /// into the corresponding Control keys. This is a one-way alias,
    /// not a swap: physical Control remains Control. Defaults to
    /// `false` so existing peers keep their current modifier mapping.
    #[serde(default)]
    pub command_as_ctrl: bool,
    /// When true, the pointer may enter this outgoing client only while
    /// [`Self::crossing_modifier`] is physically held. Default-off preserves
    /// the historical automatic edge crossing for existing configurations.
    #[serde(default)]
    pub require_crossing_modifier: bool,
    /// Modifier family used by [`Self::require_crossing_modifier`]. Stored
    /// separately so turning the requirement off and back on remembers the
    /// user's selection.
    #[serde(default)]
    pub crossing_modifier: CrossingModifier,
    /// Certificate fingerprint the peer is expected to present. Always
    /// set on connections created by discovery; recorded on a legacy
    /// manual connection once it is recognized. `None` (the default,
    /// and every legacy connection) means the peer is not verified.
    #[serde(default)]
    pub fingerprint: Option<String>,
    /// Created automatically by discovery (as opposed to added by the
    /// user). Defaults to `false`.
    #[serde(default)]
    pub managed: bool,
    /// Sharing data with this computer is allowed: the pointer has
    /// entered it at least once, or the connection was created after
    /// the user added it on the host (so it starts out `true`).
    /// Only meaningful for [`Self::managed`] connections: until it is
    /// set, no clipboard text or files flow over them in either
    /// direction (an advertisement is unauthenticated, so a connection
    /// created from one before the allow step existed is trusted with
    /// data only after the user moved into it). Manual connections
    /// ignore it. Defaults to `false` and is left out of the JSON while
    /// false, so existing messages keep their form.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub entered: bool,
}

impl Default for ClientConfig {
    fn default() -> Self {
        Self {
            port: DEFAULT_PORT,
            hostname: Default::default(),
            fix_ips: Default::default(),
            pos: Default::default(),
            cmd: None,
            mode: ConnectionMode::default(),
            network_locks: HashMap::new(),
            clipboard_send: false,
            clipboard_receive: false,
            file_send: false,
            file_receive: false,
            command_as_ctrl: false,
            require_crossing_modifier: false,
            crossing_modifier: CrossingModifier::default(),
            fingerprint: None,
            managed: false,
            entered: false,
        }
    }
}

impl ClientConfig {
    /// Initial value for a connection the user (or discovery) creates
    /// now: clipboard and file sharing on in both directions. `Default`
    /// deliberately stays all-off because legacy configs rely on it.
    pub fn new_connection() -> Self {
        Self {
            clipboard_send: true,
            clipboard_receive: true,
            file_send: true,
            file_receive: true,
            ..Self::default()
        }
    }

    /// Clipboard and file sharing with this connection waits for the
    /// first entry (see [`Self::entered`]).
    pub fn awaits_first_entry(&self) -> bool {
        self.managed && !self.entered
    }
}

pub type ClientHandle = u64;

/// Per-incoming-peer settings, keyed on the peer's TLS certificate
/// fingerprint in `Config::authorized_fingerprints`. Holds the
/// human-readable description plus receive-side post-processing
/// preferences applied to events forwarded from this peer.
///
/// Wire format is forward-compatible: legacy configs that store a
/// bare string per fingerprint deserialize as
/// `IncomingPeerConfig { description: <string>, .. defaults }`. The
/// custom `Deserialize` impl handles both shapes so users upgrading
/// from older versions don't lose their authorizations.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct IncomingPeerConfig {
    pub description: String,
    /// Sign-flip scroll deltas before injection. Mirrors the
    /// libinput natural-scroll concept, but applies only to
    /// virtual-pointer events forwarded from this specific peer
    /// (which bypass libinput entirely on Wayland).
    pub natural_scroll: bool,
    /// Linear multiplier applied to motion deltas before injection.
    /// 1.0 = passthrough. Useful when senders capture motion at
    /// different scales (e.g. a Mac trackpad's small floating-point
    /// deltas vs a Windows high-DPI mouse's count deltas).
    pub mouse_sensitivity: f64,
    /// Most recent IP this peer connected from. Stored as a plain
    /// string (no port) so reconnects from the same machine on a
    /// new ephemeral port don't churn the value. Persists across
    /// daemon restarts so the GUI has something to show even when
    /// the peer is currently offline.
    pub last_addr: Option<String>,
    /// mDNS-resolved hostname for `last_addr` at the time of last
    /// connect, recovered from the discovery layer's
    /// `hostname → ip` cache. `None` if discovery wasn't running
    /// on either side or the peer's mDNS record didn't match the
    /// IP it connected from.
    pub last_hostname: Option<String>,
    /// Whether clipboard text propagated by this peer should be
    /// applied to the local clipboard. Per-pair gate on the
    /// *receive* side; the sending peer's
    /// `ClientConfig::clipboard_send` is the matching gate on the
    /// send side. Both must be true for clipboard text to flow.
    /// Defaults to `false`.
    pub clipboard_receive: bool,
    /// Whether changes to this device's clipboard should be sent back
    /// to this peer over its incoming connection. Send-side gate for the
    /// reverse direction; the peer's `ClientConfig::clipboard_receive`
    /// is the matching receive-side gate. Defaults to `false`.
    pub clipboard_send: bool,
    /// Whether files offered by this peer may be received. Independent
    /// of [`Self::clipboard_receive`]; when absent from a stored entry it
    /// inherits `clipboard_receive` (files used to follow that gate).
    pub file_receive: bool,
    /// Whether files may be sent back to this peer over its incoming
    /// connection. Independent of [`Self::clipboard_send`]; when absent
    /// from a stored entry it inherits `clipboard_send`.
    pub file_send: bool,
}

impl Default for IncomingPeerConfig {
    fn default() -> Self {
        Self {
            description: String::new(),
            natural_scroll: false,
            mouse_sensitivity: 1.0,
            last_addr: None,
            last_hostname: None,
            clipboard_receive: false,
            clipboard_send: false,
            file_receive: false,
            file_send: false,
        }
    }
}

impl IncomingPeerConfig {
    /// Initial value for a peer the user authorizes now: clipboard and
    /// file sharing on in both directions. `Default` deliberately stays
    /// all-off because the legacy deserialization paths rely on it.
    pub fn new_authorized(description: String) -> Self {
        Self {
            description,
            clipboard_receive: true,
            clipboard_send: true,
            file_receive: true,
            file_send: true,
            ..Self::default()
        }
    }
}

impl<'de> Deserialize<'de> for IncomingPeerConfig {
    fn deserialize<D: serde::Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
        // Legacy: a bare string is just the description.
        // Current: a struct with description + post-processing fields.
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Repr {
            Legacy(String),
            Full {
                description: String,
                #[serde(default)]
                natural_scroll: bool,
                #[serde(default = "default_sensitivity")]
                mouse_sensitivity: f64,
                #[serde(default)]
                last_addr: Option<String>,
                #[serde(default)]
                last_hostname: Option<String>,
                #[serde(default)]
                clipboard_receive: bool,
                #[serde(default)]
                clipboard_send: bool,
                // Absent in entries written before file sharing had its
                // own gates; inherit the clipboard gate of the same entry.
                #[serde(default)]
                file_receive: Option<bool>,
                #[serde(default)]
                file_send: Option<bool>,
            },
        }
        fn default_sensitivity() -> f64 {
            1.0
        }
        Ok(match Repr::deserialize(de)? {
            Repr::Legacy(description) => Self {
                description,
                ..Self::default()
            },
            Repr::Full {
                description,
                natural_scroll,
                mouse_sensitivity,
                last_addr,
                last_hostname,
                clipboard_receive,
                clipboard_send,
                file_receive,
                file_send,
            } => Self {
                description,
                natural_scroll,
                mouse_sensitivity,
                last_addr,
                last_hostname,
                clipboard_receive,
                clipboard_send,
                file_receive: file_receive.unwrap_or(clipboard_receive),
                file_send: file_send.unwrap_or(clipboard_send),
            },
        })
    }
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct ClientState {
    /// events should be sent to and received from the client
    pub active: bool,
    /// `active` address of the client, used to send data to.
    /// This should generally be the socket address where data
    /// was last received from.
    pub active_addr: Option<SocketAddr>,
    /// tracks whether or not the client is available for emulation
    pub alive: bool,
    /// ips from dns
    pub dns_ips: Vec<IpAddr>,
    /// Addresses learned from the peer's mDNS service advertisement
    /// (it publishes every interface's address, so a dual-homed peer
    /// surfaces all of them without the user pinning anything). Folded
    /// into [`Self::ips`] alongside `fix_ips`/`dns_ips`.
    #[serde(default)]
    pub discovered_ips: Vec<IpAddr>,
    /// all ip addresses associated with a particular client
    /// e.g. Laptops usually have at least an ethernet and a wifi port
    /// which have different ip addresses
    pub ips: HashSet<IpAddr>,
    /// Per-address interface kind (Wired/Wi-Fi/Other) as advertised by
    /// the peer over mDNS TXT. Display-only: drives the label next to
    /// each address in the picker. Absent for peers that don't
    /// advertise it (older builds, mDNS off).
    #[serde(default)]
    pub interfaces: HashMap<IpAddr, IfaceKind>,
    /// The lock that applies on the machine's *current* network,
    /// resolved by the daemon from [`ClientConfig::network_locks`].
    /// `Some` means the dialer is pinned to this IP here; `None` means
    /// the base [`ClientConfig::mode`] is in effect. Exposed so the
    /// GUI can show which address (if any) is pinned on this network.
    #[serde(default)]
    pub active_lock: Option<IpAddr>,
    /// Most-recent round-trip latency probe per candidate address, in
    /// microseconds. Surfaced in the GUI next to each address so the
    /// user can pick which interface to lock on a multi-homed peer.
    /// A value of `Some(us)` is a reachable address measured at `us`
    /// microseconds; `None` is an address whose last probe timed out
    /// or was unreachable; an *absent* key means "not probed yet".
    /// Populated by the daemon's background latency prober; defaults
    /// to empty and is never persisted (live runtime state only).
    #[serde(default)]
    pub latencies: HashMap<IpAddr, Option<u32>>,
    /// client has pressed keys
    pub has_pressed_keys: bool,
    /// dns resolving in progress
    pub resolving: bool,
    /// Peer's build short commit hash from the [`Hello`] proto
    /// event. `None` means we haven't received a Hello yet — either
    /// the connection is fresh, or the peer is on an older build
    /// that predates the Hello event. The frontend uses this to
    /// soft-warn on version mismatch.
    pub peer_commit: Option<[u8; 8]>,
    /// Whether the peer can take part in file transfer (drag-and-drop
    /// and file paste), as derived by the daemon from the peer's
    /// capabilities. `None` while not connected or before the
    /// handshake completed. Runtime state only, never persisted.
    #[serde(default)]
    pub file_transfer_supported: Option<bool>,
}

/// Receiver-side view of a remote host's input availability. `Locked` and
/// `Unlocked` are authenticated, peer-confirmed states. `Unavailable` is a
/// local connection fact and must never be presented as confirmation that it
/// is safe to type a password.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RemoteHostState {
    Locked,
    Unlocked,
    Unavailable,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum FrontendEvent {
    /// a client was created
    Created(ClientHandle, ClientConfig, ClientState),
    /// no such client
    NoSuchClient(ClientHandle),
    /// state changed
    State(ClientHandle, ClientConfig, ClientState),
    /// the client was deleted
    Deleted(ClientHandle),
    /// new port, reason of failure (if failed)
    PortChanged(u16, Option<String>),
    /// list of all clients, used for initial state synchronization
    Enumerate(Vec<(ClientHandle, ClientConfig, ClientState)>),
    /// an error occurred
    Error(String),
    /// capture status
    CaptureStatus(Status),
    /// emulation status
    EmulationStatus(Status),
    /// authorized public key fingerprints have been updated.
    /// The map's value carries each peer's per-pair receive-side
    /// post-processing preferences alongside its description.
    AuthorizedUpdated(HashMap<String, IncomingPeerConfig>),
    /// public key fingerprint of this device
    PublicKeyFingerprint(String),
    /// new device connected
    DeviceConnected {
        addr: SocketAddr,
        fingerprint: String,
    },
    /// incoming device entered the screen
    DeviceEntered {
        fingerprint: String,
        addr: SocketAddr,
        pos: Position,
    },
    /// incoming disconnected
    IncomingDisconnected(SocketAddr),
    /// Authenticated lock-recovery status for a remote host. The frontend
    /// presents guidance only; it never accepts or transports a password.
    RemoteHostState {
        fingerprint: String,
        addr: SocketAddr,
        state: RemoteHostState,
    },
    /// failed connection attempt (approval for fingerprint required)
    ConnectionAttempt { fingerprint: String },
    /// pixel threshold for the wall-press auto-release fallback.
    /// 0 means disabled.
    ReleaseThreshold(u32),
    /// Modifier+key chord that, when held, releases the captured
    /// cursor back to this host. Linux scancodes so the daemon can
    /// match against its in-flight key state without a key-table
    /// round-trip.
    ReleaseBind(Vec<scancode::Linux>),
    /// whether mDNS-SD discovery is on. When true, roamkey
    /// advertises a `_roamkey._udp.local.` Bonjour service whose
    /// TXT record's `primary=` field hints at the OS-preferred
    /// interface (Mac service order / Linux default route), so
    /// peers can bias their connection attempts toward the right
    /// interface on multi-homed hosts.
    MdnsDiscovery(bool),
    /// Snapshot of the host-OS clipboard-suppression list. Pushed
    /// on Sync and after every Add/Remove so the GUI never has to
    /// query. The strings are opaque platform identifiers in the
    /// host's natural shape — bundle ID on macOS, exe basename on
    /// Windows, `xdg-toplevel.app_id` on Wayland, `WM_CLASS` on
    /// X11. Other-OS sections in `config.toml` are intentionally
    /// not surfaced — you edit those by sitting in front of that
    /// machine.
    SuppressedAppsUpdated(Vec<String>),
    /// Reply to [`FrontendRequest::ListRunningApps`]: best-effort
    /// list of apps currently running on this device. Empty when
    /// enumeration isn't reachable (no compositor support, missing
    /// permissions, transient race).
    RunningApps(Vec<RunningApp>),
    /// Whether RoamKey is registered to start at login (the
    /// `launch_at_login` setting). Sent on Sync and after
    /// [`FrontendRequest::SetLaunchAtLogin`].
    LaunchAtLogin(bool),
    /// Whether this device supports file transfer at all. Sent on Sync.
    LocalFileTransfer(bool),
    /// Whether an incoming peer supports file transfer. Sent when the
    /// peer completes its handshake (`Some`) and once more with `None`
    /// when it disconnects.
    IncomingPeerFileTransfer {
        fingerprint: String,
        supported: Option<bool>,
    },
    /// Something the user tried (or a peer did) around file transfer
    /// that cannot work on the devices involved.
    FileTransferNotice(FileTransferNotice),
    /// V01: name, LAN address and identity of this computer. Sent on
    /// Sync and whenever the name or address changes.
    LocalIdentity(LocalIdentity),
    /// V02: current role and, on a member, the host it belongs to.
    /// Sent on Sync and whenever the role, the owner or the owner's
    /// status changes.
    Role {
        role: Role,
        owner: Option<OwnerInfo>,
    },
    /// V03: hosts seen nearby and the decision pending for the user.
    /// Sent on Sync and on every change. Always empty on a host.
    NearbyHosts {
        hosts: Vec<HostInfo>,
        prompt: JoinPrompt,
    },
    /// V04: the host's device list. Sent on Sync and on every change.
    /// Always empty when this computer is not the host.
    Devices(Vec<DeviceTile>),
    /// V05: a discovery round started.
    DiscoveryStarted,
    /// V06: a discovery round finished, with the number of computers
    /// that appeared during it.
    DiscoveryFinished {
        new_devices: u32,
        /// How many of `new_devices` are still waiting for the user to
        /// allow them ([`DeviceStatus::WaitingApproval`]) when the round
        /// ends; never more than `new_devices`. Missing in messages from
        /// older daemons, which read as 0.
        #[serde(default)]
        awaiting_approval: u32,
    },
    /// V07: the "ask before joining a host" setting. Sent on Sync and
    /// after [`FrontendRequest::SetRequireJoinConfirm`].
    RequireJoinConfirm(bool),
    /// V08: the host asked this computer to identify itself: show `name`
    /// on this screen for `secs` seconds. One-off; not repeated on Sync.
    Identify { name: String, secs: u8 },
    /// V09: whether this member can take over as host. Sent on Sync (on a
    /// member) and whenever it changes.
    TakeOver(TakeOverStatus),
    /// V10: [`FrontendRequest::ArrangeStep`] found no place in that
    /// direction for `key`. One-off; not repeated on Sync.
    ArrangeRejected { key: String },
    /// V11: a desktop notification text (already filled in) for the frontend
    /// to show on platforms where the daemon cannot (Windows, Linux). One-off; not
    /// repeated on Sync.
    DesktopNotice(String),
    /// V12: the stored `ui_language` setting, a language code; `None` means
    /// following the system. Sent on Sync and in reply to
    /// [`FrontendRequest::SetUiLanguage`], where it is the old value if the
    /// new one could not be saved.
    UiLanguage {
        language: Option<String>,
        /// Whether this is the reply, not a Sync.
        answer: bool,
    },
    /// V13: the wallpaper picture of the computer with this certificate
    /// `fingerprint` (the local one for this computer's own). `None` means
    /// there is no picture, so its tile falls back to the colour blocks or
    /// the gradient. Sent on Sync, one per picture at hand, and whenever
    /// one changes. Private: neither logged nor written to disk.
    WallpaperPicture {
        fingerprint: String,
        picture: Option<Picture>,
    },
    /// Everything about new versions (U04). Sent on Sync and on every change.
    Update(Box<UpdateView>),
    /// RoamKey is about to be replaced: close at once, without asking.
    QuitForUpdate,
}

/// Payload of [`FrontendEvent::FileTransferNotice`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum FileTransferNotice {
    /// Files were dragged towards a peer that does not support file
    /// transfer. `peer` is the peer's display name.
    PeerUnsupported { peer: String },
    /// A peer copied files but this device cannot receive them.
    /// `source` is the display name of the peer that copied them. Sent
    /// once per offer.
    LocalUnsupported { source: String },
}

/// One running-app candidate for the suppression-list picker. The
/// `identifier` is the host-OS string the runtime suppression check
/// compares against (bundle ID on macOS, exe basename on Windows,
/// `xdg-toplevel.app_id` on Wayland, `WM_CLASS` on X11). The
/// `display_name` is what we show in the dropdown — usually the
/// app's localized name on macOS, or just the identifier on
/// platforms where there's no separate user-facing label.
/// `icon_png` is an optional PNG-encoded icon (~32×32) the GUI can
/// render alongside the name; `None` on platforms where icon
/// extraction isn't implemented or when the OS reports no icon.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunningApp {
    pub display_name: String,
    pub identifier: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon_png: Option<Vec<u8>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum FrontendRequest {
    /// activate/deactivate client
    Activate(ClientHandle, bool),
    /// add a new client
    Create,
    /// change the listen port (recreate udp listener)
    ChangePort(u16),
    /// remove a client
    Delete(ClientHandle),
    /// request an enumeration of all clients
    Enumerate(),
    /// resolve dns
    ResolveDns(ClientHandle),
    /// update hostname
    UpdateHostname(ClientHandle, Option<String>),
    /// update port
    UpdatePort(ClientHandle, u16),
    /// update position
    UpdatePosition(ClientHandle, Position),
    /// update fix-ips
    UpdateFixIps(ClientHandle, Vec<IpAddr>),
    /// request reenabling input capture
    EnableCapture,
    /// request reenabling input emulation
    EnableEmulation,
    /// synchronize all state
    Sync,
    /// authorize fingerprint (description, fingerprint)
    AuthorizeKey(String, String),
    /// remove fingerprint (fingerprint)
    RemoveAuthorizedKey(String),
    /// change the hook command
    UpdateEnterHook(u64, Option<String>),
    /// save config file
    SaveConfiguration,
    /// set the wall-press auto-release pixel threshold (0 = disabled)
    SetReleaseThreshold(u32),
    /// set the modifier+key chord that releases captured input. Empty
    /// vec restores the built-in default (Ctrl+Shift+Alt+Meta).
    SetReleaseBind(Vec<scancode::Linux>),
    /// set whether forwarded scroll events from a specific
    /// authorized peer should be sign-inverted on injection.
    /// Keyed on the peer's TLS certificate fingerprint.
    SetIncomingPeerNaturalScroll(String, bool),
    /// set the linear motion-sensitivity multiplier for events
    /// forwarded from a specific authorized peer. 1.0 = passthrough.
    /// Keyed on the peer's TLS certificate fingerprint.
    SetIncomingPeerSensitivity(String, f64),
    /// turn mDNS-SD discovery on or off
    SetMdnsDiscovery(bool),
    /// Toggle whether clipboard changes on this device propagate to
    /// the given outgoing client. Per-pair send-side gate.
    SetClientClipboardSend(ClientHandle, bool),
    /// Toggle whether clipboard text sent back by the given outgoing
    /// client is applied locally. Per-pair receive-side gate for the
    /// reverse direction.
    SetClientClipboardReceive(ClientHandle, bool),
    /// On a macOS sender, toggle the one-way Command-to-Control alias
    /// for the given outgoing client.
    SetClientCommandAsCtrl(ClientHandle, bool),
    /// Toggle whether crossing into an outgoing client requires its selected
    /// modifier to be held.
    SetClientRequireCrossingModifier(ClientHandle, bool),
    /// Select the modifier family that gates crossing into an outgoing
    /// client.
    SetClientCrossingModifier(ClientHandle, CrossingModifier),
    /// Set the base connection policy ([`ConnectionMode`]) for a
    /// client, and clear any explicit lock on the *current* network
    /// (so picking "Auto"/"Fastest" in the GUI releases a pin set
    /// here). Other networks' locks are untouched.
    SetConnectionMode(ClientHandle, ConnectionMode),
    /// Pin the outbound address to `ip` on the machine's *current*
    /// network. The daemon computes the network fingerprint, so the
    /// GUI only sends the chosen IP. Numeric only (never a hostname)
    /// so re-resolution can't repoint the lock. Persisted; sticky.
    SetNetworkLock(ClientHandle, IpAddr),
    /// Toggle whether clipboard text from the given authorized peer
    /// is applied to this device's clipboard. Per-pair receive-side
    /// gate, keyed on the peer's TLS certificate fingerprint.
    SetIncomingPeerClipboardReceive(String, bool),
    /// Toggle whether this device's clipboard changes are sent back to
    /// the given authorized peer over its incoming connection. Per-pair
    /// send-side gate for the reverse direction, keyed on the peer's
    /// TLS certificate fingerprint.
    SetIncomingPeerClipboardSend(String, bool),
    /// Add a host-OS app identifier to the clipboard suppression
    /// list — that app's clipboard contents will never be
    /// broadcast to peers. The kind is implicit from the OS the
    /// daemon is running on (see [`host_app_ident`]). Idempotent.
    AddSuppressedApp(String),
    /// Remove a host-OS app identifier from the clipboard
    /// suppression list. Idempotent.
    RemoveSuppressedApp(String),
    /// Ask the daemon to enumerate currently-running apps so the
    /// "From running apps" tab in the suppression-list modal can be
    /// populated. The daemon replies with a
    /// [`FrontendEvent::RunningApps`].
    ListRunningApps,
    /// Toggle whether files may be sent to the given outgoing client.
    SetClientFileSend(ClientHandle, bool),
    /// Toggle whether files offered by the given outgoing client over
    /// our connection may be received.
    SetClientFileReceive(ClientHandle, bool),
    /// Toggle whether files may be sent back to the given authorized
    /// peer, keyed on its TLS certificate fingerprint.
    SetIncomingPeerFileSend(String, bool),
    /// Toggle whether files offered by the given authorized peer may be
    /// received, keyed on its TLS certificate fingerprint.
    SetIncomingPeerFileReceive(String, bool),
    /// Turn starting RoamKey at login on or off. The daemon replies
    /// with [`FrontendEvent::LaunchAtLogin`].
    SetLaunchAtLogin(bool),
    /// Q01: make this computer the host and start a discovery round.
    BecomeHost,
    /// Q02: stop being the host and return to standby.
    ExitHost,
    /// Q03: start another discovery round (host only).
    Discover,
    /// Q04: join (or reconnect to) the host with this certificate
    /// fingerprint.
    JoinHost(String),
    /// Q05: do not join the host with this fingerprint; it is not
    /// asked about again while the daemon runs.
    DeclineHost(String),
    /// Q06: disconnect from the host this computer belongs to.
    DisconnectFromHost,
    /// Q07: turn "ask before joining a host" on or off.
    SetRequireJoinConfirm(bool),
    /// Q14: allow the computer with this certificate fingerprint to be
    /// connected by this host. Only takes effect for a computer the
    /// host currently lists as [`DeviceStatus::WaitingApproval`];
    /// anything else is logged and ignored.
    AllowDevice(String),
    /// Q15: ignore the computer with this certificate fingerprint until
    /// the next discovery round or "make this the host". Only takes
    /// effect for a computer the host currently lists as
    /// [`DeviceStatus::WaitingApproval`]; anything else is logged and
    /// ignored.
    IgnoreDevice(String),
    /// Q17: the user dragged the card of the computer with this
    /// certificate fingerprint into the arrangement: allow it like Q14,
    /// but place it as the drop says instead of automatically (`cell` and
    /// `push` as in Q09; `Arrangement::apply_entry`, which replaces a
    /// target that does not fit the daemon's arrangement). Only takes
    /// effect for a computer the host currently lists as
    /// [`DeviceStatus::WaitingApproval`]; anything else is logged and
    /// ignored. `push` is omitted from the JSON when `None`.
    AllowDeviceAt {
        fingerprint: String,
        cell: Cell,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        push: Option<Position>,
    },
    /// Q09: the user dropped the tile `key` (the host's own included) on
    /// `cell` of the arrangement. The daemon re-checks the cell against
    /// the drop candidates and replies with V04. `push` is set when the
    /// tile was dropped between two computers: the one on `cell` and the
    /// run behind it towards `push` make room (`Arrangement::apply_target`);
    /// an illegal `push` is dropped. Omitted from the JSON when `None`, so
    /// a plain drop serialises exactly as before.
    ArrangeDrop {
        key: String,
        cell: Cell,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        push: Option<Position>,
    },
    /// Q10: move the tile `key` one step towards `dir` (arrow keys or the
    /// tile menu). Replies with V04, or V10 when there is no place.
    ArrangeStep { key: String, dir: Position },
    /// Q11: remove the computer `key` from the arrangement; it goes back
    /// to its home screen until the next discovery round.
    RemoveDevice { key: String },
    /// Q12: ask the computer `key` to show its name on its screen.
    IdentifyDevice { key: String },
    /// Q13: on a member, make this computer the host instead of the one
    /// it belongs to. Progress is reported with V09.
    TakeOverHost,
    /// Q16: the user picked the language of the interface, a language code;
    /// `None` means following the system. Answered with exactly one
    /// [`FrontendEvent::UiLanguage`] with `answer` set.
    SetUiLanguage(Option<String>),
    /// Look for a new version now (U04). Answered with
    /// [`FrontendEvent::Update`].
    CheckForUpdate,
    /// Update this computer and the ones it controls to `version`, the one the
    /// user was shown.
    StartUpdate { version: String },
    /// Have the computers that are not ready try again.
    RetryUpdate,
    /// Go on without the computers that are not ready.
    UpdateWithoutFailed,
    /// Stop the update; possible until the installation starts.
    CancelUpdate,
    /// Do not remind the user of this version again.
    SkipUpdate { version: String },
    /// Turn looking for new versions by itself on or off.
    SetUpdateCheck(bool),
    /// The user has seen the results of the last update.
    DismissUpdateResult,
    /// A window that is visible shows that `version` is available, so no
    /// system notification is needed for it.
    UpdateSeen { version: String },
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum Status {
    #[default]
    Disabled,
    Enabled,
}

impl From<Status> for bool {
    fn from(status: Status) -> Self {
        match status {
            Status::Enabled => true,
            Status::Disabled => false,
        }
    }
}

#[cfg(unix)]
const ROAMKEY_SOCKET_NAME: &str = "roamkey-socket.sock";

#[derive(Debug, Error)]
pub enum SocketPathError {
    #[error("could not determine $XDG_RUNTIME_DIR: `{0}`")]
    XdgRuntimeDirNotFound(VarError),
    #[error("could not determine $HOME: `{0}`")]
    HomeDirNotFound(VarError),
}

#[cfg(all(unix, not(target_os = "macos")))]
pub fn default_socket_path() -> Result<PathBuf, SocketPathError> {
    let xdg_runtime_dir =
        env::var("XDG_RUNTIME_DIR").map_err(SocketPathError::XdgRuntimeDirNotFound)?;
    Ok(Path::new(xdg_runtime_dir.as_str()).join(ROAMKEY_SOCKET_NAME))
}

#[cfg(all(unix, target_os = "macos"))]
pub fn default_socket_path() -> Result<PathBuf, SocketPathError> {
    let home = env::var("HOME").map_err(SocketPathError::HomeDirNotFound)?;
    Ok(Path::new(home.as_str())
        .join("Library")
        .join("Caches")
        .join(ROAMKEY_SOCKET_NAME))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_ident_matches_within_variant_case_insensitive() {
        let entry = AppIdent::WindowsExe("1Password.exe".into());
        let detected = AppIdent::WindowsExe("1password.exe".into());
        assert!(entry.matches(&detected));
        assert!(detected.matches(&entry));
    }

    #[test]
    fn app_ident_matches_rejects_value_mismatch() {
        let a = AppIdent::LinuxX11("firefox".into());
        let b = AppIdent::LinuxX11("chromium".into());
        assert!(!a.matches(&b));
    }

    #[test]
    fn app_ident_matches_rejects_cross_variant() {
        // A Mac entry for `org.mozilla.firefox` must NOT suppress a
        // Linux peer that reports `firefox` as its WM_CLASS — same
        // semantic app, different platform identifiers, and the
        // suppression list lives on the device that captures the
        // clipboard, not the device that displays the window.
        let mac = AppIdent::MacBundle("org.mozilla.firefox".into());
        let linux = AppIdent::LinuxX11("firefox".into());
        assert!(!mac.matches(&linux));
    }

    #[test]
    fn app_ident_serde_round_trip_json() {
        let cases = [
            AppIdent::MacBundle("com.1password.1password7".into()),
            AppIdent::WindowsExe("1password.exe".into()),
            AppIdent::LinuxX11("firefox".into()),
            AppIdent::LinuxWayland("org.mozilla.firefox".into()),
        ];
        for original in cases {
            let s = serde_json::to_string(&original).expect("encode");
            let decoded: AppIdent = serde_json::from_str(&s).expect("decode");
            assert_eq!(original, decoded, "round-trip mismatch: {s}");
        }
    }

    #[test]
    fn app_ident_serde_kind_tag_is_snake_case() {
        // Pin the tag rendering — config.toml + IPC consumers depend
        // on these strings, so an accidental rename in a serde
        // attribute would silently break legacy configs.
        let mac = AppIdent::MacBundle("x".into());
        assert_eq!(
            serde_json::to_string(&mac).unwrap(),
            r#"{"kind":"mac_bundle","value":"x"}"#
        );
        let exe = AppIdent::WindowsExe("y".into());
        assert_eq!(
            serde_json::to_string(&exe).unwrap(),
            r#"{"kind":"windows_exe","value":"y"}"#
        );
        let x11 = AppIdent::LinuxX11("z".into());
        assert_eq!(
            serde_json::to_string(&x11).unwrap(),
            r#"{"kind":"linux_x11","value":"z"}"#
        );
        let wl = AppIdent::LinuxWayland("w".into());
        assert_eq!(
            serde_json::to_string(&wl).unwrap(),
            r#"{"kind":"linux_wayland","value":"w"}"#
        );
    }

    #[test]
    fn app_ident_label_includes_platform() {
        assert!(
            AppIdent::MacBundle("com.x.y".into())
                .label()
                .contains("macOS bundle")
        );
        assert!(
            AppIdent::WindowsExe("z.exe".into())
                .label()
                .contains("Windows")
        );
        assert!(AppIdent::LinuxX11("z".into()).label().contains("X11"));
        assert!(
            AppIdent::LinuxWayland("z".into())
                .label()
                .contains("Wayland")
        );
    }

    #[test]
    fn incoming_peer_legacy_string_deserializes() {
        // Configs from before the per-pair scroll/sensitivity work
        // store each authorized peer as a bare description string.
        // Custom Deserialize must accept that shape so upgrading
        // doesn't silently drop authorizations.
        let json = r#""my laptop""#;
        let peer: IncomingPeerConfig = serde_json::from_str(json).unwrap();
        assert_eq!(peer.description, "my laptop");
        assert!(!peer.natural_scroll);
        assert!(!peer.clipboard_receive);
        assert_eq!(peer.mouse_sensitivity, 1.0);
    }

    #[test]
    fn incoming_peer_full_with_clipboard_receive_round_trips() {
        let original = IncomingPeerConfig {
            description: "laptop".into(),
            natural_scroll: true,
            mouse_sensitivity: 1.5,
            last_addr: Some("10.0.0.1".into()),
            last_hostname: Some("foo.local".into()),
            clipboard_receive: true,
            clipboard_send: true,
            file_receive: false,
            file_send: true,
        };
        let s = serde_json::to_string(&original).unwrap();
        let decoded: IncomingPeerConfig = serde_json::from_str(&s).unwrap();
        assert_eq!(decoded, original);
    }

    #[test]
    fn incoming_peer_legacy_full_without_clipboard_receive_defaults_false() {
        // A v0 "Full" entry (struct shape but no clipboard_receive
        // field) must default the new field to false rather than
        // refusing to decode.
        let json = r#"{
            "description": "laptop",
            "natural_scroll": true,
            "mouse_sensitivity": 1.5,
            "last_addr": "10.0.0.1",
            "last_hostname": "foo.local"
        }"#;
        let peer: IncomingPeerConfig = serde_json::from_str(json).unwrap();
        assert_eq!(peer.description, "laptop");
        assert!(peer.natural_scroll);
        assert_eq!(peer.mouse_sensitivity, 1.5);
        assert!(!peer.clipboard_receive);
        assert!(!peer.clipboard_send);
    }

    #[test]
    fn client_config_opt_in_fields_default_false() {
        // ClientConfig uses derive(Deserialize) with #[serde(default)]
        // on opt-in fields — a legacy JSON object that omits them must
        // still decode without silently enabling either feature.
        let json = r#"{
            "hostname": null,
            "fix_ips": [],
            "port": 4252,
            "pos": "left",
            "cmd": null
        }"#;
        let cfg: ClientConfig = serde_json::from_str(json).unwrap();
        assert!(!cfg.clipboard_send);
        assert!(!cfg.clipboard_receive);
        assert!(!cfg.command_as_ctrl);
        assert!(!cfg.require_crossing_modifier);
        assert_eq!(cfg.crossing_modifier, CrossingModifier::Control);
    }

    #[test]
    fn incoming_peer_legacy_string_file_gates_follow_clipboard_gates() {
        // Oldest format: only a description. Every sharing gate is off,
        // so the file gates (inherited from the clipboard gates) are off.
        let peer: IncomingPeerConfig = serde_json::from_str(r#""my laptop""#).unwrap();
        assert!(!peer.clipboard_send);
        assert!(!peer.clipboard_receive);
        assert_eq!(peer.file_send, peer.clipboard_send);
        assert_eq!(peer.file_receive, peer.clipboard_receive);
    }

    #[test]
    fn incoming_peer_legacy_full_file_gates_inherit_clipboard_gates() {
        // Struct format written before the file gates existed: each file
        // gate takes the clipboard gate of the same direction.
        for (send, receive) in [(false, false), (true, false), (false, true), (true, true)] {
            let json = format!(
                r#"{{"description":"laptop","clipboard_send":{send},"clipboard_receive":{receive}}}"#
            );
            let peer: IncomingPeerConfig = serde_json::from_str(&json).unwrap();
            assert_eq!(peer.clipboard_send, send);
            assert_eq!(peer.clipboard_receive, receive);
            assert_eq!(peer.file_send, send, "file_send must inherit in {json}");
            assert_eq!(
                peer.file_receive, receive,
                "file_receive must inherit in {json}"
            );
        }
    }

    #[test]
    fn incoming_peer_explicit_file_gates_override_inheritance() {
        let json = r#"{
            "description": "laptop",
            "clipboard_send": true,
            "clipboard_receive": true,
            "file_send": false,
            "file_receive": false
        }"#;
        let peer: IncomingPeerConfig = serde_json::from_str(json).unwrap();
        assert!(peer.clipboard_send && peer.clipboard_receive);
        assert!(!peer.file_send);
        assert!(!peer.file_receive);
    }

    #[test]
    fn incoming_peer_new_authorized_enables_all_sharing_and_round_trips() {
        let peer = IncomingPeerConfig::new_authorized("laptop".into());
        assert_eq!(peer.description, "laptop");
        assert!(peer.clipboard_send);
        assert!(peer.clipboard_receive);
        assert!(peer.file_send);
        assert!(peer.file_receive);
        // Non-sharing fields keep their defaults.
        assert!(!peer.natural_scroll);
        assert_eq!(peer.mouse_sensitivity, 1.0);
        assert_eq!(peer.last_addr, None);

        let json = serde_json::to_string(&peer).unwrap();
        assert_eq!(
            serde_json::from_str::<IncomingPeerConfig>(&json).unwrap(),
            peer
        );
    }

    #[test]
    fn incoming_peer_default_keeps_all_sharing_off() {
        let peer = IncomingPeerConfig::default();
        assert!(!peer.clipboard_send);
        assert!(!peer.clipboard_receive);
        assert!(!peer.file_send);
        assert!(!peer.file_receive);
    }

    #[test]
    fn client_config_new_connection_enables_all_sharing_and_round_trips() {
        let cfg = ClientConfig::new_connection();
        assert!(cfg.clipboard_send);
        assert!(cfg.clipboard_receive);
        assert!(cfg.file_send);
        assert!(cfg.file_receive);
        // Everything else matches `Default`.
        assert_eq!(
            ClientConfig {
                clipboard_send: false,
                clipboard_receive: false,
                file_send: false,
                file_receive: false,
                ..cfg.clone()
            },
            ClientConfig::default()
        );
        let json = serde_json::to_string(&cfg).unwrap();
        assert_eq!(serde_json::from_str::<ClientConfig>(&json).unwrap(), cfg);
    }

    #[test]
    fn client_config_default_keeps_all_sharing_off() {
        let cfg = ClientConfig::default();
        assert!(!cfg.clipboard_send);
        assert!(!cfg.clipboard_receive);
        assert!(!cfg.file_send);
        assert!(!cfg.file_receive);
    }

    #[test]
    fn client_state_file_transfer_supported_defaults_to_unknown() {
        assert_eq!(ClientState::default().file_transfer_supported, None);
        // A state serialized without the field (older peer GUI/daemon
        // pairing) still decodes.
        let mut value = serde_json::to_value(ClientState::default()).unwrap();
        value
            .as_object_mut()
            .unwrap()
            .remove("file_transfer_supported");
        let state: ClientState = serde_json::from_value(value).unwrap();
        assert_eq!(state.file_transfer_supported, None);

        let state = ClientState {
            file_transfer_supported: Some(false),
            ..Default::default()
        };
        let json = serde_json::to_string(&state).unwrap();
        let decoded: ClientState = serde_json::from_str(&json).unwrap();
        assert_eq!(decoded.file_transfer_supported, Some(false));
    }

    #[test]
    fn new_requests_and_events_round_trip_json() {
        let requests = [
            FrontendRequest::SetClientFileSend(3, true),
            FrontendRequest::SetClientFileReceive(3, false),
            FrontendRequest::SetIncomingPeerFileSend("fp".into(), false),
            FrontendRequest::SetIncomingPeerFileReceive("fp".into(), true),
            FrontendRequest::SetLaunchAtLogin(false),
            FrontendRequest::SetUiLanguage(Some("zh-Hans".into())),
            FrontendRequest::SetUiLanguage(None),
        ];
        for request in requests {
            let json = serde_json::to_string(&request).unwrap();
            let decoded: FrontendRequest = serde_json::from_str(&json).unwrap();
            assert_eq!(format!("{decoded:?}"), format!("{request:?}"));
        }
        let events = [
            FrontendEvent::LaunchAtLogin(true),
            FrontendEvent::LocalFileTransfer(false),
            FrontendEvent::IncomingPeerFileTransfer {
                fingerprint: "fp".into(),
                supported: None,
            },
            FrontendEvent::IncomingPeerFileTransfer {
                fingerprint: "fp".into(),
                supported: Some(true),
            },
            FrontendEvent::FileTransferNotice(FileTransferNotice::PeerUnsupported {
                peer: "win-pc".into(),
            }),
            FrontendEvent::FileTransferNotice(FileTransferNotice::LocalUnsupported {
                source: "mac".into(),
            }),
            FrontendEvent::UiLanguage {
                language: Some("ja".into()),
                answer: true,
            },
            FrontendEvent::UiLanguage {
                language: None,
                answer: false,
            },
        ];
        for event in events {
            let json = serde_json::to_string(&event).unwrap();
            let decoded: FrontendEvent = serde_json::from_str(&json).unwrap();
            assert_eq!(format!("{decoded:?}"), format!("{event:?}"));
        }
    }

    #[test]
    fn group_requests_and_events_round_trip_json() {
        let fp = "sample-fingerprint".to_string();
        let requests = [
            FrontendRequest::BecomeHost,
            FrontendRequest::ExitHost,
            FrontendRequest::Discover,
            FrontendRequest::JoinHost(fp.clone()),
            FrontendRequest::DeclineHost(fp.clone()),
            FrontendRequest::DisconnectFromHost,
            FrontendRequest::SetRequireJoinConfirm(true),
            FrontendRequest::AllowDevice(fp.clone()),
            FrontendRequest::IgnoreDevice(fp.clone()),
            FrontendRequest::AllowDeviceAt {
                fingerprint: fp.clone(),
                cell: Cell::new(-1, 0),
                push: None,
            },
            FrontendRequest::AllowDeviceAt {
                fingerprint: fp.clone(),
                cell: Cell::new(1, 0),
                push: Some(Position::Right),
            },
            FrontendRequest::ArrangeDrop {
                key: fp.clone(),
                cell: Cell::new(-1, 2),
                push: None,
            },
            FrontendRequest::ArrangeDrop {
                key: fp.clone(),
                cell: Cell::new(0, 0),
                push: Some(Position::Left),
            },
            FrontendRequest::ArrangeStep {
                key: "legacy:3".into(),
                dir: Position::Bottom,
            },
            FrontendRequest::RemoveDevice { key: fp.clone() },
            FrontendRequest::IdentifyDevice { key: fp.clone() },
            FrontendRequest::TakeOverHost,
        ];
        for request in requests {
            let json = serde_json::to_string(&request).unwrap();
            let decoded: FrontendRequest = serde_json::from_str(&json).unwrap();
            assert_eq!(format!("{decoded:?}"), format!("{request:?}"));
        }
        let address = Some("192.0.2.5".parse().unwrap());
        let events = [
            FrontendEvent::LocalIdentity(LocalIdentity {
                name: "sample-desk".into(),
                address,
                fingerprint: fp.clone(),
                os: DeviceOs::Linux,
                wallpaper: None,
            }),
            FrontendEvent::LocalIdentity(LocalIdentity {
                name: "sample-desk".into(),
                address: None,
                fingerprint: fp.clone(),
                os: DeviceOs::Macos,
                wallpaper: Some(thumb::Thumb::new([9; 120])),
            }),
            FrontendEvent::Role {
                role: Role::Standby,
                owner: None,
            },
            FrontendEvent::Role {
                role: Role::Member,
                owner: Some(OwnerInfo {
                    fingerprint: fp.clone(),
                    name: "sample-host".into(),
                    address,
                    status: OwnerStatus::Offline,
                }),
            },
            FrontendEvent::NearbyHosts {
                hosts: vec![HostInfo {
                    fingerprint: fp.clone(),
                    name: "sample-host".into(),
                    address: None,
                    os: Some(DeviceOs::Windows),
                }],
                prompt: JoinPrompt::Confirm {
                    fingerprint: fp.clone(),
                    handed_over: false,
                },
            },
            FrontendEvent::Devices(vec![DeviceTile {
                key: "handle:1".into(),
                handle: Some(1),
                fingerprint: None,
                name: "sample-pc".into(),
                os: None,
                address,
                status: DeviceStatus::Connecting,
                cell: Some(Cell::new(-1, 0)),
                wallpaper: None,
                reachable: true,
                group: false,
            }]),
            FrontendEvent::DiscoveryStarted,
            FrontendEvent::DiscoveryFinished {
                new_devices: 2,
                awaiting_approval: 0,
            },
            FrontendEvent::DiscoveryFinished {
                new_devices: 2,
                awaiting_approval: 1,
            },
            FrontendEvent::RequireJoinConfirm(false),
            FrontendEvent::Identify {
                name: "sample-desk".into(),
                secs: 4,
            },
            FrontendEvent::TakeOver(TakeOverStatus::Available),
            FrontendEvent::TakeOver(TakeOverStatus::Unavailable(TakeOverBlock::HostTooOld)),
            FrontendEvent::TakeOver(TakeOverStatus::Failed(TakeOverFailure::Denied)),
            FrontendEvent::ArrangeRejected { key: fp.clone() },
        ];
        for event in events {
            let json = serde_json::to_string(&event).unwrap();
            let decoded: FrontendEvent = serde_json::from_str(&json).unwrap();
            assert_eq!(format!("{decoded:?}"), format!("{event:?}"));
        }
    }

    #[test]
    fn allow_and_ignore_requests_have_the_documented_json() {
        let fp = "sample-fingerprint".to_string();
        assert_eq!(
            serde_json::to_string(&FrontendRequest::AllowDevice(fp.clone())).unwrap(),
            r#"{"AllowDevice":"sample-fingerprint"}"#
        );
        assert_eq!(
            serde_json::to_string(&FrontendRequest::IgnoreDevice(fp)).unwrap(),
            r#"{"IgnoreDevice":"sample-fingerprint"}"#
        );
    }

    #[test]
    fn allow_at_request_has_the_documented_json() {
        // Q17 on an empty cell: no `push` in the JSON.
        let request = FrontendRequest::AllowDeviceAt {
            fingerprint: "sample-fingerprint".into(),
            cell: Cell::new(-1, 0),
            push: None,
        };
        let json =
            r#"{"AllowDeviceAt":{"fingerprint":"sample-fingerprint","cell":{"x":-1,"y":0}}}"#;
        assert_eq!(serde_json::to_string(&request).unwrap(), json);
        assert!(matches!(
            serde_json::from_str::<FrontendRequest>(json).unwrap(),
            FrontendRequest::AllowDeviceAt { ref fingerprint, cell, push: None }
                if fingerprint == "sample-fingerprint" && cell == Cell::new(-1, 0)
        ));
        // Between two computers: the side that makes room, written like
        // the `push` of Q09.
        let insert = FrontendRequest::AllowDeviceAt {
            fingerprint: "sample-fingerprint".into(),
            cell: Cell::new(1, 0),
            push: Some(Position::Right),
        };
        let json = r#"{"AllowDeviceAt":{"fingerprint":"sample-fingerprint","cell":{"x":1,"y":0},"push":"right"}}"#;
        assert_eq!(serde_json::to_string(&insert).unwrap(), json);
        assert!(matches!(
            serde_json::from_str::<FrontendRequest>(json).unwrap(),
            FrontendRequest::AllowDeviceAt { ref fingerprint, cell, push: Some(Position::Right) }
                if fingerprint == "sample-fingerprint" && cell == Cell::new(1, 0)
        ));
        // The capitalised spelling is not a `Position`.
        let capitalised = r#"{"AllowDeviceAt":{"fingerprint":"sample-fingerprint","cell":{"x":1,"y":0},"push":"Right"}}"#;
        assert!(serde_json::from_str::<FrontendRequest>(capitalised).is_err());
    }

    #[test]
    fn arrangement_requests_and_events_have_the_documented_json() {
        let request = FrontendRequest::ArrangeDrop {
            key: "sample-key".into(),
            cell: Cell::new(2, -1),
            push: None,
        };
        assert_eq!(
            serde_json::to_string(&request).unwrap(),
            r#"{"ArrangeDrop":{"key":"sample-key","cell":{"x":2,"y":-1}}}"#
        );
        // Old JSON without `push` still reads.
        let old: FrontendRequest =
            serde_json::from_str(r#"{"ArrangeDrop":{"key":"sample-key","cell":{"x":2,"y":-1}}}"#)
                .unwrap();
        assert!(matches!(
            old,
            FrontendRequest::ArrangeDrop { ref key, cell, push: None }
                if key == "sample-key" && cell == Cell::new(2, -1)
        ));
        // A drop between two computers carries the side that makes room.
        let insert = FrontendRequest::ArrangeDrop {
            key: "sample-key".into(),
            cell: Cell::new(2, 0),
            push: Some(Position::Right),
        };
        let json = r#"{"ArrangeDrop":{"key":"sample-key","cell":{"x":2,"y":0},"push":"right"}}"#;
        assert_eq!(serde_json::to_string(&insert).unwrap(), json);
        assert!(matches!(
            serde_json::from_str::<FrontendRequest>(json).unwrap(),
            FrontendRequest::ArrangeDrop { ref key, cell, push: Some(Position::Right) }
                if key == "sample-key" && cell == Cell::new(2, 0)
        ));
        assert_eq!(
            serde_json::to_string(&FrontendRequest::TakeOverHost).unwrap(),
            r#""TakeOverHost""#
        );
        let event = FrontendEvent::TakeOver(TakeOverStatus::Unavailable(TakeOverBlock::Busy));
        assert_eq!(
            serde_json::to_string(&event).unwrap(),
            r#"{"TakeOver":{"Unavailable":"Busy"}}"#
        );
        let event = FrontendEvent::Identify {
            name: "sample-desk".into(),
            secs: 4,
        };
        assert_eq!(
            serde_json::to_string(&event).unwrap(),
            r#"{"Identify":{"name":"sample-desk","secs":4}}"#
        );
    }

    #[test]
    fn discovery_finished_without_awaiting_approval_reads_as_zero() {
        // Written by a daemon from before the allow step existed.
        let old = r#"{"DiscoveryFinished":{"new_devices":3}}"#;
        match serde_json::from_str::<FrontendEvent>(old).unwrap() {
            FrontendEvent::DiscoveryFinished {
                new_devices,
                awaiting_approval,
            } => {
                assert_eq!(new_devices, 3);
                assert_eq!(awaiting_approval, 0);
            }
            other => panic!("unexpected event {other:?}"),
        }
        let new = FrontendEvent::DiscoveryFinished {
            new_devices: 3,
            awaiting_approval: 2,
        };
        let json = serde_json::to_string(&new).unwrap();
        assert_eq!(
            json,
            r#"{"DiscoveryFinished":{"new_devices":3,"awaiting_approval":2}}"#
        );
        let decoded: FrontendEvent = serde_json::from_str(&json).unwrap();
        assert_eq!(format!("{decoded:?}"), format!("{new:?}"));
    }

    #[test]
    fn client_config_group_fields_default_and_round_trip() {
        // A client serialized before the fields existed still decodes,
        // unverified and not managed.
        let mut value = serde_json::to_value(ClientConfig::default()).unwrap();
        let object = value.as_object_mut().unwrap();
        object.remove("fingerprint");
        object.remove("managed");
        let legacy: ClientConfig = serde_json::from_value(value).unwrap();
        assert_eq!(legacy.fingerprint, None);
        assert!(!legacy.managed);
        assert_eq!(legacy, ClientConfig::default());

        let cfg = ClientConfig {
            fingerprint: Some("sample-fingerprint".into()),
            managed: true,
            ..ClientConfig::new_connection()
        };
        let json = serde_json::to_string(&cfg).unwrap();
        assert_eq!(serde_json::from_str::<ClientConfig>(&json).unwrap(), cfg);
    }

    #[test]
    fn client_config_entered_is_omitted_while_false_and_round_trips() {
        let json = serde_json::to_string(&ClientConfig::new_connection()).unwrap();
        assert!(!json.contains("entered"), "{json}");
        let managed = ClientConfig {
            managed: true,
            ..ClientConfig::new_connection()
        };
        assert!(managed.awaits_first_entry());
        let entered = ClientConfig {
            entered: true,
            ..managed
        };
        assert!(!entered.awaits_first_entry());
        let json = serde_json::to_string(&entered).unwrap();
        assert!(json.contains("\"entered\":true"), "{json}");
        assert_eq!(
            serde_json::from_str::<ClientConfig>(&json).unwrap(),
            entered
        );
        // Manual connections never wait, whatever the flag says.
        assert!(!ClientConfig::new_connection().awaits_first_entry());
    }

    #[test]
    fn client_config_command_as_ctrl_round_trips() {
        let cfg = ClientConfig {
            command_as_ctrl: true,
            ..Default::default()
        };
        let json = serde_json::to_string(&cfg).unwrap();
        let decoded: ClientConfig = serde_json::from_str(&json).unwrap();
        assert!(decoded.command_as_ctrl);
    }

    #[test]
    fn client_config_crossing_modifier_round_trips() {
        let cfg = ClientConfig {
            require_crossing_modifier: true,
            crossing_modifier: CrossingModifier::Super,
            ..Default::default()
        };
        let json = serde_json::to_string(&cfg).unwrap();
        let decoded: ClientConfig = serde_json::from_str(&json).unwrap();
        assert!(decoded.require_crossing_modifier);
        assert_eq!(decoded.crossing_modifier, CrossingModifier::Super);
    }

    #[test]
    fn desktop_notice_round_trips() {
        for text in ["", "plain", "多字节 text \u{1F600}"] {
            let original = FrontendEvent::DesktopNotice(text.to_string());
            let s = serde_json::to_string(&original).expect("encode");
            let decoded: FrontendEvent = serde_json::from_str(&s).expect("decode");
            assert!(
                matches!(&decoded, FrontendEvent::DesktopNotice(t) if t == text),
                "{s}"
            );
        }
    }
}
