use std::{
    cell::RefCell,
    collections::{HashMap, HashSet},
    net::{IpAddr, SocketAddr},
    rc::Rc,
};

use slab::Slab;

use roamkey_ipc::{
    ClientConfig, ClientHandle, ClientState, ConnectionMode, CrossingModifier, IfaceKind, Position,
    arrangement::Cell, group::normalize_fingerprint,
};
use roamkey_proto::ClipboardPayload;

use crate::config::ConfigClient;
use crate::group::KnownClient;

/// Host name in the form used for matching: no trailing dot, no
/// `.local` suffix, lower case.
fn hostname_key(name: &str) -> String {
    let name = name.trim().trim_end_matches('.');
    let name = name.strip_suffix(".local").unwrap_or(name);
    name.to_ascii_lowercase()
}

/// Normalized configured fingerprint of `config`. A configured value
/// that is not a valid fingerprint yields `None` here, so it matches
/// nothing (and dialing such a client always fails verification).
fn configured_fingerprint(config: &ClientConfig) -> Option<String> {
    config
        .fingerprint
        .as_deref()
        .and_then(normalize_fingerprint)
}

#[derive(Clone, Default)]
pub struct ClientManager {
    clients: Rc<RefCell<Slab<(ClientConfig, ClientState)>>>,
    /// Certificate fingerprint presented by each client on its latest
    /// DTLS session. Daemon-internal (not part of the IPC state); used to
    /// pin the TLS file channel to the same peer.
    peer_fingerprints: Rc<RefCell<HashMap<ClientHandle, String>>>,
    /// Side of this computer's screen on which a client currently has a
    /// barrier. Separate from being enabled: an enabled client that is not
    /// next to the host stays connected without one (feature 003).
    barriers: Rc<RefCell<HashMap<ClientHandle, Position>>>,
    /// Cell of a client without a configured fingerprint; the others have
    /// theirs in the saved arrangement (data-model E03).
    cells: Rc<RefCell<HashMap<ClientHandle, Cell>>>,
}

impl ClientManager {
    /// get all clients
    pub fn clients(&self) -> Vec<(ClientConfig, ClientState)> {
        self.clients
            .borrow()
            .iter()
            .map(|(_, c)| c.clone())
            .collect::<Vec<_>>()
    }

    pub fn add_with_config(&self, config_client: ConfigClient) -> ClientHandle {
        let cell = config_client.cell;
        let config = ClientConfig {
            hostname: config_client.hostname,
            fix_ips: config_client.ips.into_iter().collect(),
            port: config_client.port,
            pos: config_client.pos,
            cmd: config_client.enter_hook,
            mode: config_client.mode,
            network_locks: config_client.network_locks,
            clipboard_send: config_client.clipboard_send,
            clipboard_receive: config_client.clipboard_receive,
            file_send: config_client.file_send,
            file_receive: config_client.file_receive,
            command_as_ctrl: config_client.command_as_ctrl,
            require_crossing_modifier: config_client.require_crossing_modifier,
            crossing_modifier: config_client.crossing_modifier,
            fingerprint: config_client.fingerprint,
            managed: config_client.managed,
            entered: config_client.entered,
        };
        let state = ClientState {
            active: config_client.active,
            ips: HashSet::from_iter(config.fix_ips.iter().cloned()),
            ..Default::default()
        };
        let handle = self.add_client();
        self.set_config(handle, config);
        self.set_state(handle, state);
        self.set_cell(handle, cell);
        handle
    }

    /// add a new client to this manager
    pub fn add_client(&self) -> ClientHandle {
        self.clients.borrow_mut().insert(Default::default()) as ClientHandle
    }

    /// Add a connection the user creates now. Unlike [`Self::add_client`]
    /// (all-default, used for entries restored from the config file), it
    /// starts with clipboard and file sharing on (F01).
    pub fn add_new_connection(&self) -> ClientHandle {
        let handle = self.add_client();
        self.set_config(handle, ClientConfig::new_connection());
        handle
    }

    /// set the config of the given client
    pub fn set_config(&self, handle: ClientHandle, config: ClientConfig) {
        if let Some((c, _)) = self.clients.borrow_mut().get_mut(handle as usize) {
            *c = config;
        }
    }

    /// set the state of the given client
    pub fn set_state(&self, handle: ClientHandle, state: ClientState) {
        if let Some((_, s)) = self.clients.borrow_mut().get_mut(handle as usize) {
            *s = state;
        }
    }

    /// activate the given client
    /// returns, whether the client was activated
    pub fn activate_client(&self, handle: ClientHandle) -> bool {
        let mut clients = self.clients.borrow_mut();
        match clients.get_mut(handle as usize) {
            Some((_, s)) if !s.active => {
                s.active = true;
                true
            }
            _ => false,
        }
    }

    /// deactivate the given client
    /// returns, whether the client was deactivated
    pub fn deactivate_client(&self, handle: ClientHandle) -> bool {
        let mut clients = self.clients.borrow_mut();
        match clients.get_mut(handle as usize) {
            Some((_, s)) if s.active => {
                s.active = false;
                true
            }
            _ => false,
        }
    }

    /// find a client by its address
    ///
    /// Matches against the union of (a) the client's known ip set
    /// `s.ips` (`fix_ips` plus DNS-resolved addresses), and (b) the
    /// client's currently-active outbound DTLS address. The
    /// `active_addr` fallback covers mDNS-primary scenarios where
    /// the dialer picked an address that wasn't in DNS — the
    /// listen-side counterpart of that connection arrives from the
    /// same IP, which we'd otherwise drop on the floor (silently
    /// breaking peer-version display, among other things).
    pub fn get_client(&self, addr: SocketAddr) -> Option<ClientHandle> {
        // since there shouldn't be more than a handful of clients at any given
        // time this is likely faster than using a HashMap
        self.clients
            .borrow()
            .iter()
            .find_map(|(k, (_, s))| {
                if !s.active {
                    return None;
                }
                let ip = addr.ip();
                let active_match = s.active_addr.is_some_and(|a| a.ip() == ip);
                if s.ips.contains(&ip) || active_match {
                    Some(k)
                } else {
                    None
                }
            })
            .map(|p| p as ClientHandle)
    }

    /// The client whose barrier is on side `pos` of this computer's screen.
    pub fn client_at(&self, pos: Position) -> Option<ClientHandle> {
        self.barriers
            .borrow()
            .iter()
            .find_map(|(handle, side)| (*side == pos).then_some(*handle))
    }

    /// Record that `handle` has a barrier on `side`, or none.
    pub(crate) fn set_barrier(&self, handle: ClientHandle, side: Option<Position>) {
        let mut barriers = self.barriers.borrow_mut();
        match side {
            Some(side) => barriers.insert(handle, side),
            None => barriers.remove(&handle),
        };
    }

    /// Every client with a barrier and its side.
    pub(crate) fn barriers(&self) -> Vec<(ClientHandle, Position)> {
        self.barriers
            .borrow()
            .iter()
            .map(|(h, p)| (*h, *p))
            .collect()
    }

    /// Record the cell of a client without a configured fingerprint;
    /// ignored for the others (E03). Returns `true` when it changed.
    pub(crate) fn set_cell(&self, handle: ClientHandle, cell: Option<Cell>) -> bool {
        let own = self
            .clients
            .borrow()
            .get(handle as usize)
            .is_some_and(|(c, _)| c.fingerprint.is_none());
        let mut cells = self.cells.borrow_mut();
        match cell.filter(|_| own) {
            Some(cell) => cells.insert(handle, cell) != Some(cell),
            None => cells.remove(&handle).is_some(),
        }
    }

