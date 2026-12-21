//! The main window of feature 002: one window that shows the home
//! (standby) screen, the host screen or the member screen depending on
//! this computer's role.
//!
//! The window only displays what the daemon reports (events V01–V07) and
//! turns user actions into requests (Q01–Q06, Q08, Q14, Q15) handed to the closure
//! set with [`MainWindow::connect_request`]. It never talks to the daemon
//! itself.

mod imp;

use std::{
    cell::Cell,
    collections::HashMap,
    net::IpAddr,
    rc::Rc,
    time::{Duration, Instant},
};

use adw::prelude::*;
use adw::subclass::prelude::*;
use gtk::{gdk, glib};
use roamkey_ipc::{
    DeviceStatus, DeviceTile as TileData, FrontendEvent, FrontendRequest, HostInfo, JoinPrompt,
    LocalIdentity, OwnerInfo, OwnerStatus, Position, Role,
};

use crate::device_tile::{
    self, DeviceTile, GRID_TILE_SIZE, MENU_SIDES, STATUS_CSS_CLASSES, TileInfo, TileVariant,
    color_seed,
};
use crate::i18n::tr;

/// Which screen the window shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Home,
    Host,
    Member,
}

impl Page {
    pub fn for_role(role: Role) -> Self {
        match role {
            Role::Standby => Page::Home,
            Role::Host => Page::Host,
            Role::Member => Page::Member,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Page::Home => "home",
            Page::Host => "host",
            Page::Member => "member",
        }
    }

    /// Window size and whether the user may resize it (research R11).
    pub fn geometry(self) -> (i32, i32, bool) {
        match self {
            Page::Home | Page::Member => (400, 500, false),
            Page::Host => (900, 580, true),
        }
    }
}

/// Last segment of an address, with its separator: `.23` for IPv4,
/// `:1a2b` for IPv6.
pub fn address_suffix(address: IpAddr) -> String {
    match address {
        IpAddr::V4(v4) => format!(".{}", v4.octets()[3]),
        IpAddr::V6(v6) => format!(":{:x}", v6.segments()[7]),
    }
}

/// Display names for computers shown together. A name that occurs more
/// than once gets the last segment of its address appended (key
/// `host-name-disambiguated`); names without an address stay as they are.
pub fn disambiguate(entries: &[(&str, Option<IpAddr>)]) -> Vec<String> {
    let mut counts: HashMap<&str, usize> = HashMap::new();
    for (name, _) in entries {
        *counts.entry(*name).or_default() += 1;
    }
    entries
        .iter()
        .map(|(name, address)| match address {
            Some(addr) if counts[name] > 1 => tr!(
                "host-name-disambiguated",
                name = name.to_string(),
                suffix = address_suffix(*addr)
            ),
            _ => (*name).to_owned(),
        })
        .collect()
}

/// Where each computer of the host's list goes on the canvas.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Arrangement {
    /// One computer per side: (side, index into the list).
    pub sides: Vec<(Position, usize)>,
    /// Shown below the grid, in list order: computers without a side and
    /// any second claimant of a side that is already taken.
    pub below: Vec<usize>,
}

impl Arrangement {
    pub fn occupied(&self) -> Vec<Position> {
        self.sides.iter().map(|(side, _)| *side).collect()
    }
}

/// Computers waiting for the user's Allow/Ignore decision; they live in
/// their own section, never in the grid or the "waiting to be arranged"
/// row.
pub fn awaiting_approval(tiles: &[TileData]) -> Vec<usize> {
    tiles
        .iter()
        .enumerate()
        .filter(|(_, t)| t.status == DeviceStatus::WaitingApproval)
        .map(|(idx, _)| idx)
        .collect()
}

/// `Arrangement` indices refer to `tiles`; computers waiting for approval
/// are skipped.
pub fn arrange(tiles: &[TileData]) -> Arrangement {
    let mut result = Arrangement::default();
    for (idx, tile) in tiles.iter().enumerate() {
        if tile.status == DeviceStatus::WaitingApproval {
            continue;
        }
        match tile.side {
            Some(side) if !result.sides.iter().any(|(s, _)| *s == side) => {
                result.sides.push((side, idx));
            }
            _ => result.below.push(idx),
        }
    }
    result
}

/// Sides offered by "Move to …" for a computer on `side`. A placed
/// computer may go anywhere else (an occupied side swaps the two); one
/// without a side may only take a free side (research T11).
pub fn movable_sides(side: Option<Position>, occupied: &[Position]) -> Vec<Position> {
    MENU_SIDES
        .into_iter()
        .filter(|target| match side {
            Some(current) => *target != current,
            None => !occupied.contains(target),
        })
        .collect()
}

pub fn connected_count(tiles: &[TileData]) -> usize {
    tiles
        .iter()
        .filter(|t| t.status == DeviceStatus::Connected)
        .count()
}

/// Line under the host's grid.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiscoveryMessage {
    /// No round has run yet (e.g. the window opened on an existing host).
    Nothing,
    Searching,
    Found(u32),
    /// `Found(n)`, all of them waiting for the user to allow them.
    FoundAwaiting(u32),
    /// `n` new computers, `m` of them waiting for the user to allow them.
    FoundSomeAwaiting(u32, u32),
    /// A round found nothing new, but there are computers already.
    NoneNew,
    /// A round found nothing and the list is empty: show the three tips.
    Troubleshoot,
}

pub fn discovery_message(
    discovering: bool,
    last_round: Option<u32>,
    awaiting: u32,
    list_empty: bool,
) -> DiscoveryMessage {
    match (discovering, last_round) {
        (true, _) => DiscoveryMessage::Searching,
        (false, None) => DiscoveryMessage::Nothing,
        (false, Some(n)) if n > 0 && awaiting >= n => DiscoveryMessage::FoundAwaiting(n),
        (false, Some(n)) if n > 0 && awaiting > 0 => {
            DiscoveryMessage::FoundSomeAwaiting(n, awaiting)
        }
        (false, Some(n)) if n > 0 => DiscoveryMessage::Found(n),
        (false, Some(_)) if list_empty => DiscoveryMessage::Troubleshoot,
        (false, Some(_)) => DiscoveryMessage::NoneNew,
    }
}

