//! Local network identity + interface classification.
//!
//! Two jobs, both backed by `netdev` (cross-platform):
//!
//! 1. **Network fingerprint** ([`current_network_id`]) — a stable,
//!    opaque id for "which LAN am I on right now", used to scope
//!    per-network address locks (a lock set at home shouldn't pin a
//!    home IP at a coffee shop). The default-gateway MAC is the
//!    primary signal: it survives DHCP lease changes and distinguishes
//!    two different routers that both hand out `192.168.1.0/24`. Falls
//!    back to the default interface's subnet when no gateway MAC is
//!    available (point-to-point links, some VPNs).
//!
//! 2. **Interface advertisement** ([`local_addresses_with_kind`]) — the
//!    set of physical-interface addresses this host should advertise
//!    over mDNS, each tagged Wired/Wi-Fi so peers can label them. The
//!    interface *type* is invisible from L3, so the owner is the only
//!    one who can classify it.

use std::{
    collections::HashMap,
    net::{IpAddr, Ipv4Addr, Ipv6Addr},
};

use netdev::interface::types::InterfaceType;
use roamkey_ipc::IfaceKind;

/// Opaque fingerprint of the machine's current network, or `None` when
/// it can't be determined (no gateway, no addressed default interface)
/// — in which case per-network locks simply don't apply and the base
/// [`roamkey_ipc::ConnectionMode`] is used. Blocking.
pub(crate) fn current_network_id() -> Option<String> {
    // Primary: the default gateway's MAC. Stable per physical network.
    if let Ok(gw) = netdev::get_default_gateway() {
        let mac = gw.mac_addr.to_string();
        if !mac.is_empty() && mac != "00:00:00:00:00:00" {
            return Some(format!("gw:{mac}"));
        }
    }
    // Fallback: the default interface's subnet. Weaker (two different
    // 192.168.1.0/24 networks collide) but better than nothing.
    let iface = netdev::get_default_interface().ok()?;
    let net = iface.ipv4.first()?;
    Some(format!("net:{}/{}", net.network(), net.prefix_len()))
}

/// Map a `netdev` interface type to the coarse kind we surface to
/// users. Everything that isn't clearly Ethernet or Wi-Fi (loopback,
/// VPN/tunnel, bridge, cellular, unknown) collapses to `Other`.
pub(crate) fn iface_kind(t: InterfaceType) -> IfaceKind {
    match t {
        InterfaceType::Ethernet
        | InterfaceType::Ethernet3Megabit
        | InterfaceType::FastEthernetT
        | InterfaceType::FastEthernetFx
        | InterfaceType::GigabitEthernet => IfaceKind::Wired,
        InterfaceType::Wireless80211 | InterfaceType::PeerToPeerWireless => IfaceKind::WiFi,
        _ => IfaceKind::Other,
    }
}

/// Virtual-interface name prefixes to never advertise — container
/// bridges, libvirt, VM host-only nets, raw tun/tap. These often
/// present as Ethernet at the link layer (so the type check alone
/// misses them) yet carry host-local addresses no LAN peer can reach.
const VIRTUAL_IFACE_PREFIXES: &[&str] = &[
    "docker", "br-", "virbr", "veth", "vmnet", "vboxnet", "tap", "tun", "utun", "zt",
];

fn is_virtual_name(name: &str) -> bool {
    VIRTUAL_IFACE_PREFIXES.iter().any(|p| name.starts_with(p))
}

/// True for addresses worth advertising / dialing: globally- or
/// LAN-routable unicast. Excludes loopback, unspecified, and link-local
/// (IPv4 169.254/16 and IPv6 `fe80::/10` — the latter needs a scope id
/// we can't carry, see `dns::is_unusable_candidate`).
pub(crate) fn is_routable_ip(ip: &IpAddr) -> bool {
    if ip.is_loopback() || ip.is_unspecified() {
        return false;
    }
    match ip {
        IpAddr::V4(v4) => !v4.is_link_local(),
        IpAddr::V6(v6) => !is_v6_link_local(v6),
    }
}

fn is_v6_link_local(v6: &Ipv6Addr) -> bool {
    (v6.segments()[0] & 0xffc0) == 0xfe80
}

/// Point-in-time view of this computer's interfaces, everything the
/// mDNS advertisement needs. Taking one is a blocking system query
/// (about a second per call on some Windows machines), so it is taken
/// off the async runtime ([`NetworkSnapshot::capture`] inside
/// `spawn_blocking`) and the advertisement is built from the copy.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct NetworkSnapshot {
    /// IPv4 of the interface that owns the default route. On macOS the
    /// default route reflects the user's service order, on Linux the
    /// lowest-metric route, on Windows what `GetBestRoute2` selects.
    pub(crate) default_ipv4: Option<Ipv4Addr>,
    /// Kind of the default-route interface, used to label the advertised
    /// "primary" address — which may live on a non-physical interface
    /// (e.g. a VPN tunnel) that [`local_addresses_with_kind`] filters
    /// out, leaving it otherwise unlabeled.
    pub(crate) default_kind: Option<IfaceKind>,
    /// Addresses to advertise: every IPv4 and the first IPv6 of each
    /// physical interface (see [`advertisable_addresses`]).
    pub(crate) addresses: Vec<IpAddr>,
    /// Interface kind of each address in `addresses`.
    pub(crate) kinds: HashMap<IpAddr, IfaceKind>,
}

