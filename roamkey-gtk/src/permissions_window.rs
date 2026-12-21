//! macOS permissions guide: a standalone window that lists each system
//! permission RoamKey needs, why, whether it is granted, and a button to
//! the matching System Settings pane. While shown it re-checks every
//! second; once everything is granted it restarts RoamKey by itself.
//!
//! What the window shows is driven only by [`PermissionsWindow::show_state`]
//! (plain data in, labels out), so it can be rendered from fake states.
//! Reading the real state and deciding when to restart live in
//! `macos_privacy`. Nothing is persisted: every launch re-checks, so a guide
//! closed half-way resumes at whatever is still missing.

mod imp;

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::{Duration, Instant};

use adw::prelude::*;
use glib::Object;
use gtk::{gio, glib, subclass::prelude::ObjectSubclassIsExt};

use crate::macos_privacy::{self, Permission, PermissionStatus, RelaunchDecision};
use crate::macos_status_item;

glib::wrapper! {
    pub struct PermissionsWindow(ObjectSubclass<imp::PermissionsWindow>)
    @extends adw::Window, gtk::Window, gtk::Widget,
    @implements gio::ActionGroup, gio::ActionMap, gtk::Accessible, gtk::Buildable,
                gtk::ConstraintTarget, gtk::Native, gtk::Root, gtk::ShortcutManager;
}

/// Where the guide is in its flow, on top of the per-item status.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuidePhase {
    /// At least one permission is missing (or the guide is still waiting
    /// for the next check).
    Waiting,
    /// Everything is granted and RoamKey is about to restart itself.
    Relaunching,
    /// Everything is granted but this build cannot restart itself (it is
    /// not running from an `.app` bundle): the user has to reopen it.
    ReopenManually,
}

impl PermissionsWindow {
    pub(crate) fn new() -> Self {
        Object::builder().build()
    }

    /// Show or hide the "Restart RoamKey" offer (only while waiting).
    pub(crate) fn set_restart_offered(&self, offered: bool) {
        self.imp().restart_box.set_visible(offered);
    }

    /// Render `status` and `phase`. Pure display: no system calls. Leaving
    /// the waiting phase also withdraws the restart offer.
    pub(crate) fn show_state(&self, status: PermissionStatus, phase: GuidePhase) {
        let imp = self.imp();
        set_item(
            status.is_granted(Permission::Accessibility),
            &imp.accessibility_icon,
            &imp.accessibility_status,
            &imp.accessibility_button,
        );
        set_item(
            status.is_granted(Permission::InputMonitoring),
            &imp.input_monitoring_icon,
            &imp.input_monitoring_status,
            &imp.input_monitoring_button,
        );

        let missing = status.missing().len();
        let all = missing == 0;
        let (headline, summary, footer) = match phase {
            GuidePhase::Waiting if missing > 0 => (
                if missing == 1 {
                    "RoamKey needs 1 more permission".to_string()
                } else {
                    format!("RoamKey needs {missing} more permissions")
                },
                "macOS only lets you turn these on yourself. For each item that is \
                 not allowed yet, click Open Settings and switch RoamKey on.",
                "This window updates by itself. When everything is allowed, RoamKey \
                 restarts on its own.",
            ),
            GuidePhase::Waiting => ("Everything is allowed".to_string(), "Checking again…", ""),
            GuidePhase::Relaunching if all => (
                "All set".to_string(),
                "Every permission is allowed. RoamKey is restarting so they take \
                 effect…",
                "",
            ),
            GuidePhase::Relaunching => (
                "Restarting RoamKey".to_string(),
                "Accessibility is on. RoamKey is restarting so it takes effect…",
                "",
            ),
            GuidePhase::ReopenManually if all => (
                "All set".to_string(),
                "Every permission is allowed. Quit RoamKey and open it again so they \
                 take effect.",
                "This copy of RoamKey can't restart itself.",
            ),
            GuidePhase::ReopenManually => (
                "Almost done".to_string(),
                "Accessibility is on. Quit RoamKey and open it again so it takes \
                 effect.",
                "This copy of RoamKey can't restart itself.",
            ),
        };
        imp.headline.set_label(&headline);
        imp.summary.set_label(summary);
        imp.footer.set_label(footer);
        imp.footer.set_visible(!footer.is_empty());
        if phase != GuidePhase::Waiting {
            self.set_restart_offered(false);
        }
    }
}

fn set_item(granted: bool, icon: &gtk::Image, status: &gtk::Label, button: &gtk::Button) {
    let (icon_name, text, add, remove) = if granted {
        ("emblem-ok-symbolic", "Allowed", "success", "warning")
    } else {
        (
            "dialog-warning-symbolic",
            "Not allowed",
            "warning",
            "success",
        )
    };
    icon.set_icon_name(Some(icon_name));
    status.set_label(text);
    for widget in [icon.upcast_ref::<gtk::Widget>(), status.upcast_ref()] {
        widget.remove_css_class(remove);
        widget.add_css_class(add);
    }
    // Nothing left to do for a granted item.
    button.set_visible(!granted);
}

thread_local! {
    /// The guide currently on screen, so a second request raises it
    /// instead of opening another one.
    static GUIDE: RefCell<glib::WeakRef<PermissionsWindow>> = RefCell::new(glib::WeakRef::new());
}

