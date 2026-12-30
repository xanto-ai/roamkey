// Build the Windows binary against the GUI subsystem so launching
// roamkey.exe does not open a console window alongside the app — one
// that has to stay open, because closing it kills the process. The
// command-line surface gets its console back at runtime instead; see
// `roamkey::windows_console`.
#![cfg_attr(windows, windows_subsystem = "windows")]

use input_capture::InputCaptureError;
use input_emulation::InputEmulationError;
use roamkey::{
    capture_test,
    config::{self, Command, Config, ConfigError},
    emulation_test,
    service::{Service, ServiceError},
    update::install,
};
use roamkey_cli::CliError;
#[cfg(feature = "gtk")]
use roamkey_gtk::GtkError;
use roamkey_ipc::{IpcError, IpcListenerCreationError};
use std::{future::Future, io, process};
use thiserror::Error;
use tokio::task::LocalSet;

#[derive(Debug, Error)]
enum RoamKeyError {
    #[error(transparent)]
    Service(#[from] ServiceError),
    #[error(transparent)]
    IpcError(#[from] IpcError),
    #[error(transparent)]
    Config(#[from] ConfigError),
    #[error(transparent)]
    Io(#[from] io::Error),
    #[error(transparent)]
    Capture(#[from] InputCaptureError),
    #[error(transparent)]
    Emulation(#[from] InputEmulationError),
    #[cfg(feature = "gtk")]
    #[error(transparent)]
    Gtk(#[from] GtkError),
    #[error(transparent)]
    Cli(#[from] CliError),
}

fn main() {
    // A build for trying out updates only runs with the home folder, ports and
    // backends of a test. If the system opened it without them, it would use
    // the user's settings and the real keyboard and mouse.
    #[cfg(feature = "update-test")]
    if std::env::var_os("ROAMKEY_UPDATE_TEST").is_none() {
        eprintln!("this build is only for scripts/test-update-macos.py");
        process::exit(3);
    }
    // Helper dispatch comes first on every platform: it must run before
    // attach_parent(), logging and argument parsing, which would disturb the
    // helper's standard input and output.
    #[cfg(any(target_os = "macos", windows))]
    if std::env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new("--roamkey-native-drop"))
    {
        process::exit(roamkey::native_drop());
    }
    // The program that replaces the installed copy while no RoamKey runs. It
    // has no terminal, so only its log tells what happened.
    if std::env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new(install::APPLY_ARGUMENT))
    {
        roamkey::file_log::init("roamkey-update.log");
        roamkey::panic_log::install("update");
        let Some(journal) = std::env::args_os().nth(2) else {
            log::error!("{} needs the path of a journal", install::APPLY_ARGUMENT);
            process::exit(2);
        };
        process::exit(install::apply(journal.as_ref()));
    }
    // Windows only, after the helper dispatch and before anything can log or print: a
    // GUI-subsystem process starts with no standard handles, so hand
    // the console back to invocations that have something to say.
    #[cfg(windows)]
    roamkey::windows_console::attach_parent();

    let is_daemon = std::env::args().skip(1).any(|a| a == "daemon");

    // init logging: stderr plus a rotating file, so the daemon and GUI
    // leave a trace even when launched with stderr discarded.
    roamkey::file_log::init(if is_daemon {
        "roamkey.log"
    } else {
        "roamkey-gui.log"
    });

    // Route panics to a durable logfile before anything else can run.
    // The daemon child's stderr is /dev/null under LaunchServices, so
    // without this a panic (which `panic = "abort"` turns into an
    // immediate process death) leaves no trace anywhere the user can
    // see — which is exactly why the screensaver-lockup crash went
    // undiagnosed. Tag each record by role so a shared log file stays
    // attributable.
    let role = if is_daemon { "daemon" } else { "gui" };
    roamkey::panic_log::install(role);

    // On a Linux `cargo install` (no AUR / Flatpak / distro package)
    // the binary alone wouldn't appear in launchers. This silently
    // writes the .desktop entry + icon into ~/.local/share on the
    // first launch, once. Best-effort — never blocks startup.
    #[cfg(all(unix, not(target_os = "macos")))]
    roamkey::desktop_install::ensure_first_launch();

    if let Err(e) = run() {
        log::error!("{e}");
        process::exit(1);
    }
}

fn run() -> Result<(), RoamKeyError> {
    #[allow(unused_mut)] // mutated only by the Windows firewall prompt
    let mut config = config::Config::new()?;
    match config.command() {
        Some(command) => match command {
            Command::TestEmulation(args) => run_async(emulation_test::run(config, args))?,
            Command::TestCapture(args) => run_async(capture_test::run(config, args))?,
            Command::Cli(cli_args) => run_async(roamkey_cli::run(cli_args))?,
            Command::Daemon => {
                // if daemon is specified we run the service
                match run_async(run_service(config)) {
                    Err(RoamKeyError::Service(ServiceError::IpcListen(
                        IpcListenerCreationError::AlreadyRunning,
                    ))) => log::info!("service already running!"),
                    r => r?,
                }
            }
            Command::Firewall(args) => {
                let code = roamkey::firewall::run(config.port(), args.remove, args.dry_run);
                process::exit(code);
            }
            #[cfg(target_os = "macos")]
            Command::AxProbe => {
                // Fresh-process probe of TCC Accessibility state. Spawned
                // by the daemon's TCC.db watcher (see roamkey::tcc_watch
                // on macOS) to bypass cached-trust state in already-running
                // processes — particularly important for the "remove from
                // list" case where AXIsProcessTrusted in the parent keeps
                // reporting cached-true. Exit 0 = granted, 1 = revoked.
                let granted = roamkey::macos_tcc_probe::is_accessibility_granted();
                process::exit(if granted { 0 } else { 1 });
            }
        },
        None => {
            //  otherwise start the service as a child process and
            //  run a frontend
            #[cfg(feature = "gtk")]
            let options = roamkey_gtk::RunOptions {
                hidden: config.hidden(),
                ui_language: config.ui_language(),
            };
            #[cfg(all(feature = "gtk", unix))]
            {
                run_gui_with_daemon_supervision(options)?;
            }
            #[cfg(all(feature = "gtk", not(unix)))]
            {
                // Non-unix has no signal-based bounded teardown and no
                // daemon supervisor (the screensaver-panic crash this
                // guards against is macOS-specific). Keep the original
                // spawn → run → kill lifecycle.
                #[cfg(windows)]
                ensure_firewall_rule(&mut config);
                let mut service = start_service()?;
                let res = roamkey_gtk::run_with_options(gui_build_info(), options);
                let _ = service.kill();
                let _ = service.wait();
                res?;
            }
            #[cfg(not(feature = "gtk"))]
            {
                // run daemon if gtk is diabled
                match run_async(run_service(config)) {
                    Err(RoamKeyError::Service(ServiceError::IpcListen(
                        IpcListenerCreationError::AlreadyRunning,
                    ))) => log::info!("service already running!"),
                    r => r?,
                }
            }
        }
    }

    Ok(())
}

fn run_async<F, E>(f: F) -> Result<(), RoamKeyError>
where
    F: Future<Output = Result<(), E>>,
    RoamKeyError: From<E>,
{
    // create single threaded tokio runtime
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_io()
        .enable_time()
        .build()?;

    // run async event loop
    Ok(runtime.block_on(LocalSet::new().run_until(f))?)
}

#[cfg(feature = "gtk")]
fn start_service() -> Result<process::Child, io::Error> {
    let mut command = process::Command::new(std::env::current_exe()?);
    command.args(std::env::args().skip(1)).arg("daemon");
    // An update has to wait for this process as well.
    command.env(install::GUI_PID_VARIABLE, process::id().to_string());
    // macOS keeps the last freed blocks of a process for reuse, no matter how
    // large. After a few long clipboard texts these are more than 1 GB. It can
    // only be turned off from outside.
    #[cfg(target_os = "macos")]
    command.env("MallocLargeCache", "0");
    command.spawn()
}

/// Build-time facts handed to the GTK frontend's About section.
#[cfg(feature = "gtk")]
fn gui_build_info() -> roamkey_gtk::BuildInfo {
    roamkey_gtk::BuildInfo {
        local_commit: config::local_commit(),
        version: config::build::PKG_VERSION,
        build_time: config::build::BUILD_TIME,
        rust_version: config::build::RUST_VERSION,
        source_url: "https://github.com/xanto-ai/roamkey",
    }
}

/// Run the GTK frontend with a supervised daemon child.
///
/// The daemon does the actual capture/emulation/networking; the GUI is
/// a menu-bar control panel in the parent process. If the daemon dies
/// *abnormally* (e.g. a panic on a screensaver / sleep edge) while the
/// GUI is up, a watcher thread respawns it so input sharing self-heals
/// instead of going dead until the user relaunches the app — the GUI
/// reconnects to the fresh daemon (see `roamkey_gtk::build_ui`). A
/// clean `exit(0)` (an intentional shutdown such as an Accessibility
/// revoke) is left alone.
///
/// The supervisor polls `try_wait` rather than blocking on `wait` so
/// the quit path can take the lock to terminate the current child.
#[cfg(all(unix, feature = "gtk"))]
fn run_gui_with_daemon_supervision(options: roamkey_gtk::RunOptions) -> Result<(), RoamKeyError> {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Mutex};
    use std::time::{Duration, Instant};

    // The new daemon would end right away and leave everything to that one.
    #[cfg(target_os = "macos")]
    roamkey::macos_session::end_abandoned_daemon();

    let shutting_down = Arc::new(AtomicBool::new(false));
    let child = Arc::new(Mutex::new(start_service()?));

    let supervisor = {
        let shutting_down = shutting_down.clone();
        let child = child.clone();
        std::thread::Builder::new()
            .name("roamkey-daemon-supervisor".into())
            .spawn(move || {
                const POLL: Duration = Duration::from_millis(200);
                const MIN_BACKOFF: Duration = Duration::from_millis(500);
                const MAX_BACKOFF: Duration = Duration::from_secs(30);
                let mut backoff = MIN_BACKOFF;
                let mut spawned_at = Instant::now();
                loop {
                    let exited = {
                        let mut guard = child.lock().unwrap_or_else(|e| e.into_inner());
                        guard.try_wait()
                    };
                    if shutting_down.load(Ordering::SeqCst) {
                        break;
                    }
                    match exited {
                        Ok(None) => std::thread::sleep(POLL),
                        Ok(Some(status)) if status.success() => {
                            log::info!(
                                "daemon child exited cleanly; not restarting (intentional shutdown)"
                            );
                            break;
                        }
                        Ok(Some(status)) => {
                            // Reset the backoff if the daemon had been
                            // healthy for a while; otherwise grow it so a
                            // daemon that crashes on every launch can't
                            // hot-loop.
                            if spawned_at.elapsed() >= Duration::from_secs(10) {
                                backoff = MIN_BACKOFF;
                            }
                            log::warn!(
                                "daemon child exited abnormally ({status}); restarting in {backoff:?}"
                            );
                            std::thread::sleep(backoff);
                            if shutting_down.load(Ordering::SeqCst) {
                                break;
                            }
                            match start_service() {
                                Ok(c) => {
                                    *child.lock().unwrap_or_else(|e| e.into_inner()) = c;
                                    spawned_at = Instant::now();
                                    backoff = (backoff * 2).min(MAX_BACKOFF);
                                }
                                Err(e) => {
                                    log::error!("failed to restart daemon child: {e}");
                                    backoff = (backoff * 2).min(MAX_BACKOFF);
                                }
                            }
                        }
                        Err(e) => {
                            log::error!("daemon supervisor: try_wait failed: {e}");
                            std::thread::sleep(POLL);
                        }
                    }
                }
            })
            .ok()
    };

    let res = roamkey_gtk::run_with_options(gui_build_info(), options);

    // GUI exited (user quit). Stop the supervisor and tear down the
    // current daemon child with the same bounded SIGINT → SIGKILL
    // cleanup as before. The lock is released before joining the
    // supervisor so it can observe `shutting_down` and exit.
    shutting_down.store(true, Ordering::SeqCst);
    {
        let mut guard = child.lock().unwrap_or_else(|e| e.into_inner());
        // Before an update the daemon ends first; its number may be in use for
        // another process by now.
        if matches!(guard.try_wait(), Ok(None)) {
            let pid = guard.id() as libc::pid_t;
            unsafe {
                libc::kill(pid, libc::SIGINT);
            }
        }
        let deadline = Instant::now() + Duration::from_secs(3);
        loop {
            match guard.try_wait() {
                Ok(Some(_)) => break,
                Ok(None) if Instant::now() >= deadline => {
                    log::warn!("daemon child did not exit on SIGINT in 3s — sending SIGKILL");
                    let _ = guard.kill();
                    let _ = guard.wait();
                    break;
                }
                Ok(None) => std::thread::sleep(Duration::from_millis(50)),
                Err(e) => {
                    log::error!("waiting for daemon child: {e}");
                    break;
                }
            }
        }
    }
    if let Some(h) = supervisor {
        let _ = h.join();
    }

    res?;
    Ok(())
}

/// Windows GUI start, before the daemon: if RoamKey's firewall rule does
/// not allow this program yet and the user was never asked, ask once for
/// elevation to run `roamkey firewall`. The question is recorded whatever
/// the outcome (allowed, declined, failed) so it never repeats; the user
/// can still run `roamkey firewall` later. Never fails startup.
#[cfg(all(windows, feature = "gtk"))]
fn ensure_firewall_rule(config: &mut Config) {
    use roamkey::firewall::windows;

    if config.firewall_prompted() {
        return;
    }
    // Recording the answer rewrites the whole config file; if the file
    // exists but could not be parsed, that would wipe the user's content.
    if config.config_file_unreadable() {
        log::warn!(
            "firewall check skipped: {:?} exists but could not be parsed; \
             it will be asked again after the file is fixed",
            config.config_path()
        );
        return;
    }
    let exe = match std::env::current_exe() {
        Ok(exe) => exe,
        Err(e) => {
            log::warn!("firewall check skipped: cannot determine the program path: {e}");
            return;
        }
    };
    match windows::is_allowed(&exe) {
        Ok(true) => {
            log::debug!("firewall rule already allows {}", exe.display());
            return;
        }
        Ok(false) => {}
        Err(e) => log::warn!("could not check the firewall rule: {e}"),
    }
    log::info!(
        "asking for elevation to allow {} through Windows Firewall",
        exe.display()
    );
    match windows::request_elevation(&exe) {
        Ok(true) => log::info!("firewall rule added"),
        // Includes the user declining the UAC prompt.
        Ok(false) => log::info!("firewall rule not added (declined or failed)"),
        Err(e) => log::warn!("could not start the elevation prompt: {e}"),
    }
    config.set_firewall_prompted(true);
    if let Err(e) = run_async(config.write_back()) {
        log::warn!("could not record the firewall prompt: {e}");
    }
}

async fn run_service(config: Config) -> Result<(), ServiceError> {
    let release_bind = config.release_bind();
    let config_path = config.config_path().to_owned();
    let mut service = Service::new(config).await?;
    log::info!("using config: {config_path:?}");
    log::info!("Press {release_bind:?} to release the mouse");

    // macOS-only: detect AX-permission "remove from list" by polling
    // TCC.db's mtime and confirming via a fresh subprocess. The
    // existing in-process AXIsProcessTrusted polling in the GUI only
    // catches the toggle-off case; the remove case leaves the cached
    // trust state stuck at true forever. See `macos_tcc_watch`.
    //
    // The watcher self-disables when Accessibility was not granted at
    // startup, keeping first-run and unsigned/headless daemons alive with
    // inactive capture/emulation backends. `ROAMKEY_DISABLE_TCC_WATCH`
    // remains an explicit debugging opt-out for otherwise trusted builds.
    #[cfg(target_os = "macos")]
    if std::env::var_os("ROAMKEY_DISABLE_TCC_WATCH").is_none() {
        roamkey::macos_tcc_watch::spawn();
    }
    #[cfg(target_os = "macos")]
    roamkey::macos_session::end_with_frontend();

    service.run().await?;
    log::info!("service exited!");
    Ok(())
}
