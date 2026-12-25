mod imp;

use std::{collections::HashMap, net::SocketAddr};

use adw::prelude::*;
use adw::subclass::prelude::*;
use glib::{Object, clone};
use gtk::{
    NoSelection, gio,
    glib::{self, closure_local},
};

use roamkey_ipc::{
    ClientConfig, ClientHandle, ClientState, ConnectionMode, DEFAULT_PORT, FrontendRequest,
    FrontendRequestWriter, Position, RemoteHostState, update::UpdateView,
};

use crate::{
    authorization_window::AuthorizationWindow,
    clipboard_privacy_window::ClipboardPrivacyWindow,
    fingerprint_window::FingerprintWindow,
    i18n::{self, Choice, Language, tr},
    key_object::KeyObject,
    key_row::KeyRow,
    lock_recovery_window::LockRecoveryWindow,
    update_card,
};

use super::{client_object::ClientObject, client_row::ClientRow};

use std::sync::atomic::{AtomicBool, Ordering};

/// Whether this computer can transfer files (`FrontendEvent::LocalFileTransfer`).
/// Process-wide because every row's file switches depend on it, including
/// rows created after the event arrived. Assumed supported until told otherwise.
static LOCAL_FILE_TRANSFER_SUPPORTED: AtomicBool = AtomicBool::new(true);

pub(crate) fn local_file_transfer_supported() -> bool {
    LOCAL_FILE_TRANSFER_SUPPORTED.load(Ordering::Relaxed)
}

/// Which window an event-driven notice (toast, dialog parent) belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NoticeHost {
    Settings,
    Main,
}

/// The settings window is hidden most of the time, so a notice caused by a
/// daemon event goes to the main window unless the user is working in the
/// settings window. With both hidden (tray only) it goes to the main window,
/// which is the window the tray brings back; dialogs are then presented on
/// their own, as before the settings window was split off.
pub(crate) fn pick_notice_host(
    settings_visible: bool,
    main_visible: bool,
    settings_active: bool,
) -> NoticeHost {
    if settings_visible && (!main_visible || settings_active) {
        NoticeHost::Settings
    } else {
        NoticeHost::Main
    }
}

glib::wrapper! {
    pub struct Window(ObjectSubclass<imp::Window>)
        @extends adw::ApplicationWindow, gtk::Window, gtk::Widget,
        @implements gio::ActionGroup, gio::ActionMap, gtk::Accessible, gtk::Buildable,
                    gtk::ConstraintTarget, gtk::Native, gtk::Root, gtk::ShortcutManager;
}

/// Entries of the language list: following the system, then the languages
/// this computer has fonts for. The `current` choice is always there, as the
/// list cannot show that nothing is selected.
fn language_choices(usable: impl Fn(Language) -> bool, current: Choice) -> Vec<Choice> {
    let languages = Language::ALL
        .into_iter()
        .filter(|l| usable(*l) || current == Choice::Fixed(*l));
    std::iter::once(Choice::System)
        .chain(languages.map(Choice::Fixed))
        .collect()
}

fn language_position(choices: &[Choice], choice: Choice) -> Option<u32> {
    let index = choices.iter().position(|c| *c == choice)?;
    u32::try_from(index).ok()
}

fn language_at(choices: &[Choice], position: u32) -> Option<Choice> {
    choices.get(usize::try_from(position).ok()?).copied()
}

impl Window {
    pub(super) fn new(app: &adw::Application, conn: FrontendRequestWriter) -> Self {
        let window: Self = Object::builder().property("application", app).build();
        window
            .imp()
            .frontend_request_writer
            .borrow_mut()
            .replace(conn);
        window
    }

    /// Let notices fall back to `main_window` while this window is hidden.
    pub(super) fn set_main_window(&self, main_window: &crate::main_window::MainWindow) {
        self.imp().main_window.set(Some(main_window));
    }

    fn notice_host(&self) -> NoticeHost {
        let main = self.imp().main_window.upgrade();
        pick_notice_host(
            self.is_visible(),
            main.as_ref().is_some_and(|m| m.is_visible()),
            self.is_active(),
        )
    }

    /// Window that dialogs opened by daemon events attach to.
    fn dialog_parent(&self) -> gtk::Window {
        match (self.notice_host(), self.imp().main_window.upgrade()) {
            (NoticeHost::Main, Some(main)) => main.upcast(),
            _ => self.clone().upcast(),
        }
    }

    fn clients(&self) -> gio::ListStore {
        self.imp()
            .clients
            .borrow()
            .clone()
            .expect("Could not get clients")
    }

    fn authorized(&self) -> gio::ListStore {
        self.imp()
            .authorized
            .borrow()
            .clone()
            .expect("Could not get authorized")
    }

    fn client_by_idx(&self, idx: u32) -> Option<ClientObject> {
        self.clients().item(idx).map(|o| o.downcast().unwrap())
    }

    fn authorized_by_idx(&self, idx: u32) -> Option<KeyObject> {
        self.authorized().item(idx).map(|o| o.downcast().unwrap())
    }

    fn row_by_idx(&self, idx: i32) -> Option<ClientRow> {
        self.imp()
            .client_list
            .get()
            .row_at_index(idx)
            .map(|o| o.downcast().expect("expected ClientRow"))
    }

    fn setup_authorized(&self) {
        let store = gio::ListStore::new::<KeyObject>();
        self.imp().authorized.replace(Some(store));
        let selection_model = NoSelection::new(Some(self.authorized()));
        self.imp().authorized_list.bind_model(
            Some(&selection_model),
            clone!(
                #[weak(rename_to = window)]
                self,
                #[upgrade_or_panic]
                move |obj| {
                    let key_obj = obj.downcast_ref().expect("object of type `KeyObject`");
                    let row = window.create_key_row(key_obj);
                    row.connect_closure(
                        "request-delete",
                        false,
                        closure_local!(
                            #[strong]
                            window,
                            move |row: KeyRow| {
                                if let Some(key_obj) = window.authorized_by_idx(row.index() as u32)
                                {
                                    window.request_fingerprint_remove(key_obj.get_fingerprint());
                                }
                            }
                        ),
                    );
                    row.connect_closure(
                        "request-natural-scroll-change",
                        false,
                        closure_local!(
                            #[strong]
                            window,
                            move |row: KeyRow, natural_scroll: bool| {
                                if let Some(key_obj) = window.authorized_by_idx(row.index() as u32)
                                {
                                    window.request(FrontendRequest::SetIncomingPeerNaturalScroll(
                                        key_obj.get_fingerprint(),
                                        natural_scroll,
                                    ));
                                }
                            }
                        ),
                    );
                    row.connect_closure(
                        "request-sensitivity-change",
                        false,
                        closure_local!(
                            #[strong]
                            window,
                            move |row: KeyRow, sensitivity: f64| {
                                if let Some(key_obj) = window.authorized_by_idx(row.index() as u32)
                                {
                                    window.request(FrontendRequest::SetIncomingPeerSensitivity(
                                        key_obj.get_fingerprint(),
                                        sensitivity,
                                    ));
                                }
                            }
                        ),
                    );
                    row.connect_closure(
                        "request-clipboard-send-change",
                        false,
                        closure_local!(
                            #[strong]
                            window,
                            move |row: KeyRow, clipboard_send: bool| {
                                if let Some(key_obj) = window.authorized_by_idx(row.index() as u32)
                                {
                                    window.request(FrontendRequest::SetIncomingPeerClipboardSend(
                                        key_obj.get_fingerprint(),
                                        clipboard_send,
                                    ));
                                }
                            }
                        ),
                    );
                    row.connect_closure(
                        "request-clipboard-receive-change",
                        false,
                        closure_local!(
                            #[strong]
                            window,
                            move |row: KeyRow, clipboard_receive: bool| {
                                if let Some(key_obj) = window.authorized_by_idx(row.index() as u32)
                                {
                                    window.request(
                                        FrontendRequest::SetIncomingPeerClipboardReceive(
                                            key_obj.get_fingerprint(),
                                            clipboard_receive,
                                        ),
                                    );
                                }
                            }
                        ),
                    );
                    row.connect_closure(
                        "request-file-send-change",
                        false,
                        closure_local!(
                            #[strong]
                            window,
                            move |row: KeyRow, file_send: bool| {
                                if let Some(key_obj) = window.authorized_by_idx(row.index() as u32)
                                {
                                    window.request_incoming_peer_file_send(
                                        key_obj.get_fingerprint(),
                                        file_send,
                                    );
                                }
                            }
                        ),
                    );
                    row.connect_closure(
                        "request-file-receive-change",
                        false,
                        closure_local!(
                            #[strong]
                            window,
                            move |row: KeyRow, file_receive: bool| {
                                if let Some(key_obj) = window.authorized_by_idx(row.index() as u32)
                                {
                                    window.request_incoming_peer_file_receive(
                                        key_obj.get_fingerprint(),
                                        file_receive,
                                    );
                                }
                            }
                        ),
                    );
                    row.upcast()
                }
            ),
        )
    }

