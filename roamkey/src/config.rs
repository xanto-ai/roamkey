use crate::capture_test::TestCaptureArgs;
use crate::emulation_test::TestEmulationArgs;
use clap::{Parser, Subcommand, ValueEnum};
use notify::{EventKind, RecommendedWatcher, Watcher};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::env::{self, VarError};
use std::fmt::Display;
use std::fs::{self, File};
use std::io::Write;
use std::net::IpAddr;
use std::path::{Path, PathBuf};
use std::{collections::HashSet, io};
use thiserror::Error;
use toml;
use toml_edit::{self, DocumentMut};

use roamkey_cli::CliArgs;
use roamkey_ipc::{
    ClipboardSuppression, ConnectionMode, CrossingModifier, DEFAULT_PORT, IncomingPeerConfig,
    Position,
};

use input_event::scancode::{
    self,
    Linux::{KeyLeftAlt, KeyLeftCtrl, KeyLeftMeta, KeyLeftShift},
};

use shadow_rs::shadow;

shadow!(build);

/// Local build's 8-byte ASCII short commit hash, suitable for use
/// in [`roamkey_proto::ProtoEvent::Hello`]. Pads with `'?'` if
/// shadow_rs returns an unexpected length so the field is always
/// well-formed on the wire.
pub fn local_commit() -> [u8; 8] {
    let bytes = build::SHORT_COMMIT.as_bytes();
    let mut out = [b'?'; 8];
    let n = bytes.len().min(8);
    out[..n].copy_from_slice(&bytes[..n]);
    out
}

const CONFIG_FILE_NAME: &str = "config.toml";
const CERT_FILE_NAME: &str = "roamkey.pem";

/// Directory name the previous release (Mousehop) used next to ours.
const LEGACY_DIR_NAME: &str = "mousehop";
/// Certificate file name the previous release (Mousehop) used.
const LEGACY_CERT_FILE_NAME: &str = "mousehop.pem";

fn default_path() -> Result<PathBuf, VarError> {
    config_dir_named("roamkey")
}

/// Default config directory of the previous release (Mousehop): the
/// same parent as [`default_path`], with the old directory name.
fn legacy_default_path() -> Result<PathBuf, VarError> {
    config_dir_named(LEGACY_DIR_NAME)
}

fn config_dir_named(name: &str) -> Result<PathBuf, VarError> {
    #[cfg(unix)]
    let default_path = {
        let xdg_config_home =
            env::var("XDG_CONFIG_HOME").unwrap_or(format!("{}/.config", env::var("HOME")?));
        format!("{xdg_config_home}/{name}/")
    };

    #[cfg(not(unix))]
    let default_path = {
        let app_data =
            env::var("LOCALAPPDATA").unwrap_or(format!("{}/.config", env::var("USERPROFILE")?));
        format!("{app_data}\\{name}\\")
    };
    Ok(PathBuf::from(default_path))
}

/// What [`import_legacy_config`] did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LegacyImport {
    /// Nothing to do: RoamKey already has a configuration of its own, or
    /// there is no previous-release directory.
    Skipped,
    /// Files were copied from the previous release. Each flag says
    /// whether that file existed there and was copied.
    Imported { config: bool, cert: bool },
}

/// Whether `dir` already holds a RoamKey configuration of its own: a
/// certificate, or a `config.toml` with anything but whitespace in it.
/// Unreadable files count as "own" so they are never overwritten.
fn has_own_config(dir: &Path) -> bool {
    if dir.join(CERT_FILE_NAME).exists() {
        return true;
    }
    let config = dir.join(CONFIG_FILE_NAME);
    if !config.exists() {
        return false;
    }
    match fs::read(&config) {
        Ok(bytes) => !bytes.iter().all(u8::is_ascii_whitespace),
        Err(_) => true,
    }
}

/// Import from the previous release (Mousehop). Runs only when
/// `legacy_dir` exists and `new_dir` has no configuration of its own yet
/// (no certificate, and `config.toml` missing or blank) — whether
/// `new_dir` itself exists does not matter, since any earlier start may
/// have created it with an empty `config.toml`. Copies `config.toml`
/// (replacing a blank one) and the certificate (renamed to
/// [`CERT_FILE_NAME`]). `legacy_dir` is only read.
///
/// On error, files this call wrote are removed again (and `new_dir`, if
/// this call created it and it is empty), so the next start retries.
pub fn import_legacy_config(new_dir: &Path, legacy_dir: &Path) -> io::Result<LegacyImport> {
    if !legacy_dir.is_dir() || has_own_config(new_dir) {
        return Ok(LegacyImport::Skipped);
    }
    let created_dir = !new_dir.exists();
    fs::create_dir_all(new_dir)?;
    let copies = [
        (CONFIG_FILE_NAME, CONFIG_FILE_NAME),
        (LEGACY_CERT_FILE_NAME, CERT_FILE_NAME),
    ];
    let mut written = Vec::new();
    let mut copied = [false; 2];
    for (i, (from, to)) in copies.iter().enumerate() {
        let src = legacy_dir.join(from);
        if !src.exists() {
            continue;
        }
        let dst = new_dir.join(to);
        if let Err(e) = fs::copy(&src, &dst) {
            let err = io::Error::new(
                e.kind(),
                format!("copying {} to {}: {e}", src.display(), dst.display()),
            );
            // `fs::copy` may have created or truncated the destination.
            // A blank `config.toml` it replaced is not restored: "missing"
            // and "blank" mean the same here.
            written.push(dst);
            for path in &written {
                let _ = fs::remove_file(path);
            }
            if created_dir {
                // Only succeeds when empty.
                let _ = fs::remove_dir(new_dir);
            }
            return Err(err);
        }
        written.push(dst);
        copied[i] = true;
    }
    Ok(LegacyImport::Imported {
        config: copied[0],
        cert: copied[1],
    })
}

