//! Hands events of the capture thread to the capture task without ever
//! blocking and without losing any but the least important ones. Needs no
//! operating system, so it is also compiled into the macOS test build.

use std::collections::VecDeque;

use input_event::{Event, PointerEvent};
use tokio::sync::mpsc::{Sender, error::TrySendError};

use crate::{CaptureEvent, Position};

type Item = (Position, CaptureEvent);

/// Events held back before a capture is given up. With the 1024 of the
/// channel in front of it this is far more than anybody types during a stall
/// the peer's side would still wait for.
pub(crate) const LIMIT: usize = 4096;

/// Holds back what the channel has no room for, in order.
#[derive(Default)]
pub(crate) struct Outbox {
    waiting: VecDeque<Item>,
}

fn motion_mut(event: &mut CaptureEvent) -> Option<(&mut f64, &mut f64)> {
    match event {
        CaptureEvent::Input(Event::Pointer(PointerEvent::Motion { dx, dy, .. })) => Some((dx, dy)),
        _ => None,
    }
}

impl Outbox {
    pub(crate) const fn new() -> Self {
        Self {
            waiting: VecDeque::new(),
        }
    }

    /// Whether events are still held back.
    pub(crate) fn is_waiting(&self) -> bool {
        !self.waiting.is_empty()
    }

    /// Send as much as there is room for.
    pub(crate) fn flush(&mut self, tx: &Sender<Item>) {
        while let Some(item) = self.waiting.pop_front() {
            match tx.try_send(item) {
                Ok(()) => {}
                Err(TrySendError::Full(item)) => {
                    self.waiting.push_front(item);
                    return;
                }
                // Nobody is left to receive anything.
                Err(TrySendError::Closed(_)) => self.waiting.clear(),
            }
        }
    }

