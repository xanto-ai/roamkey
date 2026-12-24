//! A computer waiting to be added (feature 013): a card below the host's
//! arrangement canvas that looks like the tiles on it. Inside is a
//! [`DeviceTile`] of the same size showing the blurred wallpaper the computer
//! announces (the real picture only comes once it is added), its name,
//! "OS · address" and the status "Waiting to be added".
//!
//! The card adds nothing itself. It reports what the user does and the main
//! window decides: dragging it (`drag-begin`, `drag-update`, `drag-end`),
//! "Add" and "Don't Add" in its menu (`admit`, `dismiss`), and the round
//! button in its corner (`dismiss`). The pointer is followed with a plain
//! `GestureDrag`: a system drag session would be picked up by the file
//! transfer's drag detection, and could not be driven in `ui_selftest`.
//!
//! The card is a `GtkFlowBoxChild`, so the arrow keys and Tab walk the cards
//! the way they walk any list.

use std::{
    cell::{Cell, OnceCell, RefCell},
    sync::OnceLock,
};

use gtk::{gdk, gio, glib, glib::subclass::Signal, graphene, prelude::*, subclass::prelude::*};

use crate::arrangement_canvas::exceeds_drag_threshold;
use crate::device_tile::{DeviceTile, TileInfo};
use crate::i18n::tr;

/// Name of the action group the card installs on itself for its menu.
const ACTION_GROUP: &str = "card";
pub const ACTION_ADMIT: &str = "card.admit";
pub const ACTION_DISMISS: &str = "card.dismiss";

/// CSS classes the card toggles on itself (see `style.css`).
pub const CLASS_DRAGGING: &str = "dragging";
pub const CLASS_BUSY: &str = "busy";

mod imp {
    use super::*;

    /// A press on the card, possibly turned into a drag.
    #[derive(Clone, Copy, Debug)]
    pub struct Press {
        /// Where the card was pressed, in its own coordinates.
        pub start: (f64, f64),
        pub active: bool,
    }

    #[derive(Default)]
    pub struct PendingCard {
        pub fingerprint: RefCell<String>,
        pub info: RefCell<TileInfo>,
        pub tile: DeviceTile,
        pub close: gtk::Button,
        pub popover: OnceCell<gtk::PopoverMenu>,
        pub press: Cell<Option<Press>>,
        pub gesture: OnceCell<gtk::GestureDrag>,
        /// Position among the cards, for the list's sort function.
        pub rank: Cell<u32>,
        /// The pointer is on the card.
        pub hovered: Cell<bool>,
        /// The keyboard focus is on the card or on its round button.
        pub focused: Cell<bool>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for PendingCard {
        const NAME: &'static str = "RoamKeyPendingCard";
        type Type = super::PendingCard;
        type ParentType = gtk::FlowBoxChild;

        fn class_init(klass: &mut Self::Class) {
            klass.set_css_name("pendingcard");
        }
    }

    impl ObjectImpl for PendingCard {
        fn signals() -> &'static [Signal] {
            static SIGNALS: OnceLock<Vec<Signal>> = OnceLock::new();
            SIGNALS.get_or_init(|| {
                vec![
                    // The press moved past the drag threshold.
                    Signal::builder("drag-begin").build(),
                    // Where the pointer is, in the card's own coordinates
                    // (the pressed point plus the distance moved).
                    Signal::builder("drag-update")
                        .param_types([f64::static_type(), f64::static_type()])
                        .build(),
                    // `true` when the drag was abandoned rather than let go.
                    Signal::builder("drag-end")
                        .param_types([bool::static_type()])
                        .build(),
                    // "Add" in the menu.
                    Signal::builder("admit").build(),
                    // "Don't Add" in the menu, or the round button.
                    Signal::builder("dismiss").build(),
                    // The pointer came onto the card (`true`) or left it.
                    Signal::builder("hover")
                        .param_types([bool::static_type()])
                        .build(),
                    // The card was pressed or its menu opened.
                    Signal::builder("engaged").build(),
                ]
            })
        }

