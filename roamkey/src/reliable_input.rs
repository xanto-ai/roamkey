//! Input that is delivered exactly once and in order, or reported as undelivered.
//!
//! Two state machines without I/O: [`SendQueue`] on the controlling computer
//! and [`ReceiveLog`] on the controlled one, one of each per handover serial.
//! Every item gets a consecutive number. The sender keeps an item until the
//! receiver confirms that it was *executed* and repeats all unconfirmed items
//! in every frame; the receiver executes each number once, without gaps.
//! No item is ever dropped because of time: what can't be delivered ends up in
//! [`SendStats::undelivered`].
//!
//! Time is always passed in, frames and acknowledgements are carried by the
//! caller. Nothing here may show which keys were pressed, not even in `Debug`.

use std::{
    collections::{BTreeMap, VecDeque},
    fmt::{self, Debug, Display, Formatter},
    sync::atomic::{AtomicU64, Ordering},
    time::{Duration, Instant},
};

use input_event::{Event, KeyboardEvent, PointerEvent, scancode};
use roamkey_proto::{InputFrame, MAX_HELD_KEYS, MAX_INPUT_FRAME_SIZE};

/// Unconfirmed items a queue holds at most.
pub(crate) const MAX_QUEUED_ITEMS: usize = 4096;
/// Without any progress for this long, the sender gives the control back.
pub(crate) const GIVE_UP_AFTER: Duration = Duration::from_secs(5);
/// Added once if the peer is just coming back when that time is over.
pub(crate) const RECONNECT_GRACE: Duration = Duration::from_secs(1);
/// The receiver forgets a silent handover after this time. Longer than the
/// sender waits, because that one alone decides whether to give up.
const FORGET_AFTER: Duration = Duration::from_secs(10);
/// A host that was silent for this long gave up and can't continue any more.
const HOST_GIVES_UP_AFTER: Duration = GIVE_UP_AFTER.saturating_add(RECONNECT_GRACE);
/// Unconfirmed motions in flight before further motion is merged and held back.
const MOTION_WINDOW: usize = 32;
const MAX_FRAMES_PER_POLL: usize = 4;
/// While a key is held, a frame is sent at least this often.
const HELD_INTERVAL: Duration = Duration::from_millis(100);
const RESEND_MIN: Duration = Duration::from_millis(20);
const RESEND_MAX: Duration = Duration::from_millis(50);
/// Upper limit of the resend interval once repetitions stay unanswered.
const RESEND_BACKOFF_MAX: Duration = Duration::from_millis(100);
/// Resend interval until the first round trip was measured.
const RESEND_UNKNOWN: Duration = Duration::from_millis(30);
/// How long the receiver may delay the acknowledgement of plain motion; the
/// resend interval includes it.
const MOTION_ACK_DELAY: Duration = Duration::from_millis(10);
/// Waiting longer than this for progress counts as a stall in the statistics.
const STALL: Duration = Duration::from_millis(250);

/// `(key, down)` of a key event.
fn key_transition(event: &Event) -> Option<(u32, bool)> {
    match event {
        Event::Keyboard(KeyboardEvent::Key { key, state, .. }) => Some((*key, *state != 0)),
        _ => None,
    }
}

fn is_motion(event: &Event) -> bool {
    matches!(event, Event::Pointer(PointerEvent::Motion { .. }))
}

fn is_modifier(key: u32) -> bool {
    use scancode::Linux::*;
    matches!(
        scancode::Linux::try_from(key),
        Ok(KeyLeftShift
            | KeyRightShift
            | KeyLeftCtrl
            | KeyRightCtrl
            | KeyLeftAlt
            | KeyRightalt
            | KeyLeftMeta
            | KeyRightmeta
            | KeyCapsLock)
    )
}

/// Whether the user would miss `event`: a key press other than a modifier.
/// Both ends count `keys` with it, the sender also `undelivered`.
fn counts_as_key(event: &Event) -> bool {
    key_transition(event).is_some_and(|(key, down)| down && !is_modifier(key))
}

fn earliest(times: impl IntoIterator<Item = Option<Instant>>) -> Option<Instant> {
    times.into_iter().flatten().min()
}

/// What became of an event given to [`SendQueue::push`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[must_use]
pub(crate) enum Push {
    /// Will be delivered or counted as undelivered.
    Queued,
    /// Changes nothing: the system's own key repeat, or the release of a key
    /// that is not down.
    Ignored,
    /// The queue is full: end the control now. The event was counted as
    /// undelivered if it is a key press, and nothing is accepted any more.
    Full,
    /// The queue was sealed; the event belongs to somebody else.
    Sealed,
}

struct Item {
    event: Event,
    queued: Instant,
    first_sent: Option<Instant>,
    /// Sent more than once, so its acknowledgement tells no round-trip time.
    repeated: bool,
}