    /// The cell to save in the client's own entry, see [`Self::set_cell`].
    pub(crate) fn cell(&self, handle: ClientHandle) -> Option<Cell> {
        self.cells.borrow().get(&handle).copied()
    }

    pub(crate) fn get_hostname(&self, handle: ClientHandle) -> Option<String> {
        self.clients
            .borrow_mut()
            .get_mut(handle as usize)
            .and_then(|(c, _)| c.hostname.clone())
    }

    /// get the position of the corresponding client
    pub(crate) fn get_pos(&self, handle: ClientHandle) -> Option<Position> {
        self.clients
            .borrow()
            .get(handle as usize)
            .map(|(c, _)| c.pos)
    }

    /// remove a client from the list
    pub fn remove_client(&self, client: ClientHandle) -> Option<(ClientConfig, ClientState)> {
        // remove id from occupied ids
        self.peer_fingerprints.borrow_mut().remove(&client);
        self.barriers.borrow_mut().remove(&client);
        self.cells.borrow_mut().remove(&client);
        self.clients.borrow_mut().try_remove(client as usize)
    }

    /// get the config & state of the given client
    pub fn get_state(&self, handle: ClientHandle) -> Option<(ClientConfig, ClientState)> {
        self.clients.borrow().get(handle as usize).cloned()
    }

    /// get the current config & state of all clients
    pub fn get_client_states(&self) -> Vec<(ClientHandle, ClientConfig, ClientState)> {
        self.clients
            .borrow()
            .iter()
            .map(|(k, v)| (k as ClientHandle, v.0.clone(), v.1.clone()))
            .collect()
    }

    /// update the fix ips of the client
    pub fn set_fix_ips(&self, handle: ClientHandle, fix_ips: Vec<IpAddr>) {
        if let Some((c, _)) = self.clients.borrow_mut().get_mut(handle as usize) {
            c.fix_ips = fix_ips
        }
        self.update_ips(handle);
    }

    /// update the dns-ips of the client
    pub fn set_dns_ips(&self, handle: ClientHandle, dns_ips: Vec<IpAddr>) {
        if let Some((_, s)) = self.clients.borrow_mut().get_mut(handle as usize) {
            s.dns_ips = dns_ips
        }
        self.update_ips(handle);
    }

    fn update_ips(&self, handle: ClientHandle) {
        if let Some((c, s)) = self.clients.borrow_mut().get_mut(handle as usize) {
            s.ips = c
                .fix_ips
                .iter()
                .cloned()
                .chain(s.dns_ips.iter().cloned())
                .chain(s.discovered_ips.iter().cloned())
                .collect::<HashSet<_>>();
            // Drop per-address metadata for addresses that are no longer
            // candidates so the GUI never shows a stale RTT / label next
            // to an IP that has since disappeared from DNS / discovery /
            // the fix list.
            s.latencies.retain(|ip, _| s.ips.contains(ip));
            s.interfaces.retain(|ip, _| s.ips.contains(ip));
        }
    }

    /// update the hostname of the given client
    /// this automatically clears the active ip address and ips from dns
    pub fn set_hostname(&self, handle: ClientHandle, hostname: Option<String>) -> bool {
        let mut clients = self.clients.borrow_mut();
        let Some((c, s)) = clients.get_mut(handle as usize) else {
            return false;
        };

        // hostname changed
        if c.hostname != hostname {
            c.hostname = hostname;
            s.active_addr = None;
            s.dns_ips.clear();
            drop(clients);
            self.update_ips(handle);
            true
        } else {
            false
        }
    }

    /// update the port of the client
    pub(crate) fn set_port(&self, handle: ClientHandle, port: u16) {
        match self.clients.borrow_mut().get_mut(handle as usize) {
            Some((c, s)) if c.port != port => {
                c.port = port;
                s.active_addr = s.active_addr.map(|a| SocketAddr::new(a.ip(), port));
            }
            _ => {}
        };
    }

    /// update the position of the client
    /// returns true, if a change in capture position is required (pos changed & client is active)
    pub(crate) fn set_pos(&self, handle: ClientHandle, pos: Position) -> bool {
        match self.clients.borrow_mut().get_mut(handle as usize) {
            Some((c, s)) if c.pos != pos => {
                log::info!("update pos {handle} {} -> {}", c.pos, pos);
                c.pos = pos;
                s.active
            }
            _ => false,
        }
    }

    /// update the enter hook command of the client
    pub(crate) fn set_enter_hook(&self, handle: ClientHandle, enter_hook: Option<String>) {
        if let Some((c, _s)) = self.clients.borrow_mut().get_mut(handle as usize) {
            c.cmd = enter_hook;
        }
    }

    /// set resolving status of the client
    pub(crate) fn set_resolving(&self, handle: ClientHandle, status: bool) {
        if let Some((_, s)) = self.clients.borrow_mut().get_mut(handle as usize) {
            s.resolving = status;
        }
    }

    /// get the enter hook command
    pub(crate) fn get_enter_cmd(&self, handle: ClientHandle) -> Option<String> {
        self.clients
            .borrow()
            .get(handle as usize)
            .and_then(|(c, _)| c.cmd.clone())
    }

    /// returns all clients that are currently registered
    pub(crate) fn registered_clients(&self) -> Vec<ClientHandle> {
        self.clients
            .borrow()
            .iter()
            .map(|(h, _)| h as ClientHandle)
            .collect()
    }

    /// returns all clients that are currently active
    pub(crate) fn active_clients(&self) -> Vec<ClientHandle> {
        self.clients
            .borrow()
            .iter()
            .filter(|(_, (_, s))| s.active)
            .map(|(h, _)| h as ClientHandle)
            .collect()
    }

    pub(crate) fn set_active_addr(&self, handle: ClientHandle, addr: Option<SocketAddr>) {
        if let Some((_, s)) = self.clients.borrow_mut().get_mut(handle as usize) {
            s.active_addr = addr;
        }
    }

    pub(crate) fn set_alive(&self, handle: ClientHandle, alive: bool) {
        if let Some((_, s)) = self.clients.borrow_mut().get_mut(handle as usize) {
            s.alive = alive;
        }
    }

    pub(crate) fn set_peer_fingerprint(&self, handle: ClientHandle, fingerprint: Option<String>) {
        let mut map = self.peer_fingerprints.borrow_mut();
        match fingerprint {
            Some(fp) => map.insert(handle, fp),
            None => map.remove(&handle),
        };
    }

    pub(crate) fn peer_fingerprint(&self, handle: ClientHandle) -> Option<String> {
        self.peer_fingerprints.borrow().get(&handle).cloned()
    }

    pub(crate) fn set_peer_commit(&self, handle: ClientHandle, commit: Option<[u8; 8]>) {
        if let Some((_, s)) = self.clients.borrow_mut().get_mut(handle as usize) {
            s.peer_commit = commit;
        }
    }

    pub(crate) fn active_addr(&self, handle: ClientHandle) -> Option<SocketAddr> {
        self.clients
            .borrow()
            .get(handle as usize)
            .and_then(|(_, s)| s.active_addr)
    }

    pub(crate) fn alive(&self, handle: ClientHandle) -> bool {
        self.clients
            .borrow()
            .get(handle as usize)
            .map(|(_, s)| s.alive)
            .unwrap_or(false)
    }

    pub(crate) fn get_port(&self, handle: ClientHandle) -> Option<u16> {
        self.clients
            .borrow()
            .get(handle as usize)
            .map(|(c, _)| c.port)
    }

    pub(crate) fn get_ips(&self, handle: ClientHandle) -> Option<HashSet<IpAddr>> {
        self.clients
            .borrow()
            .get(handle as usize)
            .map(|(_, s)| s.ips.clone())
    }

