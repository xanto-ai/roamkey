mod arrangement_canvas;
mod authorization_window;
mod client_object;
mod client_row;
mod clipboard_privacy_window;
mod device_tile;
mod fingerprint_window;
mod glyph_font;
mod i18n;
mod identify_overlay;
mod key_object;
mod key_row;
#[cfg(target_os = "linux")]
mod linux_tray;
mod lock_recovery_window;
#[cfg(target_os = "macos")]
mod macos_privacy;
#[cfg(target_os = "macos")]
mod macos_status_item;
mod main_window;
mod modal_keys;
mod pending_card;
#[cfg(target_os = "macos")]
mod permissions_window;
mod radar;
mod release_shortcut;
mod running_app_object;
mod single_instance;
mod update_card;
mod wallpaper_art;
mod window;
#[cfg(any(windows, test))]
mod windows_dpi;
#[cfg(windows)]
mod windows_tray;
#[cfg(any(windows, test))]
mod windows_tray_icon;

use std::{cell::Cell, env, process, str, sync::OnceLock};

use main_window::MainWindow;
use window::Window;

/// Local build's commit hash, set once by [`run`] before the GTK
/// main loop starts. Read by per-row UI to compare against each
/// peer's [`roamkey_ipc::ClientState::peer_commit`] for the
/// soft-warn version-mismatch indicator.
pub(crate) static LOCAL_COMMIT: OnceLock<[u8; 8]> = OnceLock::new();

/// Convenience: returns the local commit as an 8-char ASCII string,
/// or a placeholder if unset (which would indicate a programmer
/// error since [`run`] always sets it).
pub(crate) fn local_commit_str() -> String {
    LOCAL_COMMIT
        .get()
        .and_then(|c| std::str::from_utf8(c).ok())
        .unwrap_or("????????")
        .to_string()
}

/// Build-time facts surfaced in the preferences window's About
/// section. The main binary is the one that pulls in `shadow-rs`,
/// so it constructs this and hands it off to [`run`] — that way
/// the GTK crate doesn't need its own `build.rs` or a parallel
/// `shadow!` macro invocation.
pub struct BuildInfo {
    /// 8-byte ASCII short commit; used both for the peer-version
    /// mismatch indicator and the About section.
    pub local_commit: [u8; 8],
    /// Workspace package version, e.g. `"0.11.7"`.
    pub version: &'static str,
    /// Human-readable build timestamp, e.g. `"2026-05-22 15:33:42 +00:00"`.
    pub build_time: &'static str,
    /// Compiler banner, e.g. `"rustc 1.95.0 (59807616e 2026-04-14)"`.
    pub rust_version: &'static str,
    /// Upstream source URL, opened when the About → Source row is
    /// activated.
    pub source_url: &'static str,
}

pub(crate) static BUILD_INFO: OnceLock<BuildInfo> = OnceLock::new();

/// Accessor for the About section. Returns `None` only during the
/// brief window between process start and [`run`] storing the info.
pub(crate) fn build_info() -> Option<&'static BuildInfo> {
    BUILD_INFO.get()
}

/// Entry points for the development examples only. They
/// build real UI with fake data and never connect to the daemon, open
/// the IPC socket, take the single-instance lock or touch the config.
#[doc(hidden)]
pub mod dev_snapshot {
    use std::collections::HashMap;

    use gtk::{gio, glib, prelude::*, subclass::prelude::*};
    use roamkey_ipc::{ClientConfig, ClientHandle, ClientState, FrontendEvent, IncomingPeerConfig};

    use super::{BUILD_INFO, BuildInfo, LOCAL_COMMIT, window::Window};

    pub use super::arrangement_canvas::ArrangementCanvas;
    pub use super::device_tile::DeviceTile;
    pub use super::main_window::MainWindow;
    pub use super::pending_card::PendingCard;
    pub use super::update_card::UpdateCard;

    /// Show the "Identify" overlay once and block until it is gone.
    pub fn identify_blocking(name: &str, secs: u32) {
        super::identify_overlay::dev_show_blocking(name, secs);
    }

    /// Force the UI language (`"en"`, `"zh-CN"`, ...) for the screenshot.
    pub fn set_language(tag: &str) {
        super::i18n::set_language_for_dev(tag);
    }

    /// Everything `gtk_main` sets up before building a window, minus the
    /// application, menu bar and status item. Call after `adw::init()`.
    pub fn init(info: BuildInfo) {
        let _ = LOCAL_COMMIT.set(info.local_commit);
        let _ = BUILD_INFO.set(info);
        gio::resources_register_include!("roamkey.gresource")
            .expect("Failed to register resources.");
        super::load_icons();
        super::configure_text_rendering();
        super::glyph_font::install();
    }

    /// The settings window populated as if the daemon had synced
    /// `clients` and `authorized`; `hostname` replaces this machine's
    /// real name. Built without an application and
    /// without a request writer: anything that would send a request
    /// panics, which flags a screen that needs a different setup.
    pub fn main_window(
        clients: Vec<(ClientHandle, ClientConfig, ClientState)>,
        authorized: HashMap<String, IncomingPeerConfig>,
        hostname: &str,
        fingerprint: &str,
    ) -> gtk::Window {
        let window: Window = glib::Object::new();
        window.imp().hostname_label.set_text(hostname);
        window.set_capture(true);
        window.set_emulation(true);
        window.set_pk_fp(fingerprint);
        window.update_client_list(clients);
        window.set_authorized_keys(authorized);
        window.upcast()
    }

    /// Give a window built by [`main_window`] a daemon connection. For
    /// the self-test only.
    pub fn attach_writer(window: &gtk::Window, writer: roamkey_ipc::FrontendRequestWriter) {
        if let Some(window) = window.downcast_ref::<Window>() {
            window
                .imp()
                .frontend_request_writer
                .borrow_mut()
                .replace(writer);
        }
    }

    /// Route `main`'s requests through `window`'s daemon connection, the
    /// same wiring the application uses.
    pub fn forward_requests(window: &gtk::Window, main: &MainWindow) {
        if let Some(window) = window.downcast_ref::<Window>() {
            super::forward_requests(window, main);
        }
    }

    /// Deliver a daemon event the way the application does: main window
    /// first, then the settings window if it needs it.
    pub fn dispatch_event(main: &MainWindow, window: &gtk::Window, event: FrontendEvent) {
        if let Some(window) = window.downcast_ref::<Window>() {
            super::dispatch_event(main, window, event);
        }
    }

    /// What the application does after connecting to a restarted daemon.
    pub fn forget_pictures(main: &MainWindow) {
        main.forget_pictures();
    }

    /// Expand the settings row of the connection with this handle.
    pub fn expand_client(window: &gtk::Window, handle: ClientHandle) -> bool {
        window
            .downcast_ref::<Window>()
            .is_some_and(|w| w.expand_client(handle))
    }

    /// Apply a `RequireJoinConfirm` event to a window built by
    /// [`main_window`].
    pub fn set_require_join_confirm(window: &gtk::Window, enabled: bool) {
        if let Some(window) = window.downcast_ref::<Window>() {
            window.set_require_join_confirm(enabled);
        }
    }

