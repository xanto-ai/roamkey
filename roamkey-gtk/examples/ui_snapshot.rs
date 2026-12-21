//! Development tool: render a RoamKey screen with fake data to a PNG
//! without showing anything on screen.
//!
//! ```sh
//! cargo run -p roamkey-gtk --example ui_snapshot -- list
//! cargo run -p roamkey-gtk --example ui_snapshot -- <screen> <out.png> [width height] [--dark] [--scale N]
//! ```
//!
//! Nothing here starts the daemon, opens the IPC socket, takes the GUI
//! single-instance lock, reads or writes the user's config, or creates a
//! menu bar / status item. The bundled glyph fonts are staged into a
//! private temporary cache directory that is removed on exit.
//!
//! How it stays invisible: GTK only produces render nodes for mapped
//! widgets, so the window really is presented. On macOS the process is
//! switched to the "prohibited" activation policy (no Dock icon, can never
//! become the active app, so it cannot take keyboard focus) and the native
//! window is made fully transparent and click-through before it is
//! ordered in. The rendered frame is then re-rendered offscreen with the
//! window's own GSK renderer and saved with `gdk::Texture::save_to_png`.
//!
//! Adding a screen: write a `fn my_screen() -> gtk::Window` that builds the
//! UI with fake data (use `roamkey_gtk::dev_snapshot` for crate-private
//! widgets), then add one line to [`SCREENS`].

