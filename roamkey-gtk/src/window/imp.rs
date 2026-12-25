use std::cell::{Cell, RefCell};

use adw::subclass::prelude::*;
use adw::{ActionRow, ButtonContent, ComboRow, PreferencesGroup, ToastOverlay, prelude::*};
use glib::subclass::InitializingObject;
use gtk::glib::clone;
use gtk::{
    Button, CompositeTemplate, Entry, EventControllerScroll, EventControllerScrollFlags, Image,
    Label, ListBox, PropagationPhase, Scale, ScrolledWindow, Switch, gdk, gio, glib,
};

use roamkey_ipc::{DEFAULT_PORT, FrontendRequest, FrontendRequestWriter, update::UpdateView};

use crate::authorization_window::AuthorizationWindow;
use crate::clipboard_privacy_window::ClipboardPrivacyWindow;
use crate::i18n;
use crate::lock_recovery_window::LockRecoveryWindow;

#[derive(CompositeTemplate, Default)]
#[template(resource = "/com/roamkey/RoamKey/window.ui")]
pub struct Window {
    #[template_child]
    pub authorized_placeholder: TemplateChild<ActionRow>,
    #[template_child]
    pub general_group: TemplateChild<PreferencesGroup>,
    #[template_child]
    pub language_row: TemplateChild<ComboRow>,
    #[template_child]
    pub hostname_port_row: TemplateChild<ActionRow>,
    #[template_child]
    pub fingerprint_row: TemplateChild<ActionRow>,
    #[template_child]
    pub port_edit_apply: TemplateChild<Button>,
    #[template_child]
    pub port_edit_cancel: TemplateChild<Button>,
    #[template_child]
    pub client_list: TemplateChild<ListBox>,
    #[template_child]
    pub outgoing_group: TemplateChild<PreferencesGroup>,
    #[template_child]
    pub add_client_content: TemplateChild<ButtonContent>,
    #[template_child]
    pub client_placeholder: TemplateChild<ActionRow>,
    #[template_child]
    pub port_entry: TemplateChild<Entry>,
    #[template_child]
    pub hostname_copy_icon: TemplateChild<Image>,
    #[template_child]
    pub hostname_label: TemplateChild<Label>,
    #[template_child]
    pub toast_overlay: TemplateChild<ToastOverlay>,
    #[template_child]
    pub capture_emulation_group: TemplateChild<PreferencesGroup>,
    #[template_child]
    pub capture_status_row: TemplateChild<ActionRow>,
    #[template_child]
    pub emulation_status_row: TemplateChild<ActionRow>,
    #[template_child]
    pub input_emulation_button: TemplateChild<Button>,
    #[template_child]
    pub input_capture_button: TemplateChild<Button>,
    #[template_child]
    pub input_capture_content: TemplateChild<ButtonContent>,
    #[template_child]
    pub input_emulation_content: TemplateChild<ButtonContent>,
    #[template_child]
    pub authorized_list: TemplateChild<ListBox>,
    #[template_child]
    pub incoming_group: TemplateChild<PreferencesGroup>,
    #[template_child]
    pub authorize_content: TemplateChild<ButtonContent>,
    #[template_child]
    pub auto_release_group: TemplateChild<PreferencesGroup>,
    #[template_child]
    pub release_threshold_row: TemplateChild<ActionRow>,
    #[template_child]
    pub release_threshold_scale: TemplateChild<Scale>,
    #[template_child]
    pub release_threshold_value: TemplateChild<Label>,
    #[template_child]
    pub launch_at_login_row: TemplateChild<ActionRow>,
    #[template_child]
    pub launch_at_login_switch: TemplateChild<Switch>,
    #[template_child]
    pub ask_before_join_row: TemplateChild<ActionRow>,
    #[template_child]
    pub ask_before_join_switch: TemplateChild<Switch>,
    #[template_child]
    pub discovery_group: TemplateChild<PreferencesGroup>,
    #[template_child]
    pub mdns_discovery_row: TemplateChild<ActionRow>,
    #[template_child]
    pub mdns_discovery_switch: TemplateChild<Switch>,
    #[template_child]
    pub clipboard_privacy_group: TemplateChild<PreferencesGroup>,
    #[template_child]
    pub clipboard_privacy_row: TemplateChild<ActionRow>,
    #[template_child]
    pub clipboard_privacy_button: TemplateChild<Button>,
    #[template_child]
    pub shortcut_group: TemplateChild<PreferencesGroup>,
    #[template_child]
    pub release_shortcut_row: TemplateChild<ActionRow>,
    #[template_child]
    pub release_shortcut_button: TemplateChild<Button>,
    #[template_child]
    pub release_shortcut_label: TemplateChild<Label>,
    #[template_child]
    pub about_group: TemplateChild<PreferencesGroup>,
    #[template_child]
    pub about_version_row: TemplateChild<ActionRow>,
    #[template_child]
    pub update_check_row: TemplateChild<ActionRow>,
    #[template_child]
    pub update_view_button: TemplateChild<Button>,
    #[template_child]
    pub update_check_button: TemplateChild<Button>,
    #[template_child]
    pub update_auto_row: TemplateChild<ActionRow>,
    #[template_child]
    pub update_auto_switch: TemplateChild<Switch>,
    #[template_child]
    pub about_build_row: TemplateChild<ActionRow>,
    #[template_child]
    pub about_source_row: TemplateChild<ActionRow>,
    #[template_child]
    pub about_copy_button: TemplateChild<Button>,
    pub clients: RefCell<Option<gio::ListStore>>,
    pub authorized: RefCell<Option<gio::ListStore>>,
    pub frontend_request_writer: RefCell<Option<FrontendRequestWriter>>,
    /// The main window, where notices and dialogs go while this (settings)
    /// window is hidden. See [`super::pick_notice_host`].
    pub main_window: glib::WeakRef<crate::main_window::MainWindow>,
    pub port: Cell<u16>,
    pub capture_active: Cell<bool>,
    pub emulation_active: Cell<bool>,
    pub authorization_window: RefCell<Option<AuthorizationWindow>>,
    /// Informational recovery dialog for a confirmed remote Mac lock. It has
    /// no text entry and is updated in place as the state becomes unavailable
    /// or the peer confirms unlock.
    pub lock_recovery_window: RefCell<Option<LockRecoveryWindow>>,
    /// Languages in the order of the language list, see
    /// [`super::language_choices`].
    pub(crate) language_choices: RefCell<Vec<i18n::Choice>>,
    /// Handler sending the language the user picked; blocked while the list
    /// follows a change made elsewhere.
    pub language_handler: RefCell<Option<glib::SignalHandlerId>>,
    /// Refreshes the texts with variables after a language change.
    pub(crate) language_changed: RefCell<Option<i18n::ChangedHandle>>,
    /// Release threshold shown next to the slider, in pixels.
    pub release_threshold: Cell<u32>,
    /// Connected handler for the auto-release-threshold scale's
    /// value-changed signal, so we can block it when programmatically
    /// updating the slider in response to a Sync event.
    pub release_threshold_handler: RefCell<Option<glib::SignalHandlerId>>,
    /// Same pattern for the launch-at-login switch.
    pub launch_at_login_handler: RefCell<Option<glib::SignalHandlerId>>,
    /// Same pattern for the "ask before joining a host" switch.
    pub ask_before_join_handler: RefCell<Option<glib::SignalHandlerId>>,
    /// Same pattern for the "check for new versions automatically" switch.
    pub update_auto_handler: RefCell<Option<glib::SignalHandlerId>>,
    /// Last thing the daemon said about new versions.
    pub update_view: RefCell<Option<UpdateView>>,
    /// Same pattern for the mDNS-discovery switch.
    pub mdns_discovery_handler: RefCell<Option<glib::SignalHandlerId>>,
    /// Long-lived clipboard-privacy modal. Kept alive (rather than
    /// rebuilt on every open) so its `set_apps` calls can run from
    /// the SuppressedAppsUpdated event handler regardless of
    /// whether the window is currently presented.
    pub clipboard_privacy_window: RefCell<Option<ClipboardPrivacyWindow>>,
    /// Latest server-confirmed host-OS suppression list. Cached so
    /// the main-window subtitle stays in sync without re-querying.
    pub suppressed_apps: RefCell<Vec<String>>,
    /// Owns the chord-capture wiring on the release-shortcut button.
    /// Holding it keeps the window-level `EventControllerKey`
    /// installed for the GUI's lifetime; dropping it (only on window
    /// finalize) removes the controller.
    pub release_shortcut_handle: RefCell<Option<crate::release_shortcut::ShortcutCaptureHandle>>,
}

