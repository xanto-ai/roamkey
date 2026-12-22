//! macOS side of file drops: Finder folders, `renamex_np`, and AppKit
//! drags started by a helper process.
use super::*;
use std::{ffi::CString, os::unix::ffi::OsStrExt};

unsafe extern "C" {
    fn mh_drag_preview(name: *const libc::c_char, folder: bool, count: u32);
    fn mh_input_epoch() -> u32;
    fn mh_drop_target(x: f64, y: f64, pid: *mut i32, window: *mut i64) -> *mut libc::c_char;
    fn mh_native_drop(path: *const libc::c_char, x: f64, y: f64, pid: i32, window: i64) -> i32;
}

/// Where and when the button was released.
pub(super) struct DropPoint {
    x: f64,
    y: f64,
    input_epoch: u32,
}

/// Window to hand the files to.
pub(crate) struct AppTarget {
    x: f64,
    y: f64,
    pid: i32,
    window: i64,
    input_epoch: u32,
}

/// `None` if the cursor position can't be read.
pub(super) fn drop_point(local_point: Option<(f64, f64)>) -> Option<DropPoint> {
    use core_graphics::{
        event::CGEvent,
        event_source::{CGEventSource, CGEventSourceStateID},
    };
    let (x, y) = local_point.or_else(|| {
        let point = CGEventSource::new(CGEventSourceStateID::CombinedSessionState)
            .and_then(CGEvent::new)
            .ok()?
            .location();
        Some((point.x, point.y))
    })?;
    let input_epoch = unsafe { mh_input_epoch() };
    Some(DropPoint { x, y, input_epoch })
}

pub(super) async fn resolve_target(point: DropPoint) -> io::Result<Target> {
    tokio::task::spawn_blocking(move || target(point)).await?
}

fn target(DropPoint { x, y, input_epoch }: DropPoint) -> io::Result<Target> {
    let mut pid = 0;
    let mut window = 0;
    // 两个输出指针仅在调用期间使用，非空路径是 strdup 的结果。
    let path = unsafe { mh_drop_target(x, y, &mut pid, &mut window) };
    if !path.is_null() {
        let raw = path;
        let path = unsafe { std::ffi::CStr::from_ptr(raw) };
        let path = PathBuf::from(std::ffi::OsStr::from_bytes(path.to_bytes()));
        unsafe { libc::free(raw.cast()) };
        if path.is_absolute() && path.is_dir() {
            return Ok(Target::Folder(path));
        }
    }
    if pid > 0 && window > 0 {
        return Ok(Target::App(AppTarget {
            x,
            y,
            pid,
            window,
            input_epoch,
        }));
    }
    Err(io::Error::other(
        "cannot tell which window the files were dropped on",
    ))
}

/// This executable in helper mode, killed with its handle.
pub(super) fn helper_command() -> io::Result<tokio::process::Command> {
    let mut command = tokio::process::Command::new(std::env::current_exe()?);
    command.arg("--roamkey-native-drop").kill_on_drop(true);
    Ok(command)
}

/// Drop the files staged in `dir` on `app`. The error says whether the user
/// was shown the files, which then have to stay ([`failure::files_kept`]).
pub(super) async fn deliver(app: AppTarget, dir: &Path, roots: &[PathBuf]) -> io::Result<()> {
    let status = helper_command()?
        .arg(dir)
        .args([
            app.x.to_string(),
            app.y.to_string(),
            app.pid.to_string(),
            app.window.to_string(),
            app.input_epoch.to_string(),
        ])
        .status()
        .await?;
    if status.code() == Some(3) {
        // 应用拒收后只展示本机副本。聊天软件可能已经处理了文件，不自动重发。
        let shown = tokio::process::Command::new("/usr/bin/open")
            .arg("-R")
            .args(roots)
            .status()
            .await?;
        if !shown.success() {
            return Err(io::Error::other(
                "the app did not take the files, and Finder could not show them",
            ));
        }
        log::warn!(
            "the app did not confirm receiving the files; showing {} items in Finder",
            roots.len()
        );
        return Err(failure::error(Reason::NotAccepted));
    }
    if !status.success() {
        // The files are deleted: the user has moved on, so don't open Finder.
        let Some((reason, why)) = status.code().and_then(not_dropped) else {
            return Err(io::Error::other("cannot start the native file drop"));
        };
        log::warn!("nothing was put into the app: {why}");
        return Err(failure::discarded(reason));
    }
    Ok(())
}

/// The leading dot hides it already.
pub(super) fn hide_staging(_: &Path) {}

