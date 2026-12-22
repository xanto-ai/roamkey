use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::Rc,
    sync::OnceLock,
};

use adw::subclass::prelude::*;
use glib::subclass::{InitializingObject, Signal};
use gtk::{CompositeTemplate, glib, prelude::*};
use roamkey_ipc::{
    DeviceTile as TileData, FrontendRequest, HostInfo, JoinPrompt, LocalIdentity, OwnerInfo, Role,
    TakeOverStatus, picture::Picture,
};

use crate::arrangement_canvas::ArrangementCanvas;
use crate::device_tile::DeviceTile;
use crate::i18n::ChangedHandle;
use crate::radar::Radar;

/// Receives every request the window wants sent to the daemon.
pub type RequestHandler = Rc<dyn Fn(&super::MainWindow, FrontendRequest)>;

#[derive(CompositeTemplate, Default)]
#[template(resource = "/com/roamkey/RoamKey/main_window.ui")]
pub struct MainWindow {
    #[template_child]
    pub window_title: TemplateChild<adw::WindowTitle>,
    #[template_child]
    pub settings_button: TemplateChild<gtk::Button>,
    #[template_child]
    pub toast_overlay: TemplateChild<adw::ToastOverlay>,
    #[template_child]
    pub stack: TemplateChild<gtk::Stack>,

    // Home
    #[template_child]
    pub home_tile: TemplateChild<DeviceTile>,
    #[template_child]
    pub home_name: TemplateChild<gtk::Label>,
    #[template_child]
    pub home_address: TemplateChild<gtk::Label>,
    #[template_child]
    pub home_card_slot: TemplateChild<gtk::Box>,
    #[template_child]
    pub make_host_button: TemplateChild<gtk::Button>,
    #[template_child]
    pub home_hint: TemplateChild<gtk::Label>,
    #[template_child]
    pub home_status: TemplateChild<gtk::Label>,

    // Host
    #[template_child]
    pub canvas: TemplateChild<ArrangementCanvas>,
    #[template_child]
    pub radar: TemplateChild<Radar>,
    #[template_child]
    pub arrange_hint: TemplateChild<gtk::Label>,
    #[template_child]
    pub discovery_label: TemplateChild<gtk::Label>,
    #[template_child]
    pub troubleshoot_box: TemplateChild<gtk::Box>,
    #[template_child]
    pub troubleshoot_title: TemplateChild<gtk::Label>,
    #[template_child]
    pub troubleshoot_tip1: TemplateChild<gtk::Label>,
    #[template_child]
    pub troubleshoot_tip2: TemplateChild<gtk::Label>,
    #[template_child]
    pub troubleshoot_tip3: TemplateChild<gtk::Button>,
    #[template_child]
    pub approval_box: TemplateChild<gtk::Box>,
    #[template_child]
    pub approval_title: TemplateChild<gtk::Label>,
    #[template_child]
    pub approval_explain: TemplateChild<gtk::Label>,
    #[template_child]
    pub approval_list: TemplateChild<gtk::Box>,
    /// Holds the two lists below; scrolls when there are many computers.
    #[template_child]
    pub pending_scroller: TemplateChild<gtk::ScrolledWindow>,
    /// Computers that have not accepted yet.
    #[template_child]
    pub waiting_list: TemplateChild<gtk::FlowBox>,
    #[template_child]
    pub connected_label: TemplateChild<gtk::Label>,
    #[template_child]
    pub exit_host_button: TemplateChild<gtk::Button>,
    #[template_child]
    pub discover_button: TemplateChild<gtk::Button>,

    // Member
    #[template_child]
    pub member_tile: TemplateChild<DeviceTile>,
    #[template_child]
    pub member_name: TemplateChild<gtk::Label>,
    #[template_child]
    pub member_address: TemplateChild<gtk::Label>,
    #[template_child]
    pub member_status_dot: TemplateChild<gtk::Box>,
    #[template_child]
    pub member_status_title: TemplateChild<gtk::Label>,
    #[template_child]
    pub member_owner: TemplateChild<gtk::Label>,
    #[template_child]
    pub member_hint: TemplateChild<gtk::Label>,
    #[template_child]
    pub disconnect_button: TemplateChild<gtk::Button>,
    #[template_child]
    pub takeover_box: TemplateChild<gtk::Box>,
    #[template_child]
    pub takeover_button: TemplateChild<gtk::Button>,
    #[template_child]
    pub takeover_status: TemplateChild<gtk::Label>,
    #[template_child]
    pub member_card_slot: TemplateChild<gtk::Box>,

    // State mirrored from the daemon (V01–V07, V09, V13).
    pub identity: RefCell<Option<LocalIdentity>>,
    pub role: Cell<Role>,
    pub owner: RefCell<Option<OwnerInfo>>,
    pub hosts: RefCell<Vec<HostInfo>>,
    pub prompt: RefCell<JoinPrompt>,
    pub devices: RefCell<Vec<TileData>>,
    /// Real wallpapers by normalised fingerprint, this computer's own
    /// included (V13). In memory only.
    pub pictures: RefCell<HashMap<String, Picture>>,
    pub discovering: Cell<bool>,
    /// New devices reported by the last finished round, until the next
    /// round starts or the role changes.
    pub last_round: Cell<Option<u32>>,
    /// How many of `last_round` were still waiting to be allowed when the
    /// round ended.
    pub last_awaiting: Cell<u32>,
    /// Fingerprints whose Allow/Ignore was clicked, with the click time;
    /// their buttons stay grey for a few seconds or until the daemon's
    /// next list drops the row.
    pub answered: RefCell<HashMap<String, std::time::Instant>>,
    pub require_join_confirm: Cell<bool>,
    /// `None` until the daemon reported it (V09).
    pub takeover: Cell<Option<TakeOverStatus>>,
    pub request_handler: RefCell<Option<RequestHandler>>,

    pub(super) language_handle: RefCell<Option<ChangedHandle>>,
    /// For the title of the last "Remove “X”?" question.
    pub(super) remove_dialog_handle: RefCell<Option<ChangedHandle>>,
}

#[glib::object_subclass]
impl ObjectSubclass for MainWindow {
    // Must match the `class` attribute of the template.
    const NAME: &'static str = "RoamKeyMainWindow";
    type Type = super::MainWindow;
    type ParentType = adw::ApplicationWindow;

    fn class_init(klass: &mut Self::Class) {
        DeviceTile::ensure_type();
        Radar::ensure_type();
        ArrangementCanvas::ensure_type();
        klass.bind_template();
    }

    fn instance_init(obj: &InitializingObject<Self>) {
        obj.init_template();
    }
}

impl ObjectImpl for MainWindow {
    fn signals() -> &'static [Signal] {
        static SIGNALS: OnceLock<Vec<Signal>> = OnceLock::new();
        SIGNALS.get_or_init(|| {
            vec![
                // The gear button (or the "add by IP address" tip).
                Signal::builder("open-settings").build(),
                // "Details…" on a tile; payload is the connection handle.
                Signal::builder("open-device-settings")
                    .param_types([u64::static_type()])
                    .build(),
            ]
        })
    }

    fn constructed(&self) {
        self.parent_constructed();
        self.obj().setup();
    }
}

impl WidgetImpl for MainWindow {}
impl WindowImpl for MainWindow {}
impl ApplicationWindowImpl for MainWindow {}
impl AdwApplicationWindowImpl for MainWindow {}