#[glib::object_subclass]
impl ObjectSubclass for Window {
    // `NAME` needs to match `class` attribute of template
    const NAME: &'static str = "RoamKeyWindow";
    const ABSTRACT: bool = false;

    type Type = super::Window;
    type ParentType = adw::ApplicationWindow;

    fn class_init(klass: &mut Self::Class) {
        klass.bind_template();
        klass.bind_template_callbacks();
    }

    fn instance_init(obj: &InitializingObject<Self>) {
        obj.init_template();
    }
}

#[gtk::template_callbacks]
impl Window {
    #[template_callback]
    fn handle_add_client_pressed(&self, _button: &Button) {
        self.obj().request_client_create();
    }

    #[template_callback]
    fn handle_copy_hostname(&self, _: &Button) {
        if let Ok(hostname) = hostname::get() {
            let display = gdk::Display::default().unwrap();
            let clipboard = display.clipboard();
            clipboard.set_text(hostname.to_str().expect("hostname: invalid utf8"));
            let icon = self.hostname_copy_icon.clone();
            icon.set_icon_name(Some("emblem-ok-symbolic"));
            icon.set_css_classes(&["success"]);
            glib::spawn_future_local(clone!(
                #[weak]
                icon,
                async move {
                    glib::timeout_future_seconds(1).await;
                    icon.set_icon_name(Some("edit-copy-symbolic"));
                    icon.set_css_classes(&[]);
                }
            ));
        }
    }

