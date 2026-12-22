//! macOS side of the press tracking: the drag pasteboard and the tagged Esc
//! that withdraws the source application's drag.
use super::{Crossing, Platform, Selection};
use core_graphics::{
    event::{CGEvent, CGEventFlags, CGEventTapLocation, EventField},
    event_source::{CGEventSource, CGEventSourceStateID},
};
use input_event::DragPreview;
use objc2_app_kit::{NSPasteboard, NSPasteboardNameDrag};

/// 只用于让源应用撤销原生拖拽，不转发到对端。
pub(crate) const CANCEL_TAG: i64 = 0x4d48_4452_4147_4553;

pub(super) struct Native;

impl Platform for Native {
    fn generation(&self) -> isize {
        objc2::rc::autoreleasepool(|_| board().changeCount())
    }

    fn probe(&self, generation: isize, replay: bool) -> Option<Crossing> {
        objc2::rc::autoreleasepool(|_| probe(&board(), generation, replay))
    }

    fn cancel_source(&self) -> bool {
        let Ok(source) = CGEventSource::new(CGEventSourceStateID::Private) else {
            return false;
        };
        for down in [true, false] {
            let Ok(event) = CGEvent::new_keyboard_event(source.clone(), 53, down) else {
                return false;
            };
            event.set_flags(CGEventFlags::empty());
            event.set_integer_value_field(EventField::EVENT_SOURCE_USER_DATA, CANCEL_TAG);
            event.post(CGEventTapLocation::HID);
        }
        true
    }
}

fn board() -> objc2::rc::Retained<NSPasteboard> {
    NSPasteboard::pasteboardWithName(unsafe { NSPasteboardNameDrag })
}

fn probe(pb: &NSPasteboard, generation: isize, replay: bool) -> Option<Crossing> {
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
        assert!(probe(&pb, pb.changeCount(), false).is_none());
        let Some(Crossing::New {
            selection: Selection { paths, preview },
            replay: false,
        }) = probe(&pb, before, false)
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
        assert!(probe(&pb, before, false).is_none());
    }
}
