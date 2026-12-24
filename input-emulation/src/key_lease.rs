//! Key lease state: a held key stays effective only while the peer keeps
//! confirming it is still held. Pure bookkeeping and decisions; the caller
//! (`InputEmulation`) does all backend calls.

use std::collections::{HashMap, HashSet};
use std::time::Duration;

use input_event::scancode::Linux;
use tokio::time::Instant;

use crate::RepeatMode;

/// Without renewal for this long, synthesized repeat stops (enforced by the
/// backend's repeat gate) and system-repeated non-modifier keys are released.
pub(crate) const LEASE_PAUSE_AFTER: Duration = Duration::from_millis(250);
/// Without renewal for this long, every key is released at the system level.
/// (System-repeated backends release non-modifier keys already after
/// [`LEASE_PAUSE_AFTER`].) On renewal only the most recently pressed
/// non-modifier key is pressed again, whichever way it was released.
pub(crate) const LEASE_RELEASE_AFTER: Duration = Duration::from_secs(1);
/// A system-repeated key released by its lease is pressed again on renewal
/// only once it has been held this long, so a slightly long tap never turns
/// into two characters.
pub(crate) const SYSTEM_REPEAT_REPRESS_AFTER: Duration = Duration::from_millis(600);
/// After a key's lease lapsed (no renewal for over [`LEASE_PAUSE_AFTER`], or
/// released by the lease), renewals must keep coming for this long before the
/// key repeats or is pressed again. A stalled link delivers its backlog at
/// once: the first renewal was sent when the stall began and may be followed
/// right away by the key's real release.
pub(crate) const LEASE_RECONFIRM_AFTER: Duration = Duration::from_millis(150);

/// Left/right Shift, Control, Alt and Meta. Caps Lock is deliberately not a
/// modifier here: it is a toggle and is never pressed again automatically.
pub(crate) fn is_modifier(key: u32) -> bool {
    matches!(
        Linux::try_from(key),
        Ok(Linux::KeyLeftShift
            | Linux::KeyRightShift
            | Linux::KeyLeftCtrl
            | Linux::KeyRightCtrl
            | Linux::KeyLeftAlt
            | Linux::KeyRightalt
            | Linux::KeyLeftMeta
            | Linux::KeyRightmeta)
    )
}

pub(crate) fn is_caps_lock(key: u32) -> bool {
    matches!(Linux::try_from(key), Ok(Linux::KeyCapsLock))
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum KeyPhase {
    /// Injected and effective at the system level.
    Active,
    /// Released at the system level by the lease, logically still held.
    Released,
}

#[derive(Clone, Copy, Debug)]
struct LeasedKey {
    pressed_at: Instant,
    /// Last confirmation: the press or the latest renewal.
    renewed_at: Instant,
    phase: KeyPhase,
    /// Start of the observation after a lapse; see [`LEASE_RECONFIRM_AFTER`].
    observing_since: Option<Instant>,
    /// A released key whose observation already completed; keeps the next
    /// renewals of a key that must stay released (600 ms rule) from
    /// observing again.
    reconfirmed: bool,
}

impl LeasedKey {
    fn fresh(now: Instant) -> Self {
        Self {
            pressed_at: now,
            renewed_at: now,
            phase: KeyPhase::Active,
            observing_since: None,
            reconfirmed: false,
        }
    }
}

/// Last `KeyboardEvent::Modifiers` seen for a handle.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) struct ModifierSnapshot {
    pub(crate) depressed: u32,
    pub(crate) latched: u32,
    pub(crate) locked: u32,
    pub(crate) group: u32,
}

/// What a renewal asks the caller to do for one key.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Renewal {
    /// No lease record for this key.
    Ignored,
    /// Active key: extend the repeat gate.
    Extended,
    /// The lease lapsed and renewals are not yet confirmed for long enough:
    /// neither extend the repeat gate nor press the key again.
    Observing,
    /// Released key that must stay released for now (modifier, Caps Lock, or
    /// a system-repeated key not yet held long enough).
    StillReleased,
    /// Released key to press again; call [`HandleLease::mark_active`] once
    /// the press has been injected.
    Repress,
}