use std::{
    cell::Cell,
    collections::{HashMap, HashSet},
    net::{IpAddr, Ipv4Addr},
    path::{Path, PathBuf},
    process::ExitCode,
    rc::Rc,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use adw::prelude::*;
use gtk::{gdk, glib, graphene, gsk};
use roamkey_gtk::{BuildInfo, dev_snapshot};
use roamkey_ipc::{ClientConfig, ClientState, IncomingPeerConfig, Position};

/// One renderable screen.
struct Screen {
    name: &'static str,
    about: &'static str,
    /// Size used when the command line does not give one.
    size: (i32, i32),
    build: fn() -> gtk::Window,
}

/// Screen registry: name → builder. Add new screens here.
const SCREENS: &[Screen] = &[
    Screen {
        name: "main-window",
        about: "Main window: two outgoing computers (first expanded), one incoming authorization",
        size: (600, 2600),
        build: main_window,
    },
    Screen {
        name: "launch-at-login-on",
        about: "Main window after a LaunchAtLogin(true) event (General group shows the switch on)",
        size: (600, 1100),
        build: launch_at_login_on,
    },
    Screen {
        name: "launch-at-login-off",
        about: "Main window after a LaunchAtLogin(false) event",
        size: (600, 1100),
        build: launch_at_login_off,
    },
    Screen {
        name: "file-gates",
        about: "File switches: outgoing and incoming rows expanded, peers support file transfer",
        size: (600, 2300),
        build: file_gates,
    },
    Screen {
        name: "file-gates-peer-unsupported",
        about: "File switches when the peer doesn't support file transfer (outgoing and incoming)",
        size: (600, 2300),
        build: file_gates_peer_unsupported,
    },
    Screen {
        name: "file-gates-local-unsupported",
        about: "File switches when this computer doesn't support file transfer",
        size: (600, 2300),
        build: file_gates_local_unsupported,
    },
    #[cfg(target_os = "macos")]
    Screen {
        name: "permissions-none",
        about: "macOS permissions guide: nothing granted yet",
        size: (560, 380),
        build: permissions_none,
    },
    #[cfg(target_os = "macos")]
    Screen {
        name: "permissions-accessibility-only",
        about: "macOS permissions guide: Accessibility granted, Input Monitoring missing",
        size: (560, 380),
        build: permissions_accessibility_only,
    },
    #[cfg(target_os = "macos")]
    Screen {
        name: "permissions-input-monitoring-only",
        about: "macOS permissions guide: Input Monitoring granted, Accessibility missing",
        size: (560, 380),
        build: permissions_input_monitoring_only,
    },
    #[cfg(target_os = "macos")]
    Screen {
        name: "permissions-all",
        about: "macOS permissions guide: everything granted, restarting by itself",
        size: (560, 380),
        build: permissions_all,
    },
    #[cfg(target_os = "macos")]
    Screen {
        name: "permissions-all-reopen",
        about: "macOS permissions guide: everything granted, development build must be reopened",
        size: (560, 380),
        build: permissions_all_reopen,
    },
    #[cfg(target_os = "macos")]
    Screen {
        name: "permissions-restart-offered",
        about: "macOS permissions guide: Accessibility granted, Input Monitoring still off, manual restart offered",
        size: (560, 380),
        build: permissions_restart_offered,
    },
];

/// Fake commit used for both the local build and the matching peer, so
/// the version indicator renders in its "matched" state.
const FAKE_COMMIT: &[u8; 8] = b"33c9312a";

fn main_window() -> gtk::Window {
    let lan = |last: u8| IpAddr::V4(Ipv4Addr::new(192, 168, 1, last));

    let studio_ip = lan(20);
    let studio = (
        0,
        ClientConfig {
            hostname: Some("studio-mac.local".into()),
            pos: Position::Right,
            clipboard_send: true,
            clipboard_receive: true,
            ..ClientConfig::default()
        },
        ClientState {
            active: true,
            alive: true,
            dns_ips: vec![studio_ip],
            ips: HashSet::from([studio_ip]),
            latencies: HashMap::from([(studio_ip, Some(1_800))]),
            peer_commit: Some(*FAKE_COMMIT),
            ..ClientState::default()
        },
    );

    let office_ip = lan(42);
    let office = (
        1,
        ClientConfig {
            hostname: Some("office-pc".into()),
            pos: Position::Left,
            ..ClientConfig::default()
        },
        ClientState {
            dns_ips: vec![office_ip],
            ips: HashSet::from([office_ip]),
            ..ClientState::default()
        },
    );

    let authorized = HashMap::from([(
        "3f:9a:c2:71:0b:5e:d4:88:16:ae:27:c9:40:f3:6b:12:8d:e5:a0:39:74:c6:1f:b2:5d:08:e7:93:2a:6c:b1:4f"
            .to_string(),
        IncomingPeerConfig {
            description: "MacBook Air".into(),
            last_addr: Some("192.0.2.31".into()),
            last_hostname: Some("macbook-air.local".into()),
            clipboard_receive: true,
            clipboard_send: true,
            ..IncomingPeerConfig::default()
        },
    )]);

    let window = dev_snapshot::main_window(
        vec![studio, office],
        authorized,
        "my-mac.local",
        "a7:42:1c:e9:5b:03:f8:6d:92:b4:17:c0:3e:a5:48:d1:6f:2b:90:e3:c7:58:0a:14:bd:66:f1:29:83:4e:d7:c5",
    );
    expand_first(&window, "ClientRow");
    window
}

const FILE_GATES_FINGERPRINT: &str = "3f:9a:c2:71:0b:5e:d4:88:16:ae:27:c9:40:f3:6b:12:8d:e5:a0:39:74:c6:1f:b2:5d:08:e7:93:2a:6c:b1:4f";

/// Shared builder for the `file-gates*` screens: one outgoing computer
/// and one incoming authorization, both expanded, file switches on.
fn file_gates_window(
    outgoing_support: Option<bool>,
    incoming_support: Option<bool>,
    local_supported: bool,
) -> gtk::Window {
    let ip = IpAddr::V4(Ipv4Addr::new(192, 168, 1, 20));
    let client = (
        0,
        ClientConfig {
            hostname: Some("studio-mac.local".into()),
            pos: Position::Right,
            clipboard_send: true,
            clipboard_receive: true,
            file_send: true,
            file_receive: true,
            ..ClientConfig::default()
        },
        ClientState {
            active: true,
            alive: true,
            dns_ips: vec![ip],
            ips: HashSet::from([ip]),
            latencies: HashMap::from([(ip, Some(1_800))]),
            peer_commit: Some(*FAKE_COMMIT),
            file_transfer_supported: outgoing_support,
            ..ClientState::default()
        },
    );
    let authorized = HashMap::from([(
        FILE_GATES_FINGERPRINT.to_string(),
        IncomingPeerConfig {
            description: "MacBook Air".into(),
            last_addr: Some("192.0.2.31".into()),
            last_hostname: Some("macbook-air.local".into()),
            clipboard_receive: true,
            clipboard_send: true,
            file_send: true,
            file_receive: true,
            ..IncomingPeerConfig::default()
        },
    )]);
    let window = dev_snapshot::main_window(
        vec![client],
        authorized,
        "my-mac.local",
        "a7:42:1c:e9:5b:03:f8:6d:92:b4:17:c0:3e:a5:48:d1:6f:2b:90:e3:c7:58:0a:14:bd:66:f1:29:83:4e:d7:c5",
    );
    dev_snapshot::set_incoming_peer_file_transfer(
        &window,
        FILE_GATES_FINGERPRINT,
        incoming_support,
    );
    dev_snapshot::set_local_file_transfer(&window, local_supported);
    expand_first(&window, "ClientRow");
    expand_first(&window, "KeyRow");
    window
}

fn launch_at_login_window(enabled: bool) -> gtk::Window {
    let window = dev_snapshot::main_window(
        Vec::new(),
        HashMap::new(),
        "my-mac.local",
        "a7:42:1c:e9:5b:03:f8:6d:92:b4:17:c0:3e:a5:48:d1:6f:2b:90:e3:c7:58:0a:14:bd:66:f1:29:83:4e:d7:c5",
    );
    dev_snapshot::set_launch_at_login(&window, enabled);
    window
}

fn launch_at_login_on() -> gtk::Window {
    launch_at_login_window(true)
}

fn launch_at_login_off() -> gtk::Window {
    launch_at_login_window(false)
}

fn file_gates() -> gtk::Window {
    file_gates_window(Some(true), Some(true), true)
}

fn file_gates_peer_unsupported() -> gtk::Window {
    file_gates_window(Some(false), Some(false), true)
}

fn file_gates_local_unsupported() -> gtk::Window {
    file_gates_window(Some(true), Some(true), false)
}

/// Expand the first descendant row whose GType name is `type_name`.
fn expand_first(root: &impl IsA<gtk::Widget>, type_name: &str) {
    let mut stack = vec![root.as_ref().clone()];
    while let Some(widget) = stack.pop() {
        if widget.type_().name() == type_name {
            if let Some(row) = widget.downcast_ref::<adw::ExpanderRow>() {
                row.set_expanded(true);
                return;
            }
        }
        // Push in reverse so the first child is visited first.
        let mut children = Vec::new();
        let mut child = widget.first_child();
        while let Some(c) = child {
            child = c.next_sibling();
            children.push(c);
        }
        stack.extend(children.into_iter().rev());
    }
}

#[cfg(target_os = "macos")]
fn permissions_none() -> gtk::Window {
    dev_snapshot::permissions_window(dev_snapshot::PermissionsScreen::Waiting {
        accessibility: false,
        input_monitoring: false,
    })
}

#[cfg(target_os = "macos")]
fn permissions_accessibility_only() -> gtk::Window {
    dev_snapshot::permissions_window(dev_snapshot::PermissionsScreen::Waiting {
        accessibility: true,
        input_monitoring: false,
    })
}

#[cfg(target_os = "macos")]
fn permissions_input_monitoring_only() -> gtk::Window {
    dev_snapshot::permissions_window(dev_snapshot::PermissionsScreen::Waiting {
        accessibility: false,
        input_monitoring: true,
    })
}

#[cfg(target_os = "macos")]
fn permissions_all() -> gtk::Window {
    dev_snapshot::permissions_window(dev_snapshot::PermissionsScreen::Relaunching)
}

#[cfg(target_os = "macos")]
fn permissions_all_reopen() -> gtk::Window {
    dev_snapshot::permissions_window(dev_snapshot::PermissionsScreen::ReopenManually)
}

#[cfg(target_os = "macos")]
fn permissions_restart_offered() -> gtk::Window {
    dev_snapshot::permissions_window(dev_snapshot::PermissionsScreen::RestartOffered)
}

struct Options {
    screen: &'static Screen,
    output: PathBuf,
    size: (i32, i32),
    dark: bool,
    scale: f32,
}

const USAGE: &str = "usage:
  ui_snapshot list
  ui_snapshot <screen> <out.png> [width height] [--dark] [--scale N]

Renders a screen with fake data to a PNG without showing a window.
--dark selects the dark style (default light); --scale sets the pixel
density of the output (default 2, i.e. Retina).";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("list") {
        for screen in SCREENS {
            println!(
                "{:<16} {}x{}  {}",
                screen.name, screen.size.0, screen.size.1, screen.about
            );
        }
        return ExitCode::SUCCESS;
    }
    let options = match parse_args(&args) {
        Ok(options) => options,
        Err(e) => {
            eprintln!("ui_snapshot: {e}\n\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    match render(&options) {
        Ok(()) => {
            println!("{}", options.output.display());
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("ui_snapshot: {e}");
            ExitCode::FAILURE
        }
    }
}

fn parse_args(args: &[String]) -> Result<Options, String> {
    let mut positional = Vec::new();
    let mut dark = false;
    let mut scale = 2.0_f32;
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--dark" => dark = true,
            "--light" => dark = false,
            "--scale" => {
                let value = iter.next().ok_or("--scale needs a value")?;
                scale = value
                    .parse()
                    .ok()
                    .filter(|s: &f32| *s > 0.0 && *s <= 4.0)
                    .ok_or_else(|| format!("invalid --scale {value:?} (0 < N <= 4)"))?;
            }
            "-h" | "--help" => return Err("help requested".into()),
            other if other.starts_with("--") => return Err(format!("unknown option {other}")),
            _ => positional.push(arg.as_str()),
        }
    }
    let (name, output, size) = match positional.as_slice() {
        [name, output] => (*name, *output, None),
        [name, output, w, h] => {
            let parse = |v: &str| {
                v.parse::<i32>()
                    .ok()
                    .filter(|n| (100..=8000).contains(n))
                    .ok_or_else(|| format!("invalid size {v:?} (100..=8000)"))
            };
            (*name, *output, Some((parse(w)?, parse(h)?)))
        }
        [] => return Err("missing screen name".into()),
        _ => return Err("expected <screen> <out.png> [width height]".into()),
    };
    let screen = SCREENS.iter().find(|s| s.name == name).ok_or_else(|| {
        let names: Vec<_> = SCREENS.iter().map(|s| s.name).collect();
        format!("unknown screen {name:?}; available: {}", names.join(", "))
    })?;
    Ok(Options {
        screen,
        output: PathBuf::from(output),
        size: size.unwrap_or(screen.size),
        dark,
        scale,
    })
}

