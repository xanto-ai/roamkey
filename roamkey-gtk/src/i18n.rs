//! Translatable UI text: `roamkey_i18n` plus what only the GTK frontend
//! needs, that is fonts, text direction and refreshing text on screen when
//! the language changes.
//!
//! Text without variables is tied to its widget once, with [`bind`] or
//! [`bind_string_list`]. Everything else uses [`tr!`] and is set again from
//! a [`connect_changed`] callback.

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use adw::prelude::*;
use gtk::glib;

pub(crate) use roamkey_i18n::{Choice, Language, current_language, tr};
#[cfg(test)]
pub(crate) use roamkey_i18n::{set_language_for_tests, translate_in};

/// Number of the handle, and the closure.
type Callback = (u64, Rc<dyn Fn()>);

thread_local! {
    /// `None` until [`init`]: every language counts as usable.
    static USABLE: RefCell<Option<Vec<Language>>> = const { RefCell::new(None) };
    static BINDINGS: RefCell<Vec<Binding>> = const { RefCell::new(Vec::new()) };
    static CALLBACKS: RefCell<Vec<Callback>> = const { RefCell::new(Vec::new()) };
    static NEXT_CALLBACK: Cell<u64> = const { Cell::new(0) };
}

/// Call once, after GTK is initialized and before any window is built.
pub(crate) fn init(choice: Choice) {
    let probe = gtk::Label::new(None);
    let usable = usable_languages(|text| {
        // Pango falls back across all installed fonts, so an unknown glyph
        // means that none of them has the character.
        let layout = probe.create_pango_layout(Some(text));
        layout.unknown_glyphs_count() == 0
    });
    for lang in Language::ALL {
        if !usable.contains(&lang) {
            log::info!("no font for {}: language not offered", lang.english_name());
        }
    }
    roamkey_i18n::init(choice, Some(&usable));
    USABLE.set(Some(usable));
    apply_direction();
}

/// Change the language and refresh everything on screen before returning.
/// Returns whether the language in use changed; if not, nothing is refreshed.
pub(crate) fn switch(choice: Choice) -> bool {
    let changed = roamkey_i18n::set_choice(choice);
    if changed {
        apply_direction();
        refresh_bindings();
        run_callbacks();
    }
    changed
}

/// For the screenshot and self-test tools: like [`switch`], with `tag`
/// matched like a system language (`"zh-CN"`, `"en"`, ...).
pub(crate) fn set_language_for_dev(tag: &str) {
    switch(Choice::Fixed(roamkey_i18n::pick_language([tag])));
    // Also without a change: GTK starts with the system's direction.
    apply_direction();
}

/// Whether this computer has the fonts to display `lang`.
#[allow(dead_code)] // 004-R3
pub(crate) fn usable(lang: Language) -> bool {
    USABLE.with_borrow(|u| u.as_ref().is_none_or(|u| u.contains(&lang)))
}

/// Set the string property `property` to the text of `key`, now and after
/// every language change. The object is not kept alive. Binding the same
/// property again replaces the key.
///
/// The text is plain text: it is escaped for the libadwaita properties that
/// parse Pango markup (set `use-markup` first). Do not also set the property
/// elsewhere, the next language change would overwrite it.
#[allow(dead_code)] // 004-R3
pub(crate) fn bind(obj: &impl IsA<glib::Object>, property: &'static str, key: &'static str) {
    let obj = obj.upcast_ref::<glib::Object>();
    set_text(obj, property, key);
    register(obj, Target::Property(property, key));
}

/// Fill `list` with the texts of `keys`, now and after every language change.
///
/// Call it before selecting an item or connecting to the selection: filling
/// the empty list selects its first item. A language change replaces all
/// items in one step, for which GTK keeps the position and does not notify
/// `selected` (it does notify `selected-item`).
#[allow(dead_code)] // 004-R3
pub(crate) fn bind_string_list(list: &gtk::StringList, keys: &'static [&'static str]) {
    set_items(list, keys);
    register(list.upcast_ref(), Target::Items(keys));
}

/// Call `f` after every language change, once everything bound with [`bind`]
/// and [`bind_string_list`] is up to date. `f` is not called right away.
/// Dropping the handle unregisters `f`.
#[allow(dead_code)] // 004-R3
pub(crate) fn connect_changed(f: impl Fn() + 'static) -> ChangedHandle {
    let id = NEXT_CALLBACK.get();
    NEXT_CALLBACK.set(id + 1);
    CALLBACKS.with_borrow_mut(|c| c.push((id, Rc::new(f))));
    ChangedHandle {
        id,
        _main_thread: std::marker::PhantomData,
    }
}

/// Keeps a [`connect_changed`] callback registered.
#[must_use = "dropping the handle unregisters the callback"]
#[derive(Debug)]
pub(crate) struct ChangedHandle {
    id: u64,
    /// Not `Send`: the callback is registered on the creating thread.
    _main_thread: std::marker::PhantomData<Rc<()>>,
}

