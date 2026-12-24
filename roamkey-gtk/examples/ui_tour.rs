//! Development tool: play a short scene in the real main window, without
//! showing anything on screen, and save every frame. The animations in the
//! README are made from these frames, see `docs/tour/README.md`.
//!
//! ```sh
//! cargo run -p roamkey-gtk --example ui_tour -- <scene> <out-dir> --wallpapers <dir> [--lang CODE] [--scale N]
//! ```
//!
//! Scenes: `setup`, `arrange`, `handover`, `languages`. `<out-dir>` must
//! exist; it receives `NNNN.png` (frames that look the same share a file)
//! and `timeline.json`: for each frame the picture, the window size and
//! where the pointer is, plus named moments.
//! `--wallpapers` names a directory with `studio.jpg`, `office.jpg` and
//! `macbook.jpg`, each at most 640 pixels.
//!
//! The window is the one the application shows, fed with the events the
//! daemon would send for each request it makes. Nothing is painted over it:
//! the pointer is only recorded, and buttons and tiles under it are put in
//! their own hover and pressed states. As in `ui_snapshot`, no daemon runs
//! and no configuration is read; all names and addresses are made up.

mod support;

use std::{
    cell::{Cell, RefCell},
    collections::{HashMap, VecDeque},
    net::{IpAddr, Ipv4Addr},
    path::{Path, PathBuf},
    process::ExitCode,
    rc::Rc,
    time::{Duration, Instant},
};

use adw::prelude::*;
use gtk::{gdk, glib, graphene};
use roamkey_gtk::{
    dev_snapshot,
    dev_snapshot::{DeviceTile, MainWindow, PendingCard},
};
use roamkey_i18n::Language;
use roamkey_ipc::{
    DeviceOs, DeviceStatus, DeviceTile as GroupTile, FrontendEvent, FrontendRequest, JoinPrompt,
    LocalIdentity, OwnerInfo, OwnerStatus, Role, TakeOverStatus,
    arrangement::{Arrangement, DropTarget},
    picture::Picture,
    thumb::Thumb,
};
use serde_json::{Value, json};
#[cfg(target_os = "macos")]
use support::macos;
use support::{capture_paintable, descendants, init_ui, thumb_of};

/// Frames per second; the frames are taken in real time, so the window's
/// own animations play at their real speed.
const FPS: u32 = 15;
/// Same as the window's own: seconds until the discovery rings repeat.
const RING_SECS: f64 = 2.4;
/// Same as the tile's own frosted-glass transition.
const FROST_SECS: f64 = 0.2;

type Point = (f64, f64);

// ---- Sample computers ----

#[derive(Clone, Copy)]
struct Computer {
    name: &'static str,
    fingerprint: &'static str,
    os: DeviceOs,
    last: u8,
    wallpaper: &'static str,
}

const STUDIO: Computer = Computer {
    name: "Studio Mac",
    fingerprint: "a7:42:1c:e9:5b:03:f8:6d:92:b4:17:c0:3e:a5:48:d1:6f:2b:90:e3:c7:58:0a:14:bd:66:f1:29:83:4e:d7:c5",
    os: DeviceOs::Macos,
    last: 10,
    wallpaper: "studio.jpg",
};
const OFFICE: Computer = Computer {
    name: "Office PC",
    fingerprint: "18:24:e4:22:77:78:43:1b:63:87:6f:36:4c:de:09:c8:8c:5f:25:5a:dc:5f:d0:4b:74:77:00:12:9e:54:24:71",
    os: DeviceOs::Windows,
    last: 31,
    wallpaper: "office.jpg",
};
const MACBOOK: Computer = Computer {
    name: "MacBook",
    fingerprint: "a0:4c:97:49:34:29:fe:e0:86:bf:8d:90:5a:9e:c5:d6:f6:58:58:d9:c0:30:19:27:d3:8c:20:20:e5:68:dd:46",
    os: DeviceOs::Macos,
    last: 42,
    wallpaper: "macbook.jpg",
};

impl Computer {
    fn address(&self) -> Option<IpAddr> {
        Some(IpAddr::V4(Ipv4Addr::new(192, 0, 2, self.last)))
    }
}

/// The colour blocks each computer announces, by wallpaper.
type Thumbs = Rc<HashMap<&'static str, Thumb>>;

