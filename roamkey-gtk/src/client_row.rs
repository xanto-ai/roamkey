mod imp;

use adw::prelude::*;
use adw::subclass::prelude::*;
use gtk::glib::{self, Object, clone};

use roamkey_ipc::{CrossingModifier, DEFAULT_PORT, Position};

use super::ClientObject;
use crate::i18n::{self, tr};

/// Row title as Pango markup: the title of an `AdwExpanderRow` is parsed as markup,
/// so the host name is escaped here and only here.
fn collapsed_title(hostname: Option<String>, port: u32) -> String {
    match hostname.as_deref() {
        Some(h) if !h.is_empty() => format!("{}:{port}", glib::markup_escape_text(h)),
        _ => format!(
            r#"<span font_style="italic" font_weight="light" foreground="darkgrey">{}</span>"#,
            glib::markup_escape_text(&tr!("peer-no-hostname"))
        ),
    }
}

/// Tooltip of the "resolve" button: the known addresses.
fn ips_tooltip(ips: &[String]) -> String {
    if ips.is_empty() {
        tr!("peer-no-ip-tooltip")
    } else {
        ips.join("\n")
    }
}

glib::wrapper! {
    pub struct ClientRow(ObjectSubclass<imp::ClientRow>)
    @extends gtk::ListBoxRow, gtk::Widget, adw::PreferencesRow, adw::ExpanderRow,
    @implements gtk::Accessible, gtk::Actionable, gtk::Buildable, gtk::ConstraintTarget;
}

impl ClientRow {
    pub fn new(client_object: &ClientObject) -> Self {
        let client_row: Self = Object::builder().build();
        client_row
            .imp()
            .client_object
            .borrow_mut()
            .replace(client_object.clone());
        client_row
    }

