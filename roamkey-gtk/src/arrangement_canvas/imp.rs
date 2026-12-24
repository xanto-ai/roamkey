//! Widget side of the arrangement canvas: owns the tile widgets, lays
//! them out with a scale transform, and handles drag, pan, zoom and keys.
//!
//! Drawing order (back to front): the CSS background of the canvas,
//! seams, the dashed drop target, resting tiles, the lifted tile, the
//! "Fit to Window" button.

use std::{
    cell::{Cell as StdCell, OnceCell, RefCell},
    collections::BTreeMap,
    rc::Rc,
    sync::OnceLock,
    time::Duration,
};

use gtk::{gio, glib, glib::subclass::Signal, graphene, gsk, prelude::*, subclass::prelude::*};
use roamkey_ipc::{
    Position,
    arrangement::{Arrangement, Cell, DropTarget},
};

use super::{
    ACTION_GROUP, CLASS_HOST, CLASS_LIFTED, CLASS_OFFLINE, CLASS_TILE, CLASS_UNREACHABLE,
    CanvasItem, DROP_FALLBACK_MS, GridBounds, Rect, SLIDE_MS, Slide, TILE_SIZE, TileFactory, View,
    arrow_step, cell_pos, clamp_view, dragged_pos, exceeds_drag_threshold, fit_view, glide_view,
    hit_test, model_arrangement, preview, preview_entry, preview_offset, seam_rects, tile_center,
    zoom_allowed, zoom_view,
};

/// One tile widget and where it is heading.
pub struct Tile {
    pub widget: gtk::Widget,
    pub item: CanvasItem,
    pub slide: Slide,
}

/// A press on the canvas, possibly turned into a drag.
#[derive(Clone, Debug)]
struct Drag {
    /// The pressed tile; `None` pans the (zoomed) view.
    key: Option<String>,
    delta: (f64, f64),
    active: bool,
    /// Top-left (grid units) of the pressed tile at the press.
    start_pos: (f64, f64),
    /// The view is frozen for the whole drag.
    start_view: View,
    /// The tile's own cursor, replaced while it is held.
    cursor: Option<gtk::gdk::Cursor>,
    /// The current `pick_drop` result: the dashed box sits on its cell.
    target: Option<DropTarget>,
}

/// A computer without a tile that is dragged in from outside the canvas
/// (a pending card of the main window, feature 013).
#[derive(Clone, Debug)]
struct Guest {
    key: String,
    /// The view is frozen from the first motion until the drop is answered.
    view: View,
    /// Where the pointer is on the canvas; `None` outside it.
    point: Option<(f64, f64)>,
    /// The current `pick_entry` result: the dashed box sits on its cell.
    target: Option<DropTarget>,
    /// Let go on `target`: the preview waits for the daemon's answer.
    dropped: bool,
}

#[derive(Default)]
pub struct ArrangementCanvas {
    pub tiles: RefCell<BTreeMap<String, Tile>>,
    pub host: RefCell<String>,
    /// The daemon's arrangement (V04), host at the origin.
    model: RefCell<Arrangement>,
    /// Where tiles are shown: the model, or a drag preview, or the
    /// preview of a drop the daemon has not answered yet.
    display: RefCell<Arrangement>,
    /// Grid units the whole display is shifted by: half a cell while an
    /// insertion is previewed (`preview_offset`), else zero. Tiles slide to
    /// their cell plus this; seams and the dashed box are drawn with it.
    display_offset: StdCell<(f64, f64)>,
    /// Last view used for allocation (hit tests use the same one).
    view: StdCell<View>,
    /// `Some` after the user zoomed or panned.
    pub user_view: StdCell<Option<View>>,
    /// The view the canvas is gliding away from (towards the fitted one)
    /// and since when, so that a new arrangement does not make it jump.
    glide: StdCell<Option<(View, i64)>>,
    size: StdCell<(f64, f64)>,
    drag: RefCell<Option<Drag>>,
    /// Never together with an active `drag`: `press` refuses while a guest
    /// is dragged, `guest_motion` while a press is tracked.
    guest: RefCell<Option<Guest>>,
    /// The cell marked for the guide animation (`guest_hint`): the dashed
    /// box without a preview. Never together with a tracked press or a
    /// guest; both withdraw it.
    hint: StdCell<Option<Cell>>,
    /// Bumped on every V04; a pending drop's fallback timer checks it.
    generation: StdCell<u64>,
    seams: RefCell<Vec<gtk::Box>>,
    drop_box: OnceCell<gtk::Box>,
    fit_button: OnceCell<gtk::Button>,
    drag_gesture: OnceCell<gtk::GestureDrag>,
    zoom_start: StdCell<Option<View>>,
    factory: RefCell<Option<Rc<TileFactory>>>,
    tick: RefCell<Option<gtk::TickCallbackId>>,
}

#[glib::object_subclass]
impl ObjectSubclass for ArrangementCanvas {
    const NAME: &'static str = "RoamKeyArrangementCanvas";
    type Type = super::ArrangementCanvas;
    type ParentType = gtk::Widget;

    fn class_init(klass: &mut Self::Class) {
        klass.set_css_name("arrangementcanvas");
        klass.set_accessible_role(gtk::AccessibleRole::Group);
    }
}