fn read_thumbs(wallpapers: &Path) -> Result<Thumbs, String> {
    let mut thumbs = HashMap::new();
    for Computer { wallpaper, .. } in [STUDIO, OFFICE, MACBOOK] {
        thumbs.insert(wallpaper, thumb_of(&wallpapers.join(wallpaper))?);
    }
    Ok(Rc::new(thumbs))
}

/// The daemon's side of the conversation, for the host `me`.
struct Group {
    thumbs: Thumbs,
    me: Computer,
    arrangement: Arrangement,
    computers: Vec<(Computer, DeviceStatus)>,
}

impl Group {
    fn new(me: Computer, thumbs: &Thumbs) -> Self {
        Self {
            thumbs: thumbs.clone(),
            me,
            arrangement: Arrangement::new(me.fingerprint),
            computers: Vec::new(),
        }
    }

    /// `computer` changes its status; it gets a cell once it is added,
    /// unless it was dragged to one already ([`Self::place`]).
    fn set(&mut self, computer: Computer, status: DeviceStatus) {
        self.computers
            .retain(|(c, _)| c.fingerprint != computer.fingerprint);
        self.computers.push((computer, status));
        if status != DeviceStatus::WaitingApproval
            && !self.arrangement.contains(computer.fingerprint)
        {
            self.arrangement = self
                .arrangement
                .insert(self.me.fingerprint, computer.fingerprint);
        }
    }

    /// `computer` was dragged onto the canvas: it lands as `target` says.
    fn place(&mut self, computer: Computer, target: DropTarget) {
        self.arrangement =
            self.arrangement
                .apply_entry(self.me.fingerprint, computer.fingerprint, target);
    }

    fn event(&self) -> FrontendEvent {
        let connected = |s| s == DeviceStatus::Connected;
        FrontendEvent::Devices(
            self.computers
                .iter()
                .zip(1..)
                .map(|((computer, status), handle)| GroupTile {
                    key: computer.fingerprint.into(),
                    handle: Some(handle),
                    fingerprint: Some(computer.fingerprint.into()),
                    name: computer.name.into(),
                    os: Some(computer.os),
                    address: computer.address(),
                    status: *status,
                    cell: self.arrangement.get(computer.fingerprint),
                    wallpaper: self.thumbs.get(computer.wallpaper).cloned(),
                    reachable: connected(*status),
                    group: connected(*status),
                })
                .collect(),
        )
    }
}

// ---- Recording ----

struct Frame {
    paintable: gdk::Paintable,
    pointer: Point,
    pressed: bool,
}

struct Tour {
    window: MainWindow,
    wallpapers: PathBuf,
    thumbs: Thumbs,
    requests: Rc<RefCell<VecDeque<FrontendRequest>>>,
    started: Instant,
    frames: Vec<Frame>,
    marks: Vec<(String, usize)>,
    pointer: Point,
    pressed: bool,
    /// The tile being dragged stays clear, as in the application.
    dragging: bool,
    frost: Vec<(DeviceTile, f64)>,
}

impl Tour {
    fn new(me: Computer, wallpapers: &Path) -> Result<Self, String> {
        let window = MainWindow::default();
        // The guide animation starts on its own clock; a recording has to
        // come out the same every time, so it does not play here.
        window.set_guide_manual(true);
        let requests = Rc::new(RefCell::new(VecDeque::new()));
        window.connect_request({
            let requests = requests.clone();
            move |_, request| requests.borrow_mut().push_back(request)
        });
        let tour = Self {
            window,
            wallpapers: wallpapers.to_owned(),
            thumbs: read_thumbs(wallpapers)?,
            requests,
            started: Instant::now(),
            frames: Vec::new(),
            marks: Vec::new(),
            pointer: (-60.0, -60.0),
            pressed: false,
            dragging: false,
            frost: Vec::new(),
        };
        tour.event(FrontendEvent::LocalIdentity(LocalIdentity {
            name: me.name.into(),
            address: me.address(),
            fingerprint: me.fingerprint.into(),
            os: me.os,
            wallpaper: tour.thumbs.get(me.wallpaper).cloned(),
        }));
        tour.event(FrontendEvent::RequireJoinConfirm(false));
        tour.event(FrontendEvent::NearbyHosts {
            hosts: Vec::new(),
            prompt: JoinPrompt::None,
        });
        tour.picture(me)?;
        Ok(tour)
    }

