//! The host's arrangement canvas (feature 003): every computer of the
//! group is a tile on an equal-sized grid that can be dragged around like
//! the displays in macOS' "Arrange Displays".
//!
//! The canvas lays out and scales arbitrary tile widgets supplied by the
//! caller (see [`ArrangementCanvas::set_tile_factory`]), draws the seams
//! between neighbours and the dashed drop target, and turns drags, arrow
//! keys and the tiles' menu actions into signals (requests Q09–Q12). It
//! never changes the arrangement itself: the daemon's next device list
//! (V04) is the truth, the local preview only bridges the gap.
//!
//! Every rule about where a tile may go comes from
//! [`roamkey_ipc::arrangement`]; this module only converts between pixels
//! and grid units. Grid conventions follow contracts 1.3.2: cell `(x, y)`
//! covers `[x, x+1) × [y, y+1)`, `x` grows to the right and `y` downwards,
//! regardless of the text direction.

mod imp;

use std::collections::HashSet;

use gtk::{gdk, glib, graphene, prelude::*, subclass::prelude::*};
use roamkey_ipc::{
    DeviceStatus, DeviceTile as TileData, LocalIdentity, Position,
    arrangement::{Arrangement, Cell, DropTarget},
    group::normalize_fingerprint,
};

/// Unscaled size of a tile (same as the 002 grid tile).
pub const TILE_SIZE: (f64, f64) = (184.0, 104.0);
/// Unscaled gap between two neighbouring tiles; seams are drawn in it.
pub const TILE_GAP: f64 = 16.0;
/// Unscaled distance between the origins of two neighbouring cells.
pub const PITCH: (f64, f64) = (TILE_SIZE.0 + TILE_GAP, TILE_SIZE.1 + TILE_GAP);
/// Empty grid space kept around the arrangement when fitting, in cells,
/// so that the free cells next to the outer tiles stay (half) visible.
pub const FIT_PAD: f64 = 0.5;
/// Pixels kept free along the canvas edges when fitting.
pub const FIT_MARGIN: f64 = 12.0;
/// Largest scale: tiles are never drawn bigger than their natural size.
pub const MAX_SCALE: f64 = 1.0;
/// Zooming and panning are only offered when fitted tiles are narrower
/// than this (research R12).
pub const ZOOM_BELOW_TILE_WIDTH: f64 = 96.0;
/// A press only becomes a drag after moving further than this.
pub const DRAG_THRESHOLD: f64 = 8.0;
/// Duration of the slide to a new (preview or final) position.
pub const SLIDE_MS: i64 = 200;
/// How long a dropped tile waits for the daemon's answer before the
/// canvas falls back to the last known arrangement.
pub const DROP_FALLBACK_MS: u64 = 2000;
/// Thickness of a seam at full scale and at least, in pixels, and its
/// length as a share of the edge.
pub const SEAM_THICKNESS: f64 = 4.0;
pub const SEAM_MIN_THICKNESS: f64 = 2.0;
pub const SEAM_LENGTH: f64 = 0.6;

/// Name of the action group the canvas installs on itself. Menu items of
/// a tile (any descendant of the canvas) reach the canvas through it:
/// `canvas.step` takes `(key, dir)` as `(ss)` with `dir` one of `left`,
/// `right`, `top`, `bottom`; `canvas.identify`, `canvas.remove` and
/// `canvas.details` take the key as `s`.
pub const ACTION_GROUP: &str = "canvas";
pub const ACTION_STEP: &str = "canvas.step";
pub const ACTION_IDENTIFY: &str = "canvas.identify";
pub const ACTION_REMOVE: &str = "canvas.remove";
pub const ACTION_DETAILS: &str = "canvas.details";

/// CSS classes the canvas toggles on tile widgets (see `style.css`).
pub const CLASS_TILE: &str = "arrangement-tile";
pub const CLASS_LIFTED: &str = "lifted";
pub const CLASS_OFFLINE: &str = "offline";
pub const CLASS_UNREACHABLE: &str = "unreachable";
pub const CLASS_HOST: &str = "host";

/// Target value of a `canvas.step` menu item.
pub fn step_target(key: &str, dir: Position) -> glib::Variant {
    (key.to_owned(), dir.to_string()).to_variant()
}

// ---- What goes on the canvas ----

/// What a tile shows.
#[derive(Clone, Debug, PartialEq)]
pub enum CanvasEntry {
    /// This computer (the host), from V01; `None` until it is known.
    Host(Option<LocalIdentity>),
    /// Another computer, from V04.
    Device(TileData),
}

/// One tile on the canvas.
#[derive(Clone, Debug, PartialEq)]
pub struct CanvasItem {
    pub key: String,
    pub cell: Cell,
    pub entry: CanvasEntry,
}

impl CanvasItem {
    pub fn is_host(&self) -> bool {
        matches!(self.entry, CanvasEntry::Host(_))
    }

    pub fn device(&self) -> Option<&TileData> {
        match &self.entry {
            CanvasEntry::Device(d) => Some(d),
            CanvasEntry::Host(_) => None,
        }
    }

    pub fn is_offline(&self) -> bool {
        self.device()
            .is_some_and(|d| d.status == DeviceStatus::Offline)
    }

    /// Online but the cursor cannot get there right now (E06 `reachable`).
    pub fn is_unreachable(&self) -> bool {
        self.device()
            .is_some_and(|d| d.status == DeviceStatus::Connected && !d.reachable)
    }
}

/// The host's key in the arrangement: its normalised fingerprint (the
/// daemon's `untrusted_key`).
pub fn host_key(fingerprint: &str) -> String {
    normalize_fingerprint(fingerprint).unwrap_or_else(|| fingerprint.trim().to_lowercase())
}

/// Whether a device-list entry is drawn on the canvas. Computers waiting
/// for approval or for the other side's confirmation have no cell; the
/// main window lists them below the canvas (managed derivation T15).
pub fn on_canvas(tile: &TileData) -> bool {
    tile.cell.is_some()
        && !matches!(
            tile.status,
            DeviceStatus::WaitingApproval | DeviceStatus::WaitingConfirm
        )
}

/// The tiles for V01 + V04: the host at the origin plus every entry with
/// a cell, in `(y, x)` order. Entries that would share a key or a cell
/// with an earlier one are skipped (the daemon never sends those).
pub fn canvas_items(local: Option<&LocalIdentity>, devices: &[TileData]) -> Vec<CanvasItem> {
    let host = local.map(|l| host_key(&l.fingerprint)).unwrap_or_default();
    let mut keys: HashSet<String> = HashSet::from([host.clone()]);
    let mut cells: HashSet<Cell> = HashSet::from([Cell::ORIGIN]);
    let mut out = vec![CanvasItem {
        key: host,
        cell: Cell::ORIGIN,
        entry: CanvasEntry::Host(local.cloned()),
    }];
    for d in devices.iter().filter(|d| on_canvas(d)) {
        let Some(cell) = d.cell else { continue };
        if !keys.insert(d.key.clone()) || !cells.insert(cell) {
            log::warn!("canvas: skipping {} at {cell:?} (key or cell taken)", d.key);
            continue;
        }
        out.push(CanvasItem {
            key: d.key.clone(),
            cell,
            entry: CanvasEntry::Device(d.clone()),
        });
    }
    out.sort_by_key(|i| (i.cell.y, i.cell.x));
    out
}