/// Private temporary directory, removed (by its recorded path) on drop.
struct TempDir(PathBuf);

impl TempDir {
    fn new() -> Result<Self, String> {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or_default();
        let path = std::env::temp_dir().join(format!(
            "roamkey-ui-snapshot-{}-{nanos}",
            std::process::id()
        ));
        // create_dir (not create_dir_all) fails if the path already exists,
        // so we never adopt a directory we did not create.
        std::fs::create_dir(&path)
            .map_err(|e| format!("cannot create temp dir {}: {e}", path.display()))?;
        Ok(Self(path))
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn render(options: &Options) -> Result<(), String> {
    if let Some(parent) = options
        .output
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
    {
        if !parent.is_dir() {
            return Err(format!(
                "output directory {} does not exist",
                parent.display()
            ));
        }
    }

    // glyph_font::install stages fonts under $XDG_CACHE_HOME; keep that
    // out of the user's real cache.
    let cache = TempDir::new()?;
    // SAFETY: single-threaded at this point; nothing else reads the env yet.
    unsafe { std::env::set_var("XDG_CACHE_HOME", &cache.0) };

    #[cfg(target_os = "macos")]
    let initialised = macos::init_without_dock_icon(adw::init);
    #[cfg(not(target_os = "macos"))]
    let initialised = adw::init();
    initialised.map_err(|e| format!("cannot initialise GTK/libadwaita: {e}"))?;

    adw::StyleManager::default().set_color_scheme(if options.dark {
        adw::ColorScheme::ForceDark
    } else {
        adw::ColorScheme::ForceLight
    });

    dev_snapshot::init(BuildInfo {
        local_commit: *FAKE_COMMIT,
        version: env!("CARGO_PKG_VERSION"),
        build_time: "2026-12-21 00:00:00 +00:00",
        rust_version: "rustc 1.95.0 (59807616e 2026-04-14)",
        source_url: "https://github.com/xanto-ai/roamkey",
    });

    let window = (options.screen.build)();
    window.set_default_size(options.size.0, options.size.1);
    window.set_resizable(false);
    window.set_focusable(false);
    WidgetExt::realize(&window);
    #[cfg(target_os = "macos")]
    macos::make_invisible(&window)?;

    let texture = capture(&window, options.scale)?;
    texture
        .save_to_png(&options.output)
        .map_err(|e| format!("cannot write {}: {e}", options.output.display()))?;
    window.destroy();
    drop(cache);
    check_png(&options.output)
}

/// Present the window, wait for it to paint, then re-render its last
/// frame offscreen at `scale`.
fn capture(window: &gtk::Window, scale: f32) -> Result<gdk::Texture, String> {
    let main_context = glib::MainContext::default();
    let painted = Rc::new(Cell::new(0u32));

    window.present();
    let frame_clock = window
        .frame_clock()
        .ok_or("window has no frame clock after present")?;
    let handler = frame_clock.connect_after_paint({
        let painted = painted.clone();
        move |_| painted.set(painted.get() + 1)
    });

    // A couple of frames let late style/icon loads and the expander
    // animation settle; then wait briefly for anything time-based.
    let deadline = std::time::Instant::now() + Duration::from_secs(15);
    while painted.get() < 3 {
        if std::time::Instant::now() > deadline {
            frame_clock.disconnect(handler);
            return Err("timed out waiting for the window to paint".into());
        }
        frame_clock.request_phase(gdk::FrameClockPhase::PAINT);
        main_context.iteration(true);
    }
    #[cfg(target_os = "macos")]
    {
        let (want_w, want_h) = window.default_size();
        if window.width() < want_w || window.height() < want_h {
            macos::force_size(window, want_w, want_h)?;
        }
    }
    let settle = Rc::new(Cell::new(false));
    glib::timeout_add_local_once(Duration::from_millis(400), {
        let settle = settle.clone();
        move || settle.set(true)
    });
    while !settle.get() {
        frame_clock.request_phase(gdk::FrameClockPhase::PAINT);
        main_context.iteration(true);
    }
    // One more paint so the final state is in the render node.
    let target = painted.get() + 1;
    while painted.get() < target {
        if std::time::Instant::now() > deadline {
            break;
        }
        frame_clock.request_phase(gdk::FrameClockPhase::PAINT);
        main_context.iteration(true);
    }
    frame_clock.disconnect(handler);

    let paintable = gtk::WidgetPaintable::new(Some(window));
    let image = paintable.current_image();
    let (w, h) = (image.intrinsic_width(), image.intrinsic_height());
    if w <= 0 || h <= 0 {
        return Err(format!("window rendered nothing ({w}x{h})"));
    }
    let snapshot = gtk::Snapshot::new();
    snapshot.scale(scale, scale);
    image.snapshot(&snapshot, w as f64, h as f64);
    let node = snapshot
        .to_node()
        .ok_or("window produced an empty render node")?;
    let renderer = window
        .renderer()
        .ok_or("window has no renderer")?
        .upcast::<gsk::Renderer>();
    let viewport = graphene::Rect::new(0.0, 0.0, w as f32 * scale, h as f32 * scale);
    Ok(renderer.render_texture(&node, Some(&viewport)))
}

/// Reject an output that is fully transparent or a single flat colour.
fn check_png(path: &Path) -> Result<(), String> {
    let texture = gdk::Texture::from_filename(path)
        .map_err(|e| format!("cannot read back {}: {e}", path.display()))?;
    let (w, h) = (texture.width() as usize, texture.height() as usize);
    let stride = w * 4;
    let mut pixels = vec![0u8; stride * h];
    texture.download(&mut pixels, stride);
    let first = &pixels[0..4];
    let varied = pixels.chunks_exact(4).any(|p| p != first);
    let opaque = pixels.chunks_exact(4).any(|p| p[3] != 0);
    if !varied || !opaque {
        return Err(format!("{} is blank ({w}x{h})", path.display()));
    }
    Ok(())
}

#[cfg(target_os = "macos")]
mod macos {
    //! Minimal AppKit calls through the Objective-C runtime.

    use std::ffi::{CStr, c_void};

    use gtk::prelude::*;
    use gtk::{gdk, glib::translate::ToGlibPtr};

    type Id = *mut c_void;

    #[link(name = "objc")]
    unsafe extern "C" {
        fn objc_getClass(name: *const std::ffi::c_char) -> Id;
        fn sel_registerName(name: *const std::ffi::c_char) -> Id;
        fn objc_msgSend();
    }

    #[link(name = "AppKit", kind = "framework")]
    unsafe extern "C" {}

    // Exported by libgtk-4 on macOS.
    unsafe extern "C" {
        fn gdk_macos_surface_get_native_window(surface: *mut c_void) -> Id;
    }

    fn sel(name: &CStr) -> Id {
        unsafe { sel_registerName(name.as_ptr()) }
    }

    fn shared_app() -> Id {
        unsafe {
            let send: unsafe extern "C" fn(Id, Id) -> Id =
                std::mem::transmute(objc_msgSend as unsafe extern "C" fn());
            send(
                objc_getClass(c"NSApplication".as_ptr()),
                sel(c"sharedApplication"),
            )
        }
    }

    // `const GTestConfig *const g_test_config_vars` in GLib; the first
    // field is `gboolean test_initialized`.
    #[link(name = "glib-2.0")]
    unsafe extern "C" {
        static g_test_config_vars: *mut i32;
    }

    /// GTK's macOS backend turns an unbundled process into a regular
    /// foreground app (`TransformProcessType`, i.e. a Dock icon) while
    /// opening the display, unless GLib's test mode is flagged. Flag it
    /// only for the duration of `init` and restore it right after.
    pub fn init_without_dock_icon<T>(init: impl FnOnce() -> T) -> T {
        unsafe {
            let flag = g_test_config_vars;
            let saved = *flag;
            *flag = 1;
            let result = init();
            *flag = saved;
            hide_from_dock();
            result
        }
    }

    /// NSApplicationActivationPolicyProhibited: no Dock icon, no menu
    /// bar, and the app can never become active (so never takes focus).
    fn hide_from_dock() {
        unsafe {
            let app = shared_app();
            if app.is_null() {
                return;
            }
            let send: unsafe extern "C" fn(Id, Id, isize) -> bool =
                std::mem::transmute(objc_msgSend as unsafe extern "C" fn());
            send(app, sel(c"setActivationPolicy:"), 2);
        }
    }

    fn native_window(window: &gtk::Window) -> Result<Id, String> {
        let surface = window
            .surface()
            .ok_or("window has no surface after realize")?;
        let ns_window = unsafe {
            let raw: *mut gdk::ffi::GdkSurface = surface.to_glib_none().0;
            gdk_macos_surface_get_native_window(raw.cast())
        };
        if ns_window.is_null() {
            return Err("no native NSWindow for the GDK surface".into());
        }
        Ok(ns_window)
    }

    #[repr(C)]
    struct Rect {
        x: f64,
        y: f64,
        width: f64,
        height: f64,
    }

    /// macOS clamps a window to the visible screen area when it is shown.
    /// Resize the (invisible) native window directly afterwards so screens
    /// taller than the display can still be captured at their full size.
    pub fn force_size(window: &gtk::Window, width: i32, height: i32) -> Result<(), String> {
        let ns_window = native_window(window)?;
        unsafe {
            let send: unsafe extern "C" fn(Id, Id, Rect, bool) =
                std::mem::transmute(objc_msgSend as unsafe extern "C" fn());
            let frame = Rect {
                x: 0.0,
                y: 0.0,
                width: width as f64,
                height: height as f64,
            };
            send(ns_window, sel(c"setFrame:display:"), frame, false);
        }
        Ok(())
    }

    /// Fully transparent, click-through, never key: the window can be
    /// ordered in (GTK only paints mapped widgets) without anything
    /// visible or interactive appearing on screen.
    pub fn make_invisible(window: &gtk::Window) -> Result<(), String> {
        let ns_window = native_window(window)?;
        unsafe {
            let send_f64: unsafe extern "C" fn(Id, Id, f64) =
                std::mem::transmute(objc_msgSend as unsafe extern "C" fn());
            let send_bool: unsafe extern "C" fn(Id, Id, bool) =
                std::mem::transmute(objc_msgSend as unsafe extern "C" fn());
            send_f64(ns_window, sel(c"setAlphaValue:"), 0.0);
            send_bool(ns_window, sel(c"setIgnoresMouseEvents:"), true);
            send_bool(ns_window, sel(c"setHasShadow:"), false);
            send_bool(ns_window, sel(c"setExcludedFromWindowsMenu:"), true);
        }
        Ok(())
    }
}