    #[template_callback]
    fn handle_copy_fingerprint(&self, button: &Button) {
        let fingerprint: String = self.fingerprint_row.property("subtitle");
        let display = gdk::Display::default().unwrap();
        let clipboard = display.clipboard();
        clipboard.set_text(&fingerprint);
        button.set_icon_name("emblem-ok-symbolic");
        button.set_css_classes(&["success"]);
        glib::spawn_future_local(clone!(
            #[weak]
            button,
            async move {
                glib::timeout_future_seconds(1).await;
                button.set_icon_name("edit-copy-symbolic");
                button.set_css_classes(&[]);
            }
        ));
    }

    #[template_callback]
    fn handle_port_changed(&self, _entry: &Entry) {
        self.port_edit_apply.set_visible(true);
        self.port_edit_cancel.set_visible(true);
    }

    #[template_callback]
    fn handle_port_edit_apply(&self) {
        self.obj().request_port_change();
    }

    #[template_callback]
    fn handle_port_edit_cancel(&self) {
        log::debug!("cancel port edit");
        self.port_entry
            .set_text(self.port.get().to_string().as_str());
        self.port_edit_apply.set_visible(false);
        self.port_edit_cancel.set_visible(false);
    }

    #[template_callback]
    fn handle_emulation(&self) {
        // On macOS the emulation_status_row is hidden — capture_status_row
        // acts as the shared warning (see update_capture_emulation_status).
        // This handler still fires for the non-macOS platforms where the
        // emulation row is distinct.
        self.obj().request_emulation();
    }

    #[template_callback]
    fn handle_capture(&self) {
        #[cfg(target_os = "macos")]
        {
            use crate::macos_privacy;
            if macos_privacy::accessibility_granted() {
                // AX granted but the row is still visible => the daemon
                // subprocess bailed before AX was in place and needs a
                // fresh process. Quit + relaunch via Launch Services.
                log::info!("capture row clicked in relaunch-required state");
                if macos_privacy::relaunch_bundle() {
                    if let Some(app) = self.obj().application() {
                        app.quit();
                    }
                } else {
                    // Not running from an .app bundle (development
                    // build): nothing was scheduled, so don't quit.
                    self.obj()
                        .show_toast(&i18n::tr!("settings-relaunch-manually"));
                }
                return;
            }
            log::info!("capture row clicked in AX-missing state, opening pane");
            macos_privacy::open_accessibility_settings();
        }
        self.obj().request_capture();
    }

    #[template_callback]
    fn handle_add_cert_fingerprint(&self, _button: &Button) {
        self.obj().open_fingerprint_dialog(None);
    }