/// Counters of one handover on the controlling computer. `Display` is the
/// part of the log line after `handover N: `.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct SendStats {
    /// Numbers assigned.
    pub items: u64,
    /// Key presses, without modifiers.
    pub keys: u64,
    /// Last number confirmed as executed.
    pub applied: u64,
    /// Times unconfirmed input was repeated because no answer came.
    pub resent: u64,
    /// Longest time from queueing an item to its confirmation.
    pub max_ack: Duration,
    /// Times no progress was made for more than [`STALL`].
    pub stalls: u64,
    /// Key presses, without modifiers, that were not confirmed. If the peer
    /// vanished between executing and confirming, they may have arrived.
    pub undelivered: u64,
    /// Times the handover continued on a new connection.
    pub resumed: u64,
    /// Keys and buttons released by [`SendQueue::seal`].
    pub released: u64,
}

impl Display for SendStats {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "items={} keys={} applied={} resent={} max_ack={}ms stalls={} undelivered={} \
             resumed={} released={}",
            self.items,
            self.keys,
            self.applied,
            self.resent,
            self.max_ack.as_millis(),
            self.stalls,
            self.undelivered,
            self.resumed,
            self.released
        )
    }
}

/// Input of one handover on its way to the controlled computer.
///
/// Life cycle: [`new`](Self::new) when the enter request is sent,
/// [`on_entered`](Self::on_entered) when it is confirmed, then
/// [`push`](Self::push) / [`poll_frames`](Self::poll_frames) /
/// [`on_ack`](Self::on_ack) until [`seal`](Self::seal), then
/// [`poll_leave`](Self::poll_leave) until [`on_leave_acked`](Self::on_leave_acked)
/// makes [`is_done`](Self::is_done) true. [`gave_up`](Self::gave_up) may turn
/// true at any point. In both cases [`finish`](Self::finish) tells the result.
pub(crate) struct SendQueue {
    serial: u32,
    /// Items `acked + 1 ..`, without gaps.
    items: VecDeque<Item>,
    acked: u64,
    /// Highest number that ever was in a frame.
    sent: u64,
    /// Keys down after the last queued item, in the order of pressing.
    held: Vec<u32>,
    buttons: Vec<u32>,
    /// Motions among `items`.
    motions: usize,
    entered: bool,
    connected: bool,
    /// A new connection was not confirmed by any acknowledgement yet.
    resuming: bool,
    sealed: Option<u64>,
    leave_acked: bool,
    leave_sent: Option<Instant>,
    overflowed: bool,
    /// There are items that go out without waiting for the resend timer.
    flush: bool,
    last_frame: Option<Instant>,
    /// Repetitions since the last progress.
    attempts: u32,
    round_trip: Option<Duration>,
    /// Start of the wait that ends in giving up. `None` while nothing is
    /// awaited from the peer.
    waiting_since: Option<Instant>,
    /// The connection broke during this wait, and the peer answers again.
    coming_back: bool,
    /// Latest time seen, for wake-ups that are due immediately.
    clock: Instant,
    stats: SendStats,
}

impl SendQueue {
    pub(crate) fn new(serial: u32, now: Instant) -> Self {
        Self {
            serial,
            items: VecDeque::new(),
            acked: 0,
            sent: 0,
            held: Vec::new(),
            buttons: Vec::new(),
            motions: 0,
            entered: false,
            connected: true,
            resuming: false,
            sealed: None,
            leave_acked: false,
            leave_sent: None,
            overflowed: false,
            flush: false,
            last_frame: None,
            attempts: 0,
            round_trip: None,
            waiting_since: None,
            coming_back: false,
            clock: now,
            stats: SendStats::default(),
        }
    }

    pub(crate) fn serial(&self) -> u32 {
        self.serial
    }

    pub(crate) fn is_entered(&self) -> bool {
        self.entered
    }

    /// Number the next item gets.
    fn next_seq(&self) -> u64 {
        self.acked + self.items.len() as u64 + 1
    }

    /// Queue an event that was taken from the user while this computer is
    /// being controlled.
    pub(crate) fn push(&mut self, event: Event, now: Instant) -> Push {
        self.tick(now);
        if self.sealed.is_some() {
            return Push::Sealed;
        }
        if matches!(event, Event::Clipboard(_)) {
            return Push::Ignored;
        }
        // Before the size check, so that the repeats of a key that found the
        // queue full are not counted as further presses.
        if !self.track_held(&event) {
            return Push::Ignored;
        }
        if let Event::Pointer(PointerEvent::Motion { time, dx, dy }) = event {
            if !self.overflowed && self.merge_motion(time, dx, dy) {
                return Push::Queued;
            }
        }
        if self.overflowed || self.items.len() >= MAX_QUEUED_ITEMS {
            self.overflowed = true;
            self.count_lost(&event);
            return Push::Full;
        }
        self.append(event, now);
        Push::Queued
    }

    /// `event` will not be delivered.
    fn count_lost(&mut self, event: &Event) {
        if counts_as_key(event) {
            self.stats.keys += 1;
            self.stats.undelivered += 1;
        }
    }

    /// Returns `false` if the event does not change the state of its key.
    fn track_held(&mut self, event: &Event) -> bool {
        if let Some((key, down)) = key_transition(event) {
            let at = self.held.iter().position(|held| *held == key);
            match (at, down) {
                (None, true) => self.held.push(key),
                (Some(at), false) => {
                    self.held.remove(at);
                }
                _ => return false,
            }
        } else if let Event::Pointer(PointerEvent::Button { button, state, .. }) = event {
            self.buttons.retain(|held| held != button);
            if *state != 0 {
                self.buttons.push(*button);
            }
        }
        true
    }

