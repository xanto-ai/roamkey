//! Detects the paste shortcut (⌘V on macOS, Ctrl+V on Windows) in input
//! forwarded from a peer, so a pending clipboard file offer is downloaded
//! before the paste reaches the focused app. Wire key codes are Linux evdev
//! codes; ⌘ arrives as Meta.

use std::collections::HashSet;

use input_event::{Event, KeyboardEvent};

const KEY_V: u32 = 47;
const KEY_LEFT_META: u32 = 125;
const KEY_RIGHT_META: u32 = 126;
const KEY_LEFT_CTRL: u32 = 29;
const KEY_RIGHT_CTRL: u32 = 97;
const KEY_LEFT_SHIFT: u32 = 42;
const KEY_RIGHT_SHIFT: u32 = 54;
const KEY_LEFT_ALT: u32 = 56;
const KEY_RIGHT_ALT: u32 = 100;

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum PasteKey {
    /// Not a paste: forward to emulation.
    Pass,
    /// Swallow this event (repeat or release of an intercepted paste).
    Swallow,
    /// A fresh paste shortcut while armed: swallow it and start the download.
    Intercept,
}

/// Modifier that, with V, is the paste shortcut of the local system.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PasteModifier {
    Meta,
    Ctrl,
}

impl PasteModifier {
    /// macOS pastes with ⌘, every other system with Ctrl.
    pub(crate) fn local() -> Self {
        if cfg!(target_os = "macos") {
            Self::Meta
        } else {
            Self::Ctrl
        }
    }

    /// Wire key codes of the left and right variants.
    fn keys(self) -> [u32; 2] {
        match self {
            Self::Meta => [KEY_LEFT_META, KEY_RIGHT_META],
            Self::Ctrl => [KEY_LEFT_CTRL, KEY_RIGHT_CTRL],
        }
    }

    /// Modifier keys that must not be held for the shortcut to count.
    fn forbidden(self) -> [u32; 6] {
        let (a, b) = match self {
            Self::Meta => (KEY_LEFT_CTRL, KEY_RIGHT_CTRL),
            Self::Ctrl => (KEY_LEFT_META, KEY_RIGHT_META),
        };
        [
            a,
            b,
            KEY_LEFT_SHIFT,
            KEY_RIGHT_SHIFT,
            KEY_LEFT_ALT,
            KEY_RIGHT_ALT,
        ]
    }
}

/// Per-peer modifier tracking for one emulated input stream.
#[derive(Default)]
pub(crate) struct PasteFilter {
    held: HashSet<u32>,
    v_swallowed: bool,
}

impl PasteFilter {
    /// Classify with the local system's paste modifier.
    pub(crate) fn classify(&mut self, event: &Event, armed: bool) -> PasteKey {
        self.classify_with(event, armed, PasteModifier::local())
    }