impl ObjectImpl for ArrangementCanvas {
    fn signals() -> &'static [Signal] {
        static SIGNALS: OnceLock<Vec<Signal>> = OnceLock::new();
        SIGNALS.get_or_init(|| {
            vec![
                // key, x, y, push ("" when dropped on a cell; otherwise
                // the side that makes room, written as for arrange-step)
                Signal::builder("arrange-drop")
                    .param_types([
                        String::static_type(),
                        i32::static_type(),
                        i32::static_type(),
                        String::static_type(),
                    ])
                    .build(),
                // key, dir ("left", "right", "top", "bottom")
                Signal::builder("arrange-step")
                    .param_types([String::static_type(), String::static_type()])
                    .build(),
                Signal::builder("remove-device")
                    .param_types([String::static_type()])
                    .build(),
                Signal::builder("identify-device")
                    .param_types([String::static_type()])
                    .build(),
                Signal::builder("show-details")
                    .param_types([String::static_type()])
                    .build(),
                // The `guest_hint` box went because a drag started.
                Signal::builder("hint-withdrawn").build(),
                // A press the canvas tracked is over (let go or abandoned).
                Signal::builder("press-ended").build(),
            ]
        })
    }

    fn constructed(&self) {
        self.parent_constructed();
        let obj = self.obj();
        obj.add_css_class("arrangement-canvas");
        // The grid is never mirrored (spec edge case). GTK does not pass this
        // on to children: the tiles keep following the language.
        obj.set_direction(gtk::TextDirection::Ltr);
        obj.set_overflow(gtk::Overflow::Hidden);
        obj.set_hexpand(true);
        obj.set_vexpand(true);

        let drop_box = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        drop_box.add_css_class("arrangement-drop-target");
        drop_box.set_can_target(false);
        drop_box.set_can_focus(false);
        drop_box.set_parent(&*obj);
        drop_box.set_child_visible(false);
        let _ = self.drop_box.set(drop_box);

        let fit = gtk::Button::new();
        fit.add_css_class("arrangement-fit");
        fit.add_css_class("osd");
        fit.set_parent(&*obj);
        fit.set_visible(false);
        fit.connect_clicked(glib::clone!(
            #[weak]
            obj,
            move |_| obj.fit_to_window()
        ));
        let _ = self.fit_button.set(fit);

        self.install_actions();
        self.install_controllers();
    }

    fn dispose(&self) {
        if let Some(id) = self.tick.take() {
            id.remove();
        }
        for (_, tile) in std::mem::take(&mut *self.tiles.borrow_mut()) {
            tile.widget.unparent();
        }
        for seam in self.seams.take() {
            seam.unparent();
        }
        if let Some(b) = self.drop_box.get() {
            b.unparent();
        }
        if let Some(b) = self.fit_button.get() {
            b.unparent();
        }
    }
}

impl WidgetImpl for ArrangementCanvas {
    fn measure(&self, orientation: gtk::Orientation, _for_size: i32) -> (i32, i32, i32, i32) {
        // Natural size: the arrangement at full scale, within reason; the
        // canvas scales down to whatever it gets.
        let bounds = self.bounds();
        let (min, nat) = match orientation {
            gtk::Orientation::Horizontal => {
                let cells = f64::from(bounds.max.x - bounds.min.x + 2);
                (160, (cells * super::PITCH.0).min(760.0) as i32)
            }
            _ => {
                let cells = f64::from(bounds.max.y - bounds.min.y + 2);
                (100, (cells * super::PITCH.1).min(440.0) as i32)
            }
        };
        (min, nat.max(min), -1, -1)
    }

    fn size_allocate(&self, width: i32, height: i32, _baseline: i32) {
        let (w, h) = (f64::from(width), f64::from(height));
        self.size.set((w, h));
        let view = self.current_view();
        self.view.set(view);
        let now = glib::monotonic_time();

        let lifted = self.lifted_key();
        let drag = self.drag.borrow().clone();
        for (key, tile) in self.tiles.borrow().iter() {
            let pos = match (&drag, lifted.as_deref() == Some(key)) {
                (Some(d), true) => dragged_pos(&d.start_view, d.start_pos, d.delta),
                _ => tile.slide.at(now),
            };
            allocate_scaled(&tile.widget, view.tile_rect(pos));
        }

        // Seams and the dashed box follow the display's offset (the tiles
        // already have it in their slides).
        let (dx, dy) = self.display_offset.get();
        let shifted = View {
            ox: view.ox + view.scale * super::PITCH.0 * dx,
            oy: view.oy + view.scale * super::PITCH.1 * dy,
            ..view
        };
        let rects = seam_rects(&shifted, &self.display.borrow());
        for (seam, rect) in self.seams.borrow().iter().zip(rects) {
            allocate_plain(seam.upcast_ref(), rect);
        }

        if let Some(drop_box) = self.drop_box.get() {
            if let Some(target) = self.drop_target() {
                allocate_plain(drop_box.upcast_ref(), shifted.cell_rect(target));
            } else if let Some(cell) = self.hint.get() {
                // A hint belongs to the model, not to a preview.
                allocate_plain(drop_box.upcast_ref(), view.cell_rect(cell));
            }
        }

        if let Some(fit) = self.fit_button.get().filter(|f| f.is_visible()) {
            let (_, nat_w, _, _) = fit.measure(gtk::Orientation::Horizontal, -1);
            let (_, nat_h, _, _) = fit.measure(gtk::Orientation::Vertical, nat_w);
            let margin = 10.0;
            allocate_plain(
                fit.upcast_ref(),
                Rect {
                    x: w - f64::from(nat_w) - margin,
                    y: h - f64::from(nat_h) - margin,
                    w: f64::from(nat_w),
                    h: f64::from(nat_h),
                },
            );
        }
    }