    /// Update the per-pair clipboard-send gate for the given client.
    /// Returns `true` when the value changed (so callers can avoid
    /// no-op config writes / frontend broadcasts).
    pub(crate) fn set_clipboard_send(&self, handle: ClientHandle, enabled: bool) -> bool {
        match self.clients.borrow_mut().get_mut(handle as usize) {
            Some((c, _)) if c.clipboard_send != enabled => {
                c.clipboard_send = enabled;
                true
            }
            _ => false,
        }
    }

    /// Update the per-pair gate for clipboard text the given client
    /// sends back over our outgoing connection. Returns `true` when the
    /// value changed.
    pub(crate) fn set_clipboard_receive(&self, handle: ClientHandle, enabled: bool) -> bool {
        match self.clients.borrow_mut().get_mut(handle as usize) {
            Some((c, _)) if c.clipboard_receive != enabled => {
                c.clipboard_receive = enabled;
                true
            }
            _ => false,
        }
    }

    pub(crate) fn clipboard_receive_enabled(&self, handle: ClientHandle) -> bool {
        self.clients
            .borrow()
            .get(handle as usize)
            .is_some_and(|(c, _)| c.clipboard_receive)
    }

    /// Update the per-pair file-send gate for the given client. Returns
    /// `true` when the value changed.
    pub fn set_file_send(&self, handle: ClientHandle, enabled: bool) -> bool {
        match self.clients.borrow_mut().get_mut(handle as usize) {
            Some((c, _)) if c.file_send != enabled => {
                c.file_send = enabled;
                true
            }
            _ => false,
        }
    }

    /// Update the per-pair gate for files the given client offers over
    /// our outgoing connection. Returns `true` when the value changed.
    pub fn set_file_receive(&self, handle: ClientHandle, enabled: bool) -> bool {
        match self.clients.borrow_mut().get_mut(handle as usize) {
            Some((c, _)) if c.file_receive != enabled => {
                c.file_receive = enabled;
                true
            }
            _ => false,
        }
    }

    /// Whether text may be sent to `handle`. `false` for unknown handles.
    pub fn clipboard_send_enabled(&self, handle: ClientHandle) -> bool {
        self.clients
            .borrow()
            .get(handle as usize)
            .is_some_and(|(c, _)| c.clipboard_send)
    }

    /// Whether files may be sent to `handle`. `false` for unknown handles.
    pub fn file_send_enabled(&self, handle: ClientHandle) -> bool {
        self.clients
            .borrow()
            .get(handle as usize)
            .is_some_and(|(c, _)| c.file_send)
    }

    /// Whether files offered by `handle` may be received. `false` for
    /// unknown handles.
    pub fn file_receive_enabled(&self, handle: ClientHandle) -> bool {
        self.clients
            .borrow()
            .get(handle as usize)
            .is_some_and(|(c, _)| c.file_receive)
    }

    /// Record whether the peer behind `handle` supports file transfer
    /// (`None` = unknown / not connected). Returns `true` when the value
    /// changed.
    pub fn set_file_transfer_supported(
        &self,
        handle: ClientHandle,
        supported: Option<bool>,
    ) -> bool {
        match self.clients.borrow_mut().get_mut(handle as usize) {
            Some((_, s)) if s.file_transfer_supported != supported => {
                s.file_transfer_supported = supported;
                true
            }
            _ => false,
        }
    }

    /// Update the macOS Command-to-Control alias for an outgoing
    /// client. Returns `true` only when the value changed.
    pub(crate) fn set_command_as_ctrl(&self, handle: ClientHandle, enabled: bool) -> bool {
        match self.clients.borrow_mut().get_mut(handle as usize) {
            Some((c, _)) if c.command_as_ctrl != enabled => {
                c.command_as_ctrl = enabled;
                true
            }
            _ => false,
        }
    }

    pub(crate) fn command_as_ctrl(&self, handle: ClientHandle) -> bool {
        self.clients
            .borrow()
            .get(handle as usize)
            .map(|(c, _)| c.command_as_ctrl)
            .unwrap_or(false)
    }

    pub(crate) fn set_require_crossing_modifier(
        &self,
        handle: ClientHandle,
        required: bool,
    ) -> bool {
        match self.clients.borrow_mut().get_mut(handle as usize) {
            Some((config, _)) if config.require_crossing_modifier != required => {
                config.require_crossing_modifier = required;
                true
            }
            _ => false,
        }
    }

    pub(crate) fn set_crossing_modifier(
        &self,
        handle: ClientHandle,
        modifier: CrossingModifier,
    ) -> bool {
        match self.clients.borrow_mut().get_mut(handle as usize) {
            Some((config, _)) if config.crossing_modifier != modifier => {
                config.crossing_modifier = modifier;
                true
            }
            _ => false,
        }
    }

    pub(crate) fn required_crossing_modifier(
        &self,
        handle: ClientHandle,
    ) -> Option<CrossingModifier> {
        self.clients
            .borrow()
            .get(handle as usize)
            .and_then(|(config, _)| {
                config
                    .require_crossing_modifier
                    .then_some(config.crossing_modifier)
            })
    }

    pub(crate) fn get_mode(&self, handle: ClientHandle) -> ConnectionMode {
        self.clients
            .borrow()
            .get(handle as usize)
            .map(|(c, _)| c.mode)
            .unwrap_or_default()
    }

    /// Set the base connection policy *and* drop any explicit lock for
    /// the current network (picking Auto/Fastest releases a pin set on
    /// this LAN). Returns `true` if anything changed.
    pub(crate) fn set_mode(
        &self,
        handle: ClientHandle,
        mode: ConnectionMode,
        current_network: Option<&str>,
    ) -> bool {
        let mut clients = self.clients.borrow_mut();
        let Some((c, _)) = clients.get_mut(handle as usize) else {
            return false;
        };
        let mut changed = c.mode != mode;
        c.mode = mode;
        if let Some(net) = current_network {
            changed |= c.network_locks.remove(net).is_some();
        }
        changed
    }

    /// Pin `ip` for `current_network`. Returns `true` if the stored
    /// lock for this network changed.
    pub(crate) fn set_network_lock(
        &self,
        handle: ClientHandle,
        current_network: &str,
        ip: IpAddr,
    ) -> bool {
        match self.clients.borrow_mut().get_mut(handle as usize) {
            Some((c, _)) if c.network_locks.get(current_network) != Some(&ip) => {
                c.network_locks.insert(current_network.to_string(), ip);
                true
            }
            _ => false,
        }
    }

    /// Resolve the lock that applies on `current_network` into
    /// `ClientState::active_lock`. Returns `true` if it changed, so the
    /// caller re-broadcasts / re-dials only on real moves.
    pub(crate) fn recompute_active_lock(
        &self,
        handle: ClientHandle,
        current_network: Option<&str>,
    ) -> bool {
        match self.clients.borrow_mut().get_mut(handle as usize) {
            Some((c, s)) => {
                let lock = current_network
                    .and_then(|net| c.network_locks.get(net))
                    .copied();
                if s.active_lock != lock {
                    s.active_lock = lock;
                    true
                } else {
                    false
                }
            }
            None => false,
        }
    }

    /// The lock currently in force (already resolved against the active
    /// network by [`Self::recompute_active_lock`]).
    pub(crate) fn get_active_lock(&self, handle: ClientHandle) -> Option<IpAddr> {
        self.clients
            .borrow()
            .get(handle as usize)
            .and_then(|(_, s)| s.active_lock)
    }

    /// Lowest-latency *reachable* candidate, for `ConnectionMode::Fastest`.
    /// `None` when nothing has a usable measurement yet.
    pub(crate) fn lowest_latency_addr(&self, handle: ClientHandle) -> Option<IpAddr> {
        self.clients
            .borrow()
            .get(handle as usize)
            .and_then(|(_, s)| {
                s.latencies
                    .iter()
                    .filter_map(|(ip, rtt)| rtt.map(|us| (us, *ip)))
                    .min()
                    .map(|(_, ip)| ip)
            })
    }