    /// With the motion window full, add to a motion that was not sent yet.
    fn merge_motion(&mut self, time: u32, dx: f64, dy: f64) -> bool {
        let unsent = self.next_seq() - 1 > self.sent;
        if !unsent || self.motions < MOTION_WINDOW {
            return false;
        }
        let Some(Item {
            event:
                Event::Pointer(PointerEvent::Motion {
                    time: last_time,
                    dx: last_dx,
                    dy: last_dy,
                }),
            ..
        }) = self.items.back_mut()
        else {
            return false;
        };
        *last_time = time;
        *last_dx += dx;
        *last_dy += dy;
        true
    }

    fn append(&mut self, event: Event, now: Instant) {
        // Motion beyond the window waits for an acknowledgement, the resend
        // timer or a more important item: a stalled network must not be
        // flooded with ever longer frames.
        if is_motion(&event) {
            self.flush |= self.motions < MOTION_WINDOW;
            self.motions += 1;
        } else {
            self.flush = true;
        }
        self.stats.keys += u64::from(counts_as_key(&event));
        self.items.push_back(Item {
            event,
            queued: now,
            first_sent: None,
            repeated: false,
        });
        // Already set while the connection is down: control returns to the
        // user a fixed time after the interruption, not after the last key.
        self.waiting_since.get_or_insert(now);
    }

    /// The peer confirmed the enter request. `map` turns every event queued
    /// so far into the one to send (sender-side key aliases); later events
    /// are given to [`push`](Self::push) already mapped. Until this call the
    /// queue holds the raw events, so that [`take_unsent`](Self::take_unsent)
    /// can hand them to a peer with another mapping.
    pub(crate) fn on_entered(&mut self, now: Instant, mut map: impl FnMut(Event) -> Option<Event>) {
        self.tick(now);
        if self.entered {
            return;
        }
        self.entered = true;
        for item in self.reset_unsent() {
            if let Some(event) = map(item.event) {
                if self.track_held(&event) {
                    self.append(event, item.queued);
                }
            }
        }
        self.restart_wait(now);
    }

    /// Forget everything queued; only valid while nothing was ever sent.
    fn reset_unsent(&mut self) -> VecDeque<Item> {
        debug_assert_eq!((self.sent, self.acked), (0, 0));
        self.held.clear();
        self.buttons.clear();
        self.motions = 0;
        self.flush = false;
        let items = std::mem::take(&mut self.items);
        self.stats.keys -= Self::count_keys(&items);
        items
    }

    /// The user moved on before the peer confirmed the enter request: returns
    /// the raw keys, modifiers and clicks that no computer has seen, to be
    /// pushed into the queue of the next computer. Push them *before* the keys
    /// that are held right now; the duplicates are ignored.
    ///
    /// Empty once the enter request was confirmed: that input belongs to this
    /// peer and is still delivered to it after [`seal`](Self::seal).
    #[must_use]
    pub(crate) fn take_unsent(&mut self) -> Vec<Event> {
        if self.entered {
            return Vec::new();
        }
        if !self.resuming && self.connected {
            self.waiting_since = None;
        }
        self.reset_unsent()
            .into_iter()
            .map(|item| item.event)
            .filter(|event| {
                matches!(
                    event,
                    Event::Keyboard(_) | Event::Pointer(PointerEvent::Button { .. })
                )
            })
            .collect()
    }

    /// Frames to send now. Call after every [`push`](Self::push) and
    /// [`on_ack`](Self::on_ack), and at [`next_wakeup`](Self::next_wakeup).
    pub(crate) fn poll_frames(&mut self, now: Instant) -> Vec<InputFrame> {
        self.tick(now);
        if !self.entered || !self.connected {
            return Vec::new();
        }
        let resend = self.resend_at().is_some_and(|at| now >= at);
        let keepalive = self.keepalive_at().is_some_and(|at| now >= at);
        let flush = std::mem::take(&mut self.flush);
        if !(flush || resend || keepalive) {
            return Vec::new();
        }
        let frames = self.build_frames();
        let last = frames
            .last()
            .map_or(0, |frame| frame.first_seq + frame.items.len() as u64 - 1);
        let overdue = resend || keepalive;
        if last <= self.sent && !overdue {
            // Nothing new fits in; repeating the same input is up to the timers.
            return Vec::new();
        }
        if overdue && self.sent > self.acked {
            self.stats.resent += 1;
            self.attempts += 1;
        }
        for item in self.items.iter_mut().take((last - self.acked) as usize) {
            item.repeated |= item.first_sent.is_some();
            item.first_sent.get_or_insert(now);
        }
        self.sent = self.sent.max(last);
        self.last_frame = Some(now);
        frames
    }

