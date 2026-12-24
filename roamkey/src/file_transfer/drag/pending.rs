//! List of staging directories to delete at the next start (data-model
//! E08): one absolute path per line.
//!
//! A directory is listed as soon as it exists and taken off once it is gone,
//! so a crash is covered as well as a file that a virus scanner holds on to.
//!
//! The list is only a hint. It could have been damaged or edited, so nothing
//! is deleted unless [`is_staging`] recognizes the name and it really is a
//! directory, not a link to one. The rest of the path is free: files can be
//! dropped into any folder.

use std::collections::BTreeSet;
use std::io::{self, Read as _};
use std::path::{Component, Path, PathBuf};
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};

use super::{STAGING_PREFIX, STAGING_RANDOM, cache_root};

const MAX_BYTES: u64 = 256 * 1024;
const MAX_ENTRIES: usize = 256;

pub(super) struct Pending {
    file: PathBuf,
    /// Directories in use by this process. Also guards `file`.
    live: Mutex<BTreeSet<PathBuf>>,
}

/// The list of this program, if it can have one.
pub(super) fn shared() -> Option<&'static Pending> {
    // Tests of the shared code create staging directories too.
    if cfg!(test) {
        return None;
    }
    static PENDING: OnceLock<Option<Pending>> = OnceLock::new();
    PENDING
        .get_or_init(|| Some(Pending::new(cache_root()?.join("pending-cleanup.txt"))))
        .as_ref()
}

impl Pending {
    pub(super) fn new(file: PathBuf) -> Self {
        Self {
            file,
            live: Mutex::default(),
        }
    }

    /// `dir` was just created.
    pub(super) fn add(&self, dir: &Path) {
        let mut live = self.lock();
        live.insert(dir.to_owned());
        self.update(|list| list.push(dir.to_owned()));
        if !is_staging(dir) {
            log::debug!("{} can't be cleaned up after a crash", dir.display());
        }
    }

    /// `dir` is gone, or is meant to stay.
    pub(super) fn forget(&self, dir: &Path) {
        let mut live = self.lock();
        live.remove(dir);
        self.update(|list| list.retain(|d| d != dir));
    }

    /// Whether a transfer of this process is using `dir`.
    pub(super) fn in_use(&self, dir: &Path) -> bool {
        self.lock().iter().any(|live| same_name(live, dir))
    }

    /// `dir` could not be deleted. Leave it to a later [`Self::sweep`].
    pub(super) fn leave(&self, dir: &Path) {
        let mut live = self.lock();
        live.remove(dir);
        self.update(|list| {
            if !list.iter().any(|d| d == dir) {
                list.push(dir.to_owned());
            }
        });
    }

    /// Delete what earlier runs left behind.
    pub(super) fn sweep(&self) {
        let leftover = {
            let live = self.lock();
            let mut list = self.read();
            // Compared by random name: paths can be spelled in several ways.
            list.retain(|dir| !live.iter().any(|l| same_name(l, dir)));
            list
        };
        // Not under the lock: a disconnected network drive takes its time.
        let done: BTreeSet<PathBuf> = leftover
            .into_iter()
            .filter(|dir| match remove_staging_dir(dir) {
                Ok(()) => true,
                Err(e) => {
                    log::warn!("still can't delete {}: {e}", dir.display());
                    false
                }
            })
            .collect();
        let _live = self.lock();
        self.update(|list| list.retain(|d| !done.contains(d)));
    }