        fn constructed(&self) {
            self.parent_constructed();
            let obj = self.obj();
            obj.set_cursor_from_name(Some("grab"));

            self.close.set_icon_name("process-stop-symbolic");
            self.close.add_css_class("pending-close");
            self.close.set_halign(gtk::Align::Start);
            self.close.set_valign(gtk::Align::Start);
            self.close.set_cursor_from_name(Some("default"));
            self.close.connect_clicked(glib::clone!(
                #[weak]
                obj,
                move |_| obj.emit_by_name::<()>("dismiss", &[])
            ));
            // `GtkFixed` gives the tile its minimum size, as the canvas
            // does: a long status text must not make a card wider than the
            // tiles above it.
            let frame = gtk::Fixed::new();
            frame.put(&self.tile, 0.0, 0.0);
            let overlay = gtk::Overlay::new();
            overlay.set_child(Some(&frame));
            overlay.add_overlay(&self.close);
            obj.set_child(Some(&overlay));

            let popover = gtk::PopoverMenu::from_model(None::<&gio::MenuModel>);
            popover.set_parent(&*obj);
            popover.set_has_arrow(true);
            popover.set_position(gtk::PositionType::Bottom);
            popover.connect_show(glib::clone!(
                #[weak]
                obj,
                move |_| obj.emit_by_name::<()>("engaged", &[])
            ));
            let _ = self.popover.set(popover);

            self.install_actions();
            self.install_controllers();
            obj.apply_texts();
            obj.update_close();
        }

        fn dispose(&self) {
            if let Some(popover) = self.popover.get() {
                popover.unparent();
            }
        }
    }

    impl WidgetImpl for PendingCard {}
    impl FlowBoxChildImpl for PendingCard {}

    impl PendingCard {
        fn install_actions(&self) {
            let obj = self.obj();
            let group = gio::SimpleActionGroup::new();
            for (name, signal) in [("admit", "admit"), ("dismiss", "dismiss")] {
                let action = gio::SimpleAction::new(name, None);
                action.connect_activate(glib::clone!(
                    #[weak]
                    obj,
                    move |_, _| obj.emit_by_name::<()>(signal, &[])
                ));
                group.add_action(&action);
            }
            obj.insert_action_group(ACTION_GROUP, Some(&group));
        }

        fn install_controllers(&self) {
            let obj = self.obj();

            let drag = gtk::GestureDrag::new();
            drag.connect_drag_begin(glib::clone!(
                #[weak]
                obj,
                move |g, x, y| {
                    if !obj.press((x, y)) {
                        g.set_state(gtk::EventSequenceState::Denied);
                    }
                }
            ));
            drag.connect_drag_update(glib::clone!(
                #[weak]
                obj,
                move |g, dx, dy| {
                    if obj.motion((dx, dy)) {
                        g.set_state(gtk::EventSequenceState::Claimed);
                    }
                }
            ));
            drag.connect_drag_end(glib::clone!(
                #[weak]
                obj,
                move |_, _, _| obj.finish(false)
            ));
            drag.connect_cancel(glib::clone!(
                #[weak]
                obj,
                move |_, _| obj.finish(true)
            ));
            obj.add_controller(drag.clone());
            let _ = self.gesture.set(drag);

            // The secondary button, or whatever else the system uses to ask
            // for a context menu.
            let click = gtk::GestureClick::new();
            click.set_button(0);
            click.connect_pressed(glib::clone!(
                #[weak]
                obj,
                move |gesture, _, x, y| {
                    let menu = gesture
                        .current_event()
                        .is_some_and(|event| event.triggers_context_menu());
                    if menu && obj.is_sensitive() {
                        gesture.set_state(gtk::EventSequenceState::Claimed);
                        obj.popup_menu_at(Some((x, y)));
                    }
                }
            ));
            obj.add_controller(click);

            let keys = gtk::EventControllerKey::new();
            keys.connect_key_pressed(glib::clone!(
                #[weak]
                obj,
                #[upgrade_or]
                glib::Propagation::Proceed,
                move |_, key, _, state| {
                    // Keys from the round button and from the open menu
                    // bubble up here too; they are theirs.
                    if !obj.is_focus() || !opens_menu(key, state) {
                        return glib::Propagation::Proceed;
                    }
                    obj.popup_menu();
                    glib::Propagation::Stop
                }
            ));
            obj.add_controller(keys);

            let pointer = gtk::EventControllerMotion::new();
            pointer.connect_enter(glib::clone!(
                #[weak]
                obj,
                move |_, _, _| obj.set_hovered(true)
            ));
            pointer.connect_leave(glib::clone!(
                #[weak]
                obj,
                move |_| obj.set_hovered(false)
            ));
            obj.add_controller(pointer);

            let focus = gtk::EventControllerFocus::new();
            focus.connect_enter(glib::clone!(
                #[weak]
                obj,
                move |_| obj.set_focused(true)
            ));
            focus.connect_leave(glib::clone!(
                #[weak]
                obj,
                move |_| obj.set_focused(false)
            ));
            obj.add_controller(focus);
        }
    }
}