    /// Apply a `LaunchAtLogin` event to a window built by
    /// [`main_window`].
    pub fn set_launch_at_login(window: &gtk::Window, enabled: bool) {
        if let Some(window) = window.downcast_ref::<Window>() {
            window.set_launch_at_login(enabled);
        }
    }

    /// Apply a `LocalFileTransfer` event to a window built by
    /// [`main_window`].
    pub fn set_local_file_transfer(window: &gtk::Window, supported: bool) {
        if let Some(window) = window.downcast_ref::<Window>() {
            window.set_local_file_transfer(supported);
        }
    }

    /// Apply an `IncomingPeerFileTransfer` event to a window built by
    /// [`main_window`].
    pub fn set_incoming_peer_file_transfer(
        window: &gtk::Window,
        fingerprint: &str,
        supported: Option<bool>,
    ) {
        if let Some(window) = window.downcast_ref::<Window>() {
            window.set_incoming_peer_file_transfer(fingerprint, supported);
        }
    }

    /// The guidance shown while a controlled Mac is locked.
    pub fn lock_recovery_window(
        addr: std::net::SocketAddr,
        state: roamkey_ipc::RemoteHostState,
    ) -> gtk::Window {
        super::lock_recovery_window::LockRecoveryWindow::new("sample-fingerprint", addr, state)
            .upcast()
    }

    /// The dialog that authorizes a computer by its fingerprint.
    pub fn fingerprint_window(fingerprint: Option<String>) -> gtk::Window {
        super::fingerprint_window::FingerprintWindow::new(fingerprint).upcast()
    }

    /// The question shown when an unknown computer connects.
    pub fn authorization_window(fingerprint: &str) -> gtk::Window {
        super::authorization_window::AuthorizationWindow::new(fingerprint).upcast()
    }

    /// The clipboard privacy dialog; `running` should include the
    /// `suppressed` apps, which are otherwise looked up on this computer.
    pub fn clipboard_privacy_window(
        suppressed: Vec<String>,
        running: Vec<roamkey_ipc::RunningApp>,
    ) -> gtk::Window {
        let window = super::clipboard_privacy_window::ClipboardPrivacyWindow::new();
        window.set_running_apps(running);
        window.set_apps(suppressed);
        window.upcast()
    }

    /// What the macOS permissions guide is showing.
    #[cfg(target_os = "macos")]
    pub enum PermissionsScreen {
        /// Still waiting; each flag says whether that permission is granted.
        Waiting {
            accessibility: bool,
            input_monitoring: bool,
        },
        /// Everything granted, restarting by itself.
        Relaunching,
        /// Everything granted, but this build must be reopened by hand.
        ReopenManually,
        /// Accessibility granted at runtime, Input Monitoring still reads
        /// "not allowed" after the wait: "Restart RoamKey" is offered.
        RestartOffered,
    }

    /// The macOS permissions guide rendered from a fake state. Nothing is
    /// read from or sent to the system.
    #[cfg(target_os = "macos")]
    pub fn permissions_window(screen: PermissionsScreen) -> gtk::Window {
        use super::macos_privacy::PermissionStatus;
        use super::permissions_window::{GuidePhase, PermissionsWindow};

        const ALL: PermissionStatus = PermissionStatus {
            accessibility: true,
            input_monitoring: true,
        };
        let restart_offered = matches!(screen, PermissionsScreen::RestartOffered);
        let (status, phase) = match screen {
            PermissionsScreen::Waiting {
                accessibility,
                input_monitoring,
            } => (
                PermissionStatus {
                    accessibility,
                    input_monitoring,
                },
                GuidePhase::Waiting,
            ),
            PermissionsScreen::Relaunching => (ALL, GuidePhase::Relaunching),
            PermissionsScreen::ReopenManually => (ALL, GuidePhase::ReopenManually),
            PermissionsScreen::RestartOffered => (
                PermissionStatus {
                    accessibility: true,
                    input_monitoring: false,
                },
                GuidePhase::Waiting,
            ),
        };
        let window = PermissionsWindow::new();
        window.show_state(status, phase);
        window.set_restart_offered(restart_offered);
        window.upcast()
    }
}

use roamkey_ipc::{FrontendEvent, FrontendRequest, Position};

use adw::Application;
use gtk::{IconTheme, gdk::Display, glib::clone, prelude::*};
use gtk::{gio, glib, prelude::ApplicationExt};

use self::client_object::ClientObject;
use self::key_object::KeyObject;

use thiserror::Error;

#[derive(Error, Debug)]
pub enum GtkError {
    #[error("gtk frontend exited with non zero exit code: {0}")]
    NonZeroExitCode(i32),
}

/// Arm a process-level force-exit backstop and request a normal app
/// quit. macOS-only because shutdown wedges (GTK main loop pumping
/// pending events while the daemon is also being torn down, a
/// CGEventTap that hasn't been removed yet, an outgoing IPC write
/// blocked on a closing socket) only show up on macOS in practice.
///
/// The backstop thread sleeps outside the GTK main loop so it fires
/// even if the loop itself is the thing that's wedged. If normal
/// cleanup completes first (the usual case) the process exits via
/// `main` returning and the sleeping backstop thread is killed by
/// the OS along with everything else — the timer never fires.
///
/// Calling this twice in quick succession is a no-op on the second
/// call so we don't spawn multiple backstops.
#[cfg(target_os = "macos")]
pub(crate) fn request_quit_with_backstop(app: &adw::Application) {
    use std::sync::OnceLock;
    use std::sync::atomic::{AtomicBool, Ordering};
    static ARMED: OnceLock<AtomicBool> = OnceLock::new();
    let armed = ARMED.get_or_init(|| AtomicBool::new(false));
    if armed.swap(true, Ordering::SeqCst) {
        app.quit();
        return;
    }

    std::thread::Builder::new()
        .name("roamkey-quit-backstop".into())
        .spawn(|| {
            std::thread::sleep(std::time::Duration::from_secs(5));
            log::warn!("quit cleanup did not complete in 5s — force-exiting");
            std::process::exit(0);
        })
        .ok();
    app.quit();
}

/// How the GUI starts, beyond the build facts in [`BuildInfo`].
#[derive(Clone, Debug, Default)]
pub struct RunOptions {
    /// Start without showing the main window, leaving only the menu-bar /
    /// tray icon (e.g. when launched at login with `--hidden`). The
    /// `ROAMKEY_HIDDEN` environment variable has the same effect. Ignored
    /// on Windows when the tray icon cannot be created, and on macOS the
    /// permissions guide still appears if a system permission is missing.
    pub hidden: bool,
    /// The stored `ui_language` setting as it is; `None` means following
    /// the system language.
    pub ui_language: Option<String>,
}

/// Run the GUI with default options (main window shown).
pub fn run(info: BuildInfo) -> Result<(), GtkError> {
    run_with_options(info, RunOptions::default())
}

