use std::cell::{Cell, RefCell};

use adw::subclass::prelude::*;
use glib::subclass::InitializingObject;
use gtk::{Button, CompositeTemplate, Image, Label, glib, template_callbacks};

use super::GuidePhase;
use crate::i18n;
use crate::macos_privacy::{Permission, PermissionStatus};

#[derive(CompositeTemplate, Default)]
#[template(resource = "/com/roamkey/RoamKey/permissions_window.ui")]
pub struct PermissionsWindow {
    #[template_child]
    pub headline: TemplateChild<Label>,
    #[template_child]
    pub summary: TemplateChild<Label>,
    #[template_child]
    pub footer: TemplateChild<Label>,
    #[template_child]
    pub accessibility_icon: TemplateChild<Image>,
    #[template_child]
    pub accessibility_status: TemplateChild<Label>,
    #[template_child]
    pub accessibility_button: TemplateChild<Button>,
    #[template_child]
    pub input_monitoring_icon: TemplateChild<Image>,
    #[template_child]
    pub input_monitoring_status: TemplateChild<Label>,
    #[template_child]
    pub input_monitoring_button: TemplateChild<Button>,
    #[template_child]
    pub restart_box: TemplateChild<gtk::Box>,
    #[template_child]
    accessibility_row: TemplateChild<adw::ActionRow>,
    #[template_child]
    input_monitoring_row: TemplateChild<adw::ActionRow>,
    #[template_child]
    restart_explain: TemplateChild<Label>,
    #[template_child]
    restart_button: TemplateChild<Button>,
    /// What `show_state` last drew, to draw it again after a language change.
    pub shown: Cell<Option<(PermissionStatus, GuidePhase)>>,
    language_handle: RefCell<Option<i18n::ChangedHandle>>,
    /// Set once the guide has decided to restart (or asked the user to
    /// reopen); closing the window after that must not bring up the
    /// main window.
    pub finished: Cell<bool>,
    /// Called when the user closes the guide before it finished.
    pub on_closed: RefCell<Option<Box<dyn Fn()>>>,
    /// Called when the user clicks "Restart RoamKey".
    pub on_restart: RefCell<Option<Box<dyn Fn()>>>,
}

#[glib::object_subclass]
impl ObjectSubclass for PermissionsWindow {
    const NAME: &'static str = "PermissionsWindow";
    const ABSTRACT: bool = false;

    type Type = super::PermissionsWindow;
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
impl PermissionsWindow {
    #[template_callback]
    fn handle_open_accessibility(&self) {
        Permission::Accessibility.open_settings();
    }

    #[template_callback]
    fn handle_open_input_monitoring(&self) {
        Permission::InputMonitoring.open_settings();
    }

    #[template_callback]
    fn handle_restart(&self) {
        if let Some(on_restart) = self.on_restart.borrow().as_ref() {
            on_restart();
        }
    }
}

impl ObjectImpl for PermissionsWindow {
    fn constructed(&self) {
        self.parent_constructed();
        let obj = self.obj();
        crate::modal_keys::wire_close_shortcuts(&*obj);
        i18n::bind(&*obj, "title", "perm-title");
        i18n::bind(
            &*self.accessibility_row,
            "title",
            "perm-accessibility-title",
        );
        i18n::bind(
            &*self.accessibility_row,
            "subtitle",
            "perm-accessibility-hint",
        );
        i18n::bind(
            &*self.input_monitoring_row,
            "title",
            "perm-input-monitoring-title",
        );
        i18n::bind(
            &*self.input_monitoring_row,
            "subtitle",
            "perm-input-monitoring-hint",
        );
        i18n::bind(&*self.accessibility_button, "label", "perm-open-settings");
        i18n::bind(
            &*self.input_monitoring_button,
            "label",
            "perm-open-settings",
        );
        i18n::bind(&*self.restart_explain, "label", "perm-restart-explain");
        i18n::bind(&*self.restart_button, "label", "perm-restart");
        // Texts that depend on the state are set again from it.
        let weak = obj.downgrade();
        self.language_handle
            .replace(Some(i18n::connect_changed(move || {
                if let Some(window) = weak.upgrade() {
                    if let Some((status, phase)) = window.imp().shown.get() {
                        window.show_state(status, phase);
                    }
                }
            })));
    }
}

impl WidgetImpl for PermissionsWindow {}
impl WindowImpl for PermissionsWindow {
    fn close_request(&self) -> glib::Propagation {
        if !self.finished.get() {
            if let Some(on_closed) = self.on_closed.borrow().as_ref() {
                on_closed();
            }
        }
        self.parent_close_request()
    }
}
impl ApplicationWindowImpl for PermissionsWindow {}
impl AdwWindowImpl for PermissionsWindow {}
