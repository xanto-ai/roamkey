//! A computer drawn as a coloured tile: name, "OS · address", a status
//! dot with text, and (for other computers) a menu to move it to another
//! side of the host or open its details.
//!
//! The colour is derived from the computer's certificate fingerprint so a
//! computer keeps its colour across restarts and address changes.

use std::{cell::RefCell, net::IpAddr, sync::OnceLock};

use gtk::{
    gdk, gio, glib, glib::subclass::Signal, graphene, gsk, prelude::*, subclass::prelude::*,
};
use roamkey_ipc::{DeviceOs, DeviceStatus, Position};

use crate::i18n::tr;

/// Sides in the order the menu lists them.
pub const MENU_SIDES: [Position; 4] = [
    Position::Left,
    Position::Right,
    Position::Top,
    Position::Bottom,
];

/// Stable identifier of a side, used as the menu action target.
pub fn side_id(side: Position) -> &'static str {
    match side {
        Position::Left => "left",
        Position::Right => "right",
        Position::Top => "top",
        Position::Bottom => "bottom",
    }
}

fn side_from_id(id: &str) -> Option<Position> {
    MENU_SIDES.into_iter().find(|s| side_id(*s) == id)
}

/// Text key of the "Move to …" menu item for `side`.
pub fn move_text_key(side: Position) -> &'static str {
    match side {
        Position::Left => "host-move-left",
        Position::Right => "host-move-right",
        Position::Top => "host-move-top",
        Position::Bottom => "host-move-bottom",
    }
}

/// Text key of the status line under a tile.
pub fn status_text_key(status: DeviceStatus) -> &'static str {
    match status {
        DeviceStatus::Connected => "device-status-connected",
        DeviceStatus::Connecting => "device-status-connecting",
        DeviceStatus::Offline => "device-status-offline",
        DeviceStatus::Disconnected => "device-status-disconnected",
        DeviceStatus::WaitingArrangement => "device-status-waiting-arrangement",
        DeviceStatus::WaitingConfirm => "device-status-waiting-confirm",
        DeviceStatus::WaitingApproval => "device-status-waiting-approval",
    }
}

/// CSS class of the status dot (see `style.css`).
pub fn status_css_class(status: DeviceStatus) -> &'static str {
    match status {
        DeviceStatus::Connected => "status-ok",
        DeviceStatus::Connecting => "status-busy",
        DeviceStatus::Offline => "status-off",
        DeviceStatus::Disconnected => "status-alert",
        DeviceStatus::WaitingArrangement
        | DeviceStatus::WaitingConfirm
        | DeviceStatus::WaitingApproval => "status-wait",
    }
}

/// All status dot classes, so a dot can be switched between them.
pub const STATUS_CSS_CLASSES: [&str; 5] = [
    "status-ok",
    "status-busy",
    "status-off",
    "status-alert",
    "status-wait",
];

/// Whether a tile in this state is drawn faded (not usable right now).
pub fn status_is_dimmed(status: DeviceStatus) -> bool {
    matches!(
        status,
        DeviceStatus::Offline
            | DeviceStatus::Disconnected
            | DeviceStatus::WaitingConfirm
            | DeviceStatus::WaitingApproval
    )
}

pub fn os_text_key(os: DeviceOs) -> &'static str {
    match os {
        DeviceOs::Macos => "os-macos",
        DeviceOs::Windows => "os-windows",
        DeviceOs::Linux => "os-linux",
    }
}

/// "macOS · 192.0.2.10", or whichever half is known.
pub fn subtitle(os: Option<DeviceOs>, address: Option<IpAddr>) -> String {
    let os = os.map(|os| tr!(os_text_key(os)));
    let address = address.map(|a| a.to_string());
    match (os, address) {
        (Some(os), Some(addr)) => format!("{os} · {addr}"),
        (Some(s), None) | (None, Some(s)) => s,
        (None, None) => String::new(),
    }
}

/// What a tile's colour is derived from: the fingerprint when known,
/// otherwise the connection handle, otherwise the name.
pub fn color_seed(fingerprint: Option<&str>, handle: Option<u64>, name: &str) -> String {
    if let Some(fp) = fingerprint.map(str::trim).filter(|fp| !fp.is_empty()) {
        return roamkey_ipc::group::normalize_fingerprint(fp).unwrap_or_else(|| fp.to_lowercase());
    }
    match handle {
        Some(h) => format!("handle:{h}"),
        None => format!("name:{name}"),
    }
}