/// Run the GUI with explicit [`RunOptions`].
pub fn run_with_options(info: BuildInfo, options: RunOptions) -> Result<(), GtkError> {
    log::debug!("running gtk frontend ({options:?})");
    LOCAL_COMMIT
        .set(info.local_commit)
        .expect("local_commit set once");
    BUILD_INFO.set(info).ok().expect("BUILD_INFO set once");

    // Refuse to open a second preferences window. Held until `run`
    // returns — i.e. for the whole GUI lifetime, including the joined
    // GTK thread on Windows.
    let _instance_guard = match single_instance::acquire() {
        Ok(guard) => Some(guard),
        Err(single_instance::AcquireError::AlreadyRunning) => {
            log::info!("a roamkey preferences window is already open — exiting");
            return Ok(());
        }
        // A lock we couldn't even create shouldn't strand the user
        // without a GUI — log it and run anyway.
        Err(e) => {
            log::warn!("GUI single-instance lock unavailable ({e}); continuing without it");
            None
        }
    };

    #[cfg(windows)]
    let ret = std::thread::Builder::new()
        .stack_size(8 * 1024 * 1024) // https://gitlab.gnome.org/GNOME/gtk/-/commit/52dbb3f372b2c3ea339e879689c1de535ba2c2c3 -> caused crash on windows
        .name("gtk".into())
        .spawn(move || gtk_main(options))
        .unwrap()
        .join()
        .unwrap();
    #[cfg(not(windows))]
    let ret = gtk_main(options);

    match ret {
        glib::ExitCode::SUCCESS => Ok(()),
        e => Err(GtkError::NonZeroExitCode(e.value())),
    }
}

fn gtk_main(options: RunOptions) -> glib::ExitCode {
    let hidden = options.hidden || env::var_os("ROAMKEY_HIDDEN").is_some();

    #[cfg(windows)]
    if let Err(error) = windows_dpi::prepare_display() {
        log::error!("Windows 界面初始化失败，{error}");
        return glib::ExitCode::FAILURE;
    }

    #[cfg(target_os = "macos")]
    {
        configure_macos_bundle_environment();
        install_macos_gtk_log_filter();
    }

    gio::resources_register_include!("roamkey.gresource").expect("Failed to register resources.");

    let app = Application::builder()
        .application_id("com.roamkey.RoamKey")
        .build();

    // Cross-thread bridge for "raise the existing window" pings from
    // sibling `roamkey` launches. The listener thread (installed by
    // `single_instance::acquire()` in `run()`) is not on the GTK
    // main thread and can't touch widgets, so it just nudges this
    // channel; the async task below runs in the main loop and
    // actually presents the window.
    let (present_tx, present_rx) = async_channel::bounded::<()>(8);
    single_instance::set_present_callback(move || {
        // try_send is fine — coalescing pings to "at least one" is
        // exactly the right semantics for "raise the window".
        let _ = present_tx.try_send(());
    });
    let app_for_present = app.clone();
    glib::spawn_future_local(async move {
        while present_rx.recv().await.is_ok() {
            log::info!("sibling launch detected — raising main window");
            if let Some(window) = main_window_of(&app_for_present) {
                window.present();
            } else {
                // No window yet — `activate` will build one. Trigger
                // it so a sibling launch during startup also wakes
                // the UI up rather than racing past window
                // creation.
                app_for_present.activate();
            }
        }
    });

    app.connect_startup(move |app| {
        load_icons();
        configure_text_rendering();
        // Register the bundled chord-chip faces with fontconfig before
        // any window — and so any text layout — is built, so Pango's
        // font map resolves the "omarchy"/"Adwaita Sans" families on its
        // first use.
        glyph_font::install();
        // Needs GTK and the fonts; everything with text comes after it.
        i18n::init(ui_language_choice(options.ui_language.as_deref()));
        setup_actions(app);
        setup_menu(app);
    });
    // A second `activate` — GApplication's D-Bus uniqueness handing
    // off a relaunch on Linux, or any future re-activation — must
    // raise the existing window rather than build a second one: each
    // `build_ui` opens its own IPC connection and preferences window.
    app.connect_activate(move |app| {
        if let Some(window) = main_window_of(app) {
            window.present();
            return;
        }
        build_ui(app, hidden);
    });

    let args: Vec<&'static str> = vec![];
    app.run_with_args(&args)
}

#[cfg(target_os = "macos")]
fn install_macos_gtk_log_filter() {
    glib::log_set_writer_func(|level, fields| {
        if level == glib::LogLevel::Warning && is_gtk_theme_parser_warning(fields) {
            return glib::LogWriterOutput::Handled;
        }

        glib::log_writer_default(level, fields)
    });
}

