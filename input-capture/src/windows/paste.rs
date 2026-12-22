//! Injected input (the Esc that withdraws a native drag, the owed button
//! release, the replayed Ctrl+V) and the clipboard file list.

use std::{
    os::windows::ffi::OsStrExt,
    path::{Path, PathBuf},
    time::Duration,
};

use windows::{
    Win32::{
        Foundation::{GlobalFree, HANDLE, HGLOBAL, HWND},
        System::{
            DataExchange::{CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData},
            Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalUnlock},
            Ole::CF_HDROP,
        },
        UI::{
            Input::KeyboardAndMouse::{
                GetAsyncKeyState, INPUT, INPUT_0, INPUT_KEYBOARD, INPUT_MOUSE, KEYBD_EVENT_FLAGS,
                KEYBDINPUT, KEYEVENTF_EXTENDEDKEY, KEYEVENTF_KEYUP, MAPVK_VK_TO_VSC,
                MOUSE_EVENT_FLAGS, MOUSEEVENTF_LEFTUP, MOUSEEVENTF_RIGHTUP, MOUSEINPUT,
                MapVirtualKeyW, SendInput, VIRTUAL_KEY,
            },
            WindowsAndMessaging::{
                CreateWindowExW, DestroyWindow, HWND_MESSAGE, WINDOW_EX_STYLE, WINDOW_STYLE,
            },
        },
    },
    core::w,
};

pub use crate::drag_logic::{CANCEL_TAG, PASTE_TAG};
use crate::drag_logic::{
    MODIFIER_KEYS, VK_CONTROL, VK_RBUTTON, build_dropfiles, escape_sequence, is_extended_key,
    paste_sequence,
};

/// Another program may hold the clipboard for a moment.
const CLIPBOARD_ATTEMPTS: u32 = 10;
const CLIPBOARD_RETRY: Duration = Duration::from_millis(20);

/// Whether the system considers `vk` down. Inside a low-level hook this is
/// the state before the event being delivered.
pub(super) fn key_down(vk: u16) -> bool {
    // SAFETY: takes a plain value and has no preconditions.
    let state = unsafe { GetAsyncKeyState(i32::from(vk)) };
    state as u16 & 0x8000 != 0
}

/// Withdraw the native drag of this computer. Must not be called from a hook
/// procedure: `SendInput` re-enters the hooks. `false` when it was not sent.
pub(crate) fn inject_cancel_escape() -> bool {
    let held: Vec<u16> = MODIFIER_KEYS
        .into_iter()
        .filter(|vk| key_down(*vk))
        .collect();
    send_keys(&escape_sequence(&held), CANCEL_TAG)
        .inspect_err(|e| log::warn!("could not withdraw the local drag: {e}"))
        .is_ok()
}

/// `SendInput` names physical buttons, as `GetAsyncKeyState` does.
fn button_up_flag(button: u16) -> MOUSE_EVENT_FLAGS {
    if button == VK_RBUTTON {
        MOUSEEVENTF_RIGHTUP
    } else {
        MOUSEEVENTF_LEFTUP
    }
}

/// Release the physical `button` (`VK_LBUTTON` or `VK_RBUTTON`). Must not be
/// called from a hook procedure either.
pub(super) fn inject_button_up(button: u16) -> Result<(), String> {
    send_inputs(&[INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 {
            mi: MOUSEINPUT {
                dwFlags: button_up_flag(button),
                dwExtraInfo: CANCEL_TAG,
                ..Default::default()
            },
        },
    }])
}

/// Send Ctrl+V to the focused program, tagged so that the capture hook does
/// not intercept it again.
pub fn post_paste_shortcut() -> Result<(), String> {
    send_keys(&paste_sequence(key_down(VK_CONTROL)), PASTE_TAG)
}

fn send_keys(keys: &[(u16, bool)], tag: usize) -> Result<(), String> {
    let inputs: Vec<INPUT> = keys
        .iter()
        .map(|&(vk, down)| {
            let mut flags = KEYBD_EVENT_FLAGS::default();
            if !down {
                flags |= KEYEVENTF_KEYUP;
            }
            if is_extended_key(vk) {
                flags |= KEYEVENTF_EXTENDEDKEY;
            }
            INPUT {
                r#type: INPUT_KEYBOARD,
                Anonymous: INPUT_0 {
                    ki: KEYBDINPUT {
                        wVk: VIRTUAL_KEY(vk),
                        // SAFETY: a table lookup without preconditions.
                        wScan: unsafe { MapVirtualKeyW(u32::from(vk), MAPVK_VK_TO_VSC) } as u16,
                        dwFlags: flags,
                        time: 0,
                        dwExtraInfo: tag,
                    },
                },
            }
        })
        .collect();
    send_inputs(&inputs)
}

fn send_inputs(inputs: &[INPUT]) -> Result<(), String> {
    // SAFETY: `inputs` are fully initialised events and the size is that of
    // one element.
    let sent = unsafe { SendInput(inputs, size_of::<INPUT>() as i32) } as usize;
    if sent == inputs.len() {
        Ok(())
    } else {
        Err(format!(
            "SendInput accepted {sent} of {} events: {}",
            inputs.len(),
            windows::core::Error::from_win32()
        ))
    }
}

/// A movable global block that is freed unless its ownership is given away.
struct GlobalBlock(HGLOBAL);