    fn lock(&self) -> MutexGuard<'_, BTreeSet<PathBuf>> {
        self.live.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Valid entries of the list; anything else is ignored.
    fn read(&self) -> Vec<PathBuf> {
        let mut data = Vec::new();
        match std::fs::File::open(&self.file) {
            Ok(file) => {
                if let Err(e) = file.take(MAX_BYTES).read_to_end(&mut data) {
                    log::warn!("can't read {}: {e}", self.file.display());
                }
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(e) => log::warn!("can't read {}: {e}", self.file.display()),
        }
        let mut list = Vec::new();
        for line in String::from_utf8_lossy(&data).lines() {
            let dir = PathBuf::from(line);
            if is_staging(&dir) && !list.contains(&dir) {
                list.push(dir);
            }
        }
        list
    }

    /// Change the list on disk. Best effort: the transfer goes on without.
    fn update(&self, change: impl FnOnce(&mut Vec<PathBuf>)) {
        let mut list = self.read();
        change(&mut list);
        list.retain(|dir| is_staging(dir));
        let extra = list.len().saturating_sub(MAX_ENTRIES);
        list.drain(..extra);
        if let Err(e) = self.write(&list) {
            log::warn!("can't update {}: {e}", self.file.display());
        }
    }

    fn write(&self, list: &[PathBuf]) -> io::Result<()> {
        if list.is_empty() {
            return match std::fs::remove_file(&self.file) {
                Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
                _ => Ok(()),
            };
        }
        if let Some(parent) = self.file.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let mut text = String::new();
        for dir in list {
            text.extend(dir.to_str());
            text.push('\n');
        }
        let new = self.file.with_extension("new");
        std::fs::write(&new, text)?;
        std::fs::rename(&new, &self.file)
    }
}

fn same_name(a: &Path, b: &Path) -> bool {
    match (a.file_name(), b.file_name()) {
        (Some(a), Some(b)) => a.eq_ignore_ascii_case(b),
        _ => false,
    }
}

/// Whether `dir` is spelled like a staging directory this module creates:
/// an ordinary absolute path whose last component is our prefix plus random
/// alphanumerics.
fn is_staging(dir: &Path) -> bool {
    let Some(text) = dir.to_str() else {
        return false;
    };
    let ordinary = dir.is_absolute()
        && !text.contains(|c: char| c.is_control() || c == char::REPLACEMENT_CHARACTER)
        // `components` hides `.`; Windows also ignores dots and spaces at
        // the end, so refuse anything made of those.
        && !text
            .split(std::path::is_separator)
            .any(|c| !c.is_empty() && c.trim_matches(['.', ' ']).is_empty())
        && dir.components().all(|c| match c {
            Component::Prefix(prefix) => {
                use std::path::Prefix;
                matches!(prefix.kind(), Prefix::Disk(_) | Prefix::UNC(..))
            }
            Component::RootDir | Component::Normal(_) => true,
            Component::CurDir | Component::ParentDir => false,
        });
    ordinary
        && text
            .rsplit(std::path::is_separator)
            .next()
            .and_then(|name| name.strip_prefix(STAGING_PREFIX))
            .is_some_and(|random| {
                random.len() == STAGING_RANDOM && random.bytes().all(|b| b.is_ascii_alphanumeric())
            })
}

/// Delete `dir` with its contents. `Ok` also if there is nothing (more) to
/// do about it. Links inside are deleted, not followed. The path is trusted:
/// it is one we just created, or has passed [`is_staging`].
pub(super) fn remove_staging_dir(dir: &Path) -> io::Result<()> {
    let meta = match std::fs::symlink_metadata(dir) {
        Ok(meta) => meta,
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            // Without its parent the drive is merely not connected.
            return match dir.parent().map(Path::try_exists) {
                Some(Ok(true)) => Ok(()),
                _ => Err(e),
            };
        }
        Err(e) => return Err(e),
    };
    // Reported for junctions too.
    if !meta.is_dir() || meta.file_type().is_symlink() {
        log::warn!("{} is not a directory of ours", dir.display());
        return Ok(());
    }
    match std::fs::remove_dir_all(dir) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn staging(parent: &Path, name: &str) -> PathBuf {
        let dir = parent.join(name);
        std::fs::create_dir(&dir).unwrap();
        std::fs::write(dir.join("half"), b"x").unwrap();
        dir
    }

    fn lines(file: &Path) -> Vec<String> {
        std::fs::read_to_string(file)
            .unwrap_or_default()
            .lines()
            .map(str::to_owned)
            .collect()
    }

    #[test]
    fn directories_are_listed_while_they_exist() {
        let root = tempfile::tempdir().unwrap();
        let file = root.path().join("cache/pending-cleanup.txt");
        let pending = Pending::new(file.clone());
        let (a, b) = (
            staging(root.path(), ".roamkey-aaaaaa"),
            staging(root.path(), ".roamkey-bbbbbb"),
        );
        pending.add(&a);
        pending.add(&b);
        // In use: not to be touched.
        pending.sweep();
        assert!(a.exists() && b.exists());
        assert_eq!(lines(&file).len(), 2);
        pending.forget(&a);
        pending.leave(&b);
        assert_eq!(lines(&file), [b.to_str().unwrap()]);
        // The next start.
        Pending::new(file.clone()).sweep();
        assert!(a.exists() && !b.exists());
        assert!(!file.exists());
        pending.sweep();
    }