/// Lease state of one handle. A handle has one only while its lease is on.
#[derive(Debug, Default)]
pub(crate) struct HandleLease {
    keys: HashMap<u32, LeasedKey>,
    last_modifiers: Option<ModifierSnapshot>,
    /// Most recently pressed non-modifier key (Caps Lock included). Only this
    /// key may be pressed again on renewal: a later press already ended the
    /// repeat of every earlier key. Kept after its own release so an earlier
    /// key never becomes eligible again.
    last_pressed: Option<u32>,
    /// Number of modifiers in phase `Released`, so the per-event restore
    /// check is a single comparison.
    released_modifiers: usize,
    /// Modifiers were pressed again but the last modifier state has not been
    /// replayed yet (the replay was refused or held back); retried by the
    /// next restore.
    replay_pending: bool,
}

fn release_after(key: u32, mode: RepeatMode) -> Duration {
    match mode {
        RepeatMode::Synthesized => LEASE_RELEASE_AFTER,
        RepeatMode::System if is_modifier(key) => LEASE_RELEASE_AFTER,
        RepeatMode::System => LEASE_PAUSE_AFTER,
    }
}

impl HandleLease {
    /// Start leasing a newly pressed key.
    pub(crate) fn on_press(&mut self, key: u32, now: Instant) {
        self.adopt(key, now);
        if !is_modifier(key) {
            self.last_pressed = Some(key);
        }
    }

    /// Start leasing a key that was already held when the lease was turned
    /// on. Its press order is unknown, so it never becomes the key that may
    /// be pressed again.
    pub(crate) fn adopt(&mut self, key: u32, now: Instant) {
        let previous = self.keys.insert(key, LeasedKey::fresh(now));
        self.forget_phase(key, previous);
    }

    /// Whether a release of `key` must still be injected, i.e. the lease has
    /// not already released it.
    pub(crate) fn release_needs_injection(&self, key: u32) -> bool {
        self.keys
            .get(&key)
            .is_none_or(|k| k.phase == KeyPhase::Active)
    }

    /// Forget a released key. Returns whether its release must still be
    /// injected, i.e. the lease has not already released it.
    pub(crate) fn on_release(&mut self, key: u32) -> bool {
        let previous = self.keys.remove(&key);
        self.forget_phase(key, previous);
        previous.is_none_or(|k| k.phase == KeyPhase::Active)
    }

    fn forget_phase(&mut self, key: u32, previous: Option<LeasedKey>) {
        if previous.is_some_and(|k| k.phase == KeyPhase::Released) && is_modifier(key) {
            self.released_modifiers -= 1;
        }
    }

    /// Whether a modifier or the modifier state replay is waiting to be
    /// restored.
    pub(crate) fn needs_modifier_restore(&self) -> bool {
        self.released_modifiers > 0 || self.replay_pending
    }

    pub(crate) fn has_released_modifiers(&self) -> bool {
        self.released_modifiers > 0
    }

    pub(crate) fn replay_pending(&self) -> bool {
        self.replay_pending
    }

    pub(crate) fn set_replay_pending(&mut self, pending: bool) {
        self.replay_pending = pending && self.last_modifiers.is_some();
    }

    /// A modifier key changed after the recorded modifier state, which is
    /// therefore stale: some peers never send a fresh one (Windows capture
    /// only on entry; libei and X11 capture never). Replaying it would undo
    /// the change, so it is dropped until the next `Modifiers` event. Peers
    /// that send the state after the key (macOS capture) keep a fresh one.
    pub(crate) fn invalidate_modifiers(&mut self) {
        self.last_modifiers = None;
        self.replay_pending = false;
    }

    pub(crate) fn record_modifiers(&mut self, snapshot: ModifierSnapshot) {
        self.last_modifiers = Some(snapshot);
    }

    pub(crate) fn last_modifiers(&self) -> Option<ModifierSnapshot> {
        self.last_modifiers
    }

    #[cfg(test)]
    fn phase(&self, key: u32) -> Option<KeyPhase> {
        self.keys.get(&key).map(|k| k.phase)
    }

