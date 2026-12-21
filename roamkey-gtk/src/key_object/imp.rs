use std::cell::{Cell, RefCell};

use glib::Properties;
use gtk::glib;
use gtk::prelude::*;
use gtk::subclass::prelude::*;

#[derive(Properties)]
#[properties(wrapper_type = super::KeyObject)]
pub struct KeyObject {
    #[property(name = "description", get, set, type = String)]
    pub description: RefCell<String>,
    #[property(name = "fingerprint", get, set, type = String)]
    pub fingerprint: RefCell<String>,
    #[property(name = "natural-scroll", get, set, type = bool)]
    pub natural_scroll: Cell<bool>,
    #[property(name = "mouse-sensitivity", get, set, type = f64)]
    pub mouse_sensitivity: Cell<f64>,
    /// Most recent IP this peer connected from (or empty when
    /// they've never connected). Empty string is the GObject-
    /// idiomatic stand-in for `Option::None` since the property
    /// macro doesn't support `Option`.
    #[property(name = "last-addr", get, set, type = String)]
    pub last_addr: RefCell<String>,
    /// mDNS-discovered hostname for `last_addr`, if known. Empty
    /// = no hostname resolution available.
    #[property(name = "last-hostname", get, set, type = String)]
    pub last_hostname: RefCell<String>,
    /// Whether this peer's clipboard text should be applied to
    /// the local clipboard. Mirrors
    /// [`roamkey_ipc::IncomingPeerConfig::clipboard_receive`].
    #[property(name = "clipboard-receive", get, set, type = bool)]
    pub clipboard_receive: Cell<bool>,
    /// Whether this device's clipboard changes are sent back to this
    /// peer over its incoming connection. Mirrors
    /// [`roamkey_ipc::IncomingPeerConfig::clipboard_send`].
    #[property(name = "clipboard-send", get, set, type = bool)]
    pub clipboard_send: Cell<bool>,
    /// Whether this device's files may be sent to this peer. Mirrors
    /// [`roamkey_ipc::IncomingPeerConfig::file_send`].
    #[property(name = "file-send", get, set, type = bool)]
    pub file_send: Cell<bool>,
    /// Whether files from this peer may be received. Mirrors
    /// [`roamkey_ipc::IncomingPeerConfig::file_receive`].
    #[property(name = "file-receive", get, set, type = bool)]
    pub file_receive: Cell<bool>,
    /// Peer file-transfer support: 0 = unknown, 1 = supported,
    /// 2 = unsupported (see `client_object::FILE_SUPPORT_*`). Driven by
    /// `FrontendEvent::IncomingPeerFileTransfer`, not by config.
    #[property(name = "file-transfer-support", get, set, type = u32, maximum = 2)]
    pub file_transfer_support: Cell<u32>,
}

impl Default for KeyObject {
    fn default() -> Self {
        Self {
            description: RefCell::new(String::new()),
            fingerprint: RefCell::new(String::new()),
            natural_scroll: Cell::new(false),
            mouse_sensitivity: Cell::new(1.0),
            last_addr: RefCell::new(String::new()),
            last_hostname: RefCell::new(String::new()),
            clipboard_receive: Cell::new(false),
            clipboard_send: Cell::new(false),
            file_send: Cell::new(false),
            file_receive: Cell::new(false),
            file_transfer_support: Cell::new(0),
        }
    }
}

#[glib::object_subclass]
impl ObjectSubclass for KeyObject {
    const NAME: &'static str = "KeyObject";
    type Type = super::KeyObject;
}

#[glib::derived_properties]
impl ObjectImpl for KeyObject {}