    fn event(&self, event: FrontendEvent) {
        assert!(
            self.window.handle_event(&event),
            "not for the main window: {event:?}"
        );
    }

    fn role(&self, role: Role, owner: Option<OwnerInfo>) {
        self.event(FrontendEvent::Role { role, owner });
    }

    fn picture(&self, computer: Computer) -> Result<(), String> {
        let path = self.wallpapers.join(computer.wallpaper);
        let jpeg = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let picture =
            Picture::new(jpeg).ok_or_else(|| format!("{} is not a small JPEG", path.display()))?;
        self.event(FrontendEvent::WallpaperPicture {
            fingerprint: computer.fingerprint.into(),
            picture: Some(picture),
        });
        Ok(())
    }

    /// Present the window invisibly and let it settle.
    fn show(&mut self) -> Result<(), String> {
        let window = &self.window;
        window.set_focusable(false);
        window.set_can_target(false);
        WidgetExt::realize(window);
        #[cfg(target_os = "macos")]
        macos::make_invisible(window.upcast_ref())?;
        window.present();
        self.pump(Duration::from_millis(700));
        self.started = Instant::now();
        Ok(())
    }

    fn pump(&self, time: Duration) {
        self.pump_until(Instant::now() + time);
    }

    /// Run the main loop, painting continuously, until `deadline`.
    fn pump_until(&self, deadline: Instant) {
        let done = Rc::new(Cell::new(false));
        let wait = deadline.saturating_duration_since(Instant::now());
        glib::timeout_add_local_once(wait, {
            let done = done.clone();
            move || done.set(true)
        });
        while !done.get() {
            if let Some(clock) = self.window.frame_clock() {
                clock.request_phase(gdk::FrameClockPhase::PAINT);
            }
            glib::MainContext::default().iteration(true);
        }
    }

    /// Resize to something other than the size of the current screen.
    fn resize(&self, width: i32, height: i32) {
        self.window.set_default_size(width, height);
    }

    fn mark(&mut self, name: &str) {
        self.marks.push((name.into(), self.frames.len()));
    }

    /// Take one frame, on time.
    fn frame(&mut self) {
        self.hover();
        // The discovery rings change all over the window. Moving them, at
        // their real speed, on every other frame halves the animation's size.
        if self.frames.len().is_multiple_of(2) {
            let secs = self.frames.len() as f64 / f64::from(FPS);
            self.window.freeze_discovery_animation(secs / RING_SECS);
        }
        let due = self.started + Duration::from_secs(1) * self.frames.len() as u32 / FPS;
        self.pump_until(due);
        let paintable = self.look();
        self.frames.push(Frame {
            paintable,
            pointer: self.pointer,
            pressed: self.pressed,
        });
    }

    /// What the window looks like now. A window that is about to be laid
    /// out again has no picture for a moment.
    fn look(&self) -> gdk::Paintable {
        for _ in 0..100 {
            let paintable = gtk::WidgetPaintable::new(Some(&self.window)).current_image();
            let snapshot = gtk::Snapshot::new();
            paintable.snapshot(&snapshot, 100.0, 100.0);
            if paintable.intrinsic_width() > 0 && snapshot.to_node().is_some() {
                return paintable;
            }
            self.pump(Duration::from_millis(4));
        }
        panic!("the window does not paint");
    }

    fn hold(&mut self, secs: f64) {
        for _ in 0..frames_in(secs) {
            self.frame();
        }
    }

    fn bounds(&self, widget: &gtk::Widget) -> graphene::Rect {
        widget
            .compute_bounds(&self.window)
            .expect("the widget is in the window")
    }

    /// What the pointer is over looks the way it does under a real pointer.
    fn hover(&mut self) {
        let point = graphene::Point::new(self.pointer.0 as f32, self.pointer.1 as f32);
        for widget in descendants(&self.window) {
            let tile = widget.downcast_ref::<DeviceTile>();
            let card = widget.downcast_ref::<PendingCard>();
            if tile.is_none() && card.is_none() && !widget.is::<gtk::Button>() {
                continue;
            }
            let inside = widget.is_mapped() && self.bounds(&widget).contains_point(&point);
            // A waiting card shows its round button under the pointer.
            if let Some(card) = card {
                card.simulate_hover(inside);
            }
            if inside {
                widget.set_state_flags(gtk::StateFlags::PRELIGHT, false);
            } else {
                widget.unset_state_flags(gtk::StateFlags::PRELIGHT);
            }
            if let Some(tile) = tile.filter(|t| t.shows_picture()) {
                let target = f64::from(u8::from(inside && !self.dragging));
                self.approach_frost(tile, target);
            }
        }
    }

