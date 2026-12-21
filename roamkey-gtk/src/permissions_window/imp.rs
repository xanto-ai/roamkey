use std::cell::{Cell, RefCell};

use adw::subclass::prelude::*;
use glib::subclass::InitializingObject;
use gtk::{Button, CompositeTemplate, Image, Label, glib, template_callbacks};

use crate::macos_privacy::Permission;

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
        crate::modal_keys::wire_close_shortcuts(&*self.obj());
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
