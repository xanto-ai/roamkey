//! Compares the keys a capture believes to be held with what the operating
//! system reports, to notice a release the event stream lost.
//!
//! A capture swallows its events, and a system may then never show the key as
//! down at all. "Up" is therefore only believed for a key the system has shown
//! as down during the same press, and only when it says so twice in a row.

use std::{
    collections::{HashMap, HashSet},
    time::Duration,
};

use input_event::scancode::Linux;

/// Time between two looks at the held keys.
pub(crate) const INTERVAL: Duration = Duration::from_millis(250);

/// Consecutive "up" reports after which a release counts as lost.
const UPS_NEEDED: u8 = 2;

#[derive(Debug, Default)]
struct Press {
    /// The system has reported the key as down since it was pressed.
    seen_down: bool,
    /// "Up" reports since the last "down" report.
    ups: u8,
}

/// Follows the held keys of one capture; decides, but queries nothing itself.
#[derive(Debug, Default)]
pub(crate) struct KeyCheck {
    held: HashMap<Linux, Press>,
    /// Keys found released whose real release has not arrived. If it still
    /// does, it must not be forwarded a second time.
    released: HashSet<Linux>,
    recovered: u64,
}

/// Modifiers are left out: macOS reports them as flag changes that come with
/// an aggregate mask, which a lone key release would contradict.
fn is_checked(key: Linux) -> bool {
    !matches!(
        key,
        Linux::KeyLeftShift
            | Linux::KeyRightShift
            | Linux::KeyLeftCtrl
            | Linux::KeyRightCtrl
            | Linux::KeyLeftAlt
            | Linux::KeyRightalt
            | Linux::KeyLeftMeta
            | Linux::KeyRightmeta
            | Linux::KeyCapsLock
    )
}

impl KeyCheck {
    /// The capture delivered a press; `down` is what the system reports now,
    /// `None` if it cannot tell. Asking right away is what lets the check
    /// cover presses shorter than [`INTERVAL`].
    pub(crate) fn pressed(&mut self, key: Linux, down: Option<bool>) {
        self.released.remove(&key);
        if is_checked(key) {
            let press = Press {
                seen_down: down == Some(true),
                ups: 0,
            };
            self.held.insert(key, press);
        }
    }

    /// The key is up as far as the capture is concerned.
    pub(crate) fn unpressed(&mut self, key: Linux) {
        self.held.remove(&key);
    }

    /// Whether a release just delivered was already made up by the check.
    pub(crate) fn is_late_release(&mut self, key: Linux) -> bool {
        self.released.remove(&key)
    }

    /// Whether there is any key to look at.
    pub(crate) fn is_needed(&self) -> bool {
        !self.held.is_empty()
    }

    /// Look at every held key once. Returns the keys whose release was lost;
    /// they count as recovered and are not looked at again.
    pub(crate) fn check(&mut self, is_down: impl Fn(Linux) -> Option<bool>) -> Vec<Linux> {
        let mut lost = Vec::new();
        for (&key, press) in &mut self.held {
            match is_down(key) {
                Some(true) => {
                    press.seen_down = true;
                    press.ups = 0;
                }
                Some(false) if press.seen_down => {
                    press.ups += 1;
                    if press.ups >= UPS_NEEDED {
                        lost.push(key);
                    }
                }
                Some(false) => {}
                None => press.ups = 0,
            }
        }
        lost.sort_unstable_by_key(|key| *key as u32);
        for key in &lost {
            self.held.remove(key);
            self.released.insert(*key);
        }
        self.recovered += lost.len() as u64;
        lost
    }

    /// The capture is over. Keeps the count.
    pub(crate) fn clear(&mut self) {
        self.held.clear();
        self.released.clear();
    }

    pub(crate) fn recovered(&self) -> u64 {
        self.recovered
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Linux::{KeyA, KeyB, KeyBackspace, KeyCapsLock, KeyLeftShift};

    fn up(_: Linux) -> Option<bool> {
        Some(false)
    }

    fn down(_: Linux) -> Option<bool> {
        Some(true)
    }

    #[test]
    fn a_key_never_reported_down_is_never_released() {
        let mut check = KeyCheck::default();
        check.pressed(KeyA, Some(false));
        check.pressed(KeyB, None);
        for _ in 0..100 {
            assert!(check.check(up).is_empty());
        }
        assert!(check.is_needed());
        assert_eq!(check.recovered(), 0);
    }

    #[test]
    fn two_ups_in_a_row_after_a_down_release_the_key_once() {
        let mut check = KeyCheck::default();
        check.pressed(KeyA, Some(false));
        assert!(check.check(down).is_empty());
        assert!(check.check(up).is_empty());
        assert_eq!(check.check(up), [KeyA]);
        assert!(!check.is_needed());
        assert!(check.check(up).is_empty());
        assert_eq!(check.recovered(), 1);
    }

    #[test]
    fn a_short_press_is_covered_by_the_report_at_the_press() {
        let mut check = KeyCheck::default();
        check.pressed(KeyA, Some(true));
        assert!(check.check(up).is_empty());
        assert_eq!(check.check(up), [KeyA]);
    }

    #[test]
    fn a_single_up_between_downs_changes_nothing() {
        let mut check = KeyCheck::default();
        check.pressed(KeyBackspace, Some(true));
        for _ in 0..10 {
            assert!(check.check(up).is_empty());
            assert!(check.check(down).is_empty());
        }
        // An unknown answer is not an "up" and breaks the row.
        assert!(check.check(up).is_empty());
        assert!(check.check(|_| None).is_empty());
        assert!(check.check(up).is_empty());
        assert_eq!(check.recovered(), 0);
    }

    #[test]
    fn the_real_release_arriving_late_is_recognised_once() {
        let mut check = KeyCheck::default();
        check.pressed(KeyA, Some(true));
        check.check(up);
        check.check(up);
        assert!(check.is_late_release(KeyA));
        assert!(!check.is_late_release(KeyA));

        // A new press in between makes the next release an ordinary one.
        check.pressed(KeyA, Some(true));
        check.check(up);
        check.check(up);
        check.pressed(KeyA, Some(true));
        assert!(!check.is_late_release(KeyA));
    }

    #[test]
    fn what_was_seen_belongs_to_one_press_only() {
        let mut check = KeyCheck::default();
        check.pressed(KeyA, Some(true));
        check.check(up);
        check.unpressed(KeyA);
        assert!(!check.is_needed());
        check.pressed(KeyA, Some(false));
        for _ in 0..5 {
            assert!(check.check(up).is_empty());
        }
    }

    #[test]
    fn keys_are_judged_independently() {
        let mut check = KeyCheck::default();
        for key in [KeyB, KeyA, KeyBackspace] {
            check.pressed(key, Some(true));
        }
        let held = |key| Some(key == KeyBackspace);
        assert!(check.check(held).is_empty());
        assert_eq!(check.check(held), [KeyA, KeyB]);
        assert!(check.is_needed());
        assert!(check.check(down).is_empty());
        assert_eq!(check.recovered(), 2);
        check.clear();
        assert!(!check.is_needed());
        assert!(!check.is_late_release(KeyA));
        assert_eq!(check.recovered(), 2);
    }

    #[test]
    fn modifiers_are_not_checked() {
        let mut check = KeyCheck::default();
        check.pressed(KeyLeftShift, Some(true));
        check.pressed(KeyCapsLock, Some(true));
        assert!(!check.is_needed());
    }
}