    fn setup_clients(&self) {
        let model = gio::ListStore::new::<ClientObject>();
        self.imp().clients.replace(Some(model));

        let selection_model = NoSelection::new(Some(self.clients()));
        self.imp().client_list.bind_model(
            Some(&selection_model),
            clone!(
                #[weak(rename_to = window)]
                self,
                #[upgrade_or_panic]
                move |obj| {
                    let client_object = obj
                        .downcast_ref()
                        .expect("Expected object of type `ClientObject`.");
                    let row = window.create_client_row(client_object);
                    row.connect_closure(
                        "request-hostname-change",
                        false,
                        closure_local!(
                            #[strong]
                            window,
                            move |row: ClientRow, hostname: String| {
                                log::debug!("request-hostname-change");
                                if let Some(client) = window.client_by_idx(row.index() as u32) {
                                    let hostname = Some(hostname).filter(|s| !s.is_empty());
                                    /* changed in response to FrontendEvent
                                     * -> do not request additional update */
                                    window.request(FrontendRequest::UpdateHostname(
                                        client.handle(),
                                        hostname,
                                    ));
                                }
                            }
                        ),
                    );
                    row.connect_closure(
                        "request-port-change",
                        false,
                        closure_local!(
                            #[strong]
                            window,
                            move |row: ClientRow, port: u32| {
                                if let Some(client) = window.client_by_idx(row.index() as u32) {
                                    window.request(FrontendRequest::UpdatePort(
                                        client.handle(),
                                        port as u16,
                                    ));
                                }
                            }
                        ),
                    );
                    row.connect_closure(
                        "request-activate",
                        false,
                        closure_local!(
                            #[strong]
                            window,
                            move |row: ClientRow, active: bool| {
                                if let Some(client) = window.client_by_idx(row.index() as u32) {
                                    log::debug!(
                                        "request: {} client",
                                        if active { "activating" } else { "deactivating" }
                                    );
                                    window.request(FrontendRequest::Activate(
                                        client.handle(),
                                        active,
                                    ));
                                }
                            }
                        ),
                    );
                    row.connect_closure(
                        "request-delete",
                        false,
                        closure_local!(
                            #[strong]
                            window,
                            move |row: ClientRow| {
                                if let Some(client) = window.client_by_idx(row.index() as u32) {
                                    window.request(FrontendRequest::Delete(client.handle()));
                                }
                            }
                        ),
                    );
                    row.connect_closure(
                        "request-dns",
                        false,
                        closure_local!(
                            #[strong]
                            window,
                            move |row: ClientRow| {
                                if let Some(client) = window.client_by_idx(row.index() as u32) {
                                    window.request(FrontendRequest::ResolveDns(
                                        client.get_data().handle,
                                    ));
                                }
                            }
                        ),
                    );
                    row.connect_closure(
                        "request-position-change",
                        false,
                        closure_local!(
                            #[strong]
                            window,
                            move |row: ClientRow, pos_idx: u32| {
                                if let Some(client) = window.client_by_idx(row.index() as u32) {
                                    let position = match pos_idx {
                                        0 => Position::Left,
                                        1 => Position::Right,
                                        2 => Position::Top,
                                        _ => Position::Bottom,
                                    };
                                    window.request(FrontendRequest::UpdatePosition(
                                        client.handle(),
                                        position,
                                    ));
                                }
                            }
                        ),
                    );
                    row.connect_closure(
                        "request-clipboard-send-change",
                        false,
                        closure_local!(
                            #[strong]
                            window,
                            move |row: ClientRow, clipboard_send: bool| {
                                if let Some(client) = window.client_by_idx(row.index() as u32) {
                                    window.request(FrontendRequest::SetClientClipboardSend(
                                        client.handle(),
                                        clipboard_send,
                                    ));
                                }
                            }
                        ),
                    );
                    row.connect_closure(
                        "request-clipboard-receive-change",
                        false,
                        closure_local!(
                            #[strong]
                            window,
                            move |row: ClientRow, clipboard_receive: bool| {
                                if let Some(client) = window.client_by_idx(row.index() as u32) {
                                    window.request(FrontendRequest::SetClientClipboardReceive(
                                        client.handle(),
                                        clipboard_receive,
                                    ));
                                }
                            }
                        ),
                    );
                    row.connect_closure(
                        "request-file-send-change",
                        false,
                        closure_local!(
                            #[strong]
                            window,
                            move |row: ClientRow, file_send: bool| {
                                if let Some(client) = window.client_by_idx(row.index() as u32) {
                                    window.request_client_file_send(client.handle(), file_send);
                                }
                            }
                        ),
                    );
                    row.connect_closure(
                        "request-file-receive-change",
                        false,
                        closure_local!(
                            #[strong]
                            window,
                            move |row: ClientRow, file_receive: bool| {
                                if let Some(client) = window.client_by_idx(row.index() as u32) {
                                    window
                                        .request_client_file_receive(client.handle(), file_receive);
                                }
                            }
                        ),
                    );
                    row.connect_closure(
                        "request-command-as-ctrl-change",
                        false,
                        closure_local!(
                            #[strong]
                            window,
                            move |row: ClientRow, command_as_ctrl: bool| {
                                if let Some(client) = window.client_by_idx(row.index() as u32) {
                                    window.request(FrontendRequest::SetClientCommandAsCtrl(
                                        client.handle(),
                                        command_as_ctrl,
                                    ));
                                }
                            }
                        ),
                    );
                    row.connect_closure(
                        "request-require-crossing-modifier-change",
                        false,
                        closure_local!(
                            #[strong]
                            window,
                            move |row: ClientRow, required: bool| {
                                if let Some(client) = window.client_by_idx(row.index() as u32) {
                                    window.request(
                                        FrontendRequest::SetClientRequireCrossingModifier(
                                            client.handle(),
                                            required,
                                        ),
                                    );
                                }
                            }
                        ),
                    );
                    row.connect_closure(
                        "request-crossing-modifier-change",
                        false,
                        closure_local!(
                            #[strong]
                            window,
                            move |row: ClientRow, modifier_index: u32| {
                                let Some(client) = window.client_by_idx(row.index() as u32) else {
                                    return;
                                };
                                let modifier = crate::client_object::crossing_modifier_from_index(
                                    modifier_index,
                                );
                                window.request(FrontendRequest::SetClientCrossingModifier(
                                    client.handle(),
                                    modifier,
                                ));
                            }
                        ),
                    );
                    row.connect_closure(
                        "request-connection-choice",
                        false,
                        closure_local!(
                            #[strong]
                            window,
                            move |row: ClientRow, choice: String| {
                                let Some(client) = window.client_by_idx(row.index() as u32) else {
                                    return;
                                };
                                let handle = client.handle();
                                // "auto"/"fastest" set the base policy;
                                // anything else is a numeric IP to pin on
                                // the current network (never a hostname).
                                let request = match choice.as_str() {
                                    "auto" => FrontendRequest::SetConnectionMode(
                                        handle,
                                        ConnectionMode::Auto,
                                    ),
                                    "fastest" => FrontendRequest::SetConnectionMode(
                                        handle,
                                        ConnectionMode::Fastest,
                                    ),
                                    ip => match ip.parse::<std::net::IpAddr>() {
                                        Ok(addr) => FrontendRequest::SetNetworkLock(handle, addr),
                                        Err(e) => {
                                            log::warn!("ignoring invalid lock address {ip:?}: {e}");
                                            return;
                                        }
                                    },
                                };
                                window.request(request);
                            }
                        ),
                    );
                    row.upcast()
                }
            ),
        );
    }