/// [`import_legacy_config`] for startup: logs the outcome and never
/// fails, so a broken import just means a fresh start (retried next
/// time).
fn import_legacy_config_logged(new_dir: &Path, legacy_dir: &Path) {
    match import_legacy_config(new_dir, legacy_dir) {
        Ok(LegacyImport::Skipped) => {}
        Ok(LegacyImport::Imported { config, cert }) => log::info!(
            "imported previous Mousehop settings from {} into {} (config: {config}, certificate: {cert})",
            legacy_dir.display(),
            new_dir.display()
        ),
        Err(e) => log::warn!(
            "could not import previous Mousehop settings from {}: {e}; starting with a fresh configuration",
            legacy_dir.display()
        ),
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
struct ConfigToml {
    capture_backend: Option<CaptureBackend>,
    emulation_backend: Option<EmulationBackend>,
    port: Option<u16>,
    release_bind: Option<Vec<scancode::Linux>>,
    /// pixel threshold for the wall-press auto-release fallback.
    /// 0 (or absent) disables it; the cursor only releases on the
    /// release-bind chord or a peer-side `Leave`.
    release_threshold_px: Option<u32>,
    /// Advertise (and consume) `_roamkey._udp.local.` Bonjour
    /// service records. The TXT record's `primary=` field tells the
    /// dialer which interface IP the OS prefers (macOS service order
    /// / Linux default route), so when a peer is multi-homed the
    /// dialer biases toward the right interface instead of racing
    /// blindly. Default true; turn off on networks where mDNS
    /// multicast (224.0.0.251) is firewalled.
    mdns_discovery: Option<bool>,
    cert_path: Option<PathBuf>,
    clients: Option<Vec<TomlClient>>,
    authorized_fingerprints: Option<HashMap<String, IncomingPeerConfig>>,
    /// Per-OS clipboard suppression lists. Each host machine reads
    /// and writes only its own OS's slot; the rest round-trip
    /// untouched so a single config can be shared across machines.
    /// `None` / empty means no suppression — the user list is
    /// purely additive on top of platform-specific automatic
    /// detection (e.g. macOS `org.nspasteboard.ConcealedType`).
    clipboard_suppress_apps: Option<ClipboardSuppression>,
    /// Start RoamKey when the user logs in. Absent means on; only
    /// `false` is ever written.
    launch_at_login: Option<bool>,
    /// Windows only: the one-time firewall elevation prompt was already
    /// shown (whatever the user answered). Absent means no; only `true`
    /// is ever written.
    firewall_prompted: Option<bool>,
}

#[derive(Clone, Serialize, Deserialize, Debug, Eq, PartialEq)]
struct TomlClient {
    hostname: Option<String>,
    host_name: Option<String>,
    ips: Option<Vec<IpAddr>>,
    port: Option<u16>,
    position: Option<Position>,
    activate_on_startup: Option<bool>,
    enter_hook: Option<String>,
    /// Base connection policy (`auto` | `fastest`). Absent in legacy
    /// configs → `Auto`. See [`roamkey_ipc::ConnectionMode`].
    #[serde(default)]
    mode: Option<ConnectionMode>,
    /// Per-network address locks, keyed by network fingerprint. Absent
    /// in legacy configs. See [`roamkey_ipc::ClientConfig::network_locks`].
    #[serde(default)]
    network_locks: Option<HashMap<String, IpAddr>>,
    /// Per-pair clipboard send gate. Absent in legacy configs;
    /// defaults to `false` so existing pairs don't start
    /// transmitting clipboard text on upgrade.
    clipboard_send: Option<bool>,
    /// Per-pair gate for clipboard text this client sends back over
    /// our outgoing connection. Absent in legacy configs; default-off.
    #[serde(default)]
    clipboard_receive: Option<bool>,
    /// Per-pair file send gate. Absent in configs written before files
    /// had their own gate → inherits `clipboard_send`. Always written
    /// once read, so the inheritance applies at most once.
    #[serde(default)]
    file_send: Option<bool>,
    /// Per-pair file receive gate. Absent → inherits `clipboard_receive`.
    /// Always written once read.
    #[serde(default)]
    file_receive: Option<bool>,
    /// macOS-only, per-outgoing-peer Command-to-Control alias.
    /// Absent in legacy configs and default-off.
    #[serde(default)]
    command_as_ctrl: Option<bool>,
    /// Per-outgoing-client edge-crossing gate. Absent in legacy configs and
    /// default-off, preserving automatic crossing.
    #[serde(default)]
    require_crossing_modifier: Option<bool>,
    /// Modifier family retained independently of the toggle so disabling and
    /// re-enabling the gate does not lose the user's selection.
    #[serde(default)]
    crossing_modifier: Option<CrossingModifier>,
}

impl ConfigToml {
    fn new(path: &Path) -> Result<ConfigToml, ConfigError> {
        let config = fs::read_to_string(path)?;
        Ok(toml::from_str::<_>(&config)?)
    }
}

/// Load the config file at `path`: the parsed content (if any) and whether
/// the file exists but could not be read or parsed. A missing file is not
/// "unreadable"; nothing of the user's is lost by writing a new one.
fn load_config_file(path: &Path) -> (Option<ConfigToml>, bool) {
    classify_load(ConfigToml::new(path), path.exists())
}

/// Pure core of [`load_config_file`]: `exists` is whether the path exists.
fn classify_load(
    result: Result<ConfigToml, ConfigError>,
    exists: bool,
) -> (Option<ConfigToml>, bool) {
    match result {
        Ok(c) => (Some(c), false),
        Err(e) => {
            log::warn!("config file: {e}");
            (None, exists)
        }
    }
}

#[derive(Parser, Debug)]
#[command(author, version=build::CLAP_LONG_VERSION, about, long_about = None)]
struct Args {
    /// the listen port for roamkey
    #[arg(short, long)]
    port: Option<u16>,

    /// non-default config file location
    #[arg(short, long)]
    config: Option<PathBuf>,

    /// capture backend override
    #[arg(long)]
    capture_backend: Option<CaptureBackend>,

    /// emulation backend override
    #[arg(long)]
    emulation_backend: Option<EmulationBackend>,

    /// path to non-default certificate location
    #[arg(long)]
    cert_path: Option<PathBuf>,

    /// start without showing the main window (menu-bar / tray only);
    /// ignored by the daemon
    #[arg(long, global = true)]
    hidden: bool,

    /// subcommands
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand, Clone, Debug, Eq, PartialEq)]
pub enum Command {
    /// test input emulation
    TestEmulation(TestEmulationArgs),
    /// test input capture
    TestCapture(TestCaptureArgs),
    /// RoamKey commandline interface
    Cli(CliArgs),
    /// run in daemon mode
    Daemon,
    /// Add (or, with --remove, delete) a host-firewall rule allowing
    /// roamkey's UDP port inbound — for the detected firewall
    /// (ufw/firewalld/nftables/iptables on Linux, Windows Firewall).
    /// Run with sudo / as administrator.
    Firewall(FirewallArgs),
    /// macOS-only: probe Accessibility permission in a fresh process
    /// (which bypasses the cached TCC trust state in already-running
    /// processes). Exits with status 0 if granted, 1 if not. Used by
    /// the daemon's TCC.db watcher to detect "remove from list" cases
    /// where AXIsProcessTrusted in the parent process keeps reporting
    /// cached-true even after the entry is removed.
    #[cfg(target_os = "macos")]
    AxProbe,
}

#[derive(clap::Args, Clone, Debug, Eq, PartialEq)]
pub struct FirewallArgs {
    /// Remove the rule instead of adding it.
    #[arg(long)]
    pub remove: bool,
    /// Print the commands that would run, without executing them.
    #[arg(long)]
    pub dry_run: bool,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize, ValueEnum)]
pub enum CaptureBackend {
    #[cfg(all(unix, feature = "libei_capture", not(target_os = "macos")))]
    #[serde(rename = "input-capture-portal")]
    InputCapturePortal,
    #[cfg(all(unix, feature = "layer_shell_capture", not(target_os = "macos")))]
    #[serde(rename = "layer-shell")]
    LayerShell,
    #[cfg(all(unix, feature = "x11_capture", not(target_os = "macos")))]
    #[serde(rename = "x11")]
    X11,
    #[cfg(windows)]
    #[serde(rename = "windows")]
    Windows,
    #[cfg(target_os = "macos")]
    #[serde(rename = "macos")]
    MacOs,
    #[serde(rename = "dummy")]
    Dummy,
}

impl Display for CaptureBackend {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            #[cfg(all(unix, feature = "libei_capture", not(target_os = "macos")))]
            CaptureBackend::InputCapturePortal => write!(f, "input-capture-portal"),
            #[cfg(all(unix, feature = "layer_shell_capture", not(target_os = "macos")))]
            CaptureBackend::LayerShell => write!(f, "layer-shell"),
            #[cfg(all(unix, feature = "x11_capture", not(target_os = "macos")))]
            CaptureBackend::X11 => write!(f, "X11"),
            #[cfg(windows)]
            CaptureBackend::Windows => write!(f, "windows"),
            #[cfg(target_os = "macos")]
            CaptureBackend::MacOs => write!(f, "MacOS"),
            CaptureBackend::Dummy => write!(f, "dummy"),
        }
    }
}