    #[template_callback]
    fn handle_copy_version(&self, button: &Button) {
        // Mirror the `roamkey --version` layout so a copy-paste into
        // a bug report is self-describing.
        let detail = match crate::build_info() {
            Some(info) => {
                let commit = crate::local_commit_str();
                format!(
                    "roamkey {ver}\ncommit: {commit}\nbuilt: {time}\nrust: {rust}",
                    ver = info.version,
                    time = info.build_time,
                    rust = info.rust_version,
                )
            }
            None => "roamkey (version info unavailable)".to_string(),
        };
        let display = gdk::Display::default().unwrap();
        let clipboard = display.clipboard();
        clipboard.set_text(&detail);
        button.set_icon_name("emblem-ok-symbolic");
        button.set_css_classes(&["success"]);
        glib::spawn_future_local(clone!(
            #[weak]
            button,
            async move {
                glib::timeout_future_seconds(1).await;
                button.set_icon_name("edit-copy-symbolic");
                button.set_css_classes(&[]);
            }
        ));
    }

    #[template_callback]
    fn handle_check_for_update(&self) {
        self.obj().check_for_update();
    }

    #[template_callback]
    fn handle_view_update(&self) {
        if let Some(main) = self.main_window.upgrade() {
            main.update_asked();
            main.present();
        }
    }

    #[template_callback]
    fn handle_open_source(&self, _row: &ActionRow) {
        let Some(url) = crate::build_info().map(|i| i.source_url) else {
            return;
        };
        // `gtk::show_uri` covers our `v4_6` feature floor (UriLauncher
        // is 4.10+). xdg-open on Linux, NSWorkspace on macOS,
        // ShellExecute on Windows. Timestamp 0 ⇒ "now".
        gtk::show_uri(Some(self.obj().as_ref()), url, 0);
    }

    pub fn set_port(&self, port: u16) {
        self.port.set(port);
        if port == DEFAULT_PORT {
            self.port_entry.set_text("");
        } else {
            self.port_entry.set_text(format!("{port}").as_str());
        }
        self.port_edit_apply.set_visible(false);
        self.port_edit_cancel.set_visible(false);
    }
}