    /// Texts without variables; they follow the language by themselves.
    fn bind_texts(&self) {
        let imp = self.imp();
        i18n::bind(self, "title", "settings-open");

        i18n::bind(
            &*imp.capture_emulation_group,
            "title",
            "settings-capture-status-title",
        );
        i18n::bind(
            &*imp.capture_status_row,
            "title",
            "settings-capture-disabled-title",
        );
        i18n::bind(
            &*imp.capture_status_row,
            "subtitle",
            "settings-capture-disabled-hint",
        );
        i18n::bind(&*imp.input_capture_content, "label", "settings-reenable");
        i18n::bind(
            &*imp.emulation_status_row,
            "title",
            "settings-emulation-disabled-title",
        );
        i18n::bind(
            &*imp.emulation_status_row,
            "subtitle",
            "settings-emulation-disabled-hint",
        );
        i18n::bind(&*imp.input_emulation_content, "label", "settings-reenable");

        i18n::bind(&*imp.general_group, "title", "settings-general-title");
        i18n::bind(&*imp.language_row, "title", "language-title");
        i18n::bind(
            &*imp.hostname_port_row,
            "title",
            "settings-hostname-port-title",
        );
        i18n::bind(&*imp.fingerprint_row, "title", "settings-fingerprint-title");
        i18n::bind(
            &*imp.launch_at_login_row,
            "title",
            "settings-launch-at-login",
        );
        i18n::bind(
            &*imp.launch_at_login_row,
            "subtitle",
            "settings-launch-at-login-hint",
        );

        i18n::bind(
            &*imp.auto_release_group,
            "title",
            "settings-auto-release-title",
        );
        i18n::bind(
            &*imp.auto_release_group,
            "description",
            "settings-auto-release-hint",
        );
        i18n::bind(
            &*imp.release_threshold_row,
            "title",
            "settings-release-threshold-title",
        );
        i18n::bind(
            &*imp.release_threshold_row,
            "subtitle",
            "settings-release-threshold-hint",
        );

        i18n::bind(&*imp.outgoing_group, "title", "settings-outgoing-title");
        i18n::bind(&*imp.add_client_content, "label", "settings-add");
        i18n::bind(
            &*imp.client_placeholder,
            "title",
            "settings-no-connections-title",
        );
        i18n::bind(
            &*imp.client_placeholder,
            "subtitle",
            "settings-no-connections-hint",
        );

        i18n::bind(&*imp.incoming_group, "title", "settings-incoming-title");
        i18n::bind(&*imp.authorize_content, "label", "settings-authorize");
        i18n::bind(
            &*imp.ask_before_join_row,
            "title",
            "settings-ask-before-join",
        );
        i18n::bind(
            &*imp.ask_before_join_row,
            "subtitle",
            "settings-ask-before-join-hint",
        );
        i18n::bind(
            &*imp.authorized_placeholder,
            "title",
            "settings-no-devices-title",
        );
        i18n::bind(
            &*imp.authorized_placeholder,
            "subtitle",
            "settings-no-devices-hint",
        );

        i18n::bind(&*imp.discovery_group, "title", "settings-discovery-title");
        i18n::bind(
            &*imp.discovery_group,
            "description",
            "settings-discovery-hint",
        );
        i18n::bind(&*imp.mdns_discovery_row, "title", "settings-mdns-title");
        i18n::bind(&*imp.mdns_discovery_row, "subtitle", "settings-mdns-hint");

        i18n::bind(
            &*imp.clipboard_privacy_group,
            "title",
            "settings-clipboard-privacy-title",
        );
        i18n::bind(
            &*imp.clipboard_privacy_group,
            "description",
            "settings-clipboard-privacy-hint",
        );
        i18n::bind(
            &*imp.clipboard_privacy_row,
            "title",
            "settings-suppressed-apps",
        );
        i18n::bind(&*imp.clipboard_privacy_button, "label", "settings-manage");

        i18n::bind(&*imp.shortcut_group, "title", "shortcut-title");
        i18n::bind(&*imp.shortcut_group, "description", "shortcut-hint");
        i18n::bind(
            &*imp.release_shortcut_row,
            "title",
            "shortcut-release-title",
        );
        i18n::bind(
            &*imp.release_shortcut_row,
            "subtitle",
            "shortcut-release-hint",
        );
        i18n::bind(
            &*imp.release_shortcut_button,
            "tooltip-text",
            "shortcut-button-tooltip",
        );

        i18n::bind(&*imp.about_group, "title", "settings-about-title");
        i18n::bind(&*imp.about_version_row, "title", "settings-version-title");
        i18n::bind(
            &*imp.about_copy_button,
            "tooltip-text",
            "settings-copy-version-tooltip",
        );
        i18n::bind(&*imp.update_check_row, "title", "update-check-title");
        i18n::bind(&*imp.update_check_button, "label", "update-check-button");
        i18n::bind(&*imp.update_view_button, "label", "update-view");
        i18n::bind(&*imp.update_auto_row, "title", "update-auto-title");
        i18n::bind(&*imp.update_auto_row, "subtitle", "update-auto-hint");
        i18n::bind(&*imp.about_build_row, "title", "settings-built-title");
        i18n::bind(&*imp.about_source_row, "title", "settings-source-title");
    }