    fn snapshot(&self, snapshot: &gtk::Snapshot) {
        let obj = self.obj();
        for seam in self.seams.borrow().iter() {
            obj.snapshot_child(seam, snapshot);
        }
        if let Some(drop_box) = self.drop_box.get() {
            obj.snapshot_child(drop_box, snapshot);
        }
        let lifted = self.lifted_key();
        let tiles = self.tiles.borrow();
        for (key, tile) in tiles.iter() {
            if lifted.as_deref() != Some(key) {
                obj.snapshot_child(&tile.widget, snapshot);
            }
        }
        if let Some(tile) = lifted.and_then(|k| tiles.get(&k)) {
            obj.snapshot_child(&tile.widget, snapshot);
        }
        if let Some(fit) = self.fit_button.get() {
            obj.snapshot_child(fit, snapshot);
        }
    }
}

/// Give `widget` at least its minimum size and scale it into `rect`.
fn allocate_scaled(widget: &gtk::Widget, rect: Rect) {
    let (min_w, _, _, _) = widget.measure(gtk::Orientation::Horizontal, -1);
    let base_w = f64::from(min_w).max(TILE_SIZE.0);
    let (min_h, _, _, _) = widget.measure(gtk::Orientation::Vertical, base_w as i32);
    let base_h = f64::from(min_h).max(TILE_SIZE.1);
    let transform = gsk::Transform::new()
        .translate(&graphene::Point::new(rect.x as f32, rect.y as f32))
        .scale((rect.w / base_w) as f32, (rect.h / base_h) as f32);
    widget.allocate(base_w as i32, base_h as i32, -1, Some(transform));
}

/// Allocate `widget` unscaled at `rect` (rounded to whole pixels).
fn allocate_plain(widget: &gtk::Widget, rect: Rect) {
    let transform = gsk::Transform::new().translate(&graphene::Point::new(
        rect.x.round() as f32,
        rect.y.round() as f32,
    ));
    widget.allocate(
        rect.w.round().max(0.0) as i32,
        rect.h.round().max(0.0) as i32,
        -1,
        Some(transform),
    );
}

impl ArrangementCanvas {
    pub fn fit_button(&self) -> &gtk::Button {
        self.fit_button.get().expect("constructed")
    }

    pub fn items(&self) -> Vec<CanvasItem> {
        let mut items: Vec<CanvasItem> = self
            .tiles
            .borrow()
            .values()
            .map(|t| t.item.clone())
            .collect();
        items.sort_by_key(|i| (i.cell.y, i.cell.x));
        items
    }

    fn bounds(&self) -> GridBounds {
        GridBounds::of(self.model.borrow().iter().map(|(_, c)| c)).unwrap_or(GridBounds {
            min: Cell::ORIGIN,
            max: Cell::ORIGIN,
        })
    }

    fn fit(&self) -> View {
        let (w, h) = self.size.get();
        fit_view(self.bounds(), w, h)
    }

    /// The view to lay out with: frozen while dragging, else the user's
    /// zoom (when still allowed), else the fitted view.
    fn current_view(&self) -> View {
        if let Some(g) = self.guest.borrow().as_ref() {
            return g.view;
        }
        if let Some(d) = self
            .drag
            .borrow()
            .as_ref()
            .filter(|d| d.active && d.key.is_some())
        {
            return d.start_view;
        }
        let fit = self.fit();
        match self.user_view.get() {
            None => match self.glide.get() {
                Some((from, start)) => glide_view(from, fit, glib::monotonic_time() - start),
                None => fit,
            },
            Some(v) if zoom_allowed(&fit) => {
                let (w, h) = self.size.get();
                clamp_view(v, self.bounds(), w, h)
            }
            Some(_) => {
                // Tiles are big enough again (window grew, fewer computers):
                // drop the zoom, but not from inside an allocation.
                let obj = self.obj();
                glib::idle_add_local_once(glib::clone!(
                    #[weak]
                    obj,
                    move || obj.fit_to_window()
                ));
                fit
            }
        }
    }

    /// Glide from `from` to wherever the automatic view is now.
    fn glide_from(&self, from: View) {
        let animate = self.obj().is_mapped();
        let glide = animate && self.user_view.get().is_none() && from != self.fit();
        self.glide
            .set(glide.then(|| (from, glib::monotonic_time())));
    }

    pub fn set_user_view(&self, view: Option<View>) {
        self.user_view.set(view);
        if let Some(fit) = self.fit_button.get() {
            fit.set_visible(view.is_some());
        }
        self.obj().queue_allocate();
    }

    fn lifted_key(&self) -> Option<String> {
        self.drag
            .borrow()
            .as_ref()
            .filter(|d| d.active)
            .and_then(|d| d.key.clone())
    }

    fn drop_target(&self) -> Option<Cell> {
        if let Some(g) = self.guest.borrow().as_ref() {
            return g.target.map(|t| t.cell);
        }
        self.drag
            .borrow()
            .as_ref()
            .filter(|d| d.active && d.key.is_some())
            .and_then(|d| d.target)
            .map(|t| t.cell)
    }

    // ---- Tiles ----

    pub fn set_factory(&self, factory: Option<Rc<TileFactory>>) {
        self.factory.replace(factory);
        // Rebuild every tile with the new factory.
        let items = self.items();
        for (_, tile) in std::mem::take(&mut *self.tiles.borrow_mut()) {
            tile.widget.unparent();
        }
        if !items.is_empty() {
            self.set_items(items);
        }
    }

    fn make_tile(&self, item: &CanvasItem) -> gtk::Widget {
        let factory = self.factory.borrow().clone();
        let widget = match factory {
            Some(f) => f(item),
            None => placeholder(item),
        };
        widget.add_css_class(CLASS_TILE);
        widget.set_focusable(true);
        widget
    }

