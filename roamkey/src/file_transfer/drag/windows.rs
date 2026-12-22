//! Windows side of file drops. Everything that needs the desktop (finding
//! the target, `DoDragDrop`, showing files in Explorer) happens in a helper
//! process, see `win_helper`; this is its client. Folders are written to
//! directly.
use super::long_path::{longest_below, verbatim};
use super::pending::{Pending, remove_staging_dir};
use super::session::Session;
use super::*;
use crate::file_transfer::helper_proto::{self, HelperTarget};
use ::windows::Win32::Foundation::{
    ERROR_ACCESS_DENIED, ERROR_ALREADY_EXISTS, ERROR_FILE_EXISTS, ERROR_SHARING_VIOLATION,
    WIN32_ERROR,
};
use ::windows::Win32::Storage::FileSystem::{
    FILE_ATTRIBUTE_HIDDEN, MOVE_FILE_FLAGS, MoveFileExW, SetFileAttributesW,
};
use ::windows::core::PCWSTR;
use std::os::windows::ffi::OsStrExt;
use std::sync::OnceLock;
use tokio::process::{Child, ChildStdin, ChildStdout};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Process start plus a few COM calls into Explorer.
const TARGET_LIMIT: Duration = Duration::from_secs(10);
/// The helper gives up on the target app after a few seconds by itself.
/// This is for when the app blocks it.
const DELIVER_LIMIT: Duration = Duration::from_secs(30);
const REVEAL_LIMIT: Duration = Duration::from_secs(15);
/// After a drop the app may still be reading the list of files from the
/// helper.
const DATA_LINGER: Duration = Duration::from_secs(10);
const EXIT_LIMIT: Duration = Duration::from_secs(3);

/// How long to work around another program, typically a virus scanner,
/// having a freshly written file open.
const REMOVE_PATIENCE: Duration = Duration::from_secs(10);
const MOVE_PATIENCE: Duration = Duration::from_secs(2);
const RETRY_INTERVAL: Duration = Duration::from_millis(200);

/// Release point in physical pixels, if known. Otherwise the helper asks
/// for the cursor: this process is not DPI aware.
pub(super) struct DropPoint(Option<(f64, f64)>);

/// Window to hand the files to, and the helper watching over it.
pub(crate) struct AppTarget {
    helper: Box<Helper>,
    elevated: bool,
}

pub(super) fn drop_point(local_point: Option<(f64, f64)>) -> Option<DropPoint> {
    Some(DropPoint(local_point))
}

/// A running helper, killed with this value.
struct Helper {
    session: Session<ChildStdout, ChildStdin>,
    child: Child,
}

impl Helper {
    fn start(args: &[String]) -> io::Result<Self> {
        use std::process::Stdio;
        let mut child = helper_command()?
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()?;
        let (Some(input), Some(output)) = (child.stdout.take(), child.stdin.take()) else {
            return Err(io::Error::other("drop helper has no pipes"));
        };
        Ok(Self {
            session: Session::new(input, output),
            child,
        })
    }

    /// Have it exit after `linger`, in the background; kill it if it won't.
    fn finish(self, linger: Duration) {
        let Self { session, mut child } = self;
        tokio::spawn(async move {
            tokio::time::sleep(linger).await;
            let _ = tokio::time::timeout(EXIT_LIMIT, async {
                session.end().await;
                child.wait().await
            })
            .await;
        });
    }
}

/// This executable in helper mode, killed with its handle.
pub(super) fn helper_command() -> io::Result<tokio::process::Command> {
    let mut command = tokio::process::Command::new(std::env::current_exe()?);
    command
        .arg("--roamkey-native-drop")
        .creation_flags(CREATE_NO_WINDOW)
        .kill_on_drop(true);
    Ok(command)
}

/// If the helper fails, the files still arrive, in the receive folder.
pub(super) async fn resolve_target(point: DropPoint) -> io::Result<Target> {
    let mut args = vec!["--session".to_owned()];
    if let Some((x, y)) = point.0 {
        args.extend([x, y].map(|v| (v.round() as i32).to_string()));
    }
    let found = async {
        let mut helper = Helper::start(&args)?;
        let target = helper.session.target(TARGET_LIMIT).await?;
        io::Result::Ok((helper, target))
    };
    let (helper, target) = match found.await {
        Ok(found) => found,
        Err(e) => {
            log::warn!("无法确定落点，{e}");
            return Ok(Target::Unsupported(Reason::CannotDropHere));
        }
    };
    match target {
        HelperTarget::App { elevated, .. } => Ok(Target::App(AppTarget {
            helper: Box::new(helper),
            elevated,
        })),
        HelperTarget::Folder(dir) => {
            helper.finish(Duration::ZERO);
            // Relative or virtual places can't be written to.
            if dir.is_absolute() && tokio::fs::metadata(&dir).await.is_ok_and(|m| m.is_dir()) {
                Ok(Target::Folder(dir))
            } else {
                log::warn!("落点不是可用的文件夹");
                Ok(Target::Unsupported(Reason::CannotDropHere))
            }
        }
        HelperTarget::NoDrop(why) => {
            helper.finish(Duration::ZERO);
            log::info!("这里放不了文件，{why:?}");
            Ok(Target::Unsupported(Reason::CannotDropHere))
        }
    }
}

