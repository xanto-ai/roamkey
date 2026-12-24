//! macOS side of file drops: Finder folders, and AppKit drags started by a
//! helper process. The entry point of all helper processes is here too
//! (contracts 9.2).
use super::pending::{remove_staging_dir, shared as pending};
use super::*;
pub(super) use crate::file_transfer::place::put_into;
use crate::file_transfer::{place, transfers::Control};
use objc2::rc::autoreleasepool;
use objc2_app_kit::NSRunningApplication;
use std::{ffi::CString, os::unix::ffi::OsStrExt, process::Stdio};
use tokio::process::Command;

/// A drop target has 4 seconds to answer; the rest is for starting the
/// helper process.
const FINDER_LIMIT: Duration = Duration::from_secs(8);
/// Deleting can coincide with the last file operation of a cancelled
/// transfer.
const REMOVE_ATTEMPTS: u32 = 5;
const REMOVE_INTERVAL: Duration = Duration::from_millis(100);

unsafe extern "C" {
    fn mh_drag_preview(name: *const libc::c_char, folder: bool, count: u32);
    fn mh_input_epoch() -> u32;
    fn mh_drop_target(x: f64, y: f64, pid: *mut i32, window: *mut i64) -> *mut libc::c_char;
    fn mh_native_drop(path: *const libc::c_char, x: f64, y: f64, pid: i32, window: i64) -> i32;
    fn mh_finder_drop(x: f64, y: f64, pid: i32, window: i64, dir: *mut *mut libc::c_char) -> i32;
    fn mh_finder_paste_folder(asking: extern "C" fn(), dir: *mut *mut libc::c_char) -> i32;
    fn mh_transfer_window() -> i32;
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

enum Found {
    Folder(PathBuf),
    /// Only Finder knows the folder. The desktop is window 0.
    Finder {
        x: f64,
        y: f64,
        pid: i32,
        window: i64,
    },
    App(AppTarget),
    Nothing,
}

/// Also returns the name of what was found for the L11 log.
pub(super) async fn resolve_target(
    point: DropPoint,
    control: &Control,
) -> (io::Result<Target>, &'static str) {
    let found = tokio::task::spawn_blocking(move || look_up(point)).await;
    match found {
        Ok(Found::Folder(dir)) => (Ok(Target::Folder(dir)), "folder"),
        Ok(Found::App(app)) => (Ok(Target::App(app)), "app"),
        Ok(Found::Finder { x, y, pid, window }) => {
            let asked = control.unless_cancelled(ask_finder(x, y, pid, window));
            match asked.await {
                Ok(dir) => (Ok(Target::Folder(dir)), "finder"),
                Err(e) => {
                    log::warn!("Finder does not take the files there: {e}");
                    (Ok(Target::Unsupported(Reason::CannotDropHere)), "none")
                }
            }
        }
        Ok(Found::Nothing) => {
            let e = "cannot tell which window the files were dropped on";
            (Err(io::Error::other(e)), "none")
        }
        Err(e) => (Err(e.into()), "none"),
    }
}

/// The folder at the drop position, by dropping a promise there.
async fn ask_finder(x: f64, y: f64, pid: i32, window: i64) -> io::Result<PathBuf> {
    let mut attempts = 3;
    loop {
        let output = helper_command()?
            .arg("--finder-drop")
            .args([x.to_string(), y.to_string()])
            .args([pid.to_string(), window.to_string()])
            .stdin(Stdio::null())
            .stderr(Stdio::inherit())
            .output();
        let output = tokio::time::timeout(FINDER_LIMIT, output)
            .await
            .map_err(|_| io::Error::other("no answer"))??;
        attempts -= 1;
        match output.status.code() {
            Some(0) => {
                return folder_from(&output.stdout).ok_or_else(|| io::Error::other("no folder"));
            }
            // The button has only just been released.
            Some(2) if attempts > 0 => tokio::time::sleep(Duration::from_millis(100)).await,
            code => return Err(io::Error::other(format!("exit code {code:?}"))),
        }
    }
}

/// A usable folder from the raw bytes a helper printed.
pub(in crate::file_transfer) fn folder_from(path: &[u8]) -> Option<PathBuf> {
    let path = Path::new(std::ffi::OsStr::from_bytes(path));
    (path.is_absolute() && path.is_dir()).then(|| path.to_owned())
}

fn is_finder(pid: i32) -> bool {
    autoreleasepool(|_| {
        NSRunningApplication::runningApplicationWithProcessIdentifier(pid)
            .and_then(|app| app.bundleIdentifier())
            .is_some_and(|id| id.to_string() == "com.apple.finder")
    })
}

fn look_up(DropPoint { x, y, input_epoch }: DropPoint) -> Found {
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
            return Found::Folder(path);
        }
    }
    if pid > 0 && window >= 0 && is_finder(pid) {
        return Found::Finder { x, y, pid, window };
    }
    if pid > 0 && window > 0 {
        return Found::App(AppTarget {
            x,
            y,
            pid,
            window,
            input_epoch,
        });
    }
    Found::Nothing
}