impl From<CaptureBackend> for input_capture::Backend {
    fn from(backend: CaptureBackend) -> Self {
        match backend {
            #[cfg(all(unix, feature = "libei_capture", not(target_os = "macos")))]
            CaptureBackend::InputCapturePortal => Self::InputCapturePortal,
            #[cfg(all(unix, feature = "layer_shell_capture", not(target_os = "macos")))]
            CaptureBackend::LayerShell => Self::LayerShell,
            #[cfg(all(unix, feature = "x11_capture", not(target_os = "macos")))]
            CaptureBackend::X11 => Self::X11,
            #[cfg(windows)]
            CaptureBackend::Windows => Self::Windows,
            #[cfg(target_os = "macos")]
            CaptureBackend::MacOs => Self::MacOs,
            CaptureBackend::Dummy => Self::Dummy,
        }
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize, ValueEnum)]
pub enum EmulationBackend {
    #[cfg(all(unix, feature = "wlroots_emulation", not(target_os = "macos")))]
    #[serde(rename = "wlroots")]
    Wlroots,
    #[cfg(all(unix, feature = "libei_emulation", not(target_os = "macos")))]
    #[serde(rename = "libei")]
    Libei,
    #[cfg(all(unix, feature = "rdp_emulation", not(target_os = "macos")))]
    #[serde(rename = "xdp")]
    Xdp,
    #[cfg(all(unix, feature = "x11_emulation", not(target_os = "macos")))]
    #[serde(rename = "x11")]
    X11,
    #[cfg(windows)]
    #[serde(rename = "windows")]
    Windows,
    #[cfg(target_os = "macos")]
    #[serde(rename = "macos")]
    MacOs,
    #[serde(rename = "dummy")]
    Dummy,
}

impl From<EmulationBackend> for input_emulation::Backend {
    fn from(backend: EmulationBackend) -> Self {
        match backend {
            #[cfg(all(unix, feature = "wlroots_emulation", not(target_os = "macos")))]
            EmulationBackend::Wlroots => Self::Wlroots,
            #[cfg(all(unix, feature = "libei_emulation", not(target_os = "macos")))]
            EmulationBackend::Libei => Self::Libei,
            #[cfg(all(unix, feature = "rdp_emulation", not(target_os = "macos")))]
            EmulationBackend::Xdp => Self::Xdp,
            #[cfg(all(unix, feature = "x11_emulation", not(target_os = "macos")))]
            EmulationBackend::X11 => Self::X11,
            #[cfg(windows)]
            EmulationBackend::Windows => Self::Windows,
            #[cfg(target_os = "macos")]
            EmulationBackend::MacOs => Self::MacOs,
            EmulationBackend::Dummy => Self::Dummy,
        }
    }
}

impl Display for EmulationBackend {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            #[cfg(all(unix, feature = "wlroots_emulation", not(target_os = "macos")))]
            EmulationBackend::Wlroots => write!(f, "wlroots"),
            #[cfg(all(unix, feature = "libei_emulation", not(target_os = "macos")))]
            EmulationBackend::Libei => write!(f, "libei"),
            #[cfg(all(unix, feature = "rdp_emulation", not(target_os = "macos")))]
            EmulationBackend::Xdp => write!(f, "xdg-desktop-portal"),
            #[cfg(all(unix, feature = "x11_emulation", not(target_os = "macos")))]
            EmulationBackend::X11 => write!(f, "X11"),
            #[cfg(windows)]
            EmulationBackend::Windows => write!(f, "windows"),
            #[cfg(target_os = "macos")]
            EmulationBackend::MacOs => write!(f, "macos"),
            EmulationBackend::Dummy => write!(f, "dummy"),
        }
    }
}

#[derive(Debug)]
pub struct Config {
    /// command line arguments
    args: Args,
    /// path to the certificate file used
    cert_path: PathBuf,
    /// path to the config file used
    config_path: PathBuf,
    /// path to config directory (parent of above)
    config_dir: PathBuf,
    /// the (optional) toml config and it's path
    config_toml: Option<ConfigToml>,
    /// the config file exists but could not be read or parsed, so
    /// `config_toml` is not the user's content (see `write_back`)
    config_file_unreadable: bool,
    // filesystem watcher
    watcher: notify::RecommendedWatcher,
    // channel for filesystem events
    watch_rx: tokio::sync::mpsc::Receiver<Result<notify::Event, notify::Error>>,
}

pub struct ConfigClient {
    pub ips: HashSet<IpAddr>,
    pub hostname: Option<String>,
    pub port: u16,
    pub pos: Position,
    pub active: bool,
    pub enter_hook: Option<String>,
    pub mode: ConnectionMode,
    pub network_locks: HashMap<String, IpAddr>,
    pub clipboard_send: bool,
    pub clipboard_receive: bool,
    pub file_send: bool,
    pub file_receive: bool,
    pub command_as_ctrl: bool,
    pub require_crossing_modifier: bool,
    pub crossing_modifier: CrossingModifier,
}

impl From<TomlClient> for ConfigClient {
    fn from(toml: TomlClient) -> Self {
        let active = toml.activate_on_startup.unwrap_or(false);
        let enter_hook = toml.enter_hook;
        let hostname = toml.hostname;
        let ips = HashSet::from_iter(toml.ips.into_iter().flatten());
        let port = toml.port.unwrap_or(DEFAULT_PORT);
        let pos = toml.position.unwrap_or_default();
        let mode = toml.mode.unwrap_or_default();
        let network_locks = toml.network_locks.unwrap_or_default();
        let clipboard_send = toml.clipboard_send.unwrap_or(false);
        let clipboard_receive = toml.clipboard_receive.unwrap_or(false);
        // Files used to follow the clipboard gates; keep that behavior
        // for entries written before the file gates existed.
        let file_send = toml.file_send.unwrap_or(clipboard_send);
        let file_receive = toml.file_receive.unwrap_or(clipboard_receive);
        let command_as_ctrl = toml.command_as_ctrl.unwrap_or(false);
        let require_crossing_modifier = toml.require_crossing_modifier.unwrap_or(false);
        let crossing_modifier = toml.crossing_modifier.unwrap_or_default();
        Self {
            ips,
            hostname,
            port,
            pos,
            active,
            enter_hook,
            mode,
            network_locks,
            clipboard_send,
            clipboard_receive,
            file_send,
            file_receive,
            command_as_ctrl,
            require_crossing_modifier,
            crossing_modifier,
        }
    }
}

