use std::{
    cell::{Cell, RefCell},
    net::SocketAddr,
};

use adw::prelude::*;
use adw::subclass::prelude::*;
use glib::subclass::InitializingObject;
use gtk::{Button, CompositeTemplate, Image, Label, glib, template_callbacks};
use roamkey_ipc::RemoteHostState;

use super::recovery_content;
use crate::i18n::{self, tr};

#[derive(CompositeTemplate, Default)]
#[template(resource = "/com/roamkey/RoamKey/lock_recovery_window.ui")]
pub struct LockRecoveryWindow {
    #[template_child]
    pub state_icon: TemplateChild<Image>,
    #[template_child]
    pub title_label: TemplateChild<Label>,
    #[template_child]
    pub status_label: TemplateChild<Label>,
    #[template_child]
    pub instructions_label: TemplateChild<Label>,
    #[template_child]
    pub assurance_label: TemplateChild<Label>,
    #[template_child]
    pub peer_label: TemplateChild<Label>,
    #[template_child]
    pub hide_button: TemplateChild<Button>,
    pub fingerprint: RefCell<String>,
    /// What is shown, so that a language change can show it again.
    shown: Cell<Option<(SocketAddr, RemoteHostState)>>,
    language_handle: RefCell<Option<i18n::ChangedHandle>>,
}

#[glib::object_subclass]
impl ObjectSubclass for LockRecoveryWindow {
    const NAME: &'static str = "LockRecoveryWindow";
    const ABSTRACT: bool = false;

    type Type = super::LockRecoveryWindow;
    type ParentType = adw::Window;

    fn class_init(klass: &mut Self::Class) {
        klass.bind_template();
        klass.bind_template_callbacks();
    }

    fn instance_init(obj: &InitializingObject<Self>) {
        obj.init_template();
    }
}

#[template_callbacks]
impl LockRecoveryWindow {
    #[template_callback]
    fn handle_dismiss(&self, _: Button) {
        self.obj().close();
    }

    pub(super) fn set_fingerprint(&self, fingerprint: &str) {
        self.fingerprint.replace(fingerprint.to_owned());
    }

    pub(super) fn set_state(&self, addr: SocketAddr, state: RemoteHostState) {
        self.shown.set(Some((addr, state)));
        let content = recovery_content(state);
        let title = tr!(content.title);
        self.obj().set_title(Some(&title));
        self.state_icon.set_icon_name(Some(content.icon));
        self.title_label.set_label(&title);
        self.status_label.set_label(&tr!(content.status));
        self.instructions_label
            .set_label(&tr!(content.instructions));
        self.assurance_label.set_label(&tr!(content.assurance));
        self.peer_label
            .set_label(&tr!("lock-peer-source", addr = addr.to_string()));
    }
}

impl ObjectImpl for LockRecoveryWindow {
    fn constructed(&self) {
        self.parent_constructed();
        let obj = self.obj();
        crate::modal_keys::wire_close_shortcuts(&*obj);
        i18n::bind(&*self.hide_button, "label", "lock-hide");
        i18n::bind(&*self.hide_button, "tooltip-text", "lock-hide-tooltip");
        let weak = obj.downgrade();
        self.language_handle
            .replace(Some(i18n::connect_changed(move || {
                if let Some(window) = weak.upgrade() {
                    if let Some((addr, state)) = window.imp().shown.get() {
                        window.imp().set_state(addr, state);
                    }
                }
            })));
    }
}

impl WidgetImpl for LockRecoveryWindow {}
impl WindowImpl for LockRecoveryWindow {}
impl ApplicationWindowImpl for LockRecoveryWindow {}
impl AdwWindowImpl for LockRecoveryWindow {}
