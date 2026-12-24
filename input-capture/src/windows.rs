use async_trait::async_trait;
use core::task::{Context, Poll};
use event_thread::EventThread;
use futures::Stream;
use std::pin::Pin;

use std::task::ready;
use tokio::sync::mpsc::{Receiver, channel};

use input_event::CrossingModifier;

use super::{Capture, CaptureError, CaptureEvent, Position, file_drag};

mod display_util;
mod drop_probe;
mod event_thread;
pub(crate) mod paste;

/// The Windows answers to what `file_drag` asks. Both only work on the
/// capture thread, inside its hook procedures, and neither blocks.
pub(crate) struct NativeDrag;

impl file_drag::Platform for NativeDrag {
    /// Unused: the probe result is reset with every press instead.
    fn generation(&self) -> isize {
        0
    }

    fn probe(&self, _generation: isize, replay: bool) -> Option<file_drag::Crossing> {
        let selection = event_thread::probed_files()?;
        Some(file_drag::Crossing::New { selection, replay })
    }

    fn cancel_source(&self) -> bool {
        event_thread::post_cancel_drag()
    }
}

pub struct WindowsInputCapture {
    event_rx: Receiver<(Position, CaptureEvent)>,
    event_thread: EventThread,
}

#[async_trait]
impl Capture for WindowsInputCapture {
    async fn create(&mut self, pos: Position) -> Result<(), CaptureError> {
        self.event_thread.create(pos);
        Ok(())
    }

    async fn destroy(&mut self, pos: Position) -> Result<(), CaptureError> {
        self.event_thread.destroy(pos);
        Ok(())
    }

    async fn release(&mut self, _warp_target: Option<(i32, i32)>) -> Result<(), CaptureError> {
        self.event_thread.release_capture();
        Ok(())
    }

    /// `release` only posts the request to the capture thread.
    fn announces_stop(&self) -> bool {
        true
    }

    async fn set_crossing_modifier(
        &mut self,
        pos: Position,
        modifier: Option<CrossingModifier>,
    ) -> Result<(), CaptureError> {
        self.event_thread.set_crossing_modifier(pos, modifier);
        Ok(())
    }

    async fn set_report_only(&mut self, pos: Position, on: bool) -> Result<bool, CaptureError> {
        self.event_thread.set_report_only(pos, on);
        Ok(true)
    }

    async fn terminate(&mut self) -> Result<(), CaptureError> {
        Ok(())
    }
}

impl WindowsInputCapture {
    pub(crate) fn new() -> Self {
        // Deep buffer: the low-level hook procs feed this and must
        // never block (a blocked WH_MOUSE_LL/WH_KEYBOARD_LL proc
        // freezes input system-wide and the OS then removes the
        // hook). A capacity of 10 filled almost immediately under
        // any consumer stall; 1024 rides out brief stalls so the
        // hooks rarely have to hold an event back (see `outbox`).
        let (event_tx, event_rx) = channel(1024);
        let event_thread = EventThread::new(event_tx);
        Self {
            event_thread,
            event_rx,
        }
    }
}

impl Stream for WindowsInputCapture {
    type Item = Result<(Position, CaptureEvent), CaptureError>;
    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        match ready!(self.event_rx.poll_recv(cx)) {
            None => Poll::Ready(None),
            Some(e) => Poll::Ready(Some(Ok(e))),
        }
    }
}