impl From<ConfigClient> for TomlClient {
    fn from(client: ConfigClient) -> Self {
        let hostname = client.hostname;
        let host_name = None;
        let mut ips = client.ips.into_iter().collect::<Vec<_>>();
        ips.sort();
        let ips = Some(ips);
        let port = if client.port == DEFAULT_PORT {
            None
        } else {
            Some(client.port)
        };
        let position = Some(client.pos);
        let activate_on_startup = if client.active { Some(true) } else { None };
        let enter_hook = client.enter_hook;
        // Persist `clipboard_send = true` only when the user has
        // opted in. Default-false stays implicit so configs upgraded
        // from older builds don't gain a new field on every save.
        let clipboard_send = if client.clipboard_send {
            Some(true)
        } else {
            None
        };
        let clipboard_receive = client.clipboard_receive.then_some(true);
        // Unlike the clipboard gates, the file gates are always written:
        // an absent key means "inherit the clipboard gate", which must
        // not re-apply after the user set the file gate on its own.
        let file_send = Some(client.file_send);
        let file_receive = Some(client.file_receive);
        // Like clipboard sharing, the modifier alias is an explicit
        // opt-in. Keep default-false implicit in the persisted file.
        let command_as_ctrl = if client.command_as_ctrl {
            Some(true)
        } else {
            None
        };
        let require_crossing_modifier = if client.require_crossing_modifier {
            Some(true)
        } else {
            None
        };
        // Remember a non-default selection even while the requirement is off.
        let crossing_modifier = (client.crossing_modifier != CrossingModifier::default())
            .then_some(client.crossing_modifier);
        // Persist the mode only when it diverges from the default, and
        // the lock map only when non-empty, so untouched configs don't
        // sprout new keys on every save.
        let mode = (client.mode != ConnectionMode::default()).then_some(client.mode);
        let network_locks = (!client.network_locks.is_empty()).then_some(client.network_locks);
        Self {
            hostname,
            host_name,
            ips,
            port,
            position,
            activate_on_startup,
            enter_hook,
            mode,
            network_locks,
            clipboard_send,
            clipboard_receive,
            file_send,
            file_receive,
            command_as_ctrl,
            require_crossing_modifier,
            crossing_modifier,
        }
    }
}

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error(transparent)]
    Toml(#[from] toml::de::Error),
    #[error(transparent)]
    Io(#[from] io::Error),
    #[error(transparent)]
    Var(#[from] VarError),
    #[error(transparent)]
    Watcher(#[from] notify::Error),
}

const DEFAULT_RELEASE_KEYS: [scancode::Linux; 4] =
    [KeyLeftCtrl, KeyLeftShift, KeyLeftMeta, KeyLeftAlt];

impl Config {
    pub fn new() -> Result<Self, ConfigError> {
        let args = Args::parse();

        // First start after upgrading from Mousehop: bring its settings
        // and certificate over. Not when the user points us at a config
        // file of their own.
        if args.config.is_none() {
            import_legacy_config_logged(&default_path()?, &legacy_default_path()?);
        }

        // --config <file> overrules default location
        let config_path = args
            .config
            .clone()
            .unwrap_or(default_path()?.join(CONFIG_FILE_NAME));
        let config_dir = config_path
            .parent()
            .expect("config directory")
            .to_path_buf();

        // Ensure the config directory exists and write a default config file
        // if none is present. Runs on every Config::new(), regardless of which
        // entry path (GUI main, spawned daemon, CLI, test commands) we're on,
        // so a fresh Mac never hits "No such file or directory" on config.toml
        // and notify::Watcher (which requires the dir to exist on macOS
        // FSEvents and some Linux backends) has a concrete path to watch.
        fs::create_dir_all(&config_dir)?;
        if !config_path.exists() {
            let default_toml = toml::to_string_pretty(&ConfigToml::default())
                .expect("default ConfigToml serialization cannot fail");
            fs::write(&config_path, default_toml)?;
        }

        let (config_toml, config_file_unreadable) = load_config_file(&config_path);
        if config_toml.is_none() {
            log::warn!("{config_path:?}: could not load the config file");
            log::warn!("Continuing without config file ...");
        }

        // --cert-path <file> overrules default location
        let cert_path = args
            .cert_path
            .clone()
            .or(config_toml.as_ref().and_then(|c| c.cert_path.clone()))
            .unwrap_or(default_path()?.join(CERT_FILE_NAME));

        let (tx, watch_rx) = tokio::sync::mpsc::channel(16);
        let watcher = RecommendedWatcher::new(
            move |res| {
                let _ = tx.blocking_send(res);
            },
            notify::Config::default(),
        )?;
        let mut config = Config {
            args,
            cert_path,
            config_path,
            config_dir,
            config_toml,
            config_file_unreadable,
            watcher,
            watch_rx,
        };
        config.watch()?;
        Ok(config)
    }

    fn watch(&mut self) -> Result<(), notify::Error> {
        self.watcher
            .watch(&self.config_dir, notify::RecursiveMode::NonRecursive)?;
        Ok(())
    }

    fn unwatch(&mut self) -> Result<(), notify::Error> {
        self.watcher.unwatch(&self.config_dir)?;
        Ok(())
    }

    pub async fn changed(&mut self) -> Result<(), notify::Error> {
        loop {
            let event = self.watch_rx.recv().await.expect("channel closed");
            let event = event.expect("filesystem event");
            if event.paths.contains(&self.config_path)
                && matches!(
                    event.kind,
                    EventKind::Create(_) | EventKind::Modify(_) | EventKind::Remove(_)
                )
                && self.read_from_disk()?
            {
                return Ok(());
            }
        }
    }

    /// the command to run
    pub fn command(&self) -> Option<Command> {
        self.args.command.clone()
    }

    pub fn config_path(&self) -> &Path {
        &self.config_path
    }

    /// Whether the config file exists but could not be read or parsed (e.g.
    /// a syntax error). Saving then would overwrite the user's file with
    /// defaults, so callers should not write unprompted. Cleared when a
    /// later reload from disk succeeds.
    pub fn config_file_unreadable(&self) -> bool {
        self.config_file_unreadable
    }

    /// `--hidden`: start without showing the main window.
    pub fn hidden(&self) -> bool {
        self.args.hidden
    }

    /// Whether RoamKey should start at login. Defaults to true.
    pub fn launch_at_login(&self) -> bool {
        self.config_toml
            .as_ref()
            .and_then(|c| c.launch_at_login)
            .unwrap_or(true)
    }

    /// Only `false` is persisted; `true` is the implicit default.
    pub fn set_launch_at_login(&mut self, enabled: bool) {
        self.config_toml
            .get_or_insert_with(Default::default)
            .launch_at_login = (!enabled).then_some(false);
    }

    /// Windows: whether the one-time firewall prompt was already shown.
    /// Defaults to false.
    pub fn firewall_prompted(&self) -> bool {
        self.config_toml
            .as_ref()
            .and_then(|c| c.firewall_prompted)
            .unwrap_or(false)
    }

    /// Only `true` is persisted; `false` is the implicit default.
    pub fn set_firewall_prompted(&mut self, prompted: bool) {
        self.config_toml
            .get_or_insert_with(Default::default)
            .firewall_prompted = prompted.then_some(true);
    }

    /// public key fingerprints authorized for connection, with each
    /// peer's per-pair receive-side post-processing preferences.
    pub fn authorized_fingerprints(&self) -> HashMap<String, IncomingPeerConfig> {
        self.config_toml
            .as_ref()
            .and_then(|c| c.authorized_fingerprints.clone())
            .unwrap_or_default()
    }

    /// path to certificate
    pub fn cert_path(&self) -> &Path {
        &self.cert_path
    }

    /// optional input-capture backend override
    pub fn capture_backend(&self) -> Option<CaptureBackend> {
        self.args
            .capture_backend
            .or(self.config_toml.as_ref().and_then(|c| c.capture_backend))
    }

    /// optional input-emulation backend override
    pub fn emulation_backend(&self) -> Option<EmulationBackend> {
        self.args
            .emulation_backend
            .or(self.config_toml.as_ref().and_then(|c| c.emulation_backend))
    }

    /// the port to use (initially)
    pub fn port(&self) -> u16 {
        self.args
            .port
            .or(self.config_toml.as_ref().and_then(|c| c.port))
            .unwrap_or(DEFAULT_PORT)
    }

    /// list of configured clients
    pub fn clients(&self) -> Vec<ConfigClient> {
        self.config_toml
            .as_ref()
            .map(|c| c.clients.clone())
            .unwrap_or_default()
            .into_iter()
            .flatten()
            .map(From::<TomlClient>::from)
            .collect()
    }

    /// release bind for returning control to the host
    pub fn release_bind(&self) -> Vec<scancode::Linux> {
        self.config_toml
            .as_ref()
            .and_then(|c| c.release_bind.clone())
            .unwrap_or(Vec::from_iter(DEFAULT_RELEASE_KEYS.iter().cloned()))
    }

    /// Persist a new release-bind chord. An empty `bind` clears the
    /// override so the built-in default applies again.
    pub fn set_release_bind(&mut self, bind: Vec<scancode::Linux>) {
        if self.config_toml.is_none() {
            self.config_toml = Some(Default::default());
        }
        let slot = &mut self.config_toml.as_mut().expect("config").release_bind;
        if bind.is_empty() {
            *slot = None;
        } else {
            *slot = Some(bind);
        }
    }

    /// Pixel threshold for the wall-press auto-release fallback.
    /// 0 disables it.
    pub fn release_threshold_px(&self) -> u32 {
        self.config_toml
            .as_ref()
            .and_then(|c| c.release_threshold_px)
            .unwrap_or(0)
    }

    pub fn set_release_threshold_px(&mut self, threshold: u32) {
        if self.config_toml.is_none() {
            self.config_toml = Some(Default::default());
        }
        self.config_toml
            .as_mut()
            .expect("config")
            .release_threshold_px = Some(threshold);
    }

    /// Whether mDNS-SD discovery is enabled. Defaults to true when
    /// the key is absent.
    pub fn mdns_discovery(&self) -> bool {
        self.config_toml
            .as_ref()
            .and_then(|c| c.mdns_discovery)
            .unwrap_or(true)
    }

    pub fn set_mdns_discovery(&mut self, enabled: bool) {
        if self.config_toml.is_none() {
            self.config_toml = Some(Default::default());
        }
        self.config_toml.as_mut().expect("config").mdns_discovery = Some(enabled);
    }

    /// set configured clients
    pub fn set_clients(&mut self, clients: Vec<ConfigClient>) {
        if self.config_toml.is_none() {
            self.config_toml = Some(Default::default());
        }
        self.config_toml.as_mut().expect("config").clients = if clients.is_empty() {
            None
        } else {
            Some(clients.into_iter().map(Into::into).collect())
        };
    }

    /// set authorized keys
    pub fn set_authorized_keys(&mut self, fingerprints: HashMap<String, IncomingPeerConfig>) {
        if self.config_toml.is_none() {
            self.config_toml = Some(Default::default());
        }
        self.config_toml
            .as_mut()
            .expect("config")
            .authorized_fingerprints = Some(fingerprints);
    }

    /// Snapshot of the persisted per-OS suppression lists.
    pub fn clipboard_suppression(&self) -> ClipboardSuppression {
        self.config_toml
            .as_ref()
            .and_then(|c| c.clipboard_suppress_apps.clone())
            .unwrap_or_default()
    }

    /// Replace the persisted per-OS suppression lists. `None` is
    /// written when every slot is empty so a fresh config doesn't
    /// gain a new top-level key on every save.
    pub fn set_clipboard_suppression(&mut self, suppression: ClipboardSuppression) {
        if self.config_toml.is_none() {
            self.config_toml = Some(Default::default());
        }
        self.config_toml
            .as_mut()
            .expect("config")
            .clipboard_suppress_apps = if suppression.is_empty() {
            None
        } else {
            Some(suppression)
        };
    }

    pub fn read_from_disk(&mut self) -> Result<bool, io::Error> {
        log::info!("reading config from {:?}", self.config_path);

        let current_config = fs::read_to_string(&self.config_path)?;
        let current_config = match current_config.parse::<DocumentMut>() {
            Ok(c) => c,
            Err(e) => {
                log::warn!("{:?} {e}", self.config_path());
                return Ok(false);
            }
        };
        let mut changed = false;
        match toml_edit::de::from_document::<ConfigToml>(current_config) {
            Ok(current_config) => {
                changed = self
                    .config_toml
                    .as_ref()
                    .is_none_or(|c| c != &current_config);
                self.config_toml.replace(current_config);
                self.config_file_unreadable = false;
            }
            Err(e) => log::warn!("{:?} {e}", self.config_path()),
        };
        Ok(changed)
    }

    pub async fn write_back(&mut self) -> Result<(), io::Error> {
        log::info!("writing config to {:?}", self.config_path);
        /* the new config */
        let new_config = self.config_toml.clone().unwrap_or_default();
        let new_config = toml_edit::ser::to_string_pretty(&new_config).expect("config");

        /*
         * TODO merge with current config file to preserve comments
         * => eventually we might want to split this up into clients configured
         * via the config file and clients managed through the GUI / frontend.
         * The latter should be saved to $XDG_DATA_HOME instead of $XDG_CONFIG_HOME,
         * and clients configured through .config could be made permanent.
         * For now we just override the config file.
         */

        let _ = self.unwatch();
        /* Offload the write — and especially the fsync — to the
         * blocking pool. `sync_all()` can stall for many ms on a
         * busy disk, and `write_back` runs on the single-threaded
         * runtime that also drains captured input events; a
         * synchronous fsync here would briefly stall forwarding.
         * Serializing the TOML above is cheap and stays inline;
         * only the I/O is offloaded. The watcher is re-armed after
         * the write completes (await), preserving the unwatch/watch
         * bracket that suppresses a self-write reload. */
        let path = self.config_path().to_path_buf();
        let res = tokio::task::spawn_blocking(move || -> Result<(), io::Error> {
            if let Some(p) = path.parent() {
                fs::create_dir_all(p)?;
            }
            let mut f = File::create(&path)?;
            f.write_all(new_config.as_bytes())?;
            f.sync_all()?;
            Ok(())
        })
        .await
        .expect("config write task panicked");

        let _ = self.watch();

        res
    }
}

#[cfg(test)]
mod connection_mode_tests {
    use super::*;
    use std::net::{IpAddr, Ipv4Addr};

    fn client_with(mode: ConnectionMode, locks: HashMap<String, IpAddr>) -> ConfigClient {
        ConfigClient {
            ips: Default::default(),
            hostname: Some("host.local".into()),
            port: DEFAULT_PORT,
            pos: Position::Left,
            active: true,
            enter_hook: None,
            mode,
            network_locks: locks,
            clipboard_send: false,
            clipboard_receive: false,
            file_send: false,
            file_receive: false,
            command_as_ctrl: false,
            require_crossing_modifier: false,
            crossing_modifier: CrossingModifier::default(),
        }
    }

    fn config_with_no_clients() -> Config {
        let (_watch_tx, watch_rx) = tokio::sync::mpsc::channel(1);
        let watcher = RecommendedWatcher::new(
            |_result: Result<notify::Event, notify::Error>| {},
            notify::Config::default(),
        )
        .expect("create config watcher");

        Config {
            args: Args {
                port: None,
                config: None,
                capture_backend: None,
                emulation_backend: None,
                cert_path: None,
                hidden: false,
                command: None,
            },
            cert_path: PathBuf::new(),
            config_path: PathBuf::new(),
            config_dir: PathBuf::new(),
            config_toml: Some(ConfigToml::default()),
            config_file_unreadable: false,
            watcher,
            watch_rx,
        }
    }

    #[test]
    fn load_distinguishes_missing_unreadable_and_valid_files() {
        let dir = env::temp_dir().join(format!(
            "roamkey-config-load-{}-{:?}",
            std::process::id(),
            std::time::SystemTime::now()
        ));
        fs::create_dir(&dir).expect("create scratch dir");

        let broken = dir.join("broken.toml");
        fs::write(&broken, "port = = 1\n[[clients\n").expect("write broken");
        let (parsed, unreadable) = load_config_file(&broken);
        assert!(parsed.is_none());
        assert!(unreadable, "existing but unparsable file");

        let missing = dir.join("missing.toml");
        let (parsed, unreadable) = load_config_file(&missing);
        assert!(parsed.is_none());
        assert!(!unreadable, "a missing file is not unreadable");

        let good = dir.join("good.toml");
        fs::write(&good, "launch_at_login = false\n").expect("write good");
        let (parsed, unreadable) = load_config_file(&good);
        assert_eq!(parsed.expect("parsed").launch_at_login, Some(false));
        assert!(!unreadable);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn removing_last_client_roundtrips_as_no_clients() {
        let mut config = config_with_no_clients();
        config.set_clients(vec![client_with(ConnectionMode::default(), HashMap::new())]);
        assert_eq!(config.clients().len(), 1);

        config.set_clients(Vec::new());
        assert!(config.clients().is_empty());
        assert_eq!(config.config_toml.as_ref().expect("config").clients, None);

        let serialized =
            toml_edit::ser::to_string_pretty(config.config_toml.as_ref().expect("config"))
                .expect("serialize config");
        let reloaded: ConfigToml = toml::from_str(&serialized).expect("reload config");
        assert_eq!(reloaded.clients, None);
    }

    #[test]
    fn mode_and_network_locks_roundtrip_through_toml() {
        let ip = IpAddr::V4(Ipv4Addr::new(192, 168, 1, 153));
        let mut locks = HashMap::new();
        locks.insert("gw:aa:bb:cc:dd:ee:ff".to_string(), ip);
        // Use a non-default mode so it's actually persisted.
        let toml: TomlClient = client_with(ConnectionMode::Auto, locks.clone()).into();
        assert_eq!(toml.mode, Some(ConnectionMode::Auto));
        assert_eq!(toml.network_locks.as_ref(), Some(&locks));
        let back: ConfigClient = toml.into();
        assert_eq!(back.mode, ConnectionMode::Auto);
        assert_eq!(back.network_locks.get("gw:aa:bb:cc:dd:ee:ff"), Some(&ip));
    }

    #[test]
    fn defaults_stay_implicit_in_toml() {
        // The default mode + empty locks shouldn't write new keys on save.
        let toml: TomlClient = client_with(ConnectionMode::default(), HashMap::new()).into();
        assert_eq!(toml.mode, None);
        assert_eq!(toml.network_locks, None);
        assert_eq!(toml.command_as_ctrl, None);
        assert_eq!(toml.clipboard_receive, None);
        assert_eq!(toml.require_crossing_modifier, None);
        assert_eq!(toml.crossing_modifier, None);
        // The file gates are the exception: always written, even when
        // false, so a missing key can only mean "written before file
        // gates existed".
        assert_eq!(toml.file_send, Some(false));
        assert_eq!(toml.file_receive, Some(false));
        // A non-default mode IS persisted.
        let toml: TomlClient = client_with(ConnectionMode::Auto, HashMap::new()).into();
        assert_eq!(toml.mode, Some(ConnectionMode::Auto));
    }

    #[test]
    fn legacy_toml_without_mode_uses_default() {
        let parsed: TomlClient = toml::from_str(
            r#"
            hostname = "host.local"
            port = 4252
            "#,
        )
        .expect("parse legacy client");
        assert_eq!(parsed.mode, None);
        let cc: ConfigClient = parsed.into();
        assert_eq!(cc.mode, ConnectionMode::default());
        assert!(cc.network_locks.is_empty());
        assert!(!cc.command_as_ctrl);
        assert!(!cc.clipboard_receive);
        assert!(!cc.require_crossing_modifier);
        assert_eq!(cc.crossing_modifier, CrossingModifier::Control);
    }

    #[test]
    fn clipboard_receive_true_roundtrips_through_toml() {
        let mut client = client_with(ConnectionMode::default(), HashMap::new());
        client.clipboard_receive = true;
        let toml: TomlClient = client.into();
        assert_eq!(toml.clipboard_receive, Some(true));

        let back: ConfigClient = toml.into();
        assert!(back.clipboard_receive);
        assert!(!back.clipboard_send);
    }

    #[test]
    fn command_as_ctrl_true_roundtrips_through_toml() {
        let mut client = client_with(ConnectionMode::default(), HashMap::new());
        client.command_as_ctrl = true;
        let toml: TomlClient = client.into();
        assert_eq!(toml.command_as_ctrl, Some(true));

        let back: ConfigClient = toml.into();
        assert!(back.command_as_ctrl);
    }

    #[test]
    fn crossing_modifier_roundtrips_and_remembers_selection_while_disabled() {
        let mut client = client_with(ConnectionMode::default(), HashMap::new());
        client.require_crossing_modifier = true;
        client.crossing_modifier = CrossingModifier::Alt;
        let toml: TomlClient = client.into();
        assert_eq!(toml.require_crossing_modifier, Some(true));
        assert_eq!(toml.crossing_modifier, Some(CrossingModifier::Alt));

        let mut back: ConfigClient = toml.into();
        assert!(back.require_crossing_modifier);
        assert_eq!(back.crossing_modifier, CrossingModifier::Alt);

        back.require_crossing_modifier = false;
        let disabled: TomlClient = back.into();
        assert_eq!(disabled.require_crossing_modifier, None);
        assert_eq!(disabled.crossing_modifier, Some(CrossingModifier::Alt));
    }

    /// Parse a whole `config.toml`, as written by an earlier release.
    fn parse_config(text: &str) -> ConfigToml {
        toml::from_str(text).expect("parse config.toml")
    }

    /// Save the way `Config::write_back` does, then read back.
    fn save_and_reload(config: &ConfigToml) -> (String, ConfigToml) {
        let text = toml_edit::ser::to_string_pretty(config).expect("serialize config");
        let reloaded = parse_config(&text);
        (text, reloaded)
    }

    fn config_with_toml(toml: ConfigToml) -> Config {
        let mut config = config_with_no_clients();
        config.config_toml = Some(toml);
        config
    }

    #[test]
    fn legacy_clients_keep_their_gates_and_file_gates_follow_clipboard() {
        // A config written by the previous release: one client without
        // any sharing keys, one that only opted into clipboard send.
        let legacy = parse_config(
            r#"
            [[clients]]
            hostname = "quiet.local"
            position = "left"

            [[clients]]
            hostname = "sender.local"
            position = "right"
            clipboard_send = true
            "#,
        );
        let mut config = config_with_toml(legacy);
        let clients = config.clients();
        let quiet = &clients[0];
        assert!(!quiet.clipboard_send && !quiet.clipboard_receive);
        assert!(!quiet.file_send && !quiet.file_receive);
        let sender = &clients[1];
        assert!(sender.clipboard_send);
        assert!(!sender.clipboard_receive);
        assert!(sender.file_send, "file_send inherits clipboard_send");
        assert!(
            !sender.file_receive,
            "file_receive inherits clipboard_receive"
        );

        // The first save after the upgrade makes the file gates explicit;
        // the clipboard gates keep their "only true is written" rule.
        config.set_clients(clients);
        let saved = config.config_toml.clone().expect("config");
        let toml_clients = saved.clients.as_ref().expect("clients");
        assert_eq!(toml_clients[0].clipboard_send, None);
        assert_eq!(toml_clients[0].clipboard_receive, None);
        assert_eq!(toml_clients[0].file_send, Some(false));
        assert_eq!(toml_clients[0].file_receive, Some(false));
        assert_eq!(toml_clients[1].clipboard_send, Some(true));
        assert_eq!(toml_clients[1].clipboard_receive, None);
        assert_eq!(toml_clients[1].file_send, Some(true));
        assert_eq!(toml_clients[1].file_receive, Some(false));

        // Reading the saved file back yields the same effective values.
        let (_, reloaded) = save_and_reload(&saved);
        let back = config_with_toml(reloaded).clients();
        for (before, after) in config.clients().iter().zip(back.iter()) {
            assert_eq!(before.clipboard_send, after.clipboard_send);
            assert_eq!(before.clipboard_receive, after.clipboard_receive);
            assert_eq!(before.file_send, after.file_send);
            assert_eq!(before.file_receive, after.file_receive);
        }
    }

    #[test]
    fn file_gates_are_written_explicitly_and_do_not_reinherit() {
        // Clipboard on, files off: the explicit `false` must survive a
        // save/reload instead of re-inheriting the clipboard gate.
        let mut client = client_with(ConnectionMode::default(), HashMap::new());
        client.clipboard_send = true;
        client.clipboard_receive = true;
        client.file_send = false;
        client.file_receive = false;
        let mut config = config_with_no_clients();
        config.set_clients(vec![client]);
        let (text, reloaded) = save_and_reload(config.config_toml.as_ref().expect("config"));
        assert!(text.contains("file_send = false"), "{text}");
        assert!(text.contains("file_receive = false"), "{text}");
        let back = &config_with_toml(reloaded).clients()[0];
        assert!(back.clipboard_send && back.clipboard_receive);
        assert!(!back.file_send && !back.file_receive);

        // Files on, clipboard off: clipboard gates stay implicit, file
        // gates are written as true.
        let mut client = client_with(ConnectionMode::default(), HashMap::new());
        client.file_send = true;
        client.file_receive = true;
        config.set_clients(vec![client]);
        let (text, reloaded) = save_and_reload(config.config_toml.as_ref().expect("config"));
        assert!(!text.contains("clipboard_send"), "{text}");
        assert!(!text.contains("clipboard_receive"), "{text}");
        assert!(text.contains("file_send = true"), "{text}");
        assert!(text.contains("file_receive = true"), "{text}");
        let back = &config_with_toml(reloaded).clients()[0];
        assert!(!back.clipboard_send && !back.clipboard_receive);
        assert!(back.file_send && back.file_receive);
    }

    #[test]
    fn new_connection_has_all_sharing_on_after_save_and_reload() {
        // Mirrors how the service turns a `ClientConfig` into a
        // `ConfigClient` when saving.
        let new = roamkey_ipc::ClientConfig::new_connection();
        let mut client = client_with(ConnectionMode::default(), HashMap::new());
        client.clipboard_send = new.clipboard_send;
        client.clipboard_receive = new.clipboard_receive;
        client.file_send = new.file_send;
        client.file_receive = new.file_receive;
        let mut config = config_with_no_clients();
        config.set_clients(vec![client]);
        let (_, reloaded) = save_and_reload(config.config_toml.as_ref().expect("config"));
        let back = &config_with_toml(reloaded).clients()[0];
        assert!(back.clipboard_send);
        assert!(back.clipboard_receive);
        assert!(back.file_send);
        assert!(back.file_receive);
    }

    #[test]
    fn authorized_peers_from_older_configs_and_new_authorizations_roundtrip() {
        let legacy = parse_config(
            r#"
            [authorized_fingerprints]
            "aa:aa" = "bare description"

            [authorized_fingerprints."bb:bb"]
            description = "struct, clipboard send only"
            clipboard_send = true
            "#,
        );
        let mut config = config_with_toml(legacy);
        let mut peers = config.authorized_fingerprints();
        let bare = &peers["aa:aa"];
        assert!(!bare.clipboard_send && !bare.clipboard_receive);
        assert!(!bare.file_send && !bare.file_receive);
        let old = &peers["bb:bb"];
        assert!(old.clipboard_send && !old.clipboard_receive);
        assert!(old.file_send && !old.file_receive);

        peers.insert(
            "cc:cc".into(),
            IncomingPeerConfig::new_authorized("new peer".into()),
        );
        config.set_authorized_keys(peers.clone());
        let (_, reloaded) = save_and_reload(config.config_toml.as_ref().expect("config"));
        let back = config_with_toml(reloaded).authorized_fingerprints();
        assert_eq!(back, peers);
        let new = &back["cc:cc"];
        assert!(new.clipboard_send && new.clipboard_receive);
        assert!(new.file_send && new.file_receive);
    }

    #[test]
    fn launch_at_login_defaults_on_and_only_false_is_written() {
        let mut config = config_with_no_clients();
        assert!(config.launch_at_login());
        let (text, _) = save_and_reload(config.config_toml.as_ref().expect("config"));
        assert!(!text.contains("launch_at_login"), "{text}");

        config.set_launch_at_login(false);
        assert!(!config.launch_at_login());
        let (text, reloaded) = save_and_reload(config.config_toml.as_ref().expect("config"));
        assert!(text.contains("launch_at_login = false"), "{text}");
        assert!(!config_with_toml(reloaded).launch_at_login());

        config.set_launch_at_login(true);
        assert!(config.launch_at_login());
        let (text, _) = save_and_reload(config.config_toml.as_ref().expect("config"));
        assert!(!text.contains("launch_at_login"), "{text}");
    }

    #[test]
    fn firewall_prompted_defaults_off_and_only_true_is_written() {
        let mut config = config_with_no_clients();
        assert!(!config.firewall_prompted());

        config.set_firewall_prompted(true);
        assert!(config.firewall_prompted());
        let (text, reloaded) = save_and_reload(config.config_toml.as_ref().expect("config"));
        assert!(text.contains("firewall_prompted = true"), "{text}");
        assert!(config_with_toml(reloaded).firewall_prompted());

        config.set_firewall_prompted(false);
        let (text, _) = save_and_reload(config.config_toml.as_ref().expect("config"));
        assert!(!text.contains("firewall_prompted"), "{text}");
    }

    #[test]
    fn hidden_is_a_global_flag_defaulting_off() {
        let args = Args::try_parse_from(["roamkey"]).expect("parse");
        assert!(!args.hidden);
        let args = Args::try_parse_from(["roamkey", "--hidden"]).expect("parse");
        assert!(args.hidden);
        assert_eq!(args.command, None);
        // The GUI forwards its arguments to the daemon, which must accept
        // the flag after the subcommand as well.
        let args = Args::try_parse_from(["roamkey", "daemon", "--hidden"]).expect("parse");
        assert!(args.hidden);
        assert_eq!(args.command, Some(Command::Daemon));
        // `start_service` appends `daemon` after the forwarded arguments.
        let args = Args::try_parse_from(["roamkey", "--hidden", "daemon"]).expect("parse");
        assert!(args.hidden);
        assert_eq!(args.command, Some(Command::Daemon));
    }
}

#[cfg(test)]
mod legacy_import_tests {
    use super::*;

    /// A scratch directory removed (by its exact path) on drop.
    struct Scratch(PathBuf);

    impl Scratch {
        fn new(tag: &str) -> Self {
            let dir = env::temp_dir().join(format!(
                "roamkey-legacy-import-{tag}-{}-{:?}",
                std::process::id(),
                std::time::SystemTime::now()
            ));
            fs::create_dir(&dir).expect("create scratch dir");
            Scratch(dir)
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    const LEGACY_CONFIG: &str = "[[clients]]\nhostname = \"peer.local\"\nclipboard_send = true\n";
    const LEGACY_CERT: &str = "-----BEGIN PRIVATE KEY-----\nlegacy\n";

    /// `<scratch>/mousehop` with a config and certificate.
    fn legacy_dir(scratch: &Scratch) -> PathBuf {
        let dir = scratch.0.join(LEGACY_DIR_NAME);
        fs::create_dir(&dir).expect("legacy dir");
        fs::write(dir.join(CONFIG_FILE_NAME), LEGACY_CONFIG).expect("legacy config");
        fs::write(dir.join(LEGACY_CERT_FILE_NAME), LEGACY_CERT).expect("legacy cert");
        dir
    }

    fn listing(dir: &Path) -> Vec<(String, Vec<u8>)> {
        let mut entries: Vec<_> = fs::read_dir(dir)
            .expect("read dir")
            .map(|e| {
                let path = e.expect("entry").path();
                let name = path.file_name().unwrap().to_string_lossy().into_owned();
                let bytes = if path.is_file() {
                    fs::read(&path).expect("read")
                } else {
                    Vec::new()
                };
                (name, bytes)
            })
            .collect();
        entries.sort();
        entries
    }

    #[test]
    fn imports_config_and_renamed_certificate_without_touching_the_original() {
        let scratch = Scratch::new("copy");
        let legacy = legacy_dir(&scratch);
        let before = listing(&legacy);
        let new_dir = scratch.0.join("roamkey");

        let outcome = import_legacy_config(&new_dir, &legacy).expect("import");
        assert_eq!(
            outcome,
            LegacyImport::Imported {
                config: true,
                cert: true
            }
        );
        assert_eq!(
            fs::read_to_string(new_dir.join(CONFIG_FILE_NAME)).unwrap(),
            LEGACY_CONFIG
        );
        assert_eq!(
            fs::read_to_string(new_dir.join(CERT_FILE_NAME)).unwrap(),
            LEGACY_CERT
        );
        assert!(!new_dir.join(LEGACY_CERT_FILE_NAME).exists());
        assert_eq!(
            listing(&legacy),
            before,
            "the old directory must not change"
        );

        // The imported config reads like the original: the clipboard gate
        // is kept and the file gate follows it.
        let imported: ConfigToml =
            toml::from_str(&fs::read_to_string(new_dir.join(CONFIG_FILE_NAME)).unwrap())
                .expect("parse imported");
        let client: ConfigClient = imported.clients.unwrap().remove(0).into();
        assert!(client.clipboard_send && client.file_send);
        assert!(!client.clipboard_receive && !client.file_receive);
    }

    #[test]
    fn imports_only_once() {
        let scratch = Scratch::new("once");
        let legacy = legacy_dir(&scratch);
        let new_dir = scratch.0.join("roamkey");
        import_legacy_config(&new_dir, &legacy).expect("first import");

        // The user changes the new config; a later start must not
        // overwrite it from the old directory.
        fs::write(new_dir.join(CONFIG_FILE_NAME), "port = 4300\n").unwrap();
        let outcome = import_legacy_config(&new_dir, &legacy).expect("second start");
        assert_eq!(outcome, LegacyImport::Skipped);
        assert_eq!(
            fs::read_to_string(new_dir.join(CONFIG_FILE_NAME)).unwrap(),
            "port = 4300\n"
        );
    }

    #[test]
    fn imports_into_an_existing_directory_with_a_blank_config() {
        // An earlier start (any command-line call) already created our
        // directory with an empty or whitespace-only config.toml.
        for blank in ["", "  \n\t\n"] {
            let scratch = Scratch::new("blank");
            let legacy = legacy_dir(&scratch);
            let new_dir = scratch.0.join("roamkey");
            fs::create_dir(&new_dir).unwrap();
            fs::write(new_dir.join(CONFIG_FILE_NAME), blank).unwrap();

            let outcome = import_legacy_config(&new_dir, &legacy).expect("import");
            assert_eq!(
                outcome,
                LegacyImport::Imported {
                    config: true,
                    cert: true
                },
                "blank config {blank:?} must not count as our own"
            );
            assert_eq!(
                fs::read_to_string(new_dir.join(CONFIG_FILE_NAME)).unwrap(),
                LEGACY_CONFIG
            );
            assert_eq!(
                fs::read_to_string(new_dir.join(CERT_FILE_NAME)).unwrap(),
                LEGACY_CERT
            );
        }
    }

    #[test]
    fn imports_into_an_existing_empty_directory() {
        let scratch = Scratch::new("emptydir");
        let legacy = legacy_dir(&scratch);
        let new_dir = scratch.0.join("roamkey");
        fs::create_dir(&new_dir).unwrap();
        assert!(matches!(
            import_legacy_config(&new_dir, &legacy).expect("import"),
            LegacyImport::Imported { .. }
        ));
    }

    #[test]
    fn skipped_when_we_already_have_a_certificate() {
        let scratch = Scratch::new("owncert");
        let legacy = legacy_dir(&scratch);
        let new_dir = scratch.0.join("roamkey");
        fs::create_dir(&new_dir).unwrap();
        fs::write(new_dir.join(CERT_FILE_NAME), "own cert").unwrap();
        fs::write(new_dir.join(CONFIG_FILE_NAME), "").unwrap();
        let before = listing(&new_dir);

        let outcome = import_legacy_config(&new_dir, &legacy).expect("import");
        assert_eq!(outcome, LegacyImport::Skipped);
        assert_eq!(listing(&new_dir), before, "nothing may be overwritten");
    }

    #[test]
    fn skipped_when_we_already_have_a_non_blank_config() {
        let scratch = Scratch::new("ownconfig");
        let legacy = legacy_dir(&scratch);
        let new_dir = scratch.0.join("roamkey");
        fs::create_dir(&new_dir).unwrap();
        fs::write(new_dir.join(CONFIG_FILE_NAME), "port = 4300\n").unwrap();
        let before = listing(&new_dir);

        let outcome = import_legacy_config(&new_dir, &legacy).expect("import");
        assert_eq!(outcome, LegacyImport::Skipped);
        assert_eq!(listing(&new_dir), before, "nothing may be overwritten");
        assert!(!new_dir.join(CERT_FILE_NAME).exists());
    }

    #[test]
    fn skipped_without_a_previous_release() {
        let scratch = Scratch::new("absent");
        let new_dir = scratch.0.join("roamkey");
        let outcome =
            import_legacy_config(&new_dir, &scratch.0.join(LEGACY_DIR_NAME)).expect("import");
        assert_eq!(outcome, LegacyImport::Skipped);
        assert!(!new_dir.exists(), "a fresh install is left to Config::new");
    }

    #[test]
    fn copies_what_exists_when_the_certificate_is_missing() {
        let scratch = Scratch::new("nocert");
        let legacy = legacy_dir(&scratch);
        fs::remove_file(legacy.join(LEGACY_CERT_FILE_NAME)).unwrap();
        let new_dir = scratch.0.join("roamkey");

        let outcome = import_legacy_config(&new_dir, &legacy).expect("import");
        assert_eq!(
            outcome,
            LegacyImport::Imported {
                config: true,
                cert: false
            }
        );
        assert!(new_dir.join(CONFIG_FILE_NAME).exists());
        assert!(!new_dir.join(CERT_FILE_NAME).exists());
    }

    #[test]
    fn failure_rolls_back_and_the_next_start_retries() {
        let scratch = Scratch::new("fail");
        let legacy = legacy_dir(&scratch);
        // A certificate that cannot be copied (a directory in its place)
        // fails after the config was already copied.
        fs::remove_file(legacy.join(LEGACY_CERT_FILE_NAME)).unwrap();
        fs::create_dir(legacy.join(LEGACY_CERT_FILE_NAME)).unwrap();
        let before = listing(&legacy);
        let new_dir = scratch.0.join("roamkey");

        assert!(import_legacy_config(&new_dir, &legacy).is_err());
        assert!(
            !new_dir.exists(),
            "a directory created by the failed import is removed again"
        );
        assert_eq!(listing(&legacy), before);

        // Same failure into an existing directory with a blank config:
        // the copied config is removed, the directory is kept.
        fs::create_dir(&new_dir).unwrap();
        fs::write(new_dir.join(CONFIG_FILE_NAME), "").unwrap();
        // The startup wrapper only logs.
        import_legacy_config_logged(&new_dir, &legacy);
        assert!(new_dir.is_dir());
        assert!(
            listing(&new_dir).is_empty(),
            "a failed import must not leave partial files behind"
        );
        assert_eq!(listing(&legacy), before);

        // Once the cause is gone, the next start imports.
        fs::remove_dir(legacy.join(LEGACY_CERT_FILE_NAME)).unwrap();
        fs::write(legacy.join(LEGACY_CERT_FILE_NAME), LEGACY_CERT).unwrap();
        assert_eq!(
            import_legacy_config(&new_dir, &legacy).expect("retry"),
            LegacyImport::Imported {
                config: true,
                cert: true
            }
        );
        assert_eq!(
            fs::read_to_string(new_dir.join(CERT_FILE_NAME)).unwrap(),
            LEGACY_CERT
        );
    }
}