impl NetworkSnapshot {
    /// Query the system. Blocking: call inside `spawn_blocking`.
    pub(crate) fn capture() -> Self {
        let default = netdev::get_default_interface().ok();
        let (addresses, kinds) = advertisable_addresses(&local_interfaces());
        Self {
            default_ipv4: default
                .as_ref()
                .and_then(|iface| iface.ipv4.first().map(|net| net.addr())),
            default_kind: default.map(|iface| iface_kind(iface.if_type)),
            addresses,
            kinds,
        }
    }
}

/// Addresses of one physical interface, filtered to what is worth
/// advertising, in the order `netdev` reports them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct InterfaceAddrs {
    pub(crate) kind: IfaceKind,
    pub(crate) ipv4: Vec<Ipv4Addr>,
    pub(crate) ipv6: Vec<Ipv6Addr>,
}

/// Keep one interface if it is Wired/Wi-Fi, not virtual, and has at
/// least one routable address; `None` otherwise.
fn group_interface(
    name: &str,
    if_type: InterfaceType,
    ipv4: impl IntoIterator<Item = Ipv4Addr>,
    ipv6: impl IntoIterator<Item = Ipv6Addr>,
) -> Option<InterfaceAddrs> {
    let kind = iface_kind(if_type);
    if kind == IfaceKind::Other || is_virtual_name(name) {
        return None;
    }
    let ipv4: Vec<Ipv4Addr> = ipv4
        .into_iter()
        .filter(|a| is_routable_ip(&IpAddr::V4(*a)))
        .collect();
    let ipv6: Vec<Ipv6Addr> = ipv6
        .into_iter()
        .filter(|a| is_routable_ip(&IpAddr::V6(*a)))
        .collect();
    (!ipv4.is_empty() || !ipv6.is_empty()).then_some(InterfaceAddrs { kind, ipv4, ipv6 })
}

/// This host's advertisable physical-interface addresses, grouped per
/// interface. Loopback, VPN, container/virtual interfaces and
/// non-routable addresses are dropped. Blocking.
pub(crate) fn local_interfaces() -> Vec<InterfaceAddrs> {
    netdev::get_interfaces()
        .into_iter()
        .filter_map(|iface| {
            group_interface(
                &iface.name,
                iface.if_type,
                iface.ipv4.iter().map(|n| n.addr()),
                iface.ipv6.iter().map(|n| n.addr()),
            )
        })
        .collect()
}

/// Every address of `groups` (IPv4 then IPv6 per interface) and its kind.
fn all_addresses(groups: &[InterfaceAddrs]) -> (Vec<IpAddr>, HashMap<IpAddr, IfaceKind>) {
    collect_addresses(groups, usize::MAX)
}

/// What the mDNS advertisement carries: every IPv4 address and only the
/// first IPv6 address of each interface. Several global IPv6 addresses
/// (privacy addresses) on one interface are what would blow up the
/// advertisement; IPv4 is what peers actually dial.
pub(crate) fn advertisable_addresses(
    groups: &[InterfaceAddrs],
) -> (Vec<IpAddr>, HashMap<IpAddr, IfaceKind>) {
    collect_addresses(groups, 1)
}

fn collect_addresses(
    groups: &[InterfaceAddrs],
    max_ipv6: usize,
) -> (Vec<IpAddr>, HashMap<IpAddr, IfaceKind>) {
    let mut addrs = Vec::new();
    let mut kinds = HashMap::new();
    for group in groups {
        let v4 = group.ipv4.iter().map(|a| IpAddr::V4(*a));
        let v6 = group.ipv6.iter().take(max_ipv6).map(|a| IpAddr::V6(*a));
        for ip in v4.chain(v6) {
            addrs.push(ip);
            kinds.insert(ip, group.kind);
        }
    }
    (addrs, kinds)
}