/// Drop the files staged in `dir` on the app. On failure the user is shown
/// the files, which therefore have to stay; the error says why.
pub(super) async fn deliver(app: AppTarget, dir: &Path, roots: &[PathBuf]) -> io::Result<()> {
    let AppTarget {
        mut helper,
        elevated,
    } = app;
    let mut usable = true;
    let reason = if elevated {
        Some(Reason::TargetElevated)
    } else {
        match helper.session.deliver(dir, DELIVER_LIMIT).await {
            Ok(result) => {
                log::info!("向应用投放文件，{result:?}");
                helper_proto::reason_of(result)
            }
            Err(e) => {
                // The app may or may not have the files. Never try twice.
                log::warn!("向应用投放文件失败，{e}");
                usable = false;
                Some(Reason::NotAccepted)
            }
        }
    };
    let Some(reason) = reason else {
        helper.finish(DATA_LINGER);
        return Ok(());
    };
    let shown = usable && helper.session.reveal(roots, REVEAL_LIMIT).await.is_ok();
    if shown {
        helper.finish(Duration::ZERO);
    } else {
        drop(helper);
        if let Err(e) = reveal(roots).await {
            log::warn!("无法显示接收文件夹，{e}");
        }
    }
    Err(failure::error(reason))
}

/// Select files of the receive folder in Explorer.
pub(super) async fn reveal(paths: &[PathBuf]) -> io::Result<()> {
    let mut helper = Helper::start(&["--reveal".to_owned()])?;
    helper.session.reveal(paths, REVEAL_LIMIT).await?;
    helper.finish(Duration::ZERO);
    Ok(())
}

/// `%LOCALAPPDATA%\RoamKey\Cache`.
fn cache_root() -> Option<PathBuf> {
    let base = PathBuf::from(std::env::var_os("LOCALAPPDATA")?);
    base.is_absolute()
        .then(|| base.join("RoamKey").join("Cache"))
}

/// Receive folder for files that didn't make it to where they were dropped,
/// and for files handed to apps.
pub(super) fn drops_root() -> Option<PathBuf> {
    Some(cache_root()?.join("drops"))
}

fn pending() -> Option<&'static Pending> {
    // Tests of the shared code create staging directories too.
    if cfg!(test) {
        return None;
    }
    static PENDING: OnceLock<Option<Pending>> = OnceLock::new();
    PENDING
        .get_or_init(|| Some(Pending::new(cache_root()?.join("pending-cleanup.txt"))))
        .as_ref()
}

/// Delete staging directories left behind by earlier runs. Blocking.
pub(super) fn cleanup_pending() {
    if let Some(pending) = pending() {
        pending.sweep();
    }
}

/// Hide the new staging directory and have it cleaned up if we crash.
pub(super) fn hide_staging(dir: &Path) {
    if let Some(pending) = pending() {
        pending.add(dir);
    }
    if let Err(e) = hide(dir) {
        log::debug!("can't hide {}: {e}", dir.display());
    }
}

pub(super) fn keep_staging(dir: &Path) {
    if let Some(pending) = pending() {
        pending.forget(dir);
    }
}

/// `patient` waits for other programs to let go of the files. What still
/// can't be deleted is left to the next start.
pub(super) fn remove_staging(dir: &Path, patient: bool) {
    let patience = if patient {
        REMOVE_PATIENCE
    } else {
        Duration::ZERO
    };
    let result = persistently(patience, |_| true, || remove_staging_dir(dir));
    if let Err(e) = &result {
        log::warn!("can't delete {} yet: {e}", dir.display());
    }
    if let Some(pending) = pending() {
        match result {
            Ok(()) => pending.forget(dir),
            Err(_) => pending.leave(dir),
        }
    }
}

/// Repeat `attempt` for up to `patience` while its error is `transient`.
fn persistently(
    patience: Duration,
    transient: impl Fn(&io::Error) -> bool,
    mut attempt: impl FnMut() -> io::Result<()>,
) -> io::Result<()> {
    let start = Instant::now();
    loop {
        match attempt() {
            Err(e) if transient(&e) && start.elapsed() < patience => {
                std::thread::sleep(RETRY_INTERVAL);
            }
            result => return result,
        }
    }
}

