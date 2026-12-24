//! Putting received files into the folder they are meant for, on macOS
//! (contracts 9.5).
//!
//! Files are received somewhere else, and only ever appear in the folder by
//! being renamed, so that it never holds anything incomplete. On another
//! disk they are first copied to a temporary directory there.

use std::ffi::CString;
use std::io::{self, BufRead};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use objc2::rc::autoreleasepool;
use objc2_foundation::{
    NSCocoaErrorDomain, NSFileManager, NSFileWriteOutOfSpaceError, NSSearchPathDirectory,
    NSSearchPathDomainMask, NSString, NSURL,
};

use super::drag::Staging;
use super::failure::{self, FailureKind, Reason};
use super::transfers::{Control, cancelled};
use super::{Notices, subject_of};

/// Items per `cp`, so that thousands of them don't exceed the longest
/// command line.
const ITEMS_PER_COPY: usize = 64;
const COPY_POLL: Duration = Duration::from_millis(10);

/// Fails unless files can be put into `dir`. For before they are received.
pub(super) fn check(dir: &Path) -> io::Result<()> {
    if !std::fs::metadata(dir)?.is_dir() {
        return Err(io::ErrorKind::NotADirectory.into());
    }
    let path = CString::new(dir.as_os_str().as_bytes())?;
    // SAFETY: `path` is NUL-terminated and outlives the call.
    if unsafe { libc::access(path.as_ptr(), libc::W_OK) } == 0 {
        return Ok(());
    }
    let e = io::Error::last_os_error();
    Err(match e.kind() {
        // A read-only volume is one more folder we can't write to.
        io::ErrorKind::ReadOnlyFilesystem => io::Error::new(io::ErrorKind::PermissionDenied, e),
        _ => e,
    })
}

/// Put `roots`, received in `staging`, into `dir`. Those that don't go there
/// stay where they are if the error says so ([`failure::files_kept`]).
pub(super) async fn put_into(
    mut staging: Staging,
    roots: Vec<PathBuf>,
    dir: PathBuf,
    notices: &Notices,
) -> io::Result<()> {
    let (control, active) = (notices.control(), notices.active());
    notices.placing(&display_name(&dir));
    let count = roots.len();
    let task = {
        let (dir, control) = (dir.clone(), control.clone());
        move || {
            // It goes on when nobody waits for it anymore.
            let _active = active;
            // If the program ends halfway, the rest must not be lost.
            let placement = place(roots, &dir, &control, || staging.release());
            // After this, the user can't cancel anymore.
            if placement.result.is_err() && control.commit().is_ok() {
                staging.keep();
            } else {
                staging.delete();
            }
            placement
        }
    };
    let Placement {
        placed,
        left,
        result,
    } = tokio::task::spawn_blocking(task).await?;
    let Err(e) = result else {
        notices.placed(display_name(&dir), placed);
        return Ok(());
    };
    if control.is_cancelled() {
        return Err(e);
    }
    log::warn!(
        "only {} of {count} items were put in place: {e}",
        placed.len()
    );
    notices.set_subject(subject_of(&left));
    notices.kept(&left);
    Err(failure::error(if !dir.is_dir() {
        Reason::FolderGone
    } else if failure::classify(&e) == FailureKind::NoSpace {
        Reason::NoRoom
    } else {
        Reason::NotPlaced
    }))
}

pub(super) struct Placement {
    /// Where the items are now, in the order of the roots.
    placed: Vec<PathBuf>,
    /// Roots that were not moved.
    left: Vec<PathBuf>,
    result: io::Result<()>,
}

/// Blocking. Can be cancelled until the first item appears in `dir`; `begin`
/// is called right before.
pub(super) fn place(
    mut roots: Vec<PathBuf>,
    dir: &Path,
    control: &Control,
    begin: impl FnOnce(),
) -> Placement {
    let mut placed = Vec::new();
    let result = place_each(&roots, dir, control, begin, &mut placed);
    Placement {
        left: roots.split_off(placed.len()),
        placed,
        result,
    }
}