    /// The unconfirmed items from the oldest on, as many as fit.
    fn build_frames(&self) -> Vec<InputFrame> {
        let held_keys: Vec<u32> = self.held.iter().take(MAX_HELD_KEYS).copied().collect();
        let mut len = InputFrame::empty_len(held_keys.len());
        let mut frames = vec![InputFrame {
            serial: self.serial,
            first_seq: self.acked + 1,
            held_keys: held_keys.clone(),
            items: Vec::new(),
        }];
        for (seq, item) in (self.acked + 1..).zip(&self.items) {
            let item_len = InputFrame::item_len(&item.event).expect("only input is queued");
            if len + item_len > MAX_INPUT_FRAME_SIZE {
                if frames.len() == MAX_FRAMES_PER_POLL {
                    break;
                }
                len = InputFrame::empty_len(held_keys.len());
                frames.push(InputFrame {
                    serial: self.serial,
                    first_seq: seq,
                    held_keys: held_keys.clone(),
                    items: Vec::new(),
                });
            }
            len += item_len;
            let frame = frames.last_mut().expect("starts with one frame");
            frame.items.push(item.event.clone());
        }
        frames
    }

    /// `InputAck` of this serial. Returns `false` if it names a number that
    /// was never sent; it is ignored then.
    pub(crate) fn on_ack(&mut self, applied: u64, now: Instant) -> bool {
        self.tick(now);
        if applied > self.sent {
            return false;
        }
        self.resuming = false;
        if applied > self.acked {
            self.confirm(applied, now);
        } else if !self.awaiting() {
            self.restart_wait(now);
        }
        true
    }

    fn confirm(&mut self, applied: u64, now: Instant) {
        if self
            .waiting_since
            .is_some_and(|since| now.saturating_duration_since(since) > STALL)
        {
            self.stats.stalls += 1;
        }
        let count = (applied - self.acked) as usize;
        for item in self.items.drain(..count) {
            self.acked += 1;
            self.motions -= usize::from(is_motion(&item.event));
            let waited = now.saturating_duration_since(item.queued);
            self.stats.max_ack = self.stats.max_ack.max(waited);
            // The newest confirmed item is the one the peer answered to.
            if let (true, false, Some(sent)) =
                (self.acked == applied, item.repeated, item.first_sent)
            {
                let sample = now.saturating_duration_since(sent);
                self.round_trip = Some(match self.round_trip {
                    Some(average) => (average * 7 + sample) / 8,
                    None => sample,
                });
            }
        }
        self.attempts = 0;
        if self.sent < self.next_seq() - 1 {
            self.flush = true;
        }
        self.restart_wait(now);
    }

    /// The peer made progress: it has the full time again for what is left.
    fn restart_wait(&mut self, now: Instant) {
        self.waiting_since = self.awaiting().then_some(now);
        self.coming_back = false;
    }

    /// Whether anything is expected from the peer.
    fn awaiting(&self) -> bool {
        !self.items.is_empty()
            || self.resuming
            || !self.connected
            || (self.sealed.is_some() && !self.leave_acked)
    }

    /// The connection is gone. Keep pushing; nothing is sent meanwhile.
    ///
    /// `last_heard` is when anything arrived on it for the last time. It was
    /// dead from then on, which is noticed only seconds later, so that is
    /// where the wait starts. A wait that started earlier goes on: a
    /// connection that keeps breaking must not extend it.
    pub(crate) fn on_disconnected(&mut self, last_heard: Option<Instant>, now: Instant) {
        self.tick(now);
        if !self.connected {
            return;
        }
        self.connected = false;
        self.coming_back = false;
        let dead_since = last_heard.map_or(now, |heard| heard.min(now));
        self.waiting_since = earliest([self.waiting_since, Some(dead_since)]);
    }

    /// While disconnected: whether the peer answers a new connection that is
    /// not ready yet.
    pub(crate) fn set_coming_back(&mut self, coming_back: bool) {
        if !self.connected {
            self.coming_back = coming_back;
        }
    }

    /// There is a new connection to the same peer: the next
    /// [`poll_frames`](Self::poll_frames) repeats everything unconfirmed at
    /// once, or an empty frame, until the peer answers.
    pub(crate) fn on_reconnected(&mut self, now: Instant) {
        self.tick(now);
        if self.connected {
            return;
        }
        self.connected = true;
        if self.entered {
            self.resuming = true;
            self.coming_back = true;
            self.stats.resumed += 1;
        } else if !self.awaiting() {
            self.restart_wait(now);
        }
        self.last_frame = None;
        self.leave_sent = None;
        self.attempts = 0;
        self.round_trip = None;
    }

    /// End the queue and return `last_seq`. Whatever is still held is
    /// released first, and the modifiers are cleared.
    ///
    /// Before the enter request was confirmed nothing is delivered: what
    /// [`take_unsent`](Self::take_unsent) did not move on is undelivered.
    pub(crate) fn seal(&mut self, now: Instant) -> u64 {
        self.tick(now);
        if let Some(last) = self.sealed {
            return last;
        }
        if self.entered {
            // Last pressed, first released: a shortcut ends before its modifier.
            while let Some(key) = self.held.pop() {
                self.stats.released += 1;
                let release = KeyboardEvent::Key {
                    time: 0,
                    key,
                    state: 0,
                };
                self.append(Event::Keyboard(release), now);
            }
            while let Some(button) = self.buttons.pop() {
                self.stats.released += 1;
                let release = PointerEvent::Button {
                    time: 0,
                    button,
                    state: 0,
                };
                self.append(Event::Pointer(release), now);
            }
            let cleared = KeyboardEvent::Modifiers {
                depressed: 0,
                latched: 0,
                locked: 0,
                group: 0,
            };
            self.append(Event::Keyboard(cleared), now);
        } else {
            for item in self.reset_unsent() {
                self.count_lost(&item.event);
            }
        }
        let last = self.next_seq() - 1;
        self.sealed = Some(last);
        self.waiting_since.get_or_insert(now);
        last
    }