    /// Renew one key the peer reports as held.
    pub(crate) fn renew(&mut self, key: u32, now: Instant, mode: RepeatMode) -> Renewal {
        let Some(leased) = self.keys.get_mut(&key) else {
            return Renewal::Ignored;
        };
        let gap = now.saturating_duration_since(leased.renewed_at);
        leased.renewed_at = now;
        if gap > LEASE_PAUSE_AFTER {
            // Lapsed, or the observation was interrupted: (re)start it.
            leased.observing_since = Some(now);
            leased.reconfirmed = false;
            return Renewal::Observing;
        }
        if let Some(since) = leased.observing_since {
            if now.saturating_duration_since(since) < LEASE_RECONFIRM_AFTER {
                return Renewal::Observing;
            }
            leased.observing_since = None;
            leased.reconfirmed = true;
        } else if leased.phase == KeyPhase::Released && !leased.reconfirmed {
            // Released by the lease (e.g. at the system-repeat pause mark)
            // without a gap above the pause: observe as well.
            leased.observing_since = Some(now);
            return Renewal::Observing;
        }
        match leased.phase {
            KeyPhase::Active => Renewal::Extended,
            KeyPhase::Released
                if is_modifier(key) || is_caps_lock(key) || self.last_pressed != Some(key) =>
            {
                Renewal::StillReleased
            }
            KeyPhase::Released => match mode {
                RepeatMode::Synthesized => Renewal::Repress,
                RepeatMode::System
                    if now.saturating_duration_since(leased.pressed_at)
                        > SYSTEM_REPEAT_REPRESS_AFTER =>
                {
                    Renewal::Repress
                }
                RepeatMode::System => Renewal::StillReleased,
            },
        }
    }

    /// Record that a released key has been pressed again.
    pub(crate) fn mark_active(&mut self, key: u32, now: Instant) {
        if let Some(leased) = self.keys.get_mut(&key) {
            if leased.phase == KeyPhase::Released && is_modifier(key) {
                self.released_modifiers -= 1;
            }
            leased.phase = KeyPhase::Active;
            leased.renewed_at = now;
            leased.observing_since = None;
            leased.reconfirmed = false;
        }
    }

    /// Active keys whose lease ran out by `now`, in key order.
    pub(crate) fn due_releases(&self, now: Instant, mode: RepeatMode) -> Vec<u32> {
        let mut due = self
            .keys
            .iter()
            .filter(|(&key, leased)| {
                leased.phase == KeyPhase::Active
                    && now.saturating_duration_since(leased.renewed_at) >= release_after(key, mode)
            })
            .map(|(&key, _)| key)
            .collect::<Vec<_>>();
        due.sort_unstable();
        due
    }

    pub(crate) fn mark_released(&mut self, key: u32) {
        if let Some(leased) = self.keys.get_mut(&key) {
            if leased.phase == KeyPhase::Active && is_modifier(key) {
                self.released_modifiers += 1;
            }
            leased.phase = KeyPhase::Released;
            leased.observing_since = None;
            leased.reconfirmed = false;
        }
    }

    pub(crate) fn any_active_modifier(&self) -> bool {
        self.keys
            .iter()
            .any(|(&key, leased)| leased.phase == KeyPhase::Active && is_modifier(key))
    }

    /// Earliest moment an active key's lease runs out.
    pub(crate) fn next_check(&self, mode: RepeatMode) -> Option<Instant> {
        self.keys
            .iter()
            .filter(|(_, leased)| leased.phase == KeyPhase::Active)
            .map(|(&key, leased)| leased.renewed_at + release_after(key, mode))
            .min()
    }

    /// Modifiers released by the lease, in key order.
    pub(crate) fn modifiers_to_restore(&self) -> Vec<u32> {
        let mut keys = self
            .keys
            .iter()
            .filter(|(&key, leased)| leased.phase == KeyPhase::Released && is_modifier(key))
            .map(|(&key, _)| key)
            .collect::<Vec<_>>();
        keys.sort_unstable();
        keys
    }

    /// Drop every key record, returning the keys the lease had released.
    pub(crate) fn clear_keys(&mut self) -> HashSet<u32> {
        self.released_modifiers = 0;
        self.replay_pending = false;
        self.last_pressed = None;
        self.keys
            .drain()
            .filter(|(_, leased)| leased.phase == KeyPhase::Released)
            .map(|(key, _)| key)
            .collect()
    }

