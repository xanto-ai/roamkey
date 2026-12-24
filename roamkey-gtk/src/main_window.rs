//! The main window (features 002 and 003): one window that shows the home
//! (standby) screen, the host screen with the arrangement canvas, or the
//! member screen depending on this computer's role.
//!
//! The window only displays what the daemon reports (events V01–V07, V09,
//! V10, V13) and turns user actions into requests (Q01–Q06, Q09–Q15) handed to
//! the closure set with [`MainWindow::connect_request`]. It never talks to the daemon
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
    LocalIdentity, OwnerInfo, OwnerStatus, Role, TakeOverBlock, TakeOverFailure, TakeOverStatus,
    picture::Picture, thumb::color_seed,
};

use crate::arrangement_canvas::{ArrangementCanvas, CanvasEntry, CanvasItem, host_key, on_canvas};
use crate::device_tile::{self, DeviceTile, STATUS_CSS_CLASSES, TileInfo, TileMenu, TileVariant};
use crate::i18n::{self, tr};
use crate::modal_keys::wire_close_shortcuts;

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

/// Computers waiting for the user's Allow/Ignore decision; they live in
/// their own section, never on the canvas.
pub fn awaiting_approval(tiles: &[TileData]) -> Vec<usize> {
    tiles
        .iter()
        .enumerate()
        .filter(|(_, t)| t.status == DeviceStatus::WaitingApproval)
        .map(|(idx, _)| idx)
        .collect()
}

/// Computers listed below the canvas without a decision to make: those
/// that have not accepted yet (they have no cell).
pub fn waiting_below(tiles: &[TileData]) -> Vec<usize> {
    tiles
        .iter()
        .enumerate()
        .filter(|(_, t)| !on_canvas(t) && t.status != DeviceStatus::WaitingApproval)
        .map(|(idx, _)| idx)
        .collect()
}

/// The "make this the host instead" part of the member screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TakeOverView {
    pub clickable: bool,
    /// Text key of the line under the button.
    pub line: Option<&'static str>,
    pub is_error: bool,
}

/// `None` hides the button: nothing known yet, or not a member.
pub fn takeover_view(status: Option<TakeOverStatus>) -> Option<TakeOverView> {
    use TakeOverStatus::*;
    let (clickable, line, is_error) = match status? {
        Available => (true, None, false),
        Unavailable(TakeOverBlock::NotMember) => return None,
        Unavailable(TakeOverBlock::HostOffline) => (false, Some("takeover-host-offline"), false),
        Unavailable(TakeOverBlock::HostTooOld) => (false, Some("takeover-host-too-old"), false),
        Unavailable(TakeOverBlock::Busy) => (false, Some("takeover-busy"), false),
        InProgress => (false, Some("takeover-in-progress"), false),
        Failed(TakeOverFailure::NoAnswer) => (true, Some("takeover-failed-no-answer"), true),
        Failed(TakeOverFailure::Denied) => (true, Some("takeover-failed-denied"), true),
    };
    Some(TakeOverView {
        clickable,
        line,
        is_error,
    })
}

pub fn connected_count(tiles: &[TileData]) -> usize {
    tiles
        .iter()
        .filter(|t| t.status == DeviceStatus::Connected)
        .count()
}

