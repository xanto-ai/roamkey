//! This computer's user-facing identity: computer name, primary LAN
//! address and operating system family (data-model E01, research R03).
//!
//! The functions here are synchronous and may run an external command
//! (macOS) or read a file (Linux). Callers on the async runtime should
//! run [`local_identity`] / [`computer_name`] inside `spawn_blocking`;
//! the service reads everything through [`spawn_local_state`].

use std::{
    collections::HashMap,
    net::{IpAddr, Ipv4Addr},
};

use roamkey_ipc::{DeviceOs, IfaceKind, LocalIdentity};

use crate::network::{
    NetworkSnapshot, current_network_id, is_routable_ip, local_addresses_with_kind,
};

/// Test-only override of the computer name (contracts L01).
const NAME_ENV: &str = "ROAMKEY_DEVICE_NAME";
const FALLBACK_NAME: &str = "roamkey";

/// Operating system family of this build.
pub fn local_os() -> DeviceOs {
    if cfg!(target_os = "macos") {
        DeviceOs::Macos
    } else if cfg!(windows) {
        DeviceOs::Windows
    } else {
        DeviceOs::Linux
    }
}

/// Build this computer's identity. `fingerprint` is the certificate
/// fingerprint, supplied by the caller. Blocking.
pub fn local_identity(fingerprint: String) -> LocalIdentity {
    LocalIdentity {
        name: computer_name(),
        address: lan_primary_address(),
        fingerprint,
        os: local_os(),
        wallpaper: None,
    }
}

/// [`local_identity`] plus the interface snapshot the mDNS advertisement
/// is built from, from a single interface enumeration (the identity's
/// LAN address is picked from the snapshot). Blocking.
pub(crate) fn local_identity_and_network(fingerprint: String) -> (LocalIdentity, NetworkSnapshot) {
    let network = NetworkSnapshot::capture();
    let identity = LocalIdentity {
        name: computer_name(),
        address: pick_lan_primary(&network.addresses, &network.kinds),
        fingerprint,
        os: local_os(),
        wallpaper: None,
    };
    (identity, network)
}

/// Everything the service keeps about this computer's network, read in
/// one go off the runtime thread (see [`spawn_local_state`]).
#[derive(Debug, Clone)]
pub(crate) struct LocalState {
    pub(crate) identity: LocalIdentity,
    /// Interfaces the mDNS advertisement is built from.
    pub(crate) network: NetworkSnapshot,
    /// Fingerprint of the network this computer is on (see
    /// [`current_network_id`]); `None` when it cannot be determined.
    pub(crate) network_id: Option<String>,
}

/// [`local_identity_and_network`] plus the network fingerprint. Blocking.
fn local_state(fingerprint: String) -> LocalState {
    let (identity, network) = local_identity_and_network(fingerprint);
    LocalState {
        identity,
        network,
        network_id: current_network_id(),
    }
}

/// Read [`LocalState`] on the blocking pool. Each part is a system query
/// (interfaces, default gateway, an external command on macOS) that can
/// take about a second on some Windows machines, so the service's
/// single-threaded runtime must never run them itself.
pub(crate) fn spawn_local_state(fingerprint: String) -> tokio::task::JoinHandle<LocalState> {
    tokio::task::spawn_blocking(move || local_state(fingerprint))
}

/// User-facing computer name. `ROAMKEY_DEVICE_NAME` (when non-empty)
/// wins; otherwise the platform's friendly name, falling back to the
/// host name. Blocking.
pub fn computer_name() -> String {
    let overridden = std::env::var(NAME_ENV).ok();
    overridden
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .or_else(platform_name)
        .unwrap_or_else(host_name)
}

fn host_name() -> String {
    hostname::get()
        .ok()
        .and_then(|s| s.into_string().ok())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| FALLBACK_NAME.to_string())
}

/// macOS: the "Computer Name" from System Settings.
#[cfg(target_os = "macos")]
fn platform_name() -> Option<String> {
    let out = std::process::Command::new("scutil")
        .args(["--get", "ComputerName"])
        .output()
        .map_err(|e| log::debug!("identity: scutil failed: {e}"))
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let name = String::from_utf8(out.stdout).ok()?.trim().to_string();
    (!name.is_empty()).then_some(name)
}

/// Linux: `PRETTY_HOSTNAME` from `/etc/machine-info`.
#[cfg(target_os = "linux")]
fn platform_name() -> Option<String> {
    let text = std::fs::read_to_string("/etc/machine-info").ok()?;
    parse_pretty_hostname(&text)
}

/// Windows (and other platforms): the host name already is the
/// computer name.
#[cfg(not(any(target_os = "macos", target_os = "linux")))]
fn platform_name() -> Option<String> {
    None
}

/// Extract `PRETTY_HOSTNAME` from `machine-info` text (`KEY=value`
/// lines, value optionally single- or double-quoted).
#[cfg(any(target_os = "linux", test))]
fn parse_pretty_hostname(text: &str) -> Option<String> {
    for line in text.lines() {
        let Some(value) = line.trim().strip_prefix("PRETTY_HOSTNAME=") else {
            continue;
        };
        let value = value.trim();
        let unquoted = ['"', '\'']
            .iter()
            .find_map(|q| value.strip_prefix(*q)?.strip_suffix(*q))
            .unwrap_or(value);
        // Only the escapes that matter for a display name.
        let name = unquoted.replace("\\\"", "\"").replace("\\\\", "\\");
        let name = name.trim();
        if !name.is_empty() {
            return Some(name.to_string());
        }
    }
    None
}

