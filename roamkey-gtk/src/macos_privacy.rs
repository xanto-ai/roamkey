//! Tiny macOS Privacy-pane helpers used by the GUI.
//!
//! On macOS 13+, the Accessibility grant transitively confers the
//! listen-only event-tap privilege that Input Monitoring gates and the
//! synthesize-event privilege that Post Event gates. The permissions
//! guide (`permissions_window`) still lists Accessibility and Input
//! Monitoring separately so the user can see and fix each one; the
//! state it shows comes from [`PermissionStatus`], and the "when do we
//! restart" rule is the pure [`relaunch_decision`].

use std::ffi::{c_uchar, c_void};
use std::path::Path;
use std::process::Command;
use std::sync::Once;
use std::time::Duration;

use gtk::glib;

// Apple declares `AXIsProcessTrusted` as returning `Boolean` (`unsigned char`),
// NOT C's `bool`. Rust's `bool` has a strict bit pattern (0 or 1) so binding
// a `Boolean`-returning function as `-> bool` is technically UB if Apple ever
// returns a non-canonical true value. Keep these as `c_uchar` and normalize.
#[link(name = "ApplicationServices", kind = "framework")]
extern "C" {
    fn AXIsProcessTrusted() -> c_uchar;
    fn AXIsProcessTrustedWithOptions(options: *const c_void) -> c_uchar;
}

#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    static kCFAllocatorDefault: *const c_void;
    static kCFTypeDictionaryKeyCallBacks: *const c_void;
    static kCFTypeDictionaryValueCallBacks: *const c_void;
    static kCFBooleanTrue: *const c_void;
    fn CFDictionaryCreate(
        allocator: *const c_void,
        keys: *const *const c_void,
        values: *const *const c_void,
        num: isize,
        key_callbacks: *const c_void,
        value_callbacks: *const c_void,
    ) -> *const c_void;
    fn CFRelease(cf: *const c_void);
}

// kAXTrustedCheckOptionPrompt is a CFStringRef exported from ApplicationServices.
#[link(name = "ApplicationServices", kind = "framework")]
extern "C" {
    static kAXTrustedCheckOptionPrompt: *const c_void;
}

#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    fn CGPreflightListenEventAccess() -> c_uchar;
    fn CGRequestListenEventAccess() -> c_uchar;
    fn CGRequestPostEventAccess() -> c_uchar;

    // CFMachPortRef CGEventTapCreate(
    //     CGEventTapLocation tap, CGEventTapPlacement place,
    //     CGEventTapOptions options, CGEventMask eventsOfInterest,
    //     CGEventTapCallBack callback, void *userInfo);
    fn CGEventTapCreate(
        tap: u32,
        place: u32,
        options: u32,
        events_of_interest: u64,
        callback: *const c_void,
        user_info: *const c_void,
    ) -> *const c_void;
}

/// Whether this process tries out updates (scripts/test-update-macos.py) and
/// must neither ask for permissions nor show the guide: it would appear on the
/// real desktop, and the system could mix it up with the installed RoamKey.
/// Never true in a released build.
fn is_update_test() -> bool {
    cfg!(feature = "update-test")
}

pub fn accessibility_granted() -> bool {
    if is_update_test() {
        return true;
    }
    let raw = unsafe { AXIsProcessTrusted() };
    log::debug!("AXIsProcessTrusted() = {raw}");
    raw != 0
}

/// Input Monitoring (listen-event access) as reported by
/// `CGPreflightListenEventAccess`. Unlike `CGRequestListenEventAccess`
/// this never prompts or registers the app.
pub fn input_monitoring_granted() -> bool {
    if is_update_test() {
        return true;
    }
    let raw = unsafe { CGPreflightListenEventAccess() };
    log::debug!("CGPreflightListenEventAccess() = {raw}");
    raw != 0
}

/// One system permission the permissions guide walks the user through.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Permission {
    Accessibility,
    InputMonitoring,
}