pub(super) fn keep_staging(_: &Path) {}

pub(super) fn remove_staging(dir: &Path, _patient: bool) {
    let _ = std::fs::remove_dir_all(dir);
}

/// Why the helper, which exited with `code`, did not hand over the files.
fn not_dropped(code: i32) -> Option<(Reason, &'static str)> {
    Some(match code {
        2 => (
            Reason::InputChanged,
            "another mouse button press was going on",
        ),
        4 => (
            Reason::InputChanged,
            "the window or folder at the drop position changed",
        ),
        5 => (
            Reason::NotAccepted,
            "the app did not confirm the drop in time",
        ),
        6 => (
            Reason::InputChanged,
            "a click, key press or scroll happened during the transfer",
        ),
        7 => (
            Reason::MovedAway,
            "the app did not take the files and the cursor had left the drop position",
        ),
        _ => return None,
    })
}

/// 使用原子排他重命名，避免同名文件被覆盖，包括两个同时到达的拖拽。
pub(super) fn publish(path: &Path, dir: &Path) -> io::Result<PathBuf> {
    let name = path
        .file_name()
        .ok_or_else(|| io::Error::other("invalid file name"))?;
    let src = CString::new(path.as_os_str().as_bytes())?;
    for index in 0..1000 {
        let dest = if index == 0 {
            dir.join(name)
        } else {
            let mut base = path.file_stem().unwrap_or(name).to_os_string();
            base.push(format!(" ({index})"));
            if let Some(ext) = path.extension() {
                base.push(".");
                base.push(ext);
            }
            dir.join(base)
        };
        let to = CString::new(dest.as_os_str().as_bytes())?;
        // 源目录和落点在同一卷上，两个 C 字符串在系统调用期间有效。
        if unsafe { libc::renamex_np(src.as_ptr(), to.as_ptr(), libc::RENAME_EXCL) } == 0 {
            return Ok(dest);
        }
        let err = io::Error::last_os_error();
        if err.kind() != io::ErrorKind::AlreadyExists {
            return Err(err);
        }
    }
    Err(io::Error::other("too many files with the same name"))
}

/// AppKit 拖拽会话需要独立的主线程事件循环，不能占用守护进程的 Tokio 线程。
pub(super) fn native_drop() -> i32 {
    let mut args = std::env::args_os().skip(2);
    let Some(dir) = args.next().map(PathBuf::from) else {
        return 1;
    };
    if dir == Path::new("--preview") {
        use std::io::Read;
        let mut data = String::new();
        if std::io::stdin()
            .take(1050)
            .read_to_string(&mut data)
            .is_err()
        {
            return 1;
        }
        let mut lines = data.splitn(3, '\n');
        let image = DragPreview {
            count: lines.next().and_then(|s| s.parse().ok()).unwrap_or(0),
            folder: lines.next() == Some("1"),
            name: lines.next().unwrap_or_default().into(),
        };
        if !image.valid() {
            return 1;
        }
        let Ok(name) = CString::new(image.name) else {
            return 1;
        };
        unsafe { mh_drag_preview(name.as_ptr(), image.folder, image.count) };
        return 0;
    }
    if drops_root().is_none_or(|root| dir.parent() != Some(root.as_path())) {
        return 1;
    }
    let Ok(path) = CString::new(dir.as_os_str().as_bytes()) else {
        return 1;
    };
    let mut value = || args.next().and_then(|a| a.into_string().ok());
    let (Some(x), Some(y), Some(pid), Some(window)) = (
        value().and_then(|v| v.parse().ok()),
        value().and_then(|v| v.parse().ok()),
        value().and_then(|v| v.parse().ok()),
        value().and_then(|v| v.parse().ok()),
    ) else {
        return 1;
    };
    if let Some(epoch) = value() {
        if epoch.parse::<u32>().ok() != Some(unsafe { mh_input_epoch() }) {
            return 6;
        }
    }
    unsafe { mh_native_drop(path.as_ptr(), x, y, pid, window) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drops_whose_files_are_deleted_do_not_claim_they_were_saved() {
        for code in [2, 4, 5, 6, 7] {
            let e = failure::discarded(not_dropped(code).unwrap().0);
            assert!(!failure::files_kept(&e));
            let text = failure::failure_text(&e, "mac", &Subject::Count(3), Language::En);
            assert!(text.contains("into the app"), "{text}");
            assert!(!text.contains("saved"), "{text}");
        }
        // 1: could not start. 3 is handled before.
        assert!(not_dropped(1).is_none() && not_dropped(3).is_none());
    }
}