    /// Replace the model with V01 + V04. Animates every tile from where it
    /// is shown now; the coordinates are shifted so that a renormalisation
    /// (host moved) does not make the canvas jump.
    pub fn set_items(&self, items: Vec<CanvasItem>) {
        let obj = self.obj();
        let host = items
            .iter()
            .find(|i| i.is_host())
            .map(|i| i.key.clone())
            .unwrap_or_default();
        let model = model_arrangement(&items);
        self.generation.set(self.generation.get() + 1);

        // Where the host is shown now vs. where it will be.
        let shift = match (self.display.borrow().get(&host), model.get(&host)) {
            (Some(old), Some(new)) => (f64::from(new.x - old.x), f64::from(new.y - old.y)),
            _ => (0.0, 0.0),
        };
        if shift != (0.0, 0.0) {
            for tile in self.tiles.borrow_mut().values_mut() {
                tile.slide.translate(shift.0, shift.1);
            }
            let move_view = |v: View| View {
                ox: v.ox - v.scale * super::PITCH.0 * shift.0,
                oy: v.oy - v.scale * super::PITCH.1 * shift.1,
                ..v
            };
            if let Some(v) = self.user_view.get() {
                self.user_view.set(Some(move_view(v)));
            }
            self.view.set(move_view(self.view.get()));
            if let Some(d) = self.drag.borrow_mut().as_mut() {
                d.start_pos = (d.start_pos.0 + shift.0, d.start_pos.1 + shift.1);
                d.start_view = move_view(d.start_view);
            }
            if let Some(g) = self.guest.borrow_mut().as_mut() {
                g.view = move_view(g.view);
            }
        }

        // Drop tiles that left.
        {
            let mut tiles = self.tiles.borrow_mut();
            let gone: Vec<String> = tiles
                .keys()
                .filter(|k| !items.iter().any(|i| &i.key == *k))
                .cloned()
                .collect();
            for key in gone {
                if let Some(tile) = tiles.remove(&key) {
                    tile.widget.unparent();
                }
            }
        }

        for item in &items {
            let existing = self.tiles.borrow().get(&item.key).map(|t| t.widget.clone());
            let widget = match existing {
                Some(w) => w,
                None => {
                    let widget = self.make_tile(item);
                    widget.set_parent(&*obj);
                    self.tiles.borrow_mut().insert(
                        item.key.clone(),
                        Tile {
                            widget: widget.clone(),
                            item: item.clone(),
                            slide: Slide::still(cell_pos(item.cell)),
                        },
                    );
                    widget
                }
            };
            set_class(&widget, CLASS_HOST, item.is_host());
            set_class(&widget, CLASS_OFFLINE, item.is_offline());
            set_class(&widget, CLASS_UNREACHABLE, item.is_unreachable());
            if let Some(tile) = self.tiles.borrow_mut().get_mut(&item.key) {
                tile.item = item.clone();
            }
        }
        self.reorder_for_focus(&items);

        self.host.replace(host);
        self.model.replace(model.clone());
        if self.hint.get().is_some() {
            self.hint.set(Some(model.auto_place()));
        }

        // A computer still dragged in from outside continues against the new
        // model. Any other guest is over: the list answers its drop, or the
        // computer got its tile some other way.
        let guest = self.guest.borrow().as_ref().map(|g| g.dropped);
        if guest == Some(false) && !model.contains(&self.guest_key()) {
            // Shown again even on the same landing place: the others moved.
            if let Some(g) = self.guest.borrow_mut().as_mut() {
                g.target = None;
            }
            if self.pick_for_guest().is_none() {
                self.show_for_guest();
            }
            obj.queue_resize();
            return;
        }
        self.clear_guest();

        // A drag in progress continues against the new model.
        let dragging = self
            .drag
            .borrow()
            .as_ref()
            .map(|d| (d.key.clone(), d.active));
        match dragging {
            Some((Some(key), _)) if !self.tiles.borrow().contains_key(&key) => self.cancel(),
            Some((Some(_), true)) => {
                if let Some(d) = self.drag.borrow_mut().as_mut() {
                    d.target = None;
                }
                let delta = self.drag.borrow().as_ref().map(|d| d.delta);
                if let Some(delta) = delta {
                    self.motion(delta);
                }
            }
            _ => {
                self.glide_from(self.view.get());
                self.show(model, (0.0, 0.0));
            }
        }
        obj.queue_resize();
    }

    /// Row-major child order, so that Tab walks the tiles in reading order
    /// of the (never mirrored) grid.
    fn reorder_for_focus(&self, items: &[CanvasItem]) {
        let tiles = self.tiles.borrow();
        let mut previous: Option<gtk::Widget> = None;
        for item in items {
            if let Some(tile) = tiles.get(&item.key) {
                match &previous {
                    Some(p) => tile.widget.insert_after(&*self.obj(), Some(p)),
                    None => tile.widget.insert_after(&*self.obj(), gtk::Widget::NONE),
                }
                previous = Some(tile.widget.clone());
            }
        }
    }

    /// Slide every tile to its place in `cells`.
    /// Show `cells`, everything shifted by `offset` grid units (non-zero
    /// only for an insertion preview, see `preview_offset`).
    fn show(&self, cells: Arrangement, offset: (f64, f64)) {
        let now = glib::monotonic_time();
        let animate = self.obj().is_mapped();
        let lifted = self.lifted_key();
        for (key, tile) in self.tiles.borrow_mut().iter_mut() {
            let Some(cell) = cells.get(key) else { continue };
            let (x, y) = cell_pos(cell);
            let to = (x + offset.0, y + offset.1);
            if lifted.as_deref() == Some(key) {
                // Follows the pointer; picks up its slide on release.
                tile.slide = Slide::still(to);
            } else if tile.slide.to != to {
                tile.slide = if animate {
                    tile.slide.retarget(to, now)
                } else {
                    Slide::still(to)
                };
            }
        }
        self.sync_seams(&cells);
        self.display.replace(cells);
        self.display_offset.set(offset);
        self.start_ticking();
        self.obj().queue_allocate();
    }