/// NUL-terminated `\\?\` form of `path`.
fn wide(path: &Path) -> io::Result<Vec<u16>> {
    let path: Vec<u16> = std::path::absolute(path)?
        .as_os_str()
        .encode_wide()
        .collect();
    if path.contains(&0) {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    let mut path = verbatim(&path);
    path.push(0);
    Ok(path)
}

/// Keeps the plain Win32 code, which is what `ErrorKind` is derived from.
fn os_error(e: ::windows::core::Error) -> io::Error {
    match WIN32_ERROR::from_error(&e) {
        Some(code) => io::Error::from_raw_os_error(code.0 as i32),
        None => io::Error::other(e),
    }
}

fn is_code(e: &io::Error, code: WIN32_ERROR) -> bool {
    e.raw_os_error() == Some(code.0 as i32)
}

fn hide(dir: &Path) -> io::Result<()> {
    let dir = wide(dir)?;
    // SAFETY: `dir` is NUL-terminated and outlives the call.
    unsafe { SetFileAttributesW(PCWSTR(dir.as_ptr()), FILE_ATTRIBUTE_HIDDEN) }.map_err(os_error)
}

/// Rename without ever replacing something. `AlreadyExists` if `to` is taken.
fn move_exclusive(from: &Path, to: &Path) -> io::Result<()> {
    let (from, wide_to) = (wide(from)?, wide(to)?);
    let transient =
        |e: &io::Error| is_code(e, ERROR_SHARING_VIOLATION) || is_code(e, ERROR_ACCESS_DENIED);
    persistently(MOVE_PATIENCE, transient, || {
        // SAFETY: both strings are NUL-terminated and outlive the call. No
        // flags: neither replaces an existing file nor copies to another
        // volume.
        let moved = unsafe {
            MoveFileExW(
                PCWSTR(from.as_ptr()),
                PCWSTR(wide_to.as_ptr()),
                MOVE_FILE_FLAGS(0),
            )
        };
        moved.map_err(os_error).map_err(|e| {
            let taken = is_code(&e, ERROR_ALREADY_EXISTS)
                || is_code(&e, ERROR_FILE_EXISTS)
                || (is_code(&e, ERROR_ACCESS_DENIED) && std::fs::symlink_metadata(to).is_ok());
            if taken {
                io::ErrorKind::AlreadyExists.into()
            } else {
                e
            }
        })
    })
}

/// Move a staged entry into `dir` under its own name, or a numbered one if
/// that is taken. Returns where it went.
pub(super) fn publish(path: &Path, dir: &Path) -> io::Result<PathBuf> {
    let name = path
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| io::Error::other("无效文件名"))?;
    let mut longest = None;
    for index in 0..1000 {
        let dest = if index == 0 {
            // The archive reader has checked the length of this one.
            dir.join(name)
        } else {
            let dest = dir.join(names::numbered(name, index));
            // A longer folder name makes everything inside longer.
            let below = match &longest {
                Some(below) => below,
                None => longest.insert(longest_below(path)?),
            };
            let deepest = long_path::join(&dest, below);
            if names::path_too_long(&deepest, names::NameRules::Windows) {
                return Err(failure::error(Reason::PathTooLong));
            }
            dest
        };
        match move_exclusive(path, &dest) {
            Ok(()) => return Ok(dest),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(e),
        }
    }
    Err(io::Error::other("同名文件过多"))
}

pub(super) fn native_drop() -> i32 {
    crate::file_transfer::win_helper::main()
}

/// These only touch temporary directories: no windows, no helper process.
#[cfg(test)]
mod tests {
    use super::*;
    use std::os::windows::fs::MetadataExt;

    /// A folder whose path is `len` characters long.
    fn folder_of_length(root: &Path, len: usize) -> PathBuf {
        let mut dir = root.to_path_buf();
        loop {
            let missing = len - dir.to_str().unwrap().len();
            if missing == 0 {
                break;
            }
            // Never leave exactly one: that is only room for a separator.
            let part = if missing > 101 { 100 } else { missing };
            dir.push("d".repeat(part - 1));
        }
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn moving_never_replaces() {
        let root = tempfile::tempdir().unwrap();
        let at = |name: &str| root.path().join(name);
        std::fs::write(at("file"), b"old").unwrap();
        std::fs::create_dir(at("dir")).unwrap();
        std::fs::write(at("new"), b"new").unwrap();
        std::fs::create_dir(at("newdir")).unwrap();
        for (from, to) in [
            ("new", "file"),
            ("new", "FILE"),
            ("new", "dir"),
            ("newdir", "file"),
            ("newdir", "dir"),
        ] {
            let err = move_exclusive(&at(from), &at(to)).unwrap_err();
            assert_eq!(err.kind(), io::ErrorKind::AlreadyExists, "{from} -> {to}");
        }
        assert_eq!(std::fs::read(at("file")).unwrap(), b"old");
        let err = move_exclusive(&at("gone"), &at("x")).unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::NotFound);
    }

