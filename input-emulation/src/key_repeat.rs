//! Lease-gated key repeat shared by the backends that synthesize their own
//! repeat stream (macOS, Windows).

use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::time::{Instant, sleep};

use crate::key_lease::LEASE_PAUSE_AFTER;

/// Shortest repeat window. With a first-repeat delay below the lease pause,
/// the window shrinks towards the delay so the confirmation given at the
/// press itself has lapsed before the first repeat; below this floor a press
/// alone may still allow a few rounds.
pub(crate) const MIN_REPEAT_WINDOW: Duration = Duration::from_millis(150);

/// How long one confirmation keeps a repeat with first-repeat `delay` alive.
pub(crate) fn repeat_window(delay: Duration) -> Duration {
    LEASE_PAUSE_AFTER.min(delay.max(MIN_REPEAT_WINDOW))
}

/// Last time the peer confirmed the currently repeating key is still held.
///
/// `None` means unrestricted (key lease off, legacy behavior); `Some(t)`
/// allows a repeat only while `now < t + window`. A `Mutex` rather than
/// `Rc<Cell>` keeps every backend holding one `Send`, as `trait Emulation`
/// requires.
#[derive(Clone, Debug, Default)]
pub(crate) struct RepeatGate(Arc<Mutex<Option<Instant>>>);

impl RepeatGate {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    pub(crate) fn set(&self, confirmed_at: Option<Instant>) {
        *self.0.lock().unwrap_or_else(|e| e.into_inner()) = confirmed_at;
    }

    pub(crate) fn allows(&self, now: Instant, window: Duration) -> bool {
        self.0
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .is_none_or(|confirmed_at| now < confirmed_at + window)
    }
}