fn place_each(
    roots: &[PathBuf],
    dir: &Path,
    control: &Control,
    begin: impl FnOnce(),
    placed: &mut Vec<PathBuf>,
) -> io::Result<()> {
    let device = std::fs::metadata(dir)?.dev();
    let mut copies = None;
    if let Some(root) = roots.first() {
        if std::fs::symlink_metadata(root)?.dev() != device {
            copies = Some(Copies::of(roots, dir, control)?);
        }
    }
    control.commit()?;
    begin();
    for (index, root) in roots.iter().enumerate() {
        if copies.is_none() {
            match move_into(root, dir) {
                // The device numbers did not tell.
                Err(e) if e.raw_os_error() == Some(libc::EXDEV) => {
                    copies = Some(Copies::of(&roots[index..], dir, control)?);
                }
                result => {
                    placed.push(result?);
                    continue;
                }
            }
        }
        if let Some(copies) = &copies {
            placed.push(move_into(&copies.path_of(root), dir)?);
            remove(root);
        }
    }
    Ok(())
}

/// Only what was not placed is to stay in the receive folder.
fn remove(path: &Path) {
    let result = match std::fs::symlink_metadata(path) {
        Ok(meta) if meta.is_dir() => std::fs::remove_dir_all(path),
        Ok(_) => std::fs::remove_file(path),
        Err(e) => Err(e),
    };
    if let Err(e) = result {
        log::debug!("can't delete a file that was copied: {e}");
    }
}

/// Copies of received items on the disk they are meant for.
struct Copies {
    staging: Staging,
    /// Removed after `staging`, which is inside.
    _parent: TemporaryDirectory,
}

impl Copies {
    fn of(roots: &[PathBuf], dir: &Path, control: &Control) -> io::Result<Self> {
        let parent = TemporaryDirectory(replacement_directory(dir)?);
        if std::fs::metadata(&parent.0)?.dev() != std::fs::metadata(dir)?.dev() {
            return Err(io::Error::other("no temporary directory on that disk"));
        }
        let copies = Self {
            staging: Staging::create(&parent.0)?,
            _parent: parent,
        };
        for items in roots.chunks(ITEMS_PER_COPY) {
            copy(items, copies.staging.path(), control)?;
        }
        Ok(copies)
    }

    fn path_of(&self, root: &Path) -> PathBuf {
        let name = root.file_name().unwrap_or_default();
        self.staging.path().join(name)
    }
}

struct TemporaryDirectory(PathBuf);

impl Drop for TemporaryDirectory {
    /// It is empty by now, or else not touched.
    fn drop(&mut self) {
        let _ = std::fs::remove_dir(&self.0);
    }
}

/// A new directory on the disk of `dir`, out of the user's sight.
fn replacement_directory(dir: &Path) -> io::Result<PathBuf> {
    let path = dir
        .to_str()
        .ok_or_else(|| io::Error::other("the folder's path is not Unicode"))?;
    autoreleasepool(|_| {
        let url = NSURL::fileURLWithPath_isDirectory(&NSString::from_str(path), true);
        let found = NSFileManager::defaultManager()
            .URLForDirectory_inDomain_appropriateForURL_create_error(
                NSSearchPathDirectory::ItemReplacementDirectory,
                NSSearchPathDomainMask::UserDomainMask,
                Some(&url),
                true,
            )
            .map_err(|e| {
                // SAFETY: a constant of the system.
                let cocoa = unsafe { NSCocoaErrorDomain };
                if e.code() == NSFileWriteOutOfSpaceError && *e.domain() == *cocoa {
                    return io::ErrorKind::StorageFull.into();
                }
                io::Error::other(e.localizedDescription().to_string())
            })?;
        let path = found.path().map(|path| PathBuf::from(path.to_string()));
        path.ok_or_else(|| io::Error::other("no temporary directory"))
    })
}

