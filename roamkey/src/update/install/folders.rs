//! Swapping two folders by renaming them, as needed on Windows, which has no
//! way to exchange them in one step. Apart from the registry and processes
//! this is all of it, and it is plain file handling, so it is tested on every
//! system.
//!
//! With `RoamKey` installed, the new version waits in `RoamKey.new` and the old
//! one is kept in `RoamKey.old`. Between the two renames there is no `RoamKey`;
//! [`swap_back`] handles that as well.

use std::{
    ffi::{OsStr, OsString},
    fs, io,
    path::{Path, PathBuf},
    thread,
    time::{Duration, Instant},
};

pub const PROGRAM: &str = "roamkey.exe";

pub fn new_folder(installed: &Path) -> PathBuf {
    with_suffix(installed, ".new")
}

pub fn old_folder(installed: &Path) -> PathBuf {
    with_suffix(installed, ".old")
}

fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut path = path.as_os_str().to_owned();
    path.push(suffix);
    path.into()
}

/// Whether `path` is named like one of the two folders above.
pub fn is_place(path: &Path) -> bool {
    path.is_absolute()
        && path.file_stem().is_some_and(|stem| !stem.is_empty())
        && matches!(
            path.extension().and_then(OsStr::to_str),
            Some("new" | "old")
        )
}

/// Put the new version in place of the installed one.
pub fn swap(installed: &Path, patience: Duration) -> io::Result<()> {
    let (new, old) = (new_folder(installed), old_folder(installed));
    if !new.join(PROGRAM).is_file() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            "the new version is gone",
        ));
    }
    if old.exists() {
        fs::remove_dir_all(&old)?;
    }
    rename(installed, &old, patience)?;
    rename(&new, installed, patience).inspect_err(|_| {
        if let Err(e) = rename(&old, installed, patience) {
            log::error!("cannot rename {} back: {e}", old.display());
        }
    })
}

/// Put the old version in place again, wherever [`swap`] was cut off. `spare`
/// is another copy of it, used if the kept one is gone.
pub fn swap_back(installed: &Path, spare: &Path, patience: Duration) -> io::Result<()> {
    let (new, old) = (new_folder(installed), old_folder(installed));
    if !old.join(PROGRAM).is_file() {
        if !spare.join(PROGRAM).is_file() {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                "the old version is gone",
            ));
        }
        // Copy it to the side first, so that `installed` is never incomplete.
        if old.exists() {
            fs::remove_dir_all(&old)?;
        }
        copy_tree(spare, &old)?;
    }
    if installed.exists() {
        if new.exists() {
            fs::remove_dir_all(&new)?;
        }
        rename(installed, &new, patience)?;
    }
    rename(&old, installed, patience).inspect_err(|_| {
        if new.exists() {
            let _ = rename(&new, installed, patience);
        }
    })
}

/// Virus scanners and the like keep files open for a moment, during which the
/// folder cannot be renamed.
fn rename(from: &Path, to: &Path, patience: Duration) -> io::Result<()> {
    let deadline = Instant::now() + patience;
    loop {
        match fs::rename(from, to) {
            Err(e) if e.kind() == io::ErrorKind::NotFound || Instant::now() >= deadline => {
                return Err(e);
            }
            Err(_) => thread::sleep(Duration::from_millis(200)),
            Ok(()) => return Ok(()),
        }
    }
}

/// Copy the files and folders in `from` to `to`, which must not exist.
pub fn copy_tree(from: &Path, to: &Path) -> io::Result<()> {
    fs::create_dir(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_tree(&entry.path(), &target)?;
        } else {
            fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}

/// Bytes in the files of `dir`.
pub fn size(dir: &Path) -> io::Result<u64> {
    let mut total = 0;
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        total += if entry.file_type()?.is_dir() {
            size(&entry.path())?
        } else {
            entry.metadata()?.len()
        };
    }
    Ok(total)
}

/// A command line that the usual Windows parsing splits into `program` and
/// `args` again.
pub fn command_line(program: &OsStr, args: &[OsString]) -> String {
    // A program is taken up to the next quote, without escapes.
    let mut line = format!("\"{}\"", program.to_string_lossy());
    for arg in args {
        line.push(' ');
        quote(&arg.to_string_lossy(), &mut line);
    }
    line
}

fn quote(arg: &str, line: &mut String) {
    if !arg.is_empty() && !arg.contains([' ', '\t', '\n', '"']) {
        line.push_str(arg);
        return;
    }
    line.push('"');
    let mut backslashes = 0;
    for c in arg.chars() {
        match c {
            '\\' => backslashes += 1,
            // Backslashes count as escapes only in front of a quote.
            '"' => {
                line.extend(std::iter::repeat_n('\\', backslashes + 1));
                backslashes = 0;
            }
            _ => backslashes = 0,
        }
        line.push(c);
    }
    line.extend(std::iter::repeat_n('\\', backslashes));
    line.push('"');
}