/// Emit a repeat after `delay`, then every `interval`, for as long as the
/// task lives. Each round, the first included, asks `gate` first and skips the
/// round when it is closed, so a renewed lease resumes on the next round
/// without restarting the task.
pub(crate) async fn run_repeat(
    delay: Duration,
    interval: Duration,
    gate: RepeatGate,
    mut emit: impl FnMut(),
) {
    let window = repeat_window(delay);
    sleep(delay).await;
    loop {
        if gate.allows(Instant::now(), window) {
            emit();
        }
        sleep(interval).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    const DELAY: Duration = Duration::from_millis(500);
    const INTERVAL: Duration = Duration::from_millis(83);
    const RENEW_EVERY: Duration = Duration::from_millis(50);

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    /// Spawn a repeat task counting emitted repeats.
    fn start_with(
        delay: Duration,
        interval: Duration,
        gate: &RepeatGate,
    ) -> (Arc<AtomicUsize>, tokio::task::JoinHandle<()>) {
        let count = Arc::new(AtomicUsize::new(0));
        let counter = count.clone();
        let gate = gate.clone();
        let task = tokio::spawn(async move {
            run_repeat(delay, interval, gate, move || {
                counter.fetch_add(1, Ordering::SeqCst);
            })
            .await;
        });
        (count, task)
    }

    fn start(gate: &RepeatGate) -> (Arc<AtomicUsize>, tokio::task::JoinHandle<()>) {
        start_with(DELAY, INTERVAL, gate)
    }

    /// Confirm the key `times` times, `every` apart.
    async fn confirm_for(gate: &RepeatGate, times: u32, every: Duration) {
        for _ in 0..times {
            gate.set(Some(Instant::now()));
            sleep(every).await;
        }
    }

    /// Repeats an unrestricted key emits by `elapsed`.
    fn expected_repeats(delay: Duration, interval: Duration, elapsed: Duration) -> usize {
        if elapsed < delay {
            0
        } else {
            ((elapsed - delay).as_millis() / interval.as_millis()) as usize + 1
        }
    }

    #[test]
    fn repeat_window_follows_short_delays_down_to_the_floor() {
        assert_eq!(repeat_window(ms(500)), ms(250));
        assert_eq!(repeat_window(ms(250)), ms(250));
        assert_eq!(repeat_window(ms(166)), ms(166));
        assert_eq!(repeat_window(ms(100)), ms(150));
    }

    #[tokio::test(start_paused = true)]
    async fn ungated_repeat_runs_forever_with_exact_delay_and_interval() {
        let gate = RepeatGate::new();
        let (count, task) = start(&gate);

        sleep(ms(499)).await;
        assert_eq!(count.load(Ordering::SeqCst), 0);
        sleep(ms(2)).await; // t = 501
        assert_eq!(count.load(Ordering::SeqCst), 1);
        sleep(ms(83 * 10)).await; // t = 1331
        assert_eq!(count.load(Ordering::SeqCst), 11);
        sleep(ms(60_000)).await;
        assert_eq!(
            count.load(Ordering::SeqCst),
            expected_repeats(DELAY, INTERVAL, ms(61_331)),
            "an ungated repeat never stops on its own"
        );
        task.abort();
    }

    #[tokio::test(start_paused = true)]
    async fn unrenewed_lease_allows_no_repeat_at_all() {
        let gate = RepeatGate::new();
        gate.set(Some(Instant::now()));
        let (count, task) = start(&gate);

        sleep(ms(1000)).await;
        assert_eq!(count.load(Ordering::SeqCst), 0);
        sleep(ms(5000)).await;
        assert_eq!(count.load(Ordering::SeqCst), 0);
        task.abort();
    }

    #[tokio::test(start_paused = true)]
    async fn renewed_lease_repeats_at_the_configured_rate() {
        let gate = RepeatGate::new();
        gate.set(Some(Instant::now()));
        let (count, task) = start(&gate);

        confirm_for(&gate, 40, RENEW_EVERY).await; // t = 2000
        sleep(ms(1)).await;
        // 500 ms delay then every 83 ms: 19 repeats within 2 s.
        assert_eq!(
            count.load(Ordering::SeqCst),
            expected_repeats(DELAY, INTERVAL, ms(2001))
        );
        assert_eq!(count.load(Ordering::SeqCst), 19);
        task.abort();
    }

    #[tokio::test(start_paused = true)]
    async fn repeat_pauses_once_renewal_stops_for_more_than_the_pause() {
        let gate = RepeatGate::new();
        gate.set(Some(Instant::now()));
        let (count, task) = start(&gate);

        confirm_for(&gate, 20, RENEW_EVERY).await; // last at 950 ms, open until 1200 ms
        sleep(ms(2000)).await;
        // Rounds at 500 + 83k below 1200 ms: k = 0..=8.
        assert_eq!(count.load(Ordering::SeqCst), 9);
        task.abort();
    }

    #[tokio::test(start_paused = true)]
    async fn repeat_resumes_when_renewal_comes_back() {
        let gate = RepeatGate::new();
        gate.set(Some(Instant::now()));
        let (count, task) = start(&gate);

        confirm_for(&gate, 20, RENEW_EVERY).await; // t = 1000
        sleep(ms(500)).await; // t = 1500, paused since 1200 ms
        assert_eq!(count.load(Ordering::SeqCst), 9);
        confirm_for(&gate, 10, RENEW_EVERY).await; // t = 2000
        sleep(ms(1)).await;
        // Resumes on the existing grid: rounds at 1579..=1994 ms (k = 13..=18).
        assert_eq!(count.load(Ordering::SeqCst), 9 + 6);
        task.abort();
    }

    #[tokio::test(start_paused = true)]
    async fn short_first_delay_without_renewal_allows_no_repeat() {
        // InitialKeyRepeat = 10 ticks (166 ms), KeyRepeat = 1 tick (16 ms).
        let gate = RepeatGate::new();
        gate.set(Some(Instant::now()));
        let (count, task) = start_with(ms(166), ms(16), &gate);

        sleep(ms(3000)).await;
        assert_eq!(count.load(Ordering::SeqCst), 0);
        task.abort();
    }

    #[tokio::test(start_paused = true)]
    async fn short_first_delay_with_renewal_repeats_without_gaps() {
        let gate = RepeatGate::new();
        gate.set(Some(Instant::now()));
        let (count, task) = start_with(ms(166), ms(16), &gate);

        confirm_for(&gate, 20, ms(100)).await; // t = 2000, last at 1900 ms
        sleep(ms(1)).await;
        assert_eq!(
            count.load(Ordering::SeqCst),
            expected_repeats(ms(166), ms(16), ms(2001))
        );
        assert_eq!(count.load(Ordering::SeqCst), 115);
        task.abort();
    }

    #[tokio::test(start_paused = true)]
    async fn delay_below_the_window_floor_allows_a_bounded_burst_without_renewal() {
        // Known limit: with a 100 ms delay the 150 ms floor leaves rounds at
        // 100 + interval * k < 150 open on the press confirmation alone, i.e.
        // at most ceil((150 - 100) / interval) repeats.
        for (interval, bound) in [(16, 4), (25, 2)] {
            let gate = RepeatGate::new();
            gate.set(Some(Instant::now()));
            let (count, task) = start_with(ms(100), ms(interval), &gate);

            sleep(ms(3000)).await;
            assert_eq!(count.load(Ordering::SeqCst), bound, "interval {interval}");
            assert_eq!(bound as u64, (150 - 100u64).div_ceil(interval));
            task.abort();
        }
    }
}