    /// One seam widget per pair of side-by-side tiles.
    fn sync_seams(&self, cells: &Arrangement) {
        let wanted = cells.seams().len();
        let mut seams = self.seams.borrow_mut();
        while seams.len() > wanted {
            if let Some(seam) = seams.pop() {
                seam.unparent();
            }
        }
        while seams.len() < wanted {
            let seam = gtk::Box::new(gtk::Orientation::Horizontal, 0);
            seam.add_css_class("arrangement-seam");
            seam.set_can_target(false);
            seam.set_can_focus(false);
            // Seams sit behind every tile.
            seam.insert_after(&*self.obj(), gtk::Widget::NONE);
            seams.push(seam);
        }
    }

    fn start_ticking(&self) {
        if self.tick.borrow().is_some() {
            return;
        }
        let id = self.obj().add_tick_callback(|canvas, _| {
            let imp = canvas.imp();
            canvas.queue_allocate();
            let now = glib::monotonic_time();
            if imp
                .glide
                .get()
                .is_some_and(|(_, start)| now - start >= SLIDE_MS * 1000)
            {
                imp.glide.set(None);
            }
            let busy = imp.glide.get().is_some()
                || imp.tiles.borrow().values().any(|t| !t.slide.done(now));
            if busy {
                glib::ControlFlow::Continue
            } else {
                imp.tick.take();
                glib::ControlFlow::Break
            }
        });
        self.tick.replace(Some(id));
    }

    // ---- Drag and pan ----

    /// Start tracking a press at `p`. `false` when it should be left alone
    /// (on the "Fit to Window" button, or on empty space without zoom).
    pub fn press(&self, p: (f64, f64)) -> bool {
        // Read first: `guest_cancel` takes the guest out of its cell.
        let guest = self.guest.borrow().as_ref().map(|g| g.dropped);
        match guest {
            // A card is being dragged in.
            Some(false) => return false,
            // Its drop is not answered yet: the canvas is the user's again.
            Some(true) => self.guest_cancel(),
            None => {}
        }
        if let Some(fit) = self.fit_button.get().filter(|f| f.is_visible()) {
            let obj = self.obj();
            if let Some(b) = fit.compute_bounds(&*obj) {
                if b.contains_point(&graphene::Point::new(p.0 as f32, p.1 as f32)) {
                    return false;
                }
            }
        }
        let view = self.view.get();
        let now = glib::monotonic_time();
        let tiles = self.tiles.borrow();
        let placed: Vec<(&str, (f64, f64))> = tiles
            .iter()
            .map(|(k, t)| (k.as_str(), t.slide.at(now)))
            .collect();
        let key = hit_test(&view, &placed, p).map(str::to_owned);
        // Empty space only pans a zoomed-in canvas.
        if key.is_none() && (self.user_view.get().is_none() || !zoom_allowed(&self.fit())) {
            return false;
        }
        let start_pos = key
            .as_ref()
            .and_then(|k| tiles.get(k))
            .map(|t| t.slide.at(now))
            .unwrap_or_default();
        drop(tiles);
        self.clear_hint(true);
        self.drag.replace(Some(Drag {
            key,
            delta: (0.0, 0.0),
            active: false,
            start_pos,
            start_view: view,
            cursor: None,
            target: None,
        }));
        true
    }

    /// The pointer moved by `delta` since the press. Returns whether the
    /// press is (now) a drag.
    pub fn motion(&self, delta: (f64, f64)) -> bool {
        let Some(mut d) = self.drag.borrow().clone() else {
            return false;
        };
        d.delta = delta;
        let starting = !d.active && exceeds_drag_threshold(delta.0, delta.1);
        if starting {
            d.active = true;
            if let Some(tile) = d
                .key
                .as_ref()
                .and_then(|k| self.tiles.borrow().get(k).map(|t| t.widget.clone()))
            {
                tile.add_css_class(CLASS_LIFTED);
                tile.grab_focus();
                // The pointer is over the tile, whose cursor would win over
                // the canvas'.
                d.cursor = tile.cursor();
                tile.set_cursor_from_name(Some("grabbing"));
            } else {
                self.obj().set_cursor_from_name(Some("move"));
            }
        }
        if !d.active {
            self.drag.replace(Some(d));
            return false;
        }

        match d.key.clone() {
            Some(key) => {
                let pos = dragged_pos(&d.start_view, d.start_pos, delta);
                let model = self.model.borrow().clone();
                let target = model.pick_drop(&key, tile_center(pos));
                let new_target = d.target != Some(target);
                d.target = Some(target);
                self.drag.replace(Some(d));
                if new_target {
                    // One preview per new candidate (a cell, or a place
                    // between two tiles).
                    let host = self.host.borrow().clone();
                    self.show(preview(&model, &host, &key, target), preview_offset(target));
                    if let Some(b) = self.drop_box.get() {
                        b.set_child_visible(true);
                    }
                }
            }
            None => {
                let v = d.start_view;
                self.drag.replace(Some(d));
                self.set_user_view(Some(View {
                    ox: v.ox + delta.0,
                    oy: v.oy + delta.1,
                    ..v
                }));
            }
        }
        self.obj().queue_allocate();
        true
    }