    /// Texts with variables, or that need more than setting a property.
    fn refresh_texts(&self) {
        let imp = self.imp();
        // The label only has markup until it shows the actual name.
        if imp.hostname_label.uses_markup() {
            imp.hostname_label.set_markup(&format!(
                "<span font_style=\"italic\" font_weight=\"light\" foreground=\"darkgrey\">{}</span>",
                glib::markup_escape_text(&tr!("settings-hostname-unknown"))
            ));
        }

        self.show_release_threshold(imp.release_threshold.get());
        let scale = &imp.release_threshold_scale;
        scale.clear_marks();
        let off = glib::markup_escape_text(&tr!("settings-threshold-off"));
        scale.add_mark(0.0, gtk::PositionType::Bottom, Some(off.as_str()));
        for value in [50, 100, 200, 500] {
            scale.add_mark(
                value.into(),
                gtk::PositionType::Bottom,
                Some(&value.to_string()),
            );
        }

        self.show_suppressed_apps_count();
        self.refresh_update();

        if let Some(info) = crate::build_info() {
            let version = tr!(
                "settings-version-value",
                version = info.version,
                commit = crate::local_commit_str()
            );
            imp.about_version_row
                .set_subtitle(&glib::markup_escape_text(&version));
        }
    }

    fn setup_language_row(&self) {
        let imp = self.imp();
        imp.language_row.set_model(Some(&gtk::StringList::new(&[])));
        self.sync_language_row();
        let handler = imp.language_row.connect_selected_notify(clone!(
            #[weak(rename_to = window)]
            self,
            move |row| {
                let picked = language_at(&window.imp().language_choices.borrow(), row.selected());
                // Replacing the entries while the user's pick is still being
                // handled can notify once more after the handler is unblocked.
                if let Some(choice) = picked.filter(|c| *c != roamkey_i18n::choice()) {
                    crate::request_ui_language(&window, choice);
                }
            }
        ));
        imp.language_handler.replace(Some(handler));
        // The choice can change without the language, for example from
        // "Same as System" to the system's language in the configuration
        // file, which `connect_changed` does not report.
        self.connect_is_active_notify(|window| window.sync_language_row());
    }

    /// Bring the language list up to date and show the current choice,
    /// without sending `SetUiLanguage`.
    pub(super) fn sync_language_row(&self) {
        let imp = self.imp();
        let row = &imp.language_row;
        let Some(list) = row.model().and_downcast::<gtk::StringList>() else {
            return;
        };
        let current = roamkey_i18n::choice();
        let choices = language_choices(i18n::usable, current);
        let position = language_position(&choices, current);
        let names: Vec<String> = choices
            .iter()
            .map(|choice| match choice {
                Choice::System => tr!("language-follow-system"),
                Choice::Fixed(lang) if i18n::usable(*lang) => lang.autonym().to_owned(),
                // Without a font its own name would be unreadable.
                Choice::Fixed(lang) => lang.english_name().to_owned(),
            })
            .collect();

        let handler = imp.language_handler.borrow();
        if let Some(id) = handler.as_ref() {
            row.block_signal(id);
        }
        imp.language_choices.replace(choices);
        let shown = (0..list.n_items()).filter_map(|i| list.string(i));
        if !shown.eq(names.iter().map(String::as_str)) {
            let names: Vec<&str> = names.iter().map(String::as_str).collect();
            list.splice(0, list.n_items(), &names);
        }
        if let Some(position) = position {
            row.set_selected(position);
        }
        if let Some(id) = handler.as_ref() {
            row.unblock_signal(id);
        }
    }

    fn setup_icon(&self) {
        self.set_icon_name(Some("com.roamkey.RoamKey"));
    }

    /// workaround for a bug in libadwaita that shows an ugly line beneath
    /// the last element if a placeholder is set.
    /// https://gitlab.gnome.org/GNOME/gtk/-/merge_requests/6308
    fn update_placeholder_visibility(&self) {
        let visible = self.clients().n_items() == 0;
        let placeholder = self.imp().client_placeholder.get();
        self.imp().client_list.set_placeholder(match visible {
            true => Some(&placeholder),
            false => None,
        });
    }

    fn update_auth_placeholder_visibility(&self) {
        let visible = self.authorized().n_items() == 0;
        let placeholder = self.imp().authorized_placeholder.get();
        self.imp().authorized_list.set_placeholder(match visible {
            true => Some(&placeholder),
            false => None,
        });
    }

    fn create_client_row(&self, client_object: &ClientObject) -> ClientRow {
        let row = ClientRow::new(client_object);
        row.bind(client_object);
        row
    }

    fn create_key_row(&self, key_object: &KeyObject) -> KeyRow {
        let row = KeyRow::new();
        row.bind(key_object);
        row
    }

    pub(super) fn new_client(
        &self,
        handle: ClientHandle,
        client: ClientConfig,
        state: ClientState,
    ) {
        let client = ClientObject::new(handle, client, state.clone());
        self.clients().append(&client);
        self.update_placeholder_visibility();
        self.update_dns_state(handle, !state.ips.is_empty());
    }

    pub(super) fn update_client_list(
        &self,
        clients: Vec<(ClientHandle, ClientConfig, ClientState)>,
    ) {
        for (handle, client, state) in clients {
            if self.client_idx(handle).is_some() {
                self.update_client_config(handle, client);
                self.update_client_state(handle, state);
            } else {
                self.new_client(handle, client, state);
            }
        }
    }

    pub(super) fn update_port(&self, port: u16, msg: Option<String>) {
        if let Some(msg) = msg {
            self.show_toast(&tr!("settings-port-failed", detail = msg));
        }
        self.imp().set_port(port);
    }

    fn client_idx(&self, handle: ClientHandle) -> Option<usize> {
        self.clients()
            .iter::<ClientObject>()
            .position(|c| c.ok().map(|c| c.handle() == handle).unwrap_or_default())
    }

    pub(super) fn delete_client(&self, handle: ClientHandle) {
        let Some(idx) = self.client_idx(handle) else {
            log::warn!("could not find client with handle {handle}");
            return;
        };

        self.clients().remove(idx as u32);
        if self.clients().n_items() == 0 {
            self.update_placeholder_visibility();
        }
    }

    pub(super) fn update_client_config(&self, handle: ClientHandle, client: ClientConfig) {
        let Some(row) = self.row_for_handle(handle) else {
            log::warn!("could not find row for handle {handle}");
            return;
        };
        row.set_hostname(client.hostname);
        row.set_port(client.port);
        row.set_position(client.pos);
        row.set_clipboard_send(client.clipboard_send);
        row.set_clipboard_receive(client.clipboard_receive);
        row.set_file_send(client.file_send);
        row.set_file_receive(client.file_receive);
        row.set_command_as_ctrl(client.command_as_ctrl);
        row.set_crossing_modifier(client.require_crossing_modifier, client.crossing_modifier);
        if let Some(client_object) = self.client_object_for_handle(handle) {
            client_object.set_mode(client.mode);
            row.refresh_addresses(&client_object);
        }
    }

