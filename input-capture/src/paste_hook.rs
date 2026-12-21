//! Process-wide "paste requested" hook for lazy clipboard file transfer.
//!
//! When a peer offers copied files, the daemon arms this hook. While armed,
//! a ⌘V is swallowed — by the macOS event tap for the local keyboard, and
//! by the daemon's emulation path for input forwarded from a peer — and
//! reported through [`subscribe`]. The daemon then downloads the files,
//! puts them on the pasteboard, and replays ⌘V tagged with
//! [`PASTE_REPLAY_EVENT_TAG`] so the tap lets the replay through.
//!
//! State is global because the event tap is process-wide and runs on its
//! own thread, outside the async stream plumbing.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};

/// `EVENT_SOURCE_USER_DATA` stamped on the replayed ⌘V ("MHPASTE\0").
pub const PASTE_REPLAY_EVENT_TAG: i64 = 0x4d48_5041_5354_4500;

static ARMED: AtomicBool = AtomicBool::new(false);
static SUBSCRIBER: Mutex<Option<UnboundedSender<()>>> = Mutex::new(None);

/// Arm or disarm ⌘V interception.
pub fn set_armed(armed: bool) {
    let was = ARMED.swap(armed, Ordering::SeqCst);
    if was != armed {
        log::debug!("paste hook {}", if armed { "armed" } else { "disarmed" });
    }
}

pub fn is_armed() -> bool {
    ARMED.load(Ordering::SeqCst)
}

/// Register the single consumer of paste requests, replacing any earlier one.
pub fn subscribe() -> UnboundedReceiver<()> {
    let (tx, rx) = unbounded_channel();
    *SUBSCRIBER.lock().expect("lock") = Some(tx);
    rx
}

/// Report an intercepted ⌘V. Returns `false` when nobody is listening, in
/// which case the caller should let the keystroke through.
pub fn trigger() -> bool {
    SUBSCRIBER
        .lock()
        .expect("lock")
        .as_ref()
        .is_some_and(|tx| tx.send(()).is_ok())
}
