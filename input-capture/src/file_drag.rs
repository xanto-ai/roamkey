//! 一次左键按压最多交付一次。拖拽板和普通剪贴板彼此独立。
use crate::Position;
use core_graphics::{
    event::{CGEvent, CGEventFlags, CGEventTapLocation, EventField},
    event_source::{CGEventSource, CGEventSourceStateID},
};
use input_event::DragPreview;
use objc2_app_kit::{NSPasteboard, NSPasteboardNameDrag};
use std::{
    path::PathBuf,
    sync::Mutex,
    time::{Duration, Instant},
};

/// 只用于让源应用撤销原生拖拽，不转发到对端。
pub(crate) const CANCEL_TAG: i64 = 0x4d48_4452_4147_4553;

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
            } if started.elapsed() < Duration::from_secs(120) => Release::Drop(edge, files),
            Self::Carry { .. } | Self::Cancelled => Release::Swallow,
            _ => Release::Pass,
        }
    }
}

// 事件监听线程和连接任务共用。锁内不访问粘贴板、网络或文件。
static PRESS: Mutex<Press> = Mutex::new(Press::Idle);

pub fn arm_return(
    edge: Position,
    handle: u64,
    session: u64,
    offer_id: u64,
    preview: Option<DragPreview>,
) -> bool {
    PRESS.lock().unwrap().arm_return(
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
    match &*PRESS.lock().unwrap() {
        Press::Carry {
            preview, started, ..
        } if started.elapsed() < Duration::from_secs(120) => {
            Some(preview.clone().unwrap_or_else(|| DragPreview {
                name: "文件".into(),
                folder: false,
                count: 1,
            }))
        }
        _ => None,
    }
}
pub fn cancel() {
    PRESS.lock().unwrap().cancel();
}
pub(crate) fn down(captured: Option<Position>, replay: bool) {
    let press = match captured {
        Some(pos) => Press::Forwarded(pos),
        None => Press::Local {
            generation: objc2::rc::autoreleasepool(|_| board().changeCount()),
            replay,
        },
    };
    *PRESS.lock().unwrap() = press;
}
#[derive(Debug, PartialEq)]
pub(crate) enum Release {
    Drop(Position, Files),
    Swallow,
    Pass,
}
pub(crate) fn up() -> Release {
    PRESS.lock().unwrap().finish()
}
fn board() -> objc2::rc::Retained<NSPasteboard> {
    NSPasteboard::pasteboardWithName(unsafe { NSPasteboardNameDrag })
}

pub(crate) enum Crossing {
    New { selection: Selection, replay: bool },
    Continue,
}
pub(crate) fn crossing() -> Option<Crossing> {
    let (generation, replay) = match *PRESS.lock().unwrap() {
        Press::Carry { .. } => return Some(Crossing::Continue),
        Press::Local { generation, replay } => (generation, replay),
        _ => return None,
    };
    objc2::rc::autoreleasepool(|_| read_drag(&board(), generation, replay))
}

fn read_drag(pb: &NSPasteboard, generation: isize, replay: bool) -> Option<Crossing> {
    let current = pb.changeCount();
    if current == generation {
        return None;
    }
    let (paths, folder) = crate::pasteboard_files::file_urls(pb)?;
    if current != pb.changeCount()
        || paths
            .iter()
            .any(|p| !p.is_absolute() || p.file_name().is_none())
    {
        return None;
    }
    let preview = paths
        .first()?
        .file_name()?
        .to_str()
        .map(|name| DragPreview {
            name: name.into(),
            folder,
            count: paths.len() as u32,
        })
        .filter(DragPreview::valid);
    Some(Crossing::New {
        selection: Selection { paths, preview },
        replay,
    })
}

pub(crate) fn crossed(edge: Position, crossing: Crossing) -> Option<Selection> {
    let Crossing::New { selection, replay } = crossing else {
        return None;
    };
    // Finder 在原机仍持有拖拽会话。必须先撤销，不能让源端的松开变成移动或删除。
    let Ok(source) = CGEventSource::new(CGEventSourceStateID::Private) else {
        cancel();
        return None;
    };
    for down in [true, false] {
        let Ok(event) = CGEvent::new_keyboard_event(source.clone(), 53, down) else {
            cancel();
            return None;
        };
        event.set_flags(CGEventFlags::empty());
        event.set_integer_value_field(EventField::EVENT_SOURCE_USER_DATA, CANCEL_TAG);
        event.post(CGEventTapLocation::HID);
    }
    if replay {
        cancel();
        Some(selection)
    } else {
        *PRESS.lock().unwrap() = Press::Carry {
            edge,
            files: Files::Local(selection.paths),
            preview: selection.preview,
            started: Instant::now(),
        };
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn drag_board_requires_a_fresh_file_list() {
        use objc2::{rc::Retained, runtime::ProtocolObject};
        use objc2_app_kit::NSPasteboardWriting;
        use objc2_foundation::{NSArray, NSString, NSURL};
        let pb = NSPasteboard::pasteboardWithUniqueName();
        let before = pb.changeCount();
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("跨屏.txt");
        std::fs::write(&path, b"ok").unwrap();
        let url = NSURL::fileURLWithPath(&NSString::from_str(&path.to_string_lossy()));
        let obj: Retained<ProtocolObject<dyn NSPasteboardWriting>> =
            ProtocolObject::from_retained(url);
        pb.clearContents();
        assert!(pb.writeObjects(&NSArray::from_retained_slice(&[obj])));
        assert!(read_drag(&pb, pb.changeCount(), false).is_none());
        let Some(Crossing::New {
            selection: Selection { paths, preview },
            replay: false,
        }) = read_drag(&pb, before, false)
        else {
            panic!("未识别文件")
        };
        assert_eq!(
            preview.unwrap(),
            DragPreview {
                name: "跨屏.txt".into(),
                folder: false,
                count: 1
            }
        );
        assert_eq!(
            paths[0].canonicalize().unwrap(),
            path.canonicalize().unwrap()
        );
        pb.clearContents();
        assert!(read_drag(&pb, before, false).is_none());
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