    pub fn bind(&self, client_object: &ClientObject) {
        let mut bindings = self.imp().bindings.borrow_mut();

        // bind client active to switch state
        let active_binding = client_object
            .bind_property("active", &self.imp().enable_switch.get(), "state")
            .sync_create()
            .build();

        // bind client active to switch position
        let switch_position_binding = client_object
            .bind_property("active", &self.imp().enable_switch.get(), "active")
            .sync_create()
            .build();

        // bind hostname to hostname edit field
        let hostname_binding = client_object
            .bind_property("hostname", &self.imp().hostname.get(), "text")
            .transform_to(|_, v: Option<String>| {
                if let Some(hostname) = v {
                    Some(hostname)
                } else {
                    Some("".to_string())
                }
            })
            .sync_create()
            .build();

        // bind port to port edit field
        let port_binding = client_object
            .bind_property("port", &self.imp().port.get(), "text")
            .transform_to(|_, v: u32| {
                if v == DEFAULT_PORT as u32 {
                    Some("".to_string())
                } else {
                    Some(v.to_string())
                }
            })
            .sync_create()
            .build();

        // collapsed title: "hostname:port" (or markup fallback when hostname is empty)
        let hostname_title_handler = client_object.connect_notify_local(
            Some("hostname"),
            clone!(
                #[weak(rename_to = row)]
                self,
                move |obj, _| row.refresh_title(obj)
            ),
        );
        let port_title_handler = client_object.connect_notify_local(
            Some("port"),
            clone!(
                #[weak(rename_to = row)]
                self,
                move |obj, _| row.refresh_title(obj)
            ),
        );
        self.refresh_title(client_object);
        self.set_subtitle("");
        self.imp()
            .title_handlers
            .borrow_mut()
            .extend([hostname_title_handler, port_title_handler]);

        // bind position to selected position
        let position_binding = client_object
            .bind_property("position", &self.imp().position.get(), "selected")
            .transform_to(|_, v: String| match v.as_str() {
                "right" => Some(1u32),
                "top" => Some(2u32),
                "bottom" => Some(3u32),
                _ => Some(0u32),
            })
            .sync_create()
            .build();

        // bind resolving status to spinner visibility
        let resolve_binding = client_object
            .bind_property(
                "resolving",
                &self.imp().dns_loading_indicator.get(),
                "spinning",
            )
            .sync_create()
            .build();

        // bind ips to tooltip-text
        let ip_binding = client_object
            .bind_property("ips", &self.imp().dns_button.get(), "tooltip-text")
            .transform_to(|_, ips: Vec<String>| Some(ips_tooltip(&ips)))
            .sync_create()
            .build();

        // bind clipboard-send to switch state
        let clipboard_send_state_binding = client_object
            .bind_property(
                "clipboard-send",
                &self.imp().clipboard_send_switch.get(),
                "state",
            )
            .sync_create()
            .build();
        let clipboard_send_active_binding = client_object
            .bind_property(
                "clipboard-send",
                &self.imp().clipboard_send_switch.get(),
                "active",
            )
            .sync_create()
            .build();

        // bind clipboard-receive to switch state
        let clipboard_receive_state_binding = client_object
            .bind_property(
                "clipboard-receive",
                &self.imp().clipboard_receive_switch.get(),
                "state",
            )
            .sync_create()
            .build();
        let clipboard_receive_active_binding = client_object
            .bind_property(
                "clipboard-receive",
                &self.imp().clipboard_receive_switch.get(),
                "active",
            )
            .sync_create()
            .build();

        // bind file-send / file-receive to switch state
        let file_send_state_binding = client_object
            .bind_property("file-send", &self.imp().file_send_switch.get(), "state")
            .sync_create()
            .build();
        let file_send_active_binding = client_object
            .bind_property("file-send", &self.imp().file_send_switch.get(), "active")
            .sync_create()
            .build();
        let file_receive_state_binding = client_object
            .bind_property(
                "file-receive",
                &self.imp().file_receive_switch.get(),
                "state",
            )
            .sync_create()
            .build();
        let file_receive_active_binding = client_object
            .bind_property(
                "file-receive",
                &self.imp().file_receive_switch.get(),
                "active",
            )
            .sync_create()
            .build();

        // bind command-as-ctrl to switch state
        let command_as_ctrl_state_binding = client_object
            .bind_property(
                "command-as-ctrl",
                &self.imp().command_as_ctrl_switch.get(),
                "state",
            )
            .sync_create()
            .build();
        let command_as_ctrl_active_binding = client_object
            .bind_property(
                "command-as-ctrl",
                &self.imp().command_as_ctrl_switch.get(),
                "active",
            )
            .sync_create()
            .build();

        let require_crossing_modifier_state_binding = client_object
            .bind_property(
                "require-crossing-modifier",
                &self.imp().require_crossing_modifier_switch.get(),
                "state",
            )
            .sync_create()
            .build();
        let require_crossing_modifier_active_binding = client_object
            .bind_property(
                "require-crossing-modifier",
                &self.imp().require_crossing_modifier_switch.get(),
                "active",
            )
            .sync_create()
            .build();
        let crossing_modifier_sensitive_binding = client_object
            .bind_property(
                "require-crossing-modifier",
                &self.imp().crossing_modifier_combo.get(),
                "sensitive",
            )
            .sync_create()
            .build();
        let crossing_modifier_binding = client_object
            .bind_property(
                "crossing-modifier",
                &self.imp().crossing_modifier_combo.get(),
                "selected",
            )
            .sync_create()
            .build();

        bindings.push(active_binding);
        bindings.push(switch_position_binding);
        bindings.push(hostname_binding);
        bindings.push(port_binding);
        bindings.push(position_binding);
        bindings.push(resolve_binding);
        bindings.push(ip_binding);
        bindings.push(clipboard_send_state_binding);
        bindings.push(clipboard_send_active_binding);
        bindings.push(clipboard_receive_state_binding);
        bindings.push(clipboard_receive_active_binding);
        bindings.push(file_send_state_binding);
        bindings.push(file_send_active_binding);
        bindings.push(file_receive_state_binding);
        bindings.push(file_receive_active_binding);
        bindings.push(command_as_ctrl_state_binding);
        bindings.push(command_as_ctrl_active_binding);
        bindings.push(require_crossing_modifier_state_binding);
        bindings.push(require_crossing_modifier_active_binding);
        bindings.push(crossing_modifier_sensitive_binding);
        bindings.push(crossing_modifier_binding);

        // Render the initial collapsed subtitle from whatever
        // peer_commit the ClientObject was created with. Subsequent
        // changes are pushed by `Window::update_client_state` calling
        // `refresh_version_status` after writing the new property.
        self.refresh_version_status();
        self.refresh_file_gate();

        // Seed the address-selector dropdown from the object's cached
        // candidate list + lock. Live updates arrive via
        // `Window::update_client_state` / `update_client_config`.
        self.refresh_addresses(client_object);

        let handle = i18n::connect_changed(clone!(
            #[weak(rename_to = row)]
            self,
            #[weak]
            client_object,
            move || row.refresh_language(&client_object)
        ));
        self.imp().language_changed.replace(Some(handle));
    }

