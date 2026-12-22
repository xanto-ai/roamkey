//! Where a release at a screen position puts files (research R04).

use std::path::{Path, PathBuf};

use windows::Win32::Foundation::{HANDLE, HWND, POINT};
use windows::Win32::Security::{
    GetSidSubAuthority, GetSidSubAuthorityCount, GetTokenInformation, TOKEN_MANDATORY_LABEL,
    TOKEN_QUERY, TokenIntegrityLevel,
};
use windows::Win32::System::Com::{
    CLSCTX_ALL, CoCreateInstance, CoTaskMemFree, IDispatch, IServiceProvider,
};
use windows::Win32::System::RemoteDesktop::{
    WTS_CURRENT_SESSION, WTS_SESSIONSTATE_LOCK, WTSFreeMemory, WTSINFOEXW,
    WTSQuerySessionInformationW, WTSSessionInfoEx,
};
use windows::Win32::System::StationsAndDesktops::{
    DESKTOP_CONTROL_FLAGS, DESKTOP_READOBJECTS, GetUserObjectInformationW, OpenInputDesktop,
    UOI_NAME,
};
use windows::Win32::System::Threading::{
    GetCurrentProcess, OpenProcess, OpenProcessToken, PROCESS_NAME_WIN32,
    PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::Shell::Common::ITEMIDLIST;
use windows::Win32::UI::Shell::{
    FOLDERID_Desktop, IFolderView, IPersistFolder2, IShellBrowser, IShellWindows, KF_FLAG_DEFAULT,
    SHGetKnownFolderPath, SHGetPathFromIDListW, SID_STopLevelBrowser, ShellWindows,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GA_PARENT, GA_ROOT, GetAncestor, GetClassNameW, GetCursorPos, GetForegroundWindow,
    GetWindowThreadProcessId, WindowFromPoint,
};
use windows::core::{Interface, Owned, PWSTR};

use super::super::helper_proto::rules::{
    WindowKind, classify_class, is_higher_integrity, pick_tab,
};
use super::super::helper_proto::{HelperTarget, NoDropReason};

/// Container of one Explorer tab (Windows 11).
const TAB_CLASS: &str = "ShellTabWindowClass";

/// The situation at the release, to compare with before delivering.
/// Window handles are kept as numbers: they are only compared.
#[derive(Clone, Copy, Debug)]
pub(super) struct Baseline {
    pub(super) window: isize,
    pub(super) pid: u32,
    pub(super) foreground: isize,
    pub(super) point: (i32, i32),
}

/// `point` in physical pixels, else the current pointer. The baseline is
/// only there for an app. Needs COM; may take as long as Explorer likes.
pub(super) fn resolve(point: Option<(i32, i32)>) -> (HelperTarget, Option<Baseline>) {
    let none = |why| (HelperTarget::NoDrop(why), None);
    // First: what is in front may change while we look.
    let foreground = foreground_window();
    if is_locked() {
        return none(NoDropReason::Locked);
    }
    let Some(point) = point.or_else(pointer) else {
        return none(NoDropReason::Unknown);
    };
    let Some(hit) = Hit::at(point) else {
        return none(NoDropReason::Unknown);
    };
    match classify_class(&class_of(hit.root), is_own_process(hit.pid)) {
        WindowKind::Desktop => match desktop_folder() {
            Some(dir) => (HelperTarget::Folder(dir), None),
            None => none(NoDropReason::Virtual),
        },
        WindowKind::Explorer => match explorer_folder(&hit) {
            Ok(dir) => (HelperTarget::Folder(dir), None),
            Err(why) => none(why),
        },
        WindowKind::Taskbar => none(NoDropReason::Taskbar),
        WindowKind::Shell => none(NoDropReason::Shell),
        WindowKind::Own => none(NoDropReason::Own),
        WindowKind::Unknown => none(NoDropReason::Unknown),
        WindowKind::App => {
            let base = Baseline {
                window: hit.root.0 as isize,
                pid: hit.pid,
                foreground,
                point,
            };
            let target = HelperTarget::App {
                hwnd: base.window,
                pid: base.pid,
                elevated: is_elevated(hit.pid),
            };
            (target, Some(base))
        }
    }
}

pub(super) fn foreground_window() -> isize {
    // SAFETY: no arguments; the handle is only used as a number.
    unsafe { GetForegroundWindow() }.0 as isize
}

/// `None` while another desktop (lock screen, UAC) has the input.
pub(super) fn pointer() -> Option<(i32, i32)> {
    let mut p = POINT::default();
    // SAFETY: `p` is a live local.
    unsafe { GetCursorPos(&mut p).ok()? };
    Some((p.x, p.y))
}

/// Top-level window and process at `point`, for the check before delivery.
pub(super) fn window_at(point: (i32, i32)) -> Option<(isize, u32)> {
    Hit::at(point).map(|hit| (hit.root.0 as isize, hit.pid))
}

struct Hit {
    window: HWND,
    root: HWND,
    pid: u32,
}

impl Hit {
    /// Skips layered transparent windows, i.e. our drag image.
    fn at(point: (i32, i32)) -> Option<Self> {
        let point = POINT {
            x: point.0,
            y: point.1,
        };
        let mut pid = 0;
        // SAFETY: stale window handles are allowed here, the calls fail on
        // them. `pid` is a live local.
        unsafe {
            let window = WindowFromPoint(point);
            if window.is_invalid() {
                return None;
            }
            let root = GetAncestor(window, GA_ROOT);
            if root.is_invalid() || GetWindowThreadProcessId(root, Some(&mut pid)) == 0 {
                return None;
            }
            (pid != 0).then_some(Self { window, root, pid })
        }
    }

    /// The hit window and its parents up to the top-level window.
    fn chain(&self) -> Vec<HWND> {
        let mut chain = vec![self.window];
        let mut at = self.window;
        // Bounded: windows may be reparented while we walk.
        while at != self.root && chain.len() < 64 {
            // SAFETY: fails with null on a stale handle.
            at = unsafe { GetAncestor(at, GA_PARENT) };
            if at.is_invalid() {
                break;
            }
            chain.push(at);
        }
        chain
    }
}

fn class_of(window: HWND) -> String {
    let mut buf = [0u16; 257];
    // SAFETY: the length is that of `buf`; returns 0 on a stale handle.
    let len = unsafe { GetClassNameW(window, &mut buf) };
    String::from_utf16_lossy(&buf[..usize::try_from(len).unwrap_or(0)])
}

// --------------------------------------------------------------- lock screen

/// Locked, or the secure desktop is showing.
fn is_locked() -> bool {
    !input_desktop_is_default() || session_is_locked()
}

fn input_desktop_is_default() -> bool {
    let mut name = [0u16; 64];
    // SAFETY: the desktop handle is owned here; the buffer size is given in
    // bytes and leaves the last element as terminator.
    unsafe {
        let Ok(desktop) = OpenInputDesktop(DESKTOP_CONTROL_FLAGS(0), false, DESKTOP_READOBJECTS)
        else {
            return false; // not ours: Winlogon's
        };
        let desktop = Owned::new(desktop);
        let size = (size_of_val(&name) - size_of::<u16>()) as u32;
        let read = GetUserObjectInformationW(
            HANDLE(desktop.0),
            UOI_NAME,
            Some(name.as_mut_ptr().cast()),
            size,
            None,
        );
        if read.is_err() {
            return false;
        }
    }
    let len = name.iter().position(|c| *c == 0).unwrap_or(name.len());
    String::from_utf16_lossy(&name[..len]).eq_ignore_ascii_case("Default")
}

/// The lock screen picture shows before the input desktop changes. If this
/// cannot be read, the desktop check has to do.
fn session_is_locked() -> bool {
    let mut data = PWSTR::null();
    let mut len = 0;
    // SAFETY: on success `data` points to `len` bytes that are freed below.
    // They are read unaligned after checking the size and the level, which
    // selects the union member.
    unsafe {
        if WTSQuerySessionInformationW(
            None,
            WTS_CURRENT_SESSION,
            WTSSessionInfoEx,
            &mut data,
            &mut len,
        )
        .is_err()
            || data.is_null()
        {
            return false;
        }
        let locked = len as usize >= size_of::<WTSINFOEXW>() && {
            let info = data.0.cast::<WTSINFOEXW>().read_unaligned();
            info.Level == 1
                && info.Data.WTSInfoExLevel1.SessionFlags as u32 == WTS_SESSIONSTATE_LOCK
        };
        WTSFreeMemory(data.0.cast());
        locked
    }
}

// ------------------------------------------------------------------- process

fn open_process(pid: u32) -> Option<Owned<HANDLE>> {
    // SAFETY: a successful call returns a handle that we own.
    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        Some(Owned::new(handle))
    }
}