/// Enumerate this host's advertisable physical-interface addresses and
/// their kinds. Returns `(addresses, ip -> kind)`. Only Wired/Wi-Fi
/// interfaces with routable addresses are included; loopback, VPN, and
/// container/virtual interfaces are dropped so peers don't see junk
/// candidates. Not capped (unlike [`advertisable_addresses`]). Blocking.
pub(crate) fn local_addresses_with_kind() -> (Vec<IpAddr>, HashMap<IpAddr, IfaceKind>) {
    all_addresses(&local_interfaces())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_interface_types() {
        assert_eq!(iface_kind(InterfaceType::GigabitEthernet), IfaceKind::Wired);
        assert_eq!(iface_kind(InterfaceType::Wireless80211), IfaceKind::WiFi);
        assert_eq!(iface_kind(InterfaceType::Tunnel), IfaceKind::Other);
        assert_eq!(iface_kind(InterfaceType::Loopback), IfaceKind::Other);
        assert_eq!(iface_kind(InterfaceType::Bridge), IfaceKind::Other);
    }

    #[test]
    fn routable_filter_excludes_loopback_and_link_local() {
        assert!(is_routable_ip(&IpAddr::V4(Ipv4Addr::new(192, 168, 1, 5))));
        assert!(!is_routable_ip(&IpAddr::V4(Ipv4Addr::LOCALHOST)));
        assert!(!is_routable_ip(&IpAddr::V4(Ipv4Addr::new(169, 254, 1, 1))));
        assert!(!is_routable_ip(&"fe80::1".parse::<IpAddr>().unwrap()));
        assert!(is_routable_ip(&"fdb7:7db7::1".parse::<IpAddr>().unwrap()));
    }

    #[test]
    fn virtual_names_are_skipped() {
        assert!(is_virtual_name("docker0"));
        assert!(is_virtual_name("br-1a2b3c"));
        assert!(is_virtual_name("veth9f8e"));
        assert!(!is_virtual_name("enp191s0"));
        assert!(!is_virtual_name("wlan0"));
    }

    fn v4(s: &str) -> Ipv4Addr {
        s.parse().unwrap()
    }

    fn v6(s: &str) -> Ipv6Addr {
        s.parse().unwrap()
    }

    #[test]
    fn grouping_keeps_physical_interfaces_and_routable_addresses() {
        let g = group_interface(
            "sample-eth0",
            InterfaceType::GigabitEthernet,
            [v4("192.0.2.10"), v4("169.254.1.1"), v4("192.0.2.11")],
            [v6("fe80::1"), v6("2001:db8::1"), v6("2001:db8::2")],
        )
        .unwrap();
        assert_eq!(g.kind, IfaceKind::Wired);
        assert_eq!(g.ipv4, vec![v4("192.0.2.10"), v4("192.0.2.11")]);
        assert_eq!(g.ipv6, vec![v6("2001:db8::1"), v6("2001:db8::2")]);
    }

    #[test]
    fn grouping_drops_virtual_other_and_empty_interfaces() {
        let one = || [v4("192.0.2.10")];
        assert!(group_interface("docker0", InterfaceType::Ethernet, one(), []).is_none());
        assert!(group_interface("sample0", InterfaceType::Tunnel, one(), []).is_none());
        assert!(group_interface("sample0", InterfaceType::Loopback, one(), []).is_none());
        // Only link-local / loopback addresses: nothing to advertise.
        assert!(
            group_interface(
                "sample0",
                InterfaceType::Wireless80211,
                [v4("169.254.1.1"), v4("127.0.0.1")],
                [v6("fe80::1")],
            )
            .is_none()
        );
    }

    fn two_interfaces() -> Vec<InterfaceAddrs> {
        vec![
            InterfaceAddrs {
                kind: IfaceKind::Wired,
                ipv4: vec![v4("192.0.2.10"), v4("192.0.2.11")],
                ipv6: vec![v6("2001:db8::1"), v6("2001:db8::2"), v6("2001:db8::3")],
            },
            InterfaceAddrs {
                kind: IfaceKind::WiFi,
                ipv4: vec![v4("192.0.2.20")],
                ipv6: vec![v6("2001:db8::20"), v6("2001:db8::21")],
            },
        ]
    }

    #[test]
    fn flat_addresses_keep_the_order_and_kinds_of_the_old_function() {
        let (addrs, kinds) = all_addresses(&two_interfaces());
        let expect: Vec<IpAddr> = [
            "192.0.2.10",
            "192.0.2.11",
            "2001:db8::1",
            "2001:db8::2",
            "2001:db8::3",
            "192.0.2.20",
            "2001:db8::20",
            "2001:db8::21",
        ]
        .iter()
        .map(|s| s.parse().unwrap())
        .collect();
        assert_eq!(addrs, expect);
        assert_eq!(
            kinds[&"2001:db8::3".parse::<IpAddr>().unwrap()],
            IfaceKind::Wired
        );
        assert_eq!(
            kinds[&"192.0.2.20".parse::<IpAddr>().unwrap()],
            IfaceKind::WiFi
        );
    }

    #[test]
    fn advertised_addresses_are_all_ipv4_and_the_first_ipv6_per_interface() {
        let (addrs, kinds) = advertisable_addresses(&two_interfaces());
        let expect: Vec<IpAddr> = [
            "192.0.2.10",
            "192.0.2.11",
            "2001:db8::1",
            "192.0.2.20",
            "2001:db8::20",
        ]
        .iter()
        .map(|s| s.parse().unwrap())
        .collect();
        assert_eq!(addrs, expect);
        assert_eq!(kinds.len(), 5);
    }
}