/// A "nothing new" result contradicts a section that lists computers
/// waiting to be allowed, so it is dropped while that section has rows.
/// Results that name a count ("Found N …") and the other states stay.
pub fn visible_discovery_message(
    message: DiscoveryMessage,
    awaiting_rows: usize,
) -> DiscoveryMessage {
    match message {
        DiscoveryMessage::NoneNew | DiscoveryMessage::Troubleshoot if awaiting_rows > 0 => {
            DiscoveryMessage::Nothing
        }
        // The results naming waiting computers go stale once none is left.
        DiscoveryMessage::FoundAwaiting(n) | DiscoveryMessage::FoundSomeAwaiting(n, _)
            if awaiting_rows == 0 =>
        {
            DiscoveryMessage::Found(n)
        }
        other => other,
    }
}

/// How long a clicked Allow/Ignore row stays grey before it can be clicked
/// again, in case the daemon dropped the request and sent no new list.
pub const APPROVAL_GREY_TIME: Duration = Duration::from_secs(5);

/// Whether a waiting row's buttons are clickable: always, unless they were
/// clicked less than [`APPROVAL_GREY_TIME`] ago.
pub fn approval_clickable(clicked_at: Option<Instant>, now: Instant) -> bool {
    match clicked_at {
        Some(at) => now.saturating_duration_since(at) >= APPROVAL_GREY_TIME,
        None => true,
    }
}

/// Status dot class and title key of the member screen.
pub fn member_status(owner: Option<&OwnerInfo>) -> (&'static str, &'static str) {
    match owner.map(|o| o.status) {
        // Legacy member without a recorded owner: it only becomes a member
        // because a host is authorised, so describe it as connected.
        None | Some(OwnerStatus::Connected) => ("status-ok", "controlled-status"),
        Some(OwnerStatus::Online) => ("status-busy", "controlled-connecting"),
        Some(OwnerStatus::Offline) => ("status-off", "controlled-host-offline"),
    }
}

/// Text key of the line under the member screen's title, with the host
/// name it needs; `None` hides the line.
pub fn member_hint_key(owner: Option<&OwnerInfo>) -> Option<&'static str> {
    match owner.map(|o| o.status) {
        None | Some(OwnerStatus::Connected) => Some("controlled-hint"),
        Some(OwnerStatus::Online) => Some("controlled-approve-hint"),
        Some(OwnerStatus::Offline) => None,
    }
}

/// Short stand-in when a prompt names a host that is not in the list.
fn short_fingerprint(fingerprint: &str) -> String {
    fingerprint.chars().take(11).collect()
}

fn ensure_style() {
    thread_local! {
        static LOADED: Cell<bool> = const { Cell::new(false) };
    }
    if LOADED.with(|l| l.replace(true)) {
        return;
    }
    let Some(display) = gdk::Display::default() else {
        return;
    };
    let provider = gtk::CssProvider::new();
    provider.load_from_resource("/com/roamkey/RoamKey/style.css");
    gtk::style_context_add_provider_for_display(
        &display,
        &provider,
        gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );
}

glib::wrapper! {
    pub struct MainWindow(ObjectSubclass<imp::MainWindow>)
        @extends adw::ApplicationWindow, gtk::ApplicationWindow, gtk::Window, gtk::Widget,
        @implements gtk::gio::ActionGroup, gtk::gio::ActionMap, gtk::Accessible, gtk::Buildable,
                    gtk::ConstraintTarget, gtk::Native, gtk::Root, gtk::ShortcutManager;
}

impl Default for MainWindow {
    fn default() -> Self {
        glib::Object::new()
    }
}

impl MainWindow {
    /// A window owned by `app`, showing the home screen until the first
    /// events arrive.
    pub fn new(app: &adw::Application) -> Self {
        glib::Object::builder().property("application", app).build()
    }

    fn setup(&self) {
        ensure_style();
        let imp = self.imp();

        imp.window_title.set_title(&tr!("app-title"));
        self.set_title(Some(&tr!("app-title")));
        imp.settings_button
            .set_tooltip_text(Some(&tr!("settings-open")));
        imp.make_host_button.set_label(&tr!("home-make-host"));
        imp.home_hint.set_text(&tr!("home-hint"));
        imp.home_status.set_text(&tr!("home-status-waiting"));
        imp.discover_button.set_label(&tr!("home-discover-button"));
        imp.exit_host_button.set_label(&tr!("host-stop"));
        imp.troubleshoot_title
            .set_text(&tr!("home-troubleshoot-title"));
        imp.troubleshoot_tip1
            .set_text(&format!("•  {}", tr!("home-troubleshoot-1")));
        imp.troubleshoot_tip2
            .set_text(&format!("•  {}", tr!("home-troubleshoot-2")));
        imp.troubleshoot_tip3.set_label(&tr!("home-troubleshoot-3"));
        imp.approval_title.set_text(&tr!("host-approval-title"));
        imp.approval_explain.set_text(&tr!("host-approval-explain"));
        imp.waiting_title.set_text(&tr!("host-waiting-arrange"));
        imp.waiting_reason.set_text(&tr!("host-waiting-reason"));
        imp.member_hint.set_text(&tr!("controlled-hint"));
        imp.disconnect_button
            .set_label(&tr!("controlled-disconnect"));

        imp.home_tile.set_variant(TileVariant::Hero);
        imp.member_tile.set_variant(TileVariant::Hero);
        imp.radar.set_anchor(&*imp.host_tile);
        imp.canvas.set_measure_overlay(&*imp.canvas_content, true);
        // Empty sides keep their cell so the host stays in the middle.
        for slot in self.slots() {
            slot.set_size_request(GRID_TILE_SIZE.0, GRID_TILE_SIZE.1);
        }

        imp.settings_button.connect_clicked(glib::clone!(
            #[weak(rename_to = window)]
            self,
            move |_| window.emit_by_name::<()>("open-settings", &[])
        ));
        imp.troubleshoot_tip3.connect_clicked(glib::clone!(
            #[weak(rename_to = window)]
            self,
            move |_| window.emit_by_name::<()>("open-settings", &[])
        ));
        for (button, request) in [
            (&imp.make_host_button, FrontendRequest::BecomeHost),
            (&imp.exit_host_button, FrontendRequest::ExitHost),
            (&imp.discover_button, FrontendRequest::Discover),
            (&imp.disconnect_button, FrontendRequest::DisconnectFromHost),
        ] {
            button.connect_clicked(glib::clone!(
                #[weak(rename_to = window)]
                self,
                move |_| window.send(request.clone())
            ));
        }

        self.refresh_all();
    }