    /// `last_seq` if an `InputLeave` has to be sent now; repeats until
    /// [`on_leave_acked`](Self::on_leave_acked). It may overtake the frames.
    #[must_use]
    pub(crate) fn poll_leave(&mut self, now: Instant) -> Option<u64> {
        self.tick(now);
        if self.leave_at().is_none_or(|at| now < at) {
            return None;
        }
        self.leave_sent = Some(now);
        self.sealed
    }

    /// `HandoverLeaveAck` of this serial: the peer executed everything up to
    /// `last_seq`. A peer that did not must answer `OwnershipLost` instead.
    pub(crate) fn on_leave_acked(&mut self, now: Instant) {
        self.tick(now);
        let Some(last) = self.sealed else {
            return;
        };
        self.resuming = false;
        self.leave_acked = true;
        if last > self.acked {
            self.sent = self.sent.max(last);
            self.confirm(last, now);
        } else {
            self.restart_wait(now);
        }
    }

    /// Everything was delivered and the peer let go.
    pub(crate) fn is_done(&self) -> bool {
        self.leave_acked
    }

    /// Whether to end the control and tell the user: the queue is full, or
    /// something is expected from the peer (a confirmation that brings
    /// progress, or a new connection) and did not come for [`GIVE_UP_AFTER`].
    ///
    /// The time runs from the last progress or the first item in an empty
    /// queue, whichever is later, or from the last sign of life of a
    /// connection that broke. A long idle time therefore does not count, and
    /// neither does an acknowledgement that only repeats the old number: the
    /// peer is alive but executes nothing.
    ///
    /// If the peer is coming back at that moment, it gets [`RECONNECT_GRACE`]
    /// on top to confirm what is waiting.
    pub(crate) fn gave_up(&self, now: Instant) -> bool {
        self.overflowed || self.give_up_at().is_some_and(|at| now >= at)
    }

    fn give_up_at(&self) -> Option<Instant> {
        let grace = if self.coming_back {
            RECONNECT_GRACE
        } else {
            Duration::ZERO
        };
        self.waiting_since
            .map(|since| since + GIVE_UP_AFTER + grace)
    }

    /// Time until [`gave_up`](Self::gave_up) turns true without progress.
    pub(crate) fn patience(&self, now: Instant) -> Duration {
        self.give_up_at()
            .map_or(GIVE_UP_AFTER, |at| at.saturating_duration_since(now))
    }

    /// When to call [`poll_frames`](Self::poll_frames),
    /// [`poll_leave`](Self::poll_leave) and [`gave_up`](Self::gave_up) next.
    /// May lie in the past. `None`: not before the next event.
    pub(crate) fn next_wakeup(&self) -> Option<Instant> {
        if self.overflowed {
            return Some(self.clock);
        }
        let frames = if self.entered && self.connected {
            earliest([
                self.flush.then_some(self.clock),
                self.resend_at(),
                self.keepalive_at(),
            ])
        } else {
            None
        };
        earliest([frames, self.leave_at(), self.give_up_at()])
    }

    fn resend_at(&self) -> Option<Instant> {
        (self.resuming || !self.items.is_empty()).then(|| self.after_last_frame(self.interval()))
    }

    fn keepalive_at(&self) -> Option<Instant> {
        (!self.held.is_empty()).then(|| self.after_last_frame(HELD_INTERVAL))
    }

    fn after_last_frame(&self, interval: Duration) -> Instant {
        self.last_frame.map_or(self.clock, |at| at + interval)
    }

    fn leave_at(&self) -> Option<Instant> {
        (self.sealed.is_some() && !self.leave_acked && self.connected).then(|| {
            self.leave_sent
                .map_or(self.clock, |at| at + self.interval())
        })
    }

    fn interval(&self) -> Duration {
        let base = self.round_trip.map_or(RESEND_UNKNOWN, |round_trip| {
            (round_trip * 2 + MOTION_ACK_DELAY).clamp(RESEND_MIN, RESEND_MAX)
        });
        (base * (1 + self.attempts / 2)).min(RESEND_BACKOFF_MAX)
    }

    fn tick(&mut self, now: Instant) {
        self.clock = self.clock.max(now);
    }

    /// Key presses, without modifiers, that are not confirmed so far.
    pub(crate) fn undelivered(&self) -> u64 {
        self.stats.undelivered + Self::count_keys(&self.items)
    }

    /// 本次交接中已入队、尝试发送、确认执行的非修饰键按下次数。
    /// 按输入项统计，同一项的补发不重复计算。
    #[cfg(target_os = "macos")]
    pub(crate) fn key_progress(&self) -> (u64, u64, u64) {
        let queued = self.stats.keys - self.stats.undelivered;
        let mut attempted = queued;
        let mut confirmed = queued;
        for item in &self.items {
            if counts_as_key(&item.event) {
                confirmed -= 1;
                if item.first_sent.is_none() {
                    attempted -= 1;
                }
            }
        }
        (queued, attempted, confirmed)
    }