/// Copy `items` with their permissions and links into the directory `into`.
fn copy(items: &[PathBuf], into: &Path, control: &Control) -> io::Result<()> {
    // Without `-c`: before macOS 26 it fails between disks instead of copying.
    let mut child = Command::new("/bin/cp")
        .arg("-Rp")
        .args(items)
        .arg(into)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        // For `says_no_room`.
        .env("LC_ALL", "C")
        .stderr(Stdio::piped())
        .spawn()?;
    let messages = child.stderr.take();
    std::thread::scope(|s| {
        let no_room = s.spawn(|| messages.is_some_and(says_no_room));
        let result = wait_for(child, control);
        let no_room = no_room.join().unwrap_or(false);
        if result.is_err() && no_room && !control.is_cancelled() {
            return Err(io::ErrorKind::StorageFull.into());
        }
        result
    })
}

/// Whether `cp` ran out of space, according to its `messages`: its exit code
/// doesn't tell, and the space that is left says little, because the system
/// may free some, and other programs use it too. Reads until it is sure; `cp`
/// ends if it has more to say after that. Messages name files, so they are
/// not logged.
fn says_no_room(messages: impl io::Read) -> bool {
    io::BufReader::new(messages)
        .split(b'\n')
        .map_while(Result::ok)
        .any(|line| line.ends_with(b": No space left on device"))
}

/// Killed if the transfer is cancelled.
fn wait_for(mut child: Child, control: &Control) -> io::Result<()> {
    loop {
        if let Some(status) = child.try_wait()? {
            return if status.success() {
                Ok(())
            } else {
                Err(io::Error::other(format!("copying failed: {status}")))
            };
        }
        if control.is_cancelled() {
            child.kill()?;
            child.wait()?;
            return Err(cancelled());
        }
        std::thread::sleep(COPY_POLL);
    }
}

/// Move the item at `path` into `dir`, on the same disk, under its own name
/// or a numbered one if that is taken. Returns where it went.
fn move_into(path: &Path, dir: &Path) -> io::Result<PathBuf> {
    let name = path
        .file_name()
        .ok_or_else(|| io::Error::other("invalid file name"))?;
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
        match rename_new(path, &dest) {
            Ok(()) => return Ok(dest),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(e),
        }
    }
    Err(io::Error::other("too many files with the same name"))
}

/// Rename without replacing anything. `AlreadyExists` if `to` is taken.
fn rename_new(from: &Path, to: &Path) -> io::Result<()> {
    match rename_exclusive(from, to) {
        // exFAT, FAT and most network file systems.
        Err(e) if e.raw_os_error() == Some(libc::ENOTSUP) => rename_unless_taken(from, to),
        result => result,
    }
}

/// 使用原子排他重命名，避免同名文件被覆盖，包括两个同时到达的文件。
fn rename_exclusive(from: &Path, to: &Path) -> io::Result<()> {
    let from = CString::new(from.as_os_str().as_bytes())?;
    let to = CString::new(to.as_os_str().as_bytes())?;
    // SAFETY: both are NUL-terminated and outlive the call.
    if unsafe { libc::renamex_np(from.as_ptr(), to.as_ptr(), libc::RENAME_EXCL) } == 0 {
        Ok(())
    } else {
        Err(io::Error::last_os_error())
    }
}

/// Safe from our other transfers, but not from other programs.
fn rename_unless_taken(from: &Path, to: &Path) -> io::Result<()> {
    static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());
    let _guard = ONE_AT_A_TIME.lock().unwrap_or_else(PoisonError::into_inner);
    match std::fs::symlink_metadata(to) {
        Ok(_) => Err(io::ErrorKind::AlreadyExists.into()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => std::fs::rename(from, to),
        Err(e) => Err(e),
    }
}