    #[test]
    fn an_edited_list_deletes_nothing_else() {
        let root = tempfile::tempdir().unwrap();
        let file = root.path().join("pending-cleanup.txt");
        let ours = staging(root.path(), ".roamkey-Ab12Cd");
        let mut others = vec![
            staging(root.path(), "Documents"),
            staging(root.path(), ".roamkey-"),
            staging(root.path(), ".roamkey-abc"),
            staging(root.path(), ".roamkey-abcdefg"),
            staging(root.path(), ".roamkey-abc de"),
            staging(root.path(), "x.roamkey-abcdef"),
        ];
        let inner = staging(root.path(), "Pictures");
        others.push(staging(&inner, ".roamkey"));
        let base = root.path().to_str().unwrap();
        let mut text = String::from("\n\0\n/\n~\n..\n.roamkey-abcdef\n");
        for dir in &others {
            text += &format!("{}\n", dir.display());
        }
        for evil in [
            ".roamkey-Ab12Cd/../Documents",
            ".roamkey-Ab12Cd/..",
            "Documents/../.roamkey-Ab12Cd",
            "./.roamkey-Ab12Cd",
            "missing/.roamkey-Ab12Cd/../../Documents",
        ] {
            text += &format!("{base}/{evil}\n");
        }
        std::fs::write(&file, &text).unwrap();
        Pending::new(file.clone()).sweep();
        assert!(ours.exists() && others.iter().all(|dir| dir.join("half").exists()));
        assert!(!file.exists(), "useless lines go away");

        std::fs::write(
            &file,
            [
                text.as_bytes(),
                b"\xff\xfe\n",
                ours.to_str().unwrap().as_bytes(),
            ]
            .concat(),
        )
        .unwrap();
        Pending::new(file.clone()).sweep();
        assert!(!ours.exists() && others.iter().all(|dir| dir.join("half").exists()));
    }

    #[test]
    fn files_with_a_staging_name_stay() {
        let root = tempfile::tempdir().unwrap();
        let file = root.path().join("pending-cleanup.txt");
        let named = root.path().join(".roamkey-aaaaaa");
        std::fs::write(&named, b"x").unwrap();
        std::fs::write(&file, named.to_str().unwrap()).unwrap();
        Pending::new(file.clone()).sweep();
        assert!(named.exists() && !file.exists());
    }

    #[cfg(unix)]
    #[test]
    fn links_are_not_followed() {
        let root = tempfile::tempdir().unwrap();
        let file = root.path().join("pending-cleanup.txt");
        let precious = staging(root.path(), "Documents");
        let link = root.path().join(".roamkey-aaaaaa");
        std::os::unix::fs::symlink(&precious, &link).unwrap();
        let ours = staging(root.path(), ".roamkey-bbbbbb");
        std::os::unix::fs::symlink(&precious, ours.join("inside")).unwrap();
        let list = format!("{}\n{}\n", link.display(), ours.display());
        std::fs::write(&file, list).unwrap();
        Pending::new(file).sweep();
        assert!(precious.join("half").exists());
        assert!(!ours.exists());
    }

    #[test]
    fn a_disconnected_drive_is_tried_again() {
        let root = tempfile::tempdir().unwrap();
        let file = root.path().join("pending-cleanup.txt");
        let drive = root.path().join("drive");
        let away = drive.join(".roamkey-aaaaaa");
        std::fs::write(&file, format!("{}\n", away.display())).unwrap();
        Pending::new(file.clone()).sweep();
        assert_eq!(lines(&file).len(), 1);
        std::fs::create_dir(&drive).unwrap();
        staging(&drive, ".roamkey-aaaaaa");
        Pending::new(file.clone()).sweep();
        assert!(!away.exists() && !file.exists());
    }

    #[test]
    fn the_list_stays_small() {
        let root = tempfile::tempdir().unwrap();
        let file = root.path().join("pending-cleanup.txt");
        let pending = Pending::new(file.clone());
        for i in 0..MAX_ENTRIES + 5 {
            pending.leave(&root.path().join(format!(".roamkey-{i:06}")));
        }
        assert_eq!(lines(&file).len(), MAX_ENTRIES);
        assert!(lines(&file)[0].ends_with(".roamkey-000005"));
    }

    #[cfg(windows)]
    #[test]
    fn windows_spellings() {
        for ok in [
            r"C:\Users\a b\.roamkey-aaaaaa",
            r"\\srv\share\d\.roamkey-aaaaaa",
        ] {
            assert!(is_staging(Path::new(ok)), "{ok}");
        }
        for bad in [
            r"C:.roamkey-aaaaaa",
            r"\x\.roamkey-aaaaaa",
            r"\\?\C:\x\.roamkey-aaaaaa",
            r"\\.\C:\x\.roamkey-aaaaaa",
            r"C:\x\.. \.roamkey-aaaaaa",
            r"C:\x\.roamkey-aaaaaa\.",
            r"C:\x\.roamkey-aaaaaa ",
            r"C:\x\.roamkey-aaaaa:",
        ] {
            assert!(!is_staging(Path::new(bad)), "{bad}");
        }
    }
}