/// Whether a key press on a focused card asks for its menu: Return, Space,
/// the Menu key, or Shift+F10.
pub fn opens_menu(key: gdk::Key, state: gdk::ModifierType) -> bool {
    let shift = state.contains(gdk::ModifierType::SHIFT_MASK);
    let other = gdk::ModifierType::CONTROL_MASK
        | gdk::ModifierType::ALT_MASK
        | gdk::ModifierType::SUPER_MASK
        | gdk::ModifierType::META_MASK;
    if state.intersects(other) {
        return false;
    }
    match key {
        gdk::Key::Return | gdk::Key::KP_Enter | gdk::Key::space | gdk::Key::Menu => !shift,
        gdk::Key::F10 => shift,
        _ => false,
    }
}

/// The card's menu: "Add" (allowed and placed automatically) and
/// "Don't Add".
pub fn menu_model() -> gio::Menu {
    let model = gio::Menu::new();
    let section = gio::Menu::new();
    section.append(Some(&tr!("host-pending-admit")), Some(ACTION_ADMIT));
    section.append(Some(&tr!("host-pending-dismiss")), Some(ACTION_DISMISS));
    model.append_section(None, &section);
    model
}

glib::wrapper! {
    pub struct PendingCard(ObjectSubclass<imp::PendingCard>)
        @extends gtk::FlowBoxChild, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl PendingCard {
    /// A card for the computer with this certificate fingerprint.
    pub fn new(fingerprint: &str) -> Self {
        let card: Self = glib::Object::new();
        card.imp().fingerprint.replace(fingerprint.to_owned());
        card
    }

    pub fn fingerprint(&self) -> String {
        self.imp().fingerprint.borrow().clone()
    }

    /// What the card shows; the same as a canvas tile would.
    pub fn set_info(&self, info: &TileInfo) {
        let imp = self.imp();
        if *imp.info.borrow() == *info {
            return;
        }
        imp.info.replace(info.clone());
        imp.tile.set_info(info);
        self.apply_texts();
    }

    pub fn info(&self) -> TileInfo {
        self.imp().info.borrow().clone()
    }

    /// The tile inside, for the examples that measure or picture it.
    #[doc(hidden)]
    pub fn tile(&self) -> DeviceTile {
        self.imp().tile.clone()
    }

    /// The round "Don't Add" button.
    #[doc(hidden)]
    pub fn close_button(&self) -> gtk::Button {
        self.imp().close.clone()
    }

    /// Whether the round button is shown: only while the pointer is on the
    /// card or the keyboard focus is on the card or the button.
    pub fn close_revealed(&self) -> bool {
        let imp = self.imp();
        imp.hovered.get() || imp.focused.get()
    }

    fn set_hovered(&self, hovered: bool) {
        if self.imp().hovered.replace(hovered) != hovered {
            self.update_close();
            self.emit_by_name::<()>("hover", &[&hovered]);
        }
    }

    fn set_focused(&self, focused: bool) {
        if self.imp().focused.replace(focused) != focused {
            self.update_close();
        }
    }

    fn update_close(&self) {
        let shown = self.close_revealed();
        let close = &self.imp().close;
        close.set_opacity(if shown { 1.0 } else { 0.0 });
        // An invisible button must not swallow a press meant for the card.
        close.set_can_target(shown);
    }

    pub fn rank(&self) -> u32 {
        self.imp().rank.get()
    }

    pub fn set_rank(&self, rank: u32) {
        self.imp().rank.set(rank);
    }

    /// The language changed: set every text again. An open menu stays open.
    pub fn retranslate(&self) {
        self.imp().tile.retranslate();
        self.apply_texts();
    }

    fn apply_texts(&self) {
        let imp = self.imp();
        let dismiss = tr!("host-pending-dismiss");
        imp.close.set_tooltip_text(Some(&dismiss));
        imp.close
            .update_property(&[gtk::accessible::Property::Label(&dismiss)]);
        let name = imp.info.borrow().name.clone();
        let label = tr!("host-pending-card-label", name = name);
        self.update_property(&[gtk::accessible::Property::Label(&label)]);
        if let Some(popover) = imp.popover.get() {
            popover.set_menu_model(Some(&menu_model()));
            if popover.is_visible() {
                // As in `DeviceTile::retranslate`: the focused item is gone.
                popover.child_focus(gtk::DirectionType::TabForward);
            }
        }
    }

    /// Grey the card out while a request for it is on its way: it cannot be
    /// dragged, focused or clicked.
    pub fn set_busy(&self, busy: bool) {
        if busy == self.is_busy() {
            return;
        }
        if busy {
            self.cancel_drag();
            self.add_css_class(CLASS_BUSY);
        } else {
            self.remove_css_class(CLASS_BUSY);
        }
        self.set_sensitive(!busy);
    }

    pub fn is_busy(&self) -> bool {
        self.has_css_class(CLASS_BUSY)
    }

    pub fn is_menu_open(&self) -> bool {
        self.imp().popover.get().is_some_and(|p| p.get_visible())
    }

    /// Open the menu above the card (the keyboard asked for it).
    pub fn popup_menu(&self) {
        self.popup_menu_at(None);
    }

    /// Open the menu at `at` (the card's coordinates), or above the card:
    /// the cards are at the bottom of the window.
    fn popup_menu_at(&self, at: Option<(f64, f64)>) {
        let Some(popover) = self.imp().popover.get() else {
            return;
        };
        let rect = at.map(|(x, y)| gdk::Rectangle::new(x as i32, y as i32, 1, 1));
        popover.set_pointing_to(rect.as_ref());
        popover.set_position(if at.is_some() {
            gtk::PositionType::Bottom
        } else {
            gtk::PositionType::Top
        });
        // So that the keyboard is back on this card once the menu closes.
        self.grab_focus();
        popover.popup();
    }

    // ---- Dragging ----

    /// Whether the card is being dragged (past the threshold).
    pub fn is_dragging(&self) -> bool {
        self.imp().press.get().is_some_and(|p| p.active)
    }

    /// Where the card was pressed, in its own coordinates, while a press or
    /// drag lasts.
    pub fn grab_point(&self) -> Option<(f64, f64)> {
        self.imp().press.get().map(|p| p.start)
    }

    /// Start tracking a press at `p`. `false` when it should be left alone:
    /// on the round button, or while the card is greyed out.
    fn press(&self, p: (f64, f64)) -> bool {
        let imp = self.imp();
        self.emit_by_name::<()>("engaged", &[]);
        if self.is_busy() {
            return false;
        }
        let point = graphene::Point::new(p.0 as f32, p.1 as f32);
        // The button only counts while it is shown.
        if self.close_revealed()
            && imp
                .close
                .compute_bounds(self)
                .is_some_and(|b| b.contains_point(&point))
        {
            return false;
        }
        imp.press.set(Some(imp::Press {
            start: p,
            active: false,
        }));
        true
    }

    /// The pointer moved by `delta` since the press. Returns whether the
    /// press is (now) a drag.
    fn motion(&self, delta: (f64, f64)) -> bool {
        let imp = self.imp();
        let Some(mut press) = imp.press.get() else {
            return false;
        };
        if !press.active {
            if !exceeds_drag_threshold(delta.0, delta.1) {
                return false;
            }
            press.active = true;
            imp.press.set(Some(press));
            self.add_css_class(CLASS_DRAGGING);
            self.set_cursor_from_name(Some("grabbing"));
            self.emit_by_name::<()>("drag-begin", &[]);
            // A handler may have refused the drag.
            if !self.is_dragging() {
                return false;
            }
        }
        let at = (press.start.0 + delta.0, press.start.1 + delta.1);
        self.emit_by_name::<()>("drag-update", &[&at.0, &at.1]);
        true
    }

    /// End of the press: let go, or abandoned (`cancelled`).
    fn finish(&self, cancelled: bool) {
        let Some(press) = self.imp().press.take() else {
            return;
        };
        if press.active {
            self.remove_css_class(CLASS_DRAGGING);
            self.set_cursor_from_name(Some("grab"));
            self.emit_by_name::<()>("drag-end", &[&cancelled]);
        }
    }

    /// Abandon the press or drag (Esc, or the computer is gone); a drag
    /// ends with `drag-end(true)`.
    pub fn cancel_drag(&self) {
        self.finish(true);
        if let Some(gesture) = self.imp().gesture.get() {
            gesture.reset();
        }
    }

    // ---- Signals ----

    pub fn connect_drag_begin<F: Fn(&Self) + 'static>(&self, f: F) -> glib::SignalHandlerId {
        self.connect_plain("drag-begin", f)
    }

    pub fn connect_drag_update<F: Fn(&Self, f64, f64) + 'static>(
        &self,
        f: F,
    ) -> glib::SignalHandlerId {
        self.connect_closure(
            "drag-update",
            false,
            glib::closure_local!(move |card: &Self, x: f64, y: f64| f(card, x, y)),
        )
    }

    pub fn connect_drag_end<F: Fn(&Self, bool) + 'static>(&self, f: F) -> glib::SignalHandlerId {
        self.connect_flag("drag-end", f)
    }

    pub fn connect_admit<F: Fn(&Self) + 'static>(&self, f: F) -> glib::SignalHandlerId {
        self.connect_plain("admit", f)
    }

    pub fn connect_dismiss<F: Fn(&Self) + 'static>(&self, f: F) -> glib::SignalHandlerId {
        self.connect_plain("dismiss", f)
    }

    pub fn connect_hover<F: Fn(&Self, bool) + 'static>(&self, f: F) -> glib::SignalHandlerId {
        self.connect_flag("hover", f)
    }

    pub fn connect_engaged<F: Fn(&Self) + 'static>(&self, f: F) -> glib::SignalHandlerId {
        self.connect_plain("engaged", f)
    }

    fn connect_plain<F: Fn(&Self) + 'static>(&self, name: &str, f: F) -> glib::SignalHandlerId {
        self.connect_closure(
            name,
            false,
            glib::closure_local!(move |card: &Self| f(card)),
        )
    }

    fn connect_flag<F: Fn(&Self, bool) + 'static>(
        &self,
        name: &str,
        f: F,
    ) -> glib::SignalHandlerId {
        self.connect_closure(
            name,
            false,
            glib::closure_local!(move |card: &Self, flag: bool| f(card, flag)),
        )
    }

    // ---- Driving a drag without a pointer (examples) ----

    /// Press at `p` (the card's coordinates); `false` when nothing there
    /// can be dragged.
    #[doc(hidden)]
    pub fn simulate_press(&self, p: (f64, f64)) -> bool {
        self.press(p)
    }

    /// Move the pressed pointer by `delta` pixels from where it was
    /// pressed. Returns whether the press is a drag.
    #[doc(hidden)]
    pub fn simulate_motion(&self, delta: (f64, f64)) -> bool {
        self.motion(delta)
    }

    /// Let go (`drop = true`) or abandon the simulated drag.
    #[doc(hidden)]
    pub fn simulate_release(&self, drop: bool) {
        self.finish(!drop);
    }

    /// The pointer comes onto the card or leaves it.
    #[doc(hidden)]
    pub fn simulate_hover(&self, inside: bool) {
        self.set_hovered(inside);
    }

    /// The keyboard focus comes onto the card (or its button) or leaves.
    #[doc(hidden)]
    pub fn simulate_focus(&self, inside: bool) {
        self.set_focused(inside);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_menu_opens_with_the_usual_keys() {
        let none = gdk::ModifierType::empty();
        let shift = gdk::ModifierType::SHIFT_MASK;
        for key in [
            gdk::Key::Return,
            gdk::Key::KP_Enter,
            gdk::Key::space,
            gdk::Key::Menu,
        ] {
            assert!(opens_menu(key, none), "{key:?}");
            assert!(!opens_menu(key, gdk::ModifierType::CONTROL_MASK));
        }
        assert!(opens_menu(gdk::Key::F10, shift));
        assert!(!opens_menu(gdk::Key::F10, none));
        // Lock keys are not modifiers.
        assert!(opens_menu(gdk::Key::Return, gdk::ModifierType::LOCK_MASK));
        for key in [gdk::Key::Escape, gdk::Key::Tab, gdk::Key::Left, gdk::Key::a] {
            assert!(!opens_menu(key, none), "{key:?}");
        }
    }

    #[test]
    fn menu_texts_exist_in_both_languages() {
        use crate::i18n::{Language, translate_in};
        for lang in [Language::En, Language::ZhHans] {
            for key in [
                "host-pending-admit",
                "host-pending-dismiss",
                "host-pending-card-label",
            ] {
                assert_ne!(translate_in(lang, key, None), key, "{key}");
            }
        }
        assert_eq!(
            translate_in(Language::ZhHans, "host-pending-admit", None),
            "接入"
        );
        assert_eq!(
            translate_in(Language::ZhHans, "host-pending-dismiss", None),
            "不接入"
        );
    }
}