    pub(crate) fn classify_with(
        &mut self,
        event: &Event,
        armed: bool,
        modifier: PasteModifier,
    ) -> PasteKey {
        let Event::Keyboard(KeyboardEvent::Key { key, state, .. }) = *event else {
            return PasteKey::Pass;
        };
        let pressed = state != 0;
        if key != KEY_V {
            if pressed {
                self.held.insert(key);
            } else {
                self.held.remove(&key);
            }
            return PasteKey::Pass;
        }
        if !pressed {
            return if std::mem::take(&mut self.v_swallowed) {
                PasteKey::Swallow
            } else {
                PasteKey::Pass
            };
        }
        if self.v_swallowed {
            // Key repeat of a V we already took.
            return PasteKey::Swallow;
        }
        let wanted = modifier.keys().iter().any(|k| self.held.contains(k));
        let other = modifier.forbidden().iter().any(|k| self.held.contains(k));
        if armed && wanted && !other {
            self.v_swallowed = true;
            PasteKey::Intercept
        } else {
            PasteKey::Pass
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(key: u32, state: u8) -> Event {
        Event::Keyboard(KeyboardEvent::Key {
            time: 0,
            key,
            state,
        })
    }

    #[test]
    fn intercepts_command_v_only_when_armed() {
        let mut f = PasteFilter::default();
        assert_eq!(
            f.classify_with(&key(KEY_LEFT_META, 1), true, PasteModifier::Meta),
            PasteKey::Pass
        );
        assert_eq!(
            f.classify_with(&key(KEY_V, 1), false, PasteModifier::Meta),
            PasteKey::Pass
        );
        assert_eq!(
            f.classify_with(&key(KEY_V, 0), false, PasteModifier::Meta),
            PasteKey::Pass
        );

        assert_eq!(
            f.classify_with(&key(KEY_V, 1), true, PasteModifier::Meta),
            PasteKey::Intercept
        );
        assert_eq!(
            f.classify_with(&key(KEY_V, 1), true, PasteModifier::Meta),
            PasteKey::Swallow
        );
        assert_eq!(
            f.classify_with(&key(KEY_V, 0), true, PasteModifier::Meta),
            PasteKey::Swallow
        );
        assert_eq!(
            f.classify_with(&key(KEY_LEFT_META, 0), true, PasteModifier::Meta),
            PasteKey::Pass
        );
        // Plain V afterwards types normally.
        assert_eq!(
            f.classify_with(&key(KEY_V, 1), true, PasteModifier::Meta),
            PasteKey::Pass
        );
    }

    #[test]
    fn ignores_other_shortcuts_with_v() {
        let mut f = PasteFilter::default();
        f.classify_with(&key(KEY_RIGHT_META, 1), true, PasteModifier::Meta);
        f.classify_with(&key(KEY_LEFT_SHIFT, 1), true, PasteModifier::Meta);
        // ⌘⇧V (paste and match style) is left alone.
        assert_eq!(
            f.classify_with(&key(KEY_V, 1), true, PasteModifier::Meta),
            PasteKey::Pass
        );
    }

    #[test]
    fn release_after_disarm_is_still_swallowed() {
        let mut f = PasteFilter::default();
        f.classify_with(&key(KEY_LEFT_META, 1), true, PasteModifier::Meta);
        assert_eq!(
            f.classify_with(&key(KEY_V, 1), true, PasteModifier::Meta),
            PasteKey::Intercept
        );
        assert_eq!(
            f.classify_with(&key(KEY_V, 0), false, PasteModifier::Meta),
            PasteKey::Swallow
        );
    }

    fn run(f: &mut PasteFilter, m: PasteModifier, k: u32, state: u8, armed: bool) -> PasteKey {
        f.classify_with(&key(k, state), armed, m)
    }

    #[test]
    fn ctrl_v_is_intercepted_when_armed_and_released_in_pairs() {
        use PasteModifier::Ctrl;
        for ctrl in [KEY_LEFT_CTRL, KEY_RIGHT_CTRL] {
            let mut f = PasteFilter::default();
            assert_eq!(run(&mut f, Ctrl, ctrl, 1, true), PasteKey::Pass);
            assert_eq!(run(&mut f, Ctrl, KEY_V, 1, true), PasteKey::Intercept);
            assert_eq!(run(&mut f, Ctrl, KEY_V, 1, true), PasteKey::Swallow);
            // Disarmed meanwhile: the release is still taken, then V is plain.
            assert_eq!(run(&mut f, Ctrl, KEY_V, 0, false), PasteKey::Swallow);
            assert_eq!(run(&mut f, Ctrl, ctrl, 0, false), PasteKey::Pass);
            assert_eq!(run(&mut f, Ctrl, KEY_V, 1, true), PasteKey::Pass);
            assert_eq!(run(&mut f, Ctrl, KEY_V, 0, true), PasteKey::Pass);
        }
    }

    #[test]
    fn ctrl_v_passes_when_not_armed() {
        use PasteModifier::Ctrl;
        let mut f = PasteFilter::default();
        run(&mut f, Ctrl, KEY_LEFT_CTRL, 1, false);
        assert_eq!(run(&mut f, Ctrl, KEY_V, 1, false), PasteKey::Pass);
        assert_eq!(run(&mut f, Ctrl, KEY_V, 0, false), PasteKey::Pass);
    }

    #[test]
    fn ctrl_rule_ignores_extra_modifiers_and_other_keys() {
        use PasteModifier::Ctrl;
        for extra in [KEY_LEFT_SHIFT, KEY_RIGHT_ALT, KEY_LEFT_META, KEY_RIGHT_META] {
            let mut f = PasteFilter::default();
            run(&mut f, Ctrl, KEY_RIGHT_CTRL, 1, true);
            run(&mut f, Ctrl, extra, 1, true);
            assert_eq!(run(&mut f, Ctrl, KEY_V, 1, true), PasteKey::Pass, "{extra}");
        }
        // Other keys under Ctrl are not touched.
        let mut f = PasteFilter::default();
        run(&mut f, Ctrl, KEY_LEFT_CTRL, 1, true);
        assert_eq!(run(&mut f, Ctrl, 46, 1, true), PasteKey::Pass); // C
        assert_eq!(run(&mut f, Ctrl, 46, 0, true), PasteKey::Pass);
        // Without Ctrl, V is just V.
        let mut f = PasteFilter::default();
        assert_eq!(run(&mut f, Ctrl, KEY_V, 1, true), PasteKey::Pass);
    }

    #[test]
    fn the_two_modifiers_do_not_cross() {
        let mut f = PasteFilter::default();
        run(&mut f, PasteModifier::Meta, KEY_LEFT_META, 1, true);
        assert_eq!(
            run(&mut f, PasteModifier::Ctrl, KEY_V, 1, true),
            PasteKey::Pass
        );
        let mut f = PasteFilter::default();
        run(&mut f, PasteModifier::Ctrl, KEY_LEFT_CTRL, 1, true);
        assert_eq!(
            run(&mut f, PasteModifier::Meta, KEY_V, 1, true),
            PasteKey::Pass
        );
    }

    #[test]
    fn classify_uses_the_local_modifier() {
        let local = PasteModifier::local();
        assert_eq!(local == PasteModifier::Meta, cfg!(target_os = "macos"));
        let held = if local == PasteModifier::Meta {
            KEY_LEFT_META
        } else {
            KEY_LEFT_CTRL
        };
        let mut f = PasteFilter::default();
        f.classify(&key(held, 1), true);
        assert_eq!(f.classify(&key(KEY_V, 1), true), PasteKey::Intercept);
    }
}