/// The arrangement the canvas items describe.
pub fn model_arrangement(items: &[CanvasItem]) -> Arrangement {
    items.iter().map(|i| (i.key.clone(), i.cell)).collect()
}

/// Where every tile is shown while `mover` hovers over `target`: the
/// result of `apply_target`, translated back so that `mover` sits on
/// `target.cell` (the drop normalises around the host, which would make the
/// whole canvas jump when the host itself is dragged). For an insertion
/// this leaves everybody in place except the side that makes room.
pub fn preview(
    model: &Arrangement,
    host: &str,
    mover: &str,
    target: impl Into<DropTarget>,
) -> Arrangement {
    let target = target.into();
    let (out, _) = model.apply_target(host, mover, target);
    let Some(now) = out.get(mover) else {
        return out;
    };
    let (dx, dy) = (target.cell.x - now.x, target.cell.y - now.y);
    out.iter()
        .map(|(k, c)| (k.to_owned(), Cell::new(c.x + dx, c.y + dy)))
        .collect()
}

/// Where every tile is shown while `key`, a computer that is not on the
/// canvas yet (a card dragged in from below, feature 013), hovers over
/// `target`: the result of `apply_entry`, translated back so that `key` sits
/// on `target.cell` (the entry normalises around the host, which would make
/// the whole canvas jump when the host is among those making room).
/// `target` is a `pick_entry` result for `model`; `model` is returned
/// unchanged when `key` is already part of it.
pub fn preview_entry(
    model: &Arrangement,
    host: &str,
    key: &str,
    target: DropTarget,
) -> Arrangement {
    if model.contains(key) {
        return model.clone();
    }
    let out = model.apply_entry(host, key, target);
    let Some(now) = out.get(key) else {
        return out;
    };
    let (dx, dy) = (target.cell.x - now.x, target.cell.y - now.y);
    out.iter()
        .map(|(k, c)| (k.to_owned(), Cell::new(c.x + dx, c.y + dy)))
        .collect()
}

/// How far (grid units) the whole preview of `target` is shifted on the
/// canvas (contracts 1.3.2 "画布上的预览"): half a cell against `push` for an
/// insertion, so that the dashed box sits between the two tiles, under the
/// dragged tile's centre, and the extra cell of the row spreads half a cell
/// to each side (inside the half cell [`FIT_PAD`] keeps free while the view
/// is frozen); nothing otherwise.
pub fn preview_offset(target: DropTarget) -> (f64, f64) {
    match target.push {
        None => (0.0, 0.0),
        Some(Position::Left) => (0.5, 0.0),
        Some(Position::Right) => (-0.5, 0.0),
        Some(Position::Top) => (0.0, 0.5),
        Some(Position::Bottom) => (0.0, -0.5),
    }
}

// ---- Pixels and grid units ----

/// Axis-aligned rectangle in canvas pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

impl Rect {
    pub fn contains(&self, (px, py): (f64, f64)) -> bool {
        px >= self.x && px < self.x + self.w && py >= self.y && py < self.y + self.h
    }

    pub fn center(&self) -> (f64, f64) {
        (self.x + self.w / 2.0, self.y + self.h / 2.0)
    }
}

/// Mapping between canvas pixels and grid units: grid point `(gx, gy)`
/// is drawn at `(ox + scale·PITCH.0·gx, oy + scale·PITCH.1·gy)`. Never
/// mirrored, whatever the text direction.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    pub scale: f64,
    pub ox: f64,
    pub oy: f64,
}

impl Default for View {
    fn default() -> Self {
        Self {
            scale: MAX_SCALE,
            ox: 0.0,
            oy: 0.0,
        }
    }
}

impl View {
    pub fn grid_to_px(&self, (gx, gy): (f64, f64)) -> (f64, f64) {
        (
            self.ox + self.scale * PITCH.0 * gx,
            self.oy + self.scale * PITCH.1 * gy,
        )
    }

    pub fn px_to_grid(&self, (px, py): (f64, f64)) -> (f64, f64) {
        (
            (px - self.ox) / (self.scale * PITCH.0),
            (py - self.oy) / (self.scale * PITCH.1),
        )
    }

    /// Rectangle of a tile whose cell's top-left corner is at `pos` (grid
    /// units; fractional while sliding): the cell minus half a gap.
    pub fn tile_rect(&self, pos: (f64, f64)) -> Rect {
        let (x, y) = self.grid_to_px(pos);
        let inset = self.scale * TILE_GAP / 2.0;
        Rect {
            x: x + inset,
            y: y + inset,
            w: self.scale * TILE_SIZE.0,
            h: self.scale * TILE_SIZE.1,
        }
    }

    pub fn cell_rect(&self, cell: Cell) -> Rect {
        self.tile_rect((f64::from(cell.x), f64::from(cell.y)))
    }

    pub fn tile_width(&self) -> f64 {
        self.scale * TILE_SIZE.0
    }

    fn shifted(self, dx: f64, dy: f64) -> View {
        View {
            ox: self.ox + dx,
            oy: self.oy + dy,
            ..self
        }
    }
}

/// Inclusive cell bounds of an arrangement.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GridBounds {
    pub min: Cell,
    pub max: Cell,
}

impl GridBounds {
    pub fn of(cells: impl IntoIterator<Item = Cell>) -> Option<GridBounds> {
        cells.into_iter().fold(None, |acc, c| {
            Some(match acc {
                None => GridBounds { min: c, max: c },
                Some(b) => GridBounds {
                    min: Cell::new(b.min.x.min(c.x), b.min.y.min(c.y)),
                    max: Cell::new(b.max.x.max(c.x), b.max.y.max(c.y)),
                },
            })
        })
    }

    /// Padded extent in grid units: `(x0, y0, x1, y1)`.
    fn extent(&self) -> (f64, f64, f64, f64) {
        (
            f64::from(self.min.x) - FIT_PAD,
            f64::from(self.min.y) - FIT_PAD,
            f64::from(self.max.x) + 1.0 + FIT_PAD,
            f64::from(self.max.y) + 1.0 + FIT_PAD,
        )
    }
}