impl Permission {
    /// Open the System Settings pane where this permission is switched on.
    pub fn open_settings(self) {
        match self {
            Permission::Accessibility => open_accessibility_settings(),
            Permission::InputMonitoring => open_input_monitoring_settings(),
        }
    }
}

/// Granted / not granted for every permission the guide shows. Plain
/// data so the guide window can be rendered from fake states.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PermissionStatus {
    pub accessibility: bool,
    pub input_monitoring: bool,
}

impl PermissionStatus {
    /// Read the real state from the system.
    pub fn current() -> Self {
        Self {
            accessibility: accessibility_granted(),
            input_monitoring: input_monitoring_granted(),
        }
    }

    pub fn is_granted(self, permission: Permission) -> bool {
        match permission {
            Permission::Accessibility => self.accessibility,
            Permission::InputMonitoring => self.input_monitoring,
        }
    }

    pub fn all_granted(self) -> bool {
        self.missing().is_empty()
    }

    /// Missing permissions, in the order the guide lists them.
    pub fn missing(self) -> Vec<Permission> {
        [Permission::Accessibility, Permission::InputMonitoring]
            .into_iter()
            .filter(|p| !self.is_granted(*p))
            .collect()
    }
}

/// What the permissions guide should do after a status check.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RelaunchDecision {
    /// Everything was already granted when this process started, so
    /// its capture/emulation backends were created with permission.
    NotNeeded,
    /// Still missing something (never granted, or revoked while
    /// running); the guide keeps showing these items.
    Wait { missing: Vec<Permission> },
    /// Something was missing at startup and everything is granted now:
    /// restart once so the backends come up with the new grants.
    RelaunchNow,
}

/// Decide whether to keep waiting, restart now, or do nothing.
///
/// Keyed on the state *at launch*, not on "granted but capture still
/// off": the restarted process starts with everything granted, so it
/// lands on [`RelaunchDecision::NotNeeded`] and can never loop. (The old
/// relaunch prompt documented the same trap: a status-based trigger
/// fires during the startup window before the daemon reports healthy.)
pub fn relaunch_decision(at_launch: PermissionStatus, now: PermissionStatus) -> RelaunchDecision {
    if !now.all_granted() {
        RelaunchDecision::Wait {
            missing: now.missing(),
        }
    } else if at_launch.all_granted() {
        RelaunchDecision::NotNeeded
    } else {
        RelaunchDecision::RelaunchNow
    }
}

/// Whether to open the permissions guide when the GUI starts.
///
/// Only Accessibility counts: on macOS 13+ it also covers listening to
/// and posting events, so RoamKey works with it alone. Whether
/// `CGPreflightListenEventAccess` turns true along with it has not been
/// verified, so a false Input Monitoring preflight on its own must not
/// pop the guide on every launch. This also keeps the process restarted
/// from the guide (Accessibility granted at launch) from opening it again.
pub fn should_show_guide_at_launch(at_launch: PermissionStatus) -> bool {
    !at_launch.accessibility
}

/// How long Input Monitoring may stay "not allowed" after Accessibility
/// was granted before the guide offers a manual restart.
pub const MANUAL_RESTART_AFTER: Duration = Duration::from_secs(10);

/// Whether the guide should offer a "Restart RoamKey" button.
///
/// Offered when Accessibility was missing at launch and is granted now,
/// but Input Monitoring still reads "not allowed" `since_accessibility_granted`
/// later (at least [`MANUAL_RESTART_AFTER`]). Accessibility alone makes
/// RoamKey work, so the user must not be stuck waiting on a preflight
/// value that may never change. With both granted the guide restarts by
/// itself instead; with Accessibility already granted at launch there is
/// nothing to restart for.
pub fn offer_manual_restart(
    at_launch: PermissionStatus,
    now: PermissionStatus,
    since_accessibility_granted: Duration,
) -> bool {
    !at_launch.accessibility
        && now.accessibility
        && !now.input_monitoring
        && since_accessibility_granted >= MANUAL_RESTART_AFTER
}

