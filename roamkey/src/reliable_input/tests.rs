use super::*;
use roamkey_proto::{
    EventType, LEAVE_HANDOVER, MAX_EVENT_SIZE, ProtoEvent, decode_fixed_event, decode_input_frame,
    encode_input_frame,
};
use std::{cmp::Reverse, collections::BinaryHeap};

const A: u32 = 30;
const B: u32 = 48;
const C: u32 = 46;
const SHIFT: u32 = 42;

fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

fn key(key: u32, state: u8) -> Event {
    timed_key(1, key, state)
}

fn timed_key(time: u32, key: u32, state: u8) -> Event {
    Event::Keyboard(KeyboardEvent::Key { time, key, state })
}

fn modifiers(depressed: u32) -> Event {
    Event::Keyboard(KeyboardEvent::Modifiers {
        depressed,
        latched: 0,
        locked: 0,
        group: 0,
    })
}

fn motion(dx: f64, dy: f64) -> Event {
    Event::Pointer(PointerEvent::Motion { time: 1, dx, dy })
}

fn button(state: u32) -> Event {
    Event::Pointer(PointerEvent::Button {
        time: 1,
        button: input_event::BTN_LEFT,
        state,
    })
}

/// SplitMix64: the same seed always gives the same test.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }

    fn chance(&mut self, p: f64) -> bool {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64 <= p && p > 0.0
    }

    fn micros(&mut self, max: u64) -> Duration {
        Duration::from_micros(self.below(max + 1))
    }
}

/// Arrival, order of sending, destination, bytes.
type Packet = (Instant, u64, To, Vec<u8>);

/// Properties of the network in both directions.
struct Link {
    up: bool,
    loss: f64,
    duplicate: f64,
    delay: Duration,
    /// Random extra delay; packets overtake each other with it.
    jitter_us: u64,
    /// Until then packets are lost or arrive only afterwards.
    stalled_until: Option<Instant>,
    /// Lose the next packets to the receiver.
    drop_frames: usize,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum To {
    Receiver,
    Sender,
}

struct Report {
    attempt: Attempt,
    applied: Option<u64>,
    failed: bool,
}

/// Stands for the task that hands input to the system: works through its
/// queue later than it was filled, and sometimes the system refuses.
struct Executor {
    queue: VecDeque<(Instant, Batch)>,
    gate: AttemptGate,
    fail: f64,
    broken: bool,
    slow_us: u64,
    executed: Vec<(Instant, Event)>,
    renewed: Vec<(Instant, Vec<u32>)>,
}

/// Both state machines, connected by a simulated network in virtual time.
struct Sim {
    now: Instant,
    rng: Rng,
    link: Link,
    wire: BinaryHeap<Reverse<Packet>>,
    packets: u64,
    frames_sent: u64,
    bytes_sent: u64,
    next_ping: Instant,
    send: SendQueue,
    receive: ReceiveLog,
    executor: Executor,
    reports: VecDeque<(Instant, Report)>,
    /// The connection changed; the receiver notices with the next frame.
    rebind: bool,
    /// The receiver finished the handover and only confirms this number.
    ended: Option<u64>,
    gave_up: bool,
    expired: bool,
    /// The receiver released the mouse buttons.
    host_gone: bool,
    /// What the queue accepted, and the releases `seal` has to add.
    typed: Vec<Event>,
}

impl Sim {
    /// The enter request is not confirmed yet.
    fn waiting(seed: u64, serial: u32, now: Instant) -> Self {
        Self {
            now,
            rng: Rng(seed),
            link: Link {
                up: true,
                loss: 0.0,
                duplicate: 0.0,
                delay: Duration::from_micros(2500),
                jitter_us: 0,
                stalled_until: None,
                drop_frames: 0,
            },
            wire: BinaryHeap::new(),
            packets: 0,
            frames_sent: 0,
            bytes_sent: 0,
            next_ping: now,
            send: SendQueue::new(serial, now),
            receive: ReceiveLog::new(serial, now),
            executor: Executor {
                queue: VecDeque::new(),
                gate: AttemptGate::default(),
                fail: 0.0,
                broken: false,
                slow_us: 0,
                executed: Vec::new(),
                renewed: Vec::new(),
            },
            reports: VecDeque::new(),
            rebind: false,
            ended: None,
            gave_up: false,
            expired: false,
            host_gone: false,
            typed: Vec::new(),
        }
    }

    fn new(seed: u64) -> Self {
        let mut sim = Self::waiting(seed, 7, Instant::now());
        sim.enter();
        sim
    }

    fn rough(mut self, loss: f64) -> Self {
        self.link.loss = loss;
        self.link.duplicate = 0.05;
        self.link.jitter_us = 6000;
        self.executor.fail = 0.002;
        self.executor.slow_us = 1500;
        self
    }

    fn enter(&mut self) {
        self.send.on_entered(self.now, Some);
        self.pump();
    }

    fn push(&mut self, event: Event) {
        assert!(self.send.push(event.clone(), self.now) == Push::Queued);
        self.typed.push(event);
        self.pump();
    }

    fn tap(&mut self, k: u32) {
        self.push(key(k, 1));
        self.push(key(k, 0));
    }

    fn seal(&mut self) -> u64 {
        for held in self.send.held.iter().rev() {
            self.typed.push(timed_key(0, *held, 0));
        }
        for held in self.send.buttons.iter().rev() {
            self.typed.push(Event::Pointer(PointerEvent::Button {
                time: 0,
                button: *held,
                state: 0,
            }));
        }
        if self.send.is_entered() {
            self.typed.push(modifiers(0));
        }
        let last = self.send.seal(self.now);
        self.pump();
        last
    }

    fn disconnect(&mut self) {
        self.link.up = false;
        self.wire.clear();
        self.send.on_disconnected(None, self.now);
    }

    fn reconnect(&mut self) {
        self.link.up = true;
        self.rebind = true;
        self.send.on_reconnected(self.now);
        self.pump();
    }

    fn transmit(&mut self, to: To, event: ProtoEvent) {
        let bytes = if let ProtoEvent::InputFrame(_) = event {
            self.frames_sent += 1;
            encode_input_frame(&event).expect("encode")
        } else {
            let (bytes, len): ([u8; MAX_EVENT_SIZE], usize) = event.into();
            bytes[..len].to_vec()
        };
        assert!(bytes.len() <= MAX_INPUT_FRAME_SIZE);
        self.bytes_sent += bytes.len() as u64;
        if !self.link.up {
            return;
        }
        if to == To::Receiver && self.link.drop_frames > 0 {
            self.link.drop_frames -= 1;
            return;
        }
        let copies = 1 + usize::from(self.rng.chance(self.link.duplicate));
        for _ in 0..copies {
            if self.rng.chance(self.link.loss) {
                continue;
            }
            let mut from = self.now;
            if let Some(until) = self.link.stalled_until.filter(|until| *until > self.now) {
                if self.rng.chance(0.5) {
                    continue;
                }
                from = until;
            }
            let at = from + self.link.delay + self.rng.micros(self.link.jitter_us);
            self.packets += 1;
            self.wire
                .push(Reverse((at, self.packets, to, bytes.clone())));
        }
    }