/// Name of the folder `dir` as Finder shows it.
fn display_name(dir: &Path) -> String {
    let path = dir.to_string_lossy();
    autoreleasepool(|_| {
        NSFileManager::defaultManager()
            .displayNameAtPath(&NSString::from_str(&path))
            .to_string()
    })
}

#[cfg(test)]
mod tests {
    use super::super::transfers::Transfers;
    use super::*;
    use crate::notify::TestRecord;
    use std::io::Read as _;
    use std::os::unix::fs::PermissionsExt;
    use std::time::Instant;

    fn place(roots: Vec<PathBuf>, dir: &Path, control: &Control) -> Placement {
        super::place(roots, dir, control, || {})
    }

    /// For `roots` that are not in a staging directory.
    async fn put_into(roots: Vec<PathBuf>, dir: PathBuf, notices: &Notices) -> io::Result<()> {
        let parent = tempfile::tempdir().unwrap();
        let staging = Staging::create(parent.path()).unwrap();
        super::put_into(staging, roots, dir, notices).await
    }

    fn names(dir: &Path) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            // Of the system: Spotlight, AppleDouble files on exFAT.
            .filter(|name| !name.starts_with('.'))
            .collect();
        names.sort();
        names
    }

    fn everything(dir: &Path) -> usize {
        std::fs::read_dir(dir).unwrap().count()
    }

    /// Received files: `a.txt`, and `folder` with a program and a link.
    fn received(dir: &Path) -> Vec<PathBuf> {
        std::fs::write(dir.join("a.txt"), b"a").unwrap();
        let folder = dir.join("folder");
        std::fs::create_dir(&folder).unwrap();
        std::fs::write(folder.join("run"), b"#!").unwrap();
        let mode = std::fs::Permissions::from_mode(0o755);
        std::fs::set_permissions(folder.join("run"), mode).unwrap();
        std::os::unix::fs::symlink("run", folder.join("link")).unwrap();
        vec![dir.join("a.txt"), folder]
    }

    fn assert_received(dir: &Path, suffix: &str) {
        let file = dir.join(format!("a{suffix}.txt"));
        assert_eq!(std::fs::read(file).unwrap(), b"a");
        let folder = dir.join(format!("folder{suffix}"));
        assert_eq!(std::fs::read(folder.join("run")).unwrap(), b"#!");
        let link = std::fs::read_link(folder.join("link")).unwrap();
        assert_eq!(link, Path::new("run"));
    }

    fn is_program(path: &Path) -> bool {
        std::fs::metadata(path).unwrap().permissions().mode() & 0o111 == 0o111
    }

    #[test]
    fn files_are_moved_and_never_replace_anything() {
        let (dir, stage) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        for suffix in ["", " (1)", " (2)"] {
            let roots = received(stage.path());
            let result = place(roots, dir.path(), &Control::default());
            result.result.unwrap();
            assert!(result.left.is_empty());
            let expected =
                ["a{}.txt", "folder{}"].map(|n| dir.path().join(n.replace("{}", suffix)));
            assert_eq!(result.placed, expected);
            assert_received(dir.path(), suffix);
        }
        assert!(is_program(&dir.path().join("folder/run")));
        assert_eq!(everything(dir.path()), 6);
        assert_eq!(everything(stage.path()), 0);
    }

    #[test]
    fn names_are_checked_where_the_system_can_not_do_it() {
        let dir = tempfile::tempdir().unwrap();
        let at = |name: &str| dir.path().join(name);
        std::fs::write(at("new"), b"new").unwrap();
        std::fs::write(at("old"), b"old").unwrap();
        std::fs::create_dir(at("empty")).unwrap();
        std::os::unix::fs::symlink("nowhere", at("dangling")).unwrap();
        for taken in ["old", "empty", "dangling"] {
            let e = rename_unless_taken(&at("new"), &at(taken)).unwrap_err();
            assert_eq!(e.kind(), io::ErrorKind::AlreadyExists, "{taken}");
        }
        rename_unless_taken(&at("new"), &at("free")).unwrap();
        assert_eq!(std::fs::read(at("free")).unwrap(), b"new");
        assert_eq!(std::fs::read(at("old")).unwrap(), b"old");
    }

    #[test]
    fn what_was_placed_stays_when_the_rest_fails() {
        let (dir, stage) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let mut roots = received(stage.path());
        roots.insert(1, stage.path().join("gone"));
        let result = place(roots.clone(), dir.path(), &Control::default());
        assert!(result.result.is_err());
        assert_eq!(result.placed, [dir.path().join("a.txt")]);
        assert_eq!(result.left, roots[1..]);
        assert_eq!(names(dir.path()), ["a.txt"]);
        assert_eq!(names(stage.path()), ["folder"]);
    }

    #[test]
    fn a_cancelled_transfer_leaves_no_trace_in_the_folder() {
        let (dir, stage) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let control = Control::default();
        control.cancel();
        let result = place(received(stage.path()), dir.path(), &control);
        assert!(result.result.is_err() && result.placed.is_empty());
        assert_eq!(result.left.len(), 2);
        assert_eq!(everything(dir.path()), 0);
    }

    #[test]
    fn copying_ends_when_the_transfer_is_cancelled() {
        let control = Control::default();
        let child = Command::new("/bin/sleep").arg("60").spawn().unwrap();
        let pid = child.id() as i32;
        let start = Instant::now();
        std::thread::scope(|s| {
            s.spawn(|| {
                std::thread::sleep(Duration::from_millis(100));
                control.cancel();
            });
            let e = wait_for(child, &control).unwrap_err();
            assert_eq!(e.to_string(), "cancelled");
        });
        assert!(start.elapsed() < Duration::from_secs(10));
        // SAFETY: signal 0 only checks for the process.
        assert_eq!(unsafe { libc::kill(pid, 0) }, -1);
    }

    #[test]
    fn copying_reports_failures_and_cleans_up() {
        let (dir, stage) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let control = Control::default();
        let roots = received(stage.path());
        let copies = Copies::of(&roots, dir.path(), &control).unwrap();
        let (staging, parent) = (copies.staging.path().to_owned(), copies._parent.0.clone());
        assert_received(&staging, "");
        assert!(is_program(&staging.join("folder/run")));
        // Not where the user would see them.
        assert!(!staging.starts_with(dir.path()));
        drop(copies);
        assert!(!staging.exists() && !parent.exists());
        let missing = [roots[0].clone(), stage.path().join("gone")];
        assert!(Copies::of(&missing, dir.path(), &control).is_err());
        assert_eq!(everything(dir.path()), 0);
    }

    #[test]
    fn the_rest_is_safe_before_the_first_item_appears() {
        let (dir, stage) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let mut begun = 0;
        let control = Control::default();
        let result = super::place(received(stage.path()), dir.path(), &control, || {
            begun += 1;
            assert_eq!(everything(dir.path()), 0);
            assert!(!control.cancel());
        });
        assert_eq!((begun, result.placed.len()), (1, 2));

        let control = Control::default();
        control.cancel();
        let never = || panic!("cancelled");
        let result = super::place(received(stage.path()), dir.path(), &control, never);
        assert!(result.result.is_err());
    }

    #[tokio::test]
    async fn received_files_go_away_unless_they_could_not_be_placed() {
        let (dir, parent) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let staging = || Staging::create(parent.path()).unwrap();
        let (notes, _) = notices();
        let stage = staging();
        let roots = received(stage.path());
        let result = super::put_into(stage, roots, dir.path().into(), &notes);
        result.await.unwrap();
        assert_eq!(everything(parent.path()), 0);

        let (notes, _) = notices();
        notes.control().cancel();
        let stage = staging();
        let roots = received(stage.path());
        let result = super::put_into(stage, roots, dir.path().into(), &notes);
        assert!(!failure::files_kept(&result.await.unwrap_err()));
        assert_eq!(everything(parent.path()), 0);

        let (notes, _) = notices();
        let stage = staging();
        let roots = received(stage.path());
        let gone = dir.path().join("gone");
        let result = super::put_into(stage, roots.clone(), gone, &notes);
        assert!(failure::files_kept(&result.await.unwrap_err()));
        assert!(roots.iter().all(|root| root.exists()));
        // What the user was told stays true.
        assert!(!notes.control().cancel());
    }

    #[tokio::test]
    async fn placing_is_completed_when_nobody_waits_for_it() {
        const FILES: usize = 300;
        let (dir, parent) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let staging = Staging::create(parent.path()).unwrap();
        let roots: Vec<_> = (0..FILES)
            .map(|n| staging.path().join(n.to_string()))
            .collect();
        for root in &roots {
            std::fs::write(root, b"x").unwrap();
        }
        let (notes, _) = notices();
        tokio::select! {
            biased;
            _ = super::put_into(staging, roots, dir.path().into(), &notes) => {}
            () = std::future::ready(()) => {}
        }
        let start = Instant::now();
        while everything(dir.path()) < FILES || everything(parent.path()) > 0 {
            assert!(start.elapsed() < Duration::from_secs(20));
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    }

    #[test]
    fn folders_are_checked_before_anything_is_received() {
        let dir = tempfile::tempdir().unwrap();
        check(dir.path()).unwrap();
        let mode = std::fs::Permissions::from_mode;
        std::fs::set_permissions(dir.path(), mode(0o500)).unwrap();
        let result = check(dir.path());
        std::fs::set_permissions(dir.path(), mode(0o700)).unwrap();
        // Root may write anyway.
        if let Err(e) = result {
            assert_eq!(failure::classify(&e), failure::FailureKind::NotWritable);
        }
        assert!(check(&dir.path().join("gone")).is_err());
        let file = dir.path().join("file");
        std::fs::write(&file, b"x").unwrap();
        assert!(check(&file).is_err());
    }

    /// Notices like those of a real transfer.
    fn notices() -> (Notices, std::sync::Arc<Mutex<super::super::Captured>>) {
        let (notices, seen) = Notices::captured("mac");
        let transfers = Transfers::default();
        (notices.shown_in(&transfers, Instant::now()), seen)
    }

    #[tokio::test]
    async fn files_stay_received_if_their_folder_is_gone_or_refuses_them() {
        let stage = tempfile::tempdir().unwrap();
        let root = tempfile::tempdir().unwrap();
        let dir = root.path().join("folder");
        let roots = received(stage.path());
        let (notes, _) = notices();
        let e = put_into(roots.clone(), dir.clone(), &notes)
            .await
            .unwrap_err();
        assert_eq!(failure::reason_of(&e), Some(Reason::FolderGone));
        assert!(failure::files_kept(&e) && roots.iter().all(|root| root.exists()));
        // Not created again.
        assert!(!dir.exists());

        std::fs::create_dir(&dir).unwrap();
        let mode = std::fs::Permissions::from_mode;
        std::fs::set_permissions(&dir, mode(0o500)).unwrap();
        let (notes, seen) = notices();
        let result = put_into(roots.clone(), dir.clone(), &notes).await;
        std::fs::set_permissions(&dir, mode(0o700)).unwrap();
        if let Err(e) = result {
            assert_eq!(failure::reason_of(&e), Some(Reason::NotPlaced));
            assert!(failure::files_kept(&e) && roots.iter().all(|root| root.exists()));
            notes.failed(&e);
            let seen = seen.lock().unwrap();
            assert!(matches!(
                seen.records[0],
                TestRecord::Failed {
                    reason: Some("not_placed"),
                    ..
                }
            ));
        }
    }

    #[tokio::test]
    async fn a_success_and_a_cancellation_have_one_result_each() {
        let (dir, stage) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let (notes, seen) = notices();
        put_into(received(stage.path()), dir.path().into(), &notes)
            .await
            .unwrap();
        assert!(!notes.control().cancel(), "too late");
        assert!(!notes.end_cancelled());
        assert!(seen.lock().unwrap().records.is_empty());

        let (notes, seen) = notices();
        notes.control().cancel();
        let roots = received(stage.path());
        let e = put_into(roots, dir.path().into(), &notes)
            .await
            .unwrap_err();
        assert!(!failure::files_kept(&e));
        notes.failed(&e);
        assert_eq!(seen.lock().unwrap().records, [TestRecord::Cancelled]);
        assert_eq!(names(dir.path()), ["a.txt", "folder"]);
    }

    /// An empty disk in a file, not shown in Finder.
    struct Disk {
        dir: tempfile::TempDir,
    }

    impl Disk {
        /// `None` where disk images can't be used.
        fn new(format: &str) -> Option<Self> {
            let dir = tempfile::tempdir().unwrap();
            let run = |args: &[&str]| {
                let status = Command::new("/usr/bin/hdiutil")
                    .args(args)
                    .current_dir(&dir)
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .status();
                status.is_ok_and(|status| status.success())
            };
            std::fs::create_dir(dir.path().join("disk")).unwrap();
            let made = run(&[
                "create", "-size", "24m", "-fs", format, "-volname", "test", "i.dmg",
            ]) && run(&["attach", "-nobrowse", "-mountpoint", "disk", "i.dmg"]);
            if !made {
                eprintln!("skipped: cannot make a disk image");
                return None;
            }
            Some(Self { dir })
        }

        fn path(&self) -> PathBuf {
            self.dir.path().join("disk")
        }

        fn eject(&self) {
            let _ = Command::new("/usr/bin/hdiutil")
                .args(["detach", "-force"])
                .arg(self.path())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
        }

        /// No copies are left on the disk.
        fn assert_clean(&self) {
            let mut dirs = vec![self.path().join(".TemporaryItems")];
            while let Some(dir) = dirs.pop() {
                for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
                    let name = entry.file_name().into_string().unwrap();
                    assert!(!name.starts_with(super::super::drag::STAGING_PREFIX));
                    assert!(!name.starts_with("NSIRD"), "{name}");
                    if entry.file_type().unwrap().is_dir() {
                        dirs.push(entry.path());
                    }
                }
            }
        }
    }

    impl Drop for Disk {
        fn drop(&mut self) {
            self.eject();
        }
    }

    #[test]
    fn files_get_to_another_disk_whatever_its_format() {
        for format in ["APFS", "ExFAT"] {
            let Some(disk) = Disk::new(format) else {
                return;
            };
            let dir = disk.path().join("Work");
            std::fs::create_dir(&dir).unwrap();
            let stage = tempfile::tempdir().unwrap();
            for suffix in ["", " (1)"] {
                let roots = received(stage.path());
                let result = place(roots, &dir, &Control::default());
                result.result.unwrap();
                assert_eq!(result.placed.len(), 2);
                assert_received(&dir, suffix);
                assert_eq!(everything(stage.path()), 0, "copied, so not kept");
            }
            assert!(is_program(&dir.join("folder/run")) || format == "ExFAT");
            assert_eq!(
                names(&dir),
                ["a (1).txt", "a.txt", "folder", "folder (1)"],
                "{format}"
            );
            disk.assert_clean();

            // Cancelled, and too large: nothing appears, and nothing is lost.
            let control = Control::default();
            control.cancel();
            let roots = received(stage.path());
            assert!(place(roots.clone(), &dir, &control).result.is_err());
            let big = stage.path().join("big");
            let mut file = std::fs::File::create(&big).unwrap();
            io::copy(&mut io::repeat(7).take(40 << 20), &mut file).unwrap();
            let mut with_big = roots.clone();
            with_big.push(big);
            let result = place(with_big.clone(), &dir, &Control::default());
            assert!(result.result.is_err() && result.placed.is_empty());
            assert_eq!(result.left, with_big);
            assert!(with_big.iter().all(|root| root.exists()));
            assert_eq!(names(&dir).len(), 4);
            disk.assert_clean();
        }
    }

    #[tokio::test]
    async fn a_full_disk_is_told_from_other_failures() {
        for format in ["APFS", "ExFAT", "HFS+"] {
            let Some(disk) = Disk::new(format) else {
                return;
            };
            let dir = disk.path().join("Work");
            std::fs::create_dir(&dir).unwrap();
            let stage = tempfile::tempdir().unwrap();
            let fails = |roots: Vec<PathBuf>| {
                let (dir, (notes, seen)) = (dir.clone(), notices());
                async move {
                    let e = put_into(roots, dir, &notes).await.unwrap_err();
                    assert!(failure::files_kept(&e));
                    notes.failed(&e);
                    let record = seen.lock().unwrap().records.remove(0);
                    let TestRecord::Failed { kind, reason, .. } = record else {
                        panic!("{record:?}");
                    };
                    (kind, reason)
                }
            };

            // Plenty of space, but one of the items can't be copied.
            let mut roots = received(stage.path());
            roots.push(stage.path().join("gone: No space left on device"));
            let other = fails(roots.clone()).await;
            assert_eq!(other, ("other", Some("not_placed")), "{format}");
            assert!(roots[..2].iter().all(|root| root.exists()));
            assert_eq!(names(&dir).len(), 0);
            disk.assert_clean();

            let big = stage.path().join("big");
            let mut file = std::fs::File::create(&big).unwrap();
            io::copy(&mut io::repeat(7).take(40 << 20), &mut file).unwrap();
            roots[2] = big;
            let full = fails(roots.clone()).await;
            assert_eq!(full, ("no_space", Some("no_room")), "{format}");
            assert!(roots.iter().all(|root| root.exists()));
            assert_eq!(names(&dir).len(), 0);
            disk.assert_clean();
        }
    }

    #[test]
    fn a_full_disk_is_recognized_among_many_messages() {
        let other = "cp: b/x: Permission denied\n".repeat(10_000);
        assert!(!says_no_room(other.as_bytes()));
        assert!(!says_no_room(&b""[..]));
        let full = format!("cp: \u{6587}: fcopyfile failed: No space left on device\n{other}");
        assert!(says_no_room(full.as_bytes()));
    }

    #[test]
    fn simultaneous_transfers_to_an_exfat_disk_do_not_replace_each_other() {
        let Some(disk) = Disk::new("ExFAT") else {
            return;
        };
        std::thread::scope(|s| {
            for n in 0..8u8 {
                let dir = disk.path();
                s.spawn(move || {
                    let stage = tempfile::tempdir().unwrap();
                    let root = stage.path().join("same.txt");
                    std::fs::write(&root, [n]).unwrap();
                    place(vec![root], &dir, &Control::default()).result.unwrap();
                });
            }
        });
        let mut contents: Vec<u8> = names(&disk.path())
            .iter()
            .map(|name| std::fs::read(disk.path().join(name)).unwrap()[0])
            .collect();
        contents.sort();
        assert_eq!(contents, [0, 1, 2, 3, 4, 5, 6, 7]);
    }

    #[tokio::test]
    async fn files_survive_a_disk_that_was_disconnected() {
        let Some(disk) = Disk::new("APFS") else {
            return;
        };
        let dir = disk.path().join("Work");
        std::fs::create_dir(&dir).unwrap();
        check(&dir).unwrap();
        disk.eject();
        let stage = tempfile::tempdir().unwrap();
        let roots = received(stage.path());
        let (notes, _) = notices();
        let e = put_into(roots.clone(), dir, &notes).await.unwrap_err();
        assert_eq!(failure::reason_of(&e), Some(Reason::FolderGone));
        assert!(roots.iter().all(|root| root.exists()));
    }
}