    pub(super) fn update_client_state(&self, handle: ClientHandle, state: ClientState) {
        let Some(row) = self.row_for_handle(handle) else {
            log::warn!("could not find row for handle {handle}");
            return;
        };
        let Some(client_object) = self.client_object_for_handle(handle) else {
            log::warn!("could not find row for handle {handle}");
            return;
        };

        /* activation state */
        row.set_active(state.active);

        /* dns state */
        client_object.set_resolving(state.resolving);

        self.update_dns_state(handle, !state.ips.is_empty());

        /* candidate addresses + per-address latency + interface kinds
         * and the current-network lock (drive the connection-address
         * dropdown). Build before `state.ips` is consumed below. */
        client_object.set_addresses(crate::client_object::address_entries(&state));
        client_object.set_active_lock(state.active_lock.map(|ip| ip.to_string()));

        let ips = state
            .ips
            .into_iter()
            .map(|ip| ip.to_string())
            .collect::<Vec<_>>();
        client_object.set_ips(ips);

        /* peer build version (drives the version-match indicator) */
        client_object.set_property(
            "peer-commit",
            crate::client_object::peer_commit_to_string(state.peer_commit),
        );
        row.refresh_version_status();
        row.refresh_addresses(&client_object);

        /* peer file-transfer support (S03) */
        client_object.set_file_transfer_support(crate::client_object::file_support_to_u32(
            state.file_transfer_supported,
        ));
        row.refresh_file_gate();
    }

    /// `FrontendEvent::LocalFileTransfer`: remember whether this computer
    /// can transfer files and refresh the note / sensitivity of every
    /// row's file switches.
    pub(super) fn set_local_file_transfer(&self, supported: bool) {
        LOCAL_FILE_TRANSFER_SUPPORTED.store(supported, Ordering::Relaxed);
        for idx in 0..self.clients().n_items() {
            if let Some(row) = self.row_by_idx(idx as i32) {
                row.refresh_file_gate();
            }
        }
        for idx in 0..self.authorized().n_items() {
            let key_obj = self.authorized_by_idx(idx);
            let row = self
                .imp()
                .authorized_list
                .row_at_index(idx as i32)
                .and_then(|r| r.downcast::<KeyRow>().ok());
            if let (Some(key_obj), Some(row)) = (key_obj, row) {
                row.refresh_file_gate(&key_obj);
            }
        }
    }

    /// `FrontendEvent::IncomingPeerFileTransfer`: record whether the peer
    /// with `fingerprint` supports file transfer (`None` = unknown). The
    /// row follows through the object's property notification.
    pub(super) fn set_incoming_peer_file_transfer(
        &self,
        fingerprint: &str,
        supported: Option<bool>,
    ) {
        let authorized = self.authorized();
        for idx in 0..authorized.n_items() {
            let Some(key_obj) = self.authorized_by_idx(idx) else {
                continue;
            };
            if key_obj.get_fingerprint() == fingerprint {
                key_obj.set_file_transfer_support(crate::client_object::file_support_to_u32(
                    supported,
                ));
                return;
            }
        }
        log::debug!("file transfer support for unknown incoming peer {fingerprint}");
    }

    /// `FrontendEvent::FileTransferNotice`: tell the user why files
    /// didn't go through (X07 / X08).
    pub(super) fn show_file_transfer_notice(&self, notice: roamkey_ipc::FileTransferNotice) {
        self.show_toast_markup(&file_transfer_notice_markup(&notice));
    }

    pub(super) fn request_client_file_send(&self, handle: ClientHandle, value: bool) {
        self.request(FrontendRequest::SetClientFileSend(handle, value));
    }

    pub(super) fn request_client_file_receive(&self, handle: ClientHandle, value: bool) {
        self.request(FrontendRequest::SetClientFileReceive(handle, value));
    }

    pub(super) fn request_incoming_peer_file_send(&self, fingerprint: String, value: bool) {
        self.request(FrontendRequest::SetIncomingPeerFileSend(fingerprint, value));
    }

    pub(super) fn request_incoming_peer_file_receive(&self, fingerprint: String, value: bool) {
        self.request(FrontendRequest::SetIncomingPeerFileReceive(
            fingerprint,
            value,
        ));
    }

    /// Send `SetLaunchAtLogin`; called by the "Launch at login" switch in the
    /// General group of `window.ui`.
    pub(super) fn request_launch_at_login(&self, enabled: bool) {
        self.request(FrontendRequest::SetLaunchAtLogin(enabled));
    }

    fn client_object_for_handle(&self, handle: ClientHandle) -> Option<ClientObject> {
        self.client_idx(handle)
            .and_then(|i| self.client_by_idx(i as u32))
    }

    fn row_for_handle(&self, handle: ClientHandle) -> Option<ClientRow> {
        self.client_idx(handle)
            .and_then(|i| self.row_by_idx(i as i32))
    }

    fn update_dns_state(&self, handle: ClientHandle, resolved: bool) {
        if let Some(client_row) = self.row_for_handle(handle) {
            client_row.set_dns_state(resolved);
        }
    }

    fn request_port_change(&self) {
        let port = self
            .imp()
            .port_entry
            .get()
            .text()
            .as_str()
            .parse::<u16>()
            .unwrap_or(DEFAULT_PORT);
        self.request(FrontendRequest::ChangePort(port));
    }

    fn request_capture(&self) {
        self.request(FrontendRequest::EnableCapture);
    }

    fn request_emulation(&self) {
        self.request(FrontendRequest::EnableEmulation);
    }

    fn request_client_create(&self) {
        self.request(FrontendRequest::Create);
    }

    pub(super) fn request_release_threshold(&self, threshold: u32) {
        self.request(FrontendRequest::SetReleaseThreshold(threshold));
    }

    pub(super) fn request_release_bind(&self, chord: Vec<roamkey_ipc::scancode::Linux>) {
        self.request(FrontendRequest::SetReleaseBind(chord));
    }

    /// Update the release-shortcut chip in response to a daemon
    /// `ReleaseBind` event (initial Sync or post-set echo).
    pub(super) fn set_release_bind(&self, chord: Vec<roamkey_ipc::scancode::Linux>) {
        if let Some(handle) = self.imp().release_shortcut_handle.borrow().as_ref() {
            handle.set_chord(chord);
        }
    }

    pub(super) fn request_mdns_discovery(&self, enabled: bool) {
        self.request(FrontendRequest::SetMdnsDiscovery(enabled));
    }

    /// Forward the daemon's running-apps snapshot to the modal (if
    /// it's been created). No-op when the user hasn't opened the
    /// privacy window yet, since the picker is built lazily.
    pub(super) fn set_running_apps(&self, apps: Vec<roamkey_ipc::RunningApp>) {
        if let Some(window) = self.imp().clipboard_privacy_window.borrow().as_ref() {
            window.set_running_apps(apps);
        }
    }

    /// Replace the cached suppression list (host-OS strings) and
    /// update both the main-window subtitle and the modal (if
    /// open).
    pub(super) fn set_suppressed_apps(&self, apps: Vec<String>) {
        let imp = self.imp();
        imp.suppressed_apps.replace(apps.clone());
        self.show_suppressed_apps_count();
        if let Some(window) = imp.clipboard_privacy_window.borrow().as_ref() {
            window.set_apps(apps);
        }
    }

    fn show_suppressed_apps_count(&self) {
        let imp = self.imp();
        let n = imp.suppressed_apps.borrow().len();
        imp.clipboard_privacy_row
            .set_subtitle(&glib::markup_escape_text(&tr!(
                "settings-apps-count",
                n = n
            )));
    }