pub enum AccessibilityChange {
    /// AX was missing at startup and the user has now granted it.
    /// Capture/emulation still need a relaunch because their backends
    /// were created without permission and remain disabled.
    Granted,
    /// AX was granted and the user has now revoked it. Quit immediately
    /// — leaving the process alive with an active CGEventTap at
    /// HeadInsertEventTap can wedge system input (clicks/keys silently
    /// consumed) until the process dies. See
    /// macos-cgeventtap-drop-fallthrough-tcc-revoke skill for the
    /// underlying event-tap-disable footgun.
    Revoked,
}

/// Poll for Accessibility grant/revoke transitions. Starts a 1-second
/// GLib timer that fires `on_change` every time `AXIsProcessTrusted()`
/// flips, and keeps running for the lifetime of the process.
///
/// We rely on polling rather than AXObserver because the AX notification
/// API requires a trusted process to subscribe — the precondition we
/// can't assume. This runs on the GTK main thread (via
/// `timeout_add_seconds_local`).
pub fn watch_accessibility_state<F>(mut on_change: F)
where
    F: FnMut(AccessibilityChange) + 'static,
{
    let mut last = accessibility_granted();
    log::info!("watching Accessibility state (initial = {last})");
    glib::timeout_add_seconds_local(1, move || {
        let current = accessibility_granted();
        if current != last {
            log::info!("Accessibility state flip: {last} -> {current}");
            on_change(if current {
                AccessibilityChange::Granted
            } else {
                AccessibilityChange::Revoked
            });
            last = current;
        }
        glib::ControlFlow::Continue
    });
}

pub fn open_accessibility_settings() {
    open_url("x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility");
}

pub fn open_input_monitoring_settings() {
    open_url("x-apple.systempreferences:com.apple.preference.security?Privacy_ListenEvent");
}

/// The `.app` bundle containing `exe`, which must live at
/// `<bundle>.app/Contents/MacOS/<exe>`. `None` for a development build
/// (e.g. `target/debug/roamkey`), which Launch Services cannot reopen.
fn bundle_root(exe: &Path) -> Option<&Path> {
    let macos = exe.parent()?;
    let contents = macos.parent()?;
    let bundle = contents.parent()?;
    let is_bundle = macos.file_name()? == "MacOS"
        && contents.file_name()? == "Contents"
        && bundle.extension()? == "app";
    is_bundle.then_some(bundle)
}

/// Whether [`relaunch_bundle`] can work, i.e. we run from an `.app` bundle.
pub fn can_relaunch() -> bool {
    std::env::current_exe()
        .ok()
        .is_some_and(|exe| bundle_root(&exe).is_some())
}

/// Spawn a fresh instance of the current `.app` bundle via Launch Services
/// after a 1-second delay, so the new instance starts *after* the current
/// process has exited — otherwise Launch Services reactivates the existing
/// process instead of launching a fresh one, and the stale IPC socket
/// would block the new daemon subprocess. The caller is responsible for
/// quitting the current process (e.g. `Application::quit()`) after this.
///
/// Returns `false` (and spawns nothing) when not running from an `.app`
/// bundle — see [`can_relaunch`].
pub fn relaunch_bundle() -> bool {
    let Ok(exe) = std::env::current_exe() else {
        return false;
    };
    let Some(bundle) = bundle_root(&exe) else {
        log::warn!("not running from an .app bundle — cannot relaunch automatically");
        return false;
    };

    // Trailing `&` backgrounds the sleep+open so our shell call returns
    // immediately; the spawned shell is adopted by launchd once we exit.
    let cmd = format!("(sleep 1 && open {bundle:?}) &");
    match Command::new("sh").arg("-c").arg(cmd).spawn() {
        Ok(_) => true,
        Err(e) => {
            log::warn!("failed to schedule relaunch: {e}");
            false
        }
    }
}