    /// Send `event` behind everything held back, or hold it back as well.
    ///
    /// Consecutive motion is merged while it waits. An edge report is only
    /// advice and repeated by the next push against the edge, so it is dropped
    /// at the limit. Everything else is always kept, and `false` tells that
    /// the limit is reached: the caller must end the capture then, which is
    /// what keeps the queue finite.
    #[must_use]
    pub(crate) fn push(&mut self, tx: &Sender<Item>, pos: Position, event: CaptureEvent) -> bool {
        self.flush(tx);
        let mut event = event;
        if !self.is_waiting() {
            match tx.try_send((pos, event)) {
                Ok(()) | Err(TrySendError::Closed(_)) => return true,
                Err(TrySendError::Full((_, unsent))) => event = unsent,
            }
        }
        if let Some((dx, dy)) = motion_mut(&mut event) {
            if let Some((last_pos, last)) = self.waiting.back_mut() {
                if let Some((x, y)) = motion_mut(last).filter(|_| *last_pos == pos) {
                    *x += *dx;
                    *y += *dy;
                    return true;
                }
            }
        }
        if self.waiting.len() >= LIMIT && matches!(event, CaptureEvent::EdgeReport { .. }) {
            return false;
        }
        self.waiting.push_back((pos, event));
        self.waiting.len() < LIMIT
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use input_event::KeyboardEvent;
    use tokio::sync::mpsc::{Receiver, channel};

    const POS: Position = Position::Right;

    fn key(key: u32) -> CaptureEvent {
        CaptureEvent::Input(Event::Keyboard(KeyboardEvent::Key {
            time: 0,
            key,
            state: 1,
        }))
    }

    fn motion(dx: f64, dy: f64) -> CaptureEvent {
        let motion = PointerEvent::Motion { time: 0, dx, dy };
        CaptureEvent::Input(Event::Pointer(motion))
    }

    fn button(state: u32) -> CaptureEvent {
        CaptureEvent::Input(Event::Pointer(PointerEvent::Button {
            time: 0,
            button: input_event::BTN_LEFT,
            state,
        }))
    }

    fn wheel(value: i32) -> CaptureEvent {
        let wheel = PointerEvent::AxisDiscrete120 { axis: 0, value };
        CaptureEvent::Input(Event::Pointer(wheel))
    }

    fn begin() -> CaptureEvent {
        CaptureEvent::Begin {
            cursor: None,
            normalized_cursor: None,
            #[cfg(any(target_os = "macos", windows))]
            returning_files: None,
        }
    }

    const REPORT: CaptureEvent = CaptureEvent::EdgeReport {
        normalized_cursor: None,
    };

    /// Everything that arrives while the outbox is flushed again and again.
    fn drain(outbox: &mut Outbox, tx: &Sender<Item>, rx: &mut Receiver<Item>) -> Vec<CaptureEvent> {
        let mut got = vec![];
        loop {
            while let Ok((_, event)) = rx.try_recv() {
                got.push(event);
            }
            if !outbox.is_waiting() {
                return got;
            }
            outbox.flush(tx);
        }
    }

    #[test]
    fn with_room_events_go_straight_through() {
        let (tx, mut rx) = channel(4);
        let mut outbox = Outbox::new();
        assert!(outbox.push(&tx, POS, motion(1.0, 0.0)));
        assert!(outbox.push(&tx, POS, motion(1.0, 0.0)));
        assert!(!outbox.is_waiting());
        assert_eq!(rx.try_recv(), Ok((POS, motion(1.0, 0.0))));
        assert_eq!(rx.try_recv(), Ok((POS, motion(1.0, 0.0))));
    }

    #[test]
    fn nothing_but_motion_is_merged_and_the_order_is_kept() {
        let (tx, mut rx) = channel(1);
        let mut outbox = Outbox::new();
        let events = [
            begin(),
            key(1),
            motion(1.0, 2.0),
            motion(3.0, -5.0),
            button(1),
            motion(1.0, 0.0),
            button(0),
            wheel(120),
            wheel(120),
            CaptureEvent::AutoRelease,
            CaptureEvent::Stopped,
            begin(),
            REPORT,
        ];
        for event in events {
            assert!(outbox.push(&tx, POS, event));
        }
        assert_eq!(
            drain(&mut outbox, &tx, &mut rx),
            [
                begin(),
                key(1),
                motion(4.0, -3.0),
                button(1),
                motion(1.0, 0.0),
                button(0),
                wheel(120),
                wheel(120),
                CaptureEvent::AutoRelease,
                CaptureEvent::Stopped,
                begin(),
                REPORT,
            ]
        );
    }

    #[test]
    fn a_new_event_never_overtakes_one_held_back() {
        let (tx, mut rx) = channel(2);
        let mut outbox = Outbox::new();
        for code in 0..4 {
            assert!(outbox.push(&tx, POS, key(code)));
        }
        // Room for one: it belongs to the oldest event, not to the new one.
        assert_eq!(rx.try_recv(), Ok((POS, key(0))));
        assert!(outbox.push(&tx, POS, key(4)));
        assert!(outbox.is_waiting());
        let expected: Vec<_> = (1..5).map(key).collect();
        assert_eq!(drain(&mut outbox, &tx, &mut rx), expected);
    }

    #[test]
    fn motion_of_another_edge_is_not_merged() {
        let (tx, mut rx) = channel(1);
        let mut outbox = Outbox::new();
        assert!(outbox.push(&tx, POS, key(0)));
        assert!(outbox.push(&tx, POS, motion(1.0, 0.0)));
        assert!(outbox.push(&tx, Position::Left, motion(2.0, 0.0)));
        assert_eq!(drain(&mut outbox, &tx, &mut rx).len(), 3);
    }

    #[test]
    fn the_limit_is_reported_but_loses_no_input() {
        let (tx, mut rx) = channel(1);
        let mut outbox = Outbox::new();
        let count = LIMIT as u32;
        for code in 0..count {
            assert!(outbox.push(&tx, POS, key(code)));
        }
        // One in the channel, `LIMIT - 1` waiting: this one fills it up.
        assert!(!outbox.push(&tx, POS, key(count)));
        assert!(!outbox.push(&tx, POS, REPORT));
        // What ends the capture still gets in.
        let _ = outbox.push(&tx, POS, CaptureEvent::AutoRelease);
        let _ = outbox.push(&tx, POS, CaptureEvent::Stopped);

        let mut expected: Vec<_> = (0..=count).map(key).collect();
        expected.extend([CaptureEvent::AutoRelease, CaptureEvent::Stopped]);
        assert_eq!(drain(&mut outbox, &tx, &mut rx), expected);
    }

    #[test]
    fn motion_alone_never_reaches_the_limit() {
        let (tx, mut rx) = channel(1);
        let mut outbox = Outbox::new();
        assert!(outbox.push(&tx, POS, key(0)));
        for _ in 0..3 * LIMIT {
            assert!(outbox.push(&tx, POS, motion(1.0, 0.0)));
        }
        let total = 3.0 * LIMIT as f64;
        assert_eq!(
            drain(&mut outbox, &tx, &mut rx),
            [key(0), motion(total, 0.0)]
        );
    }

    #[test]
    fn nothing_piles_up_once_the_receiver_is_gone() {
        let (tx, rx) = channel(1);
        let mut outbox = Outbox::new();
        for code in 0..3 {
            assert!(outbox.push(&tx, POS, key(code)));
        }
        drop(rx);
        assert!(outbox.push(&tx, POS, key(3)));
        assert!(!outbox.is_waiting());
    }
}
