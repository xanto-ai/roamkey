//! Detects ⌘V in input forwarded from a peer, so a pending clipboard file
//! offer is downloaded before the paste reaches the focused app. Wire key
//! codes are Linux evdev codes; ⌘ arrives as Meta.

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
    /// Swallow this event (repeat or release of an intercepted ⌘V).
    Swallow,
    /// A fresh ⌘V while armed: swallow it and start the download.
    Intercept,
}

/// Per-peer modifier tracking for one emulated input stream.
#[derive(Default)]
pub(crate) struct PasteFilter {
    held: HashSet<u32>,
    v_swallowed: bool,
}

impl PasteFilter {
    pub(crate) fn classify(&mut self, event: &Event, armed: bool) -> PasteKey {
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
        let meta = self.held.contains(&KEY_LEFT_META) || self.held.contains(&KEY_RIGHT_META);
        let other = [
            KEY_LEFT_CTRL,
            KEY_RIGHT_CTRL,
            KEY_LEFT_SHIFT,
            KEY_RIGHT_SHIFT,
            KEY_LEFT_ALT,
            KEY_RIGHT_ALT,
        ]
        .iter()
        .any(|k| self.held.contains(k));
        if armed && meta && !other {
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
        assert_eq!(f.classify(&key(KEY_LEFT_META, 1), true), PasteKey::Pass);
        assert_eq!(f.classify(&key(KEY_V, 1), false), PasteKey::Pass);
        assert_eq!(f.classify(&key(KEY_V, 0), false), PasteKey::Pass);

        assert_eq!(f.classify(&key(KEY_V, 1), true), PasteKey::Intercept);
        assert_eq!(f.classify(&key(KEY_V, 1), true), PasteKey::Swallow);
        assert_eq!(f.classify(&key(KEY_V, 0), true), PasteKey::Swallow);
        assert_eq!(f.classify(&key(KEY_LEFT_META, 0), true), PasteKey::Pass);
        // Plain V afterwards types normally.
        assert_eq!(f.classify(&key(KEY_V, 1), true), PasteKey::Pass);
    }

    #[test]
    fn ignores_other_shortcuts_with_v() {
        let mut f = PasteFilter::default();
        f.classify(&key(KEY_RIGHT_META, 1), true);
        f.classify(&key(KEY_LEFT_SHIFT, 1), true);
        // ⌘⇧V (paste and match style) is left alone.
        assert_eq!(f.classify(&key(KEY_V, 1), true), PasteKey::Pass);
    }

    #[test]
    fn release_after_disarm_is_still_swallowed() {
        let mut f = PasteFilter::default();
        f.classify(&key(KEY_LEFT_META, 1), true);
        assert_eq!(f.classify(&key(KEY_V, 1), true), PasteKey::Intercept);
        assert_eq!(f.classify(&key(KEY_V, 0), false), PasteKey::Swallow);
    }
}