/// Make sure the app appears in System Settings → Privacy → Input Monitoring.
///
/// `CGRequestListenEventAccess()` is *supposed* to register the app in the
/// list (and prompt) on first call, but in practice — particularly after a
/// `tccutil reset ListenEvent <bundle>` — it often silently no-ops and the
/// app never gets added. The reliable way to force registration is to
/// attempt a protected action: create a `CGEventTap`. If permission is
/// missing the call returns null, but the attempt itself causes TCC to add
/// the bundle to the Input Monitoring pane so the user can toggle it on.
/// If permission already exists the tap is created successfully, and we
/// tear it down immediately so it doesn't intercept events.
unsafe fn ensure_listed_in_input_monitoring() {
    let req = CGRequestListenEventAccess();
    log::debug!("CGRequestListenEventAccess() = {req}");
    let cb = input_monitoring_noop_tap_callback as *const c_void;
    // Use kCGSessionEventTap (1), NOT kCGHIDEventTap (0). The HID tap sits
    // below window-server input and requires Accessibility in addition to
    // Input Monitoring, so attempting it when Accessibility isn't granted
    // surfaces an Accessibility prompt as a side effect — which is confusing
    // on top of the real Accessibility prompt we already fire explicitly.
    // The session tap requires only Input Monitoring, so its failure is a
    // clean "Input Monitoring missing" signal that TCC uses to list the
    // bundle under the Input Monitoring pane.
    // kCGHeadInsertEventTap = 0, kCGEventTapOptionListenOnly = 1,
    // mask kCGEventKeyDown = 1 << 10.
    let tap = CGEventTapCreate(1, 0, 1, 1 << 10, cb, std::ptr::null());
    log::debug!("CGEventTapCreate(kCGSessionEventTap) -> {tap:?}");
    if !tap.is_null() {
        CFRelease(tap);
    }
}

extern "C" fn input_monitoring_noop_tap_callback(
    _proxy: *const c_void,
    _ty: u32,
    event: *const c_void,
    _refcon: *const c_void,
) -> *const c_void {
    // Pass through unchanged. This tap is never added to a run loop, so
    // in practice the callback never fires — it exists only so the tap
    // can be created (and the attempt is what forces TCC registration).
    event
}

fn open_url(url: &str) {
    if let Err(e) = Command::new("open").arg(url).spawn() {
        log::warn!("failed to open {url}: {e}");
    }
}

/// One-shot, at GUI startup: if a permission is missing, fire the system
/// prompt. This is where the familiar first-launch "RoamKey.app would
/// like to control this computer" alert comes from. Subsequent clicks on
/// the Reenable button use URL-scheme navigation instead, so we never
/// double up alerts on retries.
///
/// Guarded with a `Once` because GApplication::activate can fire more
/// than once in a process (reactivation, window presentation) and we
/// must not re-pop the TCC alert on each activation — that looks like a
/// bug to the user.
pub fn fire_initial_prompts() {
    static FIRED: Once = Once::new();
    FIRED.call_once(fire_initial_prompts_inner);
}

fn fire_initial_prompts_inner() {
    if is_update_test() {
        return;
    }
    if !accessibility_granted() {
        // When Accessibility isn't granted yet, ONLY fire the Accessibility
        // prompt. Do NOT also try to register Input Monitoring or Post Event
        // — those paths have been observed to surface a second Accessibility
        // dialog on top of the one we fire explicitly (Post Event is part of
        // the Accessibility category on modern macOS, and CGEventTap attempts
        // can bail on Accessibility before they reach the Input Monitoring
        // check). Once the user grants Accessibility, the permissions guide
        // calls `register_after_accessibility_granted` in this process.
        log::info!("firing first-launch Accessibility prompt");
        unsafe {
            let key = kAXTrustedCheckOptionPrompt;
            let value = kCFBooleanTrue;
            let options = CFDictionaryCreate(
                kCFAllocatorDefault,
                &key as *const _,
                &value as *const _,
                1,
                kCFTypeDictionaryKeyCallBacks,
                kCFTypeDictionaryValueCallBacks,
            );
            AXIsProcessTrustedWithOptions(options);
            CFRelease(options);
        }
        return;
    }
    register_after_accessibility_granted();
}

