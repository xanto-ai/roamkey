//! The card about new versions of RoamKey (feature 015, U12), above every
//! screen of the main window: a new version, how far each computer is, the
//! countdown, what to do when a computer is not ready, and the results.
//!
//! What it shows comes from the daemon as one [`UpdateView`] each time
//! (`update_card/model.rs` turns it into texts and buttons). The widgets stay
//! the same from one view to the next, so that a click or the keyboard focus
//! survives the updates that come every second.
//!
//! The home and member screens are small and cannot grow. There the texts of
//! a new version take the place of the screen while the user reads them, and
//! next to a question about a host only the title is left ([`Place`]).

mod model;
mod wrap_box;

use std::{
    cell::{Cell, OnceCell, RefCell},
    rc::Rc,
};

use gtk::{glib, prelude::*, subclass::prelude::*};
use roamkey_ipc::{FrontendRequest, update::UpdateView};

use self::model::{Button, Card, Row, Title, Tone};
use self::wrap_box::WrapBox;
use crate::device_tile::STATUS_CSS_CLASSES;
use crate::i18n::{self, tr};

pub use self::model::{Seen, can_check, check_row};

/// How much room the card has.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Place {
    /// The host screen: buttons next to the title, computers in columns.
    #[default]
    Wide,
    /// The home and member screens.
    Narrow,
    /// The same, together with a question that needs the room: only the
    /// title, until the user asks for more.
    Tight,
}

/// Height of the scrolling part: the list of computers, or the text about
/// the new version (and the list).
fn body_height(place: Place, expanded: bool) -> i32 {
    match (place, expanded) {
        (Place::Wide, false) => 132,
        (Place::Wide, true) => 236,
        (_, false) => 92,
        // The screen below is hidden meanwhile.
        (_, true) => 240,
    }
}

type RequestHandler = Rc<dyn Fn(FrontendRequest)>;
type ChangeHandler = Rc<dyn Fn()>;

mod imp {
    use super::*;

    #[derive(Default)]
    pub struct UpdateCard {
        pub view: RefCell<Option<UpdateView>>,
        /// The user looked for a new version: show also one they skipped.
        pub asked: Cell<bool>,
        pub card: RefCell<Option<Card>>,
        pub place: Cell<Place>,
        /// Showing what is new, or everything there is ([`Place::Tight`]).
        pub expanded: Cell<bool>,
        pub widgets: OnceCell<Widgets>,
        pub request_handler: RefCell<Option<RequestHandler>>,
        pub change_handler: RefCell<Option<ChangeHandler>>,
        pub(super) language_handle: RefCell<Option<i18n::ChangedHandle>>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for UpdateCard {
        const NAME: &'static str = "RoamKeyUpdateCard";
        type Type = super::UpdateCard;
        type ParentType = gtk::Widget;

        fn class_init(klass: &mut Self::Class) {
            klass.set_layout_manager_type::<gtk::BinLayout>();
            klass.set_css_name("updatecard");
            klass.set_accessible_role(gtk::AccessibleRole::Group);
        }
    }

    impl ObjectImpl for UpdateCard {
        fn constructed(&self) {
            self.parent_constructed();
            self.obj().setup();
        }

        fn dispose(&self) {
            while let Some(child) = self.obj().first_child() {
                child.unparent();
            }
        }
    }

