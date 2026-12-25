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
use crate::pending_card::PendingCard;
use crate::radar::Radar;
use crate::update_card::{Seen, UpdateCard};

use super::{GhostPlace, Guide, GuideWait, PendingDrag};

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
    /// New versions, above every screen.
    #[template_child]
    pub update_card: TemplateChild<UpdateCard>,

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
    /// The whole host screen, with `drag_layer` on top.
    #[template_child]
    pub host_overlay: TemplateChild<gtk::Overlay>,
    #[template_child]
    pub canvas_area: TemplateChild<gtk::Overlay>,
    /// Holds the computers waiting to be added; scrolls when there are
    /// many, so the canvas always stays.
    #[template_child]
    pub pending_scroller: TemplateChild<gtk::ScrolledWindow>,
    #[template_child]
    pub pending_title: TemplateChild<gtk::Label>,
    /// One `PendingCard` per computer waiting to be added.
    #[template_child]
    pub pending_cards: TemplateChild<gtk::FlowBox>,
    /// Above everything on the host screen, never takes the pointer.
    #[template_child]
    pub drag_layer: TemplateChild<gtk::Fixed>,
    /// Follows the pointer while a card is dragged.
    #[template_child]
    pub drag_ghost: TemplateChild<DeviceTile>,
    /// The guide animation: a see-through copy of the first card and a
    /// pointer on it.
    #[template_child]
    pub guide_tile: TemplateChild<DeviceTile>,
    #[template_child]
    pub guide_pointer: TemplateChild<gtk::DrawingArea>,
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
    /// Fingerprints a request was sent for (added, added at a place, not
    /// added), with the time; their cards stay grey for a few seconds or
    /// until the daemon's next list drops them.
    pub answered: RefCell<HashMap<String, std::time::Instant>>,
    /// The cards in `pending_cards`, in the order shown.
    pub cards: RefCell<Vec<PendingCard>>,
    /// The card being dragged towards the canvas.
    pub(super) pending_drag: RefCell<Option<PendingDrag>>,
    /// Where `drag_ghost` was put last.
    pub(super) ghost_at: Cell<GhostPlace>,
    /// `drag_ghost` flying back to its card after a drag that added nothing.
    pub(super) ghost_return: RefCell<Option<adw::TimedAnimation>>,
    /// The guide animation while it plays.
    pub(super) guide: RefCell<Option<Guide>>,
    /// A guide about to start: after a new card, or once the pointer has
    /// rested on a card.
    pub(super) guide_wait: RefCell<Option<GuideWait>>,
    /// A new card has not had its guide yet (e.g. the window was hidden).
    pub guide_due: Cell<bool>,
    /// A computer was dragged in since the program started: the user knows
    /// how. In memory only.
    pub guide_taught: Cell<bool>,
    /// The dashed box shown instead of the guide while animations are off.
    pub guide_static: Cell<bool>,
    /// Examples: no timers and no animation clock, see `set_guide_manual`.
    pub guide_manual: Cell<bool>,
    pub require_join_confirm: Cell<bool>,
    /// `None` until the daemon reported it (V09).
    pub takeover: Cell<Option<TakeOverStatus>>,
    pub request_handler: RefCell<Option<RequestHandler>>,
    /// Which new version the daemon knows the user has seen.
    pub update_seen: RefCell<Seen>,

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
        UpdateCard::ensure_type();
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

impl WidgetImpl for MainWindow {
    fn map(&self) {
        self.parent_map();
        self.obj().guide_resume();
        self.obj().report_update_seen(true);
    }

    fn unmap(&self) {
        // Nothing plays, and nothing is dragged, in a window nobody sees.
        let obj = self.obj();
        obj.guide_cancel();
        obj.cancel_pending_drag();
        obj.report_update_seen(false);
        self.parent_unmap();
    }
}
impl WindowImpl for MainWindow {}
impl ApplicationWindowImpl for MainWindow {}
impl AdwApplicationWindowImpl for MainWindow {}