    /// Keys currently recorded, in key order.
    pub(crate) fn keys(&self) -> Vec<u32> {
        let mut keys = self.keys.keys().copied().collect::<Vec<_>>();
        keys.sort_unstable();
        keys
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const A: u32 = Linux::KeyA as u32;
    const SHIFT: u32 = Linux::KeyLeftShift as u32;
    const CAPS: u32 = Linux::KeyCapsLock as u32;

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    #[test]
    fn modifier_classification_covers_both_sides_and_excludes_caps_lock() {
        for key in [
            Linux::KeyLeftShift,
            Linux::KeyRightShift,
            Linux::KeyLeftCtrl,
            Linux::KeyRightCtrl,
            Linux::KeyLeftAlt,
            Linux::KeyRightalt,
            Linux::KeyLeftMeta,
            Linux::KeyRightmeta,
        ] {
            assert!(is_modifier(key as u32), "{key:?}");
        }
        assert!(!is_modifier(CAPS));
        assert!(is_caps_lock(CAPS));
        assert!(!is_modifier(A));
        assert!(!is_caps_lock(A));
    }

    #[test]
    fn synthesized_keys_release_after_one_second_regardless_of_kind() {
        let t0 = Instant::now();
        let mut lease = HandleLease::default();
        lease.on_press(A, t0);
        lease.on_press(SHIFT, t0);

        assert!(
            lease
                .due_releases(t0 + ms(999), RepeatMode::Synthesized)
                .is_empty()
        );
        assert_eq!(
            lease.next_check(RepeatMode::Synthesized),
            Some(t0 + LEASE_RELEASE_AFTER)
        );
        assert_eq!(
            lease.due_releases(t0 + ms(1000), RepeatMode::Synthesized),
            vec![A, SHIFT]
        );
    }

    #[test]
    fn system_keys_release_non_modifiers_after_the_pause() {
        let t0 = Instant::now();
        let mut lease = HandleLease::default();
        lease.on_press(A, t0);
        lease.on_press(SHIFT, t0);

        assert_eq!(lease.next_check(RepeatMode::System), Some(t0 + ms(250)));
        assert_eq!(
            lease.due_releases(t0 + ms(250), RepeatMode::System),
            vec![A]
        );
        lease.mark_released(A);
        assert_eq!(lease.next_check(RepeatMode::System), Some(t0 + ms(1000)));
        assert_eq!(
            lease.due_releases(t0 + ms(1000), RepeatMode::System),
            vec![SHIFT]
        );
    }

    #[test]
    fn released_keys_are_not_released_again_and_their_release_is_swallowed() {
        let t0 = Instant::now();
        let mut lease = HandleLease::default();
        lease.on_press(A, t0);
        lease.mark_released(A);

        assert!(
            lease
                .due_releases(t0 + ms(5000), RepeatMode::Synthesized)
                .is_empty()
        );
        assert_eq!(lease.next_check(RepeatMode::Synthesized), None);
        assert!(!lease.on_release(A));
        assert_eq!(lease.phase(A), None);
        // A key the lease never touched still gets its release.
        assert!(lease.on_release(SHIFT));
    }

    #[test]
    fn renewal_represses_released_keys_except_modifiers_and_caps_lock() {
        let t0 = Instant::now();
        let mut lease = HandleLease::default();
        // A is the most recent non-modifier press.
        for key in [CAPS, SHIFT, A] {
            lease.on_press(key, t0);
            lease.mark_released(key);
        }
        let now = t0 + ms(1200);
        assert_eq!(
            renew_confirmed(&mut lease, A, now, RepeatMode::Synthesized),
            Renewal::Repress
        );
        assert_eq!(
            renew_confirmed(&mut lease, SHIFT, now, RepeatMode::Synthesized),
            Renewal::StillReleased
        );
        assert_eq!(
            renew_confirmed(&mut lease, CAPS, now, RepeatMode::System),
            Renewal::StillReleased
        );
        assert_eq!(
            lease.renew(Linux::KeyB as u32, now, RepeatMode::Synthesized),
            Renewal::Ignored
        );
        assert_eq!(lease.modifiers_to_restore(), vec![SHIFT]);
    }

    #[test]
    fn system_renewal_represses_only_after_six_hundred_ms_from_the_press() {
        let t0 = Instant::now();
        let mut lease = HandleLease::default();
        lease.on_press(A, t0);
        lease.mark_released(A);

        // Observed from 350 ms, confirmed at 550 ms: still too early.
        assert_eq!(
            renew_confirmed(&mut lease, A, t0 + ms(350), RepeatMode::System),
            Renewal::StillReleased
        );
        // Confirmed already: no new observation, only the 600 ms rule.
        assert_eq!(
            lease.renew(A, t0 + ms(600), RepeatMode::System),
            Renewal::StillReleased
        );
        assert_eq!(
            lease.renew(A, t0 + ms(601), RepeatMode::System),
            Renewal::Repress
        );
        lease.mark_active(A, t0 + ms(601));
        assert_eq!(lease.phase(A), Some(KeyPhase::Active));
        assert_eq!(lease.next_check(RepeatMode::System), Some(t0 + ms(851)));
    }

    #[test]
    fn only_the_most_recent_non_modifier_press_is_pressed_again() {
        const B: u32 = Linux::KeyB as u32;
        let t0 = Instant::now();
        let later = t0 + ms(1200);
        for mode in [RepeatMode::Synthesized, RepeatMode::System] {
            let mut lease = HandleLease::default();
            lease.on_press(A, t0);
            lease.on_press(B, t0);
            lease.on_press(SHIFT, t0); // a modifier does not take over
            lease.mark_released(A);
            lease.mark_released(B);
            assert_eq!(
                renew_confirmed(&mut lease, A, later, mode),
                Renewal::StillReleased,
                "{mode:?}"
            );
            assert_eq!(
                renew_confirmed(&mut lease, B, later, mode),
                Renewal::Repress,
                "{mode:?}"
            );

            // B released for real: A still never becomes eligible.
            assert!(!lease.on_release(B));
            assert_eq!(
                lease.renew(A, later + ms(300), mode),
                Renewal::StillReleased,
                "{mode:?}"
            );
        }
    }

    #[test]
    fn adopted_keys_are_never_pressed_again() {
        let t0 = Instant::now();
        let mut lease = HandleLease::default();
        lease.adopt(A, t0);
        lease.mark_released(A);
        assert_eq!(
            renew_confirmed(&mut lease, A, t0 + ms(1200), RepeatMode::Synthesized),
            Renewal::StillReleased
        );
    }

    /// Renew a lapsed `key` at `at`, `at + 100` and `at + 200` ms: the first
    /// two only observe it; returns what the third, confirmed one decides.
    fn renew_confirmed(
        lease: &mut HandleLease,
        key: u32,
        at: Instant,
        mode: RepeatMode,
    ) -> Renewal {
        assert_eq!(lease.renew(key, at, mode), Renewal::Observing);
        assert_eq!(lease.renew(key, at + ms(100), mode), Renewal::Observing);
        lease.renew(key, at + ms(200), mode)
    }

    #[test]
    fn timely_renewals_never_observe() {
        let t0 = Instant::now();
        let mut lease = HandleLease::default();
        lease.on_press(A, t0);
        for frame in 1..=20 {
            assert_eq!(
                lease.renew(A, t0 + ms(100 * frame), RepeatMode::Synthesized),
                Renewal::Extended
            );
        }
        // 250 ms apart is still timely.
        assert_eq!(
            lease.renew(A, t0 + ms(2250), RepeatMode::Synthesized),
            Renewal::Extended
        );
    }

    #[test]
    fn a_lapsed_active_key_is_observed_before_it_extends_again() {
        let t0 = Instant::now();
        let mut lease = HandleLease::default();
        lease.on_press(A, t0);
        // 251 ms after the press: lapsed.
        assert_eq!(
            lease.renew(A, t0 + ms(251), RepeatMode::Synthesized),
            Renewal::Observing
        );
        assert_eq!(
            lease.renew(A, t0 + ms(400), RepeatMode::Synthesized),
            Renewal::Observing
        );
        assert_eq!(
            lease.renew(A, t0 + ms(401), RepeatMode::Synthesized),
            Renewal::Extended
        );
        assert_eq!(
            lease.renew(A, t0 + ms(500), RepeatMode::Synthesized),
            Renewal::Extended
        );
        // Renewals during the observation still count for the expiry.
        assert_eq!(
            lease.next_check(RepeatMode::Synthesized),
            Some(t0 + ms(1500))
        );
    }

    #[test]
    fn a_gap_during_the_observation_starts_it_over() {
        let t0 = Instant::now();
        let mut lease = HandleLease::default();
        lease.on_press(A, t0);
        lease.mark_released(A);
        let mode = RepeatMode::Synthesized;
        assert_eq!(lease.renew(A, t0 + ms(1200), mode), Renewal::Observing);
        assert_eq!(lease.renew(A, t0 + ms(1500), mode), Renewal::Observing);
        assert_eq!(lease.renew(A, t0 + ms(1600), mode), Renewal::Observing);
        assert_eq!(lease.renew(A, t0 + ms(1650), mode), Renewal::Repress);
    }

    #[test]
    fn a_lease_release_at_the_pause_mark_is_observed_too() {
        // System repeat releases at exactly 250 ms; a renewal 250 ms after
        // the last one is not a gap, yet the key lapsed.
        let t0 = Instant::now();
        let mut lease = HandleLease::default();
        lease.on_press(A, t0);
        lease.mark_released(A);
        let mode = RepeatMode::System;
        assert_eq!(lease.renew(A, t0 + ms(250), mode), Renewal::Observing);
        assert_eq!(lease.renew(A, t0 + ms(400), mode), Renewal::StillReleased);
        assert_eq!(lease.renew(A, t0 + ms(601), mode), Renewal::Repress);
    }

    #[test]
    fn released_modifier_count_tracks_every_phase_change() {
        let t0 = Instant::now();
        let mut lease = HandleLease::default();
        assert!(!lease.has_released_modifiers());
        lease.on_press(SHIFT, t0);
        lease.on_press(A, t0);
        lease.mark_released(A);
        assert!(!lease.has_released_modifiers());
        lease.mark_released(SHIFT);
        lease.mark_released(SHIFT);
        assert!(lease.has_released_modifiers());
        lease.mark_active(SHIFT, t0);
        assert!(!lease.has_released_modifiers());
        lease.mark_released(SHIFT);
        assert!(!lease.on_release(SHIFT));
        assert!(!lease.has_released_modifiers());
        lease.on_press(SHIFT, t0);
        lease.mark_released(SHIFT);
        lease.clear_keys();
        assert!(!lease.has_released_modifiers());
    }

    #[test]
    fn a_pending_replay_counts_as_needing_a_restore() {
        let mut lease = HandleLease::default();
        // Nothing to replay without a recorded modifier state.
        lease.set_replay_pending(true);
        assert!(!lease.needs_modifier_restore());

        lease.record_modifiers(ModifierSnapshot::default());
        lease.set_replay_pending(true);
        assert!(lease.needs_modifier_restore());
        assert!(!lease.has_released_modifiers());
        lease.set_replay_pending(false);
        assert!(!lease.needs_modifier_restore());

        lease.set_replay_pending(true);
        lease.clear_keys();
        assert!(!lease.needs_modifier_restore());
    }

    #[test]
    fn invalidating_the_modifier_state_drops_a_pending_replay() {
        let mut lease = HandleLease::default();
        lease.record_modifiers(ModifierSnapshot {
            depressed: 1,
            ..ModifierSnapshot::default()
        });
        lease.set_replay_pending(true);
        lease.invalidate_modifiers();
        assert_eq!(lease.last_modifiers(), None);
        assert!(!lease.needs_modifier_restore());
        // Stays false: there is nothing left to replay.
        lease.set_replay_pending(true);
        assert!(!lease.needs_modifier_restore());
    }

    #[test]
    fn clearing_returns_only_lease_released_keys() {
        let t0 = Instant::now();
        let mut lease = HandleLease::default();
        lease.on_press(A, t0);
        lease.on_press(SHIFT, t0);
        lease.mark_released(SHIFT);

        assert_eq!(lease.clear_keys(), HashSet::from([SHIFT]));
        assert!(lease.keys().is_empty());
    }
}
