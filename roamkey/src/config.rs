use crate::capture_test::TestCaptureArgs;
use crate::emulation_test::TestEmulationArgs;
use clap::{Parser, Subcommand, ValueEnum};
use notify::{EventKind, RecommendedWatcher, Watcher};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::env::{self, VarError};
use std::fmt::Display;
use std::fs::{self, File};
use std::io::Write;
use std::mem::ManuallyDrop;
use std::net::IpAddr;
use std::path::{Path, PathBuf};
use std::{collections::HashSet, io};
use thiserror::Error;
use toml;
use toml_edit::{self, DocumentMut};

use roamkey_cli::CliArgs;
use roamkey_ipc::arrangement::{Arrangement, Cell};
use roamkey_ipc::group::normalize_fingerprint;
use roamkey_ipc::{
    ClipboardSuppression, ConnectionMode, CrossingModifier, DEFAULT_PORT, DeviceOs,
    IncomingPeerConfig, Position, Role,
};

use crate::group::{GroupSettings, GroupStore, MemberInfo, StoredArrangement};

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
    /// Language of the interface and notifications, as a language code.
    /// Absent means following the system.
    ui_language: Option<String>,
    /// Look for new versions automatically. Absent means yes; only `false`
    /// is ever written.
    update_check: Option<bool>,
    /// The new version the user does not want to be reminded of.
    update_skip: Option<String>,
    /// What this computer is (data-model E01). Absent in configs written
    /// before roles existed: the role is then inferred from the content
    /// ([`infer_role`]) and only written once it really changes.
    role: Option<Role>,
    /// Certificate fingerprint of the host this computer belongs to.
    owner: Option<String>,
    /// Computer name of `owner`, shown while it is offline.
    owner_name: Option<String>,
    /// Ask before joining a host. Absent means no; only `true` is written.
    require_join_confirm: Option<bool>,
    /// The user disconnected from the host; no automatic joining until
    /// they act. Absent means no; only `true` is written.
    suspended: Option<bool>,
    /// Host: computers removed, ignored or deleted in the settings; not
    /// listed until the next discovery round (data-model E04). Absent
    /// when empty.
    #[serde(default)]
    dismissed: Option<Vec<String>>,
    /// Host: discovery round. Absent means 0.
    #[serde(default)]
    discover_round: Option<u32>,
    /// Member: host fingerprint -> the round in which it removed this
    /// computer. Absent when empty.
    #[serde(default)]
    declined_rounds: Option<BTreeMap<String, u32>>,
    /// Old host: fingerprint of the new host while a hand-over runs.
    #[serde(default)]
    handover_to: Option<String>,
    /// New host: members inherited with the hand-over that count as
    /// allowed until their connection exists. Absent when empty.
    #[serde(default)]
    handover_approved: Option<Vec<String>>,
    /// The screen arrangement (data-model E01). Absent when there is none.
    #[serde(default)]
    arrangement: Option<TomlArrangement>,
}

/// `[arrangement]` (data-model E01).
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
struct TomlArrangement {
    #[serde(default)]
    epoch: u32,
    #[serde(default)]
    seq: u32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    cell: Vec<TomlCell>,
}

/// `[[arrangement.cell]]` (data-model E02).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
struct TomlCell {
    fp: String,
    x: i64,
    y: i64,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    name: String,
    /// An unknown value (hand-edited, or from a later release) reads as
    /// none rather than making the whole file unreadable.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "known_os"
    )]
    os: Option<DeviceOs>,
}

fn known_os<'de, D: serde::Deserializer<'de>>(de: D) -> Result<Option<DeviceOs>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Os {
        Known(DeviceOs),
        Unknown(serde::de::IgnoredAny),
    }
    Ok(match Os::deserialize(de)? {
        Os::Known(os) => Some(os),
        Os::Unknown(_) => {
            log::warn!("config file: ignoring an unknown os in the arrangement");
            None
        }
    })
}

/// Farthest cell taken from the file, in either direction. Everybody in an
/// arrangement touches somebody, so a group is nowhere near this; a damaged
/// value must not overflow, and closing a gap this wide is still quick (the
/// search grows with its square: tens of thousands would stall the start).
const MAX_CELL_DISTANCE: i64 = 256;

fn cell_from_file(x: i64, y: i64) -> Option<Cell> {
    let coordinate = |v: i64| {
        (-MAX_CELL_DISTANCE..=MAX_CELL_DISTANCE)
            .contains(&v)
            .then_some(v as i32)
    };
    let cell = coordinate(x)
        .zip(coordinate(y))
        .map(|(x, y)| Cell::new(x, y));
    if cell.is_none() {
        log::warn!("config file: ignoring the cell ({x}, {y}): too far away");
    }
    cell
}

/// Role of a configuration without a `role` key (research R02): outgoing
/// connections mean the keyboard and mouse are here (host), even when
/// there are authorized incoming peers as well; only authorized incoming
/// peers means member; neither means standby.
fn infer_role(has_clients: bool, has_authorized: bool) -> Role {
    match (has_clients, has_authorized) {
        (true, _) => Role::Host,
        (false, true) => Role::Member,
        (false, false) => Role::Standby,
    }
}

impl ConfigToml {
    fn inferred_role(&self) -> Role {
        infer_role(
            self.clients.as_ref().is_some_and(|c| !c.is_empty()),
            self.authorized_fingerprints
                .as_ref()
                .is_some_and(|a| !a.is_empty()),
        )
    }

    fn group_settings(&self) -> GroupSettings {
        GroupSettings {
            role: self.role.unwrap_or_else(|| self.inferred_role()),
            owner: self.owner.clone(),
            owner_name: self.owner_name.clone(),
            require_join_confirm: self.require_join_confirm.unwrap_or(false),
            suspended: self.suspended.unwrap_or(false),
        }
    }

    fn set_group_settings(&mut self, settings: GroupSettings) {
        // Keep `role` implicit while it equals what reading the file would
        // infer anyway; once written it stays, so later changes to the
        // clients or authorizations cannot flip it.
        self.role =
            (self.role.is_some() || settings.role != self.inferred_role()).then_some(settings.role);
        self.owner = settings.owner.filter(|o| !o.is_empty());
        self.owner_name = settings.owner_name.filter(|n| !n.is_empty());
        self.require_join_confirm = settings.require_join_confirm.then_some(true);
        self.suspended = settings.suspended.then_some(true);
    }
}

/// Key prefix for connections without fingerprint while an arrangement is
/// computed (data-model E02); never written to `[arrangement]`.
const LEGACY_KEY_PREFIX: &str = "legacy:";

/// Normalize fingerprints, dropping (and logging) the malformed ones.
fn normalized_set<'a>(items: impl IntoIterator<Item = &'a String>) -> BTreeSet<String> {
    items
        .into_iter()
        .filter_map(|raw| {
            let norm = normalize_fingerprint(raw);
            if norm.is_none() {
                log::warn!("config file: ignoring a malformed fingerprint");
            }
            norm
        })
        .collect()
}

/// The side of the host whose neighbouring cell is `cell`, if any.
fn host_side(cell: Cell) -> Option<Position> {
    [
        Position::Left,
        Position::Right,
        Position::Top,
        Position::Bottom,
    ]
    .into_iter()
    .find(|side| Cell::ORIGIN.step(*side) == cell)
}

impl ConfigToml {
    /// The persisted part of the feature 003 state. Malformed fingerprints
    /// are dropped.
    fn group_store(&self) -> GroupStore {
        let arrangement = self.arrangement.as_ref().map(|a| {
            let mut info = BTreeMap::new();
            let mut cells = Vec::new();
            for c in &a.cell {
                let Some(fp) = normalize_fingerprint(&c.fp) else {
                    log::warn!(
                        "config file: ignoring an arrangement cell with a malformed fingerprint"
                    );
                    continue;
                };
                let Some(cell) = cell_from_file(c.x, c.y) else {
                    continue;
                };
                if !c.name.is_empty() || c.os.is_some() {
                    info.insert(
                        fp.clone(),
                        MemberInfo {
                            name: c.name.clone(),
                            os: c.os,
                        },
                    );
                }
                cells.push((fp, cell));
            }
            StoredArrangement {
                epoch: a.epoch,
                seq: a.seq,
                cells: cells.into_iter().collect(),
                info,
            }
        });
        GroupStore {
            arrangement,
            dismissed: normalized_set(self.dismissed.iter().flatten()),
            discover_round: self.discover_round.unwrap_or(0),
            declined_rounds: self
                .declined_rounds
                .iter()
                .flatten()
                .filter_map(|(k, r)| normalize_fingerprint(k).map(|k| (k, *r)))
                .collect(),
            handover_to: self.handover_to.as_deref().and_then(normalize_fingerprint),
            handover_approved: normalized_set(self.handover_approved.iter().flatten()),
        }
    }