    impl WidgetImpl for UpdateCard {}
}

glib::wrapper! {
    pub struct UpdateCard(ObjectSubclass<imp::UpdateCard>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

pub struct Widgets {
    root: gtk::Box,
    /// The texts and, in a wide card, the buttons.
    head: gtk::Box,
    dot: gtk::Box,
    title: gtk::Label,
    lines: [gtk::Label; MAX_LINES],
    progress: gtk::ProgressBar,
    body: gtk::ScrolledWindow,
    list: gtk::FlowBox,
    notes: gtk::Label,
    actions: WrapBox,
    toggle: gtk::Button,
    buttons: Vec<(Button, gtk::Button)>,
}

const MAX_LINES: usize = 4;

fn label(classes: &[&str]) -> gtk::Label {
    let label = gtk::Label::new(None);
    label.set_wrap(true);
    label.set_wrap_mode(gtk::pango::WrapMode::WordChar);
    label.set_xalign(0.0);
    label.set_css_classes(classes);
    label
}

fn dot() -> gtk::Box {
    let dot = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    dot.set_valign(gtk::Align::Start);
    dot.set_margin_top(6);
    dot.add_css_class("status-dot");
    dot
}

fn set_tone(dot: &gtk::Box, tone: Tone) {
    for class in STATUS_CSS_CLASSES {
        if class != tone.css_class() {
            dot.remove_css_class(class);
        }
    }
    dot.add_css_class(tone.css_class());
}

/// Show `text`, or nothing at all.
fn set_line(label: &gtk::Label, text: Option<&str>) {
    label.set_text(text.unwrap_or_default());
    label.set_visible(text.is_some());
}

impl Widgets {
    fn new() -> Self {
        let root = gtk::Box::new(gtk::Orientation::Vertical, 10);
        root.add_css_class("card");
        root.add_css_class("update-card");

        let head = gtk::Box::new(gtk::Orientation::Horizontal, 16);
        let marked = gtk::Box::new(gtk::Orientation::Horizontal, 10);
        marked.set_hexpand(true);
        marked.set_valign(gtk::Align::Center);
        let dot = dot();
        marked.append(&dot);
        let texts = gtk::Box::new(gtk::Orientation::Vertical, 2);
        texts.set_hexpand(true);
        texts.set_valign(gtk::Align::Center);
        let title = label(&["heading"]);
        texts.append(&title);
        let lines = std::array::from_fn(|_| label(&["caption", "update-line"]));
        for line in &lines {
            texts.append(line);
        }
        marked.append(&texts);
        head.append(&marked);
        root.append(&head);

        let progress = gtk::ProgressBar::new();
        root.append(&progress);

        let list = gtk::FlowBox::new();
        list.set_selection_mode(gtk::SelectionMode::None);
        list.set_homogeneous(true);
        list.set_min_children_per_line(1);
        list.set_column_spacing(8);
        list.set_row_spacing(2);
        // Nothing in it to use, so the keyboard goes past it.
        list.set_can_focus(false);
        let notes = label(&["update-notes"]);
        let content = gtk::Box::new(gtk::Orientation::Vertical, 10);
        content.append(&notes);
        content.append(&list);
        let body = gtk::ScrolledWindow::new();
        body.set_hscrollbar_policy(gtk::PolicyType::Never);
        body.set_propagate_natural_height(true);
        // A scrollbar that stays tells that there is more.
        body.set_overlay_scrolling(false);
        body.set_child(Some(&content));
        root.append(&body);

        let actions = WrapBox::default();
        actions.set_valign(gtk::Align::Center);
        let toggle = gtk::Button::new();
        toggle.add_css_class("flat");
        actions.append(&toggle);
        let buttons = Button::ALL
            .map(|which| {
                let button = gtk::Button::new();
                i18n::bind(&button, "label", which.key());
                if which.is_suggested() {
                    button.add_css_class("suggested-action");
                } else if which == Button::Skip {
                    button.add_css_class("flat");
                }
                actions.append(&button);
                (which, button)
            })
            .into();
        head.append(&actions);

        Widgets {
            root,
            head,
            dot,
            title,
            lines,
            progress,
            body,
            list,
            notes,
            actions,
            toggle,
            buttons,
        }
    }

    /// The buttons go next to the texts, or below everything where the card
    /// is narrow and has more than a title.
    fn place_actions(&self, narrow: bool, title_only: bool) {
        let below = narrow && !title_only;
        let parent = if below { &self.root } else { &self.head };
        if self.actions.parent().as_ref() != Some(parent.upcast_ref()) {
            self.actions.unparent();
            parent.append(&self.actions);
        }
        self.actions.set_wrap(below);
        self.list
            .set_max_children_per_line(if narrow { 1 } else { 3 });
    }

    fn show_rows(&self, rows: &[Row]) {
        let mut child = self.list.first_child();
        for row in rows {
            let widget = match child.take() {
                Some(widget) => widget,
                None => {
                    let widget = row_widget();
                    self.list.append(&widget);
                    widget.upcast()
                }
            };
            fill_row(&widget, row);
            child = widget.next_sibling();
        }
        while let Some(extra) = child {
            child = extra.next_sibling();
            self.list.remove(&extra);
        }
        self.list.set_visible(!rows.is_empty());
    }
}

/// A dot, the name and version, and below them how the computer is doing.
fn row_widget() -> gtk::FlowBoxChild {
    let row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    row.append(&dot());
    let texts = gtk::Box::new(gtk::Orientation::Vertical, 0);
    texts.set_hexpand(true);
    let first = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    let name = gtk::Label::new(None);
    name.add_css_class("update-name");
    name.set_xalign(0.0);
    name.set_ellipsize(gtk::pango::EllipsizeMode::End);
    first.append(&name);
    first.append(&label(&["caption", "dim-label", "numeric"]));
    texts.append(&first);
    for _ in 0..2 {
        let note = label(&["caption", "update-line"]);
        // Decides how many columns there are.
        note.set_width_chars(30);
        note.set_max_width_chars(36);
        texts.append(&note);
    }
    row.append(&texts);
    let child = gtk::FlowBoxChild::new();
    child.set_focusable(false);
    child.set_child(Some(&row));
    child
}

fn fill_row(widget: &gtk::Widget, row: &Row) {
    let content = widget.first_child().expect("made by row_widget");
    let dot = content.first_child().and_downcast::<gtk::Box>();
    set_tone(&dot.expect("made by row_widget"), row.tone());
    let texts = content.last_child().expect("made by row_widget");
    let first = texts.first_child().expect("made by row_widget");
    let set = |label: Option<gtk::Widget>, text: Option<&str>| {
        let label = label.and_downcast::<gtk::Label>();
        set_line(&label.expect("made by row_widget"), text);
    };
    set(first.first_child(), Some(&row.name_text()));
    set(first.last_child(), row.version.as_deref());
    let notes: Vec<String> = row.notes.iter().map(|n| n.text()).collect();
    let second = first.next_sibling();
    let third = second.as_ref().and_then(|w| w.next_sibling());
    set(second, notes.first().map(String::as_str));
    set(third, notes.get(1).map(String::as_str));
}

impl UpdateCard {
    fn setup(&self) {
        let imp = self.imp();
        let widgets = Widgets::new();
        widgets.root.set_parent(self);
        widgets.toggle.connect_clicked(glib::clone!(
            #[weak(rename_to = card)]
            self,
            move |_| card.set_expanded(!card.imp().expanded.get())
        ));
        for (which, button) in &widgets.buttons {
            let which = *which;
            button.connect_clicked(glib::clone!(
                #[weak(rename_to = card)]
                self,
                move |_| card.clicked(which)
            ));
        }
        imp.widgets
            .set(widgets)
            .unwrap_or_else(|_| unreachable!("set up once"));
        self.set_visible(false);
        let handle = i18n::connect_changed(glib::clone!(
            #[weak(rename_to = card)]
            self,
            move || card.refresh()
        ));
        imp.language_handle.replace(Some(handle));
    }

    /// Install the receiver of what the buttons ask the daemon for.
    pub fn connect_request(&self, f: impl Fn(FrontendRequest) + 'static) {
        self.imp().request_handler.replace(Some(Rc::new(f)));
    }

    /// Call `f` whenever the card appears, goes away, or needs more or less
    /// room.
    pub fn connect_changed(&self, f: impl Fn() + 'static) {
        self.imp().change_handler.replace(Some(Rc::new(f)));
    }

    pub fn set_view(&self, view: UpdateView) {
        self.imp().view.replace(Some(view));
        self.refresh();
    }

    /// The user looked for a new version: from now on also show one they
    /// skipped, until they skip it again.
    pub fn set_asked(&self) {
        self.imp().asked.set(true);
        self.refresh();
    }

    pub fn set_place(&self, place: Place) {
        if self.imp().place.replace(place) != place {
            self.refresh();
        }
    }

    /// Whether the card takes the place of the screen below it, for as long
    /// as the user reads the text.
    pub fn fills_window(&self) -> bool {
        let imp = self.imp();
        self.get_visible() && imp.expanded.get() && imp.place.get() != Place::Wide
    }

    /// The new version the user can decide on, while the card is about one.
    pub fn offered_version(&self) -> Option<String> {
        let card = self.imp().card.borrow();
        card.as_ref().filter(|c| c.offer).map(|c| c.version.clone())
    }

    /// Show what is new, as the user does with the button for it.
    #[doc(hidden)]
    pub fn expand(&self) {
        self.set_expanded(true);
    }

    fn set_expanded(&self, expanded: bool) {
        self.imp().expanded.set(expanded);
        self.refresh();
    }

    fn clicked(&self, which: Button) {
        let imp = self.imp();
        if which == Button::Page {
            let view = imp.view.borrow();
            let offer = view.as_ref().and_then(|v| v.offer.as_ref());
            if let Some(page) = offer.and_then(model::page) {
                let window = self.root().and_downcast::<gtk::Window>();
                gtk::show_uri(window.as_ref(), page, 0);
            }
            return;
        }
        let request = imp.card.borrow().as_ref().and_then(|c| c.request(which));
        if which == Button::Skip {
            imp.asked.set(false);
        }
        let handler = imp.request_handler.borrow().clone();
        match (request, handler) {
            (Some(request), Some(handler)) => handler(request),
            (request, _) => log::debug!("update card: no receiver for {request:?}"),
        }
        // A version that was skipped before stays skipped, so that the
        // daemon has no reason to send a new view.
        if which == Button::Skip {
            self.refresh();
        }
    }

    fn refresh(&self) {
        let imp = self.imp();
        let view = imp.view.borrow();
        let card = view.as_ref().and_then(|v| model::card(v, imp.asked.get()));
        let offer = view.as_ref().and_then(|v| v.offer.as_ref());
        let same = |old: &Card, new: &Card| old.version == new.version && old.offer == new.offer;
        let goes_on = matches!((&*imp.card.borrow(), &card), (Some(a), Some(b)) if same(a, b));
        if !goes_on {
            imp.expanded.set(false);
        }
        if let Some(card) = &card {
            let notes = offer
                .filter(|_| card.offer)
                .and_then(|o| model::notes(o, i18n::current_language()));
            let page = offer.and_then(model::page).is_some();
            self.show(card, notes, page);
        }
        self.set_visible(card.is_some());
        drop(view);
        imp.card.replace(card);
        let handler = imp.change_handler.borrow().clone();
        if let Some(handler) = handler {
            handler();
        }
    }

    fn show(&self, card: &Card, notes: Option<&str>, page: bool) {
        let imp = self.imp();
        let widgets = imp.widgets.get().expect("set up");
        let place = imp.place.get();
        let tight = place == Place::Tight;
        let can_expand = tight || notes.is_some();
        let expanded = imp.expanded.get() && can_expand;
        imp.expanded.set(expanded);
        let title_only = tight && !expanded;
        widgets.place_actions(place != Place::Wide, title_only);
        if title_only {
            widgets.root.add_css_class("title-only");
        } else {
            widgets.root.remove_css_class("title-only");
        }

        let title = card.title.text();
        set_tone(&widgets.dot, card.tone);
        widgets.title.set_text(&title);
        self.update_property(&[gtk::accessible::Property::Label(&title)]);
        for (i, label) in widgets.lines.iter().enumerate() {
            let line = card.lines.get(i).filter(|_| !title_only);
            set_line(label, line.map(|l| l.text()).as_deref());
        }

        let progress = card.progress.filter(|_| !title_only);
        widgets.progress.set_visible(progress.is_some());
        widgets.progress.set_fraction(progress.unwrap_or(0.0));
        widgets
            .progress
            .update_property(&[gtk::accessible::Property::Label(&title)]);

        let rows = if title_only { &[][..] } else { &card.rows };
        widgets.show_rows(rows);
        let notes = notes.filter(|_| expanded);
        set_line(&widgets.notes, notes);
        widgets
            .body
            .set_visible(!rows.is_empty() || notes.is_some());
        widgets
            .body
            .set_max_content_height(body_height(place, expanded));

        // The countdown does not wait for the user to ask for more.
        let urgent = title_only && matches!(card.title, Title::Countdown(_));
        let toggle = can_expand && !urgent;
        widgets.toggle.set_visible(toggle);
        widgets.toggle.set_label(&tr!(if expanded {
            "update-less"
        } else if tight {
            "update-details"
        } else {
            "update-whats-new"
        }));
        widgets
            .toggle
            .update_state(&[gtk::accessible::State::Expanded(Some(expanded))]);
        for (which, button) in &widgets.buttons {
            let wanted = card.buttons.contains(which) && (page || *which != Button::Page);
            button.set_visible(wanted && (!title_only || urgent));
            if *which == Button::Page {
                // It stands out when there is nothing to do here.
                if card.buttons.iter().any(|b| b.is_suggested()) {
                    button.add_css_class("flat");
                } else {
                    button.remove_css_class("flat");
                }
            }
        }
        let any_button = toggle || widgets.buttons.iter().any(|(_, b)| b.get_visible());
        widgets.actions.set_visible(any_button);
    }
}