/// Any RoamKey process: settings window, background process or helper. They
/// are all this executable.
fn is_own_process(pid: u32) -> bool {
    if pid == std::process::id() {
        return true;
    }
    match (image_path(pid), image_path(std::process::id())) {
        (Some(a), Some(b)) => a.to_lowercase() == b.to_lowercase(),
        _ => false,
    }
}

fn image_path(pid: u32) -> Option<String> {
    let process = open_process(pid)?;
    let mut buf = vec![0u16; 32 * 1024];
    let mut len = buf.len() as u32;
    // SAFETY: `len` is the capacity of `buf` and receives the used length.
    unsafe {
        QueryFullProcessImageNameW(
            *process,
            PROCESS_NAME_WIN32,
            PWSTR(buf.as_mut_ptr()),
            &mut len,
        )
        .ok()?
    };
    Some(String::from_utf16_lossy(buf.get(..len as usize)?))
}

/// Windows blocks drag messages from lower to higher integrity.
fn is_elevated(pid: u32) -> bool {
    // SAFETY: pseudo handle, never closed.
    let own = integrity(unsafe { GetCurrentProcess() });
    let target = open_process(pid).and_then(|process| integrity(*process));
    is_higher_integrity(own, target)
}

fn integrity(process: HANDLE) -> Option<u32> {
    let mut token = HANDLE::default();
    // `u64` for the alignment of the pointer inside.
    let mut buf = [0u64; 32];
    let mut len = 0;
    // SAFETY: the caller keeps `process` open and the token is owned here.
    // On success `buf` starts with a TOKEN_MANDATORY_LABEL whose SID lies in
    // `buf` as well; its last sub-authority exists because the count is
    // checked.
    unsafe {
        OpenProcessToken(process, TOKEN_QUERY, &mut token).ok()?;
        let token = Owned::new(token);
        GetTokenInformation(
            *token,
            TokenIntegrityLevel,
            Some(buf.as_mut_ptr().cast()),
            size_of_val(&buf) as u32,
            &mut len,
        )
        .ok()?;
        let sid = (*buf.as_ptr().cast::<TOKEN_MANDATORY_LABEL>()).Label.Sid;
        let count = *GetSidSubAuthorityCount(sid);
        let last = u32::from(count).checked_sub(1)?;
        Some(*GetSidSubAuthority(sid, last))
    }
}