/// The automatic scale and position: everything (plus [`FIT_PAD`]) fits
/// in `width × height` minus [`FIT_MARGIN`], centred, never above
/// [`MAX_SCALE`].
pub fn fit_view(bounds: GridBounds, width: f64, height: f64) -> View {
    let (x0, y0, x1, y1) = bounds.extent();
    let avail_w = (width - 2.0 * FIT_MARGIN).max(1.0);
    let avail_h = (height - 2.0 * FIT_MARGIN).max(1.0);
    let scale = (avail_w / ((x1 - x0) * PITCH.0))
        .min(avail_h / ((y1 - y0) * PITCH.1))
        .clamp(1e-3, MAX_SCALE);
    let (cx, cy) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
    View {
        scale,
        ox: width / 2.0 - scale * PITCH.0 * cx,
        oy: height / 2.0 - scale * PITCH.1 * cy,
    }
}

/// The view `elapsed_us` into the glide from `from` to `to`.
pub fn glide_view(from: View, to: View, elapsed_us: i64) -> View {
    let t = ease_out(elapsed_us as f64 / (SLIDE_MS * 1000) as f64);
    let mix = |a: f64, b: f64| a + (b - a) * t;
    View {
        scale: mix(from.scale, to.scale),
        ox: mix(from.ox, to.ox),
        oy: mix(from.oy, to.oy),
    }
}

/// Zoom and pan are offered only when the fitted tiles are too small.
pub fn zoom_allowed(fit: &View) -> bool {
    fit.tile_width() < ZOOM_BELOW_TILE_WIDTH
}

/// Zoom by `factor` keeping the grid point under `anchor` in place,
/// between the fitted scale and [`MAX_SCALE`].
pub fn zoom_view(view: View, fit: &View, factor: f64, anchor: (f64, f64)) -> View {
    let scale = (view.scale * factor).clamp(fit.scale, MAX_SCALE.max(fit.scale));
    let (gx, gy) = view.px_to_grid(anchor);
    View {
        scale,
        ox: anchor.0 - scale * PITCH.0 * gx,
        oy: anchor.1 - scale * PITCH.1 * gy,
    }
}

/// Keep a zoomed view on the content: along an axis where the content is
/// larger than the canvas no empty space shows beyond it; along an axis
/// where it is smaller it is centred.
pub fn clamp_view(view: View, bounds: GridBounds, width: f64, height: f64) -> View {
    let (x0, y0, x1, y1) = bounds.extent();
    let (left, top) = view.grid_to_px((x0, y0));
    let (right, bottom) = view.grid_to_px((x1, y1));
    let fix = |lo: f64, hi: f64, size: f64| {
        if hi - lo <= size {
            (size - (hi - lo)) / 2.0 - lo
        } else if lo > 0.0 {
            -lo
        } else if hi < size {
            size - hi
        } else {
            0.0
        }
    };
    view.shifted(fix(left, right, width), fix(top, bottom, height))
}

/// Topmost tile under `p`. `tiles` lists each key with the top-left of
/// its cell in grid units, in drawing order (the last one is on top).
pub fn hit_test<'a>(
    view: &View,
    tiles: &[(&'a str, (f64, f64))],
    p: (f64, f64),
) -> Option<&'a str> {
    tiles
        .iter()
        .rev()
        .find(|(_, pos)| view.tile_rect(*pos).contains(p))
        .map(|(k, _)| *k)
}

/// Whether a press has moved far enough to start a drag.
pub fn exceeds_drag_threshold(dx: f64, dy: f64) -> bool {
    dx * dx + dy * dy > DRAG_THRESHOLD * DRAG_THRESHOLD
}

/// Top-left (grid units) of a dragged tile that started at `start` and
/// has been moved by `delta` pixels.
pub fn dragged_pos(view: &View, start: (f64, f64), delta: (f64, f64)) -> (f64, f64) {
    (
        start.0 + delta.0 / (view.scale * PITCH.0),
        start.1 + delta.1 / (view.scale * PITCH.1),
    )
}

/// Centre (grid units, the `pick_target` coordinate system) of a tile
/// whose cell's top-left is at `pos`.
pub fn tile_center(pos: (f64, f64)) -> (f64, f64) {
    (pos.0 + 0.5, pos.1 + 0.5)
}

/// Blue seams between side-by-side tiles (never diagonal), in pixels.
pub fn seam_rects(view: &View, cells: &Arrangement) -> Vec<Rect> {
    let thick = (SEAM_THICKNESS * view.scale).max(SEAM_MIN_THICKNESS);
    cells
        .seams()
        .into_iter()
        .filter_map(|(a, _, side)| {
            let c = cells.get(&a)?;
            let (gx, gy) = (f64::from(c.x), f64::from(c.y));
            Some(match side {
                Position::Right => {
                    let (x, y) = view.grid_to_px((gx + 1.0, gy + 0.5));
                    let len = view.scale * TILE_SIZE.1 * SEAM_LENGTH;
                    Rect {
                        x: x - thick / 2.0,
                        y: y - len / 2.0,
                        w: thick,
                        h: len,
                    }
                }
                _ => {
                    let (x, y) = view.grid_to_px((gx + 0.5, gy + 1.0));
                    let len = view.scale * TILE_SIZE.0 * SEAM_LENGTH;
                    Rect {
                        x: x - len / 2.0,
                        y: y - thick / 2.0,
                        w: len,
                        h: thick,
                    }
                }
            })
        })
        .collect()
}

/// The step an arrow key asks for. Only plain presses count (no Shift,
/// Ctrl, Alt, Super, …); Left is always `x − 1`, whatever the text
/// direction.
pub fn arrow_step(key: gdk::Key, state: gdk::ModifierType) -> Option<Position> {
    let modifiers = gdk::ModifierType::SHIFT_MASK
        | gdk::ModifierType::CONTROL_MASK
        | gdk::ModifierType::ALT_MASK
        | gdk::ModifierType::SUPER_MASK
        | gdk::ModifierType::HYPER_MASK
        | gdk::ModifierType::META_MASK;
    if state.intersects(modifiers) {
        return None;
    }
    match key {
        gdk::Key::Left | gdk::Key::KP_Left => Some(Position::Left),
        gdk::Key::Right | gdk::Key::KP_Right => Some(Position::Right),
        gdk::Key::Up | gdk::Key::KP_Up => Some(Position::Top),
        gdk::Key::Down | gdk::Key::KP_Down => Some(Position::Bottom),
        _ => None,
    }
}

/// Cubic ease-out on `0..=1`.
pub fn ease_out(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

/// A slide from one grid position to another.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Slide {
    pub from: (f64, f64),
    pub to: (f64, f64),
    pub start_us: i64,
}

impl Slide {
    pub fn still(pos: (f64, f64)) -> Self {
        Slide {
            from: pos,
            to: pos,
            start_us: 0,
        }
    }

    pub fn at(&self, now_us: i64) -> (f64, f64) {
        let t = ease_out((now_us - self.start_us) as f64 / (SLIDE_MS * 1000) as f64);
        (
            self.from.0 + (self.to.0 - self.from.0) * t,
            self.from.1 + (self.to.1 - self.from.1) * t,
        )
    }