/// Line under the host's canvas.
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

        self.bind_texts();
        self.apply_static_texts();
        let handle = i18n::connect_changed(glib::clone!(
            #[weak(rename_to = window)]
            self,
            move || window.retranslate()
        ));
        imp.language_handle.replace(Some(handle));

        imp.home_tile.set_variant(TileVariant::Hero);
        imp.member_tile.set_variant(TileVariant::Hero);
        self.setup_canvas();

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
            (&imp.takeover_button, FrontendRequest::TakeOverHost),
        ] {
            button.connect_clicked(glib::clone!(
                #[weak(rename_to = window)]
                self,
                move |_| window.send(request.clone())
            ));
        }

        self.refresh_all();
    }

    /// Texts that never change except with the language.
    fn bind_texts(&self) {
        let imp = self.imp();
        i18n::bind(self, "title", "app-title");
        i18n::bind(&*imp.window_title, "title", "app-title");
        i18n::bind(&*imp.settings_button, "tooltip-text", "settings-open");
        for (button, key) in [
            (&imp.make_host_button, "home-make-host"),
            (&imp.discover_button, "home-discover-button"),
            (&imp.exit_host_button, "host-stop"),
            (&imp.troubleshoot_tip3, "home-troubleshoot-3"),
            (&imp.disconnect_button, "controlled-disconnect"),
            (&imp.takeover_button, "takeover-button"),
        ] {
            i18n::bind(&**button, "label", key);
        }
        for (label, key) in [
            (&imp.home_hint, "home-hint"),
            (&imp.home_status, "home-status-waiting"),
            (&imp.troubleshoot_title, "home-troubleshoot-title"),
            (&imp.approval_title, "host-approval-title"),
            (&imp.approval_explain, "host-approval-explain"),
            (&imp.arrange_hint, "arrange-hint"),
        ] {
            i18n::bind(&**label, "label", key);
        }
    }

    /// Fixed texts that cannot be bound to a single property.
    fn apply_static_texts(&self) {
        let imp = self.imp();
        imp.troubleshoot_tip1
            .set_text(&format!("•  {}", tr!("home-troubleshoot-1")));
        imp.troubleshoot_tip2
            .set_text(&format!("•  {}", tr!("home-troubleshoot-2")));
        imp.canvas.set_fit_label(&tr!("arrange-fit"));
    }

    /// The language changed: set every text again. Page, window size and
    /// the canvas' arrangement stay untouched, so that a window the user
    /// resized, a drag, or a drop the daemon has not answered yet go on.
    fn retranslate(&self) {
        let imp = self.imp();
        self.apply_static_texts();
        self.refresh_local();
        self.refresh_member();
        self.refresh_device_texts();
        self.refresh_prompt();
        // Tiles skip updates that change nothing but the language.
        for tile in [&imp.home_tile, &imp.member_tile] {
            tile.retranslate();
        }
        for item in imp.canvas.items() {
            if let Some(tile) = self.canvas_tile_of(&item.key) {
                tile.retranslate();
            }
        }
    }

    fn canvas_tile_of(&self, key: &str) -> Option<DeviceTile> {
        self.imp().canvas.tile(key).and_downcast()
    }

    /// The canvas asks, the daemon decides (Q09–Q12); only "Remove" is
    /// confirmed here first.
    fn setup_canvas(&self) {
        let canvas = &self.imp().canvas;
        canvas.set_tile_factory(|_| DeviceTile::new(TileVariant::Grid).upcast());
        canvas.connect_arrange_drop(glib::clone!(
            #[weak(rename_to = window)]
            self,
            move |_, key, target| window.send(FrontendRequest::ArrangeDrop {
                key: key.to_owned(),
                cell: target.cell,
                push: target.push,
            })
        ));
        canvas.connect_arrange_step(glib::clone!(
            #[weak(rename_to = window)]
            self,
            move |_, key, dir| window.send(FrontendRequest::ArrangeStep {
                key: key.to_owned(),
                dir,
            })
        ));
        canvas.connect_identify_device(glib::clone!(
            #[weak(rename_to = window)]
            self,
            move |_, key| window.send(FrontendRequest::IdentifyDevice {
                key: key.to_owned(),
            })
        ));
        canvas.connect_show_details(glib::clone!(
            #[weak(rename_to = window)]
            self,
            move |_, key| {
                if let Some(handle) = window.handle_of(key) {
                    window.emit_by_name::<()>("open-device-settings", &[&handle]);
                }
            }
        ));
        canvas.connect_remove_device(glib::clone!(
            #[weak(rename_to = window)]
            self,
            move |_, key| window.remove_dialog(key).present()
        ));
    }

    /// "Remove “X”?" for a computer on the canvas; Remove sends Q11.
    #[doc(hidden)]
    pub fn remove_dialog(&self, key: &str) -> adw::Window {
        let key = key.to_owned();
        let name = self
            .canvas_tile_of(&key)
            .map(|t| t.name())
            .unwrap_or_default();
        let dialog = adw::Window::builder()
            .transient_for(self)
            .modal(true)
            .destroy_with_parent(true)
            .resizable(false)
            .default_width(360)
            .build();
        wire_close_shortcuts(&dialog);
        let content = gtk::Box::new(gtk::Orientation::Vertical, 10);
        content.add_css_class("confirm-dialog");
        content.set_valign(gtk::Align::Center);
        let title = gtk::Label::new(Some(&tr!("arrange-remove-title", name = name.clone())));
        let explain = gtk::Label::new(None);
        i18n::bind(&explain, "label", "arrange-remove-explain");
        for (label, class) in [(&title, "title-3"), (&explain, "body")] {
            label.add_css_class(class);
            label.set_wrap(true);
            label.set_wrap_mode(gtk::pango::WrapMode::WordChar);
            label.set_max_width_chars(36);
            label.set_justify(gtk::Justification::Center);
            content.append(label);
        }
        let handle = i18n::connect_changed(glib::clone!(
            #[weak(rename_to = window)]
            self,
            #[weak]
            title,
            #[strong]
            key,
            move || {
                // The tile's name may have a translated suffix; the tile is
                // gone when the computer left while the question is open.
                let name = window
                    .canvas_tile_of(&key)
                    .map_or_else(|| name.clone(), |t| t.name());
                title.set_text(&tr!("arrange-remove-title", name = name));
            }
        ));
        self.imp().remove_dialog_handle.replace(Some(handle));
        let buttons = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        buttons.set_homogeneous(true);
        buttons.set_margin_top(10);
        let cancel = gtk::Button::new();
        i18n::bind(&cancel, "label", "arrange-remove-cancel");
        cancel.connect_clicked(glib::clone!(
            #[weak]
            dialog,
            move |_| dialog.close()
        ));
        let remove = gtk::Button::new();
        i18n::bind(&remove, "label", "arrange-remove");
        remove.add_css_class("destructive-action");
        remove.connect_clicked(glib::clone!(
            #[weak(rename_to = window)]
            self,
            #[weak]
            dialog,
            move |_| {
                dialog.close();
                window.send(FrontendRequest::RemoveDevice { key: key.clone() });
            }
        ));
        buttons.append(&cancel);
        buttons.append(&remove);
        content.append(&buttons);
        // No title bar: the whole dialog can be dragged instead.
        let handle = gtk::WindowHandle::new();
        handle.set_child(Some(&content));
        dialog.set_content(Some(&handle));
        gtk::prelude::GtkWindowExt::set_focus(&dialog, Some(&cancel));
        dialog
    }

    // ---- Outgoing: requests and signals ----

    /// Install the receiver of every request the window wants sent to the
    /// daemon: `BecomeHost`, `ExitHost`, `Discover`, `JoinHost`,
    /// `DeclineHost`, `DisconnectFromHost`, `AllowDevice`, `IgnoreDevice`,
    /// `ArrangeDrop`, `ArrangeStep`, `RemoveDevice`, `IdentifyDevice` and
    /// `TakeOverHost`. Replaces any previous receiver.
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

    /// Apply one of the events V01–V07, V09, V10 and V13. Returns `false` (and does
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
            FrontendEvent::TakeOver(status) => self.set_takeover(*status),
            FrontendEvent::ArrangeRejected { .. } => self.arrange_rejected(),
            FrontendEvent::WallpaperPicture {
                fingerprint,
                picture,
            } => self.set_wallpaper_picture(fingerprint, picture.clone()),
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

    /// V09: whether this member can become the host.
    pub fn set_takeover(&self, status: TakeOverStatus) {
        self.imp().takeover.set(Some(status));
        self.refresh_takeover();
    }

    /// V10: a computer could not be moved in the direction asked for.
    pub fn arrange_rejected(&self) {
        self.add_toast(wrapping_toast_key("arrange-no-room"));
    }

    /// V13: the real wallpaper of the computer with this fingerprint, or
    /// `None` when there is none. The daemon also sends `None` for a computer
    /// that was removed and when this one stops being the host; dropping
    /// pictures without being told could lose one it does not send again.
    pub fn set_wallpaper_picture(&self, fingerprint: &str, picture: Option<Picture>) {
        let key = host_key(fingerprint);
        {
            let mut pictures = self.imp().pictures.borrow_mut();
            match picture {
                Some(picture) => pictures.insert(key, picture),
                None => pictures.remove(&key),
            };
        }
        self.refresh_pictures();
    }

    /// The daemon was restarted: it sends every picture it has again, and
    /// says nothing about those it does not have.
    pub(crate) fn forget_pictures(&self) {
        self.imp().pictures.borrow_mut().clear();
        self.refresh_pictures();
    }

    /// Key of this computer in `pictures`.
    fn own_key(&self) -> Option<String> {
        let identity = self.imp().identity.borrow();
        identity.as_ref().map(|i| host_key(&i.fingerprint))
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
            wallpaper: identity.as_ref().and_then(|i| i.wallpaper.clone()),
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
        self.refresh_pictures();
    }

    /// Give every tile its real wallpaper. Cheap when nothing changed: a
    /// tile ignores the picture it already has.
    fn refresh_pictures(&self) {
        let imp = self.imp();
        let pictures = imp.pictures.borrow();
        let own = self.own_key().and_then(|key| pictures.get(&key));
        for tile in [&imp.home_tile, &imp.member_tile] {
            tile.set_picture(own);
        }
        for item in imp.canvas.items() {
            let Some(tile) = self.canvas_tile_of(&item.key) else {
                continue;
            };
            tile.set_picture(match item.device() {
                None => own,
                Some(device) => device
                    .fingerprint
                    .as_deref()
                    .and_then(|fp| pictures.get(&host_key(fp))),
            });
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
            Some(addr) => tr!(
                "host-owner-line",
                name = o.name.clone(),
                addr = addr.to_string()
            ),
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
            None => {
                imp.member_hint.set_text("");
                imp.member_hint.set_visible(false);
            }
        }
    }

    fn refresh_takeover(&self) {
        let imp = self.imp();
        let view = takeover_view(imp.takeover.get());
        // A decision card needs the room in the fixed-size window, and
        // comes first.
        let shown = view.filter(|_| !imp.member_card_slot.get_visible());
        imp.takeover_box.set_visible(shown.is_some());
        let Some(view) = shown else { return };
        imp.takeover_button.set_sensitive(view.clickable);
        let line = view.line.map(|key| tr!(key));
        imp.takeover_status
            .set_text(line.as_deref().unwrap_or_default());
        imp.takeover_status.set_visible(line.is_some());
        let (add, remove) = if view.is_error {
            ("error", "dim-label")
        } else {
            ("dim-label", "error")
        };
        imp.takeover_status.add_css_class(add);
        imp.takeover_status.remove_css_class(remove);
    }

    fn refresh_devices(&self) {
        let imp = self.imp();
        // Computers waiting for approval or for the other side to accept
        // get no tile; the lists below the canvas show them (T15).
        imp.canvas
            .set_devices(imp.identity.borrow().as_ref(), &imp.devices.borrow());
        self.refresh_device_texts();
    }

    /// What the tiles, lists and counters show for the devices the canvas
    /// already has.
    fn refresh_device_texts(&self) {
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

        for item in imp.canvas.items() {
            let Some(tile) = self.canvas_tile_of(&item.key) else {
                continue;
            };
            let name = match item.device() {
                None => names[0].clone(),
                Some(d) => devices
                    .iter()
                    .position(|other| other.key == d.key)
                    .map(|idx| names[idx + 1].clone())
                    .unwrap_or_default(),
            };
            let (info, menu) = canvas_tile(&item, name);
            tile.set_info(&info);
            tile.set_menu(&menu);
        }
        self.refresh_pictures();
        if let Some(tile) = imp.canvas.host_tile() {
            imp.radar.set_anchor(&tile);
        }
        imp.arrange_hint.set_visible(devices.iter().any(on_canvas));

        self.refresh_waiting(&devices, &names);
        self.refresh_approvals(&devices, &names);
        // `get_visible`: `is_visible` is always false inside a hidden parent.
        imp.pending_scroller
            .set_visible(imp.approval_box.get_visible() || imp.waiting_list.get_visible());

        let n = connected_count(&devices);
        imp.connected_label
            .set_text(&tr!("host-connected-count", n = n));
        imp.radar.queue_draw();
        self.refresh_discovery();
    }

    /// The tiles of computers that have not accepted yet, below the canvas.
    fn refresh_waiting(&self, devices: &[TileData], names: &[String]) {
        let list = &self.imp().waiting_list;
        while let Some(child) = list.first_child() {
            list.remove(&child);
        }
        let waiting = waiting_below(devices);
        for idx in &waiting {
            let data = &devices[*idx];
            let tile = DeviceTile::new(TileVariant::Compact);
            tile.set_info(&TileInfo {
                seed: color_seed(data.fingerprint.as_deref(), data.handle, &data.name),
                name: names[idx + 1].clone(),
                subtitle: device_tile::subtitle(data.os, data.address),
                status: Some(data.status),
                wallpaper: data.wallpaper.clone(),
                ..TileInfo::default()
            });
            list.insert(&tile, -1);
        }
        // Empty columns would push the tiles off centre.
        list.set_max_children_per_line(waiting.len().clamp(1, 4) as u32);
        list.set_visible(!waiting.is_empty());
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
            JoinPrompt::Confirm {
                fingerprint,
                handed_over,
            } => Some(self.confirm_card(&fingerprint, handed_over)),
            JoinPrompt::Reconnect { fingerprint } => Some(self.reconnect_card(&fingerprint)),
        };
        // The big tile makes room for the card in the fixed-size window.
        self.set_hero_visible(card.is_none());
        if let Some(card) = card {
            slot.append(&card);
            slot.set_visible(true);
        }
        self.refresh_takeover();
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

    /// "“X” wants to control this computer. Join it instead?", or, after a
    /// hand-over, "The host has handed over to “X”. Join it?"
    fn confirm_card(&self, fingerprint: &str, handed_over: bool) -> gtk::Box {
        let card = self.card();
        let name = self.host_name(fingerprint);
        card.append(&Self::prompt_label(&tr!(
            confirm_prompt_key(handed_over),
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

    /// The canvas, for the examples that drive a drag or a zoom.
    #[doc(hidden)]
    pub fn arrangement_canvas(&self) -> ArrangementCanvas {
        self.imp().canvas.get()
    }

    /// Open the menu of the tile with this key once the window is shown.
    #[doc(hidden)]
    pub fn popup_device_menu_when_shown(&self, key: &str) {
        let Some(tile) = self.canvas_tile_of(key) else {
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

/// What the tile of `item` shows and offers; `name` is already told apart
/// from other computers with the same name.
fn canvas_tile(item: &CanvasItem, name: String) -> (TileInfo, TileMenu) {
    match &item.entry {
        // The host can be moved like any other, but not removed.
        CanvasEntry::Host(local) => {
            let local = local.as_ref();
            (
                TileInfo {
                    seed: color_seed(local.map(|i| i.fingerprint.as_str()), None, &name),
                    subtitle: device_tile::subtitle(
                        local.map(|i| i.os),
                        local.and_then(|i| i.address),
                    ),
                    name,
                    is_host: true,
                    wallpaper: local.and_then(|i| i.wallpaper.clone()),
                    ..TileInfo::default()
                },
                TileMenu {
                    key: item.key.clone(),
                    identify: false,
                    details: false,
                    remove: false,
                },
            )
        }
        CanvasEntry::Device(data) => (
            TileInfo {
                seed: color_seed(data.fingerprint.as_deref(), data.handle, &data.name),
                name,
                subtitle: device_tile::subtitle(data.os, data.address),
                status: Some(data.status),
                is_host: false,
                wallpaper: data.wallpaper.clone(),
                unreachable: item.is_unreachable(),
                cell: Some(item.cell),
            },
            TileMenu {
                key: item.key.clone(),
                identify: data.group,
                details: data.handle.is_some(),
                // The daemon ignores Q11 for a connection without a
                // fingerprint (it is deleted in the settings window).
                remove: data.fingerprint.is_some(),
            },
        ),
    }
}

/// Text key of the question on a confirm card.
fn confirm_prompt_key(handed_over: bool) -> &'static str {
    if handed_over {
        "follow-host-prompt"
    } else {
        "stranger-host-prompt"
    }
}

/// A toast whose text wraps instead of ending in an ellipsis. `markup` is
/// Pango markup, like the title of a plain `adw::Toast`; callers escape
/// plain text first.
pub(crate) fn wrapping_toast(markup: &str) -> adw::Toast {
    let label = wrapping_toast_label();
    label.set_markup(markup);
    toast_with_label(markup, &label)
}

/// Like `wrapping_toast`, but the plain text follows the interface
/// language through the translation `key`.
pub(crate) fn wrapping_toast_key(key: &'static str) -> adw::Toast {
    let label = wrapping_toast_label();
    i18n::bind(&label, "label", key);
    // Only shown by libadwaita versions without `custom-title`.
    let title = glib::markup_escape_text(&roamkey_i18n::translate(key, None));
    toast_with_label(&title, &label)
}

fn wrapping_toast_label() -> gtk::Label {
    let label = gtk::Label::new(None);
    label.set_wrap(true);
    label.set_wrap_mode(gtk::pango::WrapMode::WordChar);
    // Text that fits stays on one line (natural size is the unwrapped
    // size); the cap keeps long text from asking for more width than the
    // toast can give, which made the wrapped height come out too small.
    label.set_natural_wrap_mode(gtk::NaturalWrapMode::None);
    label.set_max_width_chars(36);
    label.set_xalign(0.0);
    label.add_css_class("heading");
    label.set_justify(gtk::Justification::Left);
    label
}

fn toast_with_label(title: &str, label: &gtk::Label) -> adw::Toast {
    // `custom-title` needs libadwaita 1.2, but the crate binding is built
    // for 1.1, so set the property by name and fall back to the plain title.
    let toast = adw::Toast::new(title);
    if toast.find_property("custom-title").is_some() {
        toast.set_property("custom-title", label);
    }
    toast
}

#[cfg(test)]
mod tests {
    use super::*;
    use roamkey_ipc::{DeviceOs, arrangement::Cell as GridCell};

    fn ip(s: &str) -> Option<IpAddr> {
        Some(s.parse().unwrap())
    }

    fn tile(key: &str, cell: Option<(i32, i32)>, status: DeviceStatus) -> TileData {
        TileData {
            key: key.into(),
            handle: Some(1),
            fingerprint: None,
            name: format!("sample-{key}"),
            os: Some(DeviceOs::Macos),
            address: ip("192.0.2.10"),
            status,
            cell: cell.map(|(x, y)| GridCell::new(x, y)),
            wallpaper: None,
            reachable: true,
            group: true,
        }
    }

    #[test]
    fn confirm_card_text_depends_on_how_the_host_came_about() {
        assert_eq!(confirm_prompt_key(false), "stranger-host-prompt");
        assert_eq!(confirm_prompt_key(true), "follow-host-prompt");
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
    fn computers_without_a_cell_are_listed_below_the_canvas() {
        let tiles = vec![
            tile("a", Some((1, 0)), DeviceStatus::Connected),
            tile("b", None, DeviceStatus::WaitingApproval),
            tile("c", None, DeviceStatus::WaitingConfirm),
            tile("d", Some((2, 0)), DeviceStatus::Offline),
            tile("e", None, DeviceStatus::WaitingApproval),
        ];
        assert_eq!(awaiting_approval(&tiles), vec![1, 4]);
        assert_eq!(waiting_below(&tiles), vec![2]);
        // Nobody is lost and nobody shown twice.
        let on = tiles.iter().filter(|t| on_canvas(t)).count();
        assert_eq!(on + 2 + 1, tiles.len());
    }

    #[test]
    fn canvas_tiles_offer_what_applies() {
        let mut data = tile("b", Some((2, -1)), DeviceStatus::Connected);
        data.fingerprint = Some("sample-fingerprint".into());
        let item = |data: &TileData| CanvasItem {
            key: "b".into(),
            cell: GridCell::new(2, -1),
            entry: CanvasEntry::Device(data.clone()),
        };
        let (info, menu) = canvas_tile(&item(&data), "sample-b (.10)".into());
        assert_eq!(info.name, "sample-b (.10)");
        assert_eq!(info.cell, Some(GridCell::new(2, -1)));
        assert!(!info.unreachable && !info.is_host);
        assert!(menu.identify && menu.details && menu.remove);
        // An older version behind an offline computer.
        data.group = false;
        data.reachable = false;
        let (info, menu) = canvas_tile(&item(&data), String::new());
        assert!(info.unreachable && !menu.identify && menu.remove);
        // A legacy manual connection has no fingerprint: not removable here.
        data.fingerprint = None;
        let (_, menu) = canvas_tile(&item(&data), String::new());
        assert!(!menu.remove);

        let host = CanvasItem {
            key: "h".into(),
            cell: GridCell::ORIGIN,
            entry: CanvasEntry::Host(None),
        };
        let (info, menu) = canvas_tile(&host, "sample-h".into());
        assert!(info.is_host && info.status.is_none());
        assert!(!menu.identify && !menu.details && !menu.remove);
    }

    #[test]
    fn takeover_view_covers_every_status() {
        use TakeOverStatus::*;
        assert_eq!(takeover_view(None), None);
        assert_eq!(
            takeover_view(Some(Unavailable(TakeOverBlock::NotMember))),
            None
        );
        for (status, clickable, line, is_error) in [
            (Available, true, None, false),
            (
                Unavailable(TakeOverBlock::HostOffline),
                false,
                Some("takeover-host-offline"),
                false,
            ),
            (
                Unavailable(TakeOverBlock::HostTooOld),
                false,
                Some("takeover-host-too-old"),
                false,
            ),
            (
                Unavailable(TakeOverBlock::Busy),
                false,
                Some("takeover-busy"),
                false,
            ),
            (InProgress, false, Some("takeover-in-progress"), false),
            (
                Failed(TakeOverFailure::NoAnswer),
                true,
                Some("takeover-failed-no-answer"),
                true,
            ),
            (
                Failed(TakeOverFailure::Denied),
                true,
                Some("takeover-failed-denied"),
                true,
            ),
        ] {
            assert_eq!(
                takeover_view(Some(status)),
                Some(TakeOverView {
                    clickable,
                    line,
                    is_error
                })
            );
        }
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
        for lang in [Language::En, Language::ZhHans] {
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
    fn connected_count_counts_only_connected() {
        let tiles = vec![
            tile("a", Some((1, 0)), DeviceStatus::Connected),
            tile("b", Some((-1, 0)), DeviceStatus::Offline),
            tile("c", Some((0, -1)), DeviceStatus::Connected),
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