    /// Replace the feature 003 keys; keys at their default are not written.
    fn set_group_store(&mut self, store: GroupStore) {
        self.arrangement = store.arrangement.map(|a| TomlArrangement {
            epoch: a.epoch,
            seq: a.seq,
            cell: a
                .cells
                .iter()
                .map(|(fp, cell)| {
                    let info = a.info.get(fp);
                    TomlCell {
                        fp: fp.to_string(),
                        x: cell.x.into(),
                        y: cell.y.into(),
                        name: info.map(|i| i.name.clone()).unwrap_or_default(),
                        os: info.and_then(|i| i.os),
                    }
                })
                .collect(),
        });
        self.dismissed =
            (!store.dismissed.is_empty()).then(|| store.dismissed.into_iter().collect());
        self.discover_round = (store.discover_round != 0).then_some(store.discover_round);
        self.declined_rounds = (!store.declined_rounds.is_empty()).then_some(store.declined_rounds);
        self.handover_to = store.handover_to;
        self.handover_approved = (!store.handover_approved.is_empty())
            .then(|| store.handover_approved.into_iter().collect());
    }

    /// Build the arrangement of a host configuration that predates it
    /// (data-model section 4). Returns whether anything changed.
    ///
    /// Runs only for a host without `[arrangement]` and with at least one
    /// connection; writing `[arrangement]` (even holding just the host) is
    /// what makes it happen once. Connections with a fingerprint go into
    /// `[arrangement]`, the others get their own `cell`; `position` is set
    /// to the host side a connection touches, and kept otherwise.
    fn migrate_legacy_arrangement(&mut self, host: &str) -> bool {
        if self.arrangement.is_some() || self.group_settings().role != Role::Host {
            return false;
        }
        let Some(host) = normalize_fingerprint(host) else {
            log::warn!("config file: cannot build the arrangement without the host fingerprint");
            return false;
        };
        let Some(clients) = self.clients.as_mut().filter(|c| !c.is_empty()) else {
            return false;
        };

        // One key per connection; repeated fingerprints and the host's own
        // are left alone (`from_legacy_sides` ignores them as well).
        let mut seen = BTreeSet::from([host.clone()]);
        let mut keyed: Vec<(usize, String)> = Vec::new();
        for (i, client) in clients.iter().enumerate() {
            let key = match client.fingerprint.as_deref().map(normalize_fingerprint) {
                Some(Some(fp)) => fp,
                _ => format!("{LEGACY_KEY_PREFIX}{i}"),
            };
            if seen.insert(key.clone()) {
                keyed.push((i, key));
            }
        }
        let sides: Vec<(String, Position)> = keyed
            .iter()
            .map(|(i, key)| (key.clone(), clients[*i].position.unwrap_or_default()))
            .collect();
        let full = Arrangement::from_legacy_sides(&host, &sides);

        // Only fingerprints are stored in `[arrangement]`, as computed: it may
        // be split until the manual connections are placed back (E03), the
        // same as `GroupState` saves it. Those keep their cell in their entry.
        let stored: Arrangement = full
            .iter()
            .filter(|(key, _)| !key.starts_with(LEGACY_KEY_PREFIX))
            .map(|(key, cell)| (key.to_string(), cell))
            .collect();

        for (i, key) in &keyed {
            let client = &mut clients[*i];
            let Some(cell) = full.get(key) else { continue };
            if key.starts_with(LEGACY_KEY_PREFIX) {
                client.cell = Some([cell.x.into(), cell.y.into()]);
            }
            match host_side(cell) {
                Some(side) if client.position.unwrap_or_default() != side => {
                    client.position = Some(side);
                }
                _ => {}
            }
        }

        self.arrangement = Some(TomlArrangement {
            epoch: 0,
            seq: 1,
            cell: stored
                .iter()
                .map(|(fp, cell)| TomlCell {
                    fp: fp.to_string(),
                    x: cell.x.into(),
                    y: cell.y.into(),
                    name: String::new(),
                    os: None,
                })
                .collect(),
        });
        true
    }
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
    /// Certificate fingerprint the peer must present (data-model E02).
    /// Absent on legacy manual connections: the peer is not verified.
    #[serde(default)]
    fingerprint: Option<String>,
    /// Created by discovery. Absent means no; only `true` is written.
    #[serde(default)]
    managed: Option<bool>,
    /// The pointer has entered this (managed) computer at least once,
    /// which opens clipboard and file sharing with it. Absent means no;
    /// only `true` is written.
    #[serde(default)]
    entered: Option<bool>,
    /// Grid cell `[x, y]` of an old manual connection without fingerprint
    /// (data-model E03). Connections with a fingerprint live in
    /// `[arrangement]`.
    #[serde(default)]
    cell: Option<[i64; 2]>,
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
    /// text of the config file as last loaded or saved by us; a file with
    /// this content holds nothing new, however old the event about it is
    disk_text: Option<String>,
    /// text of a save that is still in progress
    writing_text: Option<String>,
    /// Filesystem watcher. Once running it is never stopped: on macOS,
    /// `unwatch()`, a second `watch()` and dropping it all busy-wait for the
    /// watcher thread to be idle, which may never happen. Hence also
    /// `ManuallyDrop`; the thread ends with the process.
    watcher: ManuallyDrop<RecommendedWatcher>,
    /// whether `watcher` is running
    watching: bool,
    /// signalled when something happened to the config file
    watch_rx: tokio::sync::mpsc::Receiver<()>,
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
    /// See [`roamkey_ipc::ClientConfig::fingerprint`].
    pub fingerprint: Option<String>,
    /// See [`roamkey_ipc::ClientConfig::managed`].
    pub managed: bool,
    /// See [`roamkey_ipc::ClientConfig::entered`].
    pub entered: bool,
    /// Grid cell of an old manual connection without fingerprint.
    pub cell: Option<Cell>,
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
        let fingerprint = toml.fingerprint;
        let managed = toml.managed.unwrap_or(false);
        let entered = toml.entered.unwrap_or(false);
        let cell = toml.cell.and_then(|[x, y]| cell_from_file(x, y));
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
            fingerprint,
            managed,
            entered,
            cell,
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
        let fingerprint = client.fingerprint;
        let managed = client.managed.then_some(true);
        let entered = client.entered.then_some(true);
        let cell = client.cell.map(|c| [c.x.into(), c.y.into()]);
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
            fingerprint,
            managed,
            entered,
            cell,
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

        // Read before loading: an edit in between then counts as a change.
        let disk_text = fs::read_to_string(&config_path).ok();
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