/// Once Accessibility is granted, make sure RoamKey is listed under
/// Input Monitoring and Post Event. Runs at most once per process: at
/// startup when Accessibility is already granted, or from the
/// permissions guide the moment the user grants it.
pub fn register_after_accessibility_granted() {
    static REGISTERED: Once = Once::new();
    REGISTERED.call_once(|| {
        // Attempt Input Monitoring registration unconditionally — even if
        // preflight returns true — so the bundle gets listed in System
        // Settings under its own identity (otherwise launches from a parent
        // process that already has Input Monitoring, e.g. Terminal, inherit
        // the grant but the bundle is never listed for the user to toggle
        // persistently).
        log::info!("ensuring RoamKey is listed under Input Monitoring");
        unsafe {
            ensure_listed_in_input_monitoring();
        }
        // Same for Post Event: now that Accessibility is present, this call
        // is safe — it won't surface the generic Accessibility prompt.
        log::info!("ensuring RoamKey is listed under Accessibility > Post Event");
        unsafe {
            CGRequestPostEventAccess();
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    const NONE: PermissionStatus = PermissionStatus {
        accessibility: false,
        input_monitoring: false,
    };
    const ACCESSIBILITY_ONLY: PermissionStatus = PermissionStatus {
        accessibility: true,
        input_monitoring: false,
    };
    const INPUT_MONITORING_ONLY: PermissionStatus = PermissionStatus {
        accessibility: false,
        input_monitoring: true,
    };
    const ALL: PermissionStatus = PermissionStatus {
        accessibility: true,
        input_monitoring: true,
    };

    #[test]
    fn all_granted_at_launch_needs_no_guide_and_no_relaunch() {
        assert!(ALL.all_granted());
        assert_eq!(relaunch_decision(ALL, ALL), RelaunchDecision::NotNeeded);
    }

    #[test]
    fn missing_at_launch_then_all_granted_relaunches() {
        for at_launch in [NONE, ACCESSIBILITY_ONLY, INPUT_MONITORING_ONLY] {
            assert_eq!(
                relaunch_decision(at_launch, ALL),
                RelaunchDecision::RelaunchNow,
                "{at_launch:?}"
            );
        }
    }

    #[test]
    fn partial_grant_keeps_waiting_and_names_what_is_missing() {
        assert_eq!(
            relaunch_decision(NONE, NONE),
            RelaunchDecision::Wait {
                missing: vec![Permission::Accessibility, Permission::InputMonitoring]
            }
        );
        assert_eq!(
            relaunch_decision(NONE, ACCESSIBILITY_ONLY),
            RelaunchDecision::Wait {
                missing: vec![Permission::InputMonitoring]
            }
        );
        assert_eq!(
            relaunch_decision(NONE, INPUT_MONITORING_ONLY),
            RelaunchDecision::Wait {
                missing: vec![Permission::Accessibility]
            }
        );
    }

    #[test]
    fn relaunched_process_never_relaunches_again() {
        // First process: missing at launch, everything granted later.
        assert_eq!(relaunch_decision(NONE, ALL), RelaunchDecision::RelaunchNow);
        // The relaunched process starts with everything granted; however
        // often it checks, it must not ask for another relaunch.
        for _ in 0..3 {
            assert_eq!(relaunch_decision(ALL, ALL), RelaunchDecision::NotNeeded);
        }
    }

    #[test]
    fn revoked_while_running_names_the_missing_item() {
        assert_eq!(
            relaunch_decision(ALL, ACCESSIBILITY_ONLY),
            RelaunchDecision::Wait {
                missing: vec![Permission::InputMonitoring]
            }
        );
        assert_eq!(
            relaunch_decision(ALL, INPUT_MONITORING_ONLY),
            RelaunchDecision::Wait {
                missing: vec![Permission::Accessibility]
            }
        );
    }

    #[test]
    fn guide_at_launch_depends_on_accessibility_only() {
        assert!(should_show_guide_at_launch(NONE));
        assert!(should_show_guide_at_launch(INPUT_MONITORING_ONLY));
        // Accessibility alone is enough to work: no guide on every launch.
        assert!(!should_show_guide_at_launch(ACCESSIBILITY_ONLY));
        assert!(!should_show_guide_at_launch(ALL));
    }

    #[test]
    fn manual_restart_not_offered_before_the_wait_is_over() {
        assert!(!offer_manual_restart(
            NONE,
            ACCESSIBILITY_ONLY,
            Duration::ZERO
        ));
        assert!(!offer_manual_restart(
            NONE,
            ACCESSIBILITY_ONLY,
            MANUAL_RESTART_AFTER - Duration::from_millis(1)
        ));
    }

    #[test]
    fn manual_restart_offered_once_the_wait_is_over() {
        assert!(offer_manual_restart(
            NONE,
            ACCESSIBILITY_ONLY,
            MANUAL_RESTART_AFTER
        ));
        assert!(offer_manual_restart(
            INPUT_MONITORING_ONLY,
            ACCESSIBILITY_ONLY,
            Duration::from_secs(60)
        ));
    }

    #[test]
    fn manual_restart_not_needed_when_input_monitoring_turns_on() {
        let later = Duration::from_secs(60);
        assert!(!offer_manual_restart(NONE, ALL, later));
        // Both granted: the automatic restart takes over.
        assert_eq!(relaunch_decision(NONE, ALL), RelaunchDecision::RelaunchNow);
    }

    #[test]
    fn manual_restart_not_offered_without_accessibility() {
        let later = Duration::from_secs(60);
        assert!(!offer_manual_restart(NONE, NONE, later));
        assert!(!offer_manual_restart(NONE, INPUT_MONITORING_ONLY, later));
    }

    #[test]
    fn manual_restart_not_offered_when_accessibility_was_there_at_launch() {
        let later = Duration::from_secs(60);
        assert!(!offer_manual_restart(
            ACCESSIBILITY_ONLY,
            ACCESSIBILITY_ONLY,
            later
        ));
        assert!(!offer_manual_restart(ALL, ACCESSIBILITY_ONLY, later));
    }

    #[test]
    fn process_restarted_by_hand_does_not_loop() {
        // First process: Accessibility missing, granted later; Input
        // Monitoring never reads true, so the user restarts by hand.
        assert!(should_show_guide_at_launch(NONE));
        assert!(offer_manual_restart(
            NONE,
            ACCESSIBILITY_ONLY,
            MANUAL_RESTART_AFTER
        ));
        // The new process starts with Accessibility granted: no guide, so
        // neither the manual offer nor an automatic restart can fire.
        assert!(!should_show_guide_at_launch(ACCESSIBILITY_ONLY));
        assert!(!offer_manual_restart(
            ACCESSIBILITY_ONLY,
            ACCESSIBILITY_ONLY,
            Duration::from_secs(60)
        ));
    }

    #[test]
    fn bundle_root_requires_an_app_bundle_layout() {
        assert_eq!(
            bundle_root(Path::new(
                "/Applications/RoamKey.app/Contents/MacOS/roamkey"
            )),
            Some(Path::new("/Applications/RoamKey.app"))
        );
        assert_eq!(
            bundle_root(Path::new("/Volumes/Data/mousehop/target/debug/roamkey")),
            None
        );
        assert_eq!(bundle_root(Path::new("/roamkey")), None);
        assert_eq!(
            bundle_root(Path::new("/tmp/RoamKey/Contents/MacOS/roamkey")),
            None
        );
    }
}