    /// For `Fastest` mode: the candidate that is *substantially* faster
    /// than the currently-active address — at least 2× and 15 ms better
    /// — or `None` if the active path is already (near-)fastest or we
    /// lack measurements. The hysteresis margin keeps a marginally-
    /// faster path from triggering a switch.
    pub(crate) fn fastest_upgrade_candidate(&self, handle: ClientHandle) -> Option<IpAddr> {
        const MIN_ABSOLUTE_GAIN_US: u32 = 15_000;
        let clients = self.clients.borrow();
        let (_, s) = clients.get(handle as usize)?;
        let active = s.active_addr?.ip();
        let active_us = s.latencies.get(&active).copied().flatten()?;
        let (best_us, best_ip) = s
            .latencies
            .iter()
            .filter_map(|(ip, rtt)| rtt.map(|us| (us, *ip)))
            .min()?;
        let substantial = best_us.saturating_mul(2) < active_us
            && active_us.saturating_sub(best_us) >= MIN_ABSOLUTE_GAIN_US;
        (best_ip != active && substantial).then_some(best_ip)
    }

    /// Replace the mDNS-discovered address set for a client and refold
    /// the candidate set. Returns `true` if the discovered set changed.
    pub(crate) fn set_discovered_ips(&self, handle: ClientHandle, discovered: Vec<IpAddr>) -> bool {
        let changed = match self.clients.borrow_mut().get_mut(handle as usize) {
            Some((_, s)) if s.discovered_ips != discovered => {
                s.discovered_ips = discovered;
                true
            }
            _ => false,
        };
        if changed {
            self.update_ips(handle);
        }
        changed
    }

    /// Merge per-address interface kinds advertised by the peer. Only
    /// keeps entries for current candidate addresses. Returns `true`
    /// if the stored map changed.
    pub(crate) fn set_interfaces(
        &self,
        handle: ClientHandle,
        interfaces: HashMap<IpAddr, IfaceKind>,
    ) -> bool {
        match self.clients.borrow_mut().get_mut(handle as usize) {
            Some((_, s)) => {
                let filtered: HashMap<IpAddr, IfaceKind> = interfaces
                    .into_iter()
                    .filter(|(ip, _)| s.ips.contains(ip))
                    .collect();
                if s.interfaces != filtered {
                    s.interfaces = filtered;
                    true
                } else {
                    false
                }
            }
            None => false,
        }
    }

    /// Record the latest round-trip probe for one candidate address
    /// (`Some(micros)` reachable, `None` unreachable/timeout). Ignored
    /// if the address is no longer a candidate (it may have just been
    /// pruned by [`Self::update_ips`]). Returns `true` when the stored
    /// value changed, so the caller only re-broadcasts on real moves.
    pub(crate) fn set_latency(
        &self,
        handle: ClientHandle,
        ip: IpAddr,
        rtt_micros: Option<u32>,
    ) -> bool {
        match self.clients.borrow_mut().get_mut(handle as usize) {
            Some((_, s)) if s.ips.contains(&ip) => match s.latencies.get(&ip) {
                Some(prev) if *prev == rtt_micros => false,
                _ => {
                    s.latencies.insert(ip, rtt_micros);
                    true
                }
            },
            _ => false,
        }
    }

    /// Snapshot of `(handle, port, candidate ips)` for every
    /// registered client, for the background latency prober. The
    /// *active* address is excluded — its latency comes from the live
    /// connection's ping/pong RTT (accurate, and works through a
    /// firewall that drops the TCP probe), so probing it would only
    /// risk overwriting that with a TCP timeout. Clients left with no
    /// inactive candidates are dropped. Takes an owned copy so the
    /// prober never holds the borrow across its async probes.
    pub(crate) fn probe_targets(&self) -> Vec<(ClientHandle, u16, Vec<IpAddr>)> {
        self.clients
            .borrow()
            .iter()
            .filter_map(|(k, (c, s))| {
                let active = s.active_addr.map(|a| a.ip());
                let ips: Vec<IpAddr> = s
                    .ips
                    .iter()
                    .copied()
                    .filter(|ip| Some(*ip) != active)
                    .collect();
                (!ips.is_empty()).then_some((k as ClientHandle, c.port, ips))
            })
            .collect()
    }

    /// The client configured with `fingerprint` (compared in normalized
    /// form). `None` for an invalid fingerprint. Should several clients
    /// carry it, the lowest handle wins.
    pub fn client_by_fingerprint(&self, fingerprint: &str) -> Option<ClientHandle> {
        let wanted = normalize_fingerprint(fingerprint)?;
        self.clients
            .borrow()
            .iter()
            .find(|(_, (c, _))| configured_fingerprint(c).as_deref() == Some(wanted.as_str()))
            .map(|(k, _)| k as ClientHandle)
    }

    /// Find a client by identity: the fingerprint first; only when no
    /// client carries it, a client with the same host name that has no
    /// fingerprint of its own (a client pinned to another peer is never
    /// matched by name).
    pub fn find_client(
        &self,
        fingerprint: Option<&str>,
        hostname: Option<&str>,
    ) -> Option<ClientHandle> {
        if let Some(handle) = fingerprint.and_then(|fp| self.client_by_fingerprint(fp)) {
            return Some(handle);
        }
        let wanted = hostname.map(hostname_key).filter(|h| !h.is_empty())?;
        self.clients
            .borrow()
            .iter()
            .find(|(_, (c, _))| {
                c.fingerprint.is_none()
                    && c.hostname.as_deref().map(hostname_key).as_ref() == Some(&wanted)
            })
            .map(|(k, _)| k as ClientHandle)
    }

    /// Add a connection created by discovery (`Action::CreateClient`):
    /// [`ClientConfig::new_connection`] with `fingerprint`, `managed`,
    /// these addresses, port and side. `entered` is stored as
    /// [`ClientConfig::entered`]: `true` for a connection the user allowed
    /// on the host (no first-entry gate), `false` for the gated form that
    /// connections created before the allow step have. Not activated.
    /// `None` when the fingerprint is invalid or another client already
    /// carries it.
    pub fn add_managed_connection(
        &self,
        fingerprint: &str,
        hostname: Option<String>,
        addresses: Vec<IpAddr>,
        port: u16,
        pos: Position,
        entered: bool,
    ) -> Option<ClientHandle> {
        let fingerprint = normalize_fingerprint(fingerprint)?;
        if self.client_by_fingerprint(&fingerprint).is_some() {
            log::warn!("not adding a second client for fingerprint {fingerprint}");
            return None;
        }
        let handle = self.add_client();
        self.set_config(
            handle,
            ClientConfig {
                hostname,
                fix_ips: addresses,
                port,
                pos,
                fingerprint: Some(fingerprint),
                managed: true,
                entered,
                ..ClientConfig::new_connection()
            },
        );
        self.update_ips(handle);
        Some(handle)
    }

    /// Replace the addresses and port of a managed client
    /// (`Action::UpdateClientAddress`). Manual clients keep what the user
    /// entered: returns `false` for them, for unknown handles, and when
    /// nothing changed.
    pub fn set_managed_address(
        &self,
        handle: ClientHandle,
        addresses: Vec<IpAddr>,
        port: u16,
    ) -> bool {
        let (fix_ips, old_port) = match self.clients.borrow().get(handle as usize) {
            Some((c, _)) if c.managed => (c.fix_ips.clone(), c.port),
            _ => return false,
        };
        if fix_ips == addresses && old_port == port {
            return false;
        }
        self.set_fix_ips(handle, addresses);
        self.set_port(handle, port);
        true
    }