    /// End of the press. A drag on a new cell emits `arrange-drop` and
    /// keeps the preview until the daemon answers (or the fallback fires).
    pub fn release(&self) {
        let Some(d) = self.drag.take() else { return };
        self.end_drag_visuals(&d);
        self.finish_release(d);
        self.obj().emit_by_name::<()>("press-ended", &[]);
    }

    fn finish_release(&self, d: Drag) {
        if !d.active {
            return;
        }
        // The window may have been resized while the view was frozen.
        self.glide_from(d.start_view);
        let Some(key) = d.key else { return };
        let now = glib::monotonic_time();
        let pos = dragged_pos(&d.start_view, d.start_pos, d.delta);
        let target = d.target;
        let own = self.model.borrow().get(&key);
        let animate = self.obj().is_mapped();
        if let Some(tile) = self.tiles.borrow_mut().get_mut(&key) {
            let (dx, dy) = self.display_offset.get();
            let to = self
                .display
                .borrow()
                .get(&key)
                .map(|c| (f64::from(c.x) + dx, f64::from(c.y) + dy))
                .unwrap_or(pos);
            tile.slide = if animate {
                Slide {
                    from: pos,
                    to,
                    start_us: now,
                }
            } else {
                Slide::still(to)
            };
        }
        self.start_ticking();
        // An insertion never lands on the mover's own cell (`pick_drop`).
        match target {
            Some(t) if Some(t.cell) != own => {
                let push = t.push.map(|p| p.to_string()).unwrap_or_default();
                self.obj()
                    .emit_by_name::<()>("arrange-drop", &[&key, &t.cell.x, &t.cell.y, &push]);
                self.arm_fallback();
            }
            _ => self.show(self.model.borrow().clone(), (0.0, 0.0)),
        }
        self.obj().queue_allocate();
    }

    /// Abandon the press and show the model again.
    pub fn cancel(&self) {
        let Some(d) = self.drag.take() else { return };
        self.end_drag_visuals(&d);
        if let (true, Some(key)) = (d.active, d.key.as_ref()) {
            // The lifted tile slides back from where it was let go.
            let pos = dragged_pos(&d.start_view, d.start_pos, d.delta);
            if let Some(tile) = self.tiles.borrow_mut().get_mut(key) {
                tile.slide = Slide::still(pos);
            }
            self.glide_from(d.start_view);
            self.show(self.model.borrow().clone(), (0.0, 0.0));
        }
        if let Some(g) = self.drag_gesture.get() {
            g.reset();
        }
        self.obj().emit_by_name::<()>("press-ended", &[]);
    }

    fn end_drag_visuals(&self, d: &Drag) {
        if let Some(tile) = d
            .key
            .as_ref()
            .and_then(|k| self.tiles.borrow().get(k).map(|t| t.widget.clone()))
        {
            tile.remove_css_class(CLASS_LIFTED);
            if d.active {
                tile.set_cursor(d.cursor.as_ref());
            }
        }
        if let Some(b) = self.drop_box.get() {
            b.set_child_visible(false);
        }
        self.obj().set_cursor(None);
    }

    /// Without an answer to a drop, go back to the last known model.
    fn arm_fallback(&self) {
        // A later drop or device list supersedes this timer.
        let generation = self.generation.get() + 1;
        self.generation.set(generation);
        let obj = self.obj();
        glib::timeout_add_local_once(
            Duration::from_millis(DROP_FALLBACK_MS),
            glib::clone!(
                #[weak]
                obj,
                move || {
                    let imp = obj.imp();
                    if imp.generation.get() != generation || imp.drag.borrow().is_some() {
                        return;
                    }
                    // Only a guest that was let go waits for an answer. One
                    // still dragged (the next card) keeps its preview and
                    // its dashed box: nothing is shown again under it.
                    let guest = imp.guest.borrow().as_ref().map(|g| g.dropped);
                    if guest == Some(false) {
                        return;
                    }
                    log::debug!("canvas: no answer to the drop, showing the last arrangement");
                    imp.clear_guest();
                    imp.show(imp.model.borrow().clone(), (0.0, 0.0));
                }
            ),
        );
    }

    // ---- A computer dragged in from outside ----

    fn guest_key(&self) -> String {
        let guest = self.guest.borrow();
        guest.as_ref().map(|g| g.key.clone()).unwrap_or_default()
    }

    pub fn view_scale(&self) -> f64 {
        self.view.get().scale
    }

    pub fn is_pressed(&self) -> bool {
        self.drag.borrow().is_some()
    }

    pub fn guest_motion(&self, key: &str, point: Option<(f64, f64)>) -> Option<DropTarget> {
        if self.drag.borrow().is_some() || self.model.borrow().contains(key) {
            return None;
        }
        self.clear_hint(true);
        let (w, h) = self.size.get();
        let point = point.filter(|p| p.0 >= 0.0 && p.0 < w && p.1 >= 0.0 && p.1 < h);
        let (guest, fresh) = match self.guest.take() {
            Some(g) if g.key == key && !g.dropped => (Guest { point, ..g }, false),
            // A new guest. One whose drop is not answered yet gives way; the
            // view stays as it was frozen for that one.
            previous => {
                let guest = Guest {
                    key: key.to_owned(),
                    view: previous.map_or_else(|| self.view.get(), |g| g.view),
                    point,
                    target: None,
                    dropped: false,
                };
                (guest, true)
            }
        };
        self.guest.replace(Some(guest));
        let target = self.pick_for_guest();
        if fresh && target.is_none() {
            // The preview of a drop that got no answer yet goes (a replaced
            // guest's, or the canvas' own): the fallback leaves it alone
            // while this guest is dragged.
            self.show_for_guest();
        }
        target
    }