// ------------------------------------------------------------------- folders

/// Memory a shell function returned.
pub(super) struct CoMem<T>(pub(super) *mut T);

impl<T> Drop for CoMem<T> {
    fn drop(&mut self) {
        // SAFETY: only wraps pointers whose documentation says to free them
        // this way; null is allowed.
        unsafe { CoTaskMemFree(Some(self.0.cast_const().cast())) };
    }
}

fn desktop_folder() -> Option<PathBuf> {
    // SAFETY: on success a NUL-terminated string that we free.
    let path = unsafe {
        let raw = SHGetKnownFolderPath(&FOLDERID_Desktop, KF_FLAG_DEFAULT, None).ok()?;
        let raw = CoMem(raw.0);
        PWSTR(raw.0).to_string().ok()?
    };
    usable_folder(PathBuf::from(path))
}

/// Archives browsed like folders have a path, but it is a file.
fn usable_folder(path: PathBuf) -> Option<PathBuf> {
    (path.is_absolute() && path.is_dir()).then_some(path)
}

/// `Virtual`: the view shows something that is no folder on disk.
/// `Unknown`: it is not certain which view was meant, or Explorer did not
/// answer.
fn explorer_folder(hit: &Hit) -> Result<PathBuf, NoDropReason> {
    let unknown = |_| NoDropReason::Unknown;
    // SAFETY: COM is initialized on this thread (see `Ole`); the interfaces
    // stay on it and are released before it ends.
    let windows: IShellWindows =
        unsafe { CoCreateInstance(&ShellWindows, None, CLSCTX_ALL) }.map_err(unknown)?;
    // SAFETY: as above.
    let count = unsafe { windows.Count() }.map_err(unknown)?;

    let mut browsers = Vec::new();
    let mut unreadable = 0;
    for i in 0..count {
        // SAFETY: as above; the VARIANT lives during the call.
        match unsafe { windows.Item(&VARIANT::from(i)) } {
            // S_OK without an object: closed in the meantime.
            Err(e) if e.code().is_ok() => {}
            Err(_) => unreadable += 1,
            Ok(item) => match browser_of(&item) {
                Ok((browser, window)) => {
                    // SAFETY: fails with null on a stale handle.
                    if unsafe { GetAncestor(window, GA_ROOT) } == hit.root {
                        browsers.push((browser, window.0 as isize));
                    }
                }
                Err(_) => unreadable += 1,
            },
        }
    }

    let chain = hit.chain();
    let tab = chain
        .iter()
        .find(|w| class_of(**w) == TAB_CLASS)
        .map(|w| w.0 as isize);
    let chain: Vec<isize> = chain.iter().map(|w| w.0 as isize).collect();
    let views: Vec<isize> = browsers.iter().map(|(_, w)| *w).collect();
    let picked = pick_tab(hit.root.0 as isize, &chain, tab, &views, unreadable)
        .ok_or(NoDropReason::Unknown)?;
    folder_of(&browsers[picked].0)?.ok_or(NoDropReason::Virtual)
}