    /// Set the texts that are not simply bound to a key again.
    fn refresh_language(&self, client_object: &ClientObject) {
        self.refresh_title(client_object);
        self.imp()
            .dns_button
            .set_tooltip_text(Some(&ips_tooltip(&client_object.ips())));
        self.refresh_version_status();
        self.refresh_addresses(client_object);
    }

    fn refresh_title(&self, client_object: &ClientObject) {
        self.set_title(&collapsed_title(
            client_object.hostname(),
            client_object.port(),
        ));
    }

    pub fn unbind(&self) {
        self.imp().language_changed.take();
        for binding in self.imp().bindings.borrow_mut().drain(..) {
            binding.unbind();
        }
        if let Some(client_object) = self.imp().client_object.borrow().as_ref() {
            for handler in self.imp().title_handlers.borrow_mut().drain(..) {
                client_object.disconnect(handler);
            }
        }
    }

    pub fn set_active(&self, active: bool) {
        self.imp().set_active(active);
    }

    pub fn set_hostname(&self, hostname: Option<String>) {
        self.imp().set_hostname(hostname);
    }

    pub fn set_port(&self, port: u16) {
        self.imp().set_port(port);
    }

    pub fn set_position(&self, pos: Position) {
        self.imp().set_pos(pos);
    }

    pub fn set_dns_state(&self, resolved: bool) {
        self.imp().set_dns_state(resolved);
    }

    pub fn set_clipboard_send(&self, value: bool) {
        self.imp().set_clipboard_send(value);
    }

    pub fn set_clipboard_receive(&self, value: bool) {
        self.imp().set_clipboard_receive(value);
    }

    pub fn set_file_send(&self, value: bool) {
        self.imp().set_file_send(value);
    }

    pub fn set_file_receive(&self, value: bool) {
        self.imp().set_file_receive(value);
    }

    /// Re-evaluate the file-switch note / sensitivity from the object's
    /// `file-transfer-support` and the window's local-support flag.
    pub fn refresh_file_gate(&self) {
        let support = self
            .imp()
            .client_object
            .borrow()
            .as_ref()
            .map(|co| co.file_transfer_support())
            .unwrap_or_default();
        self.imp()
            .refresh_file_gate(crate::client_object::file_gate(
                crate::window::local_file_transfer_supported(),
                support,
            ));
    }

    pub fn set_command_as_ctrl(&self, value: bool) {
        self.imp().set_command_as_ctrl(value);
    }

    pub fn set_crossing_modifier(&self, required: bool, modifier: CrossingModifier) {
        self.imp().set_crossing_modifier(
            required,
            crate::client_object::crossing_modifier_index(modifier),
        );
    }

    /// Rebuild the address-selector dropdown from the object's cached
    /// candidate addresses, mode and lock. Called whenever any change.
    pub fn refresh_addresses(&self, client_object: &ClientObject) {
        self.imp().set_addresses(
            client_object.addresses(),
            client_object.mode(),
            client_object.active_lock(),
        );
    }

    /// Recompute the collapsed subtitle (Pango markup) based on the
    /// current `peer-commit` property and the local build's commit.
    /// Soft-warn semantics: a missing or mismatched peer commit
    /// surfaces as orange text but never blocks traffic. Called by
    /// the window after `update_client_state` writes the new
    /// `peer-commit`. The dns-status icon is left to its existing
    /// `set_dns_state` handler so the two indicators don't fight
    /// for the same CSS class.
    pub fn refresh_version_status(&self) {
        let peer: Option<String> = self
            .imp()
            .client_object
            .borrow()
            .as_ref()
            .and_then(|co| co.property::<Option<String>>("peer-commit"));
        let local = crate::local_commit_str();
        let (color, text) = match peer.as_deref() {
            None => ("#ffaa33", tr!("peer-version-unknown", local = local)),
            Some(p) if p == local.as_str() => ("#33cc66", tr!("peer-version-matched", peer = p)),
            Some(p) => (
                "#ffaa33",
                tr!("peer-version-differs", peer = p, local = local),
            ),
        };
        self.set_subtitle(&format!(
            r#"<span foreground="{color}">{}</span>"#,
            glib::markup_escape_text(&text)
        ));
    }
}

#[cfg(test)]
mod title_tests {
    use super::collapsed_title;

    #[test]
    fn host_name_is_escaped_once() {
        assert_eq!(
            collapsed_title(Some("a&b<c>".into()), 4242),
            "a&amp;b&lt;c&gt;:4242"
        );
        assert_eq!(collapsed_title(Some("plain".into()), 1), "plain:1");
    }
}
