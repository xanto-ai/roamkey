//! A computer drawn as a tile: its wallpaper, name, "OS · address", a
//! status dot with text, and on the arrangement canvas a menu to move,
//! identify, inspect or remove it.
//!
//! The wallpaper is the real picture, which turns into frosted glass while
//! the pointer is on the tile ([`crate::wallpaper_art`]). Until the picture
//! is there the blurred colour blocks stand in, and without those a
//! gradient of the computer's own.
//!
//! The gradient is derived from the computer's certificate fingerprint so
//! a computer keeps its colour across restarts and address changes. All
//! colour and wallpaper maths live in [`roamkey_ipc::thumb`].

use std::{cell::RefCell, net::IpAddr};

use adw::prelude::AnimationExt;
use gtk::{gdk, gio, glib, graphene, gsk, prelude::*, subclass::prelude::*};
use roamkey_ipc::{
    DeviceOs, DeviceStatus, Position,
    arrangement::Cell,
    picture::Picture,
    thumb::{Rgb, Thumb, UPSCALE_HEIGHT, UPSCALE_WIDTH, tile_colors},
};

use crate::arrangement_canvas::{
    ACTION_DETAILS, ACTION_IDENTIFY, ACTION_REMOVE, ACTION_STEP, CLASS_LIFTED, TILE_SIZE,
    step_target,
};
use crate::i18n::tr;
use crate::wallpaper_art::{self, ArtTextures, SHADE_START, shade_alpha};

/// How long a picture takes to turn into frosted glass and back.
const FROST_MS: f64 = 200.0;
/// Set while the real wallpaper is shown (see `style.css`).
const CLASS_PICTURE: &str = "picture";

/// The menu's "Move … " items, in order.
const MENU_STEPS: [(Position, &str); 4] = [
    (Position::Left, "arrange-step-left"),
    (Position::Right, "arrange-step-right"),
    (Position::Top, "arrange-step-up"),
    (Position::Bottom, "arrange-step-down"),
];

/// Text key of the status line under a tile.
pub fn status_text_key(status: DeviceStatus) -> &'static str {
    match status {
        DeviceStatus::Connected => "device-status-connected",
        DeviceStatus::Connecting => "device-status-connecting",
        DeviceStatus::Offline => "device-status-offline",
        DeviceStatus::Disconnected => "device-status-disconnected",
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
        DeviceStatus::WaitingConfirm | DeviceStatus::WaitingApproval => "status-wait",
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

/// Whether a tile in this state is drawn in muted colours (not usable
/// right now).
pub fn status_is_muted(status: DeviceStatus) -> bool {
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
        (Some(os), Some(addr)) => tr!("tile-subtitle-os-addr", os = os, addr = addr),
        (Some(s), None) | (None, Some(s)) => s,
        (None, None) => String::new(),
    }
}

/// Where a computer sits as seen from the host, e.g. "to the right" or
/// "1 right and 2 down" (screen readers). The host itself has no position.
pub fn position_text(cell: Cell) -> String {
    let (dx, dy) = (cell.x.unsigned_abs(), cell.y.unsigned_abs());
    match (cell.x.signum(), cell.y.signum()) {
        (0, 0) => String::new(),
        (1, 0) => tr!("tile-position-right", n = dx),
        (-1, 0) => tr!("tile-position-left", n = dx),
        (0, 1) => tr!("tile-position-below", n = dy),
        (0, _) => tr!("tile-position-above", n = dy),
        (1, 1) => tr!("tile-position-right-below", n = dx, m = dy),
        (1, _) => tr!("tile-position-right-above", n = dx, m = dy),
        (_, 1) => tr!("tile-position-left-below", n = dx, m = dy),
        _ => tr!("tile-position-left-above", n = dx, m = dy),
    }
}

/// Darkening over a wallpaper: light at the top so the picture stays
/// recognisable, the full `overlay_alpha` from [`SCRIM_FULL_AT`] down,
/// where the name and address are. `y` is the fraction of the height.
fn scrim_alpha(y: f32, full: f32) -> f32 {
    let t = (y / SCRIM_FULL_AT).clamp(0.0, 1.0);
    // Smoothstep: a plain ramp leaves a visible crease where it ends.
    let t = t * t * (3.0 - 2.0 * t);
    SCRIM_TOP_ALPHA + (full - SCRIM_TOP_ALPHA) * t
}