/// Primary LAN address of this computer: first IPv4 on a wired
/// interface, else on Wi-Fi. `None` when there is neither. Blocking.
///
/// Deliberately not `NetworkSnapshot::default_ipv4`, which follows the
/// default route and so picks a tunnel address when a VPN is up.
pub fn lan_primary_address() -> Option<IpAddr> {
    let (addrs, kinds) = local_addresses_with_kind();
    pick_lan_primary(&addrs, &kinds)
}

/// Selection rule behind [`lan_primary_address`]: among routable IPv4
/// addresses of wired or Wi-Fi interfaces, wired first, then Wi-Fi, in
/// the given order. Anything else (tunnel, unknown kind, unlabeled,
/// IPv6, link-local) is ignored.
fn pick_lan_primary(addrs: &[IpAddr], kinds: &HashMap<IpAddr, IfaceKind>) -> Option<IpAddr> {
    let first_of = |wanted: IfaceKind| {
        addrs.iter().copied().find(|ip| {
            matches!(ip, IpAddr::V4(v4) if is_usable_v4(v4)) && kinds.get(ip) == Some(&wanted)
        })
    };
    first_of(IfaceKind::Wired).or_else(|| first_of(IfaceKind::WiFi))
}

fn is_usable_v4(ip: &Ipv4Addr) -> bool {
    is_routable_ip(&IpAddr::V4(*ip))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v4(a: u8, b: u8, c: u8, d: u8) -> IpAddr {
        IpAddr::V4(Ipv4Addr::new(a, b, c, d))
    }

    fn kinds(list: &[(IpAddr, IfaceKind)]) -> HashMap<IpAddr, IfaceKind> {
        list.iter().copied().collect()
    }

    #[test]
    fn wired_beats_wifi_regardless_of_order() {
        let wifi = v4(192, 0, 2, 10);
        let wired = v4(192, 0, 2, 20);
        let k = kinds(&[(wifi, IfaceKind::WiFi), (wired, IfaceKind::Wired)]);
        assert_eq!(pick_lan_primary(&[wifi, wired], &k), Some(wired));
        assert_eq!(pick_lan_primary(&[wired, wifi], &k), Some(wired));
    }

    #[test]
    fn wifi_used_when_no_wired() {
        let wifi = v4(192, 0, 2, 10);
        let k = kinds(&[(wifi, IfaceKind::WiFi)]);
        assert_eq!(pick_lan_primary(&[wifi], &k), Some(wifi));
    }

    #[test]
    fn tunnel_and_virtual_kinds_are_ignored() {
        let tunnel = v4(198, 51, 100, 7);
        let unlabeled = v4(198, 51, 100, 8);
        let wifi = v4(192, 0, 2, 10);
        let k = kinds(&[(tunnel, IfaceKind::Other), (wifi, IfaceKind::WiFi)]);
        assert_eq!(pick_lan_primary(&[tunnel, unlabeled, wifi], &k), Some(wifi));
    }

    #[test]
    fn none_when_nothing_qualifies() {
        let tunnel = v4(198, 51, 100, 7);
        let v6: IpAddr = "fdb7:7db7::1".parse().unwrap();
        let k = kinds(&[(tunnel, IfaceKind::Other), (v6, IfaceKind::Wired)]);
        assert_eq!(pick_lan_primary(&[tunnel, v6], &k), None);
        assert_eq!(pick_lan_primary(&[], &HashMap::new()), None);
    }

    #[test]
    fn link_local_and_loopback_are_ignored() {
        let ll = v4(169, 254, 1, 1);
        let lo = v4(127, 0, 0, 1);
        let k = kinds(&[(ll, IfaceKind::Wired), (lo, IfaceKind::Wired)]);
        assert_eq!(pick_lan_primary(&[ll, lo], &k), None);
    }

    #[test]
    fn pretty_hostname_parsing() {
        assert_eq!(
            parse_pretty_hostname("PRETTY_HOSTNAME=\"Sample Desk\"\nICON_NAME=computer\n"),
            Some("Sample Desk".to_string())
        );
        assert_eq!(
            parse_pretty_hostname("ICON_NAME=x\nPRETTY_HOSTNAME=sample-box"),
            Some("sample-box".to_string())
        );
        assert_eq!(
            parse_pretty_hostname("PRETTY_HOSTNAME='It\\'s'"),
            Some("It\\'s".to_string())
        );
        assert_eq!(parse_pretty_hostname("PRETTY_HOSTNAME=\"\"\n"), None);
        assert_eq!(parse_pretty_hostname("ICON_NAME=x\n"), None);
    }

    #[test]
    fn env_override_wins_and_blank_is_ignored() {
        // Single test touching the variable, so no cross-test race.
        std::env::set_var(NAME_ENV, "  sample-override ");
        assert_eq!(computer_name(), "sample-override");
        std::env::set_var(NAME_ENV, "   ");
        assert!(!computer_name().trim().is_empty());
        assert_ne!(computer_name(), "   ");
        std::env::remove_var(NAME_ENV);
    }
}