    fn approach_frost(&mut self, tile: &DeviceTile, target: f64) {
        let step = 1.0 / (FROST_SECS * f64::from(FPS));
        let at = match self.frost.iter_mut().find(|(t, _)| t == tile) {
            Some((_, at)) => at,
            None => {
                self.frost.push((tile.clone(), 0.0));
                &mut self.frost.last_mut().expect("just pushed").1
            }
        };
        *at += (target - *at).clamp(-step, step);
        tile.pin_frost(*at);
    }

    /// Glide to `to`, bending the way by `bend` pixels to the side.
    fn glide(&mut self, to: Point, secs: f64, bend: f64, mut each: impl FnMut(&Self)) {
        let from = self.pointer;
        let (dx, dy) = (to.0 - from.0, to.1 - from.1);
        let length = dx.hypot(dy).max(1.0);
        let steps = frames_in(secs);
        for i in 1..=steps {
            let t = f64::from(i) / f64::from(steps);
            // Minimum jerk: starts and ends at rest, like a hand.
            let s = t.powi(3) * (10.0 - 15.0 * t + 6.0 * t * t);
            let side = bend * (std::f64::consts::PI * s).sin();
            self.pointer = (
                from.0 + dx * s - dy / length * side,
                from.1 + dy * s + dx / length * side,
            );
            each(self);
            self.frame();
        }
    }

    fn move_to(&mut self, to: Point, secs: f64) {
        self.glide(to, secs, 14.0, |_| {});
    }

    fn center(&self, widget: &gtk::Widget) -> Point {
        let center = self.bounds(widget).center();
        (center.x().into(), center.y().into())
    }

    /// The visible button with this text, in whatever language.
    fn button(&self, key: &str, nth: usize) -> gtk::Button {
        let text = roamkey_i18n::translate(key, None);
        descendants(&self.window)
            .into_iter()
            .filter_map(|w| w.downcast::<gtk::Button>().ok())
            .filter(|b| b.is_mapped() && b.label().as_deref() == Some(text.as_str()))
            .nth(nth)
            .unwrap_or_else(|| panic!("no button {text:?}"))
    }

    /// Move to the button, press and release it, and return the request
    /// the window sends for it.
    fn click(&mut self, button: &gtk::Button, secs: f64) -> FrontendRequest {
        // Off the centre, so that the pointer does not cover the text.
        let bounds = self.bounds(button.upcast_ref());
        let (x, y) = self.center(button.upcast_ref());
        let to = (
            x + f64::from(bounds.width()) * 0.37,
            y + f64::from(bounds.height()) * 0.24,
        );
        self.move_to(to, secs);
        self.hold(0.25);
        self.mark("click");
        self.pressed = true;
        button.set_state_flags(gtk::StateFlags::ACTIVE, false);
        self.hold(0.14);
        button.unset_state_flags(gtk::StateFlags::ACTIVE);
        self.pressed = false;
        button.emit_clicked();
        self.request()
    }

    fn request(&self) -> FrontendRequest {
        let request = self.requests.borrow_mut().pop_front();
        request.expect("the window sends a request")
    }

    fn tile_center(&self, computer: Computer) -> Point {
        let canvas = self.window.arrangement_canvas();
        let tile = canvas.tile(computer.fingerprint).expect("on the canvas");
        self.center(&tile)
    }

    /// Drag the tile under the pointer to `to` and let go; the group
    /// applies what the canvas asks for.
    fn drag(&mut self, to: Point, secs: f64, bend: f64, group: &mut Group) {
        let canvas = self.window.arrangement_canvas();
        let start = self.pointer;
        let origin = canvas
            .compute_bounds(&self.window)
            .expect("in the window")
            .top_left();
        self.pressed = true;
        assert!(canvas.simulate_press((
            start.0 - f64::from(origin.x()),
            start.1 - f64::from(origin.y())
        )));
        self.hold(0.2);
        self.mark("lift");
        self.dragging = true;
        self.glide(to, secs, bend, |tour| {
            canvas.simulate_motion((tour.pointer.0 - start.0, tour.pointer.1 - start.1));
        });
        self.hold(0.45);
        self.pressed = false;
        self.dragging = false;
        self.mark("drop");
        canvas.simulate_release(true);
        let FrontendRequest::ArrangeDrop { key, cell, push } = self.request() else {
            panic!("a drop sends ArrangeDrop");
        };
        let host = group.me.fingerprint;
        let target = DropTarget { cell, push };
        group.arrangement = group.arrangement.apply_target(host, &key, target).0;
        self.event(group.event());
    }