    /// Record `fingerprint` on a client that has none yet
    /// (`Action::ClaimClient`). Never replaces an existing fingerprint.
    /// Returns `true` when it was recorded.
    pub fn claim_client(&self, handle: ClientHandle, fingerprint: &str) -> bool {
        let Some(fingerprint) = normalize_fingerprint(fingerprint) else {
            return false;
        };
        if self
            .client_by_fingerprint(&fingerprint)
            .is_some_and(|other| other != handle)
        {
            log::warn!("fingerprint {fingerprint} already belongs to another client");
            return false;
        }
        match self.clients.borrow_mut().get_mut(handle as usize) {
            Some((c, _)) if c.fingerprint.is_none() => {
                c.fingerprint = Some(fingerprint);
                // Its cell lives in the arrangement from now on.
                self.cells.borrow_mut().remove(&handle);
                true
            }
            _ => false,
        }
    }

    /// Full snapshot of the outgoing clients for the group state logic
    /// (`Input::Clients`). `connected` means an outgoing session is
    /// established and the peer completed the protocol handshake.
    pub fn known_clients(&self) -> Vec<KnownClient> {
        let peer_fingerprints = self.peer_fingerprints.borrow();
        let cells = self.cells.borrow();
        self.clients
            .borrow()
            .iter()
            .map(|(k, (c, s))| {
                let handle = k as ClientHandle;
                let mut addresses: Vec<IpAddr> = s.ips.iter().copied().collect();
                if let Some(active) = s.active_addr.map(|a| a.ip()) {
                    if !addresses.contains(&active) {
                        addresses.push(active);
                    }
                }
                addresses.sort();
                KnownClient {
                    handle,
                    fingerprint: c.fingerprint.clone(),
                    peer_fingerprint: peer_fingerprints.get(&handle).cloned(),
                    managed: c.managed,
                    hostname: c.hostname.clone(),
                    addresses,
                    port: c.port,
                    side: c.pos,
                    active: s.active,
                    connected: s.active_addr.is_some() && s.peer_commit.is_some(),
                    cell: cells.get(&handle).copied(),
                }
            })
            .collect()
    }

    /// Active clients that may receive `content`: text of any length follows
    /// each client's `clipboard_send`, file offers and pulls follow its
    /// `file_send`. Managed clients the pointer has not entered yet are
    /// left out ([`ClientConfig::awaits_first_entry`]).
    pub fn send_targets_for(&self, content: &ClipboardPayload) -> Vec<ClientHandle> {
        self.sharing_candidates(content)
            .into_iter()
            .filter_map(|(handle, waiting)| (!waiting).then_some(handle))
            .collect()
    }

    /// Active clients whose gate for `content` is on but that are left
    /// out of [`Self::send_targets_for`] until the first entry.
    pub fn withheld_targets_for(&self, content: &ClipboardPayload) -> Vec<ClientHandle> {
        self.sharing_candidates(content)
            .into_iter()
            .filter_map(|(handle, waiting)| waiting.then_some(handle))
            .collect()
    }

    /// Active clients whose per-type send gate admits `content`, each with
    /// whether it still awaits its first entry.
    fn sharing_candidates(&self, content: &ClipboardPayload) -> Vec<(ClientHandle, bool)> {
        let allowed = |c: &ClientConfig| match content {
            ClipboardPayload::Text(_)
            | ClipboardPayload::TextOffer(_)
            | ClipboardPayload::ImageOffer(_) => c.clipboard_send,
            ClipboardPayload::FileOffer(_) | ClipboardPayload::FilePull { .. } => c.file_send,
        };
        self.clients
            .borrow()
            .iter()
            .filter(|(_, (c, s))| s.active && allowed(c))
            .map(|(k, (c, _))| (k as ClientHandle, c.awaits_first_entry()))
            .collect()
    }

    /// Whether clipboard and file sharing with `handle` still waits for
    /// the pointer to enter it once. `false` for manual clients and for
    /// unknown handles (which have nothing to share anyway).
    pub fn awaits_first_entry(&self, handle: ClientHandle) -> bool {
        self.clients
            .borrow()
            .get(handle as usize)
            .is_some_and(|(c, _)| c.awaits_first_entry())
    }

