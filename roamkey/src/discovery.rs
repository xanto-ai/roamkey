//! Bonjour / mDNS-SD service registration + discovery.
//!
//! Why this exists: when a peer machine has multiple interfaces on
//! the same subnet (Mac with Wi-Fi + Ethernet, Linux laptop with
//! Wi-Fi + USB-C dock, etc.), plain hostname resolution returns
//! every interface's IP and the dialer has no way to tell which one
//! the OS would *prefer* for outbound traffic. The current connect
//! path races them and uses whichever DTLS handshake completes first,
//! which is RTT-roughly-correct but not always what the user wanted
//! — Wi-Fi can win the race even when the user has Ethernet ranked
//! higher in macOS's service order.
//!
//! Each roamkey instance registers a `_roamkey._udp.local.`
//! Bonjour service whose TXT record advertises `primary=<ip>`, where
//! `<ip>` is the IPv4 of the interface that owns the default route
//! (which on macOS reflects service order). The dialer browses the
//! same service type, looks up the peer instance by hostname, and
//! prepends the primary IP to its connection-attempt list. If the
//! peer is on an old version with no advertised service (or mDNS
//! is firewalled), nothing breaks — we silently fall through to the
//! existing `connect_any` race.
//!
//! The whole subsystem is gated by the `mdns_discovery` config flag
//! (default true). Toggling it off shuts down the mDNS daemon and
//! all browse/registration state — useful on networks where mDNS
//! multicast (224.0.0.251) is firewalled.

use std::{
    cell::RefCell,
    collections::{BTreeMap, HashMap},
    net::{IpAddr, Ipv4Addr},
    rc::Rc,
    time::Duration,
};

use local_channel::mpsc::Sender;
use mdns_sd::{ResolvedService, ServiceDaemon, ServiceEvent, ServiceInfo};
use roamkey_ipc::{
    DeviceOs, IfaceKind, LocalIdentity, Role, group::normalize_fingerprint, thumb::Thumb,
};
use tokio::task::{JoinHandle, spawn_local};

use crate::{
    group::{Advert, AdvertContent, JoinMode},
    network::{NetworkSnapshot, is_routable_ip},
};

const SERVICE_TYPE: &str = "_roamkey._udp.local.";
const TXT_PRIMARY_KEY: &str = "primary";
/// TXT keys advertising per-address interface kind, one per address:
/// `if_<ip> = wired|wifi|other`. Per-address (rather than one packed
/// value) so no single TXT string exceeds the 255-byte RFC 6763 cap.
const TXT_IFACE_PREFIX: &str = "if_";
/// Version of the advertisement content (data-model E04). Records
/// without it, or with another value, are treated as legacy.
const TXT_VERSION_KEY: &str = "v";
const ADVERT_VERSION: &str = "1";
const TXT_FP_KEY: &str = "fp";
const TXT_NAME_KEY: &str = "name";
const TXT_OS_KEY: &str = "os";
const TXT_ROLE_KEY: &str = "role";
const TXT_OWNER_KEY: &str = "owner";
const TXT_JOIN_KEY: &str = "join";
/// Wallpaper colour blocks (`Thumb::to_wp`, contracts 4.1).
const TXT_WP_KEY: &str = "wp";
/// Discovery round of a host (data-model E04), decimal `u32`.
const TXT_ROUND_KEY: &str = "r";
/// `name` is cut to this many bytes in the advertisement (contracts 4.2).
const TXT_NAME_MAX: usize = 63;
/// Estimated TXT size above which `wp` is left out, so the whole
/// advertisement stays well under one Ethernet frame (contracts 4.2).
const TXT_BUDGET: usize = 900;
/// After the wallpaper changes, the service is re-registered anyway this
/// long after the change, and again twice as long after (contracts 4.3):
/// the library announces only twice per registration, and a lost
/// multicast packet would otherwise leave peers with the old wallpaper.
const WALLPAPER_REANNOUNCE_MS: [u64; 2] = [20_000, 40_000];
/// Number of fingerprint hex digits in the instance name.
const INSTANCE_FP_DIGITS: usize = 8;

/// A peer's mDNS service resolved. Carries everything the daemon needs
/// to fold the peer's interfaces into a client's candidate set and
/// label them — emitted to the service over a channel so it can match
/// the instance to a configured client and broadcast to the GUI.
pub(crate) enum DiscoveryEvent {
    Resolved {
        /// Normalized instance label, matched against a client's
        /// configured hostname (see [`normalize_mdns_name`]).
        instance: String,
        /// Every routable address the peer advertises (all its
        /// interfaces), so a dual-homed peer surfaces all of them
        /// without the user pinning anything.
        addresses: Vec<IpAddr>,
        /// Per-address interface kind from the peer's TXT record.
        interfaces: HashMap<IpAddr, IfaceKind>,
    },
    /// A parsed version-1 advertisement of another computer (also
    /// emitted again when it changes or after a re-query).
    Advert(Advert),
    /// The library reported that a version-1 advertisement went away.
    Gone { fingerprint: String },
}

fn iface_kind_str(kind: IfaceKind) -> &'static str {
    match kind {
        IfaceKind::Wired => "wired",
        IfaceKind::WiFi => "wifi",
        IfaceKind::Other => "other",
    }
}

fn parse_iface_kind(s: &str) -> Option<IfaceKind> {
    match s {
        "wired" => Some(IfaceKind::Wired),
        "wifi" => Some(IfaceKind::WiFi),
        "other" => Some(IfaceKind::Other),
        _ => None,
    }
}

fn local_hostname() -> String {
    hostname::get()
        .ok()
        .and_then(|s| s.into_string().ok())
        .unwrap_or_else(|| "roamkey".to_string())
}

/// Strip a single trailing dot if present. Bonjour hostnames are
/// stored as fully-qualified ("foo.local."); user config typically
/// writes them without the trailing dot ("foo.local"). Normalize
/// to compare.
fn strip_trailing_dot(s: &str) -> &str {
    s.strip_suffix('.').unwrap_or(s)
}

/// Pull the service-instance label off a Bonjour fullname.
///
/// `mdns-sd` returns fullnames as `"<instance>.<service-type>"` where
/// `<service-type>` is e.g. `"_roamkey._udp.local."`. The instance
/// label is the user-visible identifier the announcer chose for itself
/// — typically the system hostname, and the same string the user puts
/// in their roamkey config's `hostname = "..."`. We key
/// [`PrimaryCache`] on this instead of the SRV target so the dialer
/// matches the config hostname even when the announcer's SRV target
/// has macOS-style suffixes (`Foo.local` vs `Foo-2.local`) or other
/// drift.
fn instance_from_fullname<'a>(fullname: &'a str, service_type: &str) -> &'a str {
    let suffix = format!(".{service_type}");
    fullname.strip_suffix(&suffix).unwrap_or(fullname)
}

/// Strip a Bonjour conflict suffix — the ` (2)`, ` (3)`, … that
/// mDNS-SD/Bonjour append to an instance label when the chosen name
/// collides with another advertiser on the network (most commonly a
/// stale registration left behind by an unclean restart of our own
/// daemon). Without this, a peer that re-announces as `omarchy (2)`
/// would stop matching a client configured as `omarchy`, silently
/// dropping discovery aggregation + interface labels for it.
fn strip_conflict_suffix(s: &str) -> &str {
    let trimmed = s.trim_end();
    if let Some(open) = trimmed.rfind(" (") {
        if let Some(num) = trimmed[open + 2..].strip_suffix(')') {
            if !num.is_empty() && num.bytes().all(|b| b.is_ascii_digit()) {
                return trimmed[..open].trim_end();
            }
        }
    }
    s
}

/// Canonicalize a Bonjour/mDNS-SD name for cache lookup. Lower-cases,
/// drops a trailing FQDN dot, the `.local` link-local suffix, and any
/// Bonjour ` (N)` conflict suffix. The `.local` domain is implied for
/// everything mDNS-SD touches, so callers shouldn't have to remember
/// whether to include it — config that says `Foo.local`, an
/// announcer's instance label `Foo`, an SRV target `foo.local.`, and a
/// conflict-renamed `Foo (2)` all collapse to `foo`.
pub(crate) fn normalize_mdns_name(s: &str) -> String {
    let s = strip_trailing_dot(s);
    let s = s.strip_suffix(".local").unwrap_or(s);
    let s = strip_conflict_suffix(s);
    s.to_ascii_lowercase()
}

/// Shared `peer_hostname -> primary_ipv4` map, populated by Discovery
/// and read by the dialer (`connect_to_handle`). Owned by the dialer
/// path so its references survive across discovery enable/disable
/// cycles — when the user toggles discovery off, the daemon stops
/// publishing/browsing but cached hints stay queryable. A subsequent
/// re-enable populates fresh entries into the same map.
pub(crate) type PrimaryCache = Rc<RefCell<HashMap<String, IpAddr>>>;

// ===== advertisement content (pure) ====================================

fn role_str(role: Role) -> &'static str {
    match role {
        Role::Standby => "standby",
        Role::Host => "host",
        Role::Member => "member",
    }
}

fn parse_role(s: &str) -> Option<Role> {
    match s {
        "standby" => Some(Role::Standby),
        "host" => Some(Role::Host),
        "member" => Some(Role::Member),
        _ => None,
    }
}

fn os_str(os: DeviceOs) -> &'static str {
    match os {
        DeviceOs::Macos => "macos",
        DeviceOs::Windows => "windows",
        DeviceOs::Linux => "linux",
    }
}

fn parse_os(s: &str) -> Option<DeviceOs> {
    match s {
        "macos" => Some(DeviceOs::Macos),
        "windows" => Some(DeviceOs::Windows),
        "linux" => Some(DeviceOs::Linux),
        _ => None,
    }
}

fn join_str(join: JoinMode) -> &'static str {
    match join {
        JoinMode::Auto => "auto",
        JoinMode::Ask => "ask",
        JoinMode::Off => "off",
    }
}

fn parse_join(s: &str) -> Option<JoinMode> {
    match s {
        "auto" => Some(JoinMode::Auto),
        "ask" => Some(JoinMode::Ask),
        "off" => Some(JoinMode::Off),
        _ => None,
    }
}

/// Longest prefix of `s` that is at most `max` bytes and ends on a
/// UTF-8 character boundary.
fn truncate_to_boundary(s: &str, max: usize) -> &str {
    if s.len() <= max {
        return s;
    }
    let mut end = max;
    while !s.is_char_boundary(end) {
        end -= 1;
    }
    &s[..end]
}

/// What this computer publishes about itself beyond the legacy keys.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Published {
    /// Normalized certificate fingerprint.
    fingerprint: String,
    name: String,
    os: DeviceOs,
    /// LAN primary address (IPv4) from the local identity. Used as the
    /// advertised `primary` instead of the default-route address, which
    /// is a tunnel address when a VPN is up.
    address: Option<Ipv4Addr>,
    content: AdvertContent,
}

/// The address to advertise as `primary`: the published LAN address
/// when there is one, else the default-route address (the behavior
/// before version-1 content existed).
fn choose_primary(
    published: Option<&Published>,
    default_route: Option<Ipv4Addr>,
) -> Option<Ipv4Addr> {
    published.and_then(|p| p.address).or(default_route)
}

/// Everything that goes into the registered service. Two equal values
/// mean the network already has this exact content.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Registration {
    instance: String,
    host_record: String,
    /// Sorted and de-duplicated, so the order can't cause a re-register.
    addresses: Vec<IpAddr>,
    port: u16,
    props: BTreeMap<String, String>,
}

/// Instance label: host name plus the first fingerprint digits, so two
/// computers (or two instances on one computer) with the same host
/// name don't overwrite each other.
fn instance_name(host: &str, fingerprint: &str) -> String {
    let digits: String = fingerprint
        .chars()
        .filter(|c| c.is_ascii_hexdigit())
        .take(INSTANCE_FP_DIGITS)
        .collect();
    format!("{host}-{digits}")
}

