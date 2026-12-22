use std::cell::RefCell;

use adw::ActionRow;
use adw::subclass::prelude::*;
use adw::{ExpanderRow, prelude::*};
use glib::{Binding, subclass::InitializingObject};
use gtk::glib::clone;
use gtk::glib::subclass::Signal;
use gtk::{Button, CompositeTemplate, Label, SpinButton, Switch, glib};
use std::sync::OnceLock;

use super::super::KeyObject;
use crate::i18n;

#[derive(CompositeTemplate, Default)]
#[template(resource = "/com/roamkey/RoamKey/key_row.ui")]
pub struct KeyRow {
    #[template_child]
    pub delete_button: TemplateChild<Button>,
    #[template_child]
    pub delete_row: TemplateChild<ActionRow>,
    #[template_child]
    pub natural_scroll_row: TemplateChild<ActionRow>,
    #[template_child]
    pub natural_scroll_switch: TemplateChild<Switch>,
    #[template_child]
    pub sensitivity_row: TemplateChild<ActionRow>,
    #[template_child]
    pub sensitivity_spin: TemplateChild<SpinButton>,
    #[template_child]
    pub clipboard_receive_row: TemplateChild<ActionRow>,
    #[template_child]
    pub clipboard_receive_switch: TemplateChild<Switch>,
    #[template_child]
    pub clipboard_send_row: TemplateChild<ActionRow>,
    #[template_child]
    pub clipboard_send_switch: TemplateChild<Switch>,
    #[template_child]
    pub file_send_row: TemplateChild<ActionRow>,
    #[template_child]
    pub file_send_switch: TemplateChild<Switch>,
    #[template_child]
    pub file_receive_row: TemplateChild<ActionRow>,
    #[template_child]
    pub file_receive_switch: TemplateChild<Switch>,
    #[template_child]
    pub settings_summary: TemplateChild<Label>,
    #[template_child]
    pub fingerprint_row: TemplateChild<ActionRow>,
    #[template_child]
    pub copy_fingerprint_button: TemplateChild<Button>,
    pub bindings: RefCell<Vec<Binding>>,
    /// Signal-handler IDs for the per-row controls. Used to
    /// `block_signal` while pushing daemon-driven state into the
    /// widgets so we don't ping-pong a server-originated update
    /// back as a fresh user request.
    pub natural_scroll_handler: RefCell<Option<glib::SignalHandlerId>>,
    pub sensitivity_handler: RefCell<Option<glib::SignalHandlerId>>,
    pub clipboard_receive_handler: RefCell<Option<glib::SignalHandlerId>>,
    pub clipboard_send_handler: RefCell<Option<glib::SignalHandlerId>>,
    pub file_send_handler: RefCell<Option<glib::SignalHandlerId>>,
    pub file_receive_handler: RefCell<Option<glib::SignalHandlerId>>,
    /// Property-notify handlers we connect on the bound KeyObject
    /// so per-row widget state tracks in-place mutations from
    /// `Window::set_authorized_keys`. Disconnected in `unbind` to
    /// avoid leaking handlers when a peer is revoked.
    pub key_object_handlers: RefCell<Vec<(KeyObject, glib::SignalHandlerId)>>,
    /// Refreshes the texts with variables after a language change.
    pub(super) language_changed: RefCell<Option<i18n::ChangedHandle>>,
}

#[glib::object_subclass]
impl ObjectSubclass for KeyRow {
    const NAME: &'static str = "KeyRow";
    const ABSTRACT: bool = false;

    type Type = super::KeyRow;
    type ParentType = ExpanderRow;

    fn class_init(klass: &mut Self::Class) {
        klass.bind_template();
        klass.bind_template_callbacks();
    }

    fn instance_init(obj: &InitializingObject<Self>) {
        obj.init_template();
    }
}