    /// Show (or re-present) the clipboard-privacy modal, populating
    /// it with the current suppression list. The modal is created
    /// on first open and reused thereafter so the user's in-progress
    /// edits aren't blown away by the every-toggle
    /// SuppressedAppsUpdated round-trip.
    pub(super) fn open_clipboard_privacy_window(&self) {
        let imp = self.imp();
        if imp.clipboard_privacy_window.borrow().is_none() {
            let window = ClipboardPrivacyWindow::new();
            window.set_transient_for(Some(self));
            // Match the parent-relative sizing the other dialogs use.
            let parent_w = self.width();
            if parent_w > 0 {
                let popup_w = (parent_w - 40).clamp(280, 700);
                window.set_default_width(popup_w);
            }
            window.connect_closure(
                "request-add",
                false,
                closure_local!(
                    #[strong(rename_to = parent)]
                    self,
                    move |_w: ClipboardPrivacyWindow, value: String| {
                        parent.request(FrontendRequest::AddSuppressedApp(value));
                    }
                ),
            );
            window.connect_closure(
                "request-remove",
                false,
                closure_local!(
                    #[strong(rename_to = parent)]
                    self,
                    move |_w: ClipboardPrivacyWindow, value: String| {
                        parent.request(FrontendRequest::RemoveSuppressedApp(value));
                    }
                ),
            );
            window.set_apps(imp.suppressed_apps.borrow().clone());
            // The daemon (a forked LSUIElement child) can't see
            // other apps via NSWorkspace / NSRunningApplication —
            // those APIs are scoped to the caller's loginwindow
            // session and the daemon doesn't fully inherit one.
            // The GUI process IS Aqua-attached, so we enumerate
            // here and skip the IPC roundtrip entirely.
            window.set_running_apps(input_capture::frontmost_app::list_running_apps());
            // Auto-refresh every 5s while the modal is visible so
            // launches/quits surface eventually without thrashing
            // the main thread (each refresh re-encodes ~30 PNG
            // icons). Skip refresh while the picker's popover is
            // open so the user's selection / search doesn't
            // disappear mid-interaction. Timer self-detaches when
            // the window is dropped.
            let window_weak = window.downgrade();
            glib::source::timeout_add_local(std::time::Duration::from_secs(5), move || {
                let Some(window) = window_weak.upgrade() else {
                    return glib::ControlFlow::Break;
                };
                if !window.is_visible() {
                    return glib::ControlFlow::Continue;
                }
                if window.picker_is_open() {
                    return glib::ControlFlow::Continue;
                }
                window.set_running_apps(input_capture::frontmost_app::list_running_apps());
                glib::ControlFlow::Continue
            });
            imp.clipboard_privacy_window.replace(Some(window));
        } else if let Some(window) = imp.clipboard_privacy_window.borrow().as_ref() {
            // Refresh both the suppressed-apps list and the
            // running-apps picker in case they changed while the
            // modal was hidden.
            window.set_apps(imp.suppressed_apps.borrow().clone());
            window.set_running_apps(input_capture::frontmost_app::list_running_apps());
        }
        if let Some(window) = imp.clipboard_privacy_window.borrow().as_ref() {
            window.present();
        }
    }

    fn open_fingerprint_dialog(&self, fp: Option<String>) {
        let parent = self.dialog_parent();
        let window = FingerprintWindow::new(fp);
        window.set_transient_for(Some(&parent));
        // Size the popup 40 px narrower than the parent so it stays
        // fully visible when the parent has been tiled into a narrow
        // split (Hyprland and similar). Falls back to the XML default
        // (460 px) when the parent's allocated width isn't yet known
        // and clamps to the XML width-request floor.
        let parent_w = parent.width();
        if parent_w > 0 {
            let popup_w = (parent_w - 40).clamp(280, 460);
            window.set_default_width(popup_w);
        }
        window.connect_closure(
            "confirm-clicked",
            false,
            closure_local!(
                #[strong(rename_to = parent)]
                self,
                move |w: FingerprintWindow, desc: String, fp: String| {
                    parent.request_fingerprint_add(desc, fp);
                    w.close();
                }
            ),
        );
        window.present();
    }

    fn request_fingerprint_add(&self, desc: String, fp: String) {
        self.request(FrontendRequest::AuthorizeKey(desc, fp));
    }

    fn request_fingerprint_remove(&self, fp: String) {
        self.request(FrontendRequest::RemoveAuthorizedKey(fp));
    }

    pub(super) fn request(&self, request: FrontendRequest) {
        let mut requester = self.imp().frontend_request_writer.borrow_mut();
        let requester = requester.as_mut().unwrap();
        if let Err(e) = requester.request(request) {
            log::error!("error sending message: {e}");
        };
    }

    /// Swap in a request writer for a freshly reconnected daemon (the
    /// supervisor in the main binary restarts a crashed daemon), then
    /// ask the new daemon to resync all state into the UI. Called from
    /// the reconnect path in `roamkey_gtk::build_ui`.
    pub(super) fn rebind_frontend(&self, conn: FrontendRequestWriter) {
        self.imp()
            .frontend_request_writer
            .borrow_mut()
            .replace(conn);
        self.request(FrontendRequest::Sync);
    }

    /// Show plain text. `adw::Toast` titles are parsed as Pango markup, so
    /// the text is escaped first and always displays literally.
    pub(super) fn show_toast(&self, msg: &str) {
        self.show_toast_markup(glib::markup_escape_text(msg).as_str());
    }

    /// Show text that is already valid Pango markup (callers must escape
    /// any peer-controlled parts).
    pub(super) fn show_toast_markup(&self, markup: &str) {
        self.add_toast(crate::main_window::wrapping_toast(markup));
    }

    pub(super) fn add_toast(&self, toast: adw::Toast) {
        if self.notice_host() == NoticeHost::Main {
            if let Some(main) = self.imp().main_window.upgrade() {
                main.add_toast(toast);
                return;
            }
        }
        self.imp().toast_overlay.add_toast(toast);
    }

    pub(super) fn set_capture(&self, active: bool) {
        self.imp().capture_active.replace(active);
        self.update_capture_emulation_status();
    }

    pub(super) fn set_emulation(&self, active: bool) {
        self.imp().emulation_active.replace(active);
        self.update_capture_emulation_status();
    }

    /// `FrontendEvent::LaunchAtLogin`: show the daemon's value in the switch
    /// without sending `SetLaunchAtLogin` back.
    pub(super) fn set_launch_at_login(&self, enabled: bool) {
        let imp = self.imp();
        let switch = &imp.launch_at_login_switch;
        let handler = imp.launch_at_login_handler.borrow();
        if let Some(id) = handler.as_ref() {
            switch.block_signal(id);
        }
        switch.set_active(enabled);
        switch.set_state(enabled);
        if let Some(id) = handler.as_ref() {
            switch.unblock_signal(id);
        }
    }

    /// Send `SetRequireJoinConfirm`; called by the "Ask before joining a
    /// host" switch in the Incoming Connections group of `window.ui`.
    pub(super) fn request_require_join_confirm(&self, enabled: bool) {
        self.request(FrontendRequest::SetRequireJoinConfirm(enabled));
    }

    /// `FrontendEvent::RequireJoinConfirm`: show the daemon's value in the
    /// switch without sending `SetRequireJoinConfirm` back.
    pub(super) fn set_require_join_confirm(&self, enabled: bool) {
        let imp = self.imp();
        let switch = &imp.ask_before_join_switch;
        let handler = imp.ask_before_join_handler.borrow();
        if let Some(id) = handler.as_ref() {
            switch.block_signal(id);
        }
        switch.set_active(enabled);
        switch.set_state(enabled);
        if let Some(id) = handler.as_ref() {
            switch.unblock_signal(id);
        }
    }