        let (watcher, watch_rx) = new_watcher(config_path.clone())?;
        let mut config = Config {
            args,
            cert_path,
            config_path,
            config_dir,
            config_toml,
            config_file_unreadable,
            disk_text,
            writing_text: None,
            watcher: ManuallyDrop::new(watcher),
            watching: false,
            watch_rx,
        };
        config.watch()?;
        Ok(config)
    }

    /// Start watching the config directory, unless already running: a second
    /// `watch()` would stop the running watcher first (see `watcher`). After
    /// a failed attempt nothing runs, so trying again is safe.
    fn watch(&mut self) -> Result<(), notify::Error> {
        if !self.watching {
            self.watcher
                .watch(&self.config_dir, notify::RecursiveMode::NonRecursive)?;
            self.watching = true;
        }
        Ok(())
    }

    /// Wait until somebody else changed the configuration on disk; it is
    /// loaded then.
    pub async fn changed(&mut self) {
        loop {
            self.watch_rx.recv().await.expect("channel closed");
            match self.read_from_disk() {
                Ok(true) => return,
                Ok(false) => {}
                // Deleted or not readable right now: keep what we have.
                Err(e) => log::warn!("{:?}: {e}", self.config_path),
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

    /// The stored language code as it is in the file, known or not; `None`
    /// means following the system.
    pub fn ui_language(&self) -> Option<String> {
        self.config_toml
            .as_ref()
            .and_then(|c| c.ui_language.clone())
    }

    /// `None` removes the key. Does not touch the file.
    pub fn set_ui_language(&mut self, value: Option<&str>) {
        self.config_toml
            .get_or_insert_with(Default::default)
            .ui_language = value.map(str::to_owned);
    }

    /// Set the language and write the file; if that fails, the previous
    /// language is kept.
    pub async fn save_ui_language(&mut self, value: Option<&str>) -> Result<(), io::Error> {
        let previous = self.ui_language();
        self.set_ui_language(value);
        let res = self.write_back().await;
        if res.is_err() {
            self.set_ui_language(previous.as_deref());
        }
        res
    }

    /// Whether to look for new versions automatically. Defaults to true.
    pub fn update_check(&self) -> bool {
        self.config_toml
            .as_ref()
            .and_then(|c| c.update_check)
            .unwrap_or(true)
    }

    /// Only `false` is persisted; `true` is the implicit default.
    pub fn set_update_check(&mut self, enabled: bool) {
        self.config_toml
            .get_or_insert_with(Default::default)
            .update_check = (!enabled).then_some(false);
    }

    /// The new version the user does not want to be reminded of.
    pub fn update_skip(&self) -> Option<String> {
        self.config_toml
            .as_ref()
            .and_then(|c| c.update_skip.clone())
    }

    pub fn set_update_skip(&mut self, version: Option<&str>) {
        self.config_toml
            .get_or_insert_with(Default::default)
            .update_skip = version.map(str::to_owned);
    }

    /// Role, owner and join settings (data-model E01). Without a stored
    /// `role` the role is inferred from the clients and authorized peers
    /// currently in the configuration (research R02).
    pub fn group_settings(&self) -> GroupSettings {
        self.config_toml
            .as_ref()
            .map(ConfigToml::group_settings)
            .unwrap_or_default()
    }

    /// Store role, owner and join settings. Keys holding their default are
    /// not written; `role` is written only once it differs from what would
    /// be inferred, and stays written after that. Call it after
    /// [`Self::set_clients`] and [`Self::set_authorized_keys`] when saving
    /// everything, so the comparison sees the final content.
    pub fn set_group_settings(&mut self, settings: GroupSettings) {
        self.config_toml
            .get_or_insert_with(Default::default)
            .set_group_settings(settings);
    }

    /// Arrangement, dismissed computers, rounds and hand-over marks
    /// (contracts section 7). Defaults when nothing is stored.
    pub fn group_store(&self) -> GroupStore {
        self.config_toml
            .as_ref()
            .map(ConfigToml::group_store)
            .unwrap_or_default()
    }

    /// Store everything [`Self::group_store`] reads. Keys at their default
    /// are not written. Does not touch the file; call [`Self::write_back`].
    pub fn set_group_store(&mut self, store: GroupStore) {
        self.config_toml
            .get_or_insert_with(Default::default)
            .set_group_store(store);
    }

    /// First start of a host configuration without `[arrangement]`: build
    /// it from the connections' `position` (data-model section 4).
    /// `host` is this computer's fingerprint. Returns whether the
    /// configuration changed, in which case the caller saves it right
    /// away. Later calls return false because `[arrangement]` exists.
    /// Nothing is written to disk here.
    pub fn migrate_legacy_arrangement(&mut self, host: &str) -> bool {
        self.config_toml
            .as_mut()
            .is_some_and(|c| c.migrate_legacy_arrangement(host))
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

    /// Load the config file if somebody else changed it. Returns whether the
    /// configuration is different now.
    fn read_from_disk(&mut self) -> Result<bool, io::Error> {
        let text = fs::read_to_string(&self.config_path)?;
        // Our own save. The configuration in memory may be newer already and
        // must not be reverted to it.
        if [&self.disk_text, &self.writing_text]
            .into_iter()
            .any(|own| own.as_ref() == Some(&text))
        {
            return Ok(false);
        }
        log::info!("reading config from {:?}", self.config_path);

        let current_config = match text.parse::<DocumentMut>() {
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
                self.disk_text = Some(text);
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

        /* Known before it can be seen on disk; `read_from_disk` tells our
         * saves from edits by this. */
        self.writing_text = Some(new_config.clone());

        /* Offload the write — and especially the fsync — to the
         * blocking pool. `sync_all()` can stall for many ms on a
         * busy disk, and `write_back` runs on the single-threaded
         * runtime that also drains captured input events; a
         * synchronous fsync here would briefly stall forwarding.
         * Serializing the TOML above is cheap and stays inline;
         * only the I/O is offloaded. The watcher keeps running
         * (see `watcher`). */
        let path = self.config_path().to_path_buf();
        let (res, disk_text) = tokio::task::spawn_blocking(move || {
            let res = path
                .parent()
                .map_or(Ok(()), fs::create_dir_all)
                .and_then(|()| replace_file(&path, new_config.as_bytes()));
            // A failed save may leave anything behind; that is no edit either.
            let disk_text = match res {
                Ok(()) => Some(new_config),
                Err(_) => fs::read_to_string(&path).ok(),
            };
            (res, disk_text)
        })
        .await
        .expect("config write task panicked");
        self.writing_text = None;
        if disk_text.is_some() {
            self.disk_text = disk_text;
        }

        // Only does something if the directory was missing until now.
        if let Err(e) = self.watch() {
            log::warn!("cannot watch {:?}: {e}", self.config_dir);
        }

        res
    }
}

/// A watcher (not started yet) that signals when something happens to
/// `config_path`.
///
/// The callback must not block: the watcher thread has to become idle for
/// notify to be able to stop it, and nobody receives while a save is in
/// progress or during startup. One pending signal is enough, since the file is
/// read after receiving it; this also merges the events of one save.
fn new_watcher(
    config_path: PathBuf,
) -> Result<(RecommendedWatcher, tokio::sync::mpsc::Receiver<()>), notify::Error> {
    let (tx, rx) = tokio::sync::mpsc::channel(1);
    let watcher = RecommendedWatcher::new(
        move |event: Result<notify::Event, notify::Error>| {
            let relevant = match event {
                Ok(event) => {
                    event.paths.contains(&config_path)
                        && matches!(
                            event.kind,
                            EventKind::Create(_) | EventKind::Modify(_) | EventKind::Remove(_)
                        )
                }
                Err(e) => {
                    log::warn!("watching {config_path:?}: {e}");
                    false
                }
            };
            if relevant {
                let _ = tx.try_send(());
            }
        },
        notify::Config::default(),
    )?;
    Ok((watcher, rx))
}

/// Where writing to `path` ends up: symbolic links are followed (also one
/// whose target does not exist yet), so the link itself stays.
fn link_target(path: &Path) -> PathBuf {
    if let Ok(real) = fs::canonicalize(path) {
        return real;
    }
    let mut target = path.to_path_buf();
    for _ in 0..32 {
        let Ok(next) = fs::read_link(&target) else {
            break;
        };
        target = match target.parent() {
            Some(dir) => dir.join(next),
            None => next,
        };
    }
    target
}

/// Replace the content of `path` so that a crash or power loss leaves
/// either the old or the new content: written and synced next to it, then
/// renamed over it (which also replaces an existing file on Windows). Keeps
/// the permissions of the existing file.
fn replace_file(path: &Path, content: &[u8]) -> io::Result<()> {
    let target = link_target(path);
    let mut name = std::ffi::OsString::from(".");
    name.push(target.file_name().unwrap_or("config".as_ref()));
    name.push(format!(".{}.tmp", std::process::id()));
    let temp = target.with_file_name(name);

    let write = |file: &Path| -> io::Result<()> {
        let mut f = File::create(file)?;
        f.write_all(content)?;
        f.sync_all()
    };
    let prepared = (|| {
        let mut f = File::create(&temp)?;
        if let Ok(meta) = fs::metadata(&target) {
            // Before the content, so it is never readable more widely.
            f.set_permissions(meta.permissions())?;
        }
        f.write_all(content)?;
        f.sync_all()
    })();
    if let Err(e) = prepared {
        let _ = fs::remove_file(&temp);
        // Only the file itself may be writable here. With any other error
        // (a full disk) the old content has to stay as it is.
        if matches!(
            e.kind(),
            io::ErrorKind::PermissionDenied | io::ErrorKind::ReadOnlyFilesystem
        ) {
            log::warn!("cannot create a file next to {target:?} ({e}); writing it in place");
            return write(&target);
        }
        return Err(e);
    }
    if let Err(e) = fs::rename(&temp, &target) {
        // E.g. a file mounted on its own, which cannot be replaced.
        log::warn!("cannot replace {target:?} ({e}); writing it in place");
        let written = write(&target);
        if written.is_ok() {
            let _ = fs::remove_file(&temp);
        } else {
            log::error!("the configuration was saved as {temp:?} instead");
        }
        return written;
    }
    #[cfg(unix)]
    if let Some(dir) = target.parent() {
        // Makes the rename itself durable; not every file system can.
        let _ = File::open(dir).and_then(|d| d.sync_all());
    }
    Ok(())
}

#[cfg(test)]
mod replace_file_tests {
    use super::*;

    pub(crate) struct Dir(pub(crate) PathBuf);

    impl Dir {
        pub(crate) fn new(name: &str) -> Self {
            let dir =
                env::temp_dir().join(format!("roamkey-replace-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir(&dir).unwrap();
            Self(dir)
        }

        fn names(&self) -> Vec<String> {
            let mut names: Vec<_> = fs::read_dir(&self.0)
                .unwrap()
                .map(|e| e.unwrap().file_name().into_string().unwrap())
                .collect();
            names.sort();
            names
        }
    }

    impl Drop for Dir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn creates_and_replaces_without_leaving_anything_behind() {
        let dir = Dir::new("plain");
        let path = dir.0.join("config.toml");
        replace_file(&path, b"first, longer").unwrap();
        replace_file(&path, b"second").unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"second");
        assert_eq!(dir.names(), ["config.toml"]);
    }

    #[cfg(unix)]
    #[test]
    fn d11_the_old_file_is_replaced_not_emptied() {
        use std::io::Read;
        use std::os::unix::fs::PermissionsExt;
        let dir = Dir::new("open");
        let path = dir.0.join("config.toml");
        fs::write(&path, "old").unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
        let mut old = File::open(&path).unwrap();
        replace_file(&path, b"new").unwrap();
        // Whoever has the old file open still sees all of it: it was never
        // truncated.
        let mut content = String::new();
        old.read_to_string(&mut content).unwrap();
        assert_eq!(content, "old");
        assert_eq!(fs::read(&path).unwrap(), b"new");
        let mode = fs::metadata(&path).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
    }

    #[cfg(unix)]
    #[test]
    fn a_symbolic_link_stays_and_its_target_is_written() {
        use std::os::unix::fs::symlink;
        let dir = Dir::new("link");
        let elsewhere = Dir::new("link-target");
        let real = elsewhere.0.join("real.toml");
        let link = dir.0.join("config.toml");
        symlink(&real, &link).unwrap();
        // First a link to nothing, then to an existing file.
        for content in ["one", "two"] {
            replace_file(&link, content.as_bytes()).unwrap();
            assert!(fs::symlink_metadata(&link).unwrap().is_symlink());
            assert_eq!(fs::read_to_string(&real).unwrap(), content);
        }
        assert_eq!(dir.names(), ["config.toml"]);
        assert_eq!(elsewhere.names(), ["real.toml"]);
    }

    #[cfg(unix)]
    #[test]
    fn a_writable_file_in_a_read_only_directory_is_still_saved() {
        use std::os::unix::fs::PermissionsExt;
        let dir = Dir::new("readonly");
        let path = dir.0.join("config.toml");
        fs::write(&path, "old").unwrap();
        fs::set_permissions(&dir.0, fs::Permissions::from_mode(0o500)).unwrap();
        let saved = replace_file(&path, b"new");
        fs::set_permissions(&dir.0, fs::Permissions::from_mode(0o700)).unwrap();
        saved.unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"new");
        assert_eq!(dir.names(), ["config.toml"]);
    }
}

#[cfg(test)]
mod watch_tests {
    use super::connection_mode_tests::config_at;
    use super::replace_file_tests::Dir;
    use super::*;
    use std::time::Duration;
    use tokio::time::timeout;

    /// Upper limit for something that has to happen.
    const LIMIT: Duration = Duration::from_secs(20);
    /// How long to look for something that must not happen.
    const QUIET: Duration = Duration::from_millis(300);

    /// A config in `dir`, saved once and being watched. Events carry the real
    /// path, which on macOS differs from the temporary directory's.
    async fn watched(dir: &Path) -> Config {
        let mut config = config_at(fs::canonicalize(dir).unwrap().join("config.toml"));
        config.write_back().await.unwrap();
        assert!(config.watching);
        config
    }

    /// Run `edit` (an external edit) until it is noticed. Repeated because the
    /// system may need a moment before it reports events.
    async fn noticed(config: &mut Config, new_port: u16, edit: impl Fn(&str)) {
        let text = format!("port = {new_port}\n");
        timeout(LIMIT, async {
            loop {
                edit(&text);
                // An edit in place may be seen half done; look again then.
                let changed = timeout(Duration::from_secs(1), config.changed()).await;
                if changed.is_ok() && port(config) == Some(new_port) {
                    break;
                }
            }
        })
        .await
        .expect("external edit not noticed");
    }

    fn port(config: &Config) -> Option<u16> {
        config.config_toml.as_ref().unwrap().port
    }

    fn set_port(config: &mut Config, port: u16) {
        config.config_toml.as_mut().unwrap().port = Some(port);
    }

    #[tokio::test]
    async fn many_saves_do_not_hang_and_are_not_external_changes() {
        let dir = Dir::new("watch-saves");
        let mut config = watched(&dir.0).await;
        // Nobody receives the events meanwhile, as in the service.
        timeout(Duration::from_secs(60), async {
            for n in 1..=200 {
                set_port(&mut config, n);
                config.write_back().await.unwrap();
            }
        })
        .await
        .expect("saving hangs");
        // Not saved yet; must survive the events of the saves.
        set_port(&mut config, 9999);
        assert!(timeout(QUIET, config.changed()).await.is_err());
        assert_eq!(port(&config), Some(9999));
        // Still watching.
        let path = config.config_path.clone();
        noticed(&mut config, 1000, |text| fs::write(&path, text).unwrap()).await;
    }

    #[tokio::test]
    async fn external_edits_are_noticed_however_they_are_saved() {
        let dir = Dir::new("watch-edits");
        let mut config = watched(&dir.0).await;
        let path = config.config_path.clone();
        let temp = path.with_extension("swp");

        noticed(&mut config, 1001, |text| fs::write(&path, text).unwrap()).await;
        noticed(&mut config, 1002, |text| {
            fs::write(&temp, text).unwrap();
            fs::rename(&temp, &path).unwrap();
        })
        .await;
        // The events of one edit are not reported again.
        assert!(timeout(QUIET, config.changed()).await.is_err());

        // Deleted or broken: the configuration stays and watching goes on.
        fs::remove_file(&path).unwrap();
        assert!(timeout(QUIET, config.changed()).await.is_err());
        fs::write(&temp, "port = = 1").unwrap();
        fs::rename(&temp, &path).unwrap();
        assert!(timeout(QUIET, config.changed()).await.is_err());
        assert_eq!(port(&config), Some(1002));
        noticed(&mut config, 1003, |text| fs::write(&path, text).unwrap()).await;
    }

    #[tokio::test]
    async fn late_events_of_own_saves_do_not_revert_the_memory() {
        let dir = Dir::new("watch-late");
        let mut config = config_at(dir.0.join("config.toml"));
        set_port(&mut config, 1);
        config.write_back().await.unwrap();
        let first = fs::read_to_string(&config.config_path).unwrap();

        // Saved, then changed in memory.
        set_port(&mut config, 2);
        assert!(!config.read_from_disk().unwrap());
        assert_eq!(port(&config), Some(2));

        // The next save is in progress: the file may have either content.
        let second = first.replace("port = 1", "port = 2");
        assert_ne!(first, second);
        config.writing_text = Some(second.clone());
        set_port(&mut config, 3);
        for text in [&first, &second] {
            fs::write(&config.config_path, text).unwrap();
            assert!(!config.read_from_disk().unwrap());
            assert_eq!(port(&config), Some(3));
        }

        // Going back to an older save by hand is an edit.
        config.write_back().await.unwrap();
        fs::write(&config.config_path, &first).unwrap();
        assert!(config.read_from_disk().unwrap());
        assert_eq!(port(&config), Some(1));
        // And so is undoing an edit that was loaded.
        fs::write(&config.config_path, "port = 7").unwrap();
        assert!(config.read_from_disk().unwrap());
        fs::write(&config.config_path, &first).unwrap();
        assert!(config.read_from_disk().unwrap());
        assert_eq!(port(&config), Some(1));
    }

    #[tokio::test]
    async fn watching_starts_once_the_first_save_creates_the_directory() {
        let dir = Dir::new("watch-new");
        let config_dir = fs::canonicalize(&dir.0).unwrap().join("new");
        let path = config_dir.join("config.toml");
        let mut config = config_at(path.clone());
        assert!(config.watch().is_err());
        assert!(!config.watching);

        config.write_back().await.unwrap();
        assert!(config.watching);
        noticed(&mut config, 1001, |text| fs::write(&path, text).unwrap()).await;
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn a_symbolic_link_pointed_elsewhere_is_an_edit() {
        use std::os::unix::fs::symlink;
        let dir = Dir::new("watch-link");
        let elsewhere = Dir::new("watch-link-target");
        let path = fs::canonicalize(&dir.0).unwrap().join("config.toml");
        symlink(elsewhere.0.join("a.toml"), &path).unwrap();
        let mut config = watched(&dir.0).await;
        assert!(elsewhere.0.join("a.toml").exists());

        let other = elsewhere.0.join("b.toml");
        noticed(&mut config, 1001, |text| {
            fs::write(&other, text).unwrap();
            fs::remove_file(&path).unwrap();
            symlink(&other, &path).unwrap();
        })
        .await;
    }

    /// FSEvents watches a path, not a directory object.
    #[cfg(target_os = "macos")]
    #[tokio::test]
    async fn watching_survives_a_deleted_and_recreated_directory() {
        let dir = Dir::new("watch-recreated");
        let config_dir = dir.0.join("config");
        fs::create_dir(&config_dir).unwrap();
        let mut config = watched(&config_dir).await;
        fs::remove_dir_all(&config_dir).unwrap();
        config.write_back().await.unwrap();
        let path = config.config_path.clone();
        noticed(&mut config, 1001, |text| fs::write(&path, text).unwrap()).await;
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
            fingerprint: None,
            managed: false,
            entered: false,
            cell: None,
        }
    }

    fn config_with_no_clients() -> Config {
        config_at(PathBuf::new())
    }

    /// Defaults in memory, to be saved at `config_path`; not watching yet.
    pub(crate) fn config_at(config_path: PathBuf) -> Config {
        let (watcher, watch_rx) = new_watcher(config_path.clone()).expect("create config watcher");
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
            config_dir: config_path.parent().unwrap_or(Path::new("")).to_path_buf(),
            config_path,
            config_toml: Some(ConfigToml::default()),
            config_file_unreadable: false,
            disk_text: None,
            writing_text: None,
            watcher: ManuallyDrop::new(watcher),
            watching: false,
            watch_rx,
        }
    }

    #[test]
    fn load_distinguishes_missing_unreadable_and_valid_files() {
        let dir = env::temp_dir().join(format!(
            "roamkey-config-load-{}-{:016x}",
            std::process::id(),
            crate::file_transfer::tls::random_u64()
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
    fn update_check_defaults_on_and_only_false_is_written() {
        let mut config = config_with_no_clients();
        assert!(config.update_check());
        let (text, _) = save_and_reload(config.config_toml.as_ref().expect("config"));
        assert!(!text.contains("update_check"), "{text}");

        config.set_update_check(false);
        assert!(!config.update_check());
        let (text, reloaded) = save_and_reload(config.config_toml.as_ref().expect("config"));
        assert!(text.contains("update_check = false"), "{text}");
        assert!(!config_with_toml(reloaded).update_check());

        config.set_update_check(true);
        assert!(config.update_check());
        let (text, _) = save_and_reload(config.config_toml.as_ref().expect("config"));
        assert!(!text.contains("update_check"), "{text}");
    }

    #[test]
    fn the_skipped_version_is_kept_and_removed_again() {
        let mut config = config_with_no_clients();
        assert_eq!(config.update_skip(), None);

        config.set_update_skip(Some("0.21.0"));
        let (text, reloaded) = save_and_reload(config.config_toml.as_ref().expect("config"));
        assert!(text.contains("update_skip = \"0.21.0\""), "{text}");
        let reloaded = config_with_toml(reloaded);
        assert_eq!(reloaded.update_skip().as_deref(), Some("0.21.0"));

        config.set_update_skip(None);
        let (text, _) = save_and_reload(config.config_toml.as_ref().expect("config"));
        assert!(!text.contains("update_skip"), "{text}");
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
    fn ui_language_defaults_to_the_system_and_is_removed_again() {
        let mut config = config_with_no_clients();
        assert_eq!(config.ui_language(), None);
        let (text, _) = save_and_reload(config.config_toml.as_ref().expect("config"));
        assert!(!text.contains("ui_language"), "{text}");

        config.set_ui_language(Some("ja"));
        let (text, reloaded) = save_and_reload(config.config_toml.as_ref().expect("config"));
        assert!(text.contains("ui_language = \"ja\""), "{text}");
        let mut config = config_with_toml(reloaded);
        assert_eq!(config.ui_language().as_deref(), Some("ja"));

        config.set_ui_language(None);
        assert_eq!(config.ui_language(), None);
        let (text, _) = save_and_reload(config.config_toml.as_ref().expect("config"));
        assert!(!text.contains("ui_language"), "{text}");
    }

    #[test]
    fn unknown_ui_language_is_read_as_is_and_the_file_is_left_alone() {
        let dir = super::replace_file_tests::Dir::new("ui-language-unknown");
        let mut config = config_at(dir.0.join("config.toml"));
        let text = "# mine\nui_language = \"xx-Unknown\"\n";
        fs::write(&config.config_path, text).unwrap();
        assert!(config.read_from_disk().unwrap());
        assert_eq!(config.ui_language().as_deref(), Some("xx-Unknown"));
        assert_eq!(fs::read_to_string(&config.config_path).unwrap(), text);
    }

    #[tokio::test]
    async fn ui_language_is_kept_when_saving_fails() {
        let dir = super::replace_file_tests::Dir::new("ui-language-save");
        let mut config = config_at(dir.0.join("config.toml"));
        config.save_ui_language(Some("ja")).await.unwrap();
        assert_eq!(config.ui_language().as_deref(), Some("ja"));
        let text = fs::read_to_string(&config.config_path).unwrap();
        assert!(text.contains("ui_language = \"ja\""), "{text}");

        // A file where the config directory should be.
        let blocker = dir.0.join("blocker");
        fs::write(&blocker, "").unwrap();
        let good_path = std::mem::replace(&mut config.config_path, blocker.join("config.toml"));
        assert!(config.save_ui_language(Some("ko")).await.is_err());
        assert_eq!(config.ui_language().as_deref(), Some("ja"));
        assert!(config.save_ui_language(None).await.is_err());
        assert_eq!(config.ui_language().as_deref(), Some("ja"));

        config.config_path = good_path;
        config.save_ui_language(None).await.unwrap();
        assert_eq!(config.ui_language(), None);
        let text = fs::read_to_string(&config.config_path).unwrap();
        assert!(!text.contains("ui_language"), "{text}");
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

/// Helpers for tests in other modules.
#[cfg(test)]
pub(crate) mod tests_support {
    use super::*;

    /// A client as read from one `[[clients]]` table of `config.toml`.
    pub(crate) fn client_from_toml(text: &str) -> ConfigClient {
        toml::from_str::<TomlClient>(text)
            .expect("parse client")
            .into()
    }
}

#[cfg(test)]
mod group_settings_tests {
    use super::*;

    const FP_A: &str = "0a:1b:2c:3d:4e:5f:60:71:82:93:a4:b5:c6:d7:e8:f9:0a:1b:2c:3d:4e:5f:60:71:82:93:a4:b5:c6:d7:e8:f9";
    const FP_B: &str = "f0:e1:d2:c3:b4:a5:96:87:78:69:5a:4b:3c:2d:1e:0f:f0:e1:d2:c3:b4:a5:96:87:78:69:5a:4b:3c:2d:1e:0f";

    fn parse(text: &str) -> ConfigToml {
        toml::from_str(text).expect("parse config.toml")
    }

    /// Serialize the way `Config::write_back` does and parse it again.
    fn save_and_reload(config: &ConfigToml) -> (String, ConfigToml) {
        let text = toml_edit::ser::to_string_pretty(config).expect("serialize config");
        let reloaded = parse(&text);
        (text, reloaded)
    }

    const ONE_CLIENT: &str =
        "[[clients]]\nhostname = \"sample-peer.local\"\nposition = \"right\"\n";
    const ONE_AUTHORIZED: &str = "[authorized_fingerprints]\n\"0a:1b\" = \"sample-desc\"\n";

    #[test]
    fn role_is_inferred_from_outgoing_clients_only() {
        assert_eq!(parse(ONE_CLIENT).group_settings().role, Role::Host);
    }

    #[test]
    fn role_is_inferred_from_authorized_peers_only() {
        assert_eq!(parse(ONE_AUTHORIZED).group_settings().role, Role::Member);
    }

    #[test]
    fn role_is_inferred_as_standby_without_either() {
        assert_eq!(parse("").group_settings().role, Role::Standby);
        assert_eq!(
            ConfigToml::default().group_settings(),
            GroupSettings::default()
        );
        // An empty list counts as none.
        assert_eq!(
            parse("clients = []\n[authorized_fingerprints]\n")
                .group_settings()
                .role,
            Role::Standby
        );
    }

    #[test]
    fn role_is_inferred_as_host_with_both() {
        let both = format!("{ONE_CLIENT}\n{ONE_AUTHORIZED}");
        assert_eq!(parse(&both).group_settings().role, Role::Host);
    }

    #[test]
    fn inferred_role_is_not_written_back() {
        for text in ["", ONE_CLIENT, ONE_AUTHORIZED] {
            let mut config = parse(text);
            let settings = config.group_settings();
            config.set_group_settings(settings.clone());
            let (saved, reloaded) = save_and_reload(&config);
            assert!(!saved.contains("role"), "{saved}");
            assert_eq!(reloaded.group_settings(), settings);
        }
    }

    #[test]
    fn new_keys_at_their_defaults_are_not_written() {
        let mut config = ConfigToml::default();
        config.set_group_settings(GroupSettings::default());
        let (saved, reloaded) = save_and_reload(&config);
        for key in [
            "role",
            "owner",
            "owner_name",
            "require_join_confirm",
            "suspended",
        ] {
            assert!(!saved.contains(key), "{key} written: {saved}");
        }
        assert_eq!(reloaded, config);
        assert_eq!(reloaded.group_settings(), GroupSettings::default());

        // Empty strings count as absent.
        config.set_group_settings(GroupSettings {
            owner: Some(String::new()),
            owner_name: Some(String::new()),
            ..Default::default()
        });
        let (saved, _) = save_and_reload(&config);
        assert!(!saved.contains("owner"), "{saved}");
    }

    #[test]
    fn group_settings_roundtrip_and_role_is_written_once_it_changes() {
        let mut config = ConfigToml::default();
        let member = GroupSettings {
            role: Role::Member,
            owner: Some(FP_A.into()),
            owner_name: Some("sample-host".into()),
            require_join_confirm: true,
            suspended: true,
        };
        config.set_group_settings(member.clone());
        let (saved, reloaded) = save_and_reload(&config);
        assert!(saved.contains("role = \"member\""), "{saved}");
        assert!(saved.contains("require_join_confirm = true"), "{saved}");
        assert!(saved.contains("suspended = true"), "{saved}");
        assert_eq!(reloaded.group_settings(), member);

        // Back to standby: the role stays written (it would otherwise be
        // inferred again from whatever the file holds).
        let mut config = reloaded;
        config.set_group_settings(GroupSettings::default());
        let (saved, reloaded) = save_and_reload(&config);
        assert!(saved.contains("role = \"standby\""), "{saved}");
        assert!(!saved.contains("suspended"), "{saved}");
        assert!(!saved.contains("require_join_confirm"), "{saved}");
        assert_eq!(reloaded.group_settings(), GroupSettings::default());
    }

    #[test]
    fn stored_role_wins_over_inference() {
        let text = format!("role = \"standby\"\n{ONE_CLIENT}");
        assert_eq!(parse(&text).group_settings().role, Role::Standby);
        // A host that later loses its clients keeps its role.
        let mut config = parse(ONE_CLIENT);
        config.clients = None;
        config.set_group_settings(GroupSettings {
            role: Role::Host,
            ..Default::default()
        });
        let (_, reloaded) = save_and_reload(&config);
        assert_eq!(reloaded.group_settings().role, Role::Host);
    }

    fn sample_client(fingerprint: Option<&str>, managed: bool) -> ConfigClient {
        let mut client: ConfigClient = parse(ONE_CLIENT).clients.unwrap().remove(0).into();
        client.fingerprint = fingerprint.map(Into::into);
        client.managed = managed;
        client
    }

    #[test]
    fn client_fingerprint_and_managed_roundtrip() {
        let toml: TomlClient = sample_client(Some(FP_B), true).into();
        assert_eq!(toml.fingerprint.as_deref(), Some(FP_B));
        assert_eq!(toml.managed, Some(true));
        let config = ConfigToml {
            clients: Some(vec![toml]),
            ..Default::default()
        };
        let (saved, reloaded) = save_and_reload(&config);
        assert!(saved.contains("managed = true"), "{saved}");
        let back: ConfigClient = reloaded.clients.unwrap().remove(0).into();
        assert_eq!(back.fingerprint.as_deref(), Some(FP_B));
        assert!(back.managed);
    }

    #[test]
    fn client_fingerprint_and_managed_defaults_are_not_written() {
        let toml: TomlClient = sample_client(None, false).into();
        assert_eq!(toml.fingerprint, None);
        assert_eq!(toml.managed, None);
        let config = ConfigToml {
            clients: Some(vec![toml.clone()]),
            ..Default::default()
        };
        let (saved, reloaded) = save_and_reload(&config);
        assert!(!saved.contains("fingerprint"), "{saved}");
        assert!(!saved.contains("managed"), "{saved}");
        assert_eq!(reloaded.clients.unwrap()[0], toml);
    }

    #[test]
    fn client_entered_is_written_only_when_true() {
        // Not entered yet: no key.
        let toml: TomlClient = sample_client(Some(FP_A), true).into();
        assert_eq!(toml.entered, None);
        let config = ConfigToml {
            clients: Some(vec![toml]),
            ..Default::default()
        };
        let (saved, reloaded) = save_and_reload(&config);
        assert!(!saved.contains("entered"), "{saved}");
        let back: ConfigClient = reloaded.clients.unwrap().remove(0).into();
        assert!(back.managed && !back.entered);

        // Entered: `entered = true`, read back as such.
        let mut client = sample_client(Some(FP_A), true);
        client.entered = true;
        let config = ConfigToml {
            clients: Some(vec![client.into()]),
            ..Default::default()
        };
        let (saved, reloaded) = save_and_reload(&config);
        assert!(saved.contains("entered = true"), "{saved}");
        let back: ConfigClient = reloaded.clients.unwrap().remove(0).into();
        assert!(back.managed && back.entered);
    }

    #[test]
    fn legacy_clients_read_as_not_entered_and_not_gated() {
        // A `[[clients]]` table written before the key existed.
        let back: ConfigClient = parse(ONE_CLIENT).clients.unwrap().remove(0).into();
        assert!(!back.entered);
        assert!(!back.managed, "a legacy client is manual, so never gated");
    }

    /// Everything a legacy sample sets, as read through the public types.
    fn effective(config: &ConfigToml) -> (Vec<String>, HashMap<String, IncomingPeerConfig>) {
        let clients = config
            .clients
            .clone()
            .unwrap_or_default()
            .into_iter()
            .map(|c| {
                let c: ConfigClient = c.into();
                let mut ips: Vec<_> = c.ips.iter().collect();
                ips.sort();
                format!(
                    "{:?} {ips:?} {} {:?} {} {:?} {:?} {:?} {} {} {} {} {} {} {:?} {:?} {}",
                    c.hostname,
                    c.port,
                    c.pos,
                    c.active,
                    c.enter_hook,
                    c.mode,
                    c.network_locks,
                    c.clipboard_send,
                    c.clipboard_receive,
                    c.file_send,
                    c.file_receive,
                    c.command_as_ctrl,
                    c.require_crossing_modifier,
                    c.crossing_modifier,
                    c.fingerprint,
                    c.managed,
                )
            })
            .collect();
        (
            clients,
            config.authorized_fingerprints.clone().unwrap_or_default(),
        )
    }

    /// The three sanitized configs from the 001 acceptance run: the
    /// center Mac had two outgoing connections, the side Macs only
    /// authorized incoming peers.
    #[test]
    fn legacy_samples_infer_roles_and_keep_their_settings() {
        let samples = [
            (
                include_str!("testdata/legacy-config-center.toml"),
                Role::Host,
            ),
            (
                include_str!("testdata/legacy-config-left.toml"),
                Role::Member,
            ),
            (
                include_str!("testdata/legacy-config-right.toml"),
                Role::Member,
            ),
        ];
        for (text, role) in samples {
            let original = parse(text);
            let settings = original.group_settings();
            assert_eq!(settings.role, role);
            assert_eq!(settings.owner, None);
            assert!(!settings.require_join_confirm && !settings.suspended);

            // What the daemon does on its first save after the upgrade.
            let mut config = original.clone();
            let clients: Vec<ConfigClient> = config
                .clients
                .clone()
                .unwrap_or_default()
                .into_iter()
                .map(Into::into)
                .collect();
            config.clients =
                (!clients.is_empty()).then(|| clients.into_iter().map(Into::into).collect());
            config.set_group_settings(settings.clone());
            let (saved, reloaded) = save_and_reload(&config);
            assert!(!saved.contains("role"), "{saved}");
            assert_eq!(reloaded.group_settings(), settings);
            assert_eq!(effective(&reloaded), effective(&original));
            assert_eq!(reloaded.release_bind, original.release_bind);
            assert_eq!(reloaded.release_threshold_px, original.release_threshold_px);
        }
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
                "roamkey-legacy-import-{tag}-{}-{:016x}",
                std::process::id(),
                crate::file_transfer::tls::random_u64()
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

#[cfg(test)]
mod arrangement_config_tests {
    use super::*;

    /// A well-formed fake fingerprint: 32 bytes counting up from `n`.
    fn fp(n: u8) -> String {
        (0..32u8)
            .map(|i| format!("{:02x}", n.wrapping_add(i)))
            .collect::<Vec<_>>()
            .join(":")
    }

    fn parse(text: &str) -> ConfigToml {
        toml::from_str(text).expect("parse config.toml")
    }

    /// Serialize the way `Config::write_back` does and parse it again.
    fn save_and_reload(config: &ConfigToml) -> (String, ConfigToml) {
        let text = toml_edit::ser::to_string_pretty(config).expect("serialize config");
        let reloaded = parse(&text);
        (text, reloaded)
    }

    fn client(position: &str, fingerprint: Option<String>) -> String {
        let mut text = format!(
            "[[clients]]\nhostname = \"sample-{position}.local\"\nposition = \"{position}\"\n"
        );
        if let Some(fp) = fingerprint {
            text.push_str(&format!("fingerprint = \"{fp}\"\n"));
        }
        text
    }

    fn host() -> String {
        fp(200)
    }

    fn full_store() -> GroupStore {
        GroupStore {
            arrangement: Some(StoredArrangement {
                epoch: 3,
                seq: 41,
                cells: [
                    (host(), Cell::new(0, 0)),
                    (fp(1), Cell::new(1, 0)),
                    (fp(2), Cell::new(-1, 0)),
                ]
                .into_iter()
                .collect(),
                info: BTreeMap::from([(
                    fp(1),
                    MemberInfo {
                        name: "sample-mini".into(),
                        os: Some(DeviceOs::Macos),
                    },
                )]),
            }),
            dismissed: BTreeSet::from([fp(5), fp(6)]),
            discover_round: 7,
            declined_rounds: BTreeMap::from([(fp(8), 7)]),
            handover_to: Some(fp(9)),
            handover_approved: BTreeSet::from([fp(1), fp(2)]),
        }
    }

    #[test]
    fn defaults_are_not_written_and_old_config_is_unchanged() {
        let mut config = ConfigToml::default();
        config.set_group_store(GroupStore::default());
        let (text, reloaded) = save_and_reload(&config);
        for key in [
            "arrangement",
            "dismissed",
            "discover_round",
            "declined_rounds",
            "handover_to",
            "handover_approved",
            "cell",
        ] {
            assert!(!text.contains(key), "{key} written: {text}");
        }
        assert_eq!(reloaded, ConfigToml::default());
        assert_eq!(reloaded.group_store(), GroupStore::default());

        // An old configuration passes through read and write untouched.
        let old = parse(&format!(
            "{}\n{}",
            client("left", None),
            client("right", None)
        ));
        let mut again = old.clone();
        let store = again.group_store();
        again.set_group_store(store);
        assert_eq!(again, old);
        let (text, _) = save_and_reload(&old);
        assert!(!text.contains("cell"), "{text}");
    }

    #[test]
    fn all_new_keys_roundtrip() {
        let mut config = ConfigToml::default();
        config.set_group_store(full_store());
        let (text, reloaded) = save_and_reload(&config);
        assert!(text.contains("[arrangement]"), "{text}");
        assert!(text.contains("[[arrangement.cell]]"), "{text}");
        assert!(text.contains("[declined_rounds]"), "{text}");
        assert!(text.contains("handover_approved"), "{text}");
        assert_eq!(reloaded, config);
        assert_eq!(reloaded.group_store(), full_store());

        // Written again after reading, the file does not change.
        let mut second = reloaded.clone();
        second.set_group_store(reloaded.group_store());
        assert_eq!(save_and_reload(&second).0, text);
    }

    #[test]
    fn arrangement_without_epoch_and_seq_reads_zero_and_zero_is_written() {
        let text = format!(
            "[arrangement]\n[[arrangement.cell]]\nfp = \"{}\"\nx = 0\ny = 0\n",
            host()
        );
        let store = parse(&text).group_store();
        let stored = store.arrangement.expect("arrangement");
        assert_eq!((stored.epoch, stored.seq), (0, 0));
        assert!(stored.info.is_empty());

        // Epoch and seq are meaningful at 0 once there is an arrangement.
        let mut config = ConfigToml::default();
        config.set_group_store(GroupStore {
            arrangement: Some(StoredArrangement {
                cells: [(host(), Cell::ORIGIN)].into_iter().collect(),
                ..Default::default()
            }),
            ..Default::default()
        });
        let (written, _) = save_and_reload(&config);
        assert!(
            written.contains("epoch = 0") && written.contains("seq = 0"),
            "{written}"
        );
    }

    #[test]
    fn dismissed_ignored_computer_survives_restart() {
        let mut config = ConfigToml::default();
        let mut store = config.group_store();
        store.dismissed.insert(fp(40));
        config.set_group_store(store);
        let (text, reloaded) = save_and_reload(&config);
        assert!(text.contains("dismissed"), "{text}");
        assert!(reloaded.group_store().dismissed.contains(&fp(40)));

        // Clearing it (a new discovery round) removes the key again.
        let mut store = reloaded.group_store();
        store.dismissed.clear();
        store.discover_round += 1;
        let mut cleared = reloaded;
        cleared.set_group_store(store);
        let (text, reloaded) = save_and_reload(&cleared);
        assert!(!text.contains("dismissed"), "{text}");
        assert_eq!(reloaded.group_store().discover_round, 1);
    }

    #[test]
    fn uppercase_and_malformed_fingerprints_are_normalized_or_dropped() {
        let upper = fp(40).to_uppercase();
        let config = parse(&format!(
            "dismissed = [\"{upper}\", \"not-a-fingerprint\"]\nhandover_to = \"bogus\"\n"
        ));
        let store = config.group_store();
        assert_eq!(store.dismissed, BTreeSet::from([fp(40)]));
        assert_eq!(store.handover_to, None);
    }

    #[test]
    fn older_release_reads_the_new_config() {
        // What a release without these keys deserializes: a few of the
        // old keys, no `deny_unknown_fields`.
        #[derive(Deserialize, Debug)]
        #[allow(dead_code)]
        struct OldClient {
            hostname: Option<String>,
            position: Option<Position>,
            fingerprint: Option<String>,
        }
        #[derive(Deserialize, Debug)]
        #[allow(dead_code)]
        struct OldConfig {
            port: Option<u16>,
            clients: Option<Vec<OldClient>>,
        }

        let mut config = parse(&format!(
            "port = 4300\n{}\n{}",
            client("right", Some(fp(1))),
            client("left", None)
        ));
        config.clients.as_mut().unwrap()[1].cell = Some([-1, 0]);
        config.set_group_store(full_store());
        let (text, _) = save_and_reload(&config);
        assert!(text.contains("cell = ["), "{text}");
        let old: OldConfig = toml::from_str(&text).expect("old release parses new config");
        assert_eq!(old.port, Some(4300));
        let clients = old.clients.expect("clients");
        assert_eq!(clients.len(), 2);
        assert_eq!(clients[0].position, Some(Position::Right));
    }

    #[test]
    fn d10_cells_out_of_range_are_dropped() {
        let entry = |n: u8, x: i64, y: i64| {
            format!(
                "[[arrangement.cell]]\nfp = \"{}\"\nx = {x}\ny = {y}\n",
                fp(n)
            )
        };
        let text = format!(
            "{}cell = [{}, 0]\n[arrangement]\n{}{}{}{}",
            client("right", None),
            i64::from(i32::MAX),
            entry(1, 1, 0),
            entry(2, i64::MAX, 0),
            entry(3, 0, i64::from(i32::MIN)),
            // Fits the wire, but healing from there would take minutes.
            entry(4, i64::from(i16::MAX), 0),
        );
        let config = parse(&text);
        assert_eq!(
            stored_cells(&config),
            BTreeMap::from([(fp(1), Cell::new(1, 0))])
        );
        let manual: ConfigClient = config.clients.unwrap().remove(0).into();
        assert_eq!(manual.cell, None);
        // The farthest one accepted heals quickly.
        let mut far: Arrangement = [
            (host(), Cell::ORIGIN),
            (fp(1), cell_from_file(256, -256).unwrap()),
        ]
        .into_iter()
        .collect();
        far.heal(&host());
        assert!(far.is_valid(&host()));
    }

    #[test]
    fn d15_an_unknown_os_does_not_lose_the_file() {
        for (os, expected) in [
            ("\"macos\"", Some(DeviceOs::Macos)),
            ("\"haiku\"", None),
            ("7", None),
        ] {
            let config = parse(&format!(
                "port = 4300\n[[arrangement.cell]]\nfp = \"{}\"\nx = 0\ny = 0\nname = \"sample\"\nos = {os}\n",
                host()
            ));
            assert_eq!(config.port, Some(4300));
            let store = config.group_store().arrangement.unwrap();
            assert_eq!(store.info[&host()].os, expected);
        }
    }

    #[test]
    fn manual_connection_cell_roundtrips_through_client() {
        let text = format!("{}cell = [2, -1]\n", client("right", None));
        let parsed = parse(&text).clients.unwrap().remove(0);
        assert_eq!(parsed.cell, Some([2, -1]));
        let config: ConfigClient = parsed.into();
        assert_eq!(config.cell, Some(Cell::new(2, -1)));
        let back: TomlClient = config.into();
        assert_eq!(back.cell, Some([2, -1]));
    }

    fn stored_cells(config: &ConfigToml) -> BTreeMap<String, Cell> {
        config
            .group_store()
            .arrangement
            .expect("arrangement")
            .cells
            .iter()
            .map(|(k, c)| (k.to_string(), c))
            .collect()
    }

    fn positions(config: &ConfigToml) -> Vec<Position> {
        config
            .clients
            .iter()
            .flatten()
            .map(|c| c.position.unwrap_or_default())
            .collect()
    }

    #[test]
    fn migration_places_one_computer_per_side() {
        let text: String = [
            ("left", fp(1)),
            ("right", fp(2)),
            ("top", fp(3)),
            ("bottom", fp(4)),
        ]
        .into_iter()
        .map(|(side, fp)| client(side, Some(fp)))
        .collect::<Vec<_>>()
        .join("\n");
        let mut config = parse(&text);
        assert!(config.migrate_legacy_arrangement(&host()));

        let cells = stored_cells(&config);
        assert_eq!(cells[&host()], Cell::new(0, 0));
        assert_eq!(cells[&fp(1)], Cell::new(-1, 0));
        assert_eq!(cells[&fp(2)], Cell::new(1, 0));
        assert_eq!(cells[&fp(3)], Cell::new(0, -1));
        assert_eq!(cells[&fp(4)], Cell::new(0, 1));
        assert_eq!(cells.len(), 5);
        let stored = config.group_store().arrangement.unwrap();
        assert_eq!((stored.epoch, stored.seq), (0, 1));
        assert!(stored.cells.is_valid(&host()));
        // `position` and `cell` of the connections are as they were.
        assert_eq!(
            positions(&config),
            [
                Position::Left,
                Position::Right,
                Position::Top,
                Position::Bottom
            ]
        );
        assert!(config.clients.iter().flatten().all(|c| c.cell.is_none()));
    }

    #[test]
    fn migration_places_a_second_computer_on_one_side_by_auto_placement() {
        let text = format!(
            "{}\n{}",
            client("right", Some(fp(1))),
            client("right", Some(fp(2)))
        );
        let mut config = parse(&text);
        assert!(config.migrate_legacy_arrangement(&host()));
        let cells = stored_cells(&config);
        assert_eq!(cells[&fp(1)], Cell::new(1, 0));
        // Contracts 1.3.1: the first free cell touching a computer.
        assert_eq!(cells[&fp(2)], Cell::new(-1, 0));
        // It touches the host now, so `position` follows the cell.
        assert_eq!(positions(&config), [Position::Right, Position::Left]);
    }

    #[test]
    fn migration_keeps_position_when_the_computer_does_not_touch_the_host() {
        let text: String = ["left", "right", "top", "bottom", "right"]
            .into_iter()
            .enumerate()
            .map(|(i, side)| client(side, Some(fp(i as u8 + 1))))
            .collect::<Vec<_>>()
            .join("\n");
        let mut config = parse(&text);
        assert!(config.migrate_legacy_arrangement(&host()));
        let cells = stored_cells(&config);
        let fifth = cells[&fp(5)];
        assert!(host_side(fifth).is_none(), "{fifth:?} touches the host");
        assert_eq!(positions(&config)[4], Position::Right);
    }

    #[test]
    fn migration_keeps_computers_without_fingerprint_in_their_own_entry() {
        let text = format!(
            "{}\n{}\n{}",
            client("left", None),
            client("right", Some(fp(1))),
            client("left", None)
        );
        let mut config = parse(&text);
        assert!(config.migrate_legacy_arrangement(&host()));
        let cells = stored_cells(&config);
        assert_eq!(cells.len(), 2, "only the host and the one fingerprint");
        assert_eq!(cells[&fp(1)], Cell::new(1, 0));
        let clients = config.clients.as_ref().unwrap();
        assert_eq!(clients[0].cell, Some([-1, 0]));
        assert_eq!(clients[1].cell, None);
        // The second one on the left is placed next to something: not on
        // top of the stored computers.
        let second = clients[2].cell.expect("cell");
        assert!(![[0, 0], [1, 0], [-1, 0]].contains(&second), "{second:?}");
        assert_eq!(clients[2].position, Some(Position::Bottom));
    }

    #[test]
    fn migration_happens_once() {
        let mut config = parse(&client("left", Some(fp(1))));
        assert!(config.migrate_legacy_arrangement(&host()));
        let after_first = config.clone();
        assert!(!config.migrate_legacy_arrangement(&host()));
        assert_eq!(config, after_first);

        // Through a save and a reload as well, and even when the file was
        // edited to a different connection list.
        let (_, mut reloaded) = save_and_reload(&after_first);
        reloaded.clients = parse(&client("right", Some(fp(2)))).clients;
        assert!(!reloaded.migrate_legacy_arrangement(&host()));
        assert!(stored_cells(&reloaded).contains_key(&fp(1)));

        // A host with only manual connections is marked as migrated too.
        let mut manual = parse(&client("left", None));
        assert!(manual.migrate_legacy_arrangement(&host()));
        assert!(!manual.migrate_legacy_arrangement(&host()));
        assert_eq!(stored_cells(&manual).len(), 1);
    }

    #[test]
    fn migration_skips_members_standby_and_hosts_without_connections() {
        let host = host();
        let mut member = parse("[authorized_fingerprints]\n\"0a:1b\" = \"sample\"\n");
        assert!(!member.migrate_legacy_arrangement(&host));
        assert_eq!(member.arrangement, None);

        let mut standby = ConfigToml::default();
        assert!(!standby.migrate_legacy_arrangement(&host));
        assert_eq!(standby, ConfigToml::default());

        let mut explicit_member = parse(&format!("role = \"member\"\n{}", client("left", None)));
        assert!(!explicit_member.migrate_legacy_arrangement(&host));
        assert_eq!(explicit_member.arrangement, None);

        let mut host_no_clients = parse("role = \"host\"\n");
        assert!(!host_no_clients.migrate_legacy_arrangement(&host));
        assert_eq!(host_no_clients.arrangement, None);

        // No usable host fingerprint: nothing changes.
        let mut config = parse(&client("left", Some(fp(1))));
        let before = config.clone();
        assert!(!config.migrate_legacy_arrangement("not-a-fingerprint"));
        assert_eq!(config, before);
    }

    #[test]
    fn migrated_config_survives_save_and_reload() {
        let text = format!("{}\n{}", client("left", Some(fp(1))), client("right", None));
        let mut config = parse(&text);
        assert!(config.migrate_legacy_arrangement(&host()));
        let (written, reloaded) = save_and_reload(&config);
        assert!(written.contains("seq = 1"), "{written}");
        assert_eq!(reloaded, config);
        assert_eq!(reloaded.clients.unwrap()[1].cell, Some([1, 0]));
    }

    #[test]
    fn migration_split_by_manual_connections_equals_from_legacy_sides() {
        // Four manual connections take every side of the host, so the two
        // computers with fingerprints that repeat a side land diagonally,
        // touching only manual connections: `[arrangement]` alone is split.
        let positions_in = ["left", "right", "top", "bottom", "right", "right"];
        let text: String = positions_in
            .iter()
            .enumerate()
            .map(|(i, side)| client(side, (i >= 4).then(|| fp(i as u8))))
            .collect::<Vec<_>>()
            .join("\n");
        let mut config = parse(&text);
        assert!(config.migrate_legacy_arrangement(&host()));

        let sides: Vec<(String, Position)> = positions_in
            .iter()
            .enumerate()
            .map(|(i, side)| {
                let key = if i >= 4 {
                    fp(i as u8)
                } else {
                    format!("legacy:{i}")
                };
                (
                    key,
                    parse(&client(side, None)).clients.unwrap()[0]
                        .position
                        .unwrap(),
                )
            })
            .collect();
        let expected = Arrangement::from_legacy_sides(&host(), &sides);

        let stored = config.group_store().arrangement.expect("arrangement");
        let clients = config.clients.as_ref().unwrap();
        let mut merged: Vec<(String, Cell)> = stored
            .cells
            .iter()
            .map(|(k, c)| (k.to_string(), c))
            .collect();
        for (i, c) in clients.iter().enumerate().take(4) {
            let [x, y] = c.cell.expect("manual connection keeps its cell");
            merged.push((format!("legacy:{i}"), cell_from_file(x, y).expect("near")));
        }
        let merged: Arrangement = merged.into_iter().collect();
        assert_eq!(merged, expected);
        assert_eq!(merged.len(), 7, "no two on one cell");
        assert!(merged.is_valid(&host()));
        assert!(!stored.cells.is_valid(&host()), "split on its own");
        assert_eq!((stored.epoch, stored.seq), (0, 1));

        // `position`: the host side the cell touches, else the original.
        for (i, (key, original)) in sides.iter().enumerate() {
            let cell = expected.get(key).expect("placed");
            assert_eq!(
                clients[i].position,
                Some(host_side(cell).unwrap_or(*original)),
                "{key} at {cell:?}"
            );
        }

        // Saved and read again, it is not migrated a second time.
        let (_, mut reloaded) = save_and_reload(&config);
        assert_eq!(reloaded, config);
        assert!(!reloaded.migrate_legacy_arrangement(&host()));
        assert_eq!(reloaded, config);
    }
}