fn browser_of(item: &IDispatch) -> windows::core::Result<(IShellBrowser, HWND)> {
    // SAFETY: called with COM initialized, on the thread that owns `item`.
    unsafe {
        let browser: IShellBrowser = item
            .cast::<IServiceProvider>()?
            .QueryService(&SID_STopLevelBrowser)?;
        let window = browser.GetWindow()?;
        Ok((browser, window))
    }
}

/// `Ok(None)` for places without a path.
fn folder_of(browser: &IShellBrowser) -> Result<Option<PathBuf>, NoDropReason> {
    // SAFETY: as in `browser_of`. `GetCurFolder` returns an ID list that we
    // free.
    let id = unsafe {
        browser
            .QueryActiveShellView()
            .and_then(|view| view.cast::<IFolderView>())
            .and_then(|view| view.GetFolder::<IPersistFolder2>())
            .and_then(|folder| folder.GetCurFolder())
    }
    .map_err(|_| NoDropReason::Unknown)?;
    Ok(path_of(&CoMem(id)).and_then(usable_folder))
}

fn path_of(id: &CoMem<ITEMIDLIST>) -> Option<PathBuf> {
    let mut buf = [0u16; 260];
    // SAFETY: `id` is a valid absolute ID list, `buf` has the size the
    // function demands.
    if id.0.is_null() || !unsafe { SHGetPathFromIDListW(id.0, &mut buf) }.as_bool() {
        return None;
    }
    let len = buf.iter().position(|c| *c == 0)?;
    let text = String::from_utf16(&buf[..len]).ok()?;
    (!text.is_empty()).then(|| Path::new(&text).to_path_buf())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn own_process_is_recognized_and_not_elevated() {
        let pid = std::process::id();
        assert!(is_own_process(pid));
        assert!(!is_elevated(pid));
        let exe = std::env::current_exe().unwrap();
        assert_eq!(
            image_path(pid).unwrap().to_lowercase(),
            exe.to_str().unwrap().to_lowercase()
        );
    }

    #[test]
    fn a_process_that_cannot_be_read_counts_as_elevated() {
        // 0 is the idle process, which nobody may open.
        assert!(is_elevated(0));
        assert!(!is_own_process(0));
    }

    #[test]
    fn archives_are_not_folders() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("a.zip");
        std::fs::write(&file, b"").unwrap();
        assert_eq!(usable_folder(file), None);
        assert_eq!(
            usable_folder(dir.path().to_path_buf()).as_deref(),
            Some(dir.path())
        );
        assert_eq!(usable_folder(PathBuf::from("relative")), None);
    }
}
