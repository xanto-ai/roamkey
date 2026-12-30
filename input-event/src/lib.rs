use std::fmt::{self, Display};

use serde::{Deserialize, Serialize};

pub mod display;
pub mod dummy_desktop;
pub mod error;
#[cfg(target_os = "macos")]
pub mod macos_display;
pub mod scancode;

/// 拖影只携带首项的显示名和类型，不持有可读取源文件的路径。
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DragPreview {
    pub name: String,
    pub folder: bool,
    pub count: u32,
}

/// Name of a [`DragPreview`] that has none. It goes over the network in this
/// form in every language: receivers put a word of their own language in its
/// place, versions before that show it as it is.
pub const UNNAMED: &str = "File";

/// What versions before [`UNNAMED`] send for the same purpose.
const UNNAMED_BEFORE: &str = "文件";

impl DragPreview {
    /// Something is dragged, but it is not known what.
    pub fn unnamed() -> Self {
        Self {
            name: UNNAMED.into(),
            folder: false,
            count: 1,
        }
    }

    /// Whether this is [`unnamed`](Self::unnamed), also from an older
    /// version. A real file with exactly that name can't be told apart.
    pub fn is_unnamed(&self) -> bool {
        self.count == 1 && !self.folder && [UNNAMED, UNNAMED_BEFORE].contains(&self.name.as_str())
    }

    pub fn valid(&self) -> bool {
        self.count > 0
            && !matches!(self.name.as_str(), "" | "." | "..")
            && self.name.len() <= 1024
            && !self.name.contains('/')
            && !self.name.contains(char::is_control)
    }
}

#[cfg(all(unix, feature = "libei", not(target_os = "macos")))]
mod libei;

// FIXME
pub const BTN_LEFT: u32 = 0x110;
pub const BTN_RIGHT: u32 = 0x111;
pub const BTN_MIDDLE: u32 = 0x112;
pub const BTN_BACK: u32 = 0x113;
pub const BTN_FORWARD: u32 = 0x114;

/// `CGEventField::EVENT_SOURCE_USER_DATA` marker used by RoamKey's
/// macOS keep-awake pulse. The capture event tap lets tagged events
/// reach WindowServer so they reset screen-saver idle, but never
/// forwards them to a peer. The hexadecimal bytes spell `ROAMKEY1`.
pub const MACOS_KEEP_AWAKE_EVENT_TAG: i64 = 0x524f_414d_4b45_5931;

/// `dwExtraInfo` written on every `SendInput` event RoamKey's Windows
/// emulation injects (the bytes spell `RKEMUL\0\0`). Capture uses it to
/// tell RoamKey's own injected input from the user's.
pub const WINDOWS_EMULATION_TAG: usize = 0x524B_454D_554C_0000;