impl Drop for ChangedHandle {
    fn drop(&mut self) {
        // Dropping the closure may drop other handles, so it has to happen
        // after the borrow has ended. `try_with`: may run at thread exit.
        let removed = CALLBACKS.try_with(|callbacks| {
            let mut callbacks = callbacks.borrow_mut();
            let index = callbacks.iter().position(|(id, _)| *id == self.id)?;
            Some(callbacks.remove(index))
        });
        drop(removed);
    }
}

struct Binding {
    obj: glib::WeakRef<glib::Object>,
    target: Target,
}

#[derive(Clone, Copy)]
enum Target {
    /// Property name and key.
    Property(&'static str, &'static str),
    /// All items of a `GtkStringList`.
    Items(&'static [&'static str]),
}

impl Target {
    /// Whether both write to the same place of one object.
    fn overlaps(self, other: Target) -> bool {
        match (self, other) {
            (Target::Property(a, _), Target::Property(b, _)) => a == b,
            (Target::Items(_), Target::Items(_)) => true,
            _ => false,
        }
    }
}

fn register(obj: &glib::Object, target: Target) {
    BINDINGS.with_borrow_mut(|bindings| {
        // Also forgets destroyed objects, so that rows that come and go do
        // not pile up while the language stays the same.
        bindings.retain(|b| {
            b.obj
                .upgrade()
                .is_some_and(|o| o != *obj || !b.target.overlaps(target))
        });
        bindings.push(Binding {
            obj: obj.downgrade(),
            target,
        });
    });
}

fn refresh_bindings() {
    // Setting a property runs signal handlers, which may bind more objects,
    // so the table must not be borrowed meanwhile.
    let live: Vec<_> = BINDINGS.with_borrow_mut(|bindings| {
        bindings.retain(|b| b.obj.upgrade().is_some());
        bindings
            .iter()
            .filter_map(|b| Some((b.obj.upgrade()?, b.target)))
            .collect()
    });
    for (obj, target) in live {
        match target {
            Target::Property(property, key) => set_text(&obj, property, key),
            Target::Items(keys) => {
                if let Some(list) = obj.downcast_ref() {
                    set_items(list, keys);
                }
            }
        }
    }
}

fn run_callbacks() {
    let callbacks = CALLBACKS.with_borrow(Clone::clone);
    for (id, f) in callbacks {
        // An earlier callback may have unregistered this one.
        if CALLBACKS.with_borrow(|c| c.iter().any(|(other, _)| *other == id)) {
            f();
        }
    }
}

fn set_text(obj: &glib::Object, property: &str, key: &str) {
    let text = roamkey_i18n::translate(key, None);
    if parses_markup(obj, property) {
        obj.set_property(property, glib::markup_escape_text(&text).as_str());
    } else {
        obj.set_property(property, text);
    }
}

fn set_items(list: &gtk::StringList, keys: &[&str]) {
    let texts: Vec<String> = keys
        .iter()
        .map(|key| roamkey_i18n::translate(key, None))
        .collect();
    let texts: Vec<&str> = texts.iter().map(String::as_str).collect();
    list.splice(0, list.n_items(), &texts);
}

/// Whether libadwaita shows `property` of `obj` as Pango markup.
fn parses_markup(obj: &glib::Object, property: &str) -> bool {
    match property {
        "title" | "subtitle" | "description" => {}
        _ => return false,
    }
    if obj.is::<adw::PreferencesGroup>() {
        return true;
    }
    if !(obj.is::<adw::PreferencesRow>() || obj.is::<adw::Toast>()) {
        return false;
    }
    // `AdwComboRow` has it off by default. Without the property (added in
    // libadwaita 1.2 for rows, 1.4 for toasts) markup is always parsed.
    obj.find_property("use-markup").is_none() || obj.property("use-markup")
}

/// Mirror the interface for right-to-left languages. The direction is always
/// set, because GTK itself starts with the one of the system language.
fn apply_direction() {
    gtk::Widget::set_default_direction(direction_of(current_language()));
}

fn direction_of(lang: Language) -> gtk::TextDirection {
    if lang.is_rtl() {
        gtk::TextDirection::Rtl
    } else {
        gtk::TextDirection::Ltr
    }
}