    fn slots(&self) -> [&gtk::Box; 4] {
        let imp = self.imp();
        [
            &imp.slot_top,
            &imp.slot_left,
            &imp.slot_right,
            &imp.slot_bottom,
        ]
    }

    fn slot(&self, side: Position) -> gtk::Box {
        let imp = self.imp();
        match side {
            Position::Top => imp.slot_top.get(),
            Position::Left => imp.slot_left.get(),
            Position::Right => imp.slot_right.get(),
            Position::Bottom => imp.slot_bottom.get(),
        }
    }

    // ---- Outgoing: requests and signals ----

    /// Install the receiver of every request the window wants sent to the
    /// daemon: `BecomeHost`, `ExitHost`, `Discover`, `JoinHost`,
    /// `DeclineHost`, `DisconnectFromHost`, `MoveDevice`, `AllowDevice` and
    /// `IgnoreDevice`. Replaces any
    /// previous receiver.
    pub fn connect_request<F: Fn(&Self, FrontendRequest) + 'static>(&self, f: F) {
        self.imp().request_handler.replace(Some(Rc::new(f)));
    }

    fn send(&self, request: FrontendRequest) {
        let handler = self.imp().request_handler.borrow().clone();
        match handler {
            Some(handler) => handler(self, request),
            None => log::debug!("main window: no request handler for {request:?}"),
        }
    }

    /// The settings (gear) button, or the "add by IP address" tip, was
    /// clicked.
    pub fn connect_open_settings<F: Fn(&Self) + 'static>(&self, f: F) -> glib::SignalHandlerId {
        self.connect_closure(
            "open-settings",
            false,
            glib::closure_local!(move |window: &Self| f(window)),
        )
    }

    /// "Details…" was chosen on the tile of the computer with this
    /// connection handle: open the settings with that computer expanded.
    pub fn connect_open_device_settings<F: Fn(&Self, u64) + 'static>(
        &self,
        f: F,
    ) -> glib::SignalHandlerId {
        self.connect_closure(
            "open-device-settings",
            false,
            glib::closure_local!(move |window: &Self, handle: u64| f(window, handle)),
        )
    }

    /// Show a toast (Pango markup) on this window. Used for notices from
    /// the daemon while the settings window is not what the user is
    /// looking at.
    pub(crate) fn add_toast(&self, toast: adw::Toast) {
        self.imp().toast_overlay.add_toast(toast);
    }

    // ---- Incoming: daemon events ----

    /// Apply one of the events V01–V07. Returns `false` (and does
    /// nothing) for any other event.
    pub fn handle_event(&self, event: &FrontendEvent) -> bool {
        match event {
            FrontendEvent::LocalIdentity(identity) => self.set_local_identity(identity.clone()),
            FrontendEvent::Role { role, owner } => self.set_role(*role, owner.clone()),
            FrontendEvent::NearbyHosts { hosts, prompt } => {
                self.set_nearby_hosts(hosts.clone(), prompt.clone())
            }
            FrontendEvent::Devices(devices) => self.set_devices(devices.clone()),
            FrontendEvent::DiscoveryStarted => self.discovery_started(),
            FrontendEvent::DiscoveryFinished {
                new_devices,
                awaiting_approval,
            } => self.discovery_finished(*new_devices, *awaiting_approval),
            FrontendEvent::RequireJoinConfirm(on) => self.set_require_join_confirm(*on),
            _ => return false,
        }
        true
    }

    /// V01: this computer's name and LAN address.
    pub fn set_local_identity(&self, identity: LocalIdentity) {
        self.imp().identity.replace(Some(identity));
        self.refresh_local();
        self.refresh_devices();
    }

    /// V02: role and, on a member, the host it belongs to. Switches the
    /// screen and the window size.
    pub fn set_role(&self, role: Role, owner: Option<OwnerInfo>) {
        let imp = self.imp();
        if imp.role.replace(role) != role {
            imp.last_round.set(None);
            imp.last_awaiting.set(0);
            if role != Role::Host {
                imp.discovering.set(false);
            }
        }
        imp.owner.replace(owner);
        self.refresh_all();
    }

    /// V03: hosts nearby and the decision the user has to make.
    pub fn set_nearby_hosts(&self, hosts: Vec<HostInfo>, prompt: JoinPrompt) {
        let imp = self.imp();
        imp.hosts.replace(hosts);
        imp.prompt.replace(prompt);
        self.refresh_prompt();
    }

    /// V04: the host's device list.
    pub fn set_devices(&self, devices: Vec<TileData>) {
        self.imp().devices.replace(devices);
        self.refresh_devices();
    }

    /// V05: a discovery round started.
    pub fn discovery_started(&self) {
        let imp = self.imp();
        imp.discovering.set(true);
        imp.last_round.set(None);
        imp.last_awaiting.set(0);
        self.refresh_discovery();
    }

    /// V06: a discovery round finished.
    pub fn discovery_finished(&self, new_devices: u32, awaiting_approval: u32) {
        let imp = self.imp();
        imp.discovering.set(false);
        imp.last_round.set(Some(new_devices));
        imp.last_awaiting.set(awaiting_approval);
        self.refresh_discovery();
    }

    /// V07: "ask before joining a host". Kept for the settings window;
    /// the main window itself has no switch for it.
    pub fn set_require_join_confirm(&self, on: bool) {
        self.imp().require_join_confirm.set(on);
    }

    pub fn require_join_confirm(&self) -> bool {
        self.imp().require_join_confirm.get()
    }

    /// Current role as last reported by the daemon.
    pub fn role(&self) -> Role {
        self.imp().role.get()
    }

    // ---- Rendering ----

    fn refresh_all(&self) {
        self.apply_page();
        self.refresh_local();
        self.refresh_member();
        self.refresh_devices();
        self.refresh_prompt();
    }

    fn apply_page(&self) {
        let imp = self.imp();
        let page = Page::for_role(imp.role.get());
        if imp.stack.visible_child_name().as_deref() != Some(page.name()) {
            imp.stack.set_visible_child_name(page.name());
        }
        let (w, h, resizable) = page.geometry();
        if self.is_resizable() != resizable {
            self.set_resizable(resizable);
        }
        if self.default_size() != (w, h) {
            self.set_default_size(w, h);
        }
    }

    fn local_name(&self) -> String {
        self.imp()
            .identity
            .borrow()
            .as_ref()
            .map(|i| i.name.clone())
            .unwrap_or_default()
    }

    fn refresh_local(&self) {
        let imp = self.imp();
        let identity = imp.identity.borrow();
        let name = identity.as_ref().map(|i| i.name.as_str()).unwrap_or("");
        let address = identity.as_ref().and_then(|i| i.address);
        let seed = color_seed(
            identity.as_ref().map(|i| i.fingerprint.as_str()),
            None,
            name,
        );
        let info = TileInfo {
            seed,
            name: name.to_owned(),
            ..TileInfo::default()
        };
        let (address_text, offline) = match address {
            Some(addr) => (addr.to_string(), false),
            None => (tr!("home-no-network"), true),
        };
        for (tile, name_label, address_label) in [
            (&imp.home_tile, &imp.home_name, &imp.home_address),
            (&imp.member_tile, &imp.member_name, &imp.member_address),
        ] {
            tile.set_info(&info);
            name_label.set_text(name);
            address_label.set_text(&address_text);
            if offline {
                address_label.add_css_class("no-network");
            } else {
                address_label.remove_css_class("no-network");
            }
        }
    }

    fn refresh_member(&self) {
        let imp = self.imp();
        let owner = imp.owner.borrow();
        let (dot_class, title_key) = member_status(owner.as_ref());
        for class in STATUS_CSS_CLASSES {
            imp.member_status_dot.remove_css_class(class);
        }
        imp.member_status_dot.add_css_class(dot_class);
        imp.member_status_title.set_text(&tr!(title_key));
        let owner_line = owner.as_ref().map(|o| match o.address {
            Some(addr) => format!("{} · {addr}", o.name),
            None => o.name.clone(),
        });
        imp.member_owner
            .set_text(owner_line.as_deref().unwrap_or_default());
        imp.member_owner.set_visible(owner_line.is_some());
        match member_hint_key(owner.as_ref()) {
            Some("controlled-approve-hint") => {
                let name = owner.as_ref().map(|o| o.name.clone()).unwrap_or_default();
                imp.member_hint
                    .set_text(&tr!("controlled-approve-hint", name = name));
                imp.member_hint.set_visible(true);
            }
            Some(key) => {
                imp.member_hint.set_text(&tr!(key));
                imp.member_hint.set_visible(true);
            }
            None => imp.member_hint.set_visible(false),
        }
    }

    fn refresh_devices(&self) {
        let imp = self.imp();
        let devices = imp.devices.borrow().clone();
        let identity = imp.identity.borrow().clone();

        // Names: the host itself takes part in the same-name check.
        let mut entries: Vec<(&str, Option<IpAddr>)> = vec![(
            identity.as_ref().map(|i| i.name.as_str()).unwrap_or(""),
            identity.as_ref().and_then(|i| i.address),
        )];
        entries.extend(devices.iter().map(|d| (d.name.as_str(), d.address)));
        let names = disambiguate(&entries);

        imp.host_tile.set_info(&TileInfo {
            seed: color_seed(
                identity.as_ref().map(|i| i.fingerprint.as_str()),
                None,
                &self.local_name(),
            ),
            name: names[0].clone(),
            subtitle: device_tile::subtitle(
                identity.as_ref().map(|i| i.os),
                identity.as_ref().and_then(|i| i.address),
            ),
            status: None,
            is_host: true,
        });

        let arrangement = arrange(&devices);
        let occupied = arrangement.occupied();

        // Drop tiles of computers that left the list.
        let mut tiles = imp.tiles.borrow_mut();
        tiles.retain(|key, tile| {
            // Computers waiting for approval have no tile here.
            let keep = devices
                .iter()
                .any(|d| &d.key == key && d.status != DeviceStatus::WaitingApproval);
            if !keep {
                detach(tile);
            }
            keep
        });

        let placed = arrangement
            .sides
            .iter()
            .map(|(side, idx)| (*idx, Some(*side)));
        let below = arrangement.below.iter().map(|idx| (*idx, None));
        let mut previous_below: Option<DeviceTile> = None;
        for (idx, side) in placed.chain(below) {
            let data = &devices[idx];
            let tile = tiles
                .entry(data.key.clone())
                .or_insert_with(|| self.new_device_tile(&data.key))
                .clone();
            let variant = if side.is_some() {
                TileVariant::Grid
            } else {
                TileVariant::Compact
            };
            if tile.variant() != variant {
                tile.set_variant(variant);
            }
            tile.set_info(&TileInfo {
                seed: color_seed(data.fingerprint.as_deref(), data.handle, &data.name),
                name: names[idx + 1].clone(),
                subtitle: device_tile::subtitle(data.os, data.address),
                status: Some(data.status),
                is_host: false,
            });
            match data.handle {
                Some(_) => tile.set_menu(&movable_sides(data.side, &occupied), true),
                None => tile.set_menu(&[], false),
            }

            let target = match side {
                Some(side) => self.slot(side),
                None => imp.waiting_list.get(),
            };
            if tile.parent().as_ref() != Some(target.upcast_ref()) {
                detach(&tile);
                target.append(&tile);
            }
            if side.is_none() {
                imp.waiting_list
                    .reorder_child_after(&tile, previous_below.as_ref());
                previous_below = Some(tile);
            }
        }
        drop(tiles);

        let below_any = !arrangement.below.is_empty();
        let waiting_arrangement = arrangement
            .below
            .iter()
            .any(|idx| devices[*idx].status == DeviceStatus::WaitingArrangement);
        imp.waiting_box.set_visible(below_any);
        imp.waiting_title.set_visible(waiting_arrangement);
        imp.waiting_reason.set_visible(waiting_arrangement);

        self.refresh_approvals(&devices, &names);

        let n = connected_count(&devices);
        imp.connected_label
            .set_text(&tr!("host-connected-count", n = n));
        imp.radar.queue_draw();
        self.refresh_discovery();
    }

    /// The "new computers found" section: one row per computer waiting for
    /// the user's decision. A row is only removed when the daemon's next
    /// list no longer has it; after a click its buttons just go grey.
    fn refresh_approvals(&self, devices: &[TileData], names: &[String]) {
        let imp = self.imp();
        while let Some(child) = imp.approval_list.first_child() {
            imp.approval_list.remove(&child);
        }
        let mut waiting = Vec::new();
        for idx in awaiting_approval(devices) {
            match &devices[idx].fingerprint {
                Some(fingerprint) => waiting.push((idx, fingerprint.clone())),
                None => log::warn!("main window: computer waiting for approval has no fingerprint"),
            }
        }
        imp.answered
            .borrow_mut()
            .retain(|fp, _| waiting.iter().any(|(_, w)| w == fp));
        let now = Instant::now();
        for (idx, fingerprint) in &waiting {
            let data = &devices[*idx];
            let clicked_at = imp.answered.borrow().get(fingerprint).copied();
            let sensitive = approval_clickable(clicked_at, now);
            let row = self.approval_row(data, &names[idx + 1], fingerprint, sensitive);
            imp.approval_list.append(&row);
        }
        imp.approval_box.set_visible(!waiting.is_empty());
    }

    fn approval_row(
        &self,
        data: &TileData,
        name: &str,
        fingerprint: &str,
        sensitive: bool,
    ) -> gtk::Box {
        let row = gtk::Box::new(gtk::Orientation::Horizontal, 10);
        row.add_css_class("approval-row");
        let dot = DeviceTile::new(TileVariant::Swatch);
        dot.set_info(&TileInfo {
            seed: color_seed(Some(fingerprint), data.handle, &data.name),
            ..TileInfo::default()
        });
        dot.set_valign(gtk::Align::Center);
        row.append(&dot);
        let text = gtk::Box::new(gtk::Orientation::Vertical, 0);
        text.set_hexpand(true);
        text.set_valign(gtk::Align::Center);
        let title = gtk::Label::new(Some(name));
        title.set_xalign(0.0);
        title.set_ellipsize(gtk::pango::EllipsizeMode::End);
        text.append(&title);
        let sub = device_tile::subtitle(data.os, data.address);
        if !sub.is_empty() {
            let sub = gtk::Label::new(Some(&sub));
            sub.set_xalign(0.0);
            sub.add_css_class("caption");
            sub.add_css_class("dim-label");
            text.append(&sub);
        }
        row.append(&text);
        let ignore = gtk::Button::with_label(&tr!("host-approval-ignore"));
        let allow = gtk::Button::with_label(&tr!("host-approval-allow"));
        allow.add_css_class("suggested-action");
        for (button, allow_it) in [(&ignore, false), (&allow, true)] {
            button.set_valign(gtk::Align::Center);
            button.set_sensitive(sensitive);
            let fingerprint = fingerprint.to_owned();
            // Weak: the two buttons must not keep each other alive, or a
            // row removed by `refresh_approvals` would never be freed.
            button.connect_clicked(glib::clone!(
                #[weak(rename_to = window)]
                self,
                #[weak]
                ignore,
                #[weak]
                allow,
                move |_| {
                    // Grey the row out in place; it is not rebuilt inside
                    // its own click handler.
                    ignore.set_sensitive(false);
                    allow.set_sensitive(false);
                    window.answer_approval(&fingerprint, allow_it)
                }
            ));
            row.append(button);
        }
        row
    }

    /// Allow (Q14) or ignore (Q15) a computer. The row stays until the
    /// daemon sends a new list; the buttons are grey for
    /// [`APPROVAL_GREY_TIME`], then the row is redrawn from the last list
    /// so a request the daemon dropped can be repeated.
    fn answer_approval(&self, fingerprint: &str, allow: bool) {
        self.imp()
            .answered
            .borrow_mut()
            .insert(fingerprint.to_owned(), Instant::now());
        // A little late, so the elapsed time is surely past the limit.
        glib::timeout_add_local_once(
            APPROVAL_GREY_TIME + Duration::from_millis(100),
            glib::clone!(
                #[weak(rename_to = window)]
                self,
                move || window.refresh_devices()
            ),
        );
        self.send(if allow {
            FrontendRequest::AllowDevice(fingerprint.to_owned())
        } else {
            FrontendRequest::IgnoreDevice(fingerprint.to_owned())
        });
    }

    fn new_device_tile(&self, key: &str) -> DeviceTile {
        let tile = DeviceTile::new(TileVariant::Grid);
        let key_for_move = key.to_owned();
        tile.connect_move_to(glib::clone!(
            #[weak(rename_to = window)]
            self,
            move |_, side| {
                if let Some(handle) = window.handle_of(&key_for_move) {
                    window.send(FrontendRequest::MoveDevice(handle, side));
                }
            }
        ));
        let key_for_details = key.to_owned();
        tile.connect_details(glib::clone!(
            #[weak(rename_to = window)]
            self,
            move |_| {
                if let Some(handle) = window.handle_of(&key_for_details) {
                    window.emit_by_name::<()>("open-device-settings", &[&handle]);
                }
            }
        ));
        tile
    }

    fn handle_of(&self, key: &str) -> Option<u64> {
        self.imp()
            .devices
            .borrow()
            .iter()
            .find(|d| d.key == key)
            .and_then(|d| d.handle)
    }

    fn refresh_discovery(&self) {
        let imp = self.imp();
        let discovering = imp.discovering.get();
        let message = discovery_message(
            discovering,
            imp.last_round.get(),
            imp.last_awaiting.get(),
            imp.devices.borrow().is_empty(),
        );
        let message =
            visible_discovery_message(message, awaiting_approval(&imp.devices.borrow()).len());
        imp.radar.set_running(discovering);
        imp.discover_button.set_sensitive(!discovering);
        let text = match message {
            DiscoveryMessage::Nothing | DiscoveryMessage::Troubleshoot => None,
            DiscoveryMessage::Searching => Some(tr!("home-discovering")),
            DiscoveryMessage::Found(n) => Some(tr!("home-found-count", n = n)),
            DiscoveryMessage::FoundAwaiting(n) => Some(tr!("home-found-awaiting", n = n)),
            DiscoveryMessage::FoundSomeAwaiting(n, m) => {
                Some(tr!("home-found-some-awaiting", n = n, m = m))
            }
            DiscoveryMessage::NoneNew => Some(tr!("home-none-new")),
        };
        imp.discovery_label
            .set_text(text.as_deref().unwrap_or_default());
        imp.discovery_label.set_visible(text.is_some());
        imp.troubleshoot_box
            .set_visible(message == DiscoveryMessage::Troubleshoot);
    }

    fn host_name(&self, fingerprint: &str) -> String {
        let imp = self.imp();
        let hosts = imp.hosts.borrow();
        if let Some(host) = hosts.iter().find(|h| h.fingerprint == fingerprint) {
            let entries: Vec<_> = hosts.iter().map(|h| (h.name.as_str(), h.address)).collect();
            let names = disambiguate(&entries);
            let idx = hosts.iter().position(|h| h.fingerprint == fingerprint);
            return idx.map(|i| names[i].clone()).unwrap_or(host.name.clone());
        }
        match imp.owner.borrow().as_ref() {
            Some(owner) if owner.fingerprint == fingerprint => owner.name.clone(),
            _ => short_fingerprint(fingerprint),
        }
    }

    fn refresh_prompt(&self) {
        let imp = self.imp();
        let page = Page::for_role(imp.role.get());
        for slot in [&imp.home_card_slot, &imp.member_card_slot] {
            while let Some(child) = slot.first_child() {
                slot.remove(&child);
            }
            slot.set_visible(false);
        }
        let slot = match page {
            Page::Home => &imp.home_card_slot,
            Page::Member => &imp.member_card_slot,
            Page::Host => {
                self.set_hero_visible(true);
                return;
            }
        };
        let prompt = imp.prompt.borrow().clone();
        let card = match prompt {
            JoinPrompt::None => None,
            JoinPrompt::Choose => Some(self.choose_card()),
            JoinPrompt::Confirm { fingerprint } => Some(self.confirm_card(&fingerprint)),
            JoinPrompt::Reconnect { fingerprint } => Some(self.reconnect_card(&fingerprint)),
        };
        // The big tile makes room for the card in the fixed-size window.
        self.set_hero_visible(card.is_none());
        if let Some(card) = card {
            slot.append(&card);
            slot.set_visible(true);
        }
    }

    fn set_hero_visible(&self, visible: bool) {
        let imp = self.imp();
        imp.home_tile.set_visible(visible);
        imp.member_tile.set_visible(visible);
    }

    fn card(&self) -> gtk::Box {
        let card = gtk::Box::new(gtk::Orientation::Vertical, 8);
        card.add_css_class("card");
        card.add_css_class("decision-card");
        card
    }

    fn prompt_label(text: &str) -> gtk::Label {
        let label = gtk::Label::new(Some(text));
        label.set_wrap(true);
        label.set_wrap_mode(gtk::pango::WrapMode::WordChar);
        label.set_xalign(0.0);
        label.add_css_class("heading");
        label
    }

    fn request_button(&self, label: &str, request: FrontendRequest) -> gtk::Button {
        let button = gtk::Button::with_label(label);
        button.connect_clicked(glib::clone!(
            #[weak(rename_to = window)]
            self,
            move |_| window.send(request.clone())
        ));
        button
    }

    /// "There are several hosts nearby. Choose one" with a Join button per
    /// host.
    fn choose_card(&self) -> gtk::Box {
        let card = self.card();
        card.append(&Self::prompt_label(&tr!("choose-host-prompt")));
        let hosts = self.imp().hosts.borrow().clone();
        let entries: Vec<_> = hosts.iter().map(|h| (h.name.as_str(), h.address)).collect();
        let names = disambiguate(&entries);
        let list = gtk::Box::new(gtk::Orientation::Vertical, 6);
        for (host, name) in hosts.iter().zip(names) {
            let row = gtk::Box::new(gtk::Orientation::Horizontal, 10);
            row.add_css_class("host-choice");
            let dot = DeviceTile::new(TileVariant::Swatch);
            dot.set_info(&TileInfo {
                seed: color_seed(Some(&host.fingerprint), None, &host.name),
                ..TileInfo::default()
            });
            dot.set_valign(gtk::Align::Center);
            row.append(&dot);
            let text = gtk::Box::new(gtk::Orientation::Vertical, 0);
            text.set_hexpand(true);
            text.set_valign(gtk::Align::Center);
            let title = gtk::Label::new(Some(&name));
            title.set_xalign(0.0);
            title.set_ellipsize(gtk::pango::EllipsizeMode::End);
            text.append(&title);
            let sub = device_tile::subtitle(host.os, host.address);
            if !sub.is_empty() {
                let sub = gtk::Label::new(Some(&sub));
                sub.set_xalign(0.0);
                sub.add_css_class("caption");
                sub.add_css_class("dim-label");
                text.append(&sub);
            }
            row.append(&text);
            let join = self.request_button(
                &tr!("choose-join"),
                FrontendRequest::JoinHost(host.fingerprint.clone()),
            );
            join.set_valign(gtk::Align::Center);
            join.add_css_class("suggested-action");
            row.append(&join);
            list.append(&row);
        }
        let scroller = gtk::ScrolledWindow::new();
        scroller.set_hscrollbar_policy(gtk::PolicyType::Never);
        scroller.set_propagate_natural_height(true);
        scroller.set_max_content_height(150);
        scroller.set_child(Some(&list));
        card.append(&scroller);
        card
    }

    /// "“X” wants to control this computer. Join it instead?"
    fn confirm_card(&self, fingerprint: &str) -> gtk::Box {
        let card = self.card();
        let name = self.host_name(fingerprint);
        card.append(&Self::prompt_label(&tr!(
            "stranger-host-prompt",
            name = name
        )));
        let buttons = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        buttons.set_halign(gtk::Align::End);
        buttons.append(&self.request_button(
            &tr!("stranger-host-decline"),
            FrontendRequest::DeclineHost(fingerprint.to_owned()),
        ));
        let join = self.request_button(
            &tr!("choose-join"),
            FrontendRequest::JoinHost(fingerprint.to_owned()),
        );
        join.add_css_class("suggested-action");
        buttons.append(&join);
        card.append(&buttons);
        card
    }

    /// One button: "Reconnect to “X”".
    fn reconnect_card(&self, fingerprint: &str) -> gtk::Box {
        let card = self.card();
        card.add_css_class("reconnect");
        let name = self.host_name(fingerprint);
        let button = self.request_button(
            &tr!("reconnect-host", name = name),
            FrontendRequest::JoinHost(fingerprint.to_owned()),
        );
        if let Some(label) = button.child().and_downcast::<gtk::Label>() {
            label.set_wrap(true);
            label.set_justify(gtk::Justification::Center);
        }
        card.append(&button);
        let address = self
            .imp()
            .hosts
            .borrow()
            .iter()
            .find(|h| h.fingerprint == fingerprint)
            .and_then(|h| h.address);
        if let Some(address) = address {
            let label = gtk::Label::new(Some(&address.to_string()));
            label.add_css_class("caption");
            label.add_css_class("dim-label");
            card.append(&label);
        }
        card
    }

    // ---- Screenshot support ----

    /// Pin the discovery rings to one frame (`phase` in 0..1) so a
    /// screenshot comes out the same every time.
    #[doc(hidden)]
    pub fn freeze_discovery_animation(&self, phase: f64) {
        self.imp().radar.set_frozen_phase(Some(phase));
    }

    /// Open the menu of the tile with this key once the window is shown.
    #[doc(hidden)]
    pub fn popup_device_menu_when_shown(&self, key: &str) {
        let Some(tile) = self.imp().tiles.borrow().get(key).cloned() else {
            log::warn!("main window: no tile {key}");
            return;
        };
        let open = move || {
            glib::timeout_add_local_once(std::time::Duration::from_millis(120), move || {
                tile.popup_menu()
            });
        };
        if self.is_mapped() {
            open();
        } else {
            let open = std::cell::RefCell::new(Some(open));
            self.connect_map(move |_| {
                if let Some(open) = open.take() {
                    open();
                }
            });
        }
    }
}