/// Build the service content. Without `published` only the legacy keys
/// (`primary`, `if_<ip>`) are present and the instance is the host name,
/// exactly as before version 1 existed.
fn build_registration(
    host: &str,
    port: u16,
    primary: Ipv4Addr,
    mut addresses: Vec<IpAddr>,
    mut kinds: HashMap<IpAddr, IfaceKind>,
    default_kind: IfaceKind,
    published: Option<&Published>,
) -> Registration {
    let primary_ip = IpAddr::V4(primary);
    if !addresses.contains(&primary_ip) {
        addresses.push(primary_ip);
    }
    addresses.sort();
    addresses.dedup();
    // The primary may live on an interface `local_addresses_with_kind`
    // filtered out (e.g. a VPN tunnel routing the default), so it
    // wouldn't otherwise get an `if_<ip>` label. Tag it with the
    // default interface's kind so every advertised address is labeled.
    kinds.entry(primary_ip).or_insert(default_kind);

    let mut props = BTreeMap::new();
    props.insert(TXT_PRIMARY_KEY.to_string(), primary.to_string());
    for (ip, kind) in &kinds {
        props.insert(
            format!("{TXT_IFACE_PREFIX}{ip}"),
            iface_kind_str(*kind).to_string(),
        );
    }
    let instance = match published {
        Some(p) => {
            props.insert(TXT_VERSION_KEY.to_string(), ADVERT_VERSION.to_string());
            props.insert(TXT_FP_KEY.to_string(), p.fingerprint.clone());
            props.insert(
                TXT_NAME_KEY.to_string(),
                truncate_to_boundary(&p.name, TXT_NAME_MAX).to_string(),
            );
            props.insert(TXT_OS_KEY.to_string(), os_str(p.os).to_string());
            props.insert(
                TXT_ROLE_KEY.to_string(),
                role_str(p.content.role).to_string(),
            );
            props.insert(
                TXT_OWNER_KEY.to_string(),
                p.content.owner.clone().unwrap_or_default(),
            );
            props.insert(
                TXT_JOIN_KEY.to_string(),
                join_str(p.content.join).to_string(),
            );
            // Only a host has a discovery round to announce.
            if let (Role::Host, Some(round)) = (p.content.role, p.content.round) {
                props.insert(TXT_ROUND_KEY.to_string(), round.to_string());
            }
            instance_name(host, &p.fingerprint)
        }
        None => host.to_string(),
    };
    Registration {
        instance,
        host_record: format!("{host}.local."),
        addresses,
        port,
        props,
    }
}

/// Why nothing can be registered yet.
#[derive(Debug, PartialEq, Eq)]
enum NotReady {
    /// No interface snapshot has arrived from the background task yet.
    NoSnapshot,
    /// Neither a published LAN address nor a default-route interface.
    NoPrimary,
}

/// The service content for the current state, built only from data
/// already in memory — never from a system query, so it is safe on the
/// async runtime. `network` is the latest snapshot taken in the
/// background.
fn plan_registration(
    host: &str,
    port: u16,
    published: Option<&Published>,
    network: Option<&NetworkSnapshot>,
    wallpaper: Option<&Thumb>,
) -> Result<Registration, NotReady> {
    let network = network.ok_or(NotReady::NoSnapshot)?;
    let primary = choose_primary(published, network.default_ipv4).ok_or(NotReady::NoPrimary)?;
    // Advertise *every* physical-interface address (so a dual-homed
    // peer surfaces all of them via discovery, no hand-pinning), each
    // tagged with its interface kind in a `if_<ip>` TXT key.
    let mut reg = build_registration(
        host,
        port,
        primary,
        network.addresses.clone(),
        network.kinds.clone(),
        network.default_kind.unwrap_or(IfaceKind::Other),
        published,
    );
    // Legacy content (no fingerprint yet) never carries a wallpaper.
    if let (Some(_), Some(wallpaper)) = (published, wallpaper) {
        add_wallpaper(&mut reg.props, wallpaper);
    }
    Ok(reg)
}

/// Estimated size of the TXT record: each entry is `1 + len(key) + 1 +
/// len(value)` bytes (length byte, `key=value`).
fn txt_size(props: &BTreeMap<String, String>) -> usize {
    props.iter().map(|(k, v)| 1 + k.len() + 1 + v.len()).sum()
}

/// Add `wp` unless the record would then exceed [`TXT_BUDGET`]; returns
/// whether it was added. Nothing else is ever dropped: the wallpaper is
/// the only optional entry, peers draw a gradient without it.
fn add_wallpaper(props: &mut BTreeMap<String, String>, wallpaper: &Thumb) -> bool {
    let value = wallpaper.to_wp();
    if txt_size(props) + 1 + TXT_WP_KEY.len() + 1 + value.len() > TXT_BUDGET {
        return false;
    }
    props.insert(TXT_WP_KEY.to_string(), value);
    true
}

/// When to re-register by force after a wallpaper change. Pure: the
/// caller passes the time (milliseconds since the change).
#[derive(Debug, Default)]
struct ForcedReannounce {
    /// How many of [`WALLPAPER_REANNOUNCE_MS`] have been served.
    done: usize,
}

impl ForcedReannounce {
    /// When the next forced re-register is due, if any are left.
    fn next_due(&self) -> Option<u64> {
        WALLPAPER_REANNOUNCE_MS.get(self.done).copied()
    }

    /// Whether to re-register now; if so it counts as done. Arriving
    /// late past several due times yields one re-register, not a burst.
    fn poll(&mut self, since_change_ms: u64) -> bool {
        let due = WALLPAPER_REANNOUNCE_MS
            .iter()
            .filter(|&&at| since_change_ms >= at)
            .count();
        let fire = due > self.done;
        self.done = self.done.max(due);
        fire
    }
}

/// Re-register the latest service at the forced times. A local task, so
/// nothing blocks; it ends after the last one.
fn spawn_reannounce(
    daemon: ServiceDaemon,
    latest: Rc<RefCell<Option<ServiceInfo>>>,
) -> JoinHandle<()> {
    spawn_local(async move {
        let start = tokio::time::Instant::now();
        let mut schedule = ForcedReannounce::default();
        while let Some(due) = schedule.next_due() {
            tokio::time::sleep_until(start + Duration::from_millis(due)).await;
            let elapsed = u64::try_from(start.elapsed().as_millis()).unwrap_or(u64::MAX);
            if !schedule.poll(elapsed) {
                continue;
            }
            let info = latest.borrow().clone();
            if let Some(info) = info {
                log::debug!("mdns: re-announcing after a wallpaper change");
                if let Err(e) = daemon.register(info) {
                    log::warn!("mdns: forced re-register failed: {e}");
                }
            }
        }
    })
}

/// Whether `new` has to be (re-)registered: only when it differs from
/// what is already on the network. Re-registering unchanged content
/// would be pointless; unregistering first would make peers see the
/// computer go offline and come back.
fn needs_reregister(last: Option<&Registration>, new: &Registration) -> bool {
    last != Some(new)
}

// ===== advertisement parsing (pure) ====================================

/// What a resolved service looked like on the wire, decoupled from the
/// library type so the parsing can be tested.
#[derive(Debug, Clone)]
struct ObservedService {
    /// SRV target host name, as reported (`name.local.`).
    hostname: String,
    port: u16,
    addresses: Vec<IpAddr>,
    txt: HashMap<String, String>,
}