/// This executable in helper mode, killed with its handle.
pub(super) fn helper_command() -> io::Result<Command> {
    let mut command = Command::new(std::env::current_exe()?);
    command.arg("--roamkey-native-drop").kill_on_drop(true);
    Ok(command)
}

/// Asks Finder where pasted files go.
pub(in crate::file_transfer) fn finder_paste_command() -> io::Result<Command> {
    let mut command = helper_command()?;
    command.arg("--finder-paste");
    Ok(command)
}

/// Shows the transfers.
pub(in crate::file_transfer) fn window_command() -> io::Result<Command> {
    let mut command = helper_command()?;
    command.arg("--transfers");
    Ok(command)
}

/// Drop the files staged in `dir` on `app`. On failure they stay in the
/// receive folder ([`failure::files_kept`]).
pub(super) async fn deliver(app: AppTarget, dir: &Path, roots: &[PathBuf]) -> io::Result<()> {
    let status = async {
        helper_command()?
            .arg(dir)
            .args([app.x.to_string(), app.y.to_string()])
            .args([app.pid.to_string(), app.window.to_string()])
            .arg(app.input_epoch.to_string())
            .status()
            .await
    };
    let code = match status.await {
        Ok(status) if status.success() => return Ok(()),
        Ok(status) => status.code(),
        Err(e) => {
            log::warn!("cannot start the native file drop: {e}");
            None
        }
    };
    if code == Some(3) {
        // 应用拒收后只展示本机副本。聊天软件可能已经处理了文件，不自动重发。
        let shown = Command::new("/usr/bin/open")
            .arg("-R")
            .args(roots)
            .status()
            .await;
        if shown.is_ok_and(|status| status.success()) {
            log::warn!(
                "the app did not confirm receiving the files; showing {} items in Finder",
                roots.len()
            );
        } else {
            log::warn!("the app did not take the files, and Finder could not show them");
        }
        return Err(failure::error(Reason::NotAccepted));
    }
    // The user has moved on, so don't open Finder.
    let (reason, why) = code
        .and_then(not_dropped)
        .unwrap_or((Reason::CannotDropHere, "the native file drop did not work"));
    log::warn!("nothing was put into the app: {why}");
    Err(failure::error(reason))
}

/// Files for `dir` are received in the receive folder: nothing incomplete
/// may ever be inside `dir`.
pub(super) async fn staging_for(dir: &Path) -> io::Result<Staging> {
    place::check(dir)?;
    Staging::in_drops().await
}

/// The leading dot hides it already. Have it cleaned up if we crash.
pub(super) fn hide_staging(dir: &Path) {
    if let Some(pending) = pending() {
        pending.add(dir);
    }
}

pub(super) fn set_modified(dir: &Path, time: SystemTime) -> io::Result<()> {
    std::fs::File::open(dir)?.set_modified(time)
}

pub(super) fn keep_staging(dir: &Path) {
    if let Some(pending) = pending() {
        pending.forget(dir);
    }
}

/// What can't be deleted is left to the next start.
pub(super) fn remove_staging(dir: &Path, patient: bool) {
    let removed = remove(dir, if patient { REMOVE_ATTEMPTS } else { 1 });
    if let Some(pending) = pending() {
        if removed {
            pending.forget(dir);
        } else {
            pending.leave(dir);
        }
    }
}

/// Delete the directory of a download.
pub(in crate::file_transfer) fn remove_received(dir: &Path) {
    remove(dir, REMOVE_ATTEMPTS);
}

fn remove(dir: &Path, attempts: u32) -> bool {
    for attempt in 1..=attempts {
        match remove_staging_dir(dir) {
            Ok(()) => return true,
            Err(e) if attempt == attempts => {
                log::warn!("can't delete {} yet: {e}", dir.display());
            }
            Err(_) => std::thread::sleep(REMOVE_INTERVAL),
        }
    }
    false
}