    /// Drag the waiting card under the pointer to `to`, a place over the
    /// canvas, and let go; the group adds the computer where the canvas
    /// says.
    fn drag_in(&mut self, computer: Computer, to: Point, secs: f64, bend: f64, group: &mut Group) {
        let card = self
            .window
            .pending_card(computer.fingerprint)
            .expect("a card for the computer");
        let start = self.pointer;
        let origin = self.bounds(card.upcast_ref()).top_left();
        self.pressed = true;
        assert!(card.simulate_press((
            start.0 - f64::from(origin.x()),
            start.1 - f64::from(origin.y())
        )));
        self.hold(0.2);
        self.mark("lift");
        self.dragging = true;
        self.glide(to, secs, bend, |tour| {
            card.simulate_motion((tour.pointer.0 - start.0, tour.pointer.1 - start.1));
        });
        self.hold(0.45);
        self.pressed = false;
        self.dragging = false;
        self.mark("drop");
        card.simulate_release(true);
        let FrontendRequest::AllowDeviceAt {
            fingerprint,
            cell,
            push,
        } = self.request()
        else {
            panic!("letting a card go on the canvas sends AllowDeviceAt");
        };
        assert_eq!(fingerprint, computer.fingerprint);
        group.place(computer, DropTarget { cell, push });
    }

    /// Write the frames and `timeline.json` to `dir`.
    fn save(self, dir: &Path, scale: f32) -> Result<(), String> {
        let mut seen: Vec<(glib::Bytes, String)> = Vec::new();
        let mut frames: Vec<Value> = Vec::new();
        for frame in &self.frames {
            let texture = capture_paintable(&self.window, &frame.paintable, scale)?;
            let stride = texture.width() as usize * 4;
            let mut pixels = vec![0; stride * texture.height() as usize];
            texture.download(&mut pixels, stride);
            // Same length, different size: the pixels differ anyway.
            let known = seen.iter().rev().find(|(p, _)| **p == *pixels);
            let name = match known {
                Some((_, name)) => name.clone(),
                None => {
                    let name = format!("{:04}.png", seen.len());
                    texture
                        .save_to_png(dir.join(&name))
                        .map_err(|e| format!("cannot write {name}: {e}"))?;
                    seen.push((glib::Bytes::from_owned(pixels), name.clone()));
                    name
                }
            };
            frames.push(json!({
                "image": name,
                "size": [frame.paintable.intrinsic_width(), frame.paintable.intrinsic_height()],
                "pointer": [frame.pointer.0, frame.pointer.1],
                "pressed": frame.pressed,
            }));
        }
        let marks: Vec<Value> = self
            .marks
            .iter()
            .map(|(name, frame)| json!({ "name": name, "frame": frame }))
            .collect();
        println!("{} frames, {} pictures", frames.len(), seen.len());
        let timeline = json!({ "fps": FPS, "scale": scale, "frames": frames, "marks": marks });
        std::fs::write(dir.join("timeline.json"), timeline.to_string())
            .map_err(|e| format!("cannot write timeline.json: {e}"))?;
        self.window.destroy();
        Ok(())
    }
}

fn frames_in(secs: f64) -> u32 {
    (secs * f64::from(FPS)).round().max(1.0) as u32
}

// ---- Scenes ----