    /// Pick the landing place for where the guest's pointer is, and show it
    /// when it changed.
    fn pick_for_guest(&self) -> Option<DropTarget> {
        let (view, point, shown) = {
            let guest = self.guest.borrow();
            let g = guest.as_ref()?;
            (g.view, g.point, g.target)
        };
        let target = point.map(|p| self.model.borrow().pick_entry(view.px_to_grid(p)));
        if let Some(g) = self.guest.borrow_mut().as_mut() {
            g.target = target;
        }
        if target != shown {
            self.show_for_guest();
        }
        target
    }

    /// One preview per new candidate, as in `motion`; the model itself while
    /// the pointer is off the canvas.
    fn show_for_guest(&self) {
        let (key, target) = {
            let guest = self.guest.borrow();
            let Some(g) = guest.as_ref() else { return };
            (g.key.clone(), g.target)
        };
        let model = self.model.borrow().clone();
        match target {
            Some(target) => {
                let host = self.host.borrow().clone();
                let cells = preview_entry(&model, &host, &key, target);
                self.show(cells, preview_offset(target));
            }
            None => self.show(model, (0.0, 0.0)),
        }
        if let Some(b) = self.drop_box.get() {
            b.set_child_visible(target.is_some());
        }
        self.obj().queue_allocate();
    }

    pub fn guest_drop(&self) -> Option<DropTarget> {
        let target = {
            let guest = self.guest.borrow();
            guest.as_ref().filter(|g| !g.dropped).and_then(|g| g.target)
        };
        let Some(target) = target else {
            self.guest_cancel();
            return None;
        };
        if let Some(g) = self.guest.borrow_mut().as_mut() {
            g.dropped = true;
        }
        self.arm_fallback();
        Some(target)
    }

    pub fn guest_cancel(&self) {
        if self.clear_guest() {
            self.show(self.model.borrow().clone(), (0.0, 0.0));
        }
    }

    /// Forget the guest and its dashed box; the caller shows what comes
    /// next. Returns whether there was one.
    fn clear_guest(&self) -> bool {
        let Some(guest) = self.guest.take() else {
            return false;
        };
        if let Some(b) = self.drop_box.get() {
            b.set_child_visible(false);
        }
        // The window may have been resized while the view was frozen.
        self.glide_from(guest.view);
        true
    }

    // ---- The guide animation's landing place ----

    pub fn guest_hint(&self, on: bool) -> Option<(f64, f64, f64)> {
        let busy = self.drag.borrow().is_some() || self.guest.borrow().is_some();
        if !on || busy {
            self.clear_hint(false);
            return None;
        }
        let cell = self.model.borrow().auto_place();
        if self.hint.replace(Some(cell)) != Some(cell) {
            if let Some(b) = self.drop_box.get() {
                b.set_child_visible(true);
            }
            self.obj().queue_allocate();
        }
        let view = self.view.get();
        let (x, y) = view.cell_rect(cell).center();
        Some((x, y, view.scale))
    }

    pub fn hint_cell(&self) -> Option<Cell> {
        self.hint.get()
    }

    /// Take the hint's box away. `notify`: a drag did it, not the caller of
    /// `guest_hint`, who is told with `hint-withdrawn`.
    fn clear_hint(&self, notify: bool) {
        if self.hint.take().is_none() {
            return;
        }
        if self.drop_target().is_none() {
            if let Some(b) = self.drop_box.get() {
                b.set_child_visible(false);
            }
        }
        self.obj().queue_allocate();
        if notify {
            self.obj().emit_by_name::<()>("hint-withdrawn", &[]);
        }
    }

    // ---- Controllers and actions ----

    fn install_controllers(&self) {
        let obj = self.obj();

        // Capture phase: the canvas sees the press before the tile; it only
        // claims the sequence once the pointer moved past the threshold, so
        // a plain click still reaches the tile (its menu).
        let drag = gtk::GestureDrag::new();
        drag.set_propagation_phase(gtk::PropagationPhase::Capture);
        drag.connect_drag_begin(glib::clone!(
            #[weak]
            obj,
            move |g, x, y| {
                if !obj.imp().press((x, y)) {
                    g.set_state(gtk::EventSequenceState::Denied);
                }
            }
        ));
        drag.connect_drag_update(glib::clone!(
            #[weak]
            obj,
            move |g, dx, dy| {
                if obj.imp().motion((dx, dy)) {
                    g.set_state(gtk::EventSequenceState::Claimed);
                }
            }
        ));
        drag.connect_drag_end(glib::clone!(
            #[weak]
            obj,
            move |_, _, _| obj.imp().release()
        ));
        drag.connect_cancel(glib::clone!(
            #[weak]
            obj,
            move |_, _| obj.imp().cancel()
        ));
        obj.add_controller(drag.clone());
        let _ = self.drag_gesture.set(drag);

        // Pinch to zoom (touchpads, touch screens).
        let zoom = gtk::GestureZoom::new();
        zoom.connect_begin(glib::clone!(
            #[weak]
            obj,
            move |_, _| {
                let imp = obj.imp();
                imp.zoom_start.set(Some(imp.view.get()));
            }
        ));
        zoom.connect_scale_changed(glib::clone!(
            #[weak]
            obj,
            move |g, scale| {
                let imp = obj.imp();
                let (Some(start), Some(anchor)) = (imp.zoom_start.get(), g.bounding_box_center())
                else {
                    return;
                };
                imp.zoom_to(start, scale, anchor);
            }
        ));
        obj.add_controller(zoom);

        // Ctrl + scroll zooms; plain scroll pans a zoomed canvas.
        let scroll = gtk::EventControllerScroll::new(gtk::EventControllerScrollFlags::BOTH_AXES);
        scroll.connect_scroll(glib::clone!(
            #[weak]
            obj,
            #[upgrade_or]
            glib::Propagation::Proceed,
            move |c, dx, dy| obj.imp().scrolled(c, dx, dy)
        ));
        obj.add_controller(scroll);

        let keys = gtk::EventControllerKey::new();
        keys.connect_key_pressed(glib::clone!(
            #[weak]
            obj,
            #[upgrade_or]
            glib::Propagation::Proceed,
            move |c, key, _, state| {
                let Some(dir) = arrow_step(key, state) else {
                    return glib::Propagation::Proceed;
                };
                // Keys from a tile's open menu (its own surface) bubble up
                // here too; they navigate the menu, not the tile.
                let event_surface = c.current_event().and_then(|e| e.surface());
                let own_surface = obj.native().and_then(|n| n.surface());
                if event_surface != own_surface {
                    return glib::Propagation::Proceed;
                }
                let Some(focus) = obj.focus_child() else {
                    return glib::Propagation::Proceed;
                };
                let key = obj
                    .imp()
                    .tiles
                    .borrow()
                    .iter()
                    .find(|(_, t)| t.widget == focus)
                    .map(|(k, _)| k.clone());
                match key {
                    Some(key) => {
                        obj.request_step(&key, dir);
                        glib::Propagation::Stop
                    }
                    None => glib::Propagation::Proceed,
                }
            }
        ));
        obj.add_controller(keys);
    }