/// Move the directory `dir` to the receive folder.
pub(in crate::file_transfer) async fn move_to_drops(dir: &Path) -> io::Result<Staging> {
    let staging = Staging::in_drops().await?;
    let dir = dir.to_owned();
    // If nobody waits for it anymore, the result is dropped, and deleted.
    tokio::task::spawn_blocking(move || {
        std::fs::rename(dir, staging.path())?;
        Ok(staging)
    })
    .await?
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

/// Prints `path`, which the C functions allocate, and frees it.
fn print_path(path: *mut libc::c_char) {
    use std::io::Write as _;
    if path.is_null() {
        return;
    }
    // SAFETY: the result of `strdup`, not used afterwards.
    let bytes = unsafe { std::ffi::CStr::from_ptr(path) }
        .to_bytes()
        .to_vec();
    unsafe { libc::free(path.cast()) };
    let mut out = std::io::stdout();
    let _ = out.write_all(&bytes).and_then(|()| out.flush());
}

/// The user is about to be asked for permission.
extern "C" fn print_asking() {
    use std::io::Write as _;
    let mut out = std::io::stdout();
    let _ = out.write_all(&[0]).and_then(|()| out.flush());
}

fn finder_drop(mut args: impl Iterator<Item = String>) -> Option<i32> {
    let (x, y) = (args.next()?.parse().ok()?, args.next()?.parse().ok()?);
    let (pid, window) = (args.next()?.parse().ok()?, args.next()?.parse().ok()?);
    let mut dir = std::ptr::null_mut();
    // SAFETY: `dir` is only written to during the call.
    let code = unsafe { mh_finder_drop(x, y, pid, window, &mut dir) };
    print_path(dir);
    Some(code)
}

/// AppKit 拖拽会话需要独立的主线程事件循环，不能占用守护进程的 Tokio 线程。
pub(super) fn native_drop() -> i32 {
    let mut args = std::env::args_os().skip(2);
    let Some(dir) = args.next().map(PathBuf::from) else {
        return 1;
    };
    if dir == Path::new("--finder-drop") {
        let args = args.map(|arg| arg.to_string_lossy().into_owned());
        return finder_drop(args).unwrap_or(1);
    }
    if dir == Path::new("--finder-paste") {
        let mut dir = std::ptr::null_mut();
        // SAFETY: `dir` is only written to during the call.
        let code = unsafe { mh_finder_paste_folder(print_asking, &mut dir) };
        print_path(dir);
        return code;
    }
    if dir == Path::new("--transfers") {
        return unsafe { mh_transfer_window() };
    }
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
    fn files_an_app_did_not_take_are_kept_and_the_user_is_told() {
        for code in [2, 4, 5, 6, 7] {
            let e = failure::error(not_dropped(code).unwrap().0);
            assert!(failure::files_kept(&e));
            let text = failure::failure_text(&e, "mac", &Subject::Count(3), Language::En);
            assert!(text.contains("saved to the receive folder"), "{text}");
        }
        // 1: could not start. 3 is handled before.
        assert!(not_dropped(1).is_none() && not_dropped(3).is_none());
    }

    #[test]
    fn only_existing_folders_are_accepted_from_helpers() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("a");
        std::fs::write(&file, b"x").unwrap();
        let bytes = |path: &Path| path.as_os_str().as_bytes().to_vec();
        assert_eq!(folder_from(&bytes(dir.path())), Some(dir.path().into()));
        for bad in [&bytes(&file)[..], b"", b"tmp", b"/no/such/folder"] {
            assert_eq!(folder_from(bad), None);
        }
    }

    #[test]
    fn the_next_start_deletes_nothing_that_was_being_placed() {
        let root = tempfile::tempdir().unwrap();
        let (list, dir) = (
            root.path().join("pending-cleanup.txt"),
            root.path().join("to"),
        );
        std::fs::create_dir(&dir).unwrap();
        for (cancelled, stays) in [(false, true), (true, false)] {
            let pending = pending::Pending::new(list.clone());
            // Dropped too late to matter, as if the program was killed.
            let staging = std::mem::ManuallyDrop::new(Staging::create(root.path()).unwrap());
            pending.add(staging.path());
            let at = |name: &str| staging.path().join(name);
            std::fs::write(at("a"), b"a").unwrap();
            std::fs::write(at("c"), b"c").unwrap();
            let control = Control::default();
            if cancelled {
                control.cancel();
            }
            // Ends after the first item.
            let roots = vec![at("a"), at("missing"), at("c")];
            place::place(roots, &dir, &control, || pending.forget(staging.path()));
            assert_eq!(at("a").exists(), cancelled);
            pending::Pending::new(list.clone()).sweep();
            assert_eq!(at("c").exists(), stays);
            assert!(!list.exists());
        }
    }

    /// Finish a drop of the file `name` on `target`.
    async fn dropped_on(target: Target, name: &str) -> (io::Result<Delivered>, Vec<PathBuf>) {
        let src = tempfile::tempdir().unwrap();
        let file = src.path().join(name);
        std::fs::write(&file, b"content").unwrap();
        let mut data = Vec::new();
        archive::write_archive(&[file], &mut data, &mut (), archive::LinkMode::Mark)
            .await
            .unwrap();
        let transfers = crate::file_transfer::transfers::Transfers::default();
        let (notices, seen) = Notices::captured("mac");
        let notices = notices.shown_in(&transfers, Instant::now());
        let mut staging = Staging::in_drops().await.unwrap();
        let result = fill_and_deliver(&mut &data[..], &mut staging, target, &notices).await;
        staging.discard().await;
        // Files that stay can't be taken back.
        assert!(!notices.control().cancel());
        if let Err(e) = &result {
            notices.failed(e);
        }
        drop(notices);
        assert_eq!(seen.lock().unwrap().texts.len(), 1);
        (result, transfers.files_of_last_row())
    }

    #[tokio::test]
    async fn files_that_nothing_took_are_kept_and_can_be_shown() {
        let app = || {
            // The helper is this test program, which doesn't know its
            // arguments, and so ends right away.
            Target::App(AppTarget {
                x: 0.0,
                y: 0.0,
                pid: 1,
                window: 1,
                input_epoch: 0,
            })
        };
        let nothing = Target::Unsupported(Reason::CannotDropHere);
        for target in [nothing, app()] {
            let (result, files) = dropped_on(target, "kept.txt").await;
            assert!(failure::files_kept(&result.unwrap_err()));
            assert_eq!(std::fs::read(&files[0]).unwrap(), b"content");
            let staging = files[0].parent().unwrap();
            assert!(staging.starts_with(drops_root().unwrap()));
            std::fs::remove_dir_all(staging).unwrap();
        }
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn a_cancelled_drop_leaves_nothing_anywhere() {
        use crate::file_transfer::tests::{authorized, cert, fp, node};
        let (a, b) = (cert(), cert());
        let (source, _, addr) = node(&a, authorized(&[(&b, true)])).await;
        let (ctx, _, _) = node(&b, authorized(&[])).await;
        let (src, dir) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let name = format!("{:016x}", tls::random_u64());
        let file = src.path().join(&name);
        std::fs::File::create(&file)
            .unwrap()
            .set_len(4 << 30)
            .unwrap();
        let id = (source.drags.lock().unwrap()).insert(fp(&b), Source::Local(vec![file]));
        let upstream = Upstream::Client {
            addr,
            fingerprint: fp(&a),
        };
        let (notices, seen) = Notices::captured("mac");
        let notices = notices.shown_in(&ctx.transfers, Instant::now());
        let place = Place::Test(dir.path().into());
        let arrived = || {
            let received = std::fs::read_dir(drops_root()?).ok()?.flatten();
            received.map(|e| e.path().join(&name)).find(|p| p.exists())
        };
        let cancel = async {
            let start = Instant::now();
            while arrived().is_none() {
                assert!(start.elapsed() < Duration::from_secs(20));
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
            assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
            ctx.transfers.cancel_all_rows();
        };
        let receive = receive(&ctx, id, &upstream, None, place, &notices);
        let (result, ()) = tokio::join!(receive, cancel);
        conclude(result, &notices);
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
        assert!(arrived().is_none());
        assert!(ctx.streams.lock().unwrap().streams.is_empty());
        let kind = "test_dir";
        let records = &seen.lock().unwrap().records;
        assert_eq!(records[0], TestRecord::DropTarget { kind });
        assert_eq!(records.last(), Some(&TestRecord::Cancelled));
        assert!(
            !records
                .iter()
                .any(|r| matches!(r, TestRecord::Failed { .. }))
        );
    }
}