    /// Send whatever is due on both sides.
    fn pump(&mut self) {
        let serial = self.send.serial();
        if self.send.gave_up(self.now) && !self.send.is_done() {
            self.gave_up = true;
        }
        if !self.gave_up {
            for frame in self.send.poll_frames(self.now) {
                self.transmit(To::Receiver, ProtoEvent::InputFrame(frame));
            }
            if let Some(last_seq) = self.send.poll_leave(self.now) {
                let mode = LEAVE_HANDOVER;
                self.transmit(
                    To::Receiver,
                    ProtoEvent::InputLeave {
                        serial,
                        mode,
                        last_seq,
                    },
                );
            }
        }
        if self.now >= self.next_ping {
            self.next_ping = self.now + ms(500);
            self.transmit(To::Receiver, ProtoEvent::Ping);
        }
        if let Some(leave) = self.receive.leave_ready() {
            if self.ended.is_none() {
                self.ended = Some(leave.last_seq);
                self.confirm_end();
            }
        }
        if self.ended.is_none() {
            self.expired |= self.receive.expired(self.now);
            self.host_gone |= self.receive.host_gave_up(self.now);
            if !self.expired {
                if let Some(applied_seq) = self.receive.poll_ack(self.now) {
                    self.transmit(
                        To::Sender,
                        ProtoEvent::InputAck {
                            serial,
                            applied_seq,
                        },
                    );
                }
            }
        }
    }

    fn confirm_end(&mut self) {
        let serial = self.receive.serial();
        let applied_seq = self.ended.expect("ended");
        self.transmit(
            To::Sender,
            ProtoEvent::InputAck {
                serial,
                applied_seq,
            },
        );
        self.transmit(To::Sender, ProtoEvent::HandoverLeaveAck { serial });
    }

    fn deliver(&mut self, bytes: &[u8]) {
        let event = if bytes[0] == EventType::InputFrame as u8 {
            decode_input_frame(bytes)
        } else {
            decode_fixed_event(bytes)
        };
        match event.expect("decode") {
            ProtoEvent::InputAck { applied_seq, .. } => {
                assert!(self.send.on_ack(applied_seq, self.now));
            }
            ProtoEvent::HandoverLeaveAck { .. } => self.send.on_leave_acked(self.now),
            ProtoEvent::Ping => self.receive.touch(self.now),
            _ if self.expired => {}
            _ if self.ended.is_some() => self.confirm_end(),
            ProtoEvent::InputLeave { last_seq, mode, .. } => {
                if let Some(void) = self.receive.leave(last_seq, mode, self.now) {
                    self.executor.gate.fail(void);
                }
            }
            ProtoEvent::InputFrame(frame) => {
                assert!(!self.host_gone, "its mouse buttons were released");
                if std::mem::take(&mut self.rebind) {
                    self.receive.resumed(self.now);
                }
                if let Some(batch) = self.receive.accept(frame, self.now, Some) {
                    let after = self.executor.queue.back().map_or(self.now, |(at, _)| *at);
                    let at = after.max(self.now) + self.rng.micros(self.executor.slow_us);
                    self.executor.queue.push_back((at, batch));
                }
            }
            other => panic!("unexpected {other}"),
        }
    }

    fn execute(&mut self, batch: Batch) {
        let executor = &mut self.executor;
        if !executor.gate.admits(batch.attempt) {
            return;
        }
        let mut report = Report {
            attempt: batch.attempt,
            applied: None,
            failed: false,
        };
        for (seq, event) in batch.numbered() {
            if let Some(event) = event {
                if executor.broken || self.rng.chance(executor.fail) {
                    executor.gate.fail(batch.attempt);
                    report.failed = true;
                    break;
                }
                executor.executed.push((self.now, event.clone()));
            }
            report.applied = Some(seq);
        }
        if let (Some(held), false) = (batch.held, report.failed) {
            executor.renewed.push((self.now, held));
        }
        let after = self.reports.back().map_or(self.now, |(at, _)| *at);
        let at = after.max(self.now) + self.rng.micros(executor.slow_us);
        self.reports.push_back((at, report));
    }

    fn advance(&mut self, until: Instant) {
        loop {
            let next = earliest([
                self.wire.peek().map(|Reverse((at, ..))| *at),
                self.executor.queue.front().map(|(at, _)| *at),
                self.reports.front().map(|(at, _)| *at),
                Some(self.next_ping),
                (!self.gave_up)
                    .then(|| self.send.next_wakeup())
                    .flatten()
                    .filter(|_| !self.send.is_done()),
                (self.ended.is_none() && !self.expired).then(|| self.receive.next_wakeup()),
            ])
            .expect("there is always a ping");
            if next > until {
                break;
            }
            self.now = self.now.max(next);
            while let Some(Reverse((at, ..))) = self.wire.peek() {
                if *at > self.now {
                    break;
                }
                let Reverse((_, _, _, bytes)) = self.wire.pop().expect("peeked");
                self.deliver(&bytes);
            }
            while self
                .executor
                .queue
                .front()
                .is_some_and(|(at, _)| *at <= self.now)
            {
                let (_, batch) = self.executor.queue.pop_front().expect("checked");
                self.execute(batch);
            }
            while self.reports.front().is_some_and(|(at, _)| *at <= self.now) {
                let (_, report) = self.reports.pop_front().expect("checked");
                if let Some(seq) = report.applied {
                    self.receive.applied(report.attempt, seq, self.now);
                }
                if report.failed {
                    assert!(self.receive.failed(report.attempt));
                }
            }
            self.pump();
        }
        self.now = self.now.max(until);
    }

    fn wait(&mut self, time: Duration) {
        self.advance(self.now + time);
    }

    fn executed(&self) -> Vec<Event> {
        self.executor
            .executed
            .iter()
            .map(|(_, event)| event.clone())
            .collect()
    }