impl ObjectImpl for Window {
    fn constructed(&self) {
        if let Ok(hostname) = hostname::get() {
            self.hostname_label
                .set_text(hostname.to_str().expect("hostname: invalid utf8"));
        }
        self.parent_constructed();
        self.set_port(DEFAULT_PORT);
        let obj = self.obj();
        obj.setup_icon();
        obj.setup_clients();
        obj.setup_authorized();
        obj.bind_texts();
        obj.setup_language_row();
        obj.refresh_texts();
        self.language_changed
            .replace(Some(i18n::connect_changed(clone!(
                #[weak]
                obj,
                move || {
                    obj.refresh_texts();
                    obj.sync_language_row();
                }
            ))));

        // Connect the auto-release threshold slider. Stash the handler
        // id so set_release_threshold() can block the signal when the
        // daemon-driven Sync sets the value programmatically.
        let scale = self.release_threshold_scale.clone();
        let handler_id = scale.connect_value_changed(clone!(
            #[weak(rename_to = window)]
            obj,
            move |scale| {
                let value = scale.value().round() as u32;
                window.show_release_threshold(value);
                window.request_release_threshold(value);
            }
        ));
        self.release_threshold_handler.replace(Some(handler_id));

        // Pass scroll-wheel events on the threshold slider through to
        // the ancestor ScrolledWindow instead of letting GtkScale's
        // default handler treat them as increment / decrement (which
        // would drift the threshold any time the user scrolls past
        // the slider). Returning `Stop` from a capture-phase handler
        // suppresses the scale's own scroll-to-adjust handler, but
        // also stops propagation to the parent — so we additionally
        // bump the parent ScrolledWindow's vadjustment by hand to
        // mimic native scroll-passthrough.
        let scroll_forward = EventControllerScroll::new(
            EventControllerScrollFlags::VERTICAL | EventControllerScrollFlags::HORIZONTAL,
        );
        scroll_forward.set_propagation_phase(PropagationPhase::Capture);
        scroll_forward.connect_scroll(clone!(
            #[weak(rename_to = scale)]
            self.release_threshold_scale,
            #[upgrade_or]
            glib::Propagation::Stop,
            move |_, _dx, dy| {
                let mut walker = scale.parent();
                while let Some(w) = walker {
                    if let Some(scrolled) = w.downcast_ref::<ScrolledWindow>() {
                        let vadj = scrolled.vadjustment();
                        // step_increment is the "wheel tick" unit; if
                        // unset (rare), fall back to a sensible
                        // pixel default so a single tick still moves.
                        let step = if vadj.step_increment() > 0.0 {
                            vadj.step_increment()
                        } else {
                            40.0
                        };
                        let target = (vadj.value() + dy * step)
                            .clamp(vadj.lower(), vadj.upper() - vadj.page_size());
                        vadj.set_value(target);
                        break;
                    }
                    walker = w.parent();
                }
                glib::Propagation::Stop
            }
        ));
        self.release_threshold_scale.add_controller(scroll_forward);

        // Launch-at-login switch — identical pattern.
        let launch_handler = self.launch_at_login_switch.connect_state_set(clone!(
            #[weak(rename_to = window)]
            obj,
            #[upgrade_or]
            glib::Propagation::Proceed,
            move |_, state| {
                window.request_launch_at_login(state);
                glib::Propagation::Proceed
            }
        ));
        self.launch_at_login_handler.replace(Some(launch_handler));

        // "Ask before joining a host" switch — identical pattern.
        let ask_handler = self.ask_before_join_switch.connect_state_set(clone!(
            #[weak(rename_to = window)]
            obj,
            #[upgrade_or]
            glib::Propagation::Proceed,
            move |_, state| {
                window.request_require_join_confirm(state);
                glib::Propagation::Proceed
            }
        ));
        self.ask_before_join_handler.replace(Some(ask_handler));

        // "Check for new versions automatically" switch — identical pattern.
        let update_handler = self.update_auto_switch.connect_state_set(clone!(
            #[weak(rename_to = window)]
            obj,
            #[upgrade_or]
            glib::Propagation::Proceed,
            move |_, state| {
                window.request(FrontendRequest::SetUpdateCheck(state));
                glib::Propagation::Proceed
            }
        ));
        self.update_auto_handler.replace(Some(update_handler));

        // mDNS-discovery switch — identical pattern.
        let mdns_switch = self.mdns_discovery_switch.clone();
        let mdns_handler = mdns_switch.connect_state_set(clone!(
            #[weak(rename_to = window)]
            obj,
            #[upgrade_or]
            glib::Propagation::Proceed,
            move |_, state| {
                window.request_mdns_discovery(state);
                glib::Propagation::Proceed
            }
        ));
        self.mdns_discovery_handler.replace(Some(mdns_handler));

        // Clipboard-privacy "Manage" button → open the modal.
        self.clipboard_privacy_button.connect_clicked(clone!(
            #[weak(rename_to = window)]
            obj,
            move |_| {
                window.open_clipboard_privacy_window();
            }
        ));

        // Release-shortcut chord chip. Wire up click-to-capture and a
        // callback that forwards the captured chord to the daemon as
        // a `SetReleaseBind` request. The handle holds the window-
        // level key controller alive for the GUI's lifetime.
        let window: gtk::Window = obj.clone().upcast();
        let obj_for_cb = obj.clone();
        let handle = crate::release_shortcut::bind_button(
            &window,
            &self.release_shortcut_label.get(),
            &self.release_shortcut_button.get(),
            move |chord| {
                obj_for_cb.request_release_bind(chord);
            },
        );
        self.release_shortcut_handle.replace(Some(handle));

        // About section — populate from the build info `run()` stored.
        // The template ships placeholder em-dashes for these subtitles
        // so the rows look reasonable even if BUILD_INFO is somehow
        // unset (programmer error: `run()` always sets it first). The
        // version is set in `refresh_texts`.
        if let Some(info) = crate::build_info() {
            // Render the build timestamp as `YYYY-MM-DD` (the shadow
            // string also carries a clock + TZ that's noise here) and
            // pair it with just the `rustc X.Y.Z` head of the compiler
            // banner — the full banner has a git hash + date that
            // adds clutter for no real diagnostic value in-app.
            let built_date = info
                .build_time
                .split_whitespace()
                .next()
                .unwrap_or(info.build_time);
            let rust_short = info
                .rust_version
                .split_whitespace()
                .take(2)
                .collect::<Vec<_>>()
                .join(" ");
            self.about_build_row
                .set_subtitle(&format!("{built_date} · {rust_short}"));
            // Strip the scheme for visual brevity; the activation
            // handler still opens the full URL.
            let pretty_url = info
                .source_url
                .trim_start_matches("https://")
                .trim_start_matches("http://");
            self.about_source_row.set_subtitle(pretty_url);
        }
    }
}

impl WidgetImpl for Window {}
impl WindowImpl for Window {}
impl ApplicationWindowImpl for Window {}
impl AdwApplicationWindowImpl for Window {}