#[cfg(test)]
mod tests {
    use super::{super::tests::Scratch, *};

    /// An installation at version "old" with version "new" waiting.
    struct Folders {
        scratch: Scratch,
        installed: PathBuf,
    }

    impl Folders {
        fn new() -> Self {
            let scratch = Scratch::new();
            let installed = scratch.0.join("RoamKey");
            make(&installed, "old");
            make(&new_folder(&installed), "new");
            Self { scratch, installed }
        }

        fn spare(&self) -> PathBuf {
            self.scratch.0.join("helper")
        }

        fn swap(&self) -> io::Result<()> {
            swap(&self.installed, Duration::ZERO)
        }

        fn swap_back(&self) -> io::Result<()> {
            swap_back(&self.installed, &self.spare(), Duration::ZERO)
        }

        fn installed(&self) -> String {
            version(&self.installed)
        }
    }

    fn make(folder: &Path, version: &str) {
        fs::create_dir_all(folder.join("share/icons")).unwrap();
        fs::write(folder.join(PROGRAM), version).unwrap();
        fs::write(folder.join("share/icons/a.svg"), version).unwrap();
    }

    fn version(folder: &Path) -> String {
        fs::read_to_string(folder.join(PROGRAM)).unwrap_or_default()
    }

    #[test]
    fn swapping_and_going_back() {
        let folders = Folders::new();
        folders.swap().unwrap();
        assert_eq!(folders.installed(), "new");
        assert_eq!(version(&old_folder(&folders.installed)), "old");
        assert!(!new_folder(&folders.installed).exists());

        folders.swap_back().unwrap();
        assert_eq!(folders.installed(), "old");
        assert_eq!(version(&new_folder(&folders.installed)), "new");
        assert!(!old_folder(&folders.installed).exists());
    }

    #[test]
    fn remains_of_an_earlier_update_do_not_stop_it() {
        let folders = Folders::new();
        make(&old_folder(&folders.installed), "older");
        folders.swap().unwrap();
        assert_eq!(version(&old_folder(&folders.installed)), "old");
    }

    #[test]
    fn nothing_happens_without_a_new_version() {
        let folders = Folders::new();
        fs::remove_dir_all(new_folder(&folders.installed)).unwrap();
        folders.swap().unwrap_err();
        assert_eq!(folders.installed(), "old");
    }

    #[test]
    fn a_power_cut_between_the_renames_is_repaired() {
        let folders = Folders::new();
        fs::rename(&folders.installed, old_folder(&folders.installed)).unwrap();
        folders.swap_back().unwrap();
        assert_eq!(folders.installed(), "old");
    }

    #[test]
    fn the_spare_copy_replaces_a_lost_old_version() {
        let folders = Folders::new();
        copy_tree(&folders.installed, &folders.spare()).unwrap();
        folders.swap().unwrap();
        fs::remove_dir_all(old_folder(&folders.installed)).unwrap();
        folders.swap_back().unwrap();
        assert_eq!(folders.installed(), "old");
        assert!(folders.installed.join("share/icons/a.svg").is_file());
    }

    #[test]
    fn a_new_version_stays_if_there_is_nothing_to_go_back_to() {
        let folders = Folders::new();
        folders.swap().unwrap();
        fs::remove_dir_all(old_folder(&folders.installed)).unwrap();
        folders.swap_back().unwrap_err();
        assert_eq!(folders.installed(), "new");
    }

    #[test]
    fn only_our_names_are_places() {
        let dir = std::env::temp_dir();
        let installed = dir.join("RoamKey");
        assert!(is_place(&new_folder(&installed)));
        assert!(is_place(&old_folder(&installed)));
        assert!(!is_place(&installed));
        assert!(!is_place(&dir));
        assert!(!is_place(&dir.join(".old")));
        assert!(!is_place(Path::new("RoamKey.old")));
    }

    #[test]
    fn sizes_add_up() {
        let folders = Folders::new();
        assert_eq!(size(&folders.installed).unwrap(), 6);
    }

    #[test]
    fn arguments_survive_the_command_line() {
        let line = |args: &[&str]| {
            let args: Vec<OsString> = args.iter().map(OsString::from).collect();
            command_line(OsStr::new(r"C:\Program Files\a.exe"), &args)
        };
        assert_eq!(line(&[]), r#""C:\Program Files\a.exe""#);
        assert_eq!(
            line(&["daemon", "", r"C:\a b\", r"C:\ab\", r#"say "hi\""#]),
            r#""C:\Program Files\a.exe" daemon "" "C:\a b\\" C:\ab\ "say \"hi\\\"""#
        );
    }
}