/// First screen, Make This the Host, and two computers dragged in, one to
/// each side of the host.
fn setup(tour: &mut Tour) -> Result<(), String> {
    use DeviceStatus::{Connected, Connecting, WaitingApproval};
    tour.role(Role::Standby, None);
    tour.show()?;
    tour.pointer = (330.0, 400.0);
    tour.hold(0.8);
    let button = tour.button("home-make-host", 0);
    let request = tour.click(&button, 0.9);
    assert!(matches!(request, FrontendRequest::BecomeHost));

    let mut group = Group::new(STUDIO, &tour.thumbs);
    tour.role(Role::Host, None);
    tour.resize(HOST_SIZE.0, HOST_SIZE.1);
    tour.event(FrontendEvent::DiscoveryStarted);
    tour.event(group.event());
    tour.mark("host");
    tour.pointer = (430.0, 330.0);
    tour.hold(1.4);
    for (n, computer) in [OFFICE, MACBOOK].into_iter().enumerate() {
        group.set(computer, WaitingApproval);
        tour.event(group.event());
        tour.mark("found");
        // The card is laid out with the next frames.
        tour.hold(0.9);
        let card = tour
            .window
            .pending_card(computer.fingerprint)
            .expect("a card for the new computer");
        let on_card = tour.center(card.upcast_ref());
        tour.move_to(on_card, if n == 0 { 0.8 } else { 0.5 });
        tour.hold(0.25);
        // The free cell right of the host, then the one left of it.
        let canvas = tour.window.arrangement_canvas();
        let host = canvas.tile(STUDIO.fingerprint).expect("the host's tile");
        // Tile plus gap, at the canvas' current scale.
        let pitch = f64::from(tour.bounds(&host).width()) * 200.0 / 184.0;
        let (x, y) = tour.center(&host);
        let side = if n == 0 { 1.0 } else { -1.0 };
        tour.drag_in(computer, (x + side * pitch, y), 1.0, 18.0, &mut group);
        tour.hold(0.2);
        group.set(computer, Connecting);
        tour.event(group.event());
        tour.mark("allowed");
        if n == 0 {
            tour.hold(0.5);
        } else {
            tour.move_to((440.0, 320.0), 0.5);
        }
        group.set(computer, Connected);
        tour.event(group.event());
        tour.picture(computer)?;
        tour.mark("connected");
        tour.hold(if n == 0 { 1.1 } else { 0.4 });
    }
    tour.event(FrontendEvent::DiscoveryFinished {
        new_devices: 2,
        awaiting_approval: 0,
    });
    tour.mark("done");
    tour.hold(2.2);
    Ok(())
}

/// Size of the host's window in the scenes. Its default is 900 × 580; the
/// user may resize it, and a smaller one can be shown larger.
const HOST_SIZE: (i32, i32) = (660, 520);

/// The host with both computers connected, and no search running.
fn connected_host(tour: &Tour) -> Result<Group, String> {
    let mut group = Group::new(STUDIO, &tour.thumbs);
    for computer in [OFFICE, MACBOOK] {
        group.set(computer, DeviceStatus::Connected);
    }
    tour.role(Role::Host, None);
    tour.resize(HOST_SIZE.0, HOST_SIZE.1);
    tour.event(group.event());
    tour.picture(OFFICE)?;
    tour.picture(MACBOOK)?;
    Ok(group)
}

/// Frosted glass under the pointer, a move to a free cell, a swap.
fn arrange(tour: &mut Tour) -> Result<(), String> {
    let mut group = connected_host(tour)?;
    tour.show()?;
    tour.pointer = (96.0, 330.0);
    tour.hold(0.8);
    let macbook = tour.tile_center(MACBOOK);
    tour.move_to(macbook, 0.8);
    tour.mark("hover");
    tour.hold(0.9);
    let studio = tour.tile_center(STUDIO);
    let up = (studio.0, studio.1 - 90.0);
    tour.drag(up, 1.1, 24.0, &mut group);
    tour.hold(0.7);
    // Fitting the new shape into the window has moved the tile.
    let macbook = tour.tile_center(MACBOOK);
    tour.move_to(macbook, 0.4);
    tour.hold(0.4);
    let office = tour.tile_center(OFFICE);
    tour.drag((office.0 + 8.0, office.1 + 8.0), 1.0, -20.0, &mut group);
    tour.hold(0.7);
    tour.move_to((500.0, 150.0), 0.7);
    tour.hold(1.8);
    Ok(())
}