/// Show the permissions guide (or raise the one already open) and keep it
/// in sync with the real system state until everything is granted.
///
/// `at_launch` is the state read when this process started; it decides
/// whether a full grant needs a restart (see
/// [`macos_privacy::relaunch_decision`]). `on_closed` runs when the user
/// closes the guide before it finished.
pub(crate) fn show_guide(
    app: &adw::Application,
    at_launch: PermissionStatus,
    on_closed: impl Fn() + 'static,
) {
    if let Some(window) = GUIDE.with(|g| g.borrow().upgrade()) {
        window.present();
        return;
    }

    let window = PermissionsWindow::new();
    window.set_application(Some(app));
    window.imp().on_closed.replace(Some(Box::new(on_closed)));
    // Show the Dock icon while the guide is up, like the main window does;
    // drop back to menu-bar-only when nothing else is visible.
    window.connect_show(|_| {
        macos_status_item::set_activation_policy(macos_status_item::ACTIVATION_POLICY_REGULAR);
    });
    window.connect_hide(|window| {
        let others_visible = window
            .application()
            .is_some_and(|app| app.windows().iter().any(|w| w != window && w.is_visible()));
        if !others_visible {
            macos_status_item::set_activation_policy(
                macos_status_item::ACTIVATION_POLICY_ACCESSORY,
            );
        }
    });
    GUIDE.with(|g| g.borrow().set(Some(&window)));

    log::info!("showing permissions guide (at launch: {at_launch:?})");
    let guide = Guide {
        app: app.clone(),
        at_launch,
        accessibility_granted_at: Rc::new(Cell::new(None)),
    };
    {
        let guide = guide.clone();
        let weak = window.downgrade();
        window.imp().on_restart.replace(Some(Box::new(move || {
            if let Some(window) = weak.upgrade() {
                log::info!("user asked to restart before Input Monitoring reads allowed");
                guide.restart(&window, PermissionStatus::current());
            }
        })));
    }
    let keep_polling = guide.check(&window);
    window.present();
    if !keep_polling {
        return;
    }
    let weak = window.downgrade();
    glib::timeout_add_seconds_local(1, move || {
        match weak.upgrade() {
            // Stop once the guide has finished (e.g. manual restart).
            Some(window) if window.is_visible() && !window.imp().finished.get() => {
                if guide.check(&window) {
                    glib::ControlFlow::Continue
                } else {
                    glib::ControlFlow::Break
                }
            }
            // Closed by the user: stop; the next launch checks again.
            _ => glib::ControlFlow::Break,
        }
    });
}

/// Per-window guide state shared by the poll timer and the restart button.
#[derive(Clone)]
struct Guide {
    app: adw::Application,
    at_launch: PermissionStatus,
    /// When this guide first saw Accessibility granted.
    accessibility_granted_at: Rc<Cell<Option<Instant>>>,
}

impl Guide {
    /// One status check. Returns whether to keep polling.
    fn check(&self, window: &PermissionsWindow) -> bool {
        let now = PermissionStatus::current();
        if now.accessibility {
            // Register Input Monitoring in this same process as soon as
            // Accessibility is on, so the user finds RoamKey in that list.
            macos_privacy::register_after_accessibility_granted();
        }
        let granted_at = match (now.accessibility, self.accessibility_granted_at.get()) {
            (true, Some(at)) => Some(at),
            (true, None) => Some(Instant::now()),
            (false, _) => None,
        };
        self.accessibility_granted_at.set(granted_at);

        match macos_privacy::relaunch_decision(self.at_launch, now) {
            RelaunchDecision::Wait { missing } => {
                log::debug!("permissions guide: still missing {missing:?}");
                window.show_state(now, GuidePhase::Waiting);
                let waited = granted_at.map_or(Duration::ZERO, |at| at.elapsed());
                window.set_restart_offered(macos_privacy::offer_manual_restart(
                    self.at_launch,
                    now,
                    waited,
                ));
                true
            }
            RelaunchDecision::NotNeeded => {
                // Everything was already in place at launch; nothing to guide.
                // Closing like the user would also brings up the main window.
                window.close();
                false
            }
            RelaunchDecision::RelaunchNow => {
                log::info!("all permissions granted");
                self.restart(window, now);
                false
            }
        }
    }

    /// Restart RoamKey (or, for a build outside an `.app`, ask the user to
    /// reopen it). Shared by the automatic path and the manual button.
    fn restart(&self, window: &PermissionsWindow, now: PermissionStatus) {
        window.imp().finished.set(true);
        if !macos_privacy::can_relaunch() {
            log::info!("cannot relaunch this build; asking the user to reopen RoamKey");
            window.show_state(now, GuidePhase::ReopenManually);
            return;
        }
        log::info!("relaunching RoamKey");
        window.show_state(now, GuidePhase::Relaunching);
        // Give the user a moment to read "restarting" before we go.
        let weak = window.downgrade();
        let app = self.app.clone();
        glib::timeout_add_local_once(Duration::from_millis(1500), move || {
            if macos_privacy::relaunch_bundle() {
                crate::request_quit_with_backstop(&app);
            } else if let Some(window) = weak.upgrade() {
                window.show_state(now, GuidePhase::ReopenManually);
            }
        });
    }
}