    pub fn done(&self, now_us: i64) -> bool {
        self.from == self.to || now_us - self.start_us >= SLIDE_MS * 1000
    }

    /// Head for `to`, starting from wherever the slide is at `now_us`.
    pub fn retarget(&self, to: (f64, f64), now_us: i64) -> Slide {
        Slide {
            from: self.at(now_us),
            to,
            start_us: now_us,
        }
    }

    pub fn translate(&mut self, dx: f64, dy: f64) {
        self.from = (self.from.0 + dx, self.from.1 + dy);
        self.to = (self.to.0 + dx, self.to.1 + dy);
    }
}

pub(crate) fn cell_pos(cell: Cell) -> (f64, f64) {
    (f64::from(cell.x), f64::from(cell.y))
}

// ---- The widget ----

glib::wrapper! {
    pub struct ArrangementCanvas(ObjectSubclass<imp::ArrangementCanvas>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl Default for ArrangementCanvas {
    fn default() -> Self {
        glib::Object::new()
    }
}

/// Creates the widget for a new tile.
pub type TileFactory = dyn Fn(&CanvasItem) -> gtk::Widget;

impl ArrangementCanvas {
    pub fn new() -> Self {
        Self::default()
    }

    /// How tile widgets are made. What they show is up to the caller, who
    /// brings them up to date after each [`Self::set_devices`] (names
    /// depend on the whole list). Without a factory the canvas uses a
    /// plain placeholder. Setting it drops the existing tiles, so set it
    /// before the first [`Self::set_devices`].
    pub fn set_tile_factory<F: Fn(&CanvasItem) -> gtk::Widget + 'static>(&self, f: F) {
        self.imp().set_factory(Some(std::rc::Rc::new(f)));
    }

    /// Show this computer (V01) and the device list (V04). Entries without
    /// a cell (`WaitingApproval`, `WaitingConfirm`) get no tile.
    pub fn set_devices(&self, local: Option<&LocalIdentity>, devices: &[TileData]) {
        self.imp().set_items(canvas_items(local, devices));
    }

    /// Items currently on the canvas, in `(y, x)` order.
    pub fn items(&self) -> Vec<CanvasItem> {
        self.imp().items()
    }

    pub fn host_key(&self) -> String {
        self.imp().host.borrow().clone()
    }

    pub fn tile(&self, key: &str) -> Option<gtk::Widget> {
        self.imp().tiles.borrow().get(key).map(|t| t.widget.clone())
    }

    /// The host's own tile, e.g. as the anchor of the discovery rings.
    pub fn host_tile(&self) -> Option<gtk::Widget> {
        self.tile(&self.host_key())
    }

    /// Where the host's tile is drawn, in canvas coordinates.
    pub fn host_tile_bounds(&self) -> Option<graphene::Rect> {
        let tile = self.host_tile()?;
        tile.compute_bounds(self)
    }

    /// Back to the automatic scale (the "Fit to Window" button does this).
    pub fn fit_to_window(&self) {
        self.imp().set_user_view(None);
    }

    /// Label of the "Fit to Window" button (text comes from the caller).
    pub fn set_fit_label(&self, label: &str) {
        self.imp().fit_button().set_label(label);
        self.imp().fit_button().set_tooltip_text(Some(label));
    }

    // ---- Requests (signals) ----

    /// Q09: `key` was dropped as `target` says (the `pick_drop` result in
    /// the arrangement's current coordinates: a cell, and the side that
    /// makes room when dropped between two computers). Not emitted for a
    /// drop in place.
    pub fn connect_arrange_drop<F: Fn(&Self, &str, DropTarget) + 'static>(
        &self,
        f: F,
    ) -> glib::SignalHandlerId {
        self.connect_closure(
            "arrange-drop",
            false,
            glib::closure_local!(move |canvas: &Self,
                                       key: String,
                                       x: i32,
                                       y: i32,
                                       push: String| {
                // "" means no push; anything unknown is treated alike.
                let target = DropTarget {
                    cell: Cell::new(x, y),
                    push: push.parse::<Position>().ok(),
                };
                f(canvas, &key, target)
            }),
        )
    }

    /// Q10: an arrow key on a focused tile, or a `canvas.step` menu item.
    pub fn connect_arrange_step<F: Fn(&Self, &str, Position) + 'static>(
        &self,
        f: F,
    ) -> glib::SignalHandlerId {
        self.connect_closure(
            "arrange-step",
            false,
            glib::closure_local!(move |canvas: &Self, key: String, dir: String| {
                if let Ok(dir) = dir.parse::<Position>() {
                    f(canvas, &key, dir)
                }
            }),
        )
    }

    /// Q11 (`canvas.remove`; the caller confirms first).
    pub fn connect_remove_device<F: Fn(&Self, &str) + 'static>(
        &self,
        f: F,
    ) -> glib::SignalHandlerId {
        self.connect_key_signal("remove-device", f)
    }

    /// Q12 (`canvas.identify`).
    pub fn connect_identify_device<F: Fn(&Self, &str) + 'static>(
        &self,
        f: F,
    ) -> glib::SignalHandlerId {
        self.connect_key_signal("identify-device", f)
    }

    /// "Details…" (`canvas.details`).
    pub fn connect_show_details<F: Fn(&Self, &str) + 'static>(
        &self,
        f: F,
    ) -> glib::SignalHandlerId {
        self.connect_key_signal("show-details", f)
    }

    fn connect_key_signal<F: Fn(&Self, &str) + 'static>(
        &self,
        name: &str,
        f: F,
    ) -> glib::SignalHandlerId {
        self.connect_closure(
            name,
            false,
            glib::closure_local!(move |canvas: &Self, key: String| f(canvas, &key)),
        )
    }

    /// Emit Q10 for `key` (what the arrow keys and `canvas.step` do).
    pub fn request_step(&self, key: &str, dir: Position) {
        self.emit_by_name::<()>("arrange-step", &[&key.to_owned(), &dir.to_string()]);
    }

    // ---- A computer dragged in from outside (feature 013) ----

    /// `key`, a computer without a tile, is being dragged and the pointer is
    /// at `point` (canvas pixels; `None` when it is not over the canvas).
    /// Over the canvas the tiles show where it would land (the `pick_entry`
    /// result, with the dashed box on its cell) and that is returned;
    /// elsewhere the preview is taken back and `None` is returned. Also
    /// `None` while the canvas tracks a press of its own, or when `key`
    /// already has a tile.
    ///
    /// From the first call until [`Self::guest_drop`] is answered or
    /// [`Self::guest_cancel`] the view neither zooms nor pans, and the
    /// canvas ignores presses, so that the box stays where the computer
    /// will land.
    pub fn guest_motion(&self, key: &str, point: Option<(f64, f64)>) -> Option<DropTarget> {
        self.imp().guest_motion(key, point)
    }

    /// The dragged computer was let go. Returns where it lands, as last
    /// returned by [`Self::guest_motion`]; the caller asks the daemon (Q17)
    /// and the preview stays until the next [`Self::set_devices`] or, with
    /// no answer, for [`DROP_FALLBACK_MS`]. Without a landing place this is
    /// [`Self::guest_cancel`].
    pub fn guest_drop(&self) -> Option<DropTarget> {
        self.imp().guest_drop()
    }

    /// Take the preview back; nothing changes.
    pub fn guest_cancel(&self) {
        self.imp().guest_cancel();
    }

    /// Scale tiles are drawn with right now (1 is their natural size), for
    /// the picture of a card dragged over the canvas.
    pub fn view_scale(&self) -> f64 {
        self.imp().view_scale()
    }

    /// For the guide animation: with `on`, put the dashed box on the cell a
    /// computer added without dragging would get (`Arrangement::auto_place`)
    /// and return that cell's centre in canvas pixels and the scale tiles
    /// are drawn with. Nothing is previewed and no tile moves. Without `on`
    /// the box goes. It also goes by itself as soon as a computer is dragged
    /// in or the canvas tracks a press of its own, and `None` is returned
    /// while either lasts.
    pub fn guest_hint(&self, on: bool) -> Option<(f64, f64, f64)> {
        self.imp().guest_hint(on)
    }

    /// The box of [`Self::guest_hint`] went because a computer is being
    /// dragged in or the canvas tracks a press of its own.
    pub fn connect_hint_withdrawn<F: Fn(&Self) + 'static>(&self, f: F) -> glib::SignalHandlerId {
        self.connect_closure(
            "hint-withdrawn",
            false,
            glib::closure_local!(move |canvas: &Self| f(canvas)),
        )
    }

    /// Whether the canvas tracks a press of its own right now: a tile is
    /// held or dragged, or the zoomed canvas is panned.
    pub fn is_pressed(&self) -> bool {
        self.imp().is_pressed()
    }

    /// A press the canvas tracked is over, let go or abandoned
    /// ([`Self::is_pressed`] is `false` again).
    pub fn connect_press_ended<F: Fn(&Self) + 'static>(&self, f: F) -> glib::SignalHandlerId {
        self.connect_closure(
            "press-ended",
            false,
            glib::closure_local!(move |canvas: &Self| f(canvas)),
        )
    }

    /// The cell [`Self::guest_hint`] marks right now.
    #[doc(hidden)]
    pub fn hint_cell(&self) -> Option<Cell> {
        self.imp().hint_cell()
    }

    // ---- Driving a drag without a pointer (screenshots, measurements) ----

    /// Press at canvas pixel `p`; `false` when nothing there can be dragged.
    #[doc(hidden)]
    pub fn simulate_press(&self, p: (f64, f64)) -> bool {
        self.imp().press(p)
    }

    /// Move the pressed pointer by `delta` pixels from where it was pressed.
    #[doc(hidden)]
    pub fn simulate_motion(&self, delta: (f64, f64)) {
        self.imp().motion(delta);
    }

    /// Zoom around the canvas pixel `anchor`, like pinching does.
    #[doc(hidden)]
    pub fn simulate_zoom(&self, factor: f64, anchor: (f64, f64)) {
        self.imp().zoom_by(factor, anchor);
    }

    /// Release (`drop = true`) or cancel the simulated drag.
    #[doc(hidden)]
    pub fn simulate_release(&self, drop: bool) {
        if drop {
            self.imp().release();
        } else {
            self.imp().cancel();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn identity(fp: &str) -> LocalIdentity {
        LocalIdentity {
            name: "sample-host".into(),
            address: None,
            fingerprint: fp.into(),
            os: roamkey_ipc::DeviceOs::Macos,
            wallpaper: None,
        }
    }

    fn device(key: &str, cell: Option<Cell>, status: DeviceStatus) -> TileData {
        TileData {
            key: key.into(),
            handle: cell.map(|_| 1),
            fingerprint: Some(key.into()),
            name: format!("sample-{key}"),
            os: None,
            address: None,
            status,
            cell,
            wallpaper: None,
            reachable: true,
            group: true,
        }
    }

    const HOST_FP: &str = "AA:BB";

    fn items3() -> Vec<CanvasItem> {
        canvas_items(
            Some(&identity(HOST_FP)),
            &[
                device("b", Some(Cell::new(1, 0)), DeviceStatus::Connected),
                device("c", Some(Cell::new(-1, 0)), DeviceStatus::Offline),
            ],
        )
    }

    // quickstart §2 "画布": entries without a cell get no tile.
    #[test]
    fn entries_without_a_cell_are_not_on_the_canvas() {
        let items = canvas_items(
            Some(&identity(HOST_FP)),
            &[
                device("b", Some(Cell::new(1, 0)), DeviceStatus::Connected),
                device("w", None, DeviceStatus::WaitingConfirm),
                device("a", None, DeviceStatus::WaitingApproval),
            ],
        );
        let keys: Vec<&str> = items.iter().map(|i| i.key.as_str()).collect();
        assert_eq!(keys, ["aa:bb", "b"]);
        assert!(items[0].is_host());
    }

    // T038: a WaitingApproval entry gets no tile even if it carried a cell.
    #[test]
    fn waiting_for_approval_never_gets_a_tile() {
        let mut stray = device("a", Some(Cell::new(0, 1)), DeviceStatus::WaitingApproval);
        assert!(!on_canvas(&stray));
        let items = canvas_items(Some(&identity(HOST_FP)), &[stray.clone()]);
        assert_eq!(items.len(), 1);
        stray.status = DeviceStatus::WaitingConfirm;
        assert!(!on_canvas(&stray));
        stray.status = DeviceStatus::Offline;
        assert!(on_canvas(&stray), "offline computers keep their cell");
    }

    #[test]
    fn items_are_row_major_and_duplicates_are_dropped() {
        let items = canvas_items(
            Some(&identity(HOST_FP)),
            &[
                device("d", Some(Cell::new(0, 1)), DeviceStatus::Connected),
                device("b", Some(Cell::new(1, 0)), DeviceStatus::Connected),
                device("e", Some(Cell::new(0, -1)), DeviceStatus::Connected),
                device("x", Some(Cell::new(1, 0)), DeviceStatus::Connected),
                device("aa:bb", Some(Cell::new(2, 0)), DeviceStatus::Connected),
            ],
        );
        let keys: Vec<&str> = items.iter().map(|i| i.key.as_str()).collect();
        assert_eq!(keys, ["e", "aa:bb", "b", "d"]);
        let model = model_arrangement(&items);
        assert!(model.is_valid("aa:bb"));
    }

    #[test]
    fn offline_and_unreachable_flags() {
        let items = items3();
        let c = items.iter().find(|i| i.key == "c").unwrap();
        assert!(c.is_offline() && !c.is_unreachable());
        let mut b = device("b", Some(Cell::new(1, 0)), DeviceStatus::Connected);
        b.reachable = false;
        let items = canvas_items(Some(&identity(HOST_FP)), &[b]);
        assert!(items[1].is_unreachable());
        assert!(!items[0].is_offline() && !items[0].is_unreachable());
    }

    // quickstart §2 "画布": pixel ↔ grid conversion.
    #[test]
    fn pixels_and_grid_units_round_trip() {
        let view = View {
            scale: 0.5,
            ox: 300.0,
            oy: 100.0,
        };
        for g in [(0.0, 0.0), (-1.5, 2.25), (3.0, -4.0)] {
            let back = view.px_to_grid(view.grid_to_px(g));
            assert!((back.0 - g.0).abs() < 1e-9 && (back.1 - g.1).abs() < 1e-9);
        }
        // Cell centres map to the centres of their tiles (1.3.2).
        let cell = Cell::new(-2, 1);
        let center = view.cell_rect(cell).center();
        let g = view.px_to_grid(center);
        assert!((g.0 - cell.center().0).abs() < 1e-9 && (g.1 - cell.center().1).abs() < 1e-9);
    }

    // quickstart §2 "画布": no mirroring for right-to-left text. Nothing in
    // the conversion takes a direction; left of the host is always x < 0.
    #[test]
    fn left_stays_left_whatever_the_text_direction() {
        let view = fit_view(
            GridBounds::of(model_arrangement(&items3()).iter().map(|(_, c)| c)).unwrap(),
            800.0,
            300.0,
        );
        let host = view.cell_rect(Cell::ORIGIN);
        let left_of_host = (host.x - 20.0, host.center().1);
        assert!(view.px_to_grid(left_of_host).0 < 0.0);
        assert!(view.cell_rect(Cell::new(-1, 0)).x < host.x);
        assert_eq!(
            arrow_step(gdk::Key::Left, gdk::ModifierType::empty()),
            Some(Position::Left)
        );
        assert_eq!(Cell::ORIGIN.step(Position::Left), Cell::new(-1, 0));
    }

    // quickstart §2 "画布": hit testing.
    #[test]
    fn hit_test_finds_the_tile_and_ignores_gaps() {
        let view = View {
            scale: 1.0,
            ox: 0.0,
            oy: 0.0,
        };
        let tiles = [("a", (0.0, 0.0)), ("b", (1.0, 0.0))];
        assert_eq!(
            hit_test(&view, &tiles, view.cell_rect(Cell::new(1, 0)).center()),
            Some("b")
        );
        assert_eq!(hit_test(&view, &tiles, (5.0, 5.0)), None, "gap");
        assert_eq!(
            hit_test(&view, &tiles, (PITCH.0 * 3.0, 50.0)),
            None,
            "empty cell"
        );
        // The last drawn tile (the lifted one) wins where tiles overlap.
        let tiles = [("a", (0.0, 0.0)), ("b", (0.3, 0.2))];
        assert_eq!(hit_test(&view, &tiles, (150.0, 80.0)), Some("b"));
    }

    // quickstart §2 "画布": automatic scale.
    #[test]
    fn fit_scales_down_but_never_up() {
        let three = GridBounds {
            min: Cell::new(-1, 0),
            max: Cell::new(1, 0),
        };
        let big = fit_view(three, 2000.0, 1000.0);
        assert_eq!(big.scale, MAX_SCALE);
        let small = fit_view(three, 600.0, 400.0);
        // 3 cells + 2 × FIT_PAD = 4 cells across: (600 − 24) / (4 · 200).
        assert!(
            (small.scale - 576.0 / 800.0).abs() < 1e-9,
            "{}",
            small.scale
        );
        // Centred on the content.
        let (x0, _) = small.grid_to_px((-1.5, 0.0));
        let (x1, _) = small.grid_to_px((2.5, 0.0));
        assert!((x0 - (600.0 - x1)).abs() < 1e-9);
        // Everything is inside the canvas.
        for x in -1..=1 {
            let r = small.cell_rect(Cell::new(x, 0));
            assert!(r.x >= 0.0 && r.x + r.w <= 600.0 && r.y >= 0.0 && r.y + r.h <= 400.0);
        }
    }

    // quickstart §2 "画布": zoom only below 96 px.
    #[test]
    fn zoom_is_offered_only_for_small_tiles() {
        let three = GridBounds {
            min: Cell::new(-1, 0),
            max: Cell::new(1, 0),
        };
        assert!(!zoom_allowed(&fit_view(three, 600.0, 400.0)));
        // 30 computers in a 6 × 5 block.
        let thirty = GridBounds {
            min: Cell::new(-2, -2),
            max: Cell::new(3, 2),
        };
        let fit = fit_view(thirty, 600.0, 400.0);
        assert!(fit.tile_width() < ZOOM_BELOW_TILE_WIDTH);
        assert!(zoom_allowed(&fit));
    }

    #[test]
    fn zoom_keeps_the_anchor_and_stays_in_range() {
        let bounds = GridBounds {
            min: Cell::new(-2, -2),
            max: Cell::new(3, 2),
        };
        let fit = fit_view(bounds, 600.0, 400.0);
        let anchor = (420.0, 130.0);
        let zoomed = zoom_view(fit, &fit, 2.0, anchor);
        assert!((zoomed.scale - fit.scale * 2.0).abs() < 1e-9);
        let (a, b) = (fit.px_to_grid(anchor), zoomed.px_to_grid(anchor));
        assert!((a.0 - b.0).abs() < 1e-9 && (a.1 - b.1).abs() < 1e-9);
        assert_eq!(zoom_view(fit, &fit, 0.1, anchor).scale, fit.scale);
        assert_eq!(zoom_view(fit, &fit, 100.0, anchor).scale, MAX_SCALE);
    }

    #[test]
    fn clamped_view_shows_no_space_beyond_large_content() {
        let bounds = GridBounds {
            min: Cell::new(-2, -2),
            max: Cell::new(3, 2),
        };
        let fit = fit_view(bounds, 600.0, 400.0);
        assert_eq!(clamp_view(fit, bounds, 600.0, 400.0).scale, fit.scale);
        let zoomed = View {
            scale: 1.0,
            ox: 5000.0,
            oy: -5000.0,
        };
        let v = clamp_view(zoomed, bounds, 600.0, 400.0);
        let (left, top) = v.grid_to_px((-2.5, -2.5));
        let (right, bottom) = v.grid_to_px((4.5, 3.5));
        assert!(left <= 0.0 && right >= 600.0 && top <= 0.0 && bottom >= 400.0);
        assert!(left.abs() < 1e-9, "pulled back to the left edge");
        assert!(
            (bottom - 400.0).abs() < 1e-9,
            "pulled down to the bottom edge"
        );
    }

    #[test]
    fn drags_start_beyond_eight_pixels() {
        assert!(!exceeds_drag_threshold(0.0, 0.0));
        assert!(!exceeds_drag_threshold(8.0, 0.0));
        assert!(!exceeds_drag_threshold(5.0, 6.0));
        assert!(exceeds_drag_threshold(6.0, 6.0));
        assert!(exceeds_drag_threshold(0.0, -9.0));
    }

    #[test]
    fn dragging_left_of_the_host_targets_the_left_cell() {
        let items = canvas_items(
            Some(&identity(HOST_FP)),
            &[device("b", Some(Cell::new(1, 0)), DeviceStatus::Connected)],
        );
        let model = model_arrangement(&items);
        let view = View {
            scale: 0.5,
            ox: 300.0,
            oy: 100.0,
        };
        // Drag b two cells to the left: from (1, 0) to (-1, 0).
        let pos = dragged_pos(&view, (1.0, 0.0), (-2.0 * 0.5 * PITCH.0, 0.0));
        assert_eq!(pos, (-1.0, 0.0));
        let target = model.pick_target("b", tile_center(pos));
        assert_eq!(target, Cell::new(-1, 0));
        let shown = preview(&model, "aa:bb", "b", target);
        assert_eq!(shown.get("b"), Some(Cell::new(-1, 0)));
        assert_eq!(shown.get("aa:bb"), Some(Cell::ORIGIN));
    }

    #[test]
    fn preview_of_the_host_keeps_the_others_in_place() {
        // Host A at 0, B at 1, C at 2; drag A onto the free cell (3, 0).
        let model: Arrangement = [
            ("a".to_owned(), Cell::new(0, 0)),
            ("b".to_owned(), Cell::new(1, 0)),
            ("c".to_owned(), Cell::new(2, 0)),
        ]
        .into_iter()
        .collect();
        let shown = preview(&model, "a", "a", Cell::new(3, 0));
        // The drop normalises around A; the preview does not.
        assert_eq!(shown.get("a"), Some(Cell::new(3, 0)));
        assert_eq!(shown.get("c"), Some(Cell::new(2, 0)));
        assert_eq!(shown.get("b"), Some(Cell::new(1, 0)));
        // A swap is shown as a swap.
        let shown = preview(&model, "a", "c", Cell::new(1, 0));
        assert_eq!(shown.get("c"), Some(Cell::new(1, 0)));
        assert_eq!(shown.get("b"), Some(Cell::new(2, 0)));
    }

    #[test]
    fn preview_between_two_tiles_moves_only_the_side_making_room() {
        // Host A, B and C in a row, D under B (contracts 1.3.2).
        let model: Arrangement = [
            ("a".to_owned(), Cell::new(0, 0)),
            ("b".to_owned(), Cell::new(1, 0)),
            ("c".to_owned(), Cell::new(2, 0)),
            ("d".to_owned(), Cell::new(1, 1)),
        ]
        .into_iter()
        .collect();
        let view = View {
            scale: 0.5,
            ox: 300.0,
            oy: 100.0,
        };
        let row = |shown: &Arrangement| ["a", "b", "c", "d"].map(|k| shown.get(k).unwrap());
        // D dragged half a cell left and one cell up: its centre is on the
        // edge between A and B. A makes room to the left.
        let pos = dragged_pos(&view, (1.0, 1.0), (-0.5 * 0.5 * PITCH.0, -0.5 * PITCH.1));
        assert_eq!(pos, (0.5, 0.0));
        let target = model.pick_drop("d", tile_center(pos));
        assert_eq!(
            target,
            DropTarget {
                cell: Cell::new(0, 0),
                push: Some(Position::Left),
            }
        );
        let shown = preview(&model, "a", "d", target);
        assert_eq!(
            row(&shown),
            [(-1, 0), (1, 0), (2, 0), (0, 0)].map(|(x, y)| Cell::new(x, y))
        );
        // Shifted by the preview offset, the row of four spans the three's
        // range plus half a cell on each side: exactly the padding the
        // frozen view keeps free, so nothing is cut off.
        let offset = preview_offset(target);
        assert_eq!(offset, (0.5, 0.0));
        let xs = row(&shown).map(|c| f64::from(c.x) + offset.0);
        let left = xs.iter().copied().fold(f64::INFINITY, f64::min);
        let right = xs.iter().copied().fold(f64::NEG_INFINITY, f64::max) + 1.0;
        assert_eq!((left, right), (-0.5, 3.5));
        let bounds = GridBounds::of(model.iter().map(|(_, c)| c)).unwrap();
        let (x0, _, x1, _) = bounds.extent();
        assert!(
            x0 <= left && right <= x1,
            "{left}..{right} outside {x0}..{x1}"
        );
        // The dashed box (on the landing cell, shifted alike) is centred on
        // the dragged tile's centre, the edge between A and B.
        let box_center = f64::from(target.cell.x) + offset.0 + 0.5;
        assert_eq!(box_center, tile_center(pos).0);
        // Between B and C: C makes room to the right.
        let pos = dragged_pos(&view, (1.0, 1.0), (0.5 * 0.5 * PITCH.0, -0.5 * PITCH.1));
        let target = model.pick_drop("d", tile_center(pos));
        assert_eq!(
            target,
            DropTarget {
                cell: Cell::new(2, 0),
                push: Some(Position::Right),
            }
        );
        let shown = preview(&model, "a", "d", target);
        assert_eq!(
            row(&shown),
            [(0, 0), (1, 0), (3, 0), (2, 0)].map(|(x, y)| Cell::new(x, y))
        );
        // On the middle of B: a swap, as before.
        let pos = dragged_pos(&view, (1.0, 1.0), (0.0, -0.5 * PITCH.1));
        let target = model.pick_drop("d", tile_center(pos));
        assert_eq!(target, DropTarget::cell(Cell::new(1, 0)));
        let shown = preview(&model, "a", "d", target);
        assert_eq!(shown.get("b"), Some(Cell::new(1, 1)));
        assert_eq!(shown.get("d"), Some(Cell::new(1, 0)));
    }

    #[test]
    fn preview_offset_is_half_a_cell_against_push() {
        let at = |push| DropTarget {
            cell: Cell::new(3, -2),
            push,
        };
        assert_eq!(preview_offset(at(None)), (0.0, 0.0));
        assert_eq!(preview_offset(at(Some(Position::Left))), (0.5, 0.0));
        assert_eq!(preview_offset(at(Some(Position::Right))), (-0.5, 0.0));
        assert_eq!(preview_offset(at(Some(Position::Top))), (0.0, 0.5));
        assert_eq!(preview_offset(at(Some(Position::Bottom))), (0.0, -0.5));
    }

    // Feature 013, contracts U13-01: a card dragged in from below.
    #[test]
    fn preview_of_a_newcomer_moves_only_the_side_making_room() {
        // Host A with B, C and D to its right.
        let model: Arrangement = [
            ("a".to_owned(), Cell::new(0, 0)),
            ("b".to_owned(), Cell::new(1, 0)),
            ("c".to_owned(), Cell::new(2, 0)),
            ("d".to_owned(), Cell::new(3, 0)),
        ]
        .into_iter()
        .collect();
        let view = View {
            scale: 0.5,
            ox: 300.0,
            oy: 100.0,
        };
        let row = |shown: &Arrangement| ["a", "b", "c", "d", "new"].map(|k| shown.get(k).unwrap());
        let cells = |xs: [i32; 5]| xs.map(|x| Cell::new(x, 0));
        // The pointer on the empty cell left of the host: it lands there.
        let pointer = view.cell_rect(Cell::new(-1, 0)).center();
        let target = model.pick_entry(view.px_to_grid(pointer));
        assert_eq!(target, DropTarget::cell(Cell::new(-1, 0)));
        let shown = preview_entry(&model, "a", "new", target);
        assert_eq!(row(&shown), cells([0, 1, 2, 3, -1]));
        assert_eq!(preview_offset(target), (0.0, 0.0));
        // On the edge between the host and B: the host is the shorter side
        // and makes room. The entry itself normalises around the host; the
        // preview leaves B, C and D where they are.
        let edge = view.grid_to_px((1.0, 0.5));
        let target = model.pick_entry(view.px_to_grid(edge));
        assert_eq!(
            target,
            DropTarget {
                cell: Cell::new(0, 0),
                push: Some(Position::Left),
            }
        );
        let entered = model.apply_entry("a", "new", target);
        assert_eq!(entered.get("a"), Some(Cell::ORIGIN));
        assert_eq!(entered.get("new"), Some(Cell::new(1, 0)));
        let shown = preview_entry(&model, "a", "new", target);
        assert_eq!(row(&shown), cells([-1, 1, 2, 3, 0]));
        // Shifted by the preview offset the dashed box is centred on the
        // pointer, as for a tile dragged on the canvas.
        let offset = preview_offset(target);
        let box_center = f64::from(target.cell.x) + offset.0 + 0.5;
        assert_eq!(box_center, view.px_to_grid(edge).0);
        // On the middle of B: nobody is swapped or pushed away.
        let target = model.pick_entry(Cell::new(1, 0).center());
        assert_eq!(target.push, None);
        let shown = preview_entry(&model, "a", "new", target);
        assert_eq!(&row(&shown)[..4], &cells([0, 1, 2, 3, 0])[..4]);
        assert_eq!(shown.get("new"), Some(target.cell));
        assert!(model.key_at(target.cell).is_none());
        // A computer that already has a tile is nobody's guest.
        assert_eq!(preview_entry(&model, "a", "c", target), model);
    }

    #[test]
    fn seams_only_between_side_by_side_tiles() {
        let model: Arrangement = [
            ("a".to_owned(), Cell::new(0, 0)),
            ("b".to_owned(), Cell::new(1, 0)),
            ("c".to_owned(), Cell::new(1, 1)),
            ("d".to_owned(), Cell::new(2, 2)),
        ]
        .into_iter()
        .collect();
        let view = View::default();
        let seams = seam_rects(&view, &model);
        // a|b and b/c; c–d only touch diagonally.
        assert_eq!(seams.len(), 2);
        let vertical = seams.iter().find(|r| r.w == SEAM_THICKNESS).unwrap();
        assert!((vertical.center().0 - PITCH.0).abs() < 1e-9);
        let horizontal = seams.iter().find(|r| r.h == SEAM_THICKNESS).unwrap();
        assert!((horizontal.center().1 - PITCH.1).abs() < 1e-9);
    }

    #[test]
    fn only_plain_arrow_keys_step() {
        let none = gdk::ModifierType::empty();
        assert_eq!(arrow_step(gdk::Key::Up, none), Some(Position::Top));
        assert_eq!(arrow_step(gdk::Key::KP_Down, none), Some(Position::Bottom));
        assert_eq!(arrow_step(gdk::Key::Right, none), Some(Position::Right));
        assert_eq!(arrow_step(gdk::Key::Tab, none), None);
        for m in [
            gdk::ModifierType::SHIFT_MASK,
            gdk::ModifierType::CONTROL_MASK,
            gdk::ModifierType::ALT_MASK,
            gdk::ModifierType::META_MASK,
        ] {
            assert_eq!(arrow_step(gdk::Key::Left, m), None);
        }
        // Lock keys are not modifiers.
        assert_eq!(
            arrow_step(gdk::Key::Left, gdk::ModifierType::LOCK_MASK),
            Some(Position::Left)
        );
    }

    #[test]
    fn slides_ease_and_retarget() {
        let s = Slide {
            from: (0.0, 0.0),
            to: (2.0, 0.0),
            start_us: 1_000,
        };
        assert_eq!(s.at(1_000), (0.0, 0.0));
        assert_eq!(s.at(1_000 + SLIDE_MS * 1000), (2.0, 0.0));
        let mid = s.at(1_000 + SLIDE_MS * 500);
        assert!(
            mid.0 > 1.0 && mid.0 < 2.0,
            "ease-out is past halfway: {mid:?}"
        );
        assert!(!s.done(1_000) && s.done(1_000 + SLIDE_MS * 1000));
        let r = s.retarget((0.0, 1.0), 1_000 + SLIDE_MS * 500);
        assert_eq!(r.from, mid);
        assert!(Slide::still((1.0, 1.0)).done(0));
    }

    #[test]
    fn the_view_glides_between_two_arrangements() {
        let (a, b) = (
            View {
                scale: 1.0,
                ox: 0.0,
                oy: 40.0,
            },
            View {
                scale: 0.5,
                ox: 200.0,
                oy: 40.0,
            },
        );
        assert_eq!(glide_view(a, b, 0), a);
        assert_eq!(glide_view(a, b, SLIDE_MS * 1000), b);
        assert_eq!(glide_view(a, b, SLIDE_MS * 9000), b);
        let mid = glide_view(a, b, SLIDE_MS * 500);
        assert!(mid.ox > 100.0 && mid.ox < 200.0 && mid.oy == 40.0);
    }

    #[test]
    fn host_key_matches_the_daemon() {
        assert_eq!(host_key(" Sample-Name "), "sample-name");
        let fp = "A7:42:1C:E9:5B:03:F8:6D:92:B4:17:C0:3E:A5:48:D1:6F:2B:90:E3:C7:58:0A:14:BD:66:F1:29:83:4E:D7:C5";
        assert_eq!(host_key(fp), fp.to_lowercase());
        assert_eq!(
            step_target("k", Position::Top).get::<(String, String)>(),
            Some(("k".into(), "top".into()))
        );
    }
}
