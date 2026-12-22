//! 一次左键按压最多交付一次。拖拽板和普通剪贴板彼此独立。
use crate::Position;
use input_event::DragPreview;
use std::{
    path::PathBuf,
    sync::Mutex,
    time::{Duration, Instant},
};

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
pub(crate) use macos::CANCEL_TAG;
#[cfg(target_os = "macos")]
use macos::Native;
#[cfg(windows)]
use placeholder::Native;

/// Give up on a carried drag after this long.
const CARRY_LIMIT: Duration = Duration::from_secs(120);

/// What the press tracking needs from the operating system. Never called with
/// the press state locked.
pub(crate) trait Platform: Sync {
    /// Marker taken when the button goes down; `probe` uses it to tell a drag
    /// started by this press from an older one.
    fn generation(&self) -> isize;
    /// The files the current native drag holds, if it is a file drag.
    fn probe(&self, generation: isize, replay: bool) -> Option<Crossing>;
    /// Ask the source application to withdraw its native drag. `false` when
    /// that was not possible; the files must not be carried then.
    fn cancel_source(&self) -> bool;
}

/// Stand-in until the Windows backend can inspect a native drag: nothing is
/// ever a file drag. Replaced by T019.
#[cfg(windows)]
mod placeholder {
    #[allow(dead_code)] // 005-R3
    pub(super) struct Native;