/// Modifier family that may gate an outgoing edge crossing. Either physical
/// side satisfies the requirement; platform UIs label these as Control,
/// Alt/Option, Shift, and Super/Command/Windows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CrossingModifier {
    #[default]
    Control,
    Alt,
    Shift,
    Super,
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum PointerEvent {
    /// relative motion event
    Motion { time: u32, dx: f64, dy: f64 },
    /// mouse button event
    Button { time: u32, button: u32, state: u32 },
    /// axis event, scroll event for touchpads.
    ///
    /// `momentum` is `true` for the source OS's synthesised momentum-coast
    /// deltas (macOS keeps emitting these after the finger lifts). A sink that
    /// doesn't replay OS momentum for injected scroll (everything but a macOS
    /// sink) drops them, so a forwarded macOS coast doesn't pin a cohort app's
    /// gap-inference kinetic scroll. Always `false` off macOS sources.
    Axis {
        time: u32,
        axis: u8,
        value: f64,
        momentum: bool,
    },
    /// discrete axis event, scroll event for mice - 120 = one scroll tick
    AxisDiscrete120 { axis: u8, value: i32 },
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum KeyboardEvent {
    /// a key press / release event
    Key { time: u32, key: u32, state: u8 },
    /// modifiers changed state
    Modifiers {
        depressed: u32,
        latched: u32,
        locked: u32,
        group: u32,
    },
}

#[derive(Debug, PartialEq, Clone)]
pub struct ClipboardImage {
    /// Width in pixels.
    pub width: usize,
    /// Height in pixels.
    pub height: usize,
    /// Unpremultiplied RGBA pixels, four bytes per pixel, row-major.
    pub rgba: Vec<u8>,
}

#[derive(Debug, PartialEq, Clone)]
pub enum ClipboardEvent {
    /// text content from clipboard
    Text(String),
    /// Image content from the clipboard, normalized to RGBA pixels.
    Image(ClipboardImage),
    /// Local file-system entries copied to the clipboard (e.g. a Finder
    /// copy). Local-only: the service turns them into a wire file offer.
    Files(Vec<std::path::PathBuf>),
}

#[derive(PartialEq, Debug, Clone)]
pub enum Event {
    /// pointer event (motion / button / axis)
    Pointer(PointerEvent),
    /// keyboard events (key / modifiers)
    Keyboard(KeyboardEvent),
    /// clipboard events (cross-peer clipboard sync)
    Clipboard(ClipboardEvent),
}

impl Display for PointerEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PointerEvent::Motion { time: _, dx, dy } => write!(f, "motion({dx},{dy})"),
            PointerEvent::Button {
                time: _,
                button,
                state,
            } => {
                let str = match *button {
                    BTN_LEFT => Some("left"),
                    BTN_RIGHT => Some("right"),
                    BTN_MIDDLE => Some("middle"),
                    BTN_FORWARD => Some("forward"),
                    BTN_BACK => Some("back"),
                    _ => None,
                };
                if let Some(button) = str {
                    write!(f, "button({button}, {state})")
                } else {
                    write!(f, "button({button}, {state}")
                }
            }
            PointerEvent::Axis {
                axis,
                value,
                momentum,
                ..
            } => write!(
                f,
                "scroll({axis}, {value}{})",
                if *momentum { ", momentum" } else { "" }
            ),
            PointerEvent::AxisDiscrete120 { axis, value } => {
                write!(f, "scroll-120 ({axis}, {value})")
            }
        }
    }
}

impl Display for KeyboardEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            KeyboardEvent::Key {
                time: _,
                key,
                state,
            } => {
                let scan = scancode::Linux::try_from(*key);
                if let Ok(scan) = scan {
                    write!(f, "key({scan:?}, {state})")
                } else {
                    write!(f, "key({key}, {state})")
                }
            }
            KeyboardEvent::Modifiers {
                depressed: mods_depressed,
                latched: mods_latched,
                locked: mods_locked,
                group,
            } => write!(
                f,
                "modifiers({mods_depressed},{mods_latched},{mods_locked},{group})"
            ),
        }
    }
}

impl Display for ClipboardEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            // Only the size: this ends up in logs.
            ClipboardEvent::Text(text) => write!(f, "clipboard(text: {} bytes)", text.len()),
            ClipboardEvent::Image(image) => write!(
                f,
                "clipboard(image: {}x{}, {} bytes)",
                image.width,
                image.height,
                image.rgba.len()
            ),
            ClipboardEvent::Files(paths) => write!(f, "clipboard(files: {})", paths.len()),
        }
    }
}

impl Display for Event {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Event::Pointer(p) => write!(f, "{p}"),
            Event::Keyboard(k) => write!(f, "{k}"),
            Event::Clipboard(c) => write!(f, "{c}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// This text ends up in logs, so it must not show what was copied. It used
    /// to be cut at byte 50, which panicked inside a multi-byte character.
    #[test]
    fn clipboard_display_shows_only_the_size() {
        let text = "示例文字".repeat(10);
        let event = Event::Clipboard(ClipboardEvent::Text(text));
        assert_eq!(event.to_string(), "clipboard(text: 120 bytes)");
    }

    #[test]
    fn a_drag_without_a_name_is_recognized() {
        let image = |name: &str, folder, count| DragPreview {
            name: name.into(),
            folder,
            count,
        };
        assert!(DragPreview::unnamed().valid());
        assert!(DragPreview::unnamed().is_unnamed());
        // Sent by versions before `UNNAMED`.
        assert!(image("文件", false, 1).is_unnamed());
        assert!(!image("File", true, 1).is_unnamed());
        assert!(!image("File", false, 2).is_unnamed());
        assert!(!image("File.txt", false, 1).is_unnamed());
    }
}