    #[test]
    fn staging_paths_may_exceed_the_limit() {
        let root = tempfile::tempdir().unwrap();
        let root = std::path::absolute(root.path()).unwrap();
        // The final path fits; the way through the staging directory doesn't.
        let dir = folder_of_length(&root, 230);
        let staging = tempfile::Builder::new()
            .prefix(STAGING_PREFIX)
            .tempdir_in(&dir)
            .unwrap();
        hide(staging.path()).unwrap();
        let src = staging.path().join("name-of-24-characters.txt");
        assert!(src.to_str().unwrap().len() > 259);
        std::fs::write(&src, b"x").unwrap();
        let dest = publish(&src, &dir).unwrap();
        assert!(dest.to_str().unwrap().len() <= 259);
        assert_eq!(std::fs::read(&dest).unwrap(), b"x");
        // The numbered name would be one too long for ordinary programs.
        std::fs::write(&src, b"y").unwrap();
        let err = publish(&src, &dir).unwrap_err();
        assert_eq!(failure::reason_of(&err), Some(Reason::PathTooLong));
        assert_eq!(std::fs::read(&dest).unwrap(), b"x");
    }

    #[test]
    fn numbering_a_folder_checks_what_is_inside() {
        let root = tempfile::tempdir().unwrap();
        let root = std::path::absolute(root.path()).unwrap();
        let dir = folder_of_length(&root, 200);
        let stage = tempfile::tempdir_in(&dir).unwrap();
        let src = stage.path().join("folder");
        std::fs::create_dir(&src).unwrap();
        // 200 + "\folder" + "\" + 50 = 258; " (1)" makes it 262.
        std::fs::write(src.join("f".repeat(50)), b"x").unwrap();
        std::fs::create_dir(dir.join("folder")).unwrap();
        let err = publish(&src, &dir).unwrap_err();
        assert_eq!(failure::reason_of(&err), Some(Reason::PathTooLong));
        assert!(src.exists() && !dir.join("folder (1)").exists());
    }

    #[test]
    fn forward_slashes_are_accepted() {
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir(root.path().join("s")).unwrap();
        std::fs::write(root.path().join("s/a.txt"), b"x").unwrap();
        let base = root.path().to_str().unwrap().replace('\\', "/");
        let dest = publish(Path::new(&format!("{base}/s/a.txt")), Path::new(&base)).unwrap();
        assert!(dest.exists());
    }

    #[test]
    fn staging_is_hidden_but_its_contents_are_not() {
        let root = tempfile::tempdir().unwrap();
        let dir = root.path().join(".roamkey-aaaaaa");
        std::fs::create_dir(&dir).unwrap();
        hide(&dir).unwrap();
        std::fs::write(dir.join("a"), b"x").unwrap();
        let dest = publish(&dir.join("a"), root.path()).unwrap();
        let hidden = |p: &Path| {
            std::fs::metadata(p).unwrap().file_attributes() & FILE_ATTRIBUTE_HIDDEN.0 != 0
        };
        assert!(hidden(&dir) && !hidden(&dest));
        remove_staging_dir(&dir).unwrap();
        assert!(!dir.exists());
    }

    #[test]
    fn a_file_held_open_delays_removal() {
        use std::os::windows::fs::OpenOptionsExt;
        let root = tempfile::tempdir().unwrap();
        let dir = root.path().join(".roamkey-aaaaaa");
        std::fs::create_dir(&dir).unwrap();
        let held = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            // Like a scanner that doesn't allow deletion.
            .share_mode(0)
            .open(dir.join("a"))
            .unwrap();
        assert!(persistently(Duration::ZERO, |_| true, || remove_staging_dir(&dir)).is_err());
        let release = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(500));
            drop(held);
        });
        persistently(REMOVE_PATIENCE, |_| true, || remove_staging_dir(&dir)).unwrap();
        release.join().unwrap();
        assert!(!dir.exists());
    }

    #[test]
    fn error_codes_survive_the_conversion() {
        for code in [5, 32, 80, 112, 183, 206] {
            let e = ::windows::core::Error::from(WIN32_ERROR(code));
            assert_eq!(os_error(e).raw_os_error(), Some(code as i32));
        }
    }
}
