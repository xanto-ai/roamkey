//! macOS general-pasteboard access for file lists (Finder copies) and the
//! ⌘V replay used by lazy clipboard file transfer.

use objc2::rc::Retained;
use objc2::runtime::ProtocolObject;
use objc2_app_kit::{NSPasteboard, NSPasteboardTypeFileURL, NSPasteboardWriting};
use objc2_foundation::{NSArray, NSString, NSURL};
use std::path::PathBuf;

use crate::paste_hook::PASTE_REPLAY_EVENT_TAG;

/// File-system paths on the general pasteboard, in pasteboard order.
/// `None` when the pasteboard holds no file URLs.
pub fn read_file_urls() -> Option<Vec<PathBuf>> {
    file_urls(&NSPasteboard::generalPasteboard()).map(|(paths, _)| paths)
}

pub(crate) fn file_urls(pasteboard: &NSPasteboard) -> Option<(Vec<PathBuf>, bool)> {
    let mut first_is_folder = false;
    let items = pasteboard.pasteboardItems()?;
    let file_url_type = unsafe { NSPasteboardTypeFileURL };
    let mut paths = Vec::new();
    for item in items.iter() {
        let Some(url_string) = item.stringForType(file_url_type) else {
            continue;
        };
        let Some(url) = NSURL::URLWithString(&url_string) else {
            continue;
        };
        // Finder may hand out file *reference* URLs (file:///.file/id=…);
        // resolve them to a path URL first.
        let url = url.filePathURL().unwrap_or(url);
        if !url.isFileURL() {
            continue;
        }
        if let Some(path) = url.path() {
            // 直接读取文件 URL 的目录标记，避免在事件回调中访问磁盘或网络卷。
            if paths.is_empty() {
                first_is_folder = url.hasDirectoryPath();
            }
            paths.push(PathBuf::from(path.to_string()));
        }
    }
    (!paths.is_empty()).then_some((paths, first_is_folder))
}

/// Replace the general pasteboard's contents with `paths` as file URLs,
/// the same representation a Finder copy produces.
pub fn write_file_urls(paths: &[PathBuf]) -> Result<(), String> {
    let urls: Vec<Retained<ProtocolObject<dyn NSPasteboardWriting>>> = paths
        .iter()
        .map(|p| {
            let url = NSURL::fileURLWithPath(&NSString::from_str(&p.to_string_lossy()));
            ProtocolObject::from_retained(url)
        })
        .collect();
    let array = NSArray::from_retained_slice(&urls);
    let pasteboard = NSPasteboard::generalPasteboard();
    pasteboard.clearContents();
    if pasteboard.writeObjects(&array) {
        Ok(())
    } else {
        Err("NSPasteboard writeObjects returned false".into())
    }
}

/// Post ⌘V to the focused app. Tagged so the capture tap's paste hook
/// lets it through even if it is re-armed meanwhile.
pub fn post_paste_shortcut() -> Result<(), String> {
    use core_graphics::event::{CGEvent, CGEventFlags, CGEventTapLocation, EventField};
    use core_graphics::event_source::{CGEventSource, CGEventSourceStateID};

    const KVK_ANSI_V: u16 = 9;
    let source = CGEventSource::new(CGEventSourceStateID::CombinedSessionState)
        .map_err(|_| "failed to create CGEventSource".to_owned())?;
    for down in [true, false] {
        let event = CGEvent::new_keyboard_event(source.clone(), KVK_ANSI_V, down)
            .map_err(|_| "failed to create keyboard event".to_owned())?;
        event.set_flags(CGEventFlags::CGEventFlagCommand);
        event.set_integer_value_field(EventField::EVENT_SOURCE_USER_DATA, PASTE_REPLAY_EVENT_TAG);
        event.post(CGEventTapLocation::HID);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Touches the real general pasteboard, so it only runs on request:
    /// `cargo test -p mousehop-input-capture -- --ignored pasteboard`.
    #[test]
    #[ignore]
    fn pasteboard_file_urls_round_trip() {
        let dir = std::env::temp_dir().join(format!("mousehop-pb-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("folder")).unwrap();
        std::fs::write(dir.join("报告 1.txt"), b"x").unwrap();
        let paths = vec![dir.join("报告 1.txt"), dir.join("folder")];
        write_file_urls(&paths).unwrap();
        let read: Vec<PathBuf> = read_file_urls()
            .unwrap()
            .into_iter()
            .map(|p| p.canonicalize().unwrap())
            .collect();
        let expected: Vec<PathBuf> = paths.iter().map(|p| p.canonicalize().unwrap()).collect();
        assert_eq!(read, expected);
        let _ = std::fs::remove_dir_all(dir);
    }
}
