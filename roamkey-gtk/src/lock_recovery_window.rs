mod imp;

use std::net::SocketAddr;

use glib::Object;
use gtk::{gio, glib, subclass::prelude::ObjectSubclassIsExt};
use roamkey_ipc::RemoteHostState;

glib::wrapper! {
    pub struct LockRecoveryWindow(ObjectSubclass<imp::LockRecoveryWindow>)
    @extends adw::Window, gtk::Window, gtk::Widget,
    @implements gio::ActionGroup, gio::ActionMap, gtk::Accessible, gtk::Buildable,
                gtk::ConstraintTarget, gtk::Native, gtk::Root, gtk::ShortcutManager;
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct RecoveryContent {
    /// Message keys, not text: the window translates them when it shows them.
    pub title: &'static str,
    pub instructions: &'static str,
    pub assurance: &'static str,
    pub status: &'static str,
    pub icon: &'static str,
}

pub(crate) fn recovery_content(state: RemoteHostState) -> RecoveryContent {
    match state {
        RemoteHostState::Locked => RecoveryContent {
            title: "lock-locked-title",
            instructions: "lock-locked-instructions",
            assurance: "lock-locked-assurance",
            status: "lock-locked-status",
            icon: "dialog-warning-symbolic",
        },
        RemoteHostState::Unavailable => RecoveryContent {
            title: "lock-unavailable-title",
            instructions: "lock-unavailable-instructions",
            assurance: "lock-unavailable-assurance",
            status: "lock-unavailable-status",
            icon: "network-wired-disconnected-symbolic",
        },
        RemoteHostState::Unlocked => RecoveryContent {
            title: "lock-unlocked-title",
            instructions: "lock-unlocked-instructions",
            assurance: "lock-unlocked-assurance",
            status: "lock-unlocked-status",
            icon: "emblem-ok-symbolic",
        },
    }
}

impl LockRecoveryWindow {
    pub(crate) fn new(fingerprint: &str, addr: SocketAddr, state: RemoteHostState) -> Self {
        let window: Self = Object::builder().build();
        window.imp().set_fingerprint(fingerprint);
        window.imp().set_state(addr, state);
        window
    }

    pub(crate) fn fingerprint(&self) -> String {
        self.imp().fingerprint.borrow().clone()
    }

    pub(crate) fn set_state(&self, addr: SocketAddr, state: RemoteHostState) {
        self.imp().set_state(addr, state);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::{Language, translate_in};

    fn en(key: &str) -> String {
        translate_in(Language::En, key, None)
    }

    #[test]
    fn locked_copy_routes_password_to_the_mac_attached_keyboard_only() {
        let content = recovery_content(RemoteHostState::Locked);
        let instructions = en(content.instructions);
        assert!(instructions.contains("physically attached to the Mac"));
        assert!(instructions.contains("press Shift once"));
        assert!(instructions.contains("Mac password"));
        assert!(en(content.assurance).contains("Nothing is entered here"));
    }

    #[test]
    fn unavailable_copy_never_invites_blind_password_entry() {
        let content = recovery_content(RemoteHostState::Unavailable);
        let instructions = en(content.instructions);
        assert!(instructions.contains("Do not type your password"));
        assert!(!instructions.contains("type your Mac password"));
    }

    #[test]
    fn recovery_dialog_has_no_text_entry() {
        let template = include_str!("../resources/lock_recovery_window.ui");
        assert!(!template.contains("GtkEntry"));
        assert!(!template.contains("GtkText"));
    }
}