    fn count_keys(items: &VecDeque<Item>) -> u64 {
        items
            .iter()
            .filter(|item| counts_as_key(&item.event))
            .count() as u64
    }

    /// The final counters. Call once, when [`is_done`](Self::is_done), when
    /// [`gave_up`](Self::gave_up), or when the peer reports `OwnershipLost`.
    pub(crate) fn finish(self) -> SendStats {
        SendStats {
            items: self.next_seq() - 1,
            applied: self.acked,
            undelivered: self.undelivered(),
            ..self.stats
        }
    }
}

impl Debug for SendQueue {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_struct("SendQueue")
            .field("serial", &self.serial)
            .field("acked", &self.acked)
            .field("sent", &self.sent)
            .field("queued", &self.items.len())
            .field("entered", &self.entered)
            .field("connected", &self.connected)
            .field("sealed", &self.sealed)
            .finish_non_exhaustive()
    }
}

/// Names one attempt of one [`ReceiveLog`] to have input executed. After a
/// failure the following attempt has a higher number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Attempt {
    /// Unique per [`ReceiveLog`] in this process.
    log: u64,
    number: u32,
}

/// Input to execute, in order, answered with [`ReceiveLog::applied`] or
/// [`ReceiveLog::failed`]:
///
/// ```ignore
/// if !gate.admits(batch.attempt) { continue; } // its failure was reported already
/// for (seq, event) in batch.numbered() {
///     let ok = match event { Some(event) => execute(event).await.is_ok(), None => true };
///     if ok { done = Some(seq); } else { gate.fail(batch.attempt); failed = true; break; }
/// }
/// // report `applied(done)` first, then `failed`; then renew with `batch.held`
/// ```
pub(crate) struct Batch {
    pub attempt: Attempt,
    pub first_seq: u64,
    /// `None` is confirmed like the others but must not be executed.
    pub events: Vec<Option<Event>>,
    /// Keys to renew the key lease for, after executing `events`. `None` if
    /// the frame was late: a newer one arrived before, and renewing would
    /// revive a key that was released since.
    pub held: Option<Vec<u32>>,
}

impl Batch {
    pub(crate) fn numbered(&self) -> impl Iterator<Item = (u64, Option<&Event>)> {
        (self.first_seq..).zip(self.events.iter().map(Option::as_ref))
    }
}

impl Debug for Batch {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_struct("Batch")
            .field("attempt", &self.attempt)
            .field("first_seq", &self.first_seq)
            .field("events", &self.events.len())
            .field("held", &self.held.as_ref().map(Vec::len))
            .finish()
    }
}

/// Lets the executing task skip input that was queued behind a failed item.
/// It would run out of order, and is dispatched again under a new [`Attempt`].
/// Also voids input that must not run any more, see [`ReceiveLog::leave`].
#[derive(Debug, Default)]
pub(crate) struct AttemptGate {
    failed: BTreeMap<u64, u32>,
}

impl AttemptGate {
    pub(crate) fn admits(&self, attempt: Attempt) -> bool {
        self.failed
            .get(&attempt.log)
            .is_none_or(|failed| attempt.number > *failed)
    }

    pub(crate) fn fail(&mut self, attempt: Attempt) {
        let failed = self.failed.entry(attempt.log).or_default();
        *failed = attempt.number.max(*failed);
        // Logs are numbered in order: the first belongs to a handover long over.
        if self.failed.len() > 64 {
            self.failed.pop_first();
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Motion,
    Key,
    Other,
}

/// Received but not executed item.
struct Step {
    kind: Kind,
    event: Option<Event>,
}

/// An `InputLeave` whose input was executed completely.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Leave {
    pub mode: u32,
    pub last_seq: u64,
}

/// Counters of one handover on the controlled computer.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct ReceiveStats {
    /// Highest number received in sequence.
    pub items: u64,
    /// Executed key presses, without modifiers.
    pub keys: u64,
    /// Last number executed.
    pub applied: u64,
    /// Frames that brought nothing new.
    pub repeated: u64,
    /// Frames that came before a missing one.
    pub gaps: u64,
    /// Times the system refused an item.
    pub failed: u64,
    /// Times the handover continued on a new connection.
    pub resumed: u64,
}

impl Display for ReceiveStats {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "items={} keys={} applied={} repeated={} gaps={} failed={} resumed={}",
            self.items,
            self.keys,
            self.applied,
            self.repeated,
            self.gaps,
            self.failed,
            self.resumed
        )
    }
}

/// Input of one handover as executed on the controlled computer. Kept by the
/// peer's certificate and the serial, so that it survives a new connection.
///
/// *Dispatched* items were given to the executing task, *applied* ones were
/// reported back as executed. Only the latter are acknowledged.
pub(crate) struct ReceiveLog {
    log: u64,
    attempt: u32,
    serial: u32,
    applied: u64,
    dispatched: u64,
    /// Items `applied + 1 ..` as `filter` left them, also beyond `dispatched`
    /// after a failure: each one passes the filter only once.
    steps: VecDeque<Step>,
    /// Highest number the peer was known to have assigned.
    newest: u64,
    drain: bool,
    leave: Option<Leave>,
    last_seen: Instant,
    /// [`host_gave_up`](Self::host_gave_up) reported this silence.
    given_up: bool,
    ack_at: Option<Instant>,
    stats: ReceiveStats,
}