    /// The pointer entered `handle`: open sharing with it for good.
    /// Returns `true` only when this lifted the wait (the caller then
    /// saves the configuration and sends the current clipboard).
    pub fn mark_entered(&self, handle: ClientHandle) -> bool {
        match self.clients.borrow_mut().get_mut(handle as usize) {
            Some((c, _)) if c.awaits_first_entry() => {
                c.entered = true;
                true
            }
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::ConfigClient;
    use std::net::Ipv4Addr;

    fn ip(a: u8) -> IpAddr {
        IpAddr::V4(Ipv4Addr::new(192, 168, 1, a))
    }

    fn manager_with_ips(ips: &[IpAddr]) -> (ClientManager, ClientHandle) {
        let cm = ClientManager::default();
        let handle = cm.add_with_config(ConfigClient {
            ips: ips.iter().copied().collect(),
            hostname: None,
            port: 4252,
            pos: Default::default(),
            active: false,
            enter_hook: None,
            mode: ConnectionMode::Auto,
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
            cell: None,
        });
        (cm, handle)
    }

    const NET_A: &str = "gw:aa:bb:cc:dd:ee:01";
    const NET_B: &str = "gw:aa:bb:cc:dd:ee:02";

    #[test]
    fn network_lock_only_applies_on_its_own_network() {
        let (cm, h) = manager_with_ips(&[ip(10), ip(20)]);
        // lock .10 on network A
        assert!(cm.set_network_lock(h, NET_A, ip(10)));
        // on network A the lock resolves
        assert!(cm.recompute_active_lock(h, Some(NET_A)));
        assert_eq!(cm.get_active_lock(h), Some(ip(10)));
        // on a different network there's no lock -> falls back to Auto
        assert!(cm.recompute_active_lock(h, Some(NET_B)));
        assert_eq!(cm.get_active_lock(h), None);
        // back on A it resolves again
        assert!(cm.recompute_active_lock(h, Some(NET_A)));
        assert_eq!(cm.get_active_lock(h), Some(ip(10)));
    }

    #[test]
    fn setting_mode_clears_current_network_lock_only() {
        let (cm, h) = manager_with_ips(&[ip(10)]);
        cm.set_network_lock(h, NET_A, ip(10));
        cm.set_network_lock(h, NET_B, ip(10));
        // switching to Fastest on network A clears A's lock, keeps B's
        assert!(cm.set_mode(h, ConnectionMode::Fastest, Some(NET_A)));
        assert_eq!(cm.get_mode(h), ConnectionMode::Fastest);
        cm.recompute_active_lock(h, Some(NET_A));
        assert_eq!(cm.get_active_lock(h), None);
        cm.recompute_active_lock(h, Some(NET_B));
        assert_eq!(cm.get_active_lock(h), Some(ip(10)));
    }

    #[test]
    fn lowest_latency_addr_picks_min_reachable() {
        let (cm, h) = manager_with_ips(&[ip(10), ip(20), ip(30)]);
        cm.set_latency(h, ip(10), Some(5000));
        cm.set_latency(h, ip(20), Some(900));
        cm.set_latency(h, ip(30), None); // unreachable -> ignored
        assert_eq!(cm.lowest_latency_addr(h), Some(ip(20)));
    }

    #[test]
    fn discovered_ips_fold_into_candidates() {
        let (cm, h) = manager_with_ips(&[ip(10)]);
        assert!(cm.set_discovered_ips(h, vec![ip(20), ip(30)]));
        let (_, state) = cm.get_state(h).unwrap();
        assert!(state.ips.contains(&ip(10))); // fix ip kept
        assert!(state.ips.contains(&ip(20))); // discovered folded in
        assert!(state.ips.contains(&ip(30)));
    }

    #[test]
    fn set_latency_only_for_known_addresses() {
        let (cm, h) = manager_with_ips(&[ip(10), ip(20)]);
        // a candidate address stores and reports a change
        assert!(cm.set_latency(h, ip(10), Some(800)));
        // re-storing the same value is not a change
        assert!(!cm.set_latency(h, ip(10), Some(800)));
        // a different value is a change
        assert!(cm.set_latency(h, ip(10), Some(900)));
        // an address that isn't a candidate is ignored
        assert!(!cm.set_latency(h, ip(99), Some(100)));
        let (_, state) = cm.get_state(h).unwrap();
        assert_eq!(state.latencies.get(&ip(10)), Some(&Some(900)));
        assert_eq!(state.latencies.get(&ip(99)), None);
    }

    #[test]
    fn update_ips_prunes_stale_latencies() {
        let (cm, h) = manager_with_ips(&[ip(10), ip(20)]);
        cm.set_latency(h, ip(10), Some(800));
        cm.set_latency(h, ip(20), None);
        // drop .20 from the candidate set
        cm.set_fix_ips(h, vec![ip(10)]);
        let (_, state) = cm.get_state(h).unwrap();
        assert!(state.latencies.contains_key(&ip(10)));
        assert!(
            !state.latencies.contains_key(&ip(20)),
            "latency for a removed address must be pruned"
        );
    }

    #[test]
    fn probe_targets_skips_clients_without_candidates() {
        let (cm, with) = manager_with_ips(&[ip(10), ip(20)]);
        let empty = cm.add_client(); // no candidate ips
        let targets = cm.probe_targets();
        let with_entry = targets.iter().find(|(h, _, _)| *h == with).unwrap();
        assert_eq!(with_entry.1, 4252);
        assert_eq!(with_entry.2.len(), 2);
        assert!(
            !targets.iter().any(|(h, _, _)| *h == empty),
            "a client with no candidate ips must not be a probe target"
        );
    }

    fn add_client(
        cm: &ClientManager,
        clipboard_send: bool,
        file_send: bool,
        active: bool,
    ) -> ClientHandle {
        cm.add_with_config(ConfigClient {
            ips: HashSet::new(),
            hostname: None,
            port: 4252,
            pos: Default::default(),
            active,
            enter_hook: None,
            mode: ConnectionMode::Auto,
            network_locks: HashMap::new(),
            clipboard_send,
            clipboard_receive: false,
            file_send,
            file_receive: false,
            command_as_ctrl: false,
            require_crossing_modifier: false,
            crossing_modifier: CrossingModifier::default(),
            fingerprint: None,
            managed: false,
            entered: false,
            cell: None,
        })
    }

    fn sorted(mut handles: Vec<ClientHandle>) -> Vec<ClientHandle> {
        handles.sort();
        handles
    }

    #[test]
    fn send_targets_follow_the_gate_of_the_content_type() {
        let cm = ClientManager::default();
        let text_only = add_client(&cm, true, false, true);
        let files_only = add_client(&cm, false, true, true);
        let both = add_client(&cm, true, true, true);
        let _neither = add_client(&cm, false, false, true);
        let _inactive = add_client(&cm, true, true, false);

        let text = ClipboardPayload::Text("hello".into());
        assert_eq!(
            sorted(cm.send_targets_for(&text)),
            vec![text_only, both],
            "text goes only to clients with clipboard_send"
        );
        let long = ClipboardPayload::TextOffer(roamkey_proto::TextOffer {
            id: 1,
            bytes: 5000,
            sha256: [0; 32],
            age_ms: 0,
        });
        assert_eq!(sorted(cm.send_targets_for(&long)), vec![text_only, both]);
        let image = ClipboardPayload::ImageOffer(roamkey_proto::ImageOffer {
            id: 2,
            bytes: 4,
            width: 1,
            height: 1,
            sha256: [0; 32],
            age_ms: 0,
        });
        assert_eq!(sorted(cm.send_targets_for(&image)), vec![text_only, both]);
        assert!(cm.clipboard_send_enabled(text_only) && !cm.clipboard_send_enabled(files_only));
        let offer = ClipboardPayload::FileOffer(roamkey_proto::FileOffer {
            id: 1,
            total_bytes: 3,
            file_count: 1,
            names: vec!["a.txt".into()],
        });
        assert_eq!(
            sorted(cm.send_targets_for(&offer)),
            vec![files_only, both],
            "files go only to clients with file_send"
        );
        let pull = ClipboardPayload::FilePull {
            offer_id: 1,
            token: 2,
        };
        assert_eq!(sorted(cm.send_targets_for(&pull)), vec![files_only, both]);
    }

    #[test]
    fn new_connections_start_with_all_sharing_on() {
        let cm = ClientManager::default();
        let restored = add_client(&cm, false, false, true);
        let created = cm.add_new_connection();
        let (config, _) = cm.get_state(created).unwrap();
        assert_eq!(config, ClientConfig::new_connection());
        // Restored entries keep their own values.
        let (config, _) = cm.get_state(restored).unwrap();
        assert!(!config.clipboard_send && !config.file_send);
    }

    #[test]
    fn file_gates_are_independent_of_clipboard_gates() {
        let cm = ClientManager::default();
        let h = add_client(&cm, true, true, true);
        let (config, _) = cm.get_state(h).unwrap();
        assert!(config.file_send && !config.file_receive);

        // Turning files off leaves the clipboard gate alone, and back.
        assert!(cm.set_file_send(h, false));
        assert!(!cm.set_file_send(h, false), "no change reported twice");
        assert!(!cm.file_send_enabled(h));
        assert!(cm.get_state(h).unwrap().0.clipboard_send);
        assert!(cm.set_clipboard_send(h, false));
        assert!(cm.set_file_send(h, true));
        assert!(cm.file_send_enabled(h));
        assert!(!cm.get_state(h).unwrap().0.clipboard_send);

        assert!(cm.set_file_receive(h, true));
        assert!(!cm.set_file_receive(h, true));
        assert!(cm.file_receive_enabled(h));
        assert!(!cm.clipboard_receive_enabled(h));
        assert!(cm.set_file_receive(h, false));
        assert!(!cm.file_receive_enabled(h));

        // Unknown handles are never enabled and never "change".
        assert!(!cm.file_send_enabled(999));
        assert!(!cm.file_receive_enabled(999));
        assert!(!cm.set_file_send(999, true));
    }

    #[test]
    fn file_transfer_support_is_tracked_per_client() {
        let cm = ClientManager::default();
        let h = add_client(&cm, false, false, true);
        assert_eq!(cm.get_state(h).unwrap().1.file_transfer_supported, None);
        assert!(cm.set_file_transfer_supported(h, Some(false)));
        assert!(!cm.set_file_transfer_supported(h, Some(false)));
        assert_eq!(
            cm.get_state(h).unwrap().1.file_transfer_supported,
            Some(false)
        );
        assert!(cm.set_file_transfer_supported(h, None));
        assert!(!cm.set_file_transfer_supported(999, Some(true)));
    }

    #[test]
    fn command_as_ctrl_setter_reports_only_changes() {
        let (cm, h) = manager_with_ips(&[]);
        assert!(!cm.command_as_ctrl(h));
        assert!(cm.set_command_as_ctrl(h, true));
        assert!(cm.command_as_ctrl(h));
        assert!(!cm.set_command_as_ctrl(h, true));
        assert!(cm.set_command_as_ctrl(h, false));
        assert!(!cm.command_as_ctrl(h));
    }

    #[test]
    fn crossing_modifier_gate_is_per_client_and_default_off() {
        let (cm, h) = manager_with_ips(&[]);
        assert_eq!(cm.required_crossing_modifier(h), None);

        assert!(cm.set_crossing_modifier(h, CrossingModifier::Alt));
        assert_eq!(cm.required_crossing_modifier(h), None);
        assert!(cm.set_require_crossing_modifier(h, true));
        assert_eq!(
            cm.required_crossing_modifier(h),
            Some(CrossingModifier::Alt)
        );
        assert!(!cm.set_require_crossing_modifier(h, true));
        assert!(cm.set_require_crossing_modifier(h, false));
        assert_eq!(cm.required_crossing_modifier(h), None);
    }

    const FP_A: &str = "0a:1b:2c:3d:4e:5f:60:71:82:93:a4:b5:c6:d7:e8:f9:0a:1b:2c:3d:4e:5f:60:71:82:93:a4:b5:c6:d7:e8:f9";
    const FP_B: &str = "f0:e1:d2:c3:b4:a5:96:87:78:69:5a:4b:3c:2d:1e:0f:f0:e1:d2:c3:b4:a5:96:87:78:69:5a:4b:3c:2d:1e:0f";

    fn sample_ip(a: u8) -> IpAddr {
        IpAddr::V4(Ipv4Addr::new(192, 0, 2, a))
    }

    fn manual_client(
        cm: &ClientManager,
        hostname: &str,
        fingerprint: Option<&str>,
    ) -> ClientHandle {
        let handle = add_client(cm, false, false, true);
        let (mut config, _) = cm.get_state(handle).unwrap();
        config.hostname = Some(hostname.into());
        config.fingerprint = fingerprint.map(Into::into);
        cm.set_config(handle, config);
        handle
    }

    #[test]
    fn fingerprint_and_managed_come_from_the_config_file() {
        let cm = ClientManager::default();
        let legacy = manual_client(&cm, "sample-peer", None);
        let (config, _) = cm.get_state(legacy).unwrap();
        assert_eq!(config.fingerprint, None);
        assert!(!config.managed);

        let toml =
            format!("hostname = \"sample-peer\"\nfingerprint = \"{FP_A}\"\nmanaged = true\n");
        let client = crate::config::tests_support::client_from_toml(&toml);
        let h = cm.add_with_config(client);
        let (config, _) = cm.get_state(h).unwrap();
        assert_eq!(config.fingerprint.as_deref(), Some(FP_A));
        assert!(config.managed);
    }

    #[test]
    fn lookup_by_fingerprint_is_normalized_and_beats_the_hostname() {
        let cm = ClientManager::default();
        let by_name = manual_client(&cm, "sample-peer.local", None);
        let pinned = manual_client(&cm, "sample-other", Some(FP_A));
        assert_eq!(cm.client_by_fingerprint(&FP_A.to_uppercase()), Some(pinned));
        assert_eq!(cm.client_by_fingerprint(FP_B), None);
        assert_eq!(cm.client_by_fingerprint("not-a-fingerprint"), None);
        // Fingerprint first, even when the host name points elsewhere.
        assert_eq!(
            cm.find_client(Some(FP_A), Some("sample-peer")),
            Some(pinned)
        );
        // Unknown fingerprint: fall back to the host name.
        assert_eq!(
            cm.find_client(Some(FP_B), Some("SAMPLE-PEER.local.")),
            Some(by_name)
        );
        assert_eq!(cm.find_client(None, Some("sample-peer")), Some(by_name));
        // A pinned client is never found by name alone.
        assert_eq!(cm.find_client(None, Some("sample-other")), None);
        assert_eq!(cm.find_client(None, None), None);
    }

    #[test]
    fn invalid_configured_fingerprint_matches_nothing() {
        let cm = ClientManager::default();
        let h = manual_client(&cm, "sample-peer", Some("zz:zz"));
        assert_eq!(cm.client_by_fingerprint("zz:zz"), None);
        assert_eq!(cm.find_client(None, Some("sample-peer")), None);
        assert!(!cm.claim_client(h, FP_A), "an existing value is kept");
    }

    #[test]
    fn managed_connection_is_created_with_its_identity_and_all_sharing_on() {
        let cm = ClientManager::default();
        let h = cm
            .add_managed_connection(
                &FP_A.to_uppercase(),
                Some("sample-peer".into()),
                vec![sample_ip(10)],
                4335,
                Position::Right,
                false,
            )
            .expect("created");
        let (config, state) = cm.get_state(h).unwrap();
        assert_eq!(config.fingerprint.as_deref(), Some(FP_A));
        assert!(config.managed);
        assert_eq!(config.port, 4335);
        assert_eq!(config.pos, Position::Right);
        assert!(config.clipboard_send && config.clipboard_receive);
        assert!(config.file_send && config.file_receive);
        assert!(!state.active, "activation is left to the caller");
        assert!(state.ips.contains(&sample_ip(10)));
        // One client per fingerprint; invalid ones are refused.
        assert_eq!(
            cm.add_managed_connection(FP_A, None, vec![], 4252, Position::Left, false),
            None
        );
        assert_eq!(
            cm.add_managed_connection("bad", None, vec![], 4252, Position::Left, false),
            None
        );
    }

    #[test]
    fn only_managed_clients_follow_the_advertised_address() {
        let cm = ClientManager::default();
        let managed = cm
            .add_managed_connection(
                FP_A,
                None,
                vec![sample_ip(10)],
                4335,
                Position::Right,
                false,
            )
            .unwrap();
        assert!(cm.set_managed_address(managed, vec![sample_ip(11)], 4336));
        assert!(!cm.set_managed_address(managed, vec![sample_ip(11)], 4336));
        let (config, state) = cm.get_state(managed).unwrap();
        assert_eq!(config.fix_ips, vec![sample_ip(11)]);
        assert_eq!(config.port, 4336);
        assert!(!state.ips.contains(&sample_ip(10)));
        assert_eq!(config.pos, Position::Right, "the side does not move");

        let manual = manual_client(&cm, "sample-peer", None);
        assert!(!cm.set_managed_address(manual, vec![sample_ip(12)], 4336));
        assert_eq!(cm.get_state(manual).unwrap().0.port, 4252);
        assert!(!cm.set_managed_address(999, vec![], 4252));
    }

    #[test]
    fn claiming_records_a_fingerprint_once() {
        let cm = ClientManager::default();
        let legacy = manual_client(&cm, "sample-peer", None);
        let other = manual_client(&cm, "sample-other", None);
        assert!(!cm.claim_client(legacy, "bad"));
        assert!(cm.claim_client(legacy, &FP_A.to_uppercase()));
        assert_eq!(
            cm.get_state(legacy).unwrap().0.fingerprint.as_deref(),
            Some(FP_A)
        );
        assert!(!cm.claim_client(legacy, FP_B), "never replaced");
        assert!(!cm.claim_client(other, FP_A), "fingerprints stay unique");
        assert!(!cm.claim_client(999, FP_B));
        // Nothing else about the claimed client changes.
        let (config, _) = cm.get_state(legacy).unwrap();
        assert!(!config.managed);
        assert_eq!(config.hostname.as_deref(), Some("sample-peer"));
    }

    #[test]
    fn known_clients_snapshot() {
        let cm = ClientManager::default();
        let legacy = manual_client(&cm, "sample-peer", None);
        let managed = cm
            .add_managed_connection(FP_A, None, vec![sample_ip(10)], 4335, Position::Left, false)
            .unwrap();
        cm.set_peer_fingerprint(legacy, Some(FP_B.into()));
        let addr = SocketAddr::new(sample_ip(20), 4252);
        cm.set_active_addr(legacy, Some(addr));
        cm.set_peer_commit(legacy, Some(*b"abcdefgh"));

        let known = cm.known_clients();
        assert_eq!(known.len(), 2);
        let l = known.iter().find(|k| k.handle == legacy).unwrap();
        assert_eq!(l.fingerprint, None);
        assert_eq!(l.peer_fingerprint.as_deref(), Some(FP_B));
        assert!(!l.managed && l.active && l.connected);
        assert_eq!(l.hostname.as_deref(), Some("sample-peer"));
        assert_eq!(
            l.addresses,
            vec![sample_ip(20)],
            "the active address counts"
        );
        assert_eq!(l.port, 4252);

        let m = known.iter().find(|k| k.handle == managed).unwrap();
        assert_eq!(m.fingerprint.as_deref(), Some(FP_A));
        assert_eq!(m.peer_fingerprint, None);
        assert!(m.managed && !m.active && !m.connected);
        assert_eq!(m.addresses, vec![sample_ip(10)]);
        assert_eq!((m.port, m.side), (4335, Position::Left));

        // A DTLS session whose handshake has not completed is not connected.
        cm.set_peer_commit(legacy, None);
        let l = cm
            .known_clients()
            .into_iter()
            .find(|k| k.handle == legacy)
            .unwrap();
        assert!(!l.connected);
    }

    /// An active managed client, as discovery creates it.
    fn active_managed(cm: &ClientManager, fingerprint: &str) -> ClientHandle {
        let h = cm
            .add_managed_connection(
                fingerprint,
                None,
                vec![sample_ip(10)],
                4335,
                Position::Right,
                false,
            )
            .unwrap();
        assert!(cm.activate_client(h));
        h
    }

    #[test]
    fn managed_client_gets_no_data_before_its_first_entry() {
        let cm = ClientManager::default();
        let manual = add_client(&cm, true, true, true);
        let managed = active_managed(&cm, FP_A);
        assert!(cm.awaits_first_entry(managed));
        assert!(!cm.awaits_first_entry(manual));

        let text = ClipboardPayload::Text("hello".into());
        let offer = ClipboardPayload::FileOffer(roamkey_proto::FileOffer {
            id: 1,
            total_bytes: 3,
            file_count: 1,
            names: vec!["a.txt".into()],
        });
        for content in [&text, &offer] {
            assert_eq!(cm.send_targets_for(content), vec![manual]);
            assert_eq!(cm.withheld_targets_for(content), vec![managed]);
        }

        // First entry: lifted once, then it is an ordinary target.
        assert!(cm.mark_entered(managed));
        assert!(!cm.mark_entered(managed), "lifted only once");
        assert!(!cm.awaits_first_entry(managed));
        assert!(cm.get_state(managed).unwrap().0.entered);
        for content in [&text, &offer] {
            assert_eq!(sorted(cm.send_targets_for(content)), vec![manual, managed]);
            assert!(cm.withheld_targets_for(content).is_empty());
        }
        // The per-type switches still apply after the entry.
        assert!(cm.set_clipboard_send(managed, false));
        assert_eq!(cm.send_targets_for(&text), vec![manual]);
    }

    #[test]
    fn allowed_managed_connection_shares_data_from_the_start() {
        let cm = ClientManager::default();
        let manual = add_client(&cm, true, true, true);
        let allowed = cm
            .add_managed_connection(
                FP_A,
                Some("sample-peer".into()),
                vec![sample_ip(10)],
                4335,
                Position::Right,
                true,
            )
            .expect("created");
        assert!(cm.activate_client(allowed));
        let (config, _) = cm.get_state(allowed).unwrap();
        assert!(config.managed && config.entered);
        assert!(!cm.awaits_first_entry(allowed));
        assert!(!cm.mark_entered(allowed), "no gate to lift");

        let text = ClipboardPayload::Text("hello".into());
        let offer = ClipboardPayload::FileOffer(roamkey_proto::FileOffer {
            id: 1,
            total_bytes: 3,
            file_count: 1,
            names: vec!["a.txt".into()],
        });
        for content in [&text, &offer] {
            assert_eq!(sorted(cm.send_targets_for(content)), vec![manual, allowed]);
            assert!(cm.withheld_targets_for(content).is_empty());
        }
    }

    #[test]
    fn manual_and_claimed_clients_are_never_gated() {
        let cm = ClientManager::default();
        let legacy = manual_client(&cm, "sample-peer", None);
        assert!(cm.claim_client(legacy, FP_A));
        assert!(!cm.awaits_first_entry(legacy));
        assert!(!cm.mark_entered(legacy), "nothing to lift");
        assert!(
            !cm.get_state(legacy).unwrap().0.entered,
            "manual clients keep the flag unset (not written to the file)"
        );
        assert!(!cm.awaits_first_entry(999));
        assert!(!cm.mark_entered(999));
    }

    #[test]
    fn entered_flag_comes_from_the_config_file() {
        let cm = ClientManager::default();
        let toml =
            format!("hostname = \"sample-peer\"\nfingerprint = \"{FP_A}\"\nmanaged = true\n");
        let waiting = cm.add_with_config(crate::config::tests_support::client_from_toml(&toml));
        assert!(cm.awaits_first_entry(waiting));
        let toml = format!(
            "hostname = \"sample-other\"\nfingerprint = \"{FP_B}\"\nmanaged = true\nentered = true\n"
        );
        let entered = cm.add_with_config(crate::config::tests_support::client_from_toml(&toml));
        assert!(!cm.awaits_first_entry(entered));
    }

    #[test]
    fn enabled_clients_need_no_barrier_to_be_targets() {
        let cm = ClientManager::default();
        let adjacent = active_managed(&cm, FP_A);
        assert!(cm.mark_entered(adjacent));
        cm.set_barrier(adjacent, Some(Position::Right));
        let far = cm
            .add_managed_connection(FP_B, None, vec![], 4335, Position::Right, true)
            .unwrap();
        assert!(cm.activate_client(far));
        let fp_c = vec!["cc"; 32].join(":");
        let never_entered = active_managed(&cm, &fp_c);

        // Looked up by barrier, not by the saved side they all share.
        assert_eq!(cm.client_at(Position::Right), Some(adjacent));
        assert_eq!(cm.client_at(Position::Left), None);
        let text = ClipboardPayload::Text("hello".into());
        assert_eq!(sorted(cm.send_targets_for(&text)), vec![adjacent, far]);
        assert_eq!(cm.withheld_targets_for(&text), vec![never_entered]);
        assert!(cm.deactivate_client(far));
        assert_eq!(cm.send_targets_for(&text), vec![adjacent]);
        cm.set_barrier(adjacent, None);
        assert_eq!(cm.client_at(Position::Right), None);
        assert_eq!(cm.send_targets_for(&text), vec![adjacent]);
        cm.set_barrier(adjacent, Some(Position::Top));
        cm.remove_client(adjacent);
        assert!(cm.barriers().is_empty());
    }

    #[test]
    fn only_clients_without_a_fingerprint_keep_their_own_cell() {
        let cm = ClientManager::default();
        let toml = "hostname = \"sample-peer\"\ncell = [2, 0]\n";
        let h = cm.add_with_config(crate::config::tests_support::client_from_toml(toml));
        assert_eq!(cm.cell(h), Some(Cell::new(2, 0)));
        assert_eq!(cm.known_clients()[0].cell, Some(Cell::new(2, 0)));
        assert!(cm.set_cell(h, Some(Cell::new(0, 1))));
        assert!(!cm.set_cell(h, Some(Cell::new(0, 1))));
        // Claimed: its cell is part of the arrangement now.
        assert!(cm.claim_client(h, FP_A));
        assert_eq!(cm.cell(h), None);
        assert!(!cm.set_cell(h, Some(Cell::new(0, 1))));
        assert_eq!(cm.known_clients()[0].cell, None);
    }
}