/// 64-bit FNV-1a: stable across runs and platforms, unlike `std`'s hasher.
fn fnv1a(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |hash, b| {
        (hash ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

/// SplitMix64 finaliser: spreads FNV's output over all 64 bits so that
/// hue and gradient direction come from independent-looking bits.
fn mix(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

/// sRGB colour, components in 0..=1.
pub type Rgb = [f32; 3];

fn hsl_to_rgb(h: f32, s: f32, l: f32) -> Rgb {
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let hp = h.rem_euclid(360.0) / 60.0;
    let x = c * (1.0 - (hp % 2.0 - 1.0).abs());
    let (r, g, b) = match hp as u32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let m = l - c / 2.0;
    [r + m, g + m, b + m]
}

fn relative_luminance(rgb: Rgb) -> f32 {
    let lin = |c: f32| {
        if c <= 0.039_28 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * lin(rgb[0]) + 0.7152 * lin(rgb[1]) + 0.0722 * lin(rgb[2])
}

/// WCAG contrast ratio of white text on `rgb`.
pub fn contrast_with_white(rgb: Rgb) -> f32 {
    1.05 / (relative_luminance(rgb) + 0.05)
}

/// Minimum contrast of white text on the lighter end of the gradient.
pub const MIN_CONTRAST: f32 = 4.5;

/// Gradient (top-left, bottom-right) for a tile. Same seed, same colours;
/// white text on either end reaches [`MIN_CONTRAST`].
pub fn tile_colors(seed: &str) -> (Rgb, Rgb) {
    let hash = mix(fnv1a(seed));
    let hue = (hash % 360) as f32;
    // An independent bit decides which way the gradient turns, so two
    // seeds with a similar base hue still look different.
    let turn = if (hash >> 40) & 1 == 0 { 38.0 } else { -38.0 };
    // And another one picks a lighter or deeper shade.
    let shade = if (hash >> 41) & 1 == 0 { 0.0 } else { 0.10 };
    let start = readable(hue, 0.62, 0.50 - shade);
    let end = readable(hue + turn, 0.56, 0.38 - shade);
    (start, end)
}

/// `hsl(hue, saturation, light)`, darkened until white text on it
/// reaches [`MIN_CONTRAST`].
fn readable(hue: f32, saturation: f32, mut light: f32) -> Rgb {
    let mut rgb = hsl_to_rgb(hue, saturation, light);
    while contrast_with_white(rgb) < MIN_CONTRAST && light > 0.1 {
        light -= 0.01;
        rgb = hsl_to_rgb(hue, saturation, light);
    }
    rgb
}

fn rgba(rgb: Rgb, alpha: f32) -> gdk::RGBA {
    gdk::RGBA::new(rgb[0], rgb[1], rgb[2], alpha)
}

/// Size of a tile on the host canvas; empty sides keep this size too.
pub const GRID_TILE_SIZE: (i32, i32) = (184, 104);

/// Size and layout of a tile.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TileVariant {
    /// Big tile without text, at the top of the home and member screens.
    Hero,
    /// A computer on the host canvas.
    #[default]
    Grid,
    /// Small tile in the "waiting to be arranged" list.
    Compact,
    /// Colour chip next to a host's name in the "choose a host" card.
    Swatch,
}

impl TileVariant {
    fn size(self) -> (i32, i32) {
        match self {
            TileVariant::Hero => (196, 122),
            TileVariant::Grid => GRID_TILE_SIZE,
            TileVariant::Compact => (184, 56),
            TileVariant::Swatch => (12, 30),
        }
    }

    fn radius(self) -> f32 {
        match self {
            TileVariant::Hero => 16.0,
            TileVariant::Grid => 12.0,
            TileVariant::Compact => 10.0,
            TileVariant::Swatch => 4.0,
        }
    }

    fn css_class(self) -> &'static str {
        match self {
            TileVariant::Hero => "hero",
            TileVariant::Grid => "grid",
            TileVariant::Compact => "compact",
            TileVariant::Swatch => "swatch",
        }
    }
}

/// Everything a tile shows.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TileInfo {
    /// Colour seed, see [`color_seed`].
    pub seed: String,
    pub name: String,
    /// "OS · address", see [`subtitle`].
    pub subtitle: String,
    /// `None` hides the status dot and text (the host's own tile).
    pub status: Option<DeviceStatus>,
    /// Draws the white top bar and the "Host" badge.
    pub is_host: bool,
}

mod imp {
    use std::cell::Cell;

    use super::*;

    #[derive(Default)]
    pub struct DeviceTile {
        pub variant: Cell<TileVariant>,
        pub info: RefCell<TileInfo>,
        pub content: RefCell<Option<gtk::Box>>,
        pub name: gtk::Label,
        pub subtitle: gtk::Label,
        pub badge: gtk::Label,
        pub dot: gtk::Box,
        pub status: gtk::Label,
        pub actions: gio::SimpleActionGroup,
        pub popover: RefCell<Option<gtk::PopoverMenu>>,
        pub has_menu: Cell<bool>,
        pub move_action: RefCell<Option<gio::SimpleAction>>,
        pub details_action: RefCell<Option<gio::SimpleAction>>,
        pub movable: RefCell<Vec<Position>>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for DeviceTile {
        const NAME: &'static str = "RoamKeyDeviceTile";
        type Type = super::DeviceTile;
        type ParentType = gtk::Widget;

        fn class_init(klass: &mut Self::Class) {
            klass.set_layout_manager_type::<gtk::BinLayout>();
            klass.set_css_name("devicetile");
        }
    }

    impl ObjectImpl for DeviceTile {
        fn signals() -> &'static [Signal] {
            static SIGNALS: OnceLock<Vec<Signal>> = OnceLock::new();
            SIGNALS.get_or_init(|| {
                vec![
                    // Payload: side id ("left", "right", "top", "bottom").
                    Signal::builder("move-to")
                        .param_types([String::static_type()])
                        .build(),
                    Signal::builder("details").build(),
                ]
            })
        }

        fn constructed(&self) {
            self.parent_constructed();
            let obj = self.obj();
            obj.add_css_class("device-tile");
            obj.set_overflow(gtk::Overflow::Hidden);

            for label in [&self.name, &self.subtitle, &self.status] {
                label.set_ellipsize(gtk::pango::EllipsizeMode::End);
                label.set_single_line_mode(true);
            }
            // The tile's size request sets the width; long names must
            // not widen it.
            for label in [&self.name, &self.subtitle] {
                label.set_max_width_chars(1);
                label.set_hexpand(true);
            }
            // Keep the end visible: it carries the address suffix that
            // tells two computers with the same name apart.
            self.name.set_ellipsize(gtk::pango::EllipsizeMode::Middle);
            self.name.add_css_class("tile-name");
            self.subtitle.add_css_class("tile-subtitle");
            self.status.add_css_class("tile-status");
            self.badge.add_css_class("host-badge");
            self.badge.set_valign(gtk::Align::Center);
            self.dot.add_css_class("status-dot");
            self.dot.set_valign(gtk::Align::Center);

            let move_action = gio::SimpleAction::new("move", Some(glib::VariantTy::STRING));
            move_action.connect_activate(glib::clone!(
                #[weak]
                obj,
                move |_, target| {
                    if let Some(side) = target.and_then(|t| t.str()) {
                        obj.emit_by_name::<()>("move-to", &[&side.to_owned()]);
                    }
                }
            ));
            let details_action = gio::SimpleAction::new("details", None);
            details_action.connect_activate(glib::clone!(
                #[weak]
                obj,
                move |_, _| obj.emit_by_name::<()>("details", &[])
            ));
            self.actions.add_action(&move_action);
            self.actions.add_action(&details_action);
            obj.insert_action_group("tile", Some(&self.actions));
            self.move_action.replace(Some(move_action));
            self.details_action.replace(Some(details_action));
            obj.set_variant(TileVariant::default());
        }

        fn dispose(&self) {
            if let Some(popover) = self.popover.take() {
                popover.unparent();
            }
            if let Some(content) = self.content.take() {
                content.unparent();
            }
        }
    }

    impl WidgetImpl for DeviceTile {
        fn snapshot(&self, snapshot: &gtk::Snapshot) {
            let obj = self.obj();
            let (w, h) = (obj.width() as f32, obj.height() as f32);
            if w > 0.0 && h > 0.0 {
                let info = self.info.borrow();
                let variant = self.variant.get();
                let rect = graphene::Rect::new(0.0, 0.0, w, h);
                let rounded = gsk::RoundedRect::from_rect(rect, variant.radius());
                let (start, end) = tile_colors(&info.seed);
                snapshot.push_rounded_clip(&rounded);
                snapshot.append_linear_gradient(
                    &rect,
                    &graphene::Point::new(0.0, 0.0),
                    &graphene::Point::new(w, h),
                    &[
                        gsk::ColorStop::new(0.0, rgba(start, 1.0)),
                        gsk::ColorStop::new(1.0, rgba(end, 1.0)),
                    ],
                );
                // Soft highlight in the top-left corner.
                snapshot.append_linear_gradient(
                    &rect,
                    &graphene::Point::new(0.0, 0.0),
                    &graphene::Point::new(w * 0.6, h),
                    &[
                        gsk::ColorStop::new(0.0, gdk::RGBA::new(1.0, 1.0, 1.0, 0.16)),
                        gsk::ColorStop::new(1.0, gdk::RGBA::new(1.0, 1.0, 1.0, 0.0)),
                    ],
                );
                if info.is_host && variant != TileVariant::Hero {
                    snapshot.append_color(
                        &gdk::RGBA::new(1.0, 1.0, 1.0, 0.92),
                        &graphene::Rect::new(0.0, 0.0, w, 5.0),
                    );
                }
                snapshot.pop();
                snapshot.append_border(
                    &rounded,
                    &[1.0; 4],
                    &[gdk::RGBA::new(1.0, 1.0, 1.0, 0.14); 4],
                );
            }
            self.parent_snapshot(snapshot);
        }
    }
}

glib::wrapper! {
    pub struct DeviceTile(ObjectSubclass<imp::DeviceTile>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl Default for DeviceTile {
    fn default() -> Self {
        Self::new(TileVariant::Grid)
    }
}

impl DeviceTile {
    pub fn new(variant: TileVariant) -> Self {
        let tile: Self = glib::Object::new();
        tile.set_variant(variant);
        tile
    }

    /// Rebuild the inner layout for `variant`. Templates create tiles with
    /// the default (grid) variant and switch here.
    pub fn set_variant(&self, variant: TileVariant) {
        let imp = self.imp();
        if let Some(old) = imp.content.take() {
            // Detach the reusable labels before dropping the old layout.
            for w in [
                imp.name.upcast_ref::<gtk::Widget>(),
                imp.subtitle.upcast_ref(),
                imp.badge.upcast_ref(),
                imp.dot.upcast_ref(),
                imp.status.upcast_ref(),
            ] {
                if let Some(parent) = w.parent().and_downcast::<gtk::Box>() {
                    parent.remove(w);
                }
            }
            old.unparent();
        }
        self.remove_css_class(imp.variant.get().css_class());
        imp.variant.set(variant);
        self.add_css_class(variant.css_class());
        let (w, h) = variant.size();
        self.set_size_request(w, h);

        let content = gtk::Box::new(gtk::Orientation::Vertical, 2);
        content.add_css_class("tile-content");
        let status_row = gtk::Box::new(gtk::Orientation::Horizontal, 5);
        match variant {
            TileVariant::Hero | TileVariant::Swatch => {}
            TileVariant::Grid => {
                imp.name.set_xalign(0.5);
                imp.subtitle.set_xalign(0.5);
                let top = gtk::Box::new(gtk::Orientation::Vertical, 0);
                top.set_vexpand(true);
                content.append(&top);
                content.append(&imp.name);
                content.append(&imp.subtitle);
                let bottom = gtk::Box::new(gtk::Orientation::Vertical, 0);
                bottom.set_vexpand(true);
                content.append(&bottom);
                status_row.append(&imp.badge);
                let spacer = gtk::Box::new(gtk::Orientation::Horizontal, 0);
                spacer.set_hexpand(true);
                status_row.append(&spacer);
                status_row.append(&imp.dot);
                status_row.append(&imp.status);
                content.append(&status_row);
            }
            TileVariant::Compact => {
                imp.name.set_xalign(0.0);
                content.set_valign(gtk::Align::Center);
                content.append(&imp.name);
                status_row.append(&imp.dot);
                status_row.append(&imp.status);
                content.append(&status_row);
            }
        }
        content.set_parent(self);
        imp.content.replace(Some(content));
        let info = imp.info.borrow().clone();
        self.apply_info(&info);
    }

    pub fn variant(&self) -> TileVariant {
        self.imp().variant.get()
    }

    pub fn set_info(&self, info: &TileInfo) {
        if *self.imp().info.borrow() == *info {
            return;
        }
        self.imp().info.replace(info.clone());
        self.apply_info(info);
        self.queue_draw();
    }

    fn apply_info(&self, info: &TileInfo) {
        let imp = self.imp();
        imp.name.set_text(&info.name);
        imp.subtitle.set_text(&info.subtitle);
        imp.subtitle.set_visible(!info.subtitle.is_empty());
        imp.badge.set_text(&tr!("host-badge"));
        imp.badge.set_visible(info.is_host);
        for class in STATUS_CSS_CLASSES {
            imp.dot.remove_css_class(class);
        }
        match info.status {
            Some(status) => {
                imp.dot.add_css_class(status_css_class(status));
                imp.status.set_text(&tr!(status_text_key(status)));
                imp.dot.set_visible(true);
                imp.status.set_visible(true);
            }
            None => {
                imp.dot.set_visible(false);
                imp.status.set_visible(false);
            }
        }
        let dimmed = info.status.is_some_and(status_is_dimmed);
        if dimmed {
            self.add_css_class("dimmed");
        } else {
            self.remove_css_class("dimmed");
        }
        let mut tooltip = info.name.clone();
        if !info.subtitle.is_empty() {
            tooltip.push('\n');
            tooltip.push_str(&info.subtitle);
        }
        self.set_tooltip_text((!tooltip.is_empty()).then_some(tooltip.as_str()));
    }

    /// Give the tile its menu. `movable` lists the sides that can be
    /// chosen; `details` enables "Details…". Without a connection handle
    /// pass nothing: the menu still opens but every item is disabled.
    pub fn set_menu(&self, movable: &[Position], details: bool) {
        let imp = self.imp();
        if !imp.has_menu.replace(true) {
            self.install_menu();
        }
        *imp.movable.borrow_mut() = movable.to_vec();
        if let Some(action) = imp.move_action.borrow().as_ref() {
            action.set_enabled(!movable.is_empty());
        }
        if let Some(action) = imp.details_action.borrow().as_ref() {
            action.set_enabled(details);
        }
        self.rebuild_menu_model();
    }

    fn rebuild_menu_model(&self) {
        let imp = self.imp();
        let movable = imp.movable.borrow();
        let sides = gio::Menu::new();
        for side in MENU_SIDES {
            // Sides that cannot be chosen get an action that is never
            // enabled, which greys the item out.
            let action = if movable.contains(&side) {
                "tile.move"
            } else {
                "tile.unavailable"
            };
            let item = gio::MenuItem::new(Some(&tr!(move_text_key(side))), None);
            item.set_action_and_target_value(Some(action), Some(&side_id(side).to_variant()));
            sides.append_item(&item);
        }
        let menu = gio::Menu::new();
        menu.append_section(None, &sides);
        let more = gio::Menu::new();
        more.append(Some(&tr!("host-details")), Some("tile.details"));
        menu.append_section(None, &more);
        if let Some(popover) = imp.popover.borrow().as_ref() {
            popover.set_menu_model(Some(&menu));
        }
    }

    fn install_menu(&self) {
        let imp = self.imp();
        let unavailable = gio::SimpleAction::new("unavailable", Some(glib::VariantTy::STRING));
        unavailable.set_enabled(false);
        imp.actions.add_action(&unavailable);

        let popover = gtk::PopoverMenu::from_model(None::<&gio::MenuModel>);
        popover.set_parent(self);
        popover.set_has_arrow(true);
        popover.set_position(gtk::PositionType::Bottom);
        imp.popover.replace(Some(popover));

        self.set_focusable(true);
        self.set_cursor_from_name(Some("pointer"));
        self.add_css_class("has-menu");
        let click = gtk::GestureClick::new();
        click.set_button(0);
        click.connect_released(glib::clone!(
            #[weak(rename_to = tile)]
            self,
            move |gesture, _, _, _| {
                gesture.set_state(gtk::EventSequenceState::Claimed);
                tile.popup_menu();
            }
        ));
        self.add_controller(click);
        let keys = gtk::EventControllerKey::new();
        keys.connect_key_pressed(glib::clone!(
            #[weak(rename_to = tile)]
            self,
            #[upgrade_or]
            glib::Propagation::Proceed,
            move |_, key, _, _| {
                if matches!(
                    key,
                    gdk::Key::Return | gdk::Key::KP_Enter | gdk::Key::space | gdk::Key::Menu
                ) {
                    tile.popup_menu();
                    glib::Propagation::Stop
                } else {
                    glib::Propagation::Proceed
                }
            }
        ));
        self.add_controller(keys);
    }

    /// Open the tile's menu, if it has one.
    pub fn popup_menu(&self) {
        if let Some(popover) = self.imp().popover.borrow().as_ref() {
            popover.popup();
        }
    }

    pub fn connect_move_to<F: Fn(&Self, Position) + 'static>(&self, f: F) -> glib::SignalHandlerId {
        self.connect_closure(
            "move-to",
            false,
            glib::closure_local!(move |tile: &Self, side: String| {
                if let Some(side) = side_from_id(&side) {
                    f(tile, side);
                }
            }),
        )
    }

    pub fn connect_details<F: Fn(&Self) + 'static>(&self, f: F) -> glib::SignalHandlerId {
        self.connect_closure(
            "details",
            false,
            glib::closure_local!(move |tile: &Self| f(tile)),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::{Language, translate_in};

    const FP_A: &str = "a7:42:1c:e9:5b:03:f8:6d:92:b4:17:c0:3e:a5:48:d1:6f:2b:90:e3:c7:58:0a:14:bd:66:f1:29:83:4e:d7:c5";

    #[test]
    fn colour_is_stable_for_a_fingerprint() {
        let seed = color_seed(Some(FP_A), Some(3), "sample-studio");
        assert_eq!(tile_colors(&seed), tile_colors(&seed));
        // Case, whitespace, handle and name do not change the colour.
        let upper = color_seed(Some(&format!(" {} ", FP_A.to_uppercase())), None, "other");
        assert_eq!(seed, upper);
        assert_eq!(tile_colors(&seed), tile_colors(&upper));
        // Pinned value: a change here would recolour every user's tiles.
        assert_eq!(fnv1a("abc"), 0xe71f_a219_0541_574b);
    }

    #[test]
    fn seed_falls_back_to_handle_then_name() {
        assert_eq!(color_seed(None, Some(7), "x"), "handle:7");
        assert_eq!(color_seed(Some("  "), None, "sample-pc"), "name:sample-pc");
        assert_ne!(
            color_seed(None, Some(7), "x"),
            color_seed(None, Some(8), "x")
        );
    }

    fn hue_distance(a: Rgb, b: Rgb) -> f32 {
        a.iter().zip(b.iter()).map(|(x, y)| (x - y).abs()).sum()
    }

    /// The fingerprints used by `examples/ui_snapshot.rs`.
    const SNAPSHOT_FPS: [&str; 8] = [
        FP_A,
        "18:24:e4:22:77:78:43:1b:63:87:6f:36:4c:de:09:c8:8c:5f:25:5a:dc:5f:d0:4b:74:77:00:12:9e:54:24:71",
        "a0:4c:97:49:34:29:fe:e0:86:bf:8d:90:5a:9e:c5:d6:f6:58:58:d9:c0:30:19:27:d3:8c:20:20:e5:68:dd:46",
        "fe:44:7c:2f:06:54:5f:2c:51:97:0a:af:d0:ac:18:d9:f2:4e:eb:8e:ac:1c:61:d8:22:56:ab:a7:37:57:d0:df",
        "d7:ae:f5:45:b0:bf:83:85:98:a2:57:34:f9:5f:3f:a6:ee:13:30:76:f9:64:ec:c9:71:fe:c0:b9:ac:c0:cf:fb",
        "d1:11:22:c4:a6:f7:b2:64:6d:0e:6e:40:5a:5d:f7:52:07:76:d0:b3:68:35:65:fe:5b:3c:d5:f1:f5:d4:1a:b1",
        "9c:4c:c3:5a:bc:b3:67:48:6f:cf:5e:fc:57:65:b6:b4:6a:7f:98:6c:aa:2a:25:75:c3:96:43:b7:f3:82:d1:68",
        "39:25:db:bd:66:0f:39:7f:82:06:ee:c7:23:e0:44:83:59:50:cf:b1:99:94:ca:6d:84:b5:77:62:1c:e4:26:0c",
    ];

    fn colour_distance(a: (Rgb, Rgb), b: (Rgb, Rgb)) -> f32 {
        hue_distance(a.0, b.0) + hue_distance(a.1, b.1)
    }

    #[test]
    fn snapshot_fingerprints_get_clearly_different_colours() {
        let colours: Vec<_> = SNAPSHOT_FPS.iter().map(|s| tile_colors(s)).collect();
        for i in 0..colours.len() {
            for j in i + 1..colours.len() {
                let d = colour_distance(colours[i], colours[j]);
                assert!(d > 0.4, "{i} vs {j}: too close ({d})");
            }
        }
    }

    #[test]
    fn near_identical_colours_are_rare() {
        // Colours come from a hash, so two computers can occasionally look
        // alike; keep that below 2% of pairs.
        let colours: Vec<_> = (0..300).map(|n| tile_colors(&format!("fp-{n}"))).collect();
        let mut close = 0;
        let mut pairs = 0;
        for i in 0..colours.len() {
            for j in i + 1..colours.len() {
                pairs += 1;
                if colour_distance(colours[i], colours[j]) < 0.15 {
                    close += 1;
                }
            }
        }
        assert!(close * 50 < pairs, "{close} of {pairs} pairs look alike");
    }

    #[test]
    fn white_text_is_readable_on_every_hue() {
        for n in 0..2000u32 {
            let (start, end) = tile_colors(&format!("seed-{n}"));
            assert!(contrast_with_white(start) >= MIN_CONTRAST, "seed-{n} start");
            assert!(contrast_with_white(end) >= MIN_CONTRAST, "seed-{n} end");
        }
    }

    #[test]
    fn every_status_has_text_and_a_dot_style() {
        use DeviceStatus::*;
        for status in [
            Connected,
            Connecting,
            Offline,
            Disconnected,
            WaitingArrangement,
            WaitingConfirm,
            WaitingApproval,
        ] {
            let key = status_text_key(status);
            for lang in [Language::En, Language::ZhCn] {
                assert_ne!(translate_in(lang, key, None), key, "{key} missing");
            }
            assert!(STATUS_CSS_CLASSES.contains(&status_css_class(status)));
        }
        assert_eq!(
            translate_in(Language::ZhCn, status_text_key(Connected), None),
            "已连接"
        );
        assert_eq!(
            translate_in(Language::ZhCn, status_text_key(WaitingConfirm), None),
            "等待对方确认"
        );
        assert_eq!(
            translate_in(Language::ZhCn, status_text_key(WaitingApproval), None),
            "等待你允许"
        );
        assert_eq!(
            status_css_class(WaitingApproval),
            status_css_class(WaitingConfirm)
        );
        assert_eq!(
            status_is_dimmed(WaitingApproval),
            status_is_dimmed(WaitingConfirm)
        );
        assert!(!status_is_dimmed(Connected));
        assert!(status_is_dimmed(Offline));
    }

    #[test]
    fn side_ids_round_trip_and_menu_texts_exist() {
        for side in MENU_SIDES {
            assert_eq!(side_from_id(side_id(side)), Some(side));
            let key = move_text_key(side);
            assert_ne!(translate_in(Language::En, key, None), key);
        }
        assert_eq!(side_from_id("middle"), None);
    }

    #[test]
    fn subtitle_joins_known_parts() {
        let addr: IpAddr = "192.0.2.10".parse().unwrap();
        assert_eq!(subtitle(None, Some(addr)), "192.0.2.10");
        assert_eq!(subtitle(None, None), "");
        assert!(subtitle(Some(DeviceOs::Windows), Some(addr)).ends_with(" · 192.0.2.10"));
        for os in [DeviceOs::Macos, DeviceOs::Windows, DeviceOs::Linux] {
            let key = os_text_key(os);
            assert_ne!(translate_in(Language::En, key, None), key);
        }
    }
}