/// A controlled computer takes over as the host.
fn handover(tour: &mut Tour) -> Result<(), String> {
    use DeviceStatus::{Connected, Connecting};
    tour.role(
        Role::Member,
        Some(OwnerInfo {
            fingerprint: STUDIO.fingerprint.into(),
            name: STUDIO.name.into(),
            address: STUDIO.address(),
            status: OwnerStatus::Connected,
        }),
    );
    tour.event(FrontendEvent::TakeOver(TakeOverStatus::Available));
    tour.show()?;
    tour.pointer = (350.0, 404.0);
    tour.hold(1.4);
    let button = tour.button("takeover-button", 0);
    let request = tour.click(&button, 0.9);
    assert!(matches!(request, FrontendRequest::TakeOverHost));
    tour.event(FrontendEvent::TakeOver(TakeOverStatus::InProgress));
    tour.mark("progress");
    tour.hold(1.1);

    // The arrangement of the old host, now with this computer as origin.
    let mut old = Group::new(STUDIO, &tour.thumbs);
    old.set(OFFICE, Connected);
    old.set(MACBOOK, Connected);
    let mut group = Group::new(MACBOOK, &tour.thumbs);
    group.arrangement = old.arrangement;
    group.arrangement.normalize(MACBOOK.fingerprint);
    for computer in [STUDIO, OFFICE] {
        group.set(computer, Connecting);
    }
    tour.role(Role::Host, None);
    tour.resize(HOST_SIZE.0, HOST_SIZE.1);
    tour.event(group.event());
    tour.mark("host");
    tour.pointer = (350.0, 340.0);
    tour.hold(0.8);
    for computer in [STUDIO, OFFICE] {
        group.set(computer, Connected);
        tour.event(group.event());
        tour.picture(computer)?;
        tour.hold(0.4);
    }
    tour.mark("done");
    tour.move_to((420.0, 330.0), 0.7);
    tour.hold(2.0);
    Ok(())
}

/// The same window in one language after the other, then dark.
fn languages(tour: &mut Tour) -> Result<(), String> {
    connected_host(tour)?;
    let mut group = Group::new(STUDIO, &tour.thumbs);
    group.set(OFFICE, DeviceStatus::Connected);
    group.set(MACBOOK, DeviceStatus::WaitingApproval);
    tour.event(group.event());
    tour.show()?;
    use Language::{Ar, De, En, Es, Fr, Ja, Ko, ZhHans};
    for lang in [En, ZhHans, Es, Ja, De, Ko, Ar, Fr] {
        dev_snapshot::set_language(lang.tag());
        tour.pump(Duration::from_millis(300));
        tour.started = Instant::now() - Duration::from_secs(1) * tour.frames.len() as u32 / FPS;
        tour.mark(lang.tag());
        tour.frame();
    }
    dev_snapshot::set_language(En.tag());
    adw::StyleManager::default().set_color_scheme(adw::ColorScheme::ForceDark);
    tour.pump(Duration::from_millis(500));
    tour.mark("dark");
    tour.frame();
    Ok(())
}

// ---- Command line ----

type Scene = fn(&mut Tour) -> Result<(), String>;

fn scene(name: &str) -> Option<(Computer, Scene)> {
    Some(match name {
        "setup" => (STUDIO, setup),
        "arrange" => (STUDIO, arrange),
        "handover" => (MACBOOK, handover),
        "languages" => (STUDIO, languages),
        _ => return None,
    })
}

const USAGE: &str = "usage: ui_tour <setup|arrange|handover|languages> <out-dir> \
                     --wallpapers <dir> [--lang CODE] [--scale N]";

fn run(args: &[String]) -> Result<(), String> {
    let mut positional = Vec::new();
    let (mut wallpapers, mut lang, mut scale) = (None, Language::En, 2.0_f32);
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        let mut value = || iter.next().ok_or_else(|| format!("{arg} needs a value"));
        match arg.as_str() {
            "--wallpapers" => wallpapers = Some(PathBuf::from(value()?)),
            "--lang" => lang = Language::from_tag(value()?).ok_or("unknown language")?,
            "--scale" => {
                scale = value()?
                    .parse()
                    .ok()
                    .filter(|s| (0.5..=4.0).contains(s))
                    .ok_or("--scale is a number from 0.5 to 4")?;
            }
            _ => positional.push(arg.as_str()),
        }
    }
    let ([name, dir], Some(wallpapers)) = (positional.as_slice(), wallpapers) else {
        return Err(USAGE.into());
    };
    let (me, play) = scene(name).ok_or(USAGE)?;
    let dir = Path::new(dir);
    if !dir.is_dir() {
        return Err(format!("{} is not a directory", dir.display()));
    }
    let _cache = init_ui(false, lang)?;
    let mut tour = Tour::new(me, &wallpapers)?;
    play(&mut tour)?;
    tour.save(dir, scale)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("ui_tour: {e}");
            ExitCode::FAILURE
        }
    }
}