    /// Run until the leave is confirmed and compare both ends.
    fn finish(mut self) -> (SendStats, ReceiveStats) {
        for _ in 0..1000 {
            if self.send.is_done() || self.gave_up {
                break;
            }
            self.wait(ms(10));
        }
        assert!(self.send.is_done() && !self.gave_up && !self.expired);
        assert_same(&self.typed, &self.executed());
        let (send, receive) = (self.send.finish(), self.receive.finish());
        assert_eq!(send.undelivered, 0);
        assert_eq!(send.applied, send.items);
        assert_eq!(
            (send.items, send.keys, send.applied, send.resumed),
            (
                receive.items,
                receive.keys,
                receive.applied,
                receive.resumed
            )
        );
        (send, receive)
    }
}

/// Everything but motion must be identical item by item. Motion may have been
/// merged with neighbouring motion, so the total between two other items must
/// be the same: this covers both the distance and the position in the order.
/// Deltas in these tests are whole numbers, so the sums are exact.
fn assert_same(typed: &[Event], executed: &[Event]) {
    fn segments(log: &[Event]) -> Vec<(f64, f64, Option<&Event>)> {
        let mut segments = vec![(0.0, 0.0, None)];
        for event in log {
            let last = segments.last_mut().expect("never empty");
            if let Event::Pointer(PointerEvent::Motion { dx, dy, .. }) = event {
                last.0 += dx;
                last.1 += dy;
            } else {
                last.2 = Some(event);
                segments.push((0.0, 0.0, None));
            }
        }
        segments
    }
    let (typed, executed) = (segments(typed), segments(executed));
    let differences = typed.iter().zip(&executed).filter(|(a, b)| a != b).count();
    assert_eq!((typed.len(), differences), (executed.len(), 0));
}

/// Types like a very fast user: overlapping keys, shortcuts, key repeat,
/// motion, clicks and scrolling in between, while the network now and then
/// stands still for up to a second.
fn soak(loss: f64, seed: u64) {
    const KEYSTROKES: u64 = 100_000;
    let mut sim = Sim::new(seed).rough(loss);
    let mut rng = Rng(seed ^ 0xABCD);
    let (mut pressed, mut down, mut clicked) = (0, Vec::<u32>::new(), false);
    while pressed < KEYSTROKES || !down.is_empty() {
        // Mostly faster than the resend timer, sometimes a pause it has to fill.
        let pause = if rng.chance(0.1) { 200_000 } else { 12_000 };
        let step = rng.micros(pause);
        sim.wait(step);
        if rng.chance(0.0005) {
            let stall = ms(100 + rng.below(901));
            sim.link.stalled_until = Some(sim.now + stall);
        }
        let more = pressed < KEYSTROKES;
        match rng.below(100) {
            0..=39 if more && down.len() < 4 => {
                let k = 2 + rng.below(50) as u32;
                if !down.contains(&k) && !is_modifier(k) {
                    sim.push(key(k, 1));
                    down.push(k);
                    pressed += 1;
                }
            }
            40..=74 if !down.is_empty() => {
                let k = down.swap_remove(rng.below(down.len() as u64) as usize);
                sim.push(key(k, 0));
            }
            75..=79 if more => {
                let k = 60 + rng.below(20) as u32;
                sim.push(key(SHIFT, 1));
                sim.push(modifiers(1));
                sim.push(key(k, 1));
                sim.push(key(k, 0));
                sim.push(key(SHIFT, 0));
                sim.push(modifiers(0));
                pressed += 1;
            }
            80..=82 => {
                // Key repeat of the system, and a release nobody pressed.
                if let Some(k) = down.last() {
                    assert_eq!(sim.send.push(key(*k, 1), sim.now), Push::Ignored);
                }
                assert_eq!(sim.send.push(key(200, 0), sim.now), Push::Ignored);
            }
            83..=93 => {
                for _ in 0..1 + rng.below(40) {
                    let (dx, dy) = (rng.below(21) as f64 - 10.0, rng.below(21) as f64 - 10.0);
                    sim.push(motion(dx, dy));
                    let step = rng.micros(1000);
                    sim.wait(step);
                }
            }
            94..=96 => {
                clicked = !clicked;
                sim.push(button(u32::from(clicked)));
            }
            97..=98 => sim.push(Event::Pointer(PointerEvent::Axis {
                time: 1,
                axis: 0,
                value: rng.below(90) as f64,
                momentum: false,
            })),
            _ => sim.push(Event::Pointer(PointerEvent::AxisDiscrete120 {
                axis: 0,
                value: 120,
            })),
        }
        assert!(!sim.gave_up && !sim.expired);
    }
    sim.seal();
    let (send, receive) = sim.finish();
    println!("loss {loss}: {send}\n  receiver: {receive}");
    assert_eq!(send.keys, KEYSTROKES);
    assert!(receive.failed > 0 && receive.gaps > 0 && receive.repeated > 0);
    assert!(send.stalls > 0 && send.resent > 0);
}

#[test]
fn no_difference_without_loss() {
    soak(0.0, 1);
}

#[test]
fn no_difference_at_1_percent_loss() {
    soak(0.01, 2);
}

#[test]
fn no_difference_at_10_percent_loss() {
    soak(0.1, 3);
}

#[test]
fn no_difference_at_30_percent_loss() {
    soak(0.3, 4);
}

#[test]
fn no_difference_at_50_percent_loss() {
    soak(0.5, 5);
}

#[test]
fn typing_through_a_stall_of_a_second_arrives_in_order() {
    let mut sim = Sim::new(11);
    sim.tap(A);
    sim.wait(ms(100));
    sim.link.stalled_until = Some(sim.now + ms(1000));
    for k in 2..12 {
        sim.tap(k);
        sim.wait(ms(95));
        assert_eq!(sim.executor.executed.len(), 2);
    }
    assert!(!sim.gave_up);
    sim.wait(ms(200));
    assert_eq!(sim.executor.executed.len(), 22);
    assert_eq!(sim.send.undelivered(), 0);
    sim.seal();
    let (send, _) = sim.finish();
    assert_eq!((send.keys, send.stalls), (11, 1));
    assert!(send.max_ack >= ms(900) && send.max_ack <= ms(1200));
}

#[test]
fn a_late_release_neither_repeats_the_key_nor_renews_its_lease() {
    let mut sim = Sim::new(12);
    sim.push(key(A, 1));
    sim.wait(ms(30));
    assert_eq!(sim.executor.executed.len(), 1);
    // The release and everything after it is held up for a second.
    sim.link.stalled_until = Some(sim.now + ms(1000));
    let stalled = sim.now;
    sim.push(key(A, 0));
    sim.wait(ms(1200));
    assert_same(&sim.typed, &sim.executed());
    assert!(
        sim.executor
            .renewed
            .iter()
            .all(|(at, held)| *at <= stalled || held.is_empty())
    );
}

#[test]
fn a_key_held_through_a_stall_is_renewed_afterwards() {
    let mut sim = Sim::new(13);
    sim.push(key(A, 1));
    sim.wait(ms(1000));
    let renewed = |sim: &Sim| sim.executor.renewed.len();
    // A frame at least every 100 ms while the key is down.
    assert!((10..=12).contains(&renewed(&sim)));
    sim.link.stalled_until = Some(sim.now + ms(800));
    // What is on its way still arrives.
    sim.wait(ms(5));
    let before = renewed(&sim);
    sim.wait(ms(785));
    assert_eq!(renewed(&sim), before);
    sim.wait(ms(200));
    assert!(renewed(&sim) > before);
    assert!(sim.executor.renewed.last().unwrap().1 == [A]);
    assert_eq!(sim.executor.executed.len(), 1);
}

#[test]
fn an_idle_handover_sends_nothing_and_does_not_end() {
    let mut sim = Sim::new(14);
    sim.tap(A);
    sim.wait(ms(1000));
    let frames = sim.frames_sent;
    sim.wait(Duration::from_secs(600));
    assert_eq!(sim.frames_sent, frames);
    assert_eq!(sim.send.next_wakeup(), None);
    assert!(!sim.gave_up && !sim.expired);
}

#[test]
fn leaving_delivers_what_is_on_its_way_and_releases_the_rest() {
    let mut sim = Sim::new(15);
    sim.link.stalled_until = Some(sim.now + ms(500));
    sim.push(key(SHIFT, 1));
    sim.push(modifiers(1));
    sim.push(key(A, 1));
    sim.push(button(1));
    assert_eq!(sim.seal(), 8);
    assert_eq!(sim.send.seal(sim.now), 8);
    assert_eq!(sim.send.push(key(B, 1), sim.now), Push::Sealed);
    let executed = |sim: &Sim| sim.executor.executed.len();
    assert_eq!(executed(&sim), 0);
    sim.wait(ms(700));
    let releases: Vec<_> = sim.executed()[4..].to_vec();
    assert!(
        releases[..2] == [timed_key(0, A, 0), timed_key(0, SHIFT, 0)]
            && releases[3] == modifiers(0)
    );
    let (send, _) = sim.finish();
    assert_eq!((send.items, send.keys, send.released), (8, 1, 3));
}

#[test]
fn a_leave_request_that_overtakes_the_input_waits_for_it() {
    let now = Instant::now();
    let mut log = ReceiveLog::new(1, now);
    assert_eq!(log.leave(3, LEAVE_HANDOVER, now), None);
    assert_eq!(log.leave_ready(), None);
    let batch = accept(&mut log, 1, vec![], vec![key(A, 1), key(A, 0)], now).unwrap();
    assert!(log.applied(batch.attempt, 2, now));
    assert_eq!(log.leave_ready(), None);
    // Numbers after the end can't exist; they would be ignored.
    let items = vec![modifiers(0), key(B, 1)];
    let batch = accept(&mut log, 3, vec![], items, now).unwrap();
    assert_eq!(batch.events.len(), 1);
    assert_eq!(log.leave_ready(), None);
    assert!(log.applied(batch.attempt, 3, now));
    let leave = Leave {
        mode: LEAVE_HANDOVER,
        last_seq: 3,
    };
    assert_eq!(log.leave_ready(), Some(leave));
}

#[test]
fn a_draining_receiver_confirms_motion_without_executing_it() {
    let now = Instant::now();
    let mut log = ReceiveLog::new(1, now);
    log.drain();
    let items = vec![motion(5.0, 0.0), key(A, 1), motion(1.0, 0.0), button(1)];
    let batch = accept(&mut log, 1, vec![], items, now).unwrap();
    let run: Vec<_> = batch.numbered().map(|(_, event)| event.is_some()).collect();
    assert_eq!(run, [false, true, false, true]);
    assert!(log.applied(batch.attempt, 4, now));
    assert_eq!(log.poll_ack(now), Some(4));
}

#[test]
fn a_host_that_gave_up_takes_back_what_was_not_executed() {
    let now = Instant::now();
    let mut log = ReceiveLog::new(1, now);
    let mut gate = AttemptGate::default();
    let items = vec![key(A, 1), key(A, 0)];
    let done = accept(&mut log, 1, vec![], items, now).unwrap();
    assert!(log.applied(done.attempt, 2, now));
    let items = vec![key(B, 1), key(B, 0)];
    let queued = accept(&mut log, 3, vec![], items, now).unwrap();
    // The regular end, then the host stops waiting for numbers 3 to 5.
    assert_eq!(log.leave(5, LEAVE_HANDOVER, now), None);
    assert_eq!(log.leave_ready(), None);
    let void = log.leave(1, LEAVE_HANDOVER, now).expect("input is queued");
    gate.fail(void);
    assert!(!gate.admits(queued.attempt));
    assert_eq!(log.leave_ready().map(|leave| leave.last_seq), Some(1));
    // Neither a repetition nor the request that was overtaken changes it.
    assert_eq!(log.leave(1, LEAVE_HANDOVER, now), None);
    assert_eq!(log.leave(5, LEAVE_HANDOVER, now), None);
    assert_eq!(log.leave_ready().map(|leave| leave.last_seq), Some(1));
    assert!(accept(&mut log, 3, vec![], vec![key(B, 1)], now).is_none());
    assert_eq!(log.applied, 2);
}

#[test]
fn a_silent_handover_is_kept_for_10_seconds() {
    let now = Instant::now();
    let mut log = ReceiveLog::new(1, now);
    log.touch(now + ms(3000));
    // The host gives up after 6 seconds.
    assert_eq!(log.next_wakeup(), now + ms(9000));
    assert!(!log.host_gave_up(now + ms(8999)));
    assert!(log.host_gave_up(now + ms(9000)));
    assert!(!log.host_gave_up(now + ms(9001)));
    assert_eq!(log.next_wakeup(), now + ms(13_000));
    assert!(!log.expired(now + ms(12_999)));
    assert!(log.expired(now + ms(13_000)));
}

fn downs(log: &[Event]) -> Vec<u32> {
    log.iter()
        .filter_map(|event| match event {
            Event::Keyboard(KeyboardEvent::Key { time, state: 1, .. }) => Some(*time),
            _ => None,
        })
        .collect()
}

/// Leave `from` for `to` as a retarget does.
fn cross(from: &mut Sim, to: &mut Sim, held: &[Event]) {
    for event in from.send.take_unsent().into_iter().chain(held.to_vec()) {
        if to.send.push(event.clone(), to.now) == Push::Queued {
            to.typed.push(event);
        }
    }
    if !from.send.is_entered() {
        from.typed.clear();
    }
    to.pump();
    from.seal();
}

#[test]
fn moving_on_before_the_peer_answered_takes_the_keys_along() {
    let now = Instant::now();
    let mut a = Sim::waiting(21, 1, now);
    let mut b = Sim::waiting(22, 2, now);
    let (shift, held) = (timed_key(1, SHIFT, 1), timed_key(3, B, 1));
    for event in [
        shift.clone(),
        modifiers(1),
        motion(3.0, 4.0),
        timed_key(2, A, 1),
        timed_key(2, A, 0),
        held.clone(),
    ] {
        a.push(event);
    }
    assert_eq!(a.frames_sent, 0);
    cross(&mut a, &mut b, &[shift, held]);
    assert_eq!(b.send.items.len(), 5);
    b.push(timed_key(3, B, 0));
    // The answer of A comes too late to change anything.
    a.enter();
    a.wait(ms(300));
    b.enter();
    b.wait(ms(300));
    assert!(a.executed().is_empty() && a.send.is_done());
    assert_eq!(downs(&b.executed()), [1, 2, 3]);
    b.seal();
    let (stats, _) = b.finish();
    assert_eq!((stats.keys, stats.undelivered), (2, 0));
    let stats = a.send.finish();
    assert_eq!((stats.items, stats.keys, stats.undelivered), (0, 0, 0));
}

#[test]
fn leaving_an_unconfirmed_peer_without_a_next_one_reports_the_keys() {
    let mut sim = Sim::waiting(23, 1, Instant::now());
    sim.push(key(SHIFT, 1));
    sim.tap(A);
    sim.tap(B);
    assert_eq!(sim.send.undelivered(), 2);
    assert_eq!(sim.seal(), 0);
    assert!(sim.send.take_unsent().is_empty());
    sim.wait(ms(200));
    assert!(sim.send.is_done() && sim.executed().is_empty());
    let stats = sim.send.finish();
    assert_eq!((stats.keys, stats.undelivered), (2, 2));
}

#[test]
fn entering_maps_the_queued_keys_once() {
    let mut sim = Sim::waiting(24, 1, Instant::now());
    for event in [key(125, 1), key(29, 1), key(C, 1), key(C, 0), key(29, 0)] {
        sim.push(event);
    }
    // Command is sent as Control, which is down already.
    sim.send.on_entered(sim.now, |event| match event {
        Event::Keyboard(KeyboardEvent::Key { time, key: 125, .. }) => Some(timed_key(time, 29, 1)),
        event if event == key(29, 0) => None,
        event => Some(event),
    });
    sim.pump();
    sim.wait(ms(50));
    assert!(sim.executed() == [key(29, 1), key(C, 1), key(C, 0)]);
    assert!(sim.send.held == [29]);
}

/// Types without pause while the cursor wanders between computers, sometimes
/// leaving one before it answered: every key arrives exactly once, and in the
/// computer that was entered when it was pressed or, if that one never
/// answered, in the next.
#[test]
fn every_key_lands_in_exactly_one_computer() {
    let mut rng = Rng(31);
    let mut now = Instant::now();
    let mut open = Vec::<Sim>::new();
    let mut finished = Vec::<Sim>::new();
    let mut current = Sim::waiting(100, 1, now).rough(0.3);
    let (mut enter_at, mut cross_at) = (now + ms(20), now + ms(500));
    let (mut id, mut crossings) = (0, 0);
    while crossings < 2000 {
        now += rng.micros(15_000);
        current.advance(now);
        for sim in &mut open {
            sim.advance(now);
            assert!(!sim.gave_up);
        }
        let (done, still): (Vec<_>, Vec<_>) =
            open.into_iter().partition(|sim: &Sim| sim.send.is_done());
        finished.extend(done);
        open = still;
        if !current.send.is_entered() && now >= enter_at {
            current.enter();
        }
        id += 1;
        let k = 2 + (id % 9);
        current.push(timed_key(id, k, 1));
        if now >= cross_at {
            // Crossing with the key down: released there, pressed here. With
            // time 0 it does not count as another keystroke below.
            crossings += 1;
            let mut next = Sim::waiting(100 + crossings, 1 + crossings as u32, now).rough(0.3);
            cross(&mut current, &mut next, &[timed_key(0, k, 1)]);
            open.push(std::mem::replace(&mut current, next));
            enter_at = now + ms(rng.below(100));
            cross_at = now + ms(rng.below(600));
        }
        current.push(timed_key(id, k, 0));
    }
    current.enter();
    current.seal();
    open.push(current);
    for mut sim in open {
        sim.wait(Duration::from_secs(4));
        assert!(sim.send.is_done());
        finished.push(sim);
    }
    finished.sort_by_key(|sim| sim.send.serial());
    let mut all = Vec::new();
    let mut skipped = 0;
    for sim in &finished {
        assert_same(&sim.typed, &sim.executed());
        all.extend(downs(&sim.executed()).into_iter().filter(|time| *time != 0));
        skipped += usize::from(sim.executed().is_empty());
        assert_eq!(sim.send.undelivered(), 0);
    }
    assert!(all == (1..=id).collect::<Vec<_>>());
    // Some were left before they answered.
    assert!(skipped > 50, "{skipped}");
}

#[test]
fn a_connection_back_after_3_seconds_continues_without_repeating() {
    for executed_but_unconfirmed in [false, true] {
        let mut sim = Sim::new(41);
        sim.tap(A);
        sim.wait(ms(100));
        sim.push(key(B, 1));
        if executed_but_unconfirmed {
            // The frame arrives; the acknowledgement is cut off.
            sim.wait(ms(3));
            assert_eq!(sim.executor.executed.len(), 3);
            assert_eq!(sim.send.acked, 2);
        }
        sim.disconnect();
        sim.push(key(B, 0));
        for k in 2..8 {
            sim.wait(ms(500));
            sim.tap(k);
        }
        assert!(!sim.gave_up && !sim.expired);
        sim.reconnect();
        sim.wait(ms(50));
        assert_same(&sim.typed, &sim.executed());
        sim.seal();
        let (send, receive) = sim.finish();
        assert_eq!((send.keys, send.resumed, receive.resumed), (8, 1, 1));
    }
}

#[test]
fn reconnecting_while_idle_is_confirmed_although_there_is_no_input() {
    let mut sim = Sim::new(42);
    sim.tap(A);
    sim.wait(ms(100));
    sim.disconnect();
    sim.wait(ms(2000));
    // The first frames on the new connection are lost.
    sim.link.drop_frames = 5;
    sim.reconnect();
    assert!(sim.send.resuming);
    sim.wait(ms(500));
    assert!(!sim.send.resuming && !sim.rebind);
    sim.wait(Duration::from_secs(60));
    assert!(!sim.gave_up && !sim.expired);
    assert_eq!(sim.send.next_wakeup(), None);
}

#[test]
fn a_connection_gone_for_5_seconds_gives_up_with_the_exact_count() {
    let mut sim = Sim::new(43);
    sim.tap(A);
    // Long idle before; it must not count.
    sim.wait(Duration::from_secs(3600));
    let cut = sim.now;
    sim.disconnect();
    sim.wait(ms(4000));
    sim.push(key(SHIFT, 1));
    sim.push(modifiers(1));
    sim.tap(A);
    sim.tap(A);
    sim.push(motion(1.0, 1.0));
    sim.push(key(B, 1));
    assert!(!sim.send.gave_up(cut + ms(4999)));
    assert!(sim.send.gave_up(cut + ms(5000)));
    assert_eq!(sim.send.next_wakeup(), Some(cut + ms(5000)));
    sim.wait(ms(1000));
    // The host decides; the other side could still continue.
    assert!(sim.gave_up && !sim.expired);
    sim.wait(ms(5000));
    assert!(sim.expired);
    let stats = sim.send.finish();
    assert_eq!((stats.keys, stats.undelivered, stats.applied), (4, 3, 2));
}

#[test]
fn giving_up_needs_5_seconds_without_progress() {
    // Confirmations keep coming: never, although the queue is never empty.
    let mut now = Instant::now();
    let mut queue = SendQueue::new(1, now);
    queue.on_entered(now, Some);
    let _ = queue.push(motion(1.0, 0.0), now);
    for seq in 1..200 {
        let _ = queue.push(button((seq % 2) as u32), now);
        let _ = queue.poll_frames(now);
        now += ms(1000);
        assert!(!queue.gave_up(now));
        assert!(queue.on_ack(seq, now));
        assert!(!queue.items.is_empty());
    }

    // The connection is fine, but nothing is ever executed.
    let mut sim = Sim::new(44);
    sim.executor.broken = true;
    sim.wait(ms(8000));
    sim.tap(A);
    sim.wait(ms(4990));
    assert!(!sim.gave_up);
    sim.tap(B);
    sim.wait(ms(20));
    assert!(sim.gave_up && !sim.expired);
    assert!(sim.executed().is_empty());
    assert_eq!(sim.send.finish().undelivered, 2);

    // Nobody confirms the enter request.
    let mut sim = Sim::waiting(45, 1, Instant::now());
    sim.wait(ms(9000));
    assert!(!sim.gave_up);
    sim.tap(A);
    sim.wait(ms(5000));
    assert!(sim.gave_up);
}

/// Types `A` at `start`, and nothing is ever confirmed.
fn unanswered(start: Instant) -> SendQueue {
    let mut queue = SendQueue::new(1, start);
    queue.on_entered(start, Some);
    let _ = queue.push(key(A, 1), start);
    assert_eq!(queue.poll_frames(start).len(), 1);
    queue
}

#[test]
fn noticing_a_disconnect_late_does_not_extend_the_wait() {
    let start = Instant::now();
    // While typing: from the last progress on.
    let mut queue = unanswered(start);
    queue.on_disconnected(Some(start), start + ms(3000));
    let _ = queue.push(key(B, 1), start + ms(4000));
    assert_eq!(queue.patience(start + ms(4000)), ms(1000));
    assert!(!queue.gave_up(start + ms(4999)));
    assert_eq!(queue.next_wakeup(), Some(start + ms(5000)));
    assert!(queue.gave_up(start + ms(5000)));

    // While idle: from the last sign of life on, whether or not a key was
    // typed before the loss was noticed.
    for typed in [false, true] {
        let mut queue = SendQueue::new(1, start);
        queue.on_entered(start, Some);
        assert_eq!(queue.next_wakeup(), None);
        let heard = start + ms(60_000);
        if typed {
            let _ = queue.push(key(A, 1), heard + ms(1500));
        }
        queue.on_disconnected(Some(heard), heard + ms(3000));
        assert!(!queue.gave_up(heard + ms(4999)));
        assert!(queue.gave_up(heard + ms(5000)));
    }

    // The peer is alive but executes nothing: hearing it does not count.
    let mut queue = unanswered(start);
    queue.on_disconnected(Some(start + ms(4000)), start + ms(4500));
    assert!(queue.gave_up(start + ms(5000)));
}

#[test]
fn a_peer_that_is_just_coming_back_gets_one_more_second() {
    let start = Instant::now();
    let after = |millis| start + ms(millis);

    // Answers a dial, connects at the last moment, and confirms.
    let mut queue = unanswered(start);
    queue.on_disconnected(Some(start), after(3000));
    queue.set_coming_back(true);
    assert!(!queue.gave_up(after(5000)));
    queue.on_reconnected(after(5600));
    assert_eq!(queue.poll_frames(after(5600)).len(), 1);
    assert_eq!(queue.next_wakeup(), Some(after(5630)));
    assert!(!queue.gave_up(after(5999)));
    assert!(queue.on_ack(1, after(5990)));
    assert!(!queue.gave_up(after(60_000)));
    // Used up only for that interruption, and not left over from it.
    let _ = queue.push(key(A, 0), after(60_000));
    assert!(queue.gave_up(after(65_000)));

    // An answer that repeats the old number does not end the extra time: the
    // peer sends it as soon as it is back, before executing the rest.
    let mut queue = unanswered(start);
    queue.on_disconnected(Some(start), after(3000));
    queue.on_reconnected(after(4900));
    assert!(queue.on_ack(0, after(4950)));
    assert!(!queue.gave_up(after(5999)));
    assert!(queue.gave_up(after(6000)));

    // The attempt failed.
    let mut queue = unanswered(start);
    queue.on_disconnected(Some(start), after(3000));
    queue.set_coming_back(true);
    queue.set_coming_back(false);
    assert!(queue.gave_up(after(5000)));

    // Without a disconnect there is no extra time.
    let mut queue = unanswered(start);
    queue.set_coming_back(true);
    assert!(queue.gave_up(after(5000)));
}

#[test]
fn a_connection_that_keeps_breaking_does_not_extend_the_wait() {
    let start = Instant::now();
    let mut queue = unanswered(start);
    for round in 0..5 {
        let at = start + ms(500 + 1000 * round);
        queue.on_disconnected(Some(at), at);
        queue.on_reconnected(at + ms(300));
        assert_eq!(queue.poll_frames(at + ms(300)).len(), 1);
        // Alive, but without progress.
        assert!(queue.on_ack(0, at + ms(310)));
        assert!(!queue.gave_up(at + ms(310)));
    }
    // The extra time is not granted again by breaking once more.
    queue.on_disconnected(Some(start + ms(5400)), start + ms(5400));
    assert!(queue.gave_up(start + ms(5400)));
    queue.on_reconnected(start + ms(5500));
    assert!(!queue.gave_up(start + ms(5999)));
    assert!(queue.gave_up(start + ms(6000)));

    // With progress in between the time starts over.
    let mut queue = SendQueue::new(1, start);
    queue.on_entered(start, Some);
    for round in 0..10 {
        let at = start + ms(4000) * round;
        queue.on_disconnected(Some(at), at);
        assert!(!queue.gave_up(at + ms(3900)));
        queue.on_reconnected(at + ms(3900));
        assert!(queue.poll_frames(at + ms(3900))[0].items.is_empty());
        assert!(queue.on_ack(0, at + ms(3910)));
    }
}

#[test]
fn acknowledgements_out_of_range_or_order_change_nothing() {
    let now = Instant::now();
    let mut queue = SendQueue::new(1, now);
    queue.on_entered(now, Some);
    for event in [key(A, 1), key(A, 0), key(B, 1)] {
        assert_eq!(queue.push(event, now), Push::Queued);
    }
    // Not sent yet, so nobody can have executed it.
    assert!(!queue.on_ack(1, now));
    assert_eq!(queue.poll_frames(now).len(), 1);
    assert!(!queue.on_ack(4, now));
    assert!(!queue.on_ack(u64::MAX, now));
    assert_eq!((queue.acked, queue.items.len()), (0, 3));
    assert!(queue.on_ack(2, now));
    assert!(queue.on_ack(1, now));
    assert!(queue.on_ack(2, now));
    assert_eq!((queue.acked, queue.items.len()), (2, 1));
    let stats = queue.finish();
    assert_eq!(
        (stats.items, stats.keys, stats.applied, stats.undelivered),
        (3, 2, 2, 1)
    );
}

fn frame(first_seq: u64, held_keys: Vec<u32>, items: Vec<Event>) -> InputFrame {
    InputFrame {
        serial: 1,
        first_seq,
        held_keys,
        items,
    }
}

fn accept(
    log: &mut ReceiveLog,
    first_seq: u64,
    held: Vec<u32>,
    items: Vec<Event>,
    now: Instant,
) -> Option<Batch> {
    log.accept(frame(first_seq, held, items), now, Some)
}

#[test]
fn repeated_overlapping_and_early_frames() {
    let now = Instant::now();
    let mut log = ReceiveLog::new(1, now);
    assert_eq!(log.poll_ack(now), None);
    let batch = accept(&mut log, 1, vec![A], vec![key(A, 1)], now).unwrap();
    assert_eq!((batch.first_seq, batch.events.len()), (1, 1));
    // Dispatched but not executed: not confirmed, and not dispatched again.
    let again = accept(&mut log, 1, vec![A], vec![key(A, 1)], now).unwrap();
    assert!(again.events.is_empty());
    assert_eq!(log.poll_ack(now), Some(0));
    assert_eq!(log.poll_ack(now), None);
    assert!(log.applied(batch.attempt, 1, now));
    assert_eq!(log.poll_ack(now), Some(1));

    // Number 2 is missing: confirm what is there and wait.
    let gap = accept(&mut log, 3, vec![], vec![key(B, 1)], now).unwrap();
    assert!(gap.events.is_empty());
    assert_eq!(log.poll_ack(now), Some(1));

    let items = vec![key(A, 1), key(A, 0), key(B, 1)];
    let batch = accept(&mut log, 1, vec![B], items, now).unwrap();
    assert_eq!(batch.first_seq, 2);
    assert!(batch.events == [Some(key(A, 0)), Some(key(B, 1))]);
    assert!(!log.applied(batch.attempt, 4, now));
    assert!(log.applied(batch.attempt, 3, now));
    // Another handover's frame is none of its business.
    let mut other = frame(4, vec![], vec![key(B, 0)]);
    other.serial = 2;
    assert!(log.accept(other, now, Some).is_none());
    let stats = log.finish();
    assert_eq!((stats.items, stats.keys, stats.applied), (3, 2, 3));
    assert_eq!((stats.repeated, stats.gaps), (1, 1));
}

#[test]
fn late_frames_do_not_renew_released_keys() {
    let now = Instant::now();
    let mut log = ReceiveLog::new(1, now);
    let press = || accept_args(1, vec![A], vec![key(A, 1)]);
    let heartbeat = || accept_args(2, vec![A], vec![]);
    let release = || accept_args(2, vec![], vec![key(A, 0)]);
    let mut take = |(first, held, items)| accept(&mut log, first, held, items, now);

    assert!(take(press()).unwrap().held == Some(vec![A]));
    // In time: repeats of the newest state do renew.
    assert!(take(heartbeat()).unwrap().held == Some(vec![A]));
    assert!(take(press()).unwrap().held == Some(vec![A]));
    assert!(take(release()).unwrap().held == Some(vec![]));
    // Sent before the release, arriving after it.
    assert!(take(heartbeat()).is_none());
    assert!(take(press()).is_none());

    // A late frame that still brings something new is executed, but its held
    // keys are older than those of the frame that overtook it.
    assert!(take((5, vec![C], vec![key(C, 1)])).unwrap().held == Some(vec![C]));
    let batch = take((3, vec![B], vec![key(B, 1)])).unwrap();
    assert!(batch.events == [Some(key(B, 1))] && batch.held.is_none());
    // Nothing late about it, although number 4 is still missing.
    assert!(take((6, vec![C], vec![])).unwrap().held == Some(vec![C]));
    // Late frames are answered like any other.
    assert_eq!(log.poll_ack(now), Some(0));
}

fn accept_args(first: u64, held: Vec<u32>, items: Vec<Event>) -> (u64, Vec<u32>, Vec<Event>) {
    (first, held, items)
}

#[test]
fn a_failure_voids_what_was_dispatched_behind_it() {
    let now = Instant::now();
    let mut log = ReceiveLog::new(1, now);
    let mut gate = AttemptGate::default();
    let mut filtered = 0;
    let mut take = |log: &mut ReceiveLog, first, items| {
        log.accept(frame(first, vec![], items), now, |event| {
            filtered += 1;
            (event != key(B, 1)).then_some(event)
        })
        .unwrap()
    };
    let one = take(&mut log, 1, vec![key(A, 1), key(A, 0), key(B, 1)]);
    let two = take(&mut log, 4, vec![key(C, 1)]);
    // The system takes number 1 and refuses number 2.
    assert!(gate.admits(one.attempt));
    gate.fail(one.attempt);
    assert!(!gate.admits(two.attempt));
    assert!(log.applied(one.attempt, 1, now));
    assert!(log.failed(one.attempt));
    // Reports of the old attempt that are still on their way are void too.
    assert!(!log.failed(two.attempt));
    assert!(!log.applied(two.attempt, 4, now));
    assert_eq!(log.poll_ack(now), Some(1));

    let items = vec![key(A, 0), key(B, 1), key(C, 1), key(C, 0)];
    let again = take(&mut log, 2, items);
    assert!(gate.admits(again.attempt));
    assert!(!log.applied(two.attempt, 4, now));
    assert!(again.first_seq == 2);
    assert!(again.events == [Some(key(A, 0)), None, Some(key(C, 1)), Some(key(C, 0))]);
    // Each item passed the filter once, although some were dispatched twice.
    assert_eq!(filtered, 5);
    assert!(log.applied(again.attempt, 5, now));
    // Other handovers are not affected.
    let other = ReceiveLog::new(1, now);
    assert!(gate.admits(other.current_attempt()));
}

#[test]
fn only_plain_motion_delays_the_acknowledgement() {
    let now = Instant::now();
    let mut log = ReceiveLog::new(1, now);
    let batch = accept(&mut log, 1, vec![], vec![motion(1.0, 0.0)], now).unwrap();
    assert!(log.applied(batch.attempt, 1, now));
    assert_eq!(log.poll_ack(now), None);
    let later = now + ms(6);
    let batch = accept(&mut log, 2, vec![], vec![motion(1.0, 0.0)], later).unwrap();
    assert!(log.applied(batch.attempt, 2, later));
    assert_eq!(log.next_wakeup(), now + ms(10));
    assert_eq!(log.poll_ack(now + ms(10)), Some(2));
    for event in [key(A, 1), button(1)] {
        let next = log.applied + 1;
        let batch = accept(&mut log, next, vec![], vec![event], later).unwrap();
        assert!(log.applied(batch.attempt, next, later));
        assert_eq!(log.poll_ack(later), Some(next));
    }
}

#[test]
fn a_full_queue_refuses_input_and_counts_it() {
    let now = Instant::now();
    let mut queue = SendQueue::new(1, now);
    queue.on_entered(now, Some);
    for _ in 0..MAX_QUEUED_ITEMS / 2 {
        assert_eq!(queue.push(key(A, 1), now), Push::Queued);
        assert_eq!(queue.push(key(A, 0), now), Push::Queued);
    }
    assert!(!queue.gave_up(now));
    assert_eq!(queue.push(key(B, 1), now), Push::Full);
    // Its key repeat is not another key press.
    assert_eq!(queue.push(key(B, 1), now), Push::Ignored);
    assert_eq!(queue.push(motion(1.0, 0.0), now), Push::Full);
    assert!(queue.gave_up(now));
    // Room again, but a gap in the input would go unnoticed.
    let _ = queue.poll_frames(now);
    assert!(queue.on_ack(10, now));
    assert_eq!(queue.push(key(C, 1), now), Push::Full);
    let presses = MAX_QUEUED_ITEMS as u64 / 2;
    let stats = queue.finish();
    assert_eq!(stats.undelivered, presses - 5 + 2);
    assert_eq!(stats.keys, presses + 2);
}

#[test]
fn a_long_queue_is_split_into_at_most_four_frames() {
    let now = Instant::now();
    let mut queue = SendQueue::new(1, now);
    queue.on_entered(now, Some);
    for k in 1000..1040 {
        assert_eq!(queue.push(key(k, 1), now), Push::Queued);
    }
    for _ in 0..500 {
        assert_eq!(queue.push(button(1), now), Push::Queued);
    }
    let frames = queue.poll_frames(now);
    assert_eq!(frames.len(), 4);
    let mut next = 1;
    for frame in frames {
        assert_eq!(frame.first_seq, next);
        assert_eq!(frame.held_keys.len(), MAX_HELD_KEYS);
        next += frame.items.len() as u64;
        let len = encode_input_frame(&ProtoEvent::InputFrame(frame))
            .expect("fits")
            .len();
        assert!(len > MAX_INPUT_FRAME_SIZE - MAX_EVENT_SIZE && len <= MAX_INPUT_FRAME_SIZE);
    }
    assert_eq!(queue.sent, next - 1);
    // More input does not repeat the same four frames at once ...
    assert_eq!(queue.push(button(0), now), Push::Queued);
    assert!(queue.poll_frames(now).is_empty());
    // ... but room does bring the next ones.
    assert!(queue.on_ack(100, now));
    let frames = queue.poll_frames(now);
    assert_eq!(frames[0].first_seq, 101);
    assert!(queue.sent > next);
}

#[test]
fn motion_is_merged_during_a_stall_and_keeps_its_place() {
    let mut sim = Sim::new(51);
    sim.link.stalled_until = Some(sim.now + ms(1000));
    let (frames, bytes) = (sim.frames_sent, sim.bytes_sent);
    for n in 0..1000 {
        sim.push(motion(1.0, -2.0));
        if n == 400 || n == 700 {
            sim.push(button(u32::from(n == 400)));
        }
        sim.wait(ms(1));
    }
    let items = sim.send.next_seq() - 1;
    // The window, one motion per repetition, and the clicks.
    assert!(items < 32 + 30 + 4, "{items}");
    assert!(sim.frames_sent - frames < 32 + 30 + 4);
    assert!(sim.bytes_sent - bytes < 60_000);
    sim.wait(ms(200));
    sim.seal();
    sim.finish();
}

#[test]
fn waiting_input_wakes_up_until_it_is_confirmed() {
    let now = Instant::now();
    let mut queue = SendQueue::new(1, now);
    assert_eq!(queue.next_wakeup(), None);
    queue.on_entered(now, Some);
    let _ = queue.push(key(A, 1), now);
    assert_eq!(queue.next_wakeup(), Some(now));
    let _ = queue.poll_frames(now);
    let _ = queue.on_ack(1, now + ms(5));
    // Held: the next sign of life. Round trip 5 ms, so 20 ms for repetitions.
    assert_eq!(queue.next_wakeup(), Some(now + ms(100)));
    let mut at = now + ms(50);
    let _ = queue.push(key(A, 0), at);
    let _ = queue.poll_frames(at);
    let mut intervals = Vec::new();
    for _ in 0..14 {
        let wake = queue.next_wakeup().unwrap();
        intervals.push((wake - at).as_millis());
        at = wake;
        assert_eq!(queue.poll_frames(at).len(), 1);
    }
    assert_eq!(
        intervals,
        [20, 20, 40, 40, 60, 60, 80, 80, 100, 100, 100, 100, 100, 100]
    );
    assert_eq!(queue.stats.resent, 14);
}

#[test]
fn new_input_is_sent_at_once() {
    let mut now = Instant::now();
    let mut queue = SendQueue::new(1, now);
    queue.on_entered(now, Some);
    for n in 1..=20u64 {
        let _ = queue.push(button((n % 2) as u32), now);
        let frames = queue.poll_frames(now);
        // Together with everything that is not confirmed yet.
        assert_eq!((frames.len(), frames[0].items.len()), (1, n as usize));
        now += ms(1);
    }
    let mut sim = Sim::new(61);
    for _ in 0..100 {
        sim.tap(A);
        let sent = sim.now;
        sim.wait(sim.link.delay);
        assert_eq!(sim.executor.executed.last().unwrap().0, sent + ms(5) / 2);
        sim.wait(ms(40));
    }
}

/// Lose one packet at a time, with a round trip of 5 ms.
#[test]
fn a_lost_packet_is_made_up_for_within_50_ms() {
    let mut sim = Sim::new(62);
    sim.link.jitter_us = 500;
    let mut rng = Rng(63);
    let mut delays = Vec::new();
    for n in 0..4000 {
        // An undisturbed click in between, as the usual case.
        let gap = ms(20 + rng.below(180));
        sim.wait(gap);
        sim.push(button(u32::from(n % 2 == 0)));
        let gap = ms(20 + rng.below(180));
        sim.wait(gap);
        sim.link.drop_frames = 1;
        let (at, before) = (sim.now, sim.executor.executed.len());
        sim.push(key(A, u8::from(n % 2 == 0)));
        assert_eq!(sim.link.drop_frames, 0);
        while sim.executor.executed.len() == before {
            sim.wait(ms(1));
        }
        delays.push(sim.executor.executed[before].0 - at);
    }
    delays.sort();
    let (median, p95) = (delays[2000], delays[3800]);
    println!("median {median:?}, 95% {p95:?}, max {:?}", delays[3999]);
    assert!(p95 <= ms(50));
}

#[test]
fn debug_and_log_output_never_shows_input() {
    let now = Instant::now();
    let mut queue = SendQueue::new(1, now);
    queue.on_entered(now, Some);
    let _ = queue.push(key(54321, 1), now);
    let mut log = ReceiveLog::new(1, now);
    let batch = accept(&mut log, 1, vec![54321], vec![key(54321, 1)], now).unwrap();
    let mut text = format!("{queue:?} {log:?} {batch:?} {:?}", queue.poll_frames(now));
    text += &format!("{} {}", queue.finish(), log.finish());
    assert!(!text.contains("54321") && !text.contains("Key"), "{text}");
    let stats = SendStats {
        items: 412,
        keys: 96,
        applied: 412,
        resent: 7,
        max_ack: ms(214),
        stalls: 1,
        ..Default::default()
    };
    assert_eq!(
        stats.to_string(),
        "items=412 keys=96 applied=412 resent=7 max_ack=214ms stalls=1 undelivered=0 \
         resumed=0 released=0"
    );
}