#[cfg(target_os = "macos")]
fn is_gtk_theme_parser_warning(fields: &[glib::LogField<'_>]) -> bool {
    let mut domain = None;
    let mut message = None;

    for field in fields {
        match field.key() {
            "GLIB_DOMAIN" => domain = field.value_str(),
            "MESSAGE" => message = field.value_str(),
            _ => {}
        }
    }

    domain == Some("Gtk")
        && message.is_some_and(|message| message.starts_with("Theme parser warning: gtk.css:"))
}

#[cfg(target_os = "macos")]
fn configure_macos_bundle_environment() {
    let Ok(exe) = env::current_exe() else {
        return;
    };
    let Some(contents) = exe
        .parent()
        .and_then(|dir| dir.parent())
        .map(std::path::Path::to_owned)
    else {
        return;
    };

    let share = contents.join("Resources").join("share");
    if !share.exists() {
        return;
    }

    let schemas = share.join("glib-2.0").join("schemas");
    if schemas.exists() {
        env::set_var("GSETTINGS_SCHEMA_DIR", schemas);
    }

    env::set_var("XDG_DATA_DIRS", &share);
    env::set_var(
        "GTK_DATA_PREFIX",
        contents.join("Resources").to_string_lossy().as_ref(),
    );
}

fn load_icons() {
    let display = &Display::default().expect("Could not connect to a display.");
    let icon_theme = IconTheme::for_display(display);
    icon_theme.add_resource_path("/com/roamkey/RoamKey/icons");
}

/// Pin font rasterization to the egui/hyprcorrect-equivalent
/// rendering pipeline so the release-shortcut chip — and incidentally
/// the rest of the prefs UI — matches hyprcorrect's crispness.
///
/// GTK's defaults (`gtk-xft-hintstyle=slight` + subpixel positioning
/// with `rgba=rgb` on most LCDs) hint glyph outlines to whole-pixel
/// boundaries and use color-fringed subpixel rasterization. Egui
/// skips both: it rasterizes glyphs straight from the bezier
/// outlines, no hinting, grayscale AA. Match that here so the
/// chord-chip's Omarchy logo + modifier glyphs come out edge-clean
/// instead of fuzzy + tinted.
///
/// Scope is app-wide because GTK only exposes these as
/// `GtkSettings` properties — there's no per-widget knob. The
/// downside is mild: body text loses fontconfig's slight pixel-snap
/// optimization. On the 2x-scale Omarchy displays this app actually
/// runs on, snapping is mostly a no-op anyway since 1pt already
/// rasterizes to 2 physical pixels.
fn configure_text_rendering() {
    let Some(settings) = gtk::Settings::default() else {
        return;
    };
    settings.set_gtk_xft_hintstyle(Some("hintnone"));
    settings.set_gtk_xft_rgba(Some("none"));
    settings.set_gtk_xft_antialias(1);
    #[cfg(target_os = "macos")]
    if let Some(font) = settings
        .gtk_font_name()
        .and_then(|font| with_devanagari_font(&font))
    {
        settings.set_gtk_font_name(Some(&font));
    }
}

/// GTK's default font on macOS, with a font for Hindi added; `None` for any
/// other font. On its own, the system font makes Pango pick the private
/// `.AppleIndicFont` for Devanagari, whose glyphs it cannot load. All other
/// scripts look the same as before.
#[cfg(target_os = "macos")]
fn with_devanagari_font(font: &str) -> Option<String> {
    let mut font = gtk::pango::FontDescription::from_string(font);
    if font.family()? != ".AppleSystemUIFont" {
        return None;
    }
    font.set_family(".AppleSystemUIFont, Kohinoor Devanagari");
    Some(font.to_string())
}

// Add application actions
fn setup_actions(app: &adw::Application) {
    // Quit action
    // This is important on macOS, where users expect a File->Quit action with a Cmd+Q shortcut.
    let quit_action = gio::SimpleAction::new("quit", None);
    quit_action.connect_activate({
        let app = app.clone();
        move |_, _| {
            #[cfg(target_os = "macos")]
            request_quit_with_backstop(&app);
            #[cfg(target_os = "linux")]
            linux_tray::quit(&app);
            #[cfg(all(not(target_os = "macos"), not(target_os = "linux")))]
            app.quit();
        }
    });
    app.add_action(&quit_action);

    // Cmd+W → close the front window. GtkWindow's built-in `close`
    // action fires `close-request`, which on macOS we've hooked to
    // hide the window instead of destroying it (see `build_ui`). The
    // window's connect_hide handler then flips the activation policy
    // to Accessory — net effect is that Cmd+W collapses the GUI to a
    // menu-bar-only background helper, freeing focus for whatever the
    // user does next. Wired only on macOS so we don't override the
    // native Ctrl+W behavior on Linux/Windows.
    #[cfg(target_os = "macos")]
    app.set_accels_for_action("window.close", &["<Meta>w"]);

    // Super+W → hide the window on Linux. The Linux close-request
    // handler in `build_ui` intercepts the resulting close action and
    // hides the window rather than destroying it; the tray's hold
    // guard keeps the app alive in the background.
    #[cfg(target_os = "linux")]
    app.set_accels_for_action("window.close", &["<Super>w"]);
}

// Set up a global menu
//
// Currently this is used only on macOS
fn setup_menu(app: &adw::Application) {
    thread_local! {
        /// Kept for the lifetime of the process, like the menu.
        static LANGUAGE: Cell<Option<i18n::ChangedHandle>> = const { Cell::new(None) };
    }
    app.set_menubar(Some(&menubar()));
    LANGUAGE.set(Some(i18n::connect_changed(clone!(
        #[weak]
        app,
        move || app.set_menubar(Some(&menubar()))
    ))));
}

fn menubar() -> gio::Menu {
    let menu = gio::Menu::new();

    let file_menu = gio::Menu::new();
    file_menu.append(Some(&i18n::tr!("menu-close-window")), Some("window.close"));
    file_menu.append(Some(&i18n::tr!("menu-quit")), Some("app.quit"));
    menu.append_submenu(Some(&i18n::tr!("menu-file")), &file_menu);

    menu
}

/// A daemon-IPC pump message: a decoded event, or a signal that the
/// reader ended (daemon died / socket closed) so the dispatch loop can
/// try to reconnect to a supervisor-restarted daemon.
enum IpcMsg {
    // Boxed: `FrontendEvent` is large while `Disconnected` carries no
    // data, so an unboxed variant bloats every channel slot (and trips
    // `clippy::large_enum_variant`). These are infrequent UI events, so
    // the per-event allocation is negligible.
    Event(Box<FrontendEvent>),
    Disconnected,
}

/// Pump daemon → frontend events off the blocking IPC reader into the
/// async channel. On any read error or clean EOF it emits
/// `IpcMsg::Disconnected` so the dispatch loop can reconnect. Spawned
/// fresh on every (re)connection.
fn spawn_ipc_reader(
    mut reader: roamkey_ipc::FrontendEventReader,
    sender: async_channel::Sender<IpcMsg>,
) {
    gio::spawn_blocking(move || {
        while let Some(e) = reader.next_event() {
            match e {
                Ok(e) => {
                    if sender.send_blocking(IpcMsg::Event(Box::new(e))).is_err() {
                        return; // dispatch loop gone; stop pumping
                    }
                }
                Err(e) => {
                    log::warn!("daemon IPC read error: {e}");
                    break;
                }
            }
        }
        let _ = sender.send_blocking(IpcMsg::Disconnected);
    });
}

/// Reconnect to a daemon the supervisor is expected to have restarted.
/// Polls the IPC socket for a bounded window; on success it swaps the
/// window's request writer, restarts the reader pump, and returns
/// `true`. Returns `false` if the daemon never came back (an
/// intentional shutdown), so the caller exits the GUI as before.
async fn reconnect_ipc(window: &Window, sender: &async_channel::Sender<IpcMsg>) -> bool {
    const ATTEMPTS: u32 = 10; // ~10s, polled once per second
    log::warn!("daemon IPC dropped — trying to reconnect to a restarted daemon");
    for _ in 0..ATTEMPTS {
        glib::timeout_future_seconds(1).await;
        // A single endpoint attempt can still block briefly at the OS level,
        // so keep it off GTK's main thread. In particular, do not use
        // `roamkey_ipc::connect()` here: that helper retries forever and
        // would freeze the UI whenever an intentionally stopped daemon does
        // not come back.
        let connection = gio::spawn_blocking(roamkey_ipc::connect_once).await;
        if let Ok(Ok((reader, writer))) = connection {
            forget_ui_language_requests();
            window.rebind_frontend(writer);
            spawn_ipc_reader(reader, sender.clone());
            log::info!("reconnected to daemon");
            return true;
        }
    }
    false
}

/// Whether to show the main window when the GUI starts. A hidden start
/// still shows it when there is no tray / menu-bar icon to reach the app
/// from, otherwise the user would have no way to find it.
fn show_main_window_at_startup(hidden: bool, has_tray: bool) -> bool {
    !hidden || !has_tray
}

/// The main window of `app`, if it has been built. The settings window
/// belongs to the application too, so `app.windows()` cannot be used to
/// find "the" window.
fn main_window_of(app: &Application) -> Option<MainWindow> {
    app.windows()
        .into_iter()
        .find_map(|w| w.downcast::<MainWindow>().ok())
}

/// The longest prefix of `text` that fits in `max_units` UTF-16 code units,
/// never cutting a surrogate pair in half. Used for the Windows balloon text
/// (`szInfo` holds 255 units plus the terminator).
#[cfg_attr(not(windows), allow(dead_code))]
fn truncate_utf16_units(text: &str, max_units: usize) -> Vec<u16> {
    let mut units = Vec::with_capacity(max_units.min(text.len()));
    let mut buf = [0u16; 2];
    for ch in text.chars() {
        let encoded = ch.encode_utf16(&mut buf);
        if units.len() + encoded.len() > max_units {
            break;
        }
        units.extend_from_slice(encoded);
    }
    units
}

/// Whether the settings window also has to see `event`. The main window
/// owns the grouping events V01–V06, V08–V10 and V13; V07 (`RequireJoinConfirm`) and `Update`
/// are shown by both windows, V11 (`DesktopNotice`), V12 (`UiLanguage`) and `QuitForUpdate`
/// are handled before either, and everything else is settings-only.
fn needs_settings_window(event: &FrontendEvent) -> bool {
    !matches!(
        event,
        FrontendEvent::LocalIdentity(_)
            | FrontendEvent::Role { .. }
            | FrontendEvent::NearbyHosts { .. }
            | FrontendEvent::Devices(_)
            | FrontendEvent::DiscoveryStarted
            | FrontendEvent::DiscoveryFinished { .. }
            | FrontendEvent::Identify { .. }
            | FrontendEvent::TakeOver(_)
            | FrontendEvent::ArrangeRejected { .. }
            | FrontendEvent::DesktopNotice(_)
            | FrontendEvent::UiLanguage { .. }
            | FrontendEvent::WallpaperPicture { .. }
            | FrontendEvent::QuitForUpdate
    )
}

thread_local! {
    /// `SetUiLanguage` requests (Q16) the daemon has not answered yet.
    static UI_LANGUAGE_PENDING: Cell<u32> = const { Cell::new(0) };
}

/// Choice for a stored `ui_language`; an unknown one counts as following the
/// system.
fn ui_language_choice(stored: Option<&str>) -> i18n::Choice {
    let choice = i18n::Choice::from_config(stored);
    if let (Some(stored), i18n::Choice::System) = (stored, choice) {
        log::warn!("unknown ui_language {stored:?}; following the system");
    }
    choice
}

/// The user picked a language: switch to it and have the daemon save it.
/// The only place that may send `SetUiLanguage`, since answers are counted.
pub(crate) fn request_ui_language(window: &Window, choice: i18n::Choice) {
    i18n::switch(choice);
    UI_LANGUAGE_PENDING.set(UI_LANGUAGE_PENDING.get() + 1);
    window.request(FrontendRequest::SetUiLanguage(
        choice.to_config().map(str::to_owned),
    ));
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum StoredLanguage {
    /// Nothing to do.
    Keep,
    /// The configuration file was edited.
    Adopt,
    /// The daemon could not save the user's choice and kept this one.
    SaveFailed,
}

/// What a V12 with `stored` means while `pending` requests are unanswered,
/// and how many are left after it. Only an `answer` settles a request; a Sync
/// can come before it and still have the old value.
fn judge_stored_language(
    pending: u32,
    answer: bool,
    current: i18n::Choice,
    stored: i18n::Choice,
) -> (u32, StoredLanguage) {
    let left = pending.saturating_sub(u32::from(answer));
    let verdict = if stored == current || left > 0 {
        // With requests left, the last answer decides.
        StoredLanguage::Keep
    } else if pending > 0 {
        StoredLanguage::SaveFailed
    } else {
        StoredLanguage::Adopt
    };
    (left, verdict)
}

/// Requests over a lost connection are not answered any more. The Sync of the
/// new one tells which language is stored.
fn forget_ui_language_requests() {
    UI_LANGUAGE_PENDING.set(0);
}

/// V12: the daemon reports the stored language.
fn ui_language_stored(window: &Window, stored: Option<&str>, answer: bool) {
    let stored = ui_language_choice(stored);
    let pending = UI_LANGUAGE_PENDING.get();
    let (left, verdict) = judge_stored_language(pending, answer, roamkey_i18n::choice(), stored);
    UI_LANGUAGE_PENDING.set(left);
    match verdict {
        StoredLanguage::Keep => {}
        StoredLanguage::Adopt => {
            i18n::switch(stored);
        }
        StoredLanguage::SaveFailed => {
            i18n::switch(stored);
            window.show_toast(&i18n::tr!("language-save-failed"));
        }
    }
    // The choice can change while the language in use stays the same, which
    // `i18n::switch` does not report.
    window.sync_language_row();
}

/// The direction as shown in `toast-device-entered`.
fn position_text(pos: Position) -> String {
    i18n::tr!(match pos {
        Position::Left => "toast-position-left",
        Position::Right => "toast-position-right",
        Position::Top => "toast-position-top",
        Position::Bottom => "toast-position-bottom",
    })
}

/// V11 on Linux: hand `text` to the desktop. It can contain file and computer
/// names, so it is not logged.
#[cfg(not(any(target_os = "macos", windows)))]
fn show_desktop_notice(text: &str) {
    let Some(app) = gio::Application::default().filter(|app| app.is_registered()) else {
        log::info!("desktop notice not shown: application not registered");
        return;
    };
    let notification = gio::Notification::new("RoamKey");
    notification.set_body(Some(text));
    app.send_notification(None, &notification);
}

/// Deliver one daemon event: the main window takes V01–V07, V09, V10 and V13,
/// V08 goes to the identify overlay (it needs no window), V11 to the Windows
/// tray balloon or the Linux desktop (ignored on macOS), V12 to the language of this process,
/// `QuitForUpdate` ends it, and the settings window gets V07, `Update` and everything else.
fn dispatch_event(main_window: &MainWindow, window: &Window, notify: FrontendEvent) {
    if let FrontendEvent::Identify { name, secs } = &notify {
        identify_overlay::show(name, u32::from(*secs));
        return;
    }
    if let FrontendEvent::DesktopNotice(text) = &notify {
        // V11: not on macOS, which shows its own notifications from the
        // daemon.
        #[cfg(windows)]
        windows_tray::show_notice(text);
        #[cfg(target_os = "macos")]
        let _ = text;
        #[cfg(not(any(target_os = "macos", windows)))]
        show_desktop_notice(text);
        return;
    }
    if let FrontendEvent::UiLanguage { language, answer } = &notify {
        ui_language_stored(window, language.as_deref(), *answer);
        return;
    }
    if matches!(notify, FrontendEvent::QuitForUpdate) {
        quit_for_update(main_window);
        return;
    }
    main_window.handle_event(&notify);
    if !needs_settings_window(&notify) {
        return;
    }
    match notify {
        FrontendEvent::Created(handle, client, state) => window.new_client(handle, client, state),
        FrontendEvent::Deleted(client) => window.delete_client(client),
        FrontendEvent::State(handle, config, state) => {
            window.update_client_config(handle, config);
            window.update_client_state(handle, state);
        }
        FrontendEvent::NoSuchClient(_) => {}
        FrontendEvent::Error(e) => window.show_toast(e.as_str()),
        FrontendEvent::Enumerate(clients) => window.update_client_list(clients),
        FrontendEvent::PortChanged(port, msg) => window.update_port(port, msg),
        FrontendEvent::CaptureStatus(s) => window.set_capture(s.into()),
        FrontendEvent::EmulationStatus(s) => window.set_emulation(s.into()),
        FrontendEvent::AuthorizedUpdated(keys) => window.set_authorized_keys(keys),
        FrontendEvent::PublicKeyFingerprint(fp) => window.set_pk_fp(&fp),
        FrontendEvent::ConnectionAttempt { fingerprint } => {
            window.request_authorization(&fingerprint);
        }
        FrontendEvent::DeviceConnected {
            fingerprint: _,
            addr,
        } => {
            window.show_toast(&i18n::tr!(
                "toast-device-connected",
                addr = addr.to_string()
            ));
        }
        FrontendEvent::DeviceEntered {
            fingerprint: _,
            addr,
            pos,
        } => {
            window.show_toast(&i18n::tr!(
                "toast-device-entered",
                addr = addr.to_string(),
                pos = position_text(pos)
            ));
        }
        FrontendEvent::IncomingDisconnected(addr) => {
            window.show_toast(&i18n::tr!(
                "toast-device-disconnected",
                addr = addr.to_string()
            ));
        }
        FrontendEvent::RemoteHostState {
            fingerprint,
            addr,
            state,
        } => window.set_remote_host_state(&fingerprint, addr, state),
        FrontendEvent::ReleaseThreshold(threshold) => {
            window.set_release_threshold(threshold);
        }
        FrontendEvent::ReleaseBind(chord) => {
            window.set_release_bind(chord);
        }
        FrontendEvent::MdnsDiscovery(enabled) => {
            window.set_mdns_discovery(enabled);
        }
        FrontendEvent::SuppressedAppsUpdated(apps) => {
            window.set_suppressed_apps(apps);
        }
        FrontendEvent::RunningApps(apps) => {
            window.set_running_apps(apps);
        }
        FrontendEvent::LaunchAtLogin(enabled) => {
            window.set_launch_at_login(enabled);
        }
        FrontendEvent::LocalFileTransfer(supported) => {
            window.set_local_file_transfer(supported);
        }
        FrontendEvent::IncomingPeerFileTransfer {
            fingerprint,
            supported,
        } => {
            window.set_incoming_peer_file_transfer(&fingerprint, supported);
        }
        FrontendEvent::FileTransferNotice(notice) => {
            window.show_file_transfer_notice(notice);
        }
        FrontendEvent::RequireJoinConfirm(on) => window.set_require_join_confirm(on),
        FrontendEvent::Update(view) => window.set_update(*view),
        // Host/member grouping events belong to the main window
        // and were filtered out above.
        FrontendEvent::LocalIdentity(_)
        | FrontendEvent::Role { .. }
        | FrontendEvent::NearbyHosts { .. }
        | FrontendEvent::Devices(_)
        | FrontendEvent::DiscoveryStarted
        | FrontendEvent::DiscoveryFinished { .. }
        | FrontendEvent::Identify { .. }
        | FrontendEvent::TakeOver(_)
        | FrontendEvent::ArrangeRejected { .. }
        | FrontendEvent::DesktopNotice(_)
        | FrontendEvent::UiLanguage { .. }
        | FrontendEvent::WallpaperPicture { .. }
        | FrontendEvent::QuitForUpdate => {}
    }
}

/// RoamKey is about to be replaced: leave the way "Quit" does. Not through
/// the action, which on Linux also stops the service.
fn quit_for_update(main_window: &MainWindow) {
    let app = main_window.application().and_downcast::<Application>();
    let Some(app) = app else {
        log::warn!("asked to quit for an update, but there is no application");
        return;
    };
    log::info!("quitting: RoamKey is being updated");
    #[cfg(target_os = "macos")]
    request_quit_with_backstop(&app);
    #[cfg(not(target_os = "macos"))]
    app.quit();
}

/// Notices and dialogs of `settings` may fall back to `main_window`, and
/// every request of `main_window` goes out over `settings`' daemon
/// connection.
fn forward_requests(settings: &Window, main_window: &MainWindow) {
    settings.set_main_window(main_window);
    main_window.connect_request(clone!(
        #[weak]
        settings,
        move |_, request| settings.request(request)
    ));
}

fn build_ui(app: &Application, hidden: bool) {
    log::debug!("connecting to roamkey-socket");
    let (reader, writer) = match roamkey_ipc::connect() {
        Ok(conn) => conn,
        Err(e) => {
            log::error!("{e}");
            process::exit(1);
        }
    };
    log::debug!("connected to roamkey-socket");

    // The reader pump feeds daemon events into this channel; the
    // dispatch loop below holds the other end plus a `sender` clone, so
    // the channel survives across daemon restarts. The pump emits
    // `IpcMsg::Disconnected` when the daemon goes away, which drives the
    // reconnect path (the daemon supervisor in the main binary restarts
    // a crashed daemon).
    let (sender, receiver) = async_channel::bounded::<IpcMsg>(10);
    spawn_ipc_reader(reader, sender.clone());

    // The settings window keeps the daemon connection and sends every
    // request, including those from the main window. It is only ever
    // hidden, never destroyed, so its state survives.
    let settings = Window::new(app, writer);
    settings.connect_close_request(|window| {
        window.set_visible(false);
        glib::Propagation::Stop
    });
    let window = MainWindow::new(app);
    forward_requests(&settings, &window);
    window.connect_open_settings(clone!(
        #[weak]
        settings,
        move |_| settings.present()
    ));
    window.connect_open_device_settings(clone!(
        #[weak]
        settings,
        move |_, handle| {
            settings.present();
            if !settings.expand_client(handle) {
                log::debug!("details requested for unknown connection {handle}");
            }
        }
    ));
    // macOS: read the permissions before `fire_initial_prompts` touches
    // them; this decides whether the guide is shown and whether a later
    // full grant needs a restart.
    #[cfg(target_os = "macos")]
    let permissions_at_launch = macos_privacy::PermissionStatus::current();
    #[cfg(target_os = "linux")]
    let has_tray = {
        // Hide-on-close: the X button, GTK's `window.close` action
        // (bound to Super+W above), and any WM-level close request
        // (Hyprland's Super+W if mapped, an `hyprctl dispatch
        // killactive`, etc.) all funnel through `close-request`.
        // Returning `Stop` keeps the GtkWindow alive so the tray's
        // "Open RoamKey" can re-present it without rebuilding state.
        window.connect_close_request(|window| {
            window.set_visible(false);
            glib::Propagation::Stop
        });
        // Stash the hold guard for the lifetime of the process so the
        // GtkApplication does not exit when the last visible window
        // closes — the tray needs to outlive the GUI.
        thread_local! {
            static TRAY_HOLD: std::cell::OnceCell<gio::ApplicationHoldGuard> =
                const { std::cell::OnceCell::new() };
        }
        let hold = linux_tray::setup(app, window.upcast_ref());
        TRAY_HOLD.with(|cell| {
            let _ = cell.set(hold);
        });
        // The StatusNotifier item is always registered; whether a tray
        // host actually displays it cannot be detected here.
        true
    };
    #[cfg(windows)]
    let has_tray = {
        // Same hide-on-close deal as Linux, but wired up only once the
        // notification-area icon actually exists: hiding the window
        // with no tray to re-present it from would leave a running
        // process the user has no way back to. `windows_tray::setup`
        // returns `None` in that case and the X button keeps its
        // default close-and-quit behaviour.
        thread_local! {
            static TRAY_HOLD: std::cell::OnceCell<gio::ApplicationHoldGuard> =
                const { std::cell::OnceCell::new() };
        }
        if let Some(hold) = windows_tray::setup(app, window.upcast_ref()) {
            window.connect_close_request(|window| {
                window.set_visible(false);
                glib::Propagation::Stop
            });
            TRAY_HOLD.with(|cell| {
                let _ = cell.set(hold);
            });
            true
        } else {
            false
        }
    };
    #[cfg(target_os = "macos")]
    let has_tray = {
        window.connect_close_request(|window| {
            window.set_visible(false);
            glib::Propagation::Stop
        });
        // Toggle the Dock icon based on the window's visibility:
        // Regular while the window is open (Dock icon shown so the
        // user has a familiar way back to the app), Accessory while
        // the window is hidden and only the menu-bar item is around
        // (matches the LSUIElement-style background-helper feel).
        window.connect_show(|_| {
            macos_status_item::set_activation_policy(macos_status_item::ACTIVATION_POLICY_REGULAR);
        });
        window.connect_hide(|_| {
            macos_status_item::set_activation_policy(
                macos_status_item::ACTIVATION_POLICY_ACCESSORY,
            );
        });
        macos_status_item::setup(app, window.upcast_ref());
        // First-launch TCC prompts. No-op when already granted.
        macos_privacy::fire_initial_prompts();
        // Watch the Accessibility grant continuously for the lifetime
        // of the process. On a grant, swap the warning row into its
        // "relaunch required" state (its capture/emulation backends were
        // created without permission and need a restart) and bring up
        // the permissions guide, which registers Input Monitoring and
        // restarts RoamKey once everything is granted. On a REVOKE, quit
        // immediately — an active CGEventTap at HeadInsertEventTap can
        // wedge system input if the process lingers after losing AX,
        // and forcing the process to exit is the only bulletproof way
        // to guarantee the kernel tears the tap down. The next launch
        // then shows the guide with Accessibility marked as missing.
        let window_weak = window.downgrade();
        let settings_weak = settings.downgrade();
        let app_weak = app.downgrade();
        let show_main = show_main_window_at_startup(hidden, true);
        macos_privacy::watch_accessibility_state(move |change| match change {
            macos_privacy::AccessibilityChange::Granted => {
                if let (Some(window), Some(settings), Some(app)) = (
                    window_weak.upgrade(),
                    settings_weak.upgrade(),
                    app_weak.upgrade(),
                ) {
                    settings.refresh_capture_emulation_status();
                    show_permissions_guide(&app, &window, permissions_at_launch, show_main);
                }
            }
            macos_privacy::AccessibilityChange::Revoked => {
                log::warn!("Accessibility revoked — quitting to avoid wedging system input");
                if let Some(app) = app_weak.upgrade() {
                    request_quit_with_backstop(&app);
                }
            }
        });
        true
    };

    glib::spawn_future_local(clone!(
        #[weak]
        window,
        #[weak]
        settings,
        async move {
            // Hold `sender` so the channel stays open across daemon
            // restarts (the reader pump's clone is dropped when it ends;
            // `IpcMsg::Disconnected` is what drives the reconnect).
            let pump_sender = sender;
            loop {
                let notify = match receiver.recv().await {
                    Ok(IpcMsg::Event(notify)) => *notify,
                    Ok(IpcMsg::Disconnected) => {
                        if reconnect_ipc(&settings, &pump_sender).await {
                            // The new daemon sends the ones it has.
                            window.forget_pictures();
                            continue;
                        }
                        log::error!("daemon did not return after restart window — exiting GUI");
                        process::exit(1);
                    }
                    // Channel fully closed (no senders left) — nothing
                    // can drive the UI anymore.
                    Err(_) => process::exit(1),
                };
                dispatch_event(&window, &settings, notify);
            }
        }
    ));

    // Present the main window on every launch so the user gets a visible
    // confirmation that the app is running — including the post-grant
    // relaunch and normal Dock/Finder/`open` launches — unless started
    // hidden (`--hidden` / `ROAMKEY_HIDDEN=1`, e.g. at login) with a tray
    // or menu-bar icon to come back through.
    let show_main = show_main_window_at_startup(hidden, has_tray);
    if !show_main {
        log::info!("starting hidden — main window not shown");
    }

    // macOS: with Accessibility missing, the guide is what the user sees
    // first (even when starting hidden); the main window stays back until
    // the guide is closed. A restart after the grant finds Accessibility in
    // place and goes straight to the main window. A false Input Monitoring
    // preflight alone does not open the guide (see
    // `macos_privacy::should_show_guide_at_launch`).
    #[cfg(target_os = "macos")]
    {
        if macos_privacy::should_show_guide_at_launch(permissions_at_launch) {
            show_permissions_guide(app, &window, permissions_at_launch, show_main);
            return;
        }
        if !permissions_at_launch.all_granted() {
            log::info!(
                "Accessibility granted but Input Monitoring preflight reads not allowed \
                 ({permissions_at_launch:?}); not opening the permissions guide"
            );
        }
    }

    if show_main {
        window.present();
    }
}

/// Show the macOS permissions guide; if the user closes it before it
/// finishes, fall back to the main window (unless starting hidden).
#[cfg(target_os = "macos")]
fn show_permissions_guide(
    app: &Application,
    window: &MainWindow,
    at_launch: macos_privacy::PermissionStatus,
    show_main: bool,
) {
    let window = window.downgrade();
    permissions_window::show_guide(app, at_launch, move || {
        if show_main {
            if let Some(window) = window.upgrade() {
                window.present();
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use roamkey_ipc::{FrontendEvent, JoinPrompt, Role, TakeOverStatus};

    use super::i18n::{Choice, Language};
    use super::{
        StoredLanguage, UI_LANGUAGE_PENDING, forget_ui_language_requests, judge_stored_language,
        needs_settings_window, show_main_window_at_startup, truncate_utf16_units,
    };

    #[test]
    fn grouping_events_stay_in_the_main_window() {
        assert!(!needs_settings_window(&FrontendEvent::DiscoveryStarted));
        assert!(!needs_settings_window(&FrontendEvent::DiscoveryFinished {
            new_devices: 2,
            awaiting_approval: 1,
        }));
        assert!(!needs_settings_window(&FrontendEvent::Devices(Vec::new())));
        assert!(!needs_settings_window(&FrontendEvent::Role {
            role: Role::default(),
            owner: None,
        }));
        assert!(!needs_settings_window(&FrontendEvent::NearbyHosts {
            hosts: Vec::new(),
            prompt: JoinPrompt::default(),
        }));
    }

    #[test]
    fn arrangement_events_stay_in_the_main_window() {
        assert!(!needs_settings_window(&FrontendEvent::Identify {
            name: "sample-device".into(),
            secs: 3,
        }));
        assert!(!needs_settings_window(&FrontendEvent::TakeOver(
            TakeOverStatus::Available
        )));
        assert!(!needs_settings_window(&FrontendEvent::ArrangeRejected {
            key: "sample-key".into(),
        }));
    }

    #[test]
    fn desktop_notice_is_handled_before_both_windows() {
        assert!(!needs_settings_window(&FrontendEvent::DesktopNotice(
            "sample".into()
        )));
    }

    #[test]
    fn stored_language_is_judged_by_the_unanswered_requests() {
        use StoredLanguage::{Adopt, Keep, SaveFailed};
        let ja = Choice::Fixed(Language::Ja);
        let ko = Choice::Fixed(Language::Ko);
        for pending in 0..4 {
            let left = pending.max(1) - 1;
            assert_eq!(judge_stored_language(pending, true, ja, ja), (left, Keep));
            assert_eq!(
                judge_stored_language(pending, false, ja, ja),
                (pending, Keep)
            );
        }
        // Edited in the file, including the key being removed.
        for stored in [ko, Choice::System] {
            assert_eq!(judge_stored_language(0, false, ja, stored), (0, Adopt));
        }
        // The last answer has another value: not saved.
        for stored in [ja, Choice::System] {
            assert_eq!(judge_stored_language(1, true, ko, stored), (0, SaveFailed));
        }
        // A late answer to the first of two quick choices.
        assert_eq!(judge_stored_language(2, true, ko, ja), (1, Keep));
    }

    #[test]
    fn a_sync_before_the_answer_changes_nothing() {
        use StoredLanguage::{Keep, SaveFailed};
        let (old, picked) = (Choice::System, Choice::Fixed(Language::Ko));
        // The Sync still has the old value, and the request stays open.
        let (pending, verdict) = judge_stored_language(1, false, picked, old);
        assert_eq!((pending, verdict), (1, Keep));
        // Then the answer: saved, or not.
        assert_eq!(
            judge_stored_language(pending, true, picked, picked),
            (0, Keep)
        );
        assert_eq!(
            judge_stored_language(pending, true, picked, old),
            (0, SaveFailed)
        );
    }

    #[test]
    fn a_reconnect_leaves_no_request_unanswered() {
        use StoredLanguage::{Adopt, SaveFailed};
        let (old, picked) = (Choice::System, Choice::Fixed(Language::Ko));
        UI_LANGUAGE_PENDING.set(2);
        forget_ui_language_requests();
        // The Sync of the new daemon counts again.
        let pending = UI_LANGUAGE_PENDING.get();
        assert_eq!(
            judge_stored_language(pending, false, picked, old),
            (0, Adopt)
        );
        // So does the answer to the next request.
        assert_eq!(
            judge_stored_language(pending + 1, true, picked, old),
            (0, SaveFailed)
        );
    }

    #[test]
    fn ui_language_is_handled_before_both_windows() {
        assert!(!needs_settings_window(&FrontendEvent::UiLanguage {
            language: None,
            answer: false,
        }));
    }

    #[test]
    fn wallpaper_pictures_go_to_the_main_window_only() {
        assert!(!needs_settings_window(&FrontendEvent::WallpaperPicture {
            fingerprint: "sample-fp".into(),
            picture: None,
        }));
    }

    #[test]
    fn truncation_keeps_short_text_whole() {
        let units = truncate_utf16_units("hello", 255);
        assert_eq!(units, "hello".encode_utf16().collect::<Vec<_>>());
        assert!(truncate_utf16_units("", 255).is_empty());
        assert!(truncate_utf16_units("abc", 0).is_empty());
    }

    #[test]
    fn truncation_stops_at_the_unit_limit() {
        let text = "a".repeat(300);
        assert_eq!(truncate_utf16_units(&text, 255).len(), 255);
        assert_eq!(truncate_utf16_units(&text, 255), vec![b'a' as u16; 255]);
    }

    #[test]
    fn truncation_never_splits_a_surrogate_pair() {
        // U+1F600 takes two UTF-16 units.
        let text = format!("{}\u{1F600}tail", "a".repeat(254));
        let units = truncate_utf16_units(&text, 255);
        // 254 + 2 > 255: the whole pair is dropped, not half of it.
        assert_eq!(units.len(), 254);
        assert!(String::from_utf16(&units).is_ok());
        // With room for the pair it is kept whole.
        let units = truncate_utf16_units(&text, 256);
        assert_eq!(units.len(), 256);
        assert!(String::from_utf16(&units).is_ok());
        // Multi-byte BMP characters count as one unit each.
        assert_eq!(truncate_utf16_units(&"多".repeat(300), 255).len(), 255);
    }

    #[test]
    fn require_join_confirm_reaches_both_windows() {
        assert!(needs_settings_window(&FrontendEvent::RequireJoinConfirm(
            true
        )));
    }

    #[test]
    fn updates_reach_both_windows_but_quitting_reaches_none() {
        use roamkey_ipc::update::{UpdateCheck, UpdateLead, UpdateSupport, UpdateView};
        let view = UpdateView {
            current: "0.20.0".into(),
            auto_check: true,
            support: UpdateSupport::Yes,
            check: UpdateCheck::Never,
            offer: None,
            lead: UpdateLead::Here,
            computers: Vec::new(),
            run: None,
        };
        assert!(needs_settings_window(&FrontendEvent::Update(Box::new(
            view
        ))));
        assert!(!needs_settings_window(&FrontendEvent::QuitForUpdate));
    }

    #[test]
    fn other_events_go_to_the_settings_window() {
        assert!(needs_settings_window(&FrontendEvent::PortChanged(
            4252, None
        )));
        assert!(needs_settings_window(&FrontendEvent::LaunchAtLogin(true)));
        assert!(needs_settings_window(&FrontendEvent::NoSuchClient(0)));
    }

    #[test]
    fn menubar_keeps_its_actions() {
        use gtk::{gio::prelude::*, glib::Variant};
        let menu = super::menubar();
        assert_eq!(menu.n_items(), 1);
        let file = menu.item_link(0, "submenu").unwrap();
        let actions: Vec<_> = (0..file.n_items())
            .map(|i| file.item_attribute_value(i, "action", None))
            .collect();
        let expected = ["window.close", "app.quit"].map(|a| Some(Variant::from(a)));
        assert_eq!(actions, expected);
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn hindi_font_is_added_to_the_system_font_only() {
        use super::with_devanagari_font;
        let added = with_devanagari_font(".AppleSystemUIFont 12");
        let added = added.as_deref();
        assert_eq!(added, Some(".AppleSystemUIFont, Kohinoor Devanagari 12"));
        assert_eq!(with_devanagari_font(added.unwrap()), None);
        assert_eq!(with_devanagari_font("Helvetica 13"), None);
    }

    #[test]
    fn main_window_shown_unless_hidden_with_a_tray() {
        assert!(show_main_window_at_startup(false, true));
        assert!(show_main_window_at_startup(false, false));
        assert!(!show_main_window_at_startup(true, true));
        // Windows without a tray icon: hiding would strand the user.
        assert!(show_main_window_at_startup(true, false));
    }
}