impl ObjectImpl for KeyRow {
    fn constructed(&self) {
        self.parent_constructed();
        self.bind_texts();

        self.delete_button.connect_clicked(clone!(
            #[weak(rename_to = row)]
            self,
            move |button| {
                row.handle_delete(button);
            }
        ));

        let natural_scroll_handler = self.natural_scroll_switch.connect_state_set(clone!(
            #[weak(rename_to = row)]
            self,
            #[upgrade_or]
            glib::Propagation::Proceed,
            move |_, state| {
                row.obj()
                    .emit_by_name::<()>("request-natural-scroll-change", &[&state]);
                glib::Propagation::Proceed
            }
        ));
        self.natural_scroll_handler
            .replace(Some(natural_scroll_handler));

        let sensitivity_handler = self.sensitivity_spin.connect_value_changed(clone!(
            #[weak(rename_to = row)]
            self,
            move |spin| {
                row.obj()
                    .emit_by_name::<()>("request-sensitivity-change", &[&spin.value()]);
            }
        ));
        self.sensitivity_handler.replace(Some(sensitivity_handler));

        let clipboard_receive_handler = self.clipboard_receive_switch.connect_state_set(clone!(
            #[weak(rename_to = row)]
            self,
            #[upgrade_or]
            glib::Propagation::Proceed,
            move |_, state| {
                row.obj()
                    .emit_by_name::<()>("request-clipboard-receive-change", &[&state]);
                glib::Propagation::Proceed
            }
        ));
        self.clipboard_receive_handler
            .replace(Some(clipboard_receive_handler));

        let clipboard_send_handler = self.clipboard_send_switch.connect_state_set(clone!(
            #[weak(rename_to = row)]
            self,
            #[upgrade_or]
            glib::Propagation::Proceed,
            move |_, state| {
                row.obj()
                    .emit_by_name::<()>("request-clipboard-send-change", &[&state]);
                glib::Propagation::Proceed
            }
        ));
        self.clipboard_send_handler
            .replace(Some(clipboard_send_handler));

        let file_send_handler = self.file_send_switch.connect_state_set(clone!(
            #[weak(rename_to = row)]
            self,
            #[upgrade_or]
            glib::Propagation::Proceed,
            move |_, state| {
                row.obj()
                    .emit_by_name::<()>("request-file-send-change", &[&state]);
                glib::Propagation::Proceed
            }
        ));
        self.file_send_handler.replace(Some(file_send_handler));

        let file_receive_handler = self.file_receive_switch.connect_state_set(clone!(
            #[weak(rename_to = row)]
            self,
            #[upgrade_or]
            glib::Propagation::Proceed,
            move |_, state| {
                row.obj()
                    .emit_by_name::<()>("request-file-receive-change", &[&state]);
                glib::Propagation::Proceed
            }
        ));
        self.file_receive_handler
            .replace(Some(file_receive_handler));
    }

    fn signals() -> &'static [glib::subclass::Signal] {
        static SIGNALS: OnceLock<Vec<Signal>> = OnceLock::new();
        SIGNALS.get_or_init(|| {
            vec![
                Signal::builder("request-delete").build(),
                Signal::builder("request-natural-scroll-change")
                    .param_types([bool::static_type()])
                    .build(),
                Signal::builder("request-sensitivity-change")
                    .param_types([f64::static_type()])
                    .build(),
                Signal::builder("request-clipboard-receive-change")
                    .param_types([bool::static_type()])
                    .build(),
                Signal::builder("request-clipboard-send-change")
                    .param_types([bool::static_type()])
                    .build(),
                Signal::builder("request-file-send-change")
                    .param_types([bool::static_type()])
                    .build(),
                Signal::builder("request-file-receive-change")
                    .param_types([bool::static_type()])
                    .build(),
            ]
        })
    }
}

#[gtk::template_callbacks]
impl KeyRow {
    fn bind_texts(&self) {
        i18n::bind(
            &self.fingerprint_row.get(),
            "title",
            "peer-fingerprint-title",
        );
        i18n::bind(
            &self.copy_fingerprint_button.get(),
            "tooltip-text",
            "peer-copy-fingerprint-tooltip",
        );
        i18n::bind(
            &self.natural_scroll_row.get(),
            "title",
            "peer-natural-scrolling-title",
        );
        i18n::bind(
            &self.natural_scroll_row.get(),
            "subtitle",
            "peer-natural-scrolling-hint",
        );
        i18n::bind(
            &self.sensitivity_row.get(),
            "title",
            "peer-sensitivity-title",
        );
        i18n::bind(
            &self.sensitivity_row.get(),
            "subtitle",
            "peer-sensitivity-hint",
        );
        i18n::bind(
            &self.clipboard_receive_row.get(),
            "title",
            "peer-accept-clipboard-title",
        );
        i18n::bind(
            &self.clipboard_receive_row.get(),
            "subtitle",
            "peer-accept-clipboard-hint-in",
        );
        i18n::bind(
            &self.clipboard_send_row.get(),
            "title",
            "peer-send-clipboard-back-title",
        );
        i18n::bind(
            &self.clipboard_send_row.get(),
            "subtitle",
            "peer-send-clipboard-back-hint",
        );
        // The subtitles of the file rows are bound in `refresh_file_gate`.
        i18n::bind(&self.file_send_row.get(), "title", "peer-send-files-title");
        i18n::bind(
            &self.file_receive_row.get(),
            "title",
            "peer-receive-files-title",
        );
        i18n::bind(&self.delete_row.get(), "title", "peer-revoke-title");
        i18n::bind(
            &self.delete_button.get(),
            "tooltip-text",
            "peer-revoke-tooltip",
        );
    }

    #[template_callback]
    fn handle_delete(&self, _button: &Button) {
        self.obj().emit_by_name::<()>("request-delete", &[]);
    }
}

impl WidgetImpl for KeyRow {}
impl BoxImpl for KeyRow {}
impl ListBoxRowImpl for KeyRow {}
impl PreferencesRowImpl for KeyRow {}
impl ExpanderRowImpl for KeyRow {}