    pub fn zoom_by(&self, factor: f64, anchor: (f64, f64)) {
        self.zoom_to(self.view.get(), factor, anchor);
    }

    fn zoom_to(&self, start: View, factor: f64, anchor: (f64, f64)) {
        let fit = self.fit();
        let dragging = self.drag.borrow().as_ref().is_some_and(|d| d.active);
        if !zoom_allowed(&fit) || dragging || self.guest.borrow().is_some() {
            return;
        }
        let v = zoom_view(start, &fit, factor, anchor);
        let at_fit = (v.scale - fit.scale).abs() < 1e-6;
        self.set_user_view((!at_fit).then_some(v));
    }

    fn scrolled(&self, c: &gtk::EventControllerScroll, dx: f64, dy: f64) -> glib::Propagation {
        let fit = self.fit();
        // The view is frozen while a computer is dragged in.
        if !zoom_allowed(&fit) || self.guest.borrow().is_some() {
            return glib::Propagation::Proceed;
        }
        let view = self.view.get();
        if c.current_event_state()
            .contains(gtk::gdk::ModifierType::CONTROL_MASK)
        {
            let (w, h) = self.size.get();
            let factor = (1.0 - dy * 0.1).clamp(0.5, 2.0);
            self.zoom_to(view, factor, (w / 2.0, h / 2.0));
        } else if self.user_view.get().is_some() {
            const STEP: f64 = 30.0;
            self.set_user_view(Some(View {
                ox: view.ox - dx * STEP,
                oy: view.oy - dy * STEP,
                ..view
            }));
        } else {
            return glib::Propagation::Proceed;
        }
        glib::Propagation::Stop
    }

    fn install_actions(&self) {
        let obj = self.obj();
        let group = gio::SimpleActionGroup::new();
        let pair = glib::VariantTy::new("(ss)").expect("valid type");
        let step = gio::SimpleAction::new("step", Some(pair));
        step.connect_activate(glib::clone!(
            #[weak]
            obj,
            move |_, target| {
                let Some((key, dir)) = target.and_then(|v| v.get::<(String, String)>()) else {
                    return;
                };
                match dir.parse::<Position>() {
                    Ok(dir) => obj.request_step(&key, dir),
                    Err(_) => log::warn!("canvas: unknown direction {dir}"),
                }
            }
        ));
        group.add_action(&step);
        for (name, signal) in [
            ("identify", "identify-device"),
            ("remove", "remove-device"),
            ("details", "show-details"),
        ] {
            let action = gio::SimpleAction::new(name, Some(glib::VariantTy::STRING));
            action.connect_activate(glib::clone!(
                #[weak]
                obj,
                move |_, target| {
                    if let Some(key) = target.and_then(|v| v.get::<String>()) {
                        obj.emit_by_name::<()>(signal, &[&key]);
                    }
                }
            ));
            group.add_action(&action);
        }
        obj.insert_action_group(ACTION_GROUP, Some(&group));
    }
}

fn set_class(widget: &gtk::Widget, class: &str, on: bool) {
    if on {
        widget.add_css_class(class);
    } else {
        widget.remove_css_class(class);
    }
}

/// Tile used when the caller installed no factory: the name in a frame.
fn placeholder(item: &CanvasItem) -> gtk::Widget {
    let name = match &item.entry {
        super::CanvasEntry::Host(local) => {
            local.as_ref().map(|l| l.name.clone()).unwrap_or_default()
        }
        super::CanvasEntry::Device(d) => d.name.clone(),
    };
    let label = gtk::Label::new(Some(&name));
    label.add_css_class("arrangement-placeholder");
    label.set_ellipsize(gtk::pango::EllipsizeMode::Middle);
    label.set_max_width_chars(1);
    label.set_size_request(TILE_SIZE.0 as i32, TILE_SIZE.1 as i32);
    label.upcast()
}