const SCRIM_TOP_ALPHA: f32 = 0.12;
/// The name starts below this fraction of the tile's height.
const SCRIM_FULL_AT: f32 = 0.55;

fn rgba(rgb: Rgb, alpha: f32) -> gdk::RGBA {
    gdk::RGBA::new(rgb[0], rgb[1], rgb[2], alpha)
}

/// Size and layout of a tile.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TileVariant {
    /// Big tile without text, at the top of the home and member screens.
    Hero,
    /// A computer on the arrangement canvas.
    #[default]
    Grid,
    /// Small tile of a computer that has not accepted yet, below the canvas.
    Compact,
    /// Colour chip next to a name in a list.
    Swatch,
}

impl TileVariant {
    fn size(self) -> (i32, i32) {
        match self {
            TileVariant::Hero => (196, 122),
            TileVariant::Grid => (TILE_SIZE.0 as i32, TILE_SIZE.1 as i32),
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

    /// Whether the tile is big enough to show the real wallpaper.
    fn shows_picture(self) -> bool {
        matches!(self, TileVariant::Hero | TileVariant::Grid)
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
    /// Colour seed, see [`roamkey_ipc::thumb::color_seed`].
    pub seed: String,
    pub name: String,
    /// "OS · address", see [`subtitle`].
    pub subtitle: String,
    /// `None` hides the status dot and text (the host's own tile).
    pub status: Option<DeviceStatus>,
    /// Draws the white top bar and the "Host" badge.
    pub is_host: bool,
    /// Drawn instead of the colour gradient.
    pub wallpaper: Option<Thumb>,
    /// Online, but only reachable through an offline computer: shows the
    /// hint in place of the subtitle.
    pub unreachable: bool,
    /// Position on the canvas (host at the origin), for screen readers.
    pub cell: Option<Cell>,
}

impl TileInfo {
    /// What a screen reader announces for the tile.
    fn accessible_label(&self) -> String {
        let name = self.name.clone();
        if self.is_host {
            return tr!("tile-label-host", name = name);
        }
        let Some(status) = self.status else {
            return name;
        };
        let status = tr!(if self.unreachable {
            "device-unreachable"
        } else {
            status_text_key(status)
        });
        match self.cell {
            Some(cell) => tr!(
                "tile-label",
                name = name,
                position = position_text(cell),
                status = status
            ),
            None => tr!("tile-label-no-position", name = name, status = status),
        }
    }
}

/// What a canvas tile's menu offers besides the four moves.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TileMenu {
    /// Key of the computer; the target of every menu action.
    pub key: String,
    pub identify: bool,
    pub details: bool,
    pub remove: bool,
}

/// The menu, built from the canvas' `canvas.*` actions.
pub fn menu_model(menu: &TileMenu) -> gio::Menu {
    let target = menu.key.to_variant();
    let item = |text: &str, action: &str, target: &glib::Variant| {
        let item = gio::MenuItem::new(Some(&tr!(text)), None);
        item.set_action_and_target_value(Some(action), Some(target));
        item
    };
    let model = gio::Menu::new();
    let steps = gio::Menu::new();
    for (dir, text) in MENU_STEPS {
        steps.append_item(&item(text, ACTION_STEP, &step_target(&menu.key, dir)));
    }
    model.append_section(None, &steps);
    let more = gio::Menu::new();
    if menu.identify {
        more.append_item(&item("arrange-identify", ACTION_IDENTIFY, &target));
    }
    if menu.details {
        more.append_item(&item("host-details", ACTION_DETAILS, &target));
    }
    if more.n_items() > 0 {
        model.append_section(None, &more);
    }
    if menu.remove {
        let remove = gio::Menu::new();
        remove.append_item(&item("arrange-remove", ACTION_REMOVE, &target));
        model.append_section(None, &remove);
    }
    model
}

mod imp {
    use std::cell::Cell;

    use super::*;

    /// A wallpaper prepared for drawing; rebuilt only when it changes.
    pub struct Wallpaper {
        pub thumb: Thumb,
        pub texture: gdk::MemoryTexture,
        pub alpha: f32,
    }

    #[derive(Default)]
    pub struct DeviceTile {
        pub variant: Cell<TileVariant>,
        pub info: RefCell<TileInfo>,
        pub colors: Cell<(Rgb, Rgb)>,
        pub wallpaper: RefCell<Option<Wallpaper>>,
        /// The picture asked for, and what is drawn of it. Preparing takes
        /// a moment; `art` is still the previous one until it is done.
        pub picture: RefCell<Option<Picture>>,
        pub art: RefCell<Option<ArtTextures>>,
        /// 0 for the clear picture, 1 for frosted glass.
        pub frost: Cell<f64>,
        pub frost_animation: RefCell<Option<adw::TimedAnimation>>,
        pub frost_pinned: Cell<bool>,
        pub pointer_inside: Cell<bool>,
        pub content: RefCell<Option<gtk::Box>>,
        pub name: gtk::Label,
        pub subtitle: gtk::Label,
        pub hint: gtk::Label,
        pub badge: gtk::Label,
        pub dot: gtk::Box,
        pub status: gtk::Label,
        pub popover: RefCell<Option<gtk::PopoverMenu>>,
        pub menu: RefCell<Option<TileMenu>>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for DeviceTile {
        const NAME: &'static str = "RoamKeyDeviceTile";
        type Type = super::DeviceTile;
        type ParentType = gtk::Widget;

        fn class_init(klass: &mut Self::Class) {
            klass.set_layout_manager_type::<gtk::BinLayout>();
            klass.set_css_name("devicetile");
            klass.set_accessible_role(gtk::AccessibleRole::Group);
        }
    }

    impl ObjectImpl for DeviceTile {
        fn constructed(&self) {
            self.parent_constructed();
            let obj = self.obj();
            obj.add_css_class("device-tile");
            obj.set_overflow(gtk::Overflow::Hidden);
            self.colors.set(tile_colors(""));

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

            self.hint.add_css_class("arrangement-unreachable-hint");
            self.hint.set_wrap(true);
            self.hint.set_xalign(0.0);
            self.hint.set_lines(3);
            self.hint.set_ellipsize(gtk::pango::EllipsizeMode::End);
            self.hint.set_max_width_chars(1);
            self.hint.set_hexpand(true);
            obj.set_variant(TileVariant::default());

            // Only watches: clicks, drags and the menu are not affected.
            let pointer = gtk::EventControllerMotion::new();
            pointer.connect_enter(glib::clone!(
                #[weak]
                obj,
                move |_, _, _| obj.set_pointer_inside(true)
            ));
            pointer.connect_leave(glib::clone!(
                #[weak]
                obj,
                move |_| obj.set_pointer_inside(false)
            ));
            obj.add_controller(pointer);
            // The canvas marks the tile being dragged with a class.
            obj.connect_css_classes_notify(|tile| tile.update_frost());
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
        fn unmap(&self) {
            self.parent_unmap();
            // Hidden with the pointer on it: come back clear.
            self.pointer_inside.set(false);
            if !self.frost_pinned.get() {
                self.obj().set_frost(0.0);
            }
        }

        fn snapshot(&self, snapshot: &gtk::Snapshot) {
            let obj = self.obj();
            let (w, h) = (obj.width() as f32, obj.height() as f32);
            if w > 0.0 && h > 0.0 {
                let info = self.info.borrow();
                let variant = self.variant.get();
                let rect = graphene::Rect::new(0.0, 0.0, w, h);
                let rounded = gsk::RoundedRect::from_rect(rect, variant.radius());
                snapshot.push_rounded_clip(&rounded);
                match (&*self.art.borrow(), &*self.wallpaper.borrow()) {
                    (Some(art), _) => {
                        draw_art(snapshot, art, self.frost.get(), obj.text_top(), &rect)
                    }
                    (None, Some(wallpaper)) => draw_wallpaper(snapshot, wallpaper, &rect),
                    (None, None) => draw_gradient(snapshot, self.colors.get(), &rect),
                }
                if variant == TileVariant::Compact {
                    // Its text lies on the light end of the gradient.
                    snapshot.append_color(&gdk::RGBA::new(0.0, 0.0, 0.0, 0.25), &rect);
                }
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

    /// The clear picture, the frosted one on top as far as `frost` says, and
    /// the shade from above `text_top` down; no shade without text.
    fn draw_art(
        snapshot: &gtk::Snapshot,
        art: &ArtTextures,
        frost: f64,
        text_top: Option<f32>,
        rect: &graphene::Rect,
    ) {
        // Fill a tile that got other proportions than the picture was cut
        // for (large fonts), instead of distorting the picture.
        let (tw, th) = (art.clear.width() as f32, art.clear.height() as f32);
        let scale = (rect.width() / tw).max(rect.height() / th);
        let (w, h) = (tw * scale, th * scale);
        let (x, y) = ((rect.width() - w) / 2.0, (rect.height() - h) / 2.0);
        let area = graphene::Rect::new(x, y, w, h);
        if frost < 1.0 {
            snapshot.append_texture(&art.clear, &area);
        }
        if frost >= 1.0 {
            snapshot.append_texture(&art.frosted, &area);
        } else if frost > 0.0 {
            snapshot.push_opacity(frost);
            snapshot.append_texture(&art.frosted, &area);
            snapshot.pop();
        }
        let Some(text_top) = text_top else { return };
        let full = art.shade.alpha_below((text_top - y) / h);
        if full <= 0.0 {
            return;
        }
        let text_top = (text_top / rect.height()).clamp(0.0, 1.0);
        let stop = |t: f32| {
            let y = (SHADE_START + (1.0 - SHADE_START) * t) * text_top;
            let alpha = shade_alpha(y, text_top, full);
            gsk::ColorStop::new(y, gdk::RGBA::new(0.0, 0.0, 0.0, alpha))
        };
        snapshot.append_linear_gradient(
            rect,
            &graphene::Point::new(0.0, 0.0),
            &graphene::Point::new(0.0, rect.height()),
            &[0.0, 0.15, 0.3, 0.5, 0.7, 0.85, 1.0].map(stop),
        );
    }

    fn draw_wallpaper(snapshot: &gtk::Snapshot, wallpaper: &Wallpaper, rect: &graphene::Rect) {
        snapshot.append_texture(&wallpaper.texture, rect);
        let stop = |y: f32| {
            let alpha = scrim_alpha(y, wallpaper.alpha);
            gsk::ColorStop::new(y, gdk::RGBA::new(0.0, 0.0, 0.0, alpha))
        };
        snapshot.append_linear_gradient(
            rect,
            &graphene::Point::new(0.0, 0.0),
            &graphene::Point::new(0.0, rect.height()),
            &[0.0, 0.2, 0.4, 0.6, 0.8, 1.0].map(|t| stop(t * SCRIM_FULL_AT)),
        );
    }

    fn draw_gradient(snapshot: &gtk::Snapshot, (start, end): (Rgb, Rgb), rect: &graphene::Rect) {
        let (w, h) = (rect.width(), rect.height());
        snapshot.append_linear_gradient(
            rect,
            &graphene::Point::new(0.0, 0.0),
            &graphene::Point::new(w, h),
            &[
                gsk::ColorStop::new(0.0, rgba(start, 1.0)),
                gsk::ColorStop::new(1.0, rgba(end, 1.0)),
            ],
        );
        // Soft highlight in the top-left corner.
        snapshot.append_linear_gradient(
            rect,
            &graphene::Point::new(0.0, 0.0),
            &graphene::Point::new(w * 0.6, h),
            &[
                gsk::ColorStop::new(0.0, gdk::RGBA::new(1.0, 1.0, 1.0, 0.16)),
                gsk::ColorStop::new(1.0, gdk::RGBA::new(1.0, 1.0, 1.0, 0.0)),
            ],
        );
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
                imp.hint.upcast_ref(),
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
                // Badge and status on top; the name stays in the lower
                // part, where the wallpaper is darkened for it.
                imp.name.set_xalign(0.0);
                imp.subtitle.set_xalign(0.0);
                status_row.append(&imp.badge);
                let spacer = gtk::Box::new(gtk::Orientation::Horizontal, 0);
                spacer.set_hexpand(true);
                status_row.append(&spacer);
                let pill = gtk::Box::new(gtk::Orientation::Horizontal, 5);
                pill.add_css_class("status-pill");
                pill.append(&imp.dot);
                pill.append(&imp.status);
                status_row.append(&pill);
                content.append(&status_row);
                let middle = gtk::Box::new(gtk::Orientation::Vertical, 0);
                middle.set_vexpand(true);
                content.append(&middle);
                content.append(&imp.hint);
                content.append(&imp.name);
                content.append(&imp.subtitle);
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
        // The picture is cut to the size of the tile.
        let picture = imp.picture.take();
        self.set_art(None);
        self.set_picture(picture.as_ref());
    }

    /// The name shown, e.g. with the address suffix.
    pub fn name(&self) -> String {
        self.imp().info.borrow().name.clone()
    }

    pub fn set_info(&self, info: &TileInfo) {
        let imp = self.imp();
        if *imp.info.borrow() == *info {
            return;
        }
        imp.info.replace(info.clone());
        imp.colors.set(tile_colors(&info.seed));
        self.update_wallpaper(info.wallpaper.as_ref());
        self.apply_info(info);
        self.queue_draw();
    }

    fn update_wallpaper(&self, thumb: Option<&Thumb>) {
        let mut cached = self.imp().wallpaper.borrow_mut();
        if cached.as_ref().map(|w| &w.thumb) == thumb {
            return;
        }
        *cached = thumb.map(|thumb| imp::Wallpaper {
            thumb: thumb.clone(),
            texture: gdk::MemoryTexture::new(
                UPSCALE_WIDTH as i32,
                UPSCALE_HEIGHT as i32,
                gdk::MemoryFormat::R8g8b8,
                &glib::Bytes::from_owned(thumb.upscale_blurred()),
                UPSCALE_WIDTH * 3,
            ),
            alpha: thumb.overlay_alpha(),
        });
    }

    /// The computer's real wallpaper, or `None` to go back to the colour
    /// blocks or the gradient. The same picture again does nothing; a new
    /// one appears as soon as it is prepared.
    pub fn set_picture(&self, picture: Option<&Picture>) {
        let imp = self.imp();
        let variant = imp.variant.get();
        let picture = picture.filter(|_| variant.shows_picture());
        if imp.picture.borrow().as_ref() == picture {
            return;
        }
        imp.picture.replace(picture.cloned());
        let Some(picture) = picture.cloned() else {
            self.set_art(None);
            return;
        };
        let (w, h) = variant.size();
        glib::spawn_future_local(glib::clone!(
            #[weak(rename_to = tile)]
            self,
            async move {
                let job = {
                    let picture = picture.clone();
                    move || wallpaper_art::prepare(&picture, (w as usize, h as usize))
                };
                let art = gio::spawn_blocking(job).await.unwrap_or_else(|_| {
                    log::error!("preparing a wallpaper picture failed");
                    None
                });
                // The picture may have changed or gone in the meantime.
                let imp = tile.imp();
                if imp.picture.borrow().as_ref() == Some(&picture) && imp.variant.get() == variant {
                    tile.set_art(art);
                }
            }
        ));
    }

    fn set_art(&self, art: Option<ArtTextures>) {
        if art.is_some() {
            self.add_css_class(CLASS_PICTURE);
        } else {
            self.remove_css_class(CLASS_PICTURE);
        }
        self.imp().art.replace(art);
        self.update_frost();
        self.queue_draw();
    }

    /// Whether the real wallpaper is what the tile draws.
    #[doc(hidden)]
    pub fn shows_picture(&self) -> bool {
        self.imp().art.borrow().is_some()
    }

    /// How far the picture has turned into frosted glass, 0 to 1.
    #[doc(hidden)]
    pub fn frost(&self) -> f64 {
        self.imp().frost.get()
    }

    /// Hold the frosted-glass effect at `frost`, whatever the pointer does
    /// (screenshots).
    #[doc(hidden)]
    pub fn pin_frost(&self, frost: f64) {
        self.imp().frost_pinned.set(true);
        self.set_frost(frost);
    }

    fn set_pointer_inside(&self, inside: bool) {
        self.imp().pointer_inside.set(inside);
        self.update_frost();
    }

    /// Move towards what the pointer asks for: frosted glass while it is on
    /// the tile, except while the tile is dragged.
    fn update_frost(&self) {
        let imp = self.imp();
        if imp.frost_pinned.get() {
            return;
        }
        if imp.art.borrow().is_none() {
            // Nothing to see, so nothing to animate either.
            self.set_frost(0.0);
            return;
        }
        let frosted = imp.pointer_inside.get() && !self.has_css_class(CLASS_LIFTED);
        self.animate_frost(if frosted { 1.0 } else { 0.0 });
    }

    /// Set the effect right away and stop any transition.
    fn set_frost(&self, frost: f64) {
        let imp = self.imp();
        let animation = imp.frost_animation.take();
        if let Some(animation) = animation {
            animation.pause();
        }
        if imp.frost.replace(frost) != frost {
            self.queue_draw();
        }
    }

    /// Glide to `target` from wherever the effect is now. libadwaita jumps
    /// to the end when the system has animations turned off or the tile is
    /// not on screen.
    fn animate_frost(&self, target: f64) {
        let imp = self.imp();
        let running = imp.frost_animation.borrow().clone();
        let heading = running.map_or(imp.frost.get(), |a| a.value_to());
        if heading == target {
            return;
        }
        let from = imp.frost.get();
        self.set_frost(from);
        let callback = adw::CallbackAnimationTarget::new(glib::clone!(
            #[weak(rename_to = tile)]
            self,
            move |value| {
                tile.imp().frost.set(value);
                tile.queue_draw();
            }
        ));
        let duration = FROST_MS * (target - from).abs();
        let animation =
            adw::TimedAnimation::new(self, from, target, duration.ceil() as u32, callback);
        animation.connect_done(glib::clone!(
            #[weak(rename_to = tile)]
            self,
            move |animation| {
                let mut current = tile.imp().frost_animation.borrow_mut();
                if current.as_ref() == Some(animation) {
                    current.take();
                }
            }
        ));
        imp.frost_animation.replace(Some(animation.clone()));
        animation.play();
    }

    /// Upper edge of the lowest block of text, which needs a dark
    /// background: the name and what is below it. The badge, the status and
    /// the "cannot be reached" hint bring their own.
    fn text_top(&self) -> Option<f32> {
        let imp = self.imp();
        if imp.variant.get() != TileVariant::Grid {
            return None;
        }
        let top = imp.name.compute_bounds(self)?.y();
        Some(top.max(0.0))
    }

    fn apply_info(&self, info: &TileInfo) {
        let imp = self.imp();
        imp.name.set_text(&info.name);
        imp.subtitle.set_text(&info.subtitle);
        imp.subtitle
            .set_visible(!info.subtitle.is_empty() && !info.unreachable);
        imp.hint.set_text(&tr!("device-unreachable"));
        imp.hint.set_visible(info.unreachable);
        imp.badge.set_text(&tr!("host-badge"));
        imp.badge.set_visible(info.is_host);
        for class in STATUS_CSS_CLASSES {
            imp.dot.remove_css_class(class);
        }
        match info.status {
            Some(status) => {
                imp.dot.add_css_class(status_css_class(status));
                imp.status.set_text(&tr!(status_text_key(status)));
            }
            None => imp.status.set_text(""),
        }
        imp.dot.set_visible(info.status.is_some());
        imp.status.set_visible(info.status.is_some());
        if imp.variant.get() == TileVariant::Grid {
            if let Some(pill) = imp.status.parent() {
                pill.set_visible(info.status.is_some());
            }
        }
        if info.status.is_some_and(status_is_muted) {
            self.add_css_class("muted");
        } else {
            self.remove_css_class("muted");
        }
        let mut tooltip = info.name.clone();
        if !info.subtitle.is_empty() {
            tooltip.push('\n');
            tooltip.push_str(&info.subtitle);
        }
        if info.unreachable {
            tooltip.push('\n');
            tooltip.push_str(&tr!("device-unreachable"));
        }
        self.set_tooltip_text((!tooltip.is_empty()).then_some(tooltip.as_str()));
        self.update_property(&[gtk::accessible::Property::Label(&info.accessible_label())]);
    }

    /// Give the tile its menu, or change what it offers. The items use the
    /// canvas' actions, so the tile must be on an `ArrangementCanvas`.
    pub fn set_menu(&self, menu: &TileMenu) {
        let imp = self.imp();
        // An unchanged menu is left alone: it may be open.
        if imp.menu.borrow().as_ref() == Some(menu) {
            return;
        }
        if imp.menu.replace(Some(menu.clone())).is_none() {
            self.install_menu();
        }
        if let Some(popover) = imp.popover.borrow().as_ref() {
            popover.set_menu_model(Some(&menu_model(menu)));
        }
    }

    /// The language changed: set every text again, although neither the info
    /// nor the menu did. A menu that is open stays open.
    pub fn retranslate(&self) {
        let imp = self.imp();
        let info = imp.info.borrow().clone();
        self.apply_info(&info);
        let menu = imp.menu.borrow().clone();
        if let (Some(menu), Some(popover)) = (menu, imp.popover.borrow().as_ref()) {
            popover.set_menu_model(Some(&menu_model(&menu)));
            if popover.is_visible() {
                // The focused item is gone; start over like a new menu, or
                // the arrow keys would do nothing.
                popover.child_focus(gtk::DirectionType::TabForward);
            }
        }
    }

    fn install_menu(&self) {
        let imp = self.imp();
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
            // So that the arrow keys act on this tile once the menu closes.
            self.grab_focus();
            popover.popup();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::{Language, translate_in};
    use roamkey_ipc::thumb::{MIN_CONTRAST, contrast_with_white};

    // The colour algorithm itself is tested in `roamkey_ipc::thumb`.

    /// White text stays readable wherever the name and address are drawn,
    /// including when a bright band sits right above the two rows
    /// `overlay_alpha` looks at.
    #[test]
    fn white_text_is_readable_on_every_wallpaper() {
        let mut thumbs = vec![Thumb::new([255; 120]), Thumb::new([0; 120])];
        for bright_rows in 1..5 {
            let mut rgb = [0u8; 120];
            rgb[..bright_rows * 24].fill(255);
            thumbs.push(Thumb::new(rgb));
        }
        // Checkerboard and saturated stripes: "very busy".
        thumbs.push(Thumb::new(std::array::from_fn(|i| {
            if (i / 3 + i / 24) % 2 == 0 { 255 } else { 0 }
        })));
        thumbs.push(Thumb::new(std::array::from_fn(|i| {
            if i % 3 == (i / 3) % 3 { 255 } else { 40 }
        })));
        for thumb in &thumbs {
            let pixels = thumb.upscale_blurred();
            let full = thumb.overlay_alpha();
            for (i, p) in pixels.chunks(3).enumerate() {
                let y = (i / UPSCALE_WIDTH) as f32 / UPSCALE_HEIGHT as f32;
                if y < SCRIM_FULL_AT + 0.05 {
                    continue;
                }
                let keep = 1.0 - scrim_alpha(y, full);
                let rgb = [0, 1, 2].map(|c| f32::from(p[c]) / 255.0 * keep);
                let contrast = contrast_with_white(rgb);
                assert!(
                    contrast >= MIN_CONTRAST,
                    "{contrast} at row {y} of {thumb:?}"
                );
            }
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
            WaitingConfirm,
            WaitingApproval,
        ] {
            let key = status_text_key(status);
            for lang in [Language::En, Language::ZhHans] {
                assert_ne!(translate_in(lang, key, None), key, "{key} missing");
            }
            assert!(STATUS_CSS_CLASSES.contains(&status_css_class(status)));
        }
        assert_eq!(
            translate_in(Language::ZhHans, status_text_key(Connected), None),
            "已连接"
        );
        assert_eq!(
            translate_in(Language::ZhHans, status_text_key(WaitingConfirm), None),
            "等待对方确认"
        );
        assert_eq!(
            translate_in(Language::ZhHans, status_text_key(WaitingApproval), None),
            "等待你允许"
        );
        assert_eq!(
            status_css_class(WaitingApproval),
            status_css_class(WaitingConfirm)
        );
        assert_eq!(
            status_is_muted(WaitingApproval),
            status_is_muted(WaitingConfirm)
        );
        assert!(!status_is_muted(Connected));
        assert!(status_is_muted(Offline));
    }

    /// `(text, action)` of every menu item, section by section.
    fn items(menu: &TileMenu) -> Vec<Vec<(String, String)>> {
        let model = menu_model(menu);
        let attr = |m: &gio::MenuModel, i, name| {
            m.item_attribute_value(i, name, None)
                .and_then(|v| v.str().map(str::to_owned))
                .unwrap_or_default()
        };
        (0..model.n_items())
            .filter_map(|s| model.item_link(s, "section"))
            .map(|s| {
                (0..s.n_items())
                    .map(|i| (attr(&s, i, "label"), attr(&s, i, "action")))
                    .collect()
            })
            .collect()
    }

    #[test]
    fn menu_offers_identify_only_to_current_versions() {
        let mut menu = TileMenu {
            key: "k".into(),
            identify: true,
            details: true,
            remove: true,
        };
        let actions = |menu: &TileMenu| -> Vec<Vec<String>> {
            items(menu)
                .into_iter()
                .map(|s| s.into_iter().map(|(_, a)| a).collect())
                .collect()
        };
        let steps = vec![ACTION_STEP.to_owned(); 4];
        assert_eq!(
            actions(&menu),
            vec![
                steps.clone(),
                vec![ACTION_IDENTIFY.to_owned(), ACTION_DETAILS.to_owned()],
                vec![ACTION_REMOVE.to_owned()],
            ]
        );
        menu.identify = false;
        assert_eq!(actions(&menu)[1], [ACTION_DETAILS]);
        // The host's own tile can only be moved.
        menu.details = false;
        menu.remove = false;
        assert_eq!(actions(&menu), vec![steps]);
    }

    #[test]
    fn accessible_positions_are_relative_to_the_host() {
        crate::i18n::set_language_for_tests("en");
        for (x, y, want) in [
            (1, 0, "to the right of the host"),
            (-3, 0, "3 to the left of the host"),
            (0, 1, "below the host"),
            (0, -2, "2 above the host"),
            (2, 1, "2 right and 1 down from the host"),
            (-1, -1, "1 left and 1 up from the host"),
        ] {
            assert_eq!(position_text(Cell::new(x, y)), want);
        }
        let mut info = TileInfo {
            name: "sample-pc".into(),
            status: Some(DeviceStatus::Connected),
            cell: Some(Cell::new(1, 0)),
            ..TileInfo::default()
        };
        assert_eq!(
            info.accessible_label(),
            "sample-pc, to the right of the host, Connected"
        );
        info.cell = Some(Cell::new(0, -1));
        assert_eq!(
            info.accessible_label(),
            "sample-pc, above the host, Connected"
        );
        info.cell = None;
        assert_eq!(info.accessible_label(), "sample-pc, Connected");
        info.is_host = true;
        assert_eq!(info.accessible_label(), "sample-pc, Host");
    }

    #[test]
    fn subtitle_joins_known_parts() {
        let addr: IpAddr = "192.0.2.10".parse().unwrap();
        assert_eq!(subtitle(None, Some(addr)), "192.0.2.10");
        assert_eq!(subtitle(None, None), "");
        crate::i18n::set_language_for_tests("en");
        assert_eq!(
            subtitle(Some(DeviceOs::Windows), Some(addr)),
            "Windows · 192.0.2.10"
        );
        for os in [DeviceOs::Macos, DeviceOs::Windows, DeviceOs::Linux] {
            let key = os_text_key(os);
            assert_ne!(translate_in(Language::En, key, None), key);
        }
    }
}