impl ObservedService {
    fn from_resolved(resolved: &ResolvedService) -> Self {
        Self {
            hostname: resolved.get_hostname().to_string(),
            port: resolved.get_port(),
            addresses: resolved
                .get_addresses()
                .iter()
                .map(|scoped| scoped.to_ip_addr())
                .collect(),
            txt: resolved
                .txt_properties
                .iter()
                .map(|p| (p.key().to_string(), p.val_str().to_string()))
                .collect(),
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
enum Observed {
    /// Our own advertisement.
    Own,
    /// No version, or a version we don't know: only good for adding
    /// addresses to a manual connection.
    Legacy,
    /// A valid version-1 advertisement.
    /// Boxed: the wallpaper thumbnail makes it much larger than the rest.
    V1(Box<Advert>),
    /// Version 1 but unusable; the reason is for the log.
    Invalid(String),
}

/// The part of an advertisement the legacy manual-connection path uses.
#[derive(Debug, PartialEq, Eq)]
struct LegacyView {
    primary: Option<IpAddr>,
    addresses: Vec<IpAddr>,
    interfaces: HashMap<IpAddr, IfaceKind>,
}

fn legacy_view(obs: &ObservedService) -> LegacyView {
    let primary = obs
        .txt
        .get(TXT_PRIMARY_KEY)
        .and_then(|s| s.parse::<IpAddr>().ok());
    // All advertised, routable addresses become candidates (drops
    // fe80 link-local etc).
    let addresses = obs
        .addresses
        .iter()
        .copied()
        .filter(is_routable_ip)
        .collect();
    let mut interfaces = HashMap::new();
    for (key, val) in &obs.txt {
        if let Some(ip_str) = key.strip_prefix(TXT_IFACE_PREFIX) {
            if let (Ok(ip), Some(kind)) = (ip_str.parse::<IpAddr>(), parse_iface_kind(val)) {
                interfaces.insert(ip, kind);
            }
        }
    }
    LegacyView {
        primary,
        addresses,
        interfaces,
    }
}

/// SRV target without the trailing dot and `.local` suffix.
fn host_label(srv_target: &str) -> Option<String> {
    let s = strip_trailing_dot(srv_target);
    let s = s.strip_suffix(".local").unwrap_or(s);
    (!s.is_empty()).then(|| s.to_string())
}

/// Routable addresses, de-duplicated and in a stable order, with the
/// advertised primary first.
fn order_addresses(primary: Option<IpAddr>, addresses: &[IpAddr]) -> Vec<IpAddr> {
    let mut out: Vec<IpAddr> = addresses.iter().copied().filter(is_routable_ip).collect();
    out.sort();
    out.dedup();
    if let Some(p) = primary.filter(is_routable_ip) {
        out.retain(|a| *a != p);
        out.insert(0, p);
    }
    out
}

/// Classify an observed service (contracts section 4). `own_fp` is
/// this computer's normalized fingerprint, once known.
///
/// Values are untrusted. Where the choice is ours: a bad `role` or
/// `owner` makes the whole record unusable (guessing could wrongly make
/// the computer joinable); an unknown `join` is read as `ask`.
fn classify(obs: &ObservedService, own_fp: Option<&str>) -> Observed {
    if obs.txt.get(TXT_VERSION_KEY).map(String::as_str) != Some(ADVERT_VERSION) {
        return Observed::Legacy;
    }
    let raw_fp = obs.txt.get(TXT_FP_KEY).map(String::as_str).unwrap_or("");
    let Some(fingerprint) = normalize_fingerprint(raw_fp) else {
        return Observed::Invalid("fp is not a valid fingerprint".to_string());
    };
    if own_fp == Some(fingerprint.as_str()) {
        return Observed::Own;
    }
    let Some(role) = obs.txt.get(TXT_ROLE_KEY).and_then(|s| parse_role(s)) else {
        return Observed::Invalid("missing or unknown role".to_string());
    };
    let owner = match obs.txt.get(TXT_OWNER_KEY).map(|s| s.trim()) {
        None | Some("") => None,
        Some(raw) => match normalize_fingerprint(raw) {
            Some(fp) => Some(fp),
            None => return Observed::Invalid("owner is not a valid fingerprint".to_string()),
        },
    };
    let join = obs
        .txt
        .get(TXT_JOIN_KEY)
        .and_then(|s| parse_join(s))
        .unwrap_or(JoinMode::Ask);
    let os = obs.txt.get(TXT_OS_KEY).and_then(|s| parse_os(s));
    let hostname = host_label(&obs.hostname);
    let name = obs
        .txt
        .get(TXT_NAME_KEY)
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .or_else(|| hostname.clone())
        .unwrap_or_else(|| fingerprint.clone());
    let primary = obs
        .txt
        .get(TXT_PRIMARY_KEY)
        .and_then(|s| s.parse::<IpAddr>().ok());
    Observed::V1(Box::new(Advert {
        fingerprint,
        name,
        hostname,
        os,
        role,
        owner,
        join,
        addresses: order_addresses(primary, &obs.addresses),
        port: obs.port,
        disputed: false,
        wallpaper: parse_wallpaper(&obs.txt),
        round: parse_round(&obs.txt),
    }))
}

/// `wp` of a peer; absent or unusable reads as no wallpaper. Peers can
/// send anything, so the value is only handed to the strict decoder.
fn parse_wallpaper(txt: &HashMap<String, String>) -> Option<Thumb> {
    let raw = txt.get(TXT_WP_KEY)?;
    let thumb = Thumb::from_wp(raw);
    if thumb.is_none() {
        log::debug!("mdns: ignoring unusable wp ({} bytes)", raw.len());
    }
    thumb
}

/// `r` of a peer: plain decimal digits that fit a `u32`. Anything else
/// reads as no round (the group treats that like round 0).
fn parse_round(txt: &HashMap<String, String>) -> Option<u32> {
    let raw = txt.get(TXT_ROUND_KEY)?;
    let round = (!raw.is_empty() && raw.len() <= 10 && raw.bytes().all(|b| b.is_ascii_digit()))
        .then(|| raw.parse::<u32>().ok())
        .flatten();
    if round.is_none() {
        log::debug!("mdns: ignoring unusable r ({} bytes)", raw.len());
    }
    round
}

// ===== who claims which fingerprint (pure) =============================

/// Version-1 advertisements currently on the network, per service
/// instance. mDNS is unauthenticated: anyone can publish an instance
/// carrying someone else's fingerprint, and withdraw it again. So a
/// fingerprint is only reported gone when the *last* instance claiming
/// it is withdrawn, and a fingerprint claimed by several instances with
/// contradicting content is reported as disputed.
///
/// This also covers a computer whose instance name changes (host name
/// changed): it withdraws the old instance and registers the new one,
/// and a receiver that sees the new one first must not mark it offline
/// when the old one's withdrawal arrives.
///
/// The book holds at most [`MAX_CLAIMED_INSTANCES`] instances, so a
/// flood of forged instances cannot grow it (and the per-event scan in
/// [`ClaimBook::view`]) without bound. Beyond that, new instances are
/// ignored; those already in the book keep being updated and withdrawn.
#[derive(Debug, Default)]
struct ClaimBook {
    /// Lower-cased instance fullname -> (arrival order, advertisement).
    instances: HashMap<String, (u64, Advert)>,
    seq: u64,
    /// The "book is full" warning was logged since the book last had room.
    full_warned: bool,
}

/// Most version-1 instances [`ClaimBook`] tracks at once. Far above any
/// real network of RoamKey computers (each publishes one instance).
const MAX_CLAIMED_INSTANCES: usize = 512;

/// The fields two claims of one fingerprint must agree on.
fn same_claim(a: &Advert, b: &Advert) -> bool {
    a.role == b.role
        && a.owner == b.owner
        && a.join == b.join
        && a.port == b.port
        && a.addresses == b.addresses
}

impl ClaimBook {
    /// `fullname` (re)announced `advert`. Returns the events to emit.
    fn resolved(&mut self, fullname: &str, advert: Advert) -> Vec<DiscoveryEvent> {
        let key = fullname.to_ascii_lowercase();
        if self.instances.len() < MAX_CLAIMED_INSTANCES {
            self.full_warned = false;
        } else if !self.instances.contains_key(&key) {
            if !self.full_warned {
                self.full_warned = true;
                log::warn!(
                    "mdns: tracking {MAX_CLAIMED_INSTANCES} advertisements already; ignoring \
                     new ones until some are withdrawn"
                );
            }
            return Vec::new();
        }
        self.seq += 1;
        let fingerprint = advert.fingerprint.clone();
        let previous = self.instances.insert(key, (self.seq, advert));
        let mut out = Vec::new();
        if let Some((_, old)) = previous.filter(|(_, old)| old.fingerprint != fingerprint) {
            // The instance now claims another fingerprint: the one it
            // used to claim may have lost its last claimant.
            out.push(self.state_of(old.fingerprint));
        }
        out.push(self.state_of(fingerprint));
        out
    }

    /// `fullname` was withdrawn. Returns the events to emit.
    fn removed(&mut self, fullname: &str) -> Vec<DiscoveryEvent> {
        match self.instances.remove(&fullname.to_ascii_lowercase()) {
            Some((_, old)) => vec![self.state_of(old.fingerprint)],
            None => Vec::new(),
        }
    }

    /// Forget every instance (discovery turned off). Returns a `Gone` for
    /// each fingerprint that was claimed, as if every instance had been
    /// withdrawn: a restarted mDNS daemon never reports the withdrawal of
    /// instances the old one knew, so without these the layers above
    /// would keep them present until the next restart.
    fn clear(&mut self) -> Vec<DiscoveryEvent> {
        let fingerprints: std::collections::BTreeSet<String> = self
            .instances
            .drain()
            .map(|(_, (_, advert))| advert.fingerprint)
            .collect();
        self.full_warned = false;
        fingerprints
            .into_iter()
            .map(|fingerprint| DiscoveryEvent::Gone { fingerprint })
            .collect()
    }

    /// The merged view of `fingerprint`, or `Gone` when nobody claims it.
    fn state_of(&self, fingerprint: String) -> DiscoveryEvent {
        match self.view(&fingerprint) {
            Some(advert) => DiscoveryEvent::Advert(advert),
            None => DiscoveryEvent::Gone { fingerprint },
        }
    }

    /// The advertisement to report for `fingerprint`: the most recent
    /// claim; while disputed, the most recent claim of the host role if
    /// there is one, so a computer that only joins hosts counts it as a
    /// host whenever anyone says it is one.
    fn view(&self, fingerprint: &str) -> Option<Advert> {
        let mut claims: Vec<&(u64, Advert)> = self
            .instances
            .values()
            .filter(|(_, a)| a.fingerprint == fingerprint)
            .collect();
        claims.sort_by_key(|(seq, _)| std::cmp::Reverse(*seq));
        let (_, latest) = claims.first()?;
        let disputed = claims.iter().any(|(_, a)| !same_claim(a, latest));
        let chosen = if disputed {
            claims
                .iter()
                .map(|(_, a)| a)
                .find(|a| a.role == Role::Host)
                .unwrap_or(latest)
        } else {
            latest
        };
        Some(Advert {
            disputed,
            ..chosen.clone()
        })
    }
}

// ===== re-query after a withdrawal =====================================

/// How long after a withdrawal ([`DiscoveryEvent::Gone`]) the network is
/// asked again. Long enough to gather the burst of withdrawals one
/// library cache flush produces, well inside the group's offline grace.
pub(crate) const REQUERY_DELAY_MS: u64 = 1_500;
/// Automatic re-queries are at least this far apart, so a stream of
/// (possibly forged) goodbyes cannot make this computer query non-stop.
pub(crate) const REQUERY_MIN_GAP_MS: u64 = 10_000;

/// Decides when to ask the network again after a withdrawal.
///
/// `mdns-sd` drops every cached instance that was only heard on an
/// interface it considers gone (it re-checks interfaces every 5 s) and
/// reports each as `ServiceRemoved`, even though the computers are still
/// there. A long-running browse only re-sends its query rarely (its
/// retransmission delay doubles up to an hour), so such an instance may
/// never be resolved again. A fresh browse ([`Discovery::rediscover`])
/// queries at once and then after 1, 2, 4, … s, and replays the cache.
///
/// Pure: the caller passes the time and runs the query.
#[derive(Debug, Default)]
pub(crate) struct RequeryAfterGone {
    /// When the pending re-query is due (first withdrawal + delay).
    due: Option<u64>,
    /// When the last automatic re-query ran.
    last: Option<u64>,
}

impl RequeryAfterGone {
    /// A withdrawal arrived at `now`. Later ones before the query runs
    /// share it.
    pub(crate) fn gone(&mut self, now: u64) {
        if self.due.is_none() {
            self.due = Some(now.saturating_add(REQUERY_DELAY_MS));
        }
    }

    /// Whether to re-query now; if so, the query counts as made.
    pub(crate) fn poll(&mut self, now: u64) -> bool {
        let Some(due) = self.due else {
            return false;
        };
        let earliest = self
            .last
            .map_or(due, |last| due.max(last.saturating_add(REQUERY_MIN_GAP_MS)));
        if now < earliest {
            return false;
        }
        self.due = None;
        self.last = Some(now);
        true
    }

    /// Drop a pending re-query (discovery switched off).
    pub(crate) fn cancel(&mut self) {
        self.due = None;
    }
}

// ===== the running subsystem ===========================================

/// State shared by the browse task and [`Discovery`], so a re-query
/// (new task) keeps what the old one knew.
#[derive(Clone)]
struct BrowseCtx {
    primary_cache: PrimaryCache,
    event_tx: Sender<DiscoveryEvent>,
    /// This computer's normalized fingerprint, once published.
    own_fp: Rc<RefCell<Option<String>>>,
    /// Version-1 advertisements per service instance, to tell who went
    /// away and which fingerprints are disputed.
    claims: Rc<RefCell<ClaimBook>>,
}

pub(crate) struct Discovery {
    /// The mDNS daemon. `None` when the subsystem is disabled (config
    /// toggle off, or daemon failed to start). All public methods are
    /// no-ops when this is None.
    daemon: Option<ServiceDaemon>,
    /// Fullname of our registered service, kept so we can unregister
    /// on shutdown or when the instance name changes.
    registered_fullname: Option<String>,
    /// Content currently on the network, to skip no-op re-registers.
    last_registration: Option<Registration>,
    /// Version-1 content, once the service supplied it. Until then only
    /// the legacy keys are published.
    published: Option<Published>,
    /// Latest interface snapshot, taken off the runtime by the service
    /// ([`Self::set_network`]). Nothing is registered before the first.
    network: Option<NetworkSnapshot>,
    /// Wallpaper colour blocks of this computer, published as `wp`.
    wallpaper: Option<Thumb>,
    /// The "wallpaper left out: too large" message was logged already
    /// (reset once it fits again), so periodic refreshes don't repeat it.
    wp_skip_logged: bool,
    /// The service as last registered; the forced re-registers after a
    /// wallpaper change send this, never an older copy.
    latest_info: Rc<RefCell<Option<ServiceInfo>>>,
    /// Timer task for the forced re-registers; aborted on a new change
    /// and on shutdown.
    reannounce_task: Option<JoinHandle<()>>,
    /// Background task that consumes browse events. Aborted when
    /// discovery is disabled or torn down.
    browse_task: Option<JoinHandle<()>>,
    /// Port the dialer should connect to (advertised in the SRV
    /// record's port field). Tracked so we can re-register when the
    /// listen port changes.
    port: u16,
    ctx: BrowseCtx,
}

impl Discovery {
    /// Construct a Discovery sharing `primary_cache` with the dialer.
    /// It starts inert — every method is a no-op apart from remembering
    /// content — so the caller can supply the version-1 content and the
    /// first interface snapshot before [`Self::set_enabled`] makes the
    /// first announcement. If the mDNS daemon then fails to start (e.g.
    /// multicast group already joined by some other process, or the OS
    /// lacks the permissions) we log a warning and continue without
    /// discovery; the dialer falls back to plain hostname resolution.
    pub(crate) fn new(
        port: u16,
        primary_cache: PrimaryCache,
        event_tx: Sender<DiscoveryEvent>,
    ) -> Self {
        let ctx = BrowseCtx {
            primary_cache,
            event_tx,
            own_fp: Rc::new(RefCell::new(None)),
            claims: Rc::new(RefCell::new(ClaimBook::default())),
        };
        Self::inert(port, ctx, None, None, None)
    }

    /// Start the daemon, browse, and register what is already known.
    fn start(
        port: u16,
        ctx: BrowseCtx,
        published: Option<Published>,
        network: Option<NetworkSnapshot>,
        wallpaper: Option<Thumb>,
    ) -> Self {
        match ServiceDaemon::new() {
            Ok(daemon) => {
                let browse_task = start_browse(&daemon, ctx.clone());
                let mut this = Self {
                    daemon: Some(daemon),
                    registered_fullname: None,
                    last_registration: None,
                    published,
                    network,
                    wallpaper,
                    wp_skip_logged: false,
                    latest_info: Rc::new(RefCell::new(None)),
                    reannounce_task: None,
                    browse_task,
                    port,
                    ctx,
                };
                this.register();
                this
            }
            Err(e) => {
                log::warn!("mdns ServiceDaemon::new failed: {e}; discovery disabled");
                Self::inert(port, ctx, published, network, wallpaper)
            }
        }
    }

    fn inert(
        port: u16,
        ctx: BrowseCtx,
        published: Option<Published>,
        network: Option<NetworkSnapshot>,
        wallpaper: Option<Thumb>,
    ) -> Self {
        Self {
            daemon: None,
            registered_fullname: None,
            last_registration: None,
            published,
            network,
            wallpaper,
            wp_skip_logged: false,
            latest_info: Rc::new(RefCell::new(None)),
            reannounce_task: None,
            browse_task: None,
            port,
            ctx,
        }
    }

    /// Register `_roamkey._udp.local.` with our hostname + primary
    /// IP. Called on start and again whenever the content may have
    /// changed; does nothing when it hasn't. Uses the stored interface
    /// snapshot only: no interface enumeration happens here, because
    /// this runs on the service's main loop (on some Windows machines
    /// one enumeration takes about a second).
    fn register(&mut self) {
        let Some(daemon) = self.daemon.clone() else {
            return;
        };
        let host = local_hostname();
        let reg = match plan_registration(
            &host,
            self.port,
            self.published.as_ref(),
            self.network.as_ref(),
            self.wallpaper.as_ref(),
        ) {
            Ok(reg) => reg,
            Err(NotReady::NoSnapshot) => {
                log::debug!("mdns: no interface snapshot yet; registering once it arrives");
                return;
            }
            Err(NotReady::NoPrimary) => {
                log::warn!(
                    "mdns: no default-route interface; skipping registration (will retry on \
                     interface change)"
                );
                return;
            }
        };
        self.log_wallpaper_budget(&reg);
        if !needs_reregister(self.last_registration.as_ref(), &reg) {
            return;
        }
        let props: HashMap<String, String> = reg.props.clone().into_iter().collect();
        let info = match ServiceInfo::new(
            SERVICE_TYPE,
            &reg.instance,
            &reg.host_record,
            reg.addresses.as_slice(),
            reg.port,
            Some(props),
        ) {
            Ok(i) => i,
            Err(e) => {
                log::warn!("mdns ServiceInfo::new failed: {e}; skipping registration");
                return;
            }
        };
        let fullname = info.get_fullname().to_string();
        // Same instance: just register again, the library re-announces
        // the changed content (no goodbye). A *different* instance name
        // (legacy -> version 1) leaves the old one behind, so remove it.
        if let Some(old) = self.registered_fullname.as_ref() {
            if !old.eq_ignore_ascii_case(&fullname) {
                let _ = daemon.unregister(old);
            }
        }
        match daemon.register(info.clone()) {
            Ok(()) => {
                *self.latest_info.borrow_mut() = Some(info);
                log::info!(
                    "mdns: registered {fullname} on {addresses:?}:{port} (primary {primary})",
                    addresses = reg.addresses,
                    primary = reg.props[TXT_PRIMARY_KEY],
                    port = reg.port,
                );
                self.registered_fullname = Some(fullname);
                self.last_registration = Some(reg);
            }
            Err(e) => log::warn!("mdns register failed: {e}"),
        }
    }

    /// Log (once per episode) that the wallpaper did not fit the budget.
    fn log_wallpaper_budget(&mut self, reg: &Registration) {
        let skipped = self.wallpaper.is_some()
            && self.published.is_some()
            && !reg.props.contains_key(TXT_WP_KEY);
        if skipped && !self.wp_skip_logged {
            log::warn!(
                "mdns: advertisement over {TXT_BUDGET} bytes ({} without wallpaper); \
                 publishing without the wallpaper",
                txt_size(&reg.props)
            );
        }
        self.wp_skip_logged = skipped;
    }

    /// Set (or clear) this computer's wallpaper colour blocks, published
    /// as `wp`. Registers at once when the content changed, and forces a
    /// re-registration 20 s and 40 s later even if nothing else changed
    /// (contracts 4.3). A no-op when the wallpaper is the same.
    // 003-R3: T044 calls this from the 20 s wallpaper check.
    #[allow(dead_code)] // 003-R3
    pub(crate) fn set_wallpaper(&mut self, wallpaper: Option<Thumb>) {
        if self.wallpaper == wallpaper {
            return;
        }
        self.wallpaper = wallpaper;
        self.register();
        if let Some(task) = self.reannounce_task.take() {
            task.abort();
        }
        if let Some(daemon) = self.daemon.clone() {
            self.reannounce_task = Some(spawn_reannounce(daemon, self.latest_info.clone()));
        }
    }

    /// Re-register from what is already known if it differs from what is
    /// on the network (e.g. an earlier attempt failed). No system query.
    pub(crate) fn refresh(&mut self) {
        if self.daemon.is_some() {
            self.register();
        }
    }

    /// Adopt a new interface snapshot (taken in the background) and
    /// re-register if the content it yields changed.
    pub(crate) fn set_network(&mut self, network: NetworkSnapshot) {
        self.update(network, None);
    }

    /// Publish this computer's version-1 advertisement, or update it.
    /// Built from the stored interface snapshot: no system query.
    /// Until this is called only the legacy keys are published and
    /// nothing is treated as "own".
    pub(crate) fn set_advert(&mut self, identity: &LocalIdentity, content: &AdvertContent) {
        if self.store_advert(identity, content) {
            self.register();
        }
    }

    /// Adopt a fresh interface snapshot and, when given, new version-1
    /// content together, so a change of both is announced once.
    pub(crate) fn update(
        &mut self,
        network: NetworkSnapshot,
        advert: Option<(&LocalIdentity, &AdvertContent)>,
    ) {
        if let Some((identity, content)) = advert {
            self.store_advert(identity, content);
        }
        self.network = Some(network);
        // Re-registers only when the resulting content changed.
        self.register();
    }

    /// Remember the version-1 content; false when it can't be published.
    fn store_advert(&mut self, identity: &LocalIdentity, content: &AdvertContent) -> bool {
        let Some(fingerprint) = normalize_fingerprint(&identity.fingerprint) else {
            log::warn!("mdns: local fingerprint is not valid; not publishing version-1 content");
            return false;
        };
        *self.ctx.own_fp.borrow_mut() = Some(fingerprint.clone());
        self.published = Some(Published {
            fingerprint,
            name: identity.name.clone(),
            os: identity.os,
            address: match identity.address {
                Some(IpAddr::V4(v4)) => Some(v4),
                _ => None,
            },
            content: content.clone(),
        });
        true
    }

    /// Ask the network again ("Discover"). Computers already known are
    /// replayed from the library's cache as adverts, never as
    /// [`DiscoveryEvent::Gone`].
    pub(crate) fn rediscover(&mut self) {
        let Some(daemon) = self.daemon.as_ref() else {
            return;
        };
        // A second `browse` re-sends the query and re-points the
        // library at the new receiver; the old receiver is dropped
        // with its task, which ends the old query's retransmissions.
        let task = start_browse(daemon, self.ctx.clone());
        if task.is_some() {
            if let Some(old) = std::mem::replace(&mut self.browse_task, task) {
                old.abort();
            }
        }
    }

    /// Whether the mDNS daemon is running (discovery switched on and
    /// started successfully).
    pub(crate) fn enabled(&self) -> bool {
        self.daemon.is_some()
    }

    /// Re-register with a new port (config changed).
    pub(crate) fn set_port(&mut self, port: u16) {
        if self.port == port {
            return;
        }
        self.port = port;
        self.refresh();
    }

    /// Toggle the subsystem on/off. Off → unregister, abort browse,
    /// drop daemon. On → spin up afresh, reusing the same shared
    /// cache so any prior hints stay queryable until overwritten.
    pub(crate) fn set_enabled(&mut self, enabled: bool) {
        let currently = self.daemon.is_some();
        if currently == enabled {
            return;
        }
        if enabled {
            // Normally already empty (cleared when turned off).
            self.forget_claims();
            *self = Self::start(
                self.port,
                self.ctx.clone(),
                self.published.clone(),
                self.network.clone(),
                self.wallpaper.clone(),
            );
        } else {
            self.shutdown();
        }
    }

    fn shutdown(&mut self) {
        if let Some(daemon) = self.daemon.take() {
            if let Some(name) = self.registered_fullname.take() {
                let _ = daemon.unregister(&name);
            }
            let _ = daemon.shutdown();
        }
        self.last_registration = None;
        *self.latest_info.borrow_mut() = None;
        if let Some(task) = self.reannounce_task.take() {
            task.abort();
        }
        if let Some(task) = self.browse_task.take() {
            task.abort();
        }
        // Nothing reports the withdrawal of what the old daemon knew (a
        // new daemon starts empty): report it all gone now, like real
        // withdrawals, so no stale claim or dispute survives a toggle.
        self.forget_claims();
        // Don't clear primary_cache: the dialer may still benefit
        // from the last-known hints, and a re-enable would otherwise
        // lose them until each peer's next announcement.
    }

    /// Empty the claim book and report every fingerprint it held as gone.
    fn forget_claims(&mut self) {
        let events = self.ctx.claims.borrow_mut().clear();
        for event in events {
            let _ = self.ctx.event_tx.send(event);
        }
    }
}

impl Drop for Discovery {
    fn drop(&mut self) {
        self.shutdown();
    }
}

/// Feed the legacy manual-connection path: remember the peer's primary
/// address for the dialer and tell the service which addresses and
/// interface kinds the peer advertises. `key` is the normalized name
/// the service matches against a client's configured host name.
fn emit_legacy(ctx: &BrowseCtx, key: String, obs: &ObservedService) {
    let view = legacy_view(obs);
    // primary= biases the dialer's head-start (kept in the shared
    // cache the dialer reads directly).
    if let Some(ip) = view.primary {
        ctx.primary_cache.borrow_mut().insert(key.clone(), ip);
    }
    log::info!(
        "mdns: peer instance={key} (target={target}) primary={primary:?} addrs={addrs:?} \
         (port={port})",
        target = strip_trailing_dot(&obs.hostname),
        primary = view.primary,
        addrs = view.addresses,
        port = obs.port,
    );
    let _ = ctx.event_tx.send(DiscoveryEvent::Resolved {
        instance: key,
        addresses: view.addresses,
        interfaces: view.interfaces,
    });
}

/// Spawn a background task that browses `_roamkey._udp.local.` and
/// turns the library's events into [`DiscoveryEvent`]s.
fn start_browse(daemon: &ServiceDaemon, ctx: BrowseCtx) -> Option<JoinHandle<()>> {
    let receiver = match daemon.browse(SERVICE_TYPE) {
        Ok(rx) => rx,
        Err(e) => {
            log::warn!("mdns browse failed: {e}");
            return None;
        }
    };
    Some(spawn_local(async move {
        while let Ok(event) = receiver.recv_async().await {
            match event {
                ServiceEvent::ServiceResolved(resolved) => {
                    let obs = ObservedService::from_resolved(&resolved);
                    let own_fp = ctx.own_fp.borrow().clone();
                    match classify(&obs, own_fp.as_deref()) {
                        Observed::Own => {
                            log::debug!("mdns: ignoring own advertisement");
                        }
                        Observed::Invalid(why) => {
                            log::warn!(
                                "mdns: ignoring advertisement {}: {why}",
                                resolved.get_fullname()
                            );
                        }
                        Observed::Legacy => {
                            let instance =
                                instance_from_fullname(resolved.get_fullname(), SERVICE_TYPE);
                            emit_legacy(&ctx, normalize_mdns_name(instance), &obs);
                        }
                        Observed::V1(advert) => {
                            // The instance label is "<host>-<fp8>" now;
                            // manual connections are matched by the SRV
                            // host name instead.
                            let key = normalize_mdns_name(&obs.hostname);
                            emit_legacy(&ctx, key, &obs);
                            let events = ctx
                                .claims
                                .borrow_mut()
                                .resolved(resolved.get_fullname(), *advert);
                            for event in events {
                                let _ = ctx.event_tx.send(event);
                            }
                        }
                    }
                }
                ServiceEvent::ServiceRemoved(_, fullname) => {
                    log::debug!("mdns: service removed {fullname}");
                    let events = ctx.claims.borrow_mut().removed(&fullname);
                    for event in events {
                        let _ = ctx.event_tx.send(event);
                    }
                }
                _ => {}
            }
        }
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fp(n: u8) -> String {
        (0..32u8)
            .map(|i| format!("{:02x}", n.wrapping_add(i)))
            .collect::<Vec<_>>()
            .join(":")
    }

    fn ip(s: &str) -> IpAddr {
        s.parse().unwrap()
    }

    fn published(name: &str) -> Published {
        Published {
            fingerprint: fp(1),
            name: name.to_string(),
            os: DeviceOs::Macos,
            address: None,
            content: AdvertContent {
                role: Role::Host,
                owner: None,
                join: JoinMode::Auto,
                round: None,
            },
        }
    }

    fn registration(published: Option<&Published>) -> Registration {
        let mut kinds = HashMap::new();
        kinds.insert(ip("192.0.2.10"), IfaceKind::Wired);
        build_registration(
            "sample-host",
            4331,
            Ipv4Addr::new(192, 0, 2, 10),
            vec![ip("192.0.2.10")],
            kinds,
            IfaceKind::Other,
            published,
        )
    }

    fn observed(txt: &[(&str, &str)]) -> ObservedService {
        ObservedService {
            hostname: "sample-host.local.".to_string(),
            port: 4331,
            addresses: vec![ip("192.0.2.20"), ip("192.0.2.10"), ip("fe80::1")],
            txt: txt
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect(),
        }
    }

    fn v1_txt(fingerprint: &str) -> Vec<(String, String)> {
        [
            ("v", "1"),
            ("fp", fingerprint),
            ("name", "Sample Desk"),
            ("os", "linux"),
            ("role", "member"),
            ("owner", ""),
            ("join", "ask"),
            ("primary", "192.0.2.20"),
        ]
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect()
    }

    fn observed_v1(txt: Vec<(String, String)>) -> ObservedService {
        let refs: Vec<(&str, &str)> = txt.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
        observed(&refs)
    }

    #[test]
    fn normalize_collapses_variants_to_same_key() {
        let base = normalize_mdns_name("omarchy");
        assert_eq!(normalize_mdns_name("Omarchy.local"), base);
        assert_eq!(normalize_mdns_name("omarchy.local."), base);
        // Bonjour conflict-rename still matches the configured name.
        assert_eq!(normalize_mdns_name("omarchy (2)"), base);
        assert_eq!(normalize_mdns_name("Omarchy (13).local"), base);
        // A parenthetical that isn't a numeric conflict suffix is kept.
        assert_ne!(normalize_mdns_name("omarchy (beta)"), base);
    }

    #[test]
    fn registration_has_all_keys() {
        let p = Published {
            content: AdvertContent {
                role: Role::Member,
                owner: Some(fp(9)),
                join: JoinMode::Ask,
                round: None,
            },
            ..published("Sample Desk")
        };
        let reg = registration(Some(&p));
        let get = |k: &str| reg.props.get(k).map(String::as_str);
        assert_eq!(get("v"), Some("1"));
        assert_eq!(get("fp"), Some(fp(1).as_str()));
        assert_eq!(get("name"), Some("Sample Desk"));
        assert_eq!(get("os"), Some("macos"));
        assert_eq!(get("role"), Some("member"));
        assert_eq!(get("owner"), Some(fp(9).as_str()));
        assert_eq!(get("join"), Some("ask"));
        assert_eq!(get("primary"), Some("192.0.2.10"));
        assert_eq!(get("if_192.0.2.10"), Some("wired"));
        assert_eq!(reg.instance, "sample-host-01020304");
        assert_eq!(reg.host_record, "sample-host.local.");
    }

    #[test]
    fn empty_owner_is_published_as_empty_string() {
        let reg = registration(Some(&published("x")));
        assert_eq!(reg.props.get("owner").map(String::as_str), Some(""));
    }

    #[test]
    fn without_published_content_only_legacy_keys_and_host_instance() {
        let reg = registration(None);
        assert_eq!(reg.instance, "sample-host");
        let keys: Vec<&str> = reg.props.keys().map(String::as_str).collect();
        assert_eq!(keys, vec!["if_192.0.2.10", "primary"]);
    }

    #[test]
    fn primary_without_label_gets_default_kind() {
        let reg = build_registration(
            "h",
            1,
            Ipv4Addr::new(198, 51, 100, 7),
            vec![ip("192.0.2.10")],
            HashMap::new(),
            IfaceKind::Other,
            None,
        );
        assert_eq!(
            reg.props.get("if_198.51.100.7").map(String::as_str),
            Some("other")
        );
        assert!(reg.addresses.contains(&ip("198.51.100.7")));
    }

    #[test]
    fn long_name_is_cut_on_a_char_boundary_within_the_limit() {
        // 3-byte characters: the cut can't land on the byte limit.
        let long: String = "漫".repeat(200);
        let reg = registration(Some(&published(&long)));
        let name = reg.props.get("name").unwrap();
        assert!(long.starts_with(name.as_str()));
        assert!(name.len() < long.len());
        assert!(format!("name={name}").len() <= 255);
        assert_eq!(name.len() % 3, 0);
        // Short names are untouched.
        assert_eq!(truncate_to_boundary("abc", 10), "abc");
        assert_eq!(truncate_to_boundary("漫a", 2), "");
    }

    #[test]
    fn every_txt_entry_fits_255_bytes() {
        let reg = registration(Some(&published(&"x".repeat(400))));
        for (k, v) in &reg.props {
            assert!(k.len() + 1 + v.len() <= 255, "{k} too long");
        }
    }

    #[test]
    fn unchanged_content_is_not_reregistered() {
        let first = registration(Some(&published("Sample Desk")));
        assert!(needs_reregister(None, &first));
        let same = registration(Some(&published("Sample Desk")));
        assert!(!needs_reregister(Some(&first), &same));
    }

    #[test]
    fn changed_content_is_reregistered() {
        let first = registration(Some(&published("Sample Desk")));
        let renamed = registration(Some(&published("Other Desk")));
        assert!(needs_reregister(Some(&first), &renamed));
        let mut other_role = published("Sample Desk");
        other_role.content.role = Role::Standby;
        assert!(needs_reregister(
            Some(&first),
            &registration(Some(&other_role))
        ));
        let mut moved = first.clone();
        moved.port = 4332;
        assert!(needs_reregister(Some(&first), &moved));
    }

    #[test]
    fn address_order_does_not_cause_reregister() {
        let build = |addrs: Vec<IpAddr>| {
            build_registration(
                "h",
                1,
                Ipv4Addr::new(192, 0, 2, 10),
                addrs,
                HashMap::new(),
                IfaceKind::Other,
                None,
            )
        };
        let a = build(vec![ip("192.0.2.30"), ip("192.0.2.10")]);
        let b = build(vec![ip("192.0.2.10"), ip("192.0.2.30")]);
        assert!(!needs_reregister(Some(&a), &b));
    }

    #[test]
    fn v1_advert_is_parsed_with_primary_first() {
        let obs = observed_v1(v1_txt(&fp(2)));
        let Observed::V1(a) = classify(&obs, Some(&fp(1))) else {
            panic!("expected v1");
        };
        assert_eq!(a.fingerprint, fp(2));
        assert_eq!(a.name, "Sample Desk");
        assert_eq!(a.hostname.as_deref(), Some("sample-host"));
        assert_eq!(a.os, Some(DeviceOs::Linux));
        assert_eq!(a.role, Role::Member);
        assert_eq!(a.owner, None);
        assert_eq!(a.join, JoinMode::Ask);
        // primary first, link-local dropped, rest sorted
        assert_eq!(a.addresses, vec![ip("192.0.2.20"), ip("192.0.2.10")]);
        assert_eq!(a.port, 4331);
    }

    #[test]
    fn fingerprint_is_normalized_and_owner_parsed() {
        let mut txt = v1_txt(&fp(2).to_uppercase());
        for (k, v) in txt.iter_mut() {
            if k == "owner" {
                *v = fp(7).to_uppercase();
            }
        }
        let Observed::V1(a) = classify(&observed_v1(txt), None) else {
            panic!("expected v1");
        };
        assert_eq!(a.fingerprint, fp(2));
        assert_eq!(a.owner, Some(fp(7)));
    }

    #[test]
    fn own_advert_is_ignored() {
        let obs = observed_v1(v1_txt(&fp(1)));
        assert_eq!(classify(&obs, Some(&fp(1))), Observed::Own);
        assert!(matches!(classify(&obs, None), Observed::V1(_)));
    }

    #[test]
    fn invalid_fingerprint_is_ignored() {
        let obs = observed_v1(v1_txt("not-a-fingerprint"));
        assert!(matches!(classify(&obs, None), Observed::Invalid(_)));
        let mut txt = v1_txt(&fp(2));
        txt.retain(|(k, _)| k != "fp");
        assert!(matches!(
            classify(&observed_v1(txt), None),
            Observed::Invalid(_)
        ));
    }

    #[test]
    fn bad_role_or_owner_makes_the_record_unusable() {
        let mut txt = v1_txt(&fp(2));
        txt.iter_mut().for_each(|(k, v)| {
            if k == "role" {
                *v = "boss".to_string();
            }
        });
        assert!(matches!(
            classify(&observed_v1(txt), None),
            Observed::Invalid(_)
        ));
        let mut txt = v1_txt(&fp(2));
        txt.iter_mut().for_each(|(k, v)| {
            if k == "owner" {
                *v = "zz".to_string();
            }
        });
        assert!(matches!(
            classify(&observed_v1(txt), None),
            Observed::Invalid(_)
        ));
    }

    #[test]
    fn unknown_join_reads_as_ask_and_missing_name_falls_back_to_host() {
        let mut txt = v1_txt(&fp(2));
        txt.retain(|(k, _)| k != "name");
        txt.iter_mut().for_each(|(k, v)| {
            if k == "join" {
                *v = "sometimes".to_string();
            }
            if k == "os" {
                *v = "beos".to_string();
            }
        });
        let Observed::V1(a) = classify(&observed_v1(txt), None) else {
            panic!("expected v1");
        };
        assert_eq!(a.join, JoinMode::Ask);
        assert_eq!(a.name, "sample-host");
        assert_eq!(a.os, None);
    }

    #[test]
    fn no_version_or_unknown_version_is_legacy_and_only_adds_addresses() {
        let legacy = observed(&[("primary", "192.0.2.20"), ("if_192.0.2.20", "wired")]);
        assert_eq!(classify(&legacy, Some(&fp(1))), Observed::Legacy);
        // A newer, unknown version is treated the same, even if it
        // carries a valid fingerprint.
        let mut txt = v1_txt(&fp(2));
        txt.iter_mut().for_each(|(k, v)| {
            if k == "v" {
                *v = "2".to_string();
            }
        });
        assert_eq!(classify(&observed_v1(txt), None), Observed::Legacy);

        let view = legacy_view(&legacy);
        assert_eq!(view.primary, Some(ip("192.0.2.20")));
        assert_eq!(view.addresses, vec![ip("192.0.2.20"), ip("192.0.2.10")]);
        assert_eq!(
            view.interfaces.get(&ip("192.0.2.20")),
            Some(&IfaceKind::Wired)
        );
    }

    #[test]
    fn published_lan_address_becomes_primary_and_comes_first() {
        let lan = Ipv4Addr::new(192, 0, 2, 20);
        let tunnel = Ipv4Addr::new(198, 51, 100, 7);
        let p = Published {
            address: Some(lan),
            ..published("Sample Desk")
        };
        assert_eq!(choose_primary(Some(&p), Some(tunnel)), Some(lan));
        let mut kinds = HashMap::new();
        kinds.insert(IpAddr::V4(lan), IfaceKind::Wired);
        let reg = build_registration(
            "sample-host",
            4331,
            lan,
            vec![IpAddr::V4(lan), IpAddr::V4(Ipv4Addr::new(192, 0, 2, 5))],
            kinds,
            IfaceKind::Other,
            Some(&p),
        );
        assert_eq!(
            reg.props.get("primary").map(String::as_str),
            Some("192.0.2.20")
        );
        let obs = ObservedService {
            hostname: "sample-host.local.".to_string(),
            port: reg.port,
            addresses: reg.addresses.clone(),
            txt: reg.props.clone().into_iter().collect(),
        };
        let Observed::V1(advert) = classify(&obs, None) else {
            panic!("expected v1");
        };
        assert_eq!(advert.addresses[0], IpAddr::V4(lan));
        // A changed identity address re-registers.
        let moved = Published {
            address: Some(Ipv4Addr::new(192, 0, 2, 5)),
            ..p.clone()
        };
        let reg2 = build_registration(
            "sample-host",
            4331,
            moved.address.unwrap(),
            vec![IpAddr::V4(lan), IpAddr::V4(Ipv4Addr::new(192, 0, 2, 5))],
            HashMap::new(),
            IfaceKind::Other,
            Some(&moved),
        );
        assert!(needs_reregister(Some(&reg), &reg2));
    }

    #[test]
    fn primary_falls_back_to_default_route() {
        let route = Ipv4Addr::new(192, 0, 2, 10);
        // Published without an address, and nothing published at all.
        assert_eq!(
            choose_primary(Some(&published("x")), Some(route)),
            Some(route)
        );
        assert_eq!(choose_primary(None, Some(route)), Some(route));
        assert_eq!(choose_primary(Some(&published("x")), None), None);
    }

    #[test]
    fn host_label_strips_dot_and_local() {
        assert_eq!(host_label("sample-host.local."), Some("sample-host".into()));
        assert_eq!(host_label("sample-host."), Some("sample-host".into()));
        assert_eq!(host_label(""), None);
    }

    fn snapshot(default: Option<&str>, addrs: &[(&str, IfaceKind)]) -> NetworkSnapshot {
        NetworkSnapshot {
            default_ipv4: default.map(|s| s.parse().unwrap()),
            default_kind: Some(IfaceKind::Wired),
            addresses: addrs.iter().map(|(a, _)| ip(a)).collect(),
            kinds: addrs.iter().map(|(a, k)| (ip(a), *k)).collect(),
        }
    }

    #[test]
    fn registration_is_built_from_the_snapshot() {
        let net = snapshot(
            Some("192.0.2.10"),
            &[
                ("192.0.2.10", IfaceKind::Wired),
                ("192.0.2.11", IfaceKind::WiFi),
            ],
        );
        let p = published("Sample Desk");
        let reg = plan_registration("sample-host", 4331, Some(&p), Some(&net), None).unwrap();
        let get = |k: &str| reg.props.get(k).map(String::as_str);
        assert_eq!(get("primary"), Some("192.0.2.10"));
        assert_eq!(get("if_192.0.2.10"), Some("wired"));
        assert_eq!(get("if_192.0.2.11"), Some("wifi"));
        assert_eq!(get("role"), Some("host"));
        assert_eq!(reg.addresses, vec![ip("192.0.2.10"), ip("192.0.2.11")]);
        assert_eq!(reg.port, 4331);
        assert_eq!(reg.instance, "sample-host-01020304");
    }

    #[test]
    fn nothing_is_registered_before_the_first_snapshot() {
        let p = published("Sample Desk");
        assert_eq!(
            plan_registration("sample-host", 4331, Some(&p), None, None),
            Err(NotReady::NoSnapshot)
        );
    }

    #[test]
    fn no_default_route_skips_unless_a_lan_address_is_published() {
        let net = snapshot(None, &[("192.0.2.11", IfaceKind::WiFi)]);
        assert_eq!(
            plan_registration("sample-host", 4331, None, Some(&net), None),
            Err(NotReady::NoPrimary)
        );
        let p = Published {
            address: Some(Ipv4Addr::new(192, 0, 2, 11)),
            ..published("Sample Desk")
        };
        let reg = plan_registration("sample-host", 4331, Some(&p), Some(&net), None).unwrap();
        assert_eq!(
            reg.props.get("primary").map(String::as_str),
            Some("192.0.2.11")
        );
    }

    #[test]
    fn only_a_changed_snapshot_or_content_reregisters() {
        let p = published("Sample Desk");
        let net = snapshot(Some("192.0.2.10"), &[("192.0.2.10", IfaceKind::Wired)]);
        let first = plan_registration("sample-host", 4331, Some(&p), Some(&net), None).unwrap();
        // Same snapshot and content (e.g. the periodic refresh): nothing.
        let again =
            plan_registration("sample-host", 4331, Some(&p), Some(&net.clone()), None).unwrap();
        assert!(!needs_reregister(Some(&first), &again));
        // A new address on the network: re-register, same instance.
        let grown = snapshot(
            Some("192.0.2.10"),
            &[
                ("192.0.2.10", IfaceKind::Wired),
                ("192.0.2.12", IfaceKind::WiFi),
            ],
        );
        let moved = plan_registration("sample-host", 4331, Some(&p), Some(&grown), None).unwrap();
        assert!(needs_reregister(Some(&first), &moved));
        assert_eq!(moved.instance, first.instance);
        // A role change with the same snapshot: re-register.
        let mut standby = p.clone();
        standby.content.role = Role::Standby;
        let role =
            plan_registration("sample-host", 4331, Some(&standby), Some(&net), None).unwrap();
        assert!(needs_reregister(Some(&first), &role));
    }

    /// The advertisement path runs on the service's main loop, where an
    /// interface enumeration stalls everything (about a second per call
    /// on some Windows machines). Everything outside the tests must work
    /// from the stored snapshot.
    #[test]
    fn advertisement_code_makes_no_interface_queries() {
        let source = include_str!("discovery.rs");
        let code = source.split(concat!("#[cfg(", "test)]")).next().unwrap();
        for forbidden in [
            concat!("netdev", "::"),
            concat!("local_addresses_with_kind", "("),
            concat!("NetworkSnapshot::", "capture"),
            concat!("current_network_id", "("),
            concat!("lan_primary_address", "("),
        ] {
            assert!(!code.contains(forbidden), "discovery.rs calls {forbidden}");
        }
    }

    #[test]
    fn requery_runs_once_shortly_after_a_burst_of_withdrawals() {
        let mut r = RequeryAfterGone::default();
        assert!(!r.poll(0), "nothing withdrawn, nothing to ask");
        r.gone(1_000);
        r.gone(1_100);
        r.gone(1_400);
        assert!(!r.poll(1_000 + REQUERY_DELAY_MS - 1));
        assert!(r.poll(1_000 + REQUERY_DELAY_MS));
        // Once per burst.
        assert!(!r.poll(1_000 + REQUERY_DELAY_MS));
        assert!(!r.poll(60_000));
    }

    #[test]
    fn requeries_are_at_least_the_minimum_gap_apart() {
        let mut r = RequeryAfterGone::default();
        r.gone(0);
        assert!(r.poll(REQUERY_DELAY_MS));
        let first = REQUERY_DELAY_MS;
        // Goodbyes keep coming: no query before the gap is over.
        let mut queries = Vec::new();
        for now in (first + 100..first + 3 * REQUERY_MIN_GAP_MS).step_by(100) {
            r.gone(now);
            if r.poll(now) {
                queries.push(now);
            }
        }
        assert_eq!(
            queries,
            vec![first + REQUERY_MIN_GAP_MS, first + 2 * REQUERY_MIN_GAP_MS]
        );
        let last = first + 2 * REQUERY_MIN_GAP_MS;
        let later = last + 5 * REQUERY_MIN_GAP_MS;
        // The one still pending from the loop runs late, then a fresh
        // withdrawal a gap later waits only the delay.
        assert!(r.poll(later));
        let later = later + REQUERY_MIN_GAP_MS;
        r.gone(later);
        assert!(!r.poll(later + REQUERY_DELAY_MS - 1));
        assert!(r.poll(later + REQUERY_DELAY_MS));
    }

    #[test]
    fn cancelled_requery_does_not_run() {
        let mut r = RequeryAfterGone::default();
        r.gone(0);
        r.cancel();
        assert!(!r.poll(REQUERY_DELAY_MS));
        assert!(!r.poll(10 * REQUERY_MIN_GAP_MS));
    }

    #[test]
    fn instance_name_uses_first_eight_hex_digits() {
        assert_eq!(instance_name("h", &fp(0xab)), "h-abacadae");
    }

    // ----- claims per instance -------------------------------------------

    fn claim(n: u8, role: Role) -> Advert {
        Advert {
            fingerprint: fp(n),
            name: format!("sample-{n}"),
            hostname: Some(format!("sample-{n}")),
            os: Some(DeviceOs::Linux),
            role,
            owner: None,
            join: JoinMode::Auto,
            addresses: vec![ip("192.0.2.10")],
            port: 4331,
            disputed: false,
            wallpaper: None,
            round: None,
        }
    }

    const REAL_A: &str = "sample-a-01020304._roamkey._udp.local.";
    const FAKE: &str = "sample-whatever._roamkey._udp.local.";

    /// What the events say about `fingerprint`: `Some(advert)` for the
    /// last `Advert`, `None` for `Gone`; panics on anything else.
    fn single(events: Vec<DiscoveryEvent>) -> Option<Advert> {
        assert_eq!(events.len(), 1, "one event expected");
        match events.into_iter().next() {
            Some(DiscoveryEvent::Advert(a)) => Some(a),
            Some(DiscoveryEvent::Gone { .. }) => None,
            _ => panic!("unexpected event"),
        }
    }

    #[test]
    fn impostor_registering_and_withdrawing_does_not_report_gone() {
        let mut book = ClaimBook::default();
        assert!(
            !single(book.resolved(REAL_A, claim(1, Role::Host)))
                .unwrap()
                .disputed
        );
        // Same fingerprint under a random instance name, then withdrawn.
        let mut fake = claim(1, Role::Host);
        fake.addresses = vec![ip("192.0.2.66")];
        let seen = single(book.resolved(FAKE, fake)).unwrap();
        assert!(seen.disputed);
        let after = single(book.removed(FAKE)).expect("A must not be reported gone");
        assert!(!after.disputed, "dispute ends with the impostor");
        assert_eq!(after.addresses, vec![ip("192.0.2.10")]);
        assert_eq!(after.role, Role::Host);
    }

    #[test]
    fn gone_only_when_the_last_claiming_instance_is_withdrawn() {
        let mut book = ClaimBook::default();
        book.resolved(REAL_A, claim(1, Role::Host));
        book.resolved(FAKE, claim(1, Role::Host));
        assert!(single(book.removed(REAL_A)).is_some());
        let events = book.removed(FAKE);
        assert!(matches!(
            events.as_slice(),
            [DiscoveryEvent::Gone { fingerprint }] if *fingerprint == fp(1)
        ));
        // Unknown instance: nothing at all.
        assert!(book.removed(FAKE).is_empty());
    }

    #[test]
    fn impostor_claiming_standby_keeps_the_fingerprint_a_host() {
        let mut book = ClaimBook::default();
        book.resolved(REAL_A, claim(1, Role::Host));
        // Arrives later, so it is the most recent claim.
        let seen = single(book.resolved(FAKE, claim(1, Role::Standby))).unwrap();
        assert!(seen.disputed);
        assert_eq!(seen.role, Role::Host);
        // Order of arrival does not matter.
        let mut book = ClaimBook::default();
        book.resolved(FAKE, claim(1, Role::Standby));
        let seen = single(book.resolved(REAL_A, claim(1, Role::Host))).unwrap();
        assert!(seen.disputed);
        assert_eq!(seen.role, Role::Host);
    }

    #[test]
    fn any_contradicting_field_makes_a_dispute_and_identical_claims_do_not() {
        let tweaks: [fn(&mut Advert); 5] = [
            |a| a.role = Role::Member,
            |a| a.owner = Some(fp(9)),
            |a| a.join = JoinMode::Off,
            |a| a.port = 4999,
            |a| a.addresses = vec![ip("192.0.2.77")],
        ];
        for tweak in tweaks {
            let mut book = ClaimBook::default();
            book.resolved(REAL_A, claim(1, Role::Host));
            let mut other = claim(1, Role::Host);
            tweak(&mut other);
            assert!(single(book.resolved(FAKE, other)).unwrap().disputed);
        }
        let mut book = ClaimBook::default();
        book.resolved(REAL_A, claim(1, Role::Host));
        let mut renamed = claim(1, Role::Host);
        renamed.name = "sample-renamed".into();
        renamed.hostname = Some("sample-renamed".into());
        assert!(!single(book.resolved(FAKE, renamed)).unwrap().disputed);
    }

    #[test]
    fn renamed_instance_arriving_before_the_old_goodbye_stays_online() {
        // H2: the computer withdraws "old" and registers "new", but the
        // receiver sees the new instance first.
        let old = "sample-old-01020304._roamkey._udp.local.";
        let new = "sample-new-01020304._roamkey._udp.local.";
        let mut book = ClaimBook::default();
        book.resolved(old, claim(1, Role::Host));
        let mut renamed = claim(1, Role::Host);
        renamed.name = "sample-new".into();
        book.resolved(new, renamed);
        let after = single(book.removed(old)).expect("still online");
        assert_eq!(after.name, "sample-new");
        assert!(!after.disputed);
    }

    fn instance(n: usize) -> String {
        format!("sample-{n}._roamkey._udp.local.")
    }

    fn gone_fingerprints(events: &[DiscoveryEvent]) -> Vec<String> {
        events
            .iter()
            .map(|e| match e {
                DiscoveryEvent::Gone { fingerprint } => fingerprint.clone(),
                _ => panic!("only Gone expected"),
            })
            .collect()
    }

    #[test]
    fn clearing_the_book_reports_every_fingerprint_gone_once() {
        let mut book = ClaimBook::default();
        book.resolved(REAL_A, claim(1, Role::Host));
        book.resolved(FAKE, claim(1, Role::Standby)); // disputed
        book.resolved(&instance(3), claim(3, Role::Member));
        assert_eq!(gone_fingerprints(&book.clear()), vec![fp(1), fp(3)]);
        assert!(book.instances.is_empty());
        // Nothing stale is left: a late withdrawal says nothing, and the
        // same claim arriving again is a fresh, undisputed one.
        assert!(book.removed(FAKE).is_empty());
        assert!(book.clear().is_empty());
        assert!(
            !single(book.resolved(REAL_A, claim(1, Role::Host)))
                .unwrap()
                .disputed
        );
    }

    #[test]
    fn turning_discovery_off_reports_known_computers_gone() {
        let (tx, mut rx) = local_channel::mpsc::channel();
        let mut discovery = Discovery::new(4252, PrimaryCache::default(), tx);
        {
            let mut book = discovery.ctx.claims.borrow_mut();
            book.resolved(REAL_A, claim(1, Role::Host));
            book.resolved(FAKE, claim(1, Role::Standby));
            book.resolved(&instance(2), claim(2, Role::Member));
        }
        // The path `set_enabled(false)` takes (no daemon is started here).
        discovery.shutdown();
        assert!(discovery.ctx.claims.borrow().instances.is_empty());
        let mut drain = || {
            use futures::{FutureExt, StreamExt};
            let mut events = Vec::new();
            while let Some(Some(event)) = rx.next().now_or_never() {
                events.push(event);
            }
            events
        };
        assert_eq!(gone_fingerprints(&drain()), vec![fp(1), fp(2)]);
        // Shutting down again (e.g. on drop) reports nothing more.
        discovery.shutdown();
        assert!(drain().is_empty());
    }

    #[test]
    fn claim_book_is_capped_and_keeps_serving_known_instances() {
        let mut book = ClaimBook::default();
        for n in 0..MAX_CLAIMED_INSTANCES {
            book.resolved(&instance(n), claim((n % 200) as u8, Role::Standby));
        }
        assert_eq!(book.instances.len(), MAX_CLAIMED_INSTANCES);
        assert!(!book.full_warned);
        // New instances are ignored, with one warning.
        let extra = instance(MAX_CLAIMED_INSTANCES);
        assert!(book.resolved(&extra, claim(250, Role::Host)).is_empty());
        assert!(book.full_warned);
        assert!(
            book.resolved(&instance(MAX_CLAIMED_INSTANCES + 1), claim(251, Role::Host))
                .is_empty()
        );
        assert_eq!(book.instances.len(), MAX_CLAIMED_INSTANCES);
        assert!(book.view(&fp(250)).is_none());
        // Known instances still update and withdraw.
        let updated = book.resolved(&instance(0).to_uppercase(), claim(0, Role::Host));
        assert!(!updated.is_empty());
        assert!(book.view(&fp(0)).is_some());
        assert!(!book.removed(&instance(0)).is_empty());
        // With room again, a new instance is taken.
        assert!(!book.resolved(&extra, claim(250, Role::Host)).is_empty());
        assert!(!book.full_warned);
        assert_eq!(book.view(&fp(250)).map(|a| a.role), Some(Role::Host));
    }

    /// Feeds the claim book's events into a standby computer's group
    /// state, as the service does, and reports what it decided.
    struct Victim {
        book: ClaimBook,
        state: crate::group::GroupState,
        now: u64,
        authorized: Vec<String>,
    }

    impl Victim {
        fn new() -> Self {
            let local = LocalIdentity {
                name: "sample-b".into(),
                address: Some(ip("192.0.2.2")),
                fingerprint: fp(2),
                os: DeviceOs::Macos,
                wallpaper: None,
            };
            let state = crate::group::GroupState::new(
                local,
                crate::group::GroupSettings::default(),
                Vec::new(),
                Vec::new(),
            );
            Self {
                book: ClaimBook::default(),
                state,
                now: 0,
                authorized: Vec::new(),
            }
        }

        fn feed(&mut self, events: Vec<DiscoveryEvent>) {
            use crate::group::Input;
            for event in events {
                let input = match event {
                    DiscoveryEvent::Advert(a) => Input::AdvertSeen(a),
                    DiscoveryEvent::Gone { fingerprint } => Input::AdvertRemoved { fingerprint },
                    DiscoveryEvent::Resolved { .. } => continue,
                };
                self.run(input);
            }
        }

        fn run(&mut self, input: crate::group::Input) {
            for action in self.state.handle(input, self.now) {
                if let crate::group::Action::Authorize { fingerprint, .. } = action {
                    self.authorized.push(fingerprint);
                }
            }
        }

        fn resolved(&mut self, fullname: &str, advert: Advert) {
            let events = self.book.resolved(fullname, advert);
            self.feed(events);
        }

        fn removed(&mut self, fullname: &str) {
            let events = self.book.removed(fullname);
            self.feed(events);
        }

        fn wait(&mut self, ms: u64) {
            self.now += ms;
            self.run(crate::group::Input::Tick);
        }

        fn prompt(&mut self) -> roamkey_ipc::JoinPrompt {
            self.state
                .sync()
                .into_iter()
                .find_map(|a| match a {
                    crate::group::Action::Notify(e) => match *e {
                        roamkey_ipc::FrontendEvent::NearbyHosts { prompt, .. } => Some(prompt),
                        _ => None,
                    },
                    _ => None,
                })
                .expect("hosts event")
        }
    }

    const REAL_X: &str = "sample-x-05060708._roamkey._udp.local.";

    /// Legitimate host A (fp 1) and attacker X (fp 5) both advertise the
    /// host role; the victim was correctly asked to choose.
    fn victim_choosing() -> Victim {
        let mut v = Victim::new();
        v.resolved(REAL_A, claim(1, Role::Host));
        v.resolved(REAL_X, claim(5, Role::Host));
        v.wait(10_000);
        assert_eq!(v.prompt(), roamkey_ipc::JoinPrompt::Choose);
        v
    }

    fn assert_not_joined(v: &mut Victim) {
        v.wait(60_000);
        assert!(v.authorized.is_empty(), "joined {:?}", v.authorized);
        assert_eq!(v.state.role(), Role::Standby);
        assert_ne!(v.prompt(), roamkey_ipc::JoinPrompt::None);
    }

    #[test]
    fn forged_goodbye_under_a_random_instance_does_not_hand_over_the_victim() {
        // Variant 1: a random instance claims A's fingerprint, then goes.
        let mut v = victim_choosing();
        v.resolved(FAKE, claim(1, Role::Host));
        v.removed(FAKE);
        assert_not_joined(&mut v);
        assert_eq!(v.prompt(), roamkey_ipc::JoinPrompt::Choose, "A still there");
    }

    #[test]
    fn forged_standby_claim_does_not_hand_over_the_victim() {
        // Variant 2: a lasting claim that A is on standby.
        let mut v = victim_choosing();
        v.resolved(FAKE, claim(1, Role::Standby));
        assert_not_joined(&mut v);
        assert_eq!(v.prompt(), roamkey_ipc::JoinPrompt::Choose);
    }

    #[test]
    fn forged_goodbye_of_the_real_instance_does_not_hand_over_the_victim() {
        // Variant 3: indistinguishable from A really leaving; the victim
        // remembers it saw two hosts and asks instead of joining X.
        let mut v = victim_choosing();
        v.removed(REAL_A);
        assert_not_joined(&mut v);
        assert_eq!(
            v.prompt(),
            roamkey_ipc::JoinPrompt::Confirm { fingerprint: fp(5) }
        );
    }

    #[test]
    fn lone_host_is_still_joined_automatically_end_to_end() {
        let mut v = Victim::new();
        v.resolved(REAL_A, claim(1, Role::Host));
        v.wait(10_000);
        assert_eq!(v.authorized, vec![fp(1)]);
        assert_eq!(v.state.role(), Role::Member);
    }

    #[test]
    fn instance_switching_fingerprint_releases_the_old_one() {
        let mut book = ClaimBook::default();
        book.resolved(FAKE, claim(1, Role::Host));
        let events = book.resolved(FAKE, claim(2, Role::Host));
        assert!(matches!(
            events.as_slice(),
            [DiscoveryEvent::Gone { fingerprint }, DiscoveryEvent::Advert(a)]
                if *fingerprint == fp(1) && a.fingerprint == fp(2)
        ));
        // Removal is case-insensitive like the library's names.
        assert!(single(book.removed(&FAKE.to_uppercase())).is_none());
    }

    // ----- wallpaper, round and size budget (T033) -----------------------

    fn thumb(seed: u8) -> Thumb {
        let mut px = [0u8; 120];
        for (i, b) in px.iter_mut().enumerate() {
            *b = seed.wrapping_add(i as u8);
        }
        Thumb::new(px)
    }

    fn net_with(addrs: &[(&str, IfaceKind)]) -> NetworkSnapshot {
        snapshot(Some("192.0.2.10"), addrs)
    }

    fn plan(p: &Published, wp: Option<&Thumb>) -> Registration {
        let net = net_with(&[("192.0.2.10", IfaceKind::Wired)]);
        plan_registration("sample-host", 4331, Some(p), Some(&net), wp).unwrap()
    }

    fn host_published(round: Option<u32>) -> Published {
        let mut p = published("Sample Desk");
        p.content.role = Role::Host;
        p.content.round = round;
        p
    }

    #[test]
    fn without_wallpaper_and_round_the_keys_are_exactly_the_old_ones() {
        // Same content as before this change: no `wp`, no `r`, and the
        // short name is untouched.
        let reg = plan(&host_published(None), None);
        let keys: Vec<&str> = reg.props.keys().map(String::as_str).collect();
        assert_eq!(
            keys,
            vec![
                "fp",
                "if_192.0.2.10",
                "join",
                "name",
                "os",
                "owner",
                "primary",
                "role",
                "v"
            ]
        );
        assert_eq!(reg, registration_via_build(&host_published(None)));
        // A wallpaper with legacy content (nothing published yet) is not
        // written either.
        let net = net_with(&[("192.0.2.10", IfaceKind::Wired)]);
        let legacy = plan_registration("h", 1, None, Some(&net), Some(&thumb(1))).unwrap();
        let keys: Vec<&str> = legacy.props.keys().map(String::as_str).collect();
        assert_eq!(keys, vec!["if_192.0.2.10", "primary"]);
    }

    fn registration_via_build(p: &Published) -> Registration {
        let mut kinds = HashMap::new();
        kinds.insert(ip("192.0.2.10"), IfaceKind::Wired);
        build_registration(
            "sample-host",
            4331,
            Ipv4Addr::new(192, 0, 2, 10),
            vec![ip("192.0.2.10")],
            kinds,
            IfaceKind::Wired,
            Some(p),
        )
    }

    #[test]
    fn wallpaper_is_published_as_wp() {
        let t = thumb(3);
        let reg = plan(&host_published(None), Some(&t));
        let wp = reg.props.get("wp").unwrap();
        assert_eq!(wp.len(), 161);
        assert_eq!(Thumb::from_wp(wp), Some(t.clone()));
        // Any role publishes it.
        let mut member = host_published(None);
        member.content.role = Role::Member;
        assert!(plan(&member, Some(&t)).props.contains_key("wp"));
        // A different wallpaper is different content: re-registered.
        let first = plan(&host_published(None), Some(&t));
        assert!(needs_reregister(
            Some(&first),
            &plan(&host_published(None), Some(&thumb(4)))
        ));
        assert!(!needs_reregister(
            Some(&first),
            &plan(&host_published(None), Some(&t))
        ));
    }

    #[test]
    fn round_is_published_only_by_a_host() {
        let reg = plan(&host_published(Some(7)), None);
        assert_eq!(reg.props.get("r").map(String::as_str), Some("7"));
        let reg = plan(&host_published(Some(u32::MAX)), None);
        assert_eq!(reg.props.get("r").map(String::as_str), Some("4294967295"));
        let mut member = host_published(Some(7));
        member.content.role = Role::Member;
        assert!(!plan(&member, None).props.contains_key("r"));
        let mut standby = host_published(Some(7));
        standby.content.role = Role::Standby;
        assert!(!plan(&standby, None).props.contains_key("r"));
        assert!(!plan(&host_published(None), None).props.contains_key("r"));
    }

    #[test]
    fn name_is_cut_to_63_bytes_on_a_char_boundary() {
        for name in [
            "漫".repeat(100),
            "😀".repeat(40),
            "é".repeat(60),
            "a".repeat(200),
        ] {
            let reg = registration(Some(&published(&name)));
            let cut = reg.props.get("name").unwrap();
            assert!(cut.len() <= 63, "{} bytes", cut.len());
            assert!(name.starts_with(cut.as_str()));
            assert!(cut.len() >= 60, "cut too early: {} bytes", cut.len());
        }
        // 4-byte characters: 15 fit (60 bytes), not 16 (64).
        let reg = registration(Some(&published(&"😀".repeat(40))));
        assert_eq!(reg.props["name"].len(), 60);
        // Exactly 63 bytes is kept whole; short names are untouched.
        let exact = "a".repeat(63);
        assert_eq!(registration(Some(&published(&exact))).props["name"], exact);
        assert_eq!(
            registration(Some(&published("Sample Desk"))).props["name"],
            "Sample Desk"
        );
    }

    /// The largest legal content outside the interfaces (research R10).
    fn worst_case_published() -> Published {
        Published {
            fingerprint: fp(1),
            name: "x".repeat(200),
            os: DeviceOs::Windows,
            address: None,
            content: AdvertContent {
                role: Role::Member,
                owner: Some(fp(9)),
                join: JoinMode::Ask,
                round: Some(u32::MAX),
            },
        }
    }

    fn many_v6(n: usize) -> Vec<(String, IfaceKind)> {
        (0..n)
            .map(|i| {
                (
                    format!("2001:0db8:85a3:0000:0000:8a2e:0370:{:04x}", 0x7000 + i),
                    IfaceKind::WiFi,
                )
            })
            .collect()
    }

    #[test]
    fn wallpaper_is_left_out_when_the_record_exceeds_900_bytes() {
        let p = worst_case_published();
        let t = thumb(5);
        // Few interfaces: fits, and the total is within the budget.
        let reg = plan(&p, Some(&t));
        assert!(reg.props.contains_key("wp"));
        assert!(txt_size(&reg.props) <= TXT_BUDGET);
        // Many interfaces with 49-byte IPv6 entries: without `wp` the
        // record is already large, `wp` is dropped, nothing else is.
        let owned = many_v6(20);
        let addrs: Vec<(&str, IfaceKind)> = owned.iter().map(|(a, k)| (a.as_str(), *k)).collect();
        let net = net_with(&addrs);
        let big = plan_registration("sample-host", 1, Some(&p), Some(&net), Some(&t)).unwrap();
        let bare = plan_registration("sample-host", 1, Some(&p), Some(&net), None).unwrap();
        assert!(!big.props.contains_key("wp"));
        assert_eq!(big, bare);
        assert!(txt_size(&big.props) + 165 > TXT_BUDGET);
    }

    #[test]
    fn the_budget_boundary_is_exact() {
        let t = thumb(6);
        let mut props = BTreeMap::new();
        // 165 bytes for `wp` itself; fill the rest up to exactly 900.
        props.insert("k".to_string(), "v".repeat(900 - 165 - 3));
        assert_eq!(txt_size(&props), 900 - 165);
        assert!(add_wallpaper(&mut props.clone(), &t));
        props.insert("k".to_string(), "v".repeat(900 - 165 - 3 + 1));
        assert!(!add_wallpaper(&mut props, &t));
        assert!(!props.contains_key("wp"));
    }

    #[test]
    fn worst_case_without_interfaces_is_about_510_bytes() {
        // research R10: everything but the interfaces, `wp` included,
        // is at most 510 bytes (our own `name` is capped at 63 now).
        let p = worst_case_published();
        let reg = plan(&p, Some(&thumb(7)));
        let without_if: usize = reg
            .props
            .iter()
            .filter(|(k, _)| !k.starts_with("if_"))
            .map(|(k, v)| 1 + k.len() + 1 + v.len())
            .sum();
        assert!(without_if <= 510, "{without_if}");
    }

    #[test]
    fn five_dual_stack_interfaces_fit_with_the_wallpaper() {
        // The budget's design point: 5 interfaces, one IPv4 and one IPv6
        // each, worst-case other content, wallpaper still fits.
        let mut owned: Vec<(String, IfaceKind)> = (0..5)
            .map(|i| (format!("198.51.100.{}", 100 + i), IfaceKind::Wired))
            .collect();
        owned.extend((0..5).map(|i| {
            (
                format!("2001:0db8:85a3:0000:0000:8a2e:0370:{:04x}", 0x7000 + i),
                IfaceKind::Wired,
            )
        }));
        let addrs: Vec<(&str, IfaceKind)> = owned.iter().map(|(a, k)| (a.as_str(), *k)).collect();
        let net = net_with(&addrs);
        let mut p = worst_case_published();
        p.name = "x".repeat(63);
        let reg =
            plan_registration("sample-host", 1, Some(&p), Some(&net), Some(&thumb(8))).unwrap();
        assert!(reg.props.contains_key("wp"));
        assert!(txt_size(&reg.props) <= TXT_BUDGET);
    }

    #[test]
    fn forced_reannounce_fires_at_20_and_40_seconds() {
        let mut r = ForcedReannounce::default();
        assert_eq!(r.next_due(), Some(20_000));
        assert!(!r.poll(0));
        assert!(!r.poll(19_999));
        assert!(r.poll(20_000));
        assert!(!r.poll(20_001), "once per due time");
        assert_eq!(r.next_due(), Some(40_000));
        assert!(!r.poll(39_999));
        assert!(r.poll(40_000));
        assert_eq!(r.next_due(), None);
        assert!(!r.poll(100_000));
    }

    #[test]
    fn a_late_poll_fires_once_not_twice() {
        let mut r = ForcedReannounce::default();
        assert!(r.poll(45_000));
        assert!(!r.poll(45_001));
        assert_eq!(r.next_due(), None);
    }

    #[test]
    fn forced_reannounce_bypasses_the_unchanged_content_check() {
        // `needs_reregister` says no for identical content; the forced
        // path does not consult it (it re-sends the stored service).
        let a = plan(&host_published(None), Some(&thumb(1)));
        let b = plan(&host_published(None), Some(&thumb(1)));
        assert!(!needs_reregister(Some(&a), &b));
        let code = include_str!("discovery.rs")
            .split(concat!("#[cfg(", "test)]"))
            .next()
            .unwrap();
        let task = code
            .split("fn spawn_reannounce")
            .nth(1)
            .and_then(|s| s.split("\n}\n").next())
            .unwrap();
        assert!(!task.contains("needs_reregister"));
    }

    fn txt_with(extra: &[(&str, &str)]) -> ObservedService {
        let mut txt = v1_txt(&fp(2));
        txt.extend(extra.iter().map(|(k, v)| (k.to_string(), v.to_string())));
        observed_v1(txt)
    }

    fn advert_of(obs: &ObservedService) -> Advert {
        match classify(obs, None) {
            Observed::V1(a) => *a,
            other => panic!("expected v1, got {other:?}"),
        }
    }

    #[test]
    fn wp_and_r_are_read_from_the_advertisement() {
        let t = thumb(9);
        let a = advert_of(&txt_with(&[("wp", &t.to_wp()), ("r", "12")]));
        assert_eq!(a.wallpaper, Some(t));
        assert_eq!(a.round, Some(12));
        // Absent: none, and the rest is unaffected.
        let a = advert_of(&observed_v1(v1_txt(&fp(2))));
        assert_eq!(a.wallpaper, None);
        assert_eq!(a.round, None);
        assert_eq!(a.name, "Sample Desk");
    }

    #[test]
    fn unusable_wp_reads_as_none_and_keeps_the_rest() {
        let good = thumb(9).to_wp();
        let bad_chars = good.replace('A', "!");
        let wrong_version = format!("2{}", &good[1..]);
        let non_ascii = format!("1{}", "é".repeat(80)); // 161 bytes, not ASCII
        let huge = "A".repeat(100_000);
        let cases = [
            "",
            "1",
            &good[..160],
            &format!("{good}A"),
            &bad_chars,
            &wrong_version,
            &non_ascii,
            &huge,
        ];
        for bad in cases {
            let a = advert_of(&txt_with(&[("wp", bad), ("r", "3")]));
            assert_eq!(a.wallpaper, None, "{:?}", bad.get(..8));
            assert_eq!(a.round, Some(3));
            assert_eq!(a.name, "Sample Desk");
            assert_eq!(a.role, Role::Member);
            assert_eq!(a.addresses, vec![ip("192.0.2.20"), ip("192.0.2.10")]);
        }
    }

    #[test]
    fn unusable_r_reads_as_none_and_keeps_the_rest() {
        let t = thumb(9);
        let huge = "9".repeat(100_000);
        for bad in [
            "",
            "x",
            "-1",
            "+5",
            " 5",
            "5 ",
            "1.5",
            "4294967296",
            "0x10",
            "٣",
            &huge,
        ] {
            let a = advert_of(&txt_with(&[("r", bad), ("wp", &t.to_wp())]));
            assert_eq!(a.round, None, "{:?}", bad.get(..8));
            assert_eq!(a.wallpaper, Some(t.clone()));
        }
        assert_eq!(advert_of(&txt_with(&[("r", "0")])).round, Some(0));
        assert_eq!(
            advert_of(&txt_with(&[("r", "4294967295")])).round,
            Some(u32::MAX)
        );
        assert_eq!(advert_of(&txt_with(&[("r", "007")])).round, Some(7));
    }

    #[test]
    fn wallpaper_and_round_do_not_make_claims_disputed() {
        let mut book = ClaimBook::default();
        let a = advert_of(&txt_with(&[("r", "1")]));
        let mut b = a.clone();
        b.wallpaper = Some(thumb(1));
        b.round = Some(2);
        book.resolved("one._roamkey._udp.local.", a);
        book.resolved("two._roamkey._udp.local.", b);
        let view = book.view(&fp(2)).unwrap();
        assert!(!view.disputed);
    }

    #[test]
    fn published_wp_and_r_round_trip_through_the_parser() {
        let t = thumb(11);
        let reg = plan(&host_published(Some(5)), Some(&t));
        let txt: Vec<(&str, &str)> = reg
            .props
            .iter()
            .map(|(k, v)| (k.as_str(), v.as_str()))
            .collect();
        let a = advert_of(&observed(&txt));
        assert_eq!(a.wallpaper, Some(t));
        assert_eq!(a.round, Some(5));
        assert_eq!(a.role, Role::Host);
    }
}