    /// `FrontendEvent::Update`: the switch and the result of the last look
    /// for a new version, without sending anything back.
    pub(super) fn set_update(&self, view: UpdateView) {
        self.imp().update_view.replace(Some(view));
        self.refresh_update();
    }

    fn refresh_update(&self) {
        let imp = self.imp();
        let view = imp.update_view.borrow();
        let view = view.as_ref().filter(|v| update_card::can_check(v));
        imp.update_check_row.set_visible(view.is_some());
        imp.update_auto_row.set_visible(view.is_some());
        let Some(view) = view else { return };
        let row = update_card::check_row(view);
        imp.update_check_row
            .set_subtitle(&glib::markup_escape_text(&row.result.text()));
        imp.update_check_button.set_sensitive(row.can_check);
        imp.update_view_button.set_visible(row.can_view);
        let switch = &imp.update_auto_switch;
        let handler = imp.update_auto_handler.borrow();
        if let Some(id) = handler.as_ref() {
            switch.block_signal(id);
        }
        switch.set_active(view.auto_check);
        switch.set_state(view.auto_check);
        if let Some(id) = handler.as_ref() {
            switch.unblock_signal(id);
        }
    }

    /// "Check Now": what is found is shown even if the user did not want to
    /// be reminded of it.
    pub(super) fn check_for_update(&self) {
        if let Some(main) = self.imp().main_window.upgrade() {
            main.update_asked();
        }
        self.request(FrontendRequest::CheckForUpdate);
    }

    /// Expand the row of the computer with this connection handle and bring
    /// it into view, for the main window's "Details…". Returns `false` when
    /// the computer is not in the list.
    pub(super) fn expand_client(&self, handle: ClientHandle) -> bool {
        let Some(row) = self.row_for_handle(handle) else {
            return false;
        };
        row.set_expanded(true);
        // Scroll once the window has laid the row out.
        glib::idle_add_local_once(clone!(
            #[weak]
            row,
            move || {
                row.grab_focus();
            }
        ));
        true
    }

    pub(super) fn set_mdns_discovery(&self, enabled: bool) {
        let imp = self.imp();
        let switch = &imp.mdns_discovery_switch;
        let handler = imp.mdns_discovery_handler.borrow();
        if let Some(id) = handler.as_ref() {
            switch.block_signal(id);
        }
        switch.set_active(enabled);
        switch.set_state(enabled);
        if let Some(id) = handler.as_ref() {
            switch.unblock_signal(id);
        }
    }

    pub(super) fn set_release_threshold(&self, threshold: u32) {
        let imp = self.imp();
        // Block the value-changed handler so programmatically setting
        // the slider value (e.g. on Sync from the daemon) doesn't
        // ricochet back as a SetReleaseThreshold request.
        let scale = &imp.release_threshold_scale;
        let handler_id = imp.release_threshold_handler.borrow();
        if let Some(id) = handler_id.as_ref() {
            scale.block_signal(id);
        }
        scale.set_value(threshold as f64);
        if let Some(id) = handler_id.as_ref() {
            scale.unblock_signal(id);
        }
        self.show_release_threshold(threshold);
    }

    /// Show the value next to the slider.
    fn show_release_threshold(&self, threshold: u32) {
        let imp = self.imp();
        imp.release_threshold.set(threshold);
        imp.release_threshold_value.set_label(&if threshold == 0 {
            tr!("settings-threshold-disabled")
        } else {
            tr!("settings-threshold-px", n = threshold)
        });
    }

    #[cfg(target_os = "macos")]
    pub(super) fn refresh_capture_emulation_status(&self) {
        self.update_capture_emulation_status();
    }

    fn update_capture_emulation_status(&self) {
        let capture = self.imp().capture_active.get();
        let emulation = self.imp().emulation_active.get();

        #[cfg(target_os = "macos")]
        {
            // On macOS, capture and emulation share the same TCC gate
            // (Accessibility). Collapse to a single warning row —
            // emulation_status_row stays hidden and capture_status_row
            // doubles as the shared status indicator. Its text and
            // button mutate based on whether we're waiting for AX or
            // waiting for the user to relaunch the app.
            let anything_off = !capture || !emulation;
            self.imp().emulation_status_row.set_visible(false);
            self.imp().capture_status_row.set_visible(anything_off);
            self.imp().capture_emulation_group.set_visible(anything_off);

            if anything_off {
                self.update_macos_warning_row_text();
            }
        }

        #[cfg(not(target_os = "macos"))]
        {
            self.imp().capture_status_row.set_visible(!capture);
            self.imp().emulation_status_row.set_visible(!emulation);
            self.imp()
                .capture_emulation_group
                .set_visible(!capture || !emulation);
        }
    }

    #[cfg(target_os = "macos")]
    fn update_macos_warning_row_text(&self) {
        let row = &*self.imp().capture_status_row;
        let button = &*self.imp().input_capture_content;

        // Binding replaces the texts bound before.
        if crate::macos_privacy::accessibility_granted() {
            // AX granted but capture/emulation still off → the backends
            // were created without permission and need a fresh process to
            // re-initialize with the new grant in place.
            i18n::bind(row, "title", "settings-relaunch-required-title");
            i18n::bind(row, "subtitle", "settings-relaunch-required-hint");
            i18n::bind(button, "label", "settings-relaunch");
        } else {
            // AX missing → send the user to System Settings.
            i18n::bind(row, "title", "settings-capture-disabled-title");
            i18n::bind(row, "subtitle", "settings-grant-hint");
            i18n::bind(button, "label", "settings-grant");
        }
    }

    pub(super) fn set_authorized_keys(
        &self,
        mut fingerprints: HashMap<String, roamkey_ipc::IncomingPeerConfig>,
    ) {
        let authorized = self.authorized();
        // In-place diff: a full `remove_all` + rebuild would collapse
        // every expanded row whenever any setting changes (each
        // setting toggle round-trips back as `AuthorizedUpdated`).
        // Instead, walk the existing rows backward (so removals don't
        // shift indices), update matching KeyObjects in place, drop
        // entries no longer in the new map, and append anything
        // unmatched at the end. KeyRow tracks property-notify on the
        // KeyObject so the per-row widgets reflect the updates.
        let mut idx = authorized.n_items();
        while idx > 0 {
            idx -= 1;
            let Some(obj) = authorized.item(idx) else {
                continue;
            };
            let Ok(key_obj) = obj.downcast::<KeyObject>() else {
                continue;
            };
            let fp = key_obj.get_fingerprint();
            if let Some(peer) = fingerprints.remove(&fp) {
                key_obj.set_description(peer.description);
                key_obj.set_natural_scroll(peer.natural_scroll);
                key_obj.set_mouse_sensitivity(peer.mouse_sensitivity);
                key_obj.set_last_addr(peer.last_addr.unwrap_or_default());
                key_obj.set_last_hostname(peer.last_hostname.unwrap_or_default());
                key_obj.set_clipboard_receive(peer.clipboard_receive);
                key_obj.set_clipboard_send(peer.clipboard_send);
                key_obj.set_file_send(peer.file_send);
                key_obj.set_file_receive(peer.file_receive);
            } else {
                authorized.remove(idx);
            }
        }
        // Anything still in `fingerprints` is newly authorized.
        for (fingerprint, peer) in fingerprints {
            let key_obj = KeyObject::new(fingerprint, peer);
            authorized.append(&key_obj);
        }
        self.update_auth_placeholder_visibility();
    }