/// Languages whose own name can be displayed according to `covers`. Those
/// that every system has fonts for are not asked about.
fn usable_languages(covers: impl Fn(&str) -> bool) -> Vec<Language> {
    Language::ALL
        .into_iter()
        .filter(|l| !l.needs_font_check() || covers(l.autonym()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    // Unknown keys come back unchanged, which makes the results below
    // independent of the language other tests switch to. The tables are per
    // thread, so each test has its own.

    mod imp {
        use gtk::{glib, prelude::*, subclass::prelude::*};
        use std::cell::RefCell;

        #[derive(Default, glib::Properties)]
        #[properties(wrapper_type = super::Sample)]
        pub struct Sample {
            #[property(get, set)]
            text: RefCell<String>,
            #[property(get, set)]
            other: RefCell<String>,
        }

        #[glib::object_subclass]
        impl ObjectSubclass for Sample {
            const NAME: &'static str = "RoamKeyI18nTestSample";
            type Type = super::Sample;
        }

        #[glib::derived_properties]
        impl ObjectImpl for Sample {}
    }

    glib::wrapper! {
        /// Stands in for a widget, which would need a display.
        pub struct Sample(ObjectSubclass<imp::Sample>);
    }

    fn sample() -> Sample {
        glib::Object::new()
    }

    fn bindings() -> usize {
        BINDINGS.with_borrow(Vec::len)
    }

    #[test]
    fn languages_without_a_font_are_not_usable() {
        assert_eq!(usable_languages(|_| true), Language::ALL);
        for missing in [Language::Hi, Language::Ar] {
            let expected: Vec<_> = Language::ALL
                .into_iter()
                .filter(|l| *l != missing)
                .collect();
            assert_eq!(usable_languages(|t| t != missing.autonym()), expected);
        }
        let without_any = usable_languages(|_| false);
        assert_eq!(without_any.len(), 11);
        assert!(without_any.contains(&Language::En));
    }

    #[test]
    fn only_arabic_runs_right_to_left() {
        for lang in Language::ALL {
            let expected = if lang == Language::Ar {
                gtk::TextDirection::Rtl
            } else {
                gtk::TextDirection::Ltr
            };
            assert_eq!(direction_of(lang), expected, "{lang:?}");
        }
    }

    #[test]
    fn bound_properties_are_set_at_once_and_on_refresh() {
        let obj = sample();
        bind(&obj, "text", "test-a");
        bind(&obj, "other", "test-b");
        assert_eq!(
            (obj.text(), obj.other()),
            ("test-a".into(), "test-b".into())
        );
        // Binding again replaces the key instead of adding a second one.
        bind(&obj, "text", "test-c");
        assert_eq!(bindings(), 2);
        obj.set_text("");
        obj.set_other("");
        refresh_bindings();
        assert_eq!(
            (obj.text(), obj.other()),
            ("test-c".into(), "test-b".into())
        );
    }

    #[test]
    fn destroyed_objects_are_forgotten() {
        let kept = sample();
        bind(&kept, "text", "test-a");
        for _ in 0..100 {
            bind(&sample(), "text", "test-a");
        }
        assert!(bindings() <= 2, "{}", bindings());
        refresh_bindings();
        assert_eq!(bindings(), 1);
        let weak = kept.downgrade();
        drop(kept);
        assert!(weak.upgrade().is_none());
        refresh_bindings();
        assert_eq!(bindings(), 0);
    }

    #[test]
    fn handlers_may_bind_during_a_refresh() {
        let obj = sample();
        bind(&obj, "text", "test-a");
        let late = sample();
        obj.connect_text_notify({
            let late = late.clone();
            move |_| bind(&late, "text", "test-b")
        });
        refresh_bindings();
        assert_eq!(late.text(), "test-b");
        assert_eq!(bindings(), 2);
    }

    #[test]
    fn dropping_the_handle_unregisters_the_callback() {
        let calls = Rc::new(Cell::new(0));
        let handle = connect_changed({
            let calls = calls.clone();
            move || calls.set(calls.get() + 1)
        });
        assert_eq!(calls.get(), 0);
        run_callbacks();
        assert_eq!(calls.get(), 1);
        drop(handle);
        run_callbacks();
        assert_eq!(calls.get(), 1);
        assert_eq!(Rc::strong_count(&calls), 1);
    }

    #[test]
    fn callbacks_may_register_and_unregister() {
        let log = Rc::new(RefCell::new(Vec::new()));
        let record = |name: &'static str| {
            let log = log.clone();
            move || log.borrow_mut().push(name)
        };
        let own = Rc::new(RefCell::new(None));
        let victim = Rc::new(RefCell::new(None));
        let added = Rc::new(RefCell::new(None));
        let handle = connect_changed({
            let (own, victim, added) = (own.clone(), victim.clone(), added.clone());
            let (first, late) = (record("first"), record("late"));
            move || {
                first();
                *added.borrow_mut() = Some(connect_changed(late.clone()));
                victim.take();
                own.take();
            }
        });
        *own.borrow_mut() = Some(handle);
        // Owns another handle, which is dropped along with the closure.
        let inner = connect_changed(record("inner"));
        *victim.borrow_mut() = Some(connect_changed(move || {
            let _ = &inner;
        }));
        let _last = connect_changed(record("last"));

        run_callbacks();
        // The closure owning "inner" is only freed once this round is over.
        assert_eq!(log.take(), ["first", "inner", "last"]);
        run_callbacks();
        assert_eq!(log.take(), ["last", "late"]);
    }
}