impl GlobalBlock {
    fn new(data: &[u8]) -> windows::core::Result<Self> {
        // SAFETY: plain allocation; failure is reported as an error.
        let block = Self(unsafe { GlobalAlloc(GMEM_MOVEABLE, data.len())? });
        // SAFETY: the handle was just allocated and is not shared yet.
        let target = unsafe { GlobalLock(block.0) };
        if target.is_null() {
            return Err(windows::core::Error::from_win32());
        }
        // SAFETY: `target` points at no less than `data.len()` bytes owned by
        // this block and stays valid until the unlock below.
        unsafe {
            std::ptr::copy_nonoverlapping(data.as_ptr(), target.cast::<u8>(), data.len());
            // Reports an error of 0 when the lock count reaches zero.
            let _ = GlobalUnlock(block.0);
        }
        Ok(block)
    }

    fn into_raw(self) -> HGLOBAL {
        let handle = self.0;
        std::mem::forget(self);
        handle
    }
}

impl Drop for GlobalBlock {
    fn drop(&mut self) {
        // SAFETY: still owned here; `into_raw` skips this.
        let _ = unsafe { GlobalFree(Some(self.0)) };
    }
}

/// Message-only window owning the clipboard while it is written:
/// `SetClipboardData` is documented to fail without an owner.
struct OwnerWindow(HWND);

impl OwnerWindow {
    fn new() -> windows::core::Result<Self> {
        // SAFETY: the system class "STATIC" always exists and a message-only
        // window needs no message loop for what is done with it here.
        let window = unsafe {
            CreateWindowExW(
                WINDOW_EX_STYLE::default(),
                w!("STATIC"),
                None,
                WINDOW_STYLE::default(),
                0,
                0,
                0,
                0,
                Some(HWND_MESSAGE),
                None,
                None,
                None,
            )?
        };
        Ok(Self(window))
    }
}

impl Drop for OwnerWindow {
    fn drop(&mut self) {
        // SAFETY: created by this thread and destroyed only here.
        let _ = unsafe { DestroyWindow(self.0) };
    }
}

/// The open clipboard; closed on drop.
struct Clipboard;

impl Clipboard {
    fn open(owner: &OwnerWindow) -> windows::core::Result<Self> {
        let mut attempt = 1;
        loop {
            // SAFETY: `owner` is a live window of this thread.
            match unsafe { OpenClipboard(Some(owner.0)) } {
                Ok(()) => return Ok(Self),
                Err(e) if attempt == CLIPBOARD_ATTEMPTS => return Err(e),
                Err(_) => std::thread::sleep(CLIPBOARD_RETRY),
            }
            attempt += 1;
        }
    }
}

impl Drop for Clipboard {
    fn drop(&mut self) {
        // SAFETY: only constructed after this thread opened the clipboard.
        let _ = unsafe { CloseClipboard() };
    }
}

/// `CF_HDROP` bytes for `paths`, which must all be absolute.
fn file_list_data(paths: &[PathBuf]) -> Result<Vec<u8>, String> {
    if paths.iter().any(|path| !path.is_absolute()) {
        return Err("a file for the clipboard has no absolute path".into());
    }
    let wide = |path: &PathBuf| Path::as_os_str(path).encode_wide().collect();
    build_dropfiles(&paths.iter().map(wide).collect::<Vec<Vec<u16>>>())
        .ok_or_else(|| "no usable file for the clipboard".into())
}

/// Replace the clipboard with `paths`, as copying them in Explorer would.
/// Waits up to 200 ms for another program to let go of the clipboard.
pub fn write_file_list(paths: &[PathBuf]) -> Result<(), String> {
    // Everything that can fail beforehand does so before the old contents
    // are discarded.
    let data = file_list_data(paths)?;
    let failed = |e: windows::core::Error| format!("clipboard: {e}");
    let block = GlobalBlock::new(&data).map_err(failed)?;
    let owner = OwnerWindow::new().map_err(failed)?;
    let _clipboard = Clipboard::open(&owner).map_err(failed)?;
    // SAFETY: this thread holds the clipboard open through `_clipboard`, and
    // `block` is an unlocked movable block holding a complete CF_HDROP.
    unsafe {
        EmptyClipboard().map_err(failed)?;
        SetClipboardData(u32::from(CF_HDROP.0), Some(HANDLE(block.0.0))).map_err(failed)?;
    }
    // The system owns the memory from here on.
    let _ = block.into_raw();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::drag_logic::{parse_dropfiles, primary_button_key};

    #[test]
    fn the_release_names_the_physical_button() {
        assert_eq!(
            button_up_flag(primary_button_key(false)),
            MOUSEEVENTF_LEFTUP
        );
        assert_eq!(
            button_up_flag(primary_button_key(true)),
            MOUSEEVENTF_RIGHTUP
        );
    }

    #[test]
    fn file_list_data_round_trips_through_the_parser() {
        let paths = [
            PathBuf::from(r"C:\资料\a b.txt"),
            PathBuf::from(r"\\?\C:\verbatim"),
        ];
        assert_eq!(
            parse_dropfiles(&file_list_data(&paths).unwrap()).unwrap(),
            [r"C:\资料\a b.txt", r"C:\verbatim"]
        );
        assert!(file_list_data(&[]).is_err());
        assert!(file_list_data(&["relative".into()]).is_err());
    }

    /// The parser must agree with the layout the `windows` crate declares.
    #[test]
    fn header_layout_matches_the_system_declaration() {
        use windows::Win32::UI::Shell::DROPFILES;
        let data = file_list_data(&[r"C:\a".into()]).unwrap();
        assert!(data.len() > size_of::<DROPFILES>());
        // SAFETY: DROPFILES is plain data and `data` is longer than it.
        let header: DROPFILES = unsafe { std::ptr::read_unaligned(data.as_ptr().cast()) };
        assert_eq!({ header.pFiles } as usize, size_of::<DROPFILES>());
        assert!({ header.fWide }.as_bool());
    }
}