    pub(super) fn set_pk_fp(&self, fingerprint: &str) {
        self.imp().fingerprint_row.set_subtitle(fingerprint);
    }

    pub(super) fn request_authorization(&self, fingerprint: &str) {
        if let Some(w) = self.imp().authorization_window.borrow_mut().take() {
            w.close();
        }
        let dialog_parent = self.dialog_parent();
        let window = AuthorizationWindow::new(fingerprint);
        window.set_transient_for(Some(&dialog_parent));
        // Same parent-relative sizing as the fingerprint dialog —
        // 40 px narrower than the parent, capped at 460 to match the
        // Add-Certificate modal, floored at 280 so it doesn't shrink
        // under content.
        let parent_w = dialog_parent.width();
        if parent_w > 0 {
            let popup_w = (parent_w - 40).clamp(280, 460);
            window.set_default_width(popup_w);
        }
        window.connect_closure(
            "confirm-clicked",
            false,
            closure_local!(
                #[strong(rename_to = parent)]
                self,
                move |w: AuthorizationWindow, fp: String| {
                    w.close();
                    parent.open_fingerprint_dialog(Some(fp));
                }
            ),
        );
        window.connect_closure(
            "cancel-clicked",
            false,
            closure_local!(move |w: AuthorizationWindow| {
                w.close();
            }),
        );
        window.present();
        self.imp().authorization_window.replace(Some(window));
    }

    pub(super) fn set_remote_host_state(
        &self,
        fingerprint: &str,
        addr: SocketAddr,
        state: RemoteHostState,
    ) {
        let imp = self.imp();
        if state == RemoteHostState::Unlocked {
            let matches_open_window = imp
                .lock_recovery_window
                .borrow()
                .as_ref()
                .is_some_and(|window| window.fingerprint() == fingerprint);
            if matches_open_window {
                if let Some(window) = imp.lock_recovery_window.borrow_mut().take() {
                    window.close();
                }
                self.show_toast(&tr!("settings-mac-unlocked"));
            }
            return;
        }

        let replace = imp
            .lock_recovery_window
            .borrow()
            .as_ref()
            .is_none_or(|window| window.fingerprint() != fingerprint);
        if replace {
            if let Some(window) = imp.lock_recovery_window.borrow_mut().take() {
                window.close();
            }
            let dialog_parent = self.dialog_parent();
            let window = LockRecoveryWindow::new(fingerprint, addr, state);
            window.set_transient_for(Some(&dialog_parent));
            let parent_w = dialog_parent.width();
            if parent_w > 0 {
                window.set_default_width((parent_w - 40).clamp(320, 520));
            }
            window.present();
            imp.lock_recovery_window.replace(Some(window));
        } else if let Some(window) = imp.lock_recovery_window.borrow().as_ref() {
            window.set_state(addr, state);
            window.present();
        }
    }
}

/// Toast text (Pango markup) for a file transfer notice. Peer-controlled
/// names are escaped so they display literally. Window independent.
fn file_transfer_notice_markup(notice: &roamkey_ipc::FileTransferNotice) -> String {
    use roamkey_ipc::FileTransferNotice;
    let text = match notice {
        FileTransferNotice::PeerUnsupported { peer } if peer.is_empty() => {
            tr!("notify-peer-unsupported-no-name")
        }
        FileTransferNotice::PeerUnsupported { peer } => {
            tr!("notify-peer-unsupported", name = peer.as_str())
        }
        FileTransferNotice::LocalUnsupported { source } if source.is_empty() => {
            tr!("settings-local-unsupported-no-name")
        }
        FileTransferNotice::LocalUnsupported { source } => {
            tr!("settings-local-unsupported", name = source.as_str())
        }
    };
    glib::markup_escape_text(&text).into()
}

#[cfg(test)]
mod tests {
    use super::{
        Choice, Language, NoticeHost, file_transfer_notice_markup, language_at, language_choices,
        language_position, pick_notice_host,
    };
    use roamkey_ipc::FileTransferNotice;

    fn peer(name: &str) -> String {
        file_transfer_notice_markup(&FileTransferNotice::PeerUnsupported { peer: name.into() })
    }

    fn local(name: &str) -> String {
        file_transfer_notice_markup(&FileTransferNotice::LocalUnsupported {
            source: name.into(),
        })
    }

    #[test]
    fn notices_follow_the_window_the_user_can_see() {
        use NoticeHost::{Main, Settings};
        // (settings visible, main visible, settings active) -> host
        assert_eq!(pick_notice_host(false, true, false), Main);
        assert_eq!(pick_notice_host(true, false, true), Settings);
        assert_eq!(pick_notice_host(true, false, false), Settings);
        // Both open: whichever the user is working in.
        assert_eq!(pick_notice_host(true, true, true), Settings);
        assert_eq!(pick_notice_host(true, true, false), Main);
        // Tray only: the window the tray brings back.
        assert_eq!(pick_notice_host(false, false, false), Main);
    }

    #[test]
    fn notice_escapes_peer_names() {
        let cases = [
            ("R&D-PC", "R&amp;D-PC"),
            ("<b>x</b>", "&lt;b&gt;x&lt;/b&gt;"),
            (
                "<a href=\"http://example.invalid\">x</a>",
                "&lt;a href=&quot;http://example.invalid&quot;&gt;x&lt;/a&gt;",
            ),
            ("Office-Mac", "Office-Mac"),
            ("Bob's \"Mac\"", "Bob&apos;s &quot;Mac&quot;"),
        ];
        for (raw, escaped) in cases {
            let p = peer(raw);
            assert!(p.contains(escaped), "{p}");
            let l = local(raw);
            assert!(l.contains(escaped), "{l}");
            assert!(!p.contains("<b>") && !p.contains("<a ") && !l.contains("<a "));
        }
    }

    #[test]
    fn notice_without_a_name_is_a_sentence_of_its_own() {
        for (text, key) in [
            (peer(""), "notify-peer-unsupported-no-name"),
            (local(""), "settings-local-unsupported-no-name"),
        ] {
            assert_eq!(text, gtk::glib::markup_escape_text(&crate::i18n::tr!(key)));
        }
    }

    #[test]
    fn language_list_maps_to_the_languages_it_offers() {
        let usable = |l| !matches!(l, Language::ZhHant | Language::Hi);
        let all = language_choices(|_| true, Choice::System);
        let some = language_choices(usable, Choice::System);
        // Stored, but this computer has no font for it.
        let missing = Choice::Fixed(Language::Hi);
        let with_missing = language_choices(usable, missing);
        assert_eq!(all.len(), 1 + Language::ALL.len());
        assert_eq!(some.len(), all.len() - 2);
        assert_eq!(with_missing.len(), all.len() - 1);
        for choices in [&all, &some, &with_missing] {
            assert_eq!(choices[0], Choice::System);
            for (i, choice) in choices.iter().enumerate() {
                assert_eq!(language_position(choices, *choice), Some(i as u32));
                assert_eq!(language_at(choices, i as u32), Some(*choice));
            }
            assert_eq!(language_at(choices, choices.len() as u32), None);
            assert_eq!(language_at(choices, gtk::INVALID_LIST_POSITION), None);
        }
        assert_eq!(language_position(&some, missing), None);
        assert!(!with_missing.contains(&Choice::Fixed(Language::ZhHant)));
    }
}