impl ReceiveLog {
    pub(crate) fn new(serial: u32, now: Instant) -> Self {
        static NEXT_LOG: AtomicU64 = AtomicU64::new(0);
        Self {
            log: NEXT_LOG.fetch_add(1, Ordering::Relaxed),
            attempt: 0,
            serial,
            applied: 0,
            dispatched: 0,
            steps: VecDeque::new(),
            newest: 0,
            drain: false,
            leave: None,
            last_seen: now,
            given_up: false,
            ack_at: None,
            stats: ReceiveStats::default(),
        }
    }

    pub(crate) fn serial(&self) -> u32 {
        self.serial
    }

    /// Unique in this process, unlike the serial, which every host counts on
    /// its own.
    pub(crate) fn id(&self) -> u64 {
        self.log
    }

    /// Last number executed.
    pub(crate) fn applied_seq(&self) -> u64 {
        self.applied
    }

    /// Take a frame of this serial and return what to pass to the executing
    /// task, if anything. `filter` sees every new item exactly once and in
    /// order, even if its execution has to be repeated; returning `None`
    /// swallows the item.
    ///
    /// Pass on batches without events too: they renew the key lease.
    #[must_use]
    pub(crate) fn accept(
        &mut self,
        frame: InputFrame,
        now: Instant,
        mut filter: impl FnMut(Event) -> Option<Event>,
    ) -> Option<Batch> {
        if frame.serial != self.serial || frame.first_seq == 0 {
            return None;
        }
        self.touch(now);
        // The held keys are those after the last item the peer had assigned.
        let last = frame.first_seq + frame.items.len() as u64 - 1;
        let held = (last >= self.newest).then_some(frame.held_keys);
        self.newest = self.newest.max(last);

        let first_seq = self.dispatched + 1;
        let mut events = Vec::new();
        if frame.first_seq > first_seq {
            self.stats.gaps += 1;
        } else {
            let end = self.leave.map_or(u64::MAX, |leave| leave.last_seq);
            for (seq, event) in (frame.first_seq..).zip(frame.items) {
                if seq <= self.dispatched {
                    continue;
                }
                let index = (seq - self.applied - 1) as usize;
                if seq > end || index >= MAX_QUEUED_ITEMS {
                    break;
                }
                if index == self.steps.len() {
                    let kind = match &event {
                        event if is_motion(event) => Kind::Motion,
                        event if counts_as_key(event) => Kind::Key,
                        _ => Kind::Other,
                    };
                    let event = filter(event);
                    self.steps.push_back(Step { kind, event });
                    self.stats.items += 1;
                }
                let step = &self.steps[index];
                let skip = self.drain && step.kind == Kind::Motion;
                events.push(if skip { None } else { step.event.clone() });
                self.dispatched = seq;
            }
            self.stats.repeated += u64::from(events.is_empty());
        }
        if events.is_empty() {
            // Nothing will be executed that could trigger the answer.
            self.ack_at = Some(now);
            held.as_ref()?;
        }
        Some(Batch {
            attempt: self.current_attempt(),
            first_seq,
            events,
            held,
        })
    }

    pub(crate) fn current_attempt(&self) -> Attempt {
        Attempt {
            log: self.log,
            number: self.attempt,
        }
    }

    /// The system took every item up to `seq`. Returns `false` for a report
    /// that does not belong to the current attempt.
    pub(crate) fn applied(&mut self, attempt: Attempt, seq: u64, now: Instant) -> bool {
        if attempt != self.current_attempt() || seq > self.dispatched {
            return false;
        }
        while self.applied < seq {
            let step = self.steps.pop_front().expect("dispatched items are kept");
            self.applied += 1;
            self.stats.keys += u64::from(step.kind == Kind::Key);
            let at = if step.kind == Kind::Motion {
                now + MOTION_ACK_DELAY
            } else {
                now
            };
            self.ack_at = Some(self.ack_at.map_or(at, |ack| ack.min(at)));
        }
        true
    }

    /// The system refused the item after the last applied one. It and
    /// everything dispatched behind it is dispatched again when the peer
    /// repeats it.
    pub(crate) fn failed(&mut self, attempt: Attempt) -> bool {
        if attempt != self.current_attempt() {
            return false;
        }
        self.attempt += 1;
        self.dispatched = self.applied;
        self.stats.failed += 1;
        true
    }

    /// The cursor left this computer: motion is confirmed but not executed.
    pub(crate) fn drain(&mut self) {
        self.drain = true;
    }

    pub(crate) fn is_draining(&self) -> bool {
        self.drain
    }

