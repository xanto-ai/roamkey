//! What the development tools `ui_snapshot` and `ui_tour` share: starting
//! GTK without a trace on screen, and turning a shown window into a texture.

// Each tool uses its part.
#![allow(dead_code)]

use std::{
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

use adw::prelude::*;
use gtk::{gdk, graphene, gsk};
use roamkey_gtk::{BuildInfo, dev_snapshot};
use roamkey_i18n::Language;
use roamkey_ipc::thumb::Thumb;

/// Fake commit used for both the local build and the matching peer, so
/// the version indicator renders in its "matched" state.
pub const FAKE_COMMIT: &[u8; 8] = b"33c9312a";

/// `root` and everything below it, parents before children.
pub fn descendants(root: &impl IsA<gtk::Widget>) -> Vec<gtk::Widget> {
    let mut out = Vec::new();
    let mut stack = vec![root.as_ref().clone()];
    while let Some(widget) = stack.pop() {
        // Push in reverse so the first child is visited first.
        let mut child = widget.last_child();
        while let Some(c) = child {
            child = c.prev_sibling();
            stack.push(c);
        }
        out.push(widget);
    }
    out
}

/// The wallpaper colour blocks of the picture at `path`.
pub fn thumb_of(path: &Path) -> Result<Thumb, String> {
    let texture = gdk::Texture::from_filename(path)
        .map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    let (w, h) = (texture.width() as usize, texture.height() as usize);
    let mut bgra = vec![0u8; w * h * 4];
    texture.download(&mut bgra, w * 4);
    let rgb: Vec<u8> = bgra
        .chunks_exact(4)
        .flat_map(|p| {
            let argb = u32::from_ne_bytes([p[0], p[1], p[2], p[3]]);
            [(argb >> 16) as u8, (argb >> 8) as u8, argb as u8]
        })
        .collect();
    Thumb::from_rgb(w, h, &rgb).ok_or_else(|| format!("{} is too small", path.display()))
}

/// Private temporary directory, removed (by its recorded path) on drop.
pub struct TempDir(PathBuf);

impl TempDir {
    pub fn new() -> Result<Self, String> {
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

/// Everything a window needs before it is built. The returned directory
/// must outlive the window.
pub fn init_ui(dark: bool, lang: Language) -> Result<TempDir, String> {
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

    adw::StyleManager::default().set_color_scheme(if dark {
        adw::ColorScheme::ForceDark
    } else {
        adw::ColorScheme::ForceLight
    });

    dev_snapshot::set_language(lang.tag());
    dev_snapshot::init(BuildInfo {
        local_commit: *FAKE_COMMIT,
        version: env!("CARGO_PKG_VERSION"),
        build_time: "2026-12-21 00:00:00 +00:00",
        rust_version: "rustc 1.95.0 (59807616e 2026-04-14)",
        source_url: "https://github.com/xanto-ai/roamkey",
    });
    Ok(cache)
}

/// Re-render the last frame of a window that was shown, offscreen at
/// `scale`.
pub fn capture(window: &gtk::Window, scale: f32) -> Result<gdk::Texture, String> {
    let paintable = gtk::WidgetPaintable::new(Some(window));
    let image = paintable.current_image();
    let (w, h) = (image.intrinsic_width(), image.intrinsic_height());
    if w <= 0 || h <= 0 {
        return Err(format!("window rendered nothing ({w}x{h})"));
    }
    let snapshot = gtk::Snapshot::new();
    snapshot.scale(scale, scale);
    image.snapshot(&snapshot, w as f64, h as f64);
    // Open popovers live on their own surfaces; draw them on top at the
    // place they occupy relative to the window.
    for popover in open_popovers(window) {
        let Some(offset) = popover_offset(window, &popover) else {
            continue;
        };
        let image = gtk::WidgetPaintable::new(Some(&popover)).current_image();
        snapshot.save();
        snapshot.translate(&graphene::Point::new(offset.0, offset.1));
        image.snapshot(
            &snapshot,
            image.intrinsic_width() as f64,
            image.intrinsic_height() as f64,
        );
        snapshot.restore();
    }
    render(window, snapshot, (w, h), scale)
}

/// What a window looked like when `image` was taken (without popovers),
/// rendered offscreen at `scale`.
pub fn capture_paintable(
    window: &impl IsA<gtk::Native>,
    image: &gdk::Paintable,
    scale: f32,
) -> Result<gdk::Texture, String> {
    let (w, h) = (image.intrinsic_width(), image.intrinsic_height());
    let snapshot = gtk::Snapshot::new();
    snapshot.scale(scale, scale);
    image.snapshot(&snapshot, w as f64, h as f64);
    render(window, snapshot, (w, h), scale)
}

fn render(
    window: &impl IsA<gtk::Native>,
    snapshot: gtk::Snapshot,
    (w, h): (i32, i32),
    scale: f32,
) -> Result<gdk::Texture, String> {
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

/// Visible popovers anywhere below `root`.
pub fn open_popovers(root: &impl IsA<gtk::Widget>) -> Vec<gtk::Popover> {
    descendants(root)
        .into_iter()
        .filter_map(|w| w.downcast::<gtk::Popover>().ok())
        .filter(|p| p.is_visible() && p.is_mapped())
        .collect()
}

/// Top-left corner of `popover`'s widget in `window`'s widget coordinates.
pub fn popover_offset(window: &gtk::Window, popover: &gtk::Popover) -> Option<(f32, f32)> {
    let popup = popover.surface()?.downcast::<gdk::Popup>().ok()?;
    let (px, py) = (popup.position_x() as f64, popup.position_y() as f64);
    let (pop_dx, pop_dy) = popover.surface_transform();
    let (win_dx, win_dy) = window.surface_transform();
    Some(((px + pop_dx - win_dx) as f32, (py + pop_dy - win_dy) as f32))
}

#[cfg(target_os = "macos")]
pub mod macos {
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

    fn native_window(window: &gtk::Native) -> Result<Id, String> {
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
        let ns_window = native_window(window.upcast_ref())?;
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

    /// Fully transparent, click-through, never key: the window or popover can be
    /// ordered in (GTK only paints mapped widgets) without anything
    /// visible or interactive appearing on screen.
    pub fn make_invisible(window: &gtk::Native) -> Result<(), String> {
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