    impl super::Platform for Native {
        fn generation(&self) -> isize {
            0
        }
        fn probe(&self, _generation: isize, _replay: bool) -> Option<super::Crossing> {
            None
        }
        fn cancel_source(&self) -> bool {
            true
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Files {
    Local(Vec<PathBuf>),
    Peer {
        handle: u64,
        session: u64,
        offer_id: u64,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct Selection {
    pub paths: Vec<PathBuf>,
    pub preview: Option<DragPreview>,
}

#[derive(Default)]
enum Press {
    #[default]
    Idle,
    Cancelled,
    Local {
        generation: isize,
        replay: bool,
    },
    Forwarded(Position),
    Carry {
        edge: Position,
        files: Files,
        preview: Option<DragPreview>,
        started: Instant,
    },
}

impl Press {
    fn arm_return(&mut self, edge: Position, files: Files, preview: Option<DragPreview>) -> bool {
        if !matches!(self, Self::Forwarded(pos) if *pos == edge) {
            return false;
        }
        *self = Self::Carry {
            edge,
            files,
            preview,
            started: Instant::now(),
        };
        true
    }

    fn cancel(&mut self) {
        *self = match self {
            Self::Carry { .. } | Self::Cancelled => Self::Cancelled,
            _ => Self::Idle,
        }
    }
    fn finish(&mut self) -> Release {
        match std::mem::take(self) {
            Self::Carry {
                edge,
                files,
                started,
                ..
            } if started.elapsed() < CARRY_LIMIT => Release::Drop(edge, files),
            Self::Carry { .. } | Self::Cancelled => Release::Swallow,
            _ => Release::Pass,
        }
    }
}

/// The press state together with the platform it asks. Production code shares
/// one instance through the free functions below; tests build their own, so
/// they neither reach the operating system nor disturb each other.
pub(crate) struct Tracker {
    // 锁内不访问粘贴板、网络或文件。
    press: Mutex<Press>,
    /// Scripted drag of the dummy backend, with its `replay` flag.
    test_selection: Mutex<Option<(Selection, bool)>>,
    platform: &'static dyn Platform,
}

// 事件监听线程和连接任务共用。
static TRACKER: Tracker = Tracker::new(&Native);

/// The process-wide instance the free functions work on.
pub(crate) fn tracker() -> &'static Tracker {
    &TRACKER
}

impl Tracker {
    pub(crate) const fn new(platform: &'static dyn Platform) -> Self {
        Self {
            press: Mutex::new(Press::Idle),
            test_selection: Mutex::new(None),
            platform,
        }
    }

    pub(crate) fn arm_return(
        &self,
        edge: Position,
        files: Files,
        preview: Option<DragPreview>,
    ) -> bool {
        self.press.lock().unwrap().arm_return(edge, files, preview)
    }

    pub(crate) fn preview(&self) -> Option<DragPreview> {
        match &*self.press.lock().unwrap() {
            Press::Carry {
                preview, started, ..
            } if started.elapsed() < CARRY_LIMIT => {
                Some(preview.clone().unwrap_or_else(|| DragPreview {
                    name: "文件".into(),
                    folder: false,
                    count: 1,
                }))
            }
            _ => None,
        }
    }

    pub(crate) fn carrying(&self) -> bool {
        matches!(
            &*self.press.lock().unwrap(),
            Press::Carry { started, .. } if started.elapsed() < CARRY_LIMIT
        )
    }

    pub(crate) fn held(&self) -> bool {
        !matches!(&*self.press.lock().unwrap(), Press::Idle)
    }

    pub(crate) fn cancel(&self) {
        self.press.lock().unwrap().cancel();
    }

    pub(crate) fn down(&self, captured: Option<Position>, replay: bool) {
        let press = match captured {
            Some(pos) => Press::Forwarded(pos),
            None => Press::Local {
                generation: self.platform.generation(),
                replay,
            },
        };
        *self.press.lock().unwrap() = press;
    }

    pub(crate) fn up(&self) -> Release {
        self.press.lock().unwrap().finish()
    }

    /// Only for the dummy backend: the next `crossing()` reports this
    /// selection instead of asking the platform, and `crossed()` then leaves
    /// the platform alone too, so a scripted drag never sends a real Esc.
    pub(crate) fn set_test_selection(&self, selection: Option<(Selection, bool)>) {
        *self.test_selection.lock().unwrap() = selection;
    }

    pub(crate) fn crossing(&self) -> Option<Crossing> {
        if let Some((selection, replay)) = self.test_selection.lock().unwrap().take() {
            return Some(Crossing::Test { selection, replay });
        }
        let (generation, replay) = match *self.press.lock().unwrap() {
            Press::Carry { .. } => return Some(Crossing::Continue),
            Press::Local { generation, replay } => (generation, replay),
            _ => return None,
        };
        self.platform.probe(generation, replay)
    }

    pub(crate) fn crossed(&self, edge: Position, crossing: Crossing) -> Option<Selection> {
        let (selection, replay) = match crossing {
            Crossing::Continue => return None,
            Crossing::New { selection, replay } => {
                // Finder 在原机仍持有拖拽会话。必须先撤销，不能让源端的松开变成移动或删除。
                if !self.platform.cancel_source() {
                    self.cancel();
                    return None;
                }
                (selection, replay)
            }
            Crossing::Test { selection, replay } => (selection, replay),
        };
        if replay {
            self.cancel();
            Some(selection)
        } else {
            *self.press.lock().unwrap() = Press::Carry {
                edge,
                files: Files::Local(selection.paths),
                preview: selection.preview,
                started: Instant::now(),
            };
            None
        }
    }
}

pub fn arm_return(
    edge: Position,
    handle: u64,
    session: u64,
    offer_id: u64,
    preview: Option<DragPreview>,
) -> bool {
    TRACKER.arm_return(
        edge,
        Files::Peer {
            handle,
            session,
            offer_id,
        },
        preview,
    )
}
pub fn preview() -> Option<DragPreview> {
    TRACKER.preview()
}
/// Whether a press that carries files is in progress, i.e. exactly when
/// [`preview`] has something to show.
pub fn carrying() -> bool {
    TRACKER.carrying()
}
pub fn cancel() {
    TRACKER.cancel();
}
/// Whether a left press is being tracked. `cancel()` ends the tracking of a
/// press without files while the button is still down, and a missed button-up
/// leaves it set, so check the real button state before relying on it.
#[allow(dead_code)] // 005-R3
pub(crate) fn held() -> bool {
    TRACKER.held()
}
#[allow(dead_code)] // 005-R3
pub(crate) fn down(captured: Option<Position>, replay: bool) {
    TRACKER.down(captured, replay);
}
#[derive(Debug, PartialEq)]
pub(crate) enum Release {
    Drop(Position, Files),
    Swallow,
    Pass,
}
#[allow(dead_code)] // 005-R3
pub(crate) fn up() -> Release {
    TRACKER.up()
}

#[derive(Debug, PartialEq)]
pub(crate) enum Crossing {
    #[allow(dead_code)] // 005-R3
    New {
        selection: Selection,
        replay: bool,
    },
    /// Like `New`, but scripted by the dummy backend: no native drag exists.
    Test {
        selection: Selection,
        replay: bool,
    },
    Continue,
}
/// `None` both when no press is tracked and when the press does not hold files.
#[allow(dead_code)] // 005-R3
pub(crate) fn crossing() -> Option<Crossing> {
    TRACKER.crossing()
}
#[allow(dead_code)] // 005-R3
pub(crate) fn crossed(edge: Position, crossing: Crossing) -> Option<Selection> {
    TRACKER.crossed(edge, crossing)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};

    /// Records what the state machine asks of the platform.
    #[derive(Default)]
    pub(crate) struct FakePlatform {
        pub(crate) files: Vec<PathBuf>,
        pub(crate) refuse_cancel: bool,
        pub(crate) probes: AtomicUsize,
        pub(crate) cancels: AtomicUsize,
    }

    impl Platform for FakePlatform {
        fn generation(&self) -> isize {
            7
        }
        fn probe(&self, generation: isize, replay: bool) -> Option<Crossing> {
            assert_eq!(generation, 7);
            self.probes.fetch_add(1, SeqCst);
            (!self.files.is_empty()).then(|| Crossing::New {
                selection: selection(&self.files),
                replay,
            })
        }
        fn cancel_source(&self) -> bool {
            self.cancels.fetch_add(1, SeqCst);
            !self.refuse_cancel
        }
    }

    fn selection(paths: &[PathBuf]) -> Selection {
        Selection {
            paths: paths.to_vec(),
            preview: None,
        }
    }

    /// A private tracker; leaked because trackers borrow for `'static`.
    pub(crate) fn tracker_on(platform: FakePlatform) -> (&'static Tracker, &'static FakePlatform) {
        let platform: &'static FakePlatform = Box::leak(Box::new(platform));
        (Box::leak(Box::new(Tracker::new(platform))), platform)
    }

    fn dragging(files: &[&str]) -> (&'static Tracker, &'static FakePlatform) {
        tracker_on(FakePlatform {
            files: files.iter().map(PathBuf::from).collect(),
            ..Default::default()
        })
    }

    #[test]
    fn a_press_without_files_does_not_cross() {
        let (tracker, platform) = dragging(&[]);
        assert_eq!(tracker.crossing(), None);
        assert_eq!(platform.probes.load(SeqCst), 0, "no press, nothing to ask");
        tracker.down(None, false);
        assert!(tracker.held() && !tracker.carrying());
        assert_eq!(tracker.crossing(), None);
        assert_eq!(platform.probes.load(SeqCst), 1);
        assert_eq!(platform.cancels.load(SeqCst), 0);
        assert_eq!(tracker.up(), Release::Pass);
        assert!(!tracker.held());
    }

    #[test]
    fn a_file_press_cancels_the_source_once_and_drops_once() {
        let (tracker, platform) = dragging(&["/a", "/b"]);
        tracker.down(None, false);
        let crossing = tracker.crossing().unwrap();
        assert_eq!(tracker.crossed(Position::Right, crossing), None);
        assert!(tracker.held() && tracker.carrying());
        assert!(tracker.preview().is_some());
        // Crossing again with the same press asks for nothing new.
        let again = tracker.crossing().unwrap();
        assert_eq!(again, Crossing::Continue);
        assert_eq!(tracker.crossed(Position::Left, again), None);
        assert_eq!(platform.cancels.load(SeqCst), 1);
        assert_eq!(
            tracker.up(),
            Release::Drop(
                Position::Right,
                Files::Local(vec!["/a".into(), "/b".into()])
            )
        );
        assert!(!tracker.carrying() && tracker.preview().is_none());
        assert_eq!(tracker.up(), Release::Pass);
    }

    #[test]
    fn a_replayed_file_press_hands_over_its_selection() {
        let (tracker, platform) = dragging(&["/a"]);
        tracker.down(None, true);
        let crossing = tracker.crossing().unwrap();
        assert_eq!(
            tracker.crossed(Position::Left, crossing),
            Some(selection(&["/a".into()]))
        );
        assert_eq!(platform.cancels.load(SeqCst), 1);
        assert!(!tracker.carrying());
        assert_eq!(tracker.up(), Release::Pass);
    }

    #[test]
    fn a_refused_source_cancel_carries_nothing() {
        for replay in [false, true] {
            let (tracker, _) = tracker_on(FakePlatform {
                files: vec!["/a".into()],
                refuse_cancel: true,
                ..Default::default()
            });
            tracker.down(None, replay);
            let crossing = tracker.crossing().unwrap();
            assert_eq!(tracker.crossed(Position::Left, crossing), None);
            assert!(!tracker.carrying());
            assert_eq!(tracker.up(), Release::Pass);
        }
    }

    #[test]
    fn escape_while_carrying_swallows_the_release() {
        let (tracker, _) = dragging(&["/a"]);
        tracker.down(None, false);
        let crossing = tracker.crossing().unwrap();
        tracker.crossed(Position::Right, crossing);
        tracker.cancel();
        assert!(!tracker.carrying());
        assert!(tracker.held(), "the button is still down");
        assert_eq!(tracker.crossing(), None);
        assert_eq!(tracker.up(), Release::Swallow);
        assert_eq!(tracker.up(), Release::Pass);
    }

    #[test]
    fn a_test_selection_never_reaches_the_platform_and_lasts_one_crossing() {
        for replay in [false, true] {
            // The platform would report a drag of its own, if it were asked.
            let (tracker, platform) = dragging(&["/real"]);
            let scripted = selection(&["/scripted".into()]);
            tracker.set_test_selection(Some((scripted.clone(), replay)));
            let crossing = tracker.crossing().unwrap();
            let returned = tracker.crossed(Position::Right, crossing);
            assert_eq!(returned, replay.then_some(scripted));
            assert_eq!(tracker.carrying(), !replay);
            assert_eq!(platform.probes.load(SeqCst), 0);
            assert_eq!(platform.cancels.load(SeqCst), 0);
            tracker.up();
            assert_eq!(tracker.crossing(), None, "used up");
        }
    }

    #[test]
    fn returned_files_drop_after_the_grab_ended() {
        let (tracker, _) = dragging(&[]);
        let files = Files::Peer {
            handle: 1,
            session: 2,
            offer_id: 3,
        };
        assert!(!tracker.arm_return(Position::Left, files.clone(), None));
        tracker.down(Some(Position::Left), false);
        assert!(tracker.arm_return(Position::Left, files.clone(), None));
        assert!(tracker.carrying());
        assert_eq!(tracker.up(), Release::Drop(Position::Left, files));
    }

    #[test]
    fn an_expired_carry_is_neither_shown_nor_dropped() {
        let (tracker, _) = dragging(&[]);
        *tracker.press.lock().unwrap() = Press::Carry {
            edge: Position::Left,
            files: Files::Local(vec!["/a".into()]),
            preview: None,
            started: Instant::now() - Duration::from_secs(121),
        };
        assert!(!tracker.carrying() && tracker.preview().is_none());
        assert_eq!(tracker.up(), Release::Swallow);
        assert!(!tracker.held());
    }

    #[test]
    fn return_needs_the_original_held_button_and_can_drop_once() {
        let files = Files::Peer {
            handle: 1,
            session: 2,
            offer_id: 3,
        };
        let mut state = Press::Forwarded(Position::Left);
        assert!(!state.arm_return(Position::Right, files.clone(), None));
        let image = DragPreview {
            name: "项目".into(),
            folder: true,
            count: 4,
        };
        assert!(state.arm_return(Position::Left, files.clone(), Some(image.clone())));
        assert!(matches!(&state, Press::Carry { preview:Some(p), .. } if *p == image));
        assert!(!state.arm_return(Position::Left, files.clone(), None));
        assert_eq!(state.finish(), Release::Drop(Position::Left, files.clone()));
        assert_eq!(state.finish(), Release::Pass);
        assert!(!state.arm_return(Position::Left, files, None));
    }
    #[test]
    fn cancel_consumes_only_the_unpaired_release() {
        let mut state = Press::Carry {
            edge: Position::Right,
            files: Files::Local(vec![]),
            preview: None,
            started: Instant::now(),
        };
        state.cancel();
        state.cancel();
        assert_eq!(state.finish(), Release::Swallow);
        assert_eq!(state.finish(), Release::Pass);
    }
    #[test]
    fn expired_drag_does_not_deliver() {
        let mut state = Press::Carry {
            edge: Position::Left,
            files: Files::Local(vec!["/a".into()]),
            preview: None,
            started: Instant::now() - Duration::from_secs(121),
        };
        assert_eq!(state.finish(), Release::Swallow);
        assert_eq!(state.finish(), Release::Pass);
    }
}