    /// `InputLeave` arrived, possibly before the input it covers.
    ///
    /// A lower `last_seq` than before means that the host gave up and names
    /// the last number it saw confirmed. The user was told that the rest did
    /// not arrive, so it must not be executed any more: `Some` is the attempt
    /// to void with [`AttemptGate::fail`].
    #[must_use]
    pub(crate) fn leave(&mut self, last_seq: u64, mode: u32, now: Instant) -> Option<Attempt> {
        self.touch(now);
        if self.leave.is_some_and(|leave| leave.last_seq <= last_seq) {
            return None;
        }
        self.leave = Some(Leave { mode, last_seq });
        // What the host saw confirmed was applied here before. For any other
        // number keep the attempt: the reports about it are still needed.
        if self.dispatched == self.applied || last_seq > self.applied {
            return None;
        }
        let void = self.current_attempt();
        self.attempt += 1;
        self.dispatched = self.applied;
        Some(void)
    }

    pub(crate) fn leave_requested(&self) -> bool {
        self.leave.is_some()
    }

    /// The leave request once everything up to its `last_seq` was executed:
    /// release the peer's keys, send `InputAck` and `HandoverLeaveAck`, and
    /// end this log.
    pub(crate) fn leave_ready(&self) -> Option<Leave> {
        self.leave.filter(|leave| self.applied >= leave.last_seq)
    }

    /// `applied_seq` if an `InputAck` has to be sent now. Call after every
    /// [`accept`](Self::accept) and [`applied`](Self::applied), and at
    /// [`next_wakeup`](Self::next_wakeup).
    #[must_use]
    pub(crate) fn poll_ack(&mut self, now: Instant) -> Option<u64> {
        if self.ack_at.is_none_or(|at| now < at) {
            return None;
        }
        self.ack_at = None;
        Some(self.applied)
    }

    /// Anything arrived from the peer, on the connection this log belongs to.
    /// Frames are only sent while there is something to say, so the peer's
    /// pings must be reported here, or an idle handover would expire.
    pub(crate) fn touch(&mut self, now: Instant) {
        if now > self.last_seen {
            self.last_seen = now;
            self.given_up = false;
        }
    }

    /// The log moved to a new connection of the same peer; answered at once.
    pub(crate) fn resumed(&mut self, now: Instant) {
        self.touch(now);
        self.ack_at = Some(now);
        self.stats.resumed += 1;
    }

    /// Whether anything arrived from the peer within the last `time`.
    pub(crate) fn heard_within(&self, time: Duration, now: Instant) -> bool {
        now.saturating_duration_since(self.last_seen) <= time
    }

    /// The peer was silent for [`HOST_GIVES_UP_AFTER`]: release the mouse
    /// buttons it holds, which have no lease. `true` once per silence. The log
    /// stays, to answer a peer that asks what became of its input.
    pub(crate) fn host_gave_up(&mut self, now: Instant) -> bool {
        let report = !self.given_up && now >= self.last_seen + HOST_GIVES_UP_AFTER;
        self.given_up |= report;
        report
    }

    /// The peer was silent for [`FORGET_AFTER`]: end this log.
    pub(crate) fn expired(&self, now: Instant) -> bool {
        now >= self.last_seen + FORGET_AFTER
    }

    /// When to call [`poll_ack`](Self::poll_ack),
    /// [`host_gave_up`](Self::host_gave_up) and [`expired`](Self::expired).
    pub(crate) fn next_wakeup(&self) -> Instant {
        let silence = if self.given_up {
            FORGET_AFTER
        } else {
            HOST_GIVES_UP_AFTER
        };
        let at = self.last_seen + silence;
        self.ack_at.map_or(at, |ack| ack.min(at))
    }

    /// The counters for the log line at the end of the handover.
    pub(crate) fn finish(self) -> ReceiveStats {
        ReceiveStats {
            applied: self.applied,
            ..self.stats
        }
    }
}

impl Debug for ReceiveLog {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_struct("ReceiveLog")
            .field("serial", &self.serial)
            .field("applied", &self.applied)
            .field("dispatched", &self.dispatched)
            .field("drain", &self.drain)
            .field("leave", &self.leave)
            .finish_non_exhaustive()
    }
}

#[cfg(all(test, target_os = "macos"))]
#[test]
fn key_progress_excludes_modifiers_retries_and_repeats() {
    let now = Instant::now();
    let mut queue = SendQueue::new(957, now);
    let key = |key, state| {
        Event::Keyboard(KeyboardEvent::Key {
            time: 0,
            key,
            state,
        })
    };
    assert_eq!(queue.push(key(42, 1), now), Push::Queued);
    assert_eq!(queue.push(key(30, 1), now), Push::Queued);
    assert_eq!(queue.push(key(30, 1), now), Push::Ignored);
    assert_eq!(queue.push(key(30, 0), now), Push::Queued);
    assert_eq!(queue.key_progress(), (1, 0, 0));
    queue.on_entered(now, Some);
    assert!(!queue.poll_frames(now).is_empty());
    assert_eq!(queue.key_progress(), (1, 1, 0));
    let later = now + Duration::from_millis(150);
    assert!(!queue.poll_frames(later).is_empty());
    assert_eq!(queue.key_progress(), (1, 1, 0));
    assert!(queue.on_ack(2, later));
    assert_eq!(queue.key_progress(), (1, 1, 1));
}

#[cfg(test)]
mod tests;