/// Remove a tile from whichever box holds it.
fn detach(tile: &DeviceTile) {
    if let Some(parent) = tile.parent().and_downcast::<gtk::Box>() {
        parent.remove(tile);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Position::*;
    use roamkey_ipc::DeviceOs;

    fn ip(s: &str) -> Option<IpAddr> {
        Some(s.parse().unwrap())
    }

    fn tile(key: &str, side: Option<Position>, status: DeviceStatus) -> TileData {
        TileData {
            key: key.into(),
            handle: Some(1),
            fingerprint: None,
            name: format!("sample-{key}"),
            os: Some(DeviceOs::Macos),
            address: ip("192.0.2.10"),
            side,
            status,
            cell: None,
            wallpaper: None,
            reachable: false,
            group: false,
        }
    }

    #[test]
    fn pages_follow_the_role_and_have_fixed_sizes() {
        assert_eq!(Page::for_role(Role::Standby), Page::Home);
        assert_eq!(Page::for_role(Role::Host), Page::Host);
        assert_eq!(Page::for_role(Role::Member), Page::Member);
        assert_eq!(Page::Home.geometry(), (400, 500, false));
        assert_eq!(Page::Member.geometry(), (400, 500, false));
        assert_eq!(Page::Host.geometry(), (900, 580, true));
    }

    #[test]
    fn address_suffix_is_the_last_segment() {
        assert_eq!(address_suffix("192.0.2.23".parse().unwrap()), ".23");
        assert_eq!(address_suffix("2001:db8::1a2b".parse().unwrap()), ":1a2b");
    }

    #[test]
    fn same_names_get_the_address_suffix() {
        crate::i18n::set_language_for_tests("en");
        let names = disambiguate(&[
            ("sample-office", ip("192.0.2.23")),
            ("sample-studio", ip("192.0.2.30")),
            ("sample-office", ip("192.0.2.41")),
            ("sample-office", None),
        ]);
        assert_eq!(names[0], "sample-office (.23)");
        assert_eq!(names[1], "sample-studio");
        assert_eq!(names[2], "sample-office (.41)");
        assert_eq!(names[3], "sample-office", "no address, nothing to add");
    }

    #[test]
    fn arrange_puts_one_computer_per_side_and_the_rest_below() {
        let tiles = vec![
            tile("a", Some(Right), DeviceStatus::Connected),
            tile("b", Some(Left), DeviceStatus::Offline),
            tile("c", None, DeviceStatus::WaitingArrangement),
            tile("d", Some(Right), DeviceStatus::Connected),
            tile("e", Some(Top), DeviceStatus::Connecting),
        ];
        let a = arrange(&tiles);
        assert_eq!(a.sides, vec![(Right, 0), (Left, 1), (Top, 4)]);
        assert_eq!(a.below, vec![2, 3]);
        assert_eq!(a.occupied(), vec![Right, Left, Top]);
        assert_eq!(arrange(&[]), Arrangement::default());
    }

    #[test]
    fn nothing_new_is_hidden_while_computers_wait_for_approval() {
        use DiscoveryMessage::*;
        assert_eq!(visible_discovery_message(NoneNew, 2), Nothing);
        assert_eq!(visible_discovery_message(Troubleshoot, 1), Nothing);
        assert_eq!(visible_discovery_message(NoneNew, 0), NoneNew);
        assert_eq!(visible_discovery_message(Troubleshoot, 0), Troubleshoot);
        for message in [
            Searching,
            Found(2),
            FoundAwaiting(2),
            FoundSomeAwaiting(2, 1),
        ] {
            assert_eq!(visible_discovery_message(message, 2), message);
        }
    }

    #[test]
    fn awaiting_results_fall_back_to_plain_count_when_nobody_waits() {
        use DiscoveryMessage::*;
        assert_eq!(visible_discovery_message(FoundAwaiting(3), 0), Found(3));
        assert_eq!(
            visible_discovery_message(FoundSomeAwaiting(3, 2), 0),
            Found(3)
        );
        assert_eq!(visible_discovery_message(Found(3), 0), Found(3));
        assert_eq!(visible_discovery_message(Searching, 0), Searching);
    }

    #[test]
    fn clicked_row_is_clickable_again_after_the_grey_time() {
        let t0 = Instant::now();
        assert!(approval_clickable(None, t0));
        assert!(!approval_clickable(Some(t0), t0));
        let almost = t0 + APPROVAL_GREY_TIME - Duration::from_millis(1);
        assert!(!approval_clickable(Some(t0), almost));
        assert!(approval_clickable(Some(t0), t0 + APPROVAL_GREY_TIME));
        // A clock reading before the click never panics and stays grey.
        assert!(!approval_clickable(Some(t0 + Duration::from_secs(1)), t0));
    }

    #[test]
    fn arrange_skips_computers_waiting_for_approval() {
        let tiles = vec![
            tile("a", Some(Right), DeviceStatus::Connected),
            tile("b", None, DeviceStatus::WaitingApproval),
            tile("c", None, DeviceStatus::WaitingArrangement),
            tile("d", None, DeviceStatus::WaitingApproval),
        ];
        let a = arrange(&tiles);
        assert_eq!(a.sides, vec![(Right, 0)]);
        assert_eq!(a.below, vec![2]);
        assert_eq!(awaiting_approval(&tiles), vec![1, 3]);
    }

    #[test]
    fn member_hint_depends_on_the_owner_state() {
        let owner = |status| OwnerInfo {
            fingerprint: "fp".into(),
            name: "sample-host".into(),
            address: None,
            status,
        };
        assert_eq!(
            member_hint_key(Some(&owner(OwnerStatus::Connected))),
            Some("controlled-hint")
        );
        assert_eq!(member_hint_key(None), Some("controlled-hint"));
        assert_eq!(
            member_hint_key(Some(&owner(OwnerStatus::Online))),
            Some("controlled-approve-hint")
        );
        assert_eq!(member_hint_key(Some(&owner(OwnerStatus::Offline))), None);
    }

    #[test]
    fn approval_texts_exist_in_both_languages() {
        use crate::i18n::{Language, translate_in};
        for lang in [Language::En, Language::ZhCn] {
            for key in [
                "host-approval-title",
                "host-approval-explain",
                "host-approval-allow",
                "host-approval-ignore",
                "controlled-approve-hint",
            ] {
                assert_ne!(translate_in(lang, key, None), key, "{key}");
            }
        }
    }

    #[test]
    fn movable_sides_follow_the_swap_rules() {
        // A placed computer can go to any other side (swap when taken).
        assert_eq!(
            movable_sides(Some(Right), &[Right, Left]),
            vec![Left, Top, Bottom]
        );
        // An unplaced one only to a free side (T11).
        assert_eq!(movable_sides(None, &[Right, Left]), vec![Top, Bottom]);
        assert!(movable_sides(None, &[Right, Left, Top, Bottom]).is_empty());
    }

    #[test]
    fn connected_count_counts_only_connected() {
        let tiles = vec![
            tile("a", Some(Right), DeviceStatus::Connected),
            tile("b", Some(Left), DeviceStatus::Offline),
            tile("c", Some(Top), DeviceStatus::Connected),
            tile("d", None, DeviceStatus::WaitingConfirm),
        ];
        assert_eq!(connected_count(&tiles), 2);
    }

    #[test]
    fn discovery_message_distinguishes_the_two_empty_results() {
        use DiscoveryMessage::*;
        assert_eq!(discovery_message(true, None, 0, true), Searching);
        assert_eq!(discovery_message(true, Some(2), 2, false), Searching);
        assert_eq!(discovery_message(false, None, 0, false), Nothing);
        assert_eq!(discovery_message(false, Some(3), 0, false), Found(3));
        assert_eq!(discovery_message(false, Some(0), 0, true), Troubleshoot);
        assert_eq!(discovery_message(false, Some(0), 0, false), NoneNew);
        assert_eq!(
            discovery_message(false, Some(2), 2, false),
            FoundAwaiting(2)
        );
        assert_eq!(
            discovery_message(false, Some(2), 1, false),
            FoundSomeAwaiting(2, 1)
        );
    }

    #[test]
    fn member_status_matches_the_owner_state() {
        let owner = |status| OwnerInfo {
            fingerprint: "fp".into(),
            name: "sample-host".into(),
            address: None,
            status,
        };
        assert_eq!(
            member_status(Some(&owner(OwnerStatus::Connected))),
            ("status-ok", "controlled-status")
        );
        assert_eq!(
            member_status(Some(&owner(OwnerStatus::Online))),
            ("status-busy", "controlled-connecting")
        );
        assert_eq!(
            member_status(Some(&owner(OwnerStatus::Offline))),
            ("status-off", "controlled-host-offline")
        );
        assert_eq!(member_status(None).1, "controlled-status");
    }
}
