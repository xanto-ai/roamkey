//! macOS: the `.app` in a disk image replaces the installed one in a single
//! step (T05). The swapper runs from the installed program itself; a running
//! program does not mind being moved or deleted.

use std::{
    ffi::{CString, OsStr, OsString},
    fs::{self, File},
    io::{self, Read},
    mem,
    os::unix::{ffi::OsStrExt, fs::MetadataExt, process::CommandExt},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    thread,
    time::{Duration, Instant, SystemTime},
};

use roamkey_ipc::update::{UpdateError, UpdateSupport};

use super::{Started, System, journal::Journal, journal::Relaunch, remove_tree};
use crate::{
    autostart::app_bundle,
    file_transfer::tls::random_u64,
    update::{keys, version::Version},
};

const IDENTIFIER: &str = "com.roamkey.RoamKey";
const APP: &str = "RoamKey.app";
/// Followed by 16 hex digits: a hidden folder next to the installed program,
/// so that both are on the same volume.
const STAGING_PREFIX: &str = ".RoamKey-update-";
/// For any of the system's tools; they normally take a few seconds.
const TOOL_LIMIT: Duration = Duration::from_secs(180);

pub(super) struct MacOs;

/// Whose signature a new version needs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Publisher {
    /// The Apple developer team of the installed program.
    Team(String),
    /// Anything intact, for test builds.
    Anyone,
}

impl System for MacOs {
    fn installed(&self) -> Result<PathBuf, UpdateSupport> {
        let exe = std::env::current_exe()
            .and_then(fs::canonicalize)
            .map_err(|_| UpdateSupport::NotInstalled)?;
        locate(&exe)
    }

    fn os_version(&self) -> Option<String> {
        let mut text = [0u8; 32];
        let mut size = text.len();
        // SAFETY: `size` is the size of the buffer.
        let result = unsafe {
            libc::sysctlbyname(
                c"kern.osproductversion".as_ptr(),
                text.as_mut_ptr().cast(),
                &mut size,
                std::ptr::null_mut(),
                0,
            )
        };
        let text = text[..size.min(32)].split(|&b| b == 0).next()?;
        (result == 0).then(|| String::from_utf8_lossy(text).into_owned())
    }

    fn free_space(&self, path: &Path) -> io::Result<u64> {
        let volume = volume(path)?;
        Ok(volume.f_bavail * u64::from(volume.f_bsize))
    }

    fn version_of(&self, installed: &Path) -> Option<Version> {
        bundle_version(installed).ok()?.parse().ok()
    }

    fn places(&self, installed: &Path) -> Vec<PathBuf> {
        let folder = format!("{STAGING_PREFIX}{:016x}", random_u64());
        vec![installed.with_file_name(folder).join(APP)]
    }

    fn unpack(
        &self,
        file: &Path,
        version: Version,
        installed: &Path,
        staged: &Path,
        work_dir: &Path,
    ) -> Result<(), UpdateError> {
        let publisher = required_publisher(installed)?;
        unpack(file, version, staged, work_dir, &publisher)
    }

    fn remove_place(&self, place: &Path) -> bool {
        match staging_folder(place) {
            Some(folder) => remove_tree(folder),
            None => {
                log::warn!("{} is not ours to remove", place.display());
                true
            }
        }
    }

    fn clean_work_dir(&self, work_dir: &Path) -> bool {
        unmount(&mount_point(work_dir))
    }

    fn swapper(&self, installed: &Path, _work_dir: &Path) -> PathBuf {
        executable(installed)
    }

    fn spawn(&self, program: &Path, args: &[OsString], dir: &Path) -> io::Result<Box<dyn Started>> {
        let mut command = Command::new(program);
        command
            .args(args)
            .current_dir(dir)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        // SAFETY: `setsid` may be called between fork and exec.
        unsafe {
            command.pre_exec(|| match libc::setsid() {
                -1 => Err(io::Error::last_os_error()),
                _ => Ok(()),
            });
        }
        Ok(Box::new(command.spawn()?))
    }

    fn running(&self, installed: &Path) -> Vec<u32> {
        let own = std::process::id();
        processes()
            .into_iter()
            .filter(|&pid| pid != own && is_mine(pid))
            .filter(|&pid| program_of(pid).is_some_and(|program| program.starts_with(installed)))
            .collect()
    }

    fn is_unknown(&self, pid: u32) -> bool {
        // SAFETY: signal 0 only asks whether the process exists.
        unsafe { libc::kill(pid as libc::pid_t, 0) == 0 && program_of(pid).is_none() }
    }

    fn end(&self, pid: u32, installed: &Path, force: bool) {
        // Checked again right here, in case the number is in use for another
        // process by now.
        if program_of(pid).is_some_and(|program| program.starts_with(installed)) {
            let signal = if force { libc::SIGKILL } else { libc::SIGTERM };
            // SAFETY: plain system call.
            unsafe { libc::kill(pid as libc::pid_t, signal) };
        }
    }

    fn swap(&self, journal: &mut Journal, _journal_path: &Path) -> io::Result<()> {
        exchange(&journal.installed, &journal.staged)
    }

    fn swap_back(&self, journal: &mut Journal, _journal_path: &Path) -> io::Result<()> {
        exchange(&journal.installed, &journal.staged)
    }

    fn open(&self, installed: &Path, relaunch: &Relaunch) -> io::Result<()> {
        match relaunch {
            Relaunch::App { hidden } => {
                let args = open_arguments(installed, *hidden);
                // The system can take a moment to notice the exchange.
                let mut result = run("/usr/bin/open", &args);
                for _ in 0..3 {
                    if result.is_ok() {
                        break;
                    }
                    thread::sleep(Duration::from_secs(1));
                    result = run("/usr/bin/open", &args);
                }
                result.map(drop)
            }
            Relaunch::Daemon { args } => {
                let args: Vec<OsString> = args.iter().map(OsString::from).collect();
                let dir = std::env::current_dir().unwrap_or_else(|_| "/".into());
                self.spawn(&executable(installed), &args, &dir).map(drop)
            }
        }
    }

    fn finish(&self, _installed: &Path) {}
}

impl Started for Child {
    fn has_ended(&mut self) -> bool {
        !matches!(self.try_wait(), Ok(None))
    }

    fn kill(&mut self) {
        let _ = Child::kill(self);
        let _ = self.wait();
    }
}

/// The installed `.app` that `exe` is in, if it can be replaced.
pub(super) fn locate(exe: &Path) -> Result<PathBuf, UpdateSupport> {
    let app = app_bundle(exe).ok_or(UpdateSupport::NotInstalled)?;
    let translocated = exe.iter().any(|part| part == "AppTranslocation");
    let read_only = volume(&app).is_ok_and(|volume| volume.f_flags & libc::MNT_RDONLY as u32 != 0);
    if translocated || read_only {
        return Err(UpdateSupport::DiskImage);
    }
    let folder = app.parent().ok_or(UpdateSupport::NotInstalled)?;
    if is_writable(folder) && is_writable(&app) && is_owned(&app) {
        Ok(app)
    } else {
        Err(UpdateSupport::NotWritable)
    }
}

fn is_writable(path: &Path) -> bool {
    let Ok(path) = c_path(path) else { return false };
    // SAFETY: `path` is a valid string.
    unsafe { libc::access(path.as_ptr(), libc::W_OK | libc::X_OK) == 0 }
}

fn is_owned(path: &Path) -> bool {
    // SAFETY: plain system call.
    fs::metadata(path).is_ok_and(|meta| meta.uid() == unsafe { libc::geteuid() })
}

fn volume(path: &Path) -> io::Result<libc::statfs> {
    let path = c_path(path)?;
    // SAFETY: `statfs` is plain data and filled in by the call.
    unsafe {
        let mut volume: libc::statfs = mem::zeroed();
        match libc::statfs(path.as_ptr(), &mut volume) {
            0 => Ok(volume),
            _ => Err(io::Error::last_os_error()),
        }
    }
}

fn c_path(path: &Path) -> io::Result<CString> {
    Ok(CString::new(path.as_os_str().as_bytes())?)
}

fn executable(app: &Path) -> PathBuf {
    app.join("Contents/MacOS/roamkey")
}

/// The folder made for `place`, if it is named like one of ours.
fn staging_folder(place: &Path) -> Option<&Path> {
    let folder = place.parent()?;
    let number = folder.file_name()?.to_str()?.strip_prefix(STAGING_PREFIX)?;
    let ours = place.is_absolute()
        && place.file_name() == Some(OsStr::new(APP))
        && number.len() == 16
        && number.bytes().all(|b| b.is_ascii_hexdigit());
    ours.then_some(folder)
}

fn exchange(a: &Path, b: &Path) -> io::Result<()> {
    let (a, b) = (c_path(a)?, c_path(b)?);
    // SAFETY: both are valid strings. Fails, changing nothing, on a file
    // system that cannot do this in one step.
    match unsafe { libc::renamex_np(a.as_ptr(), b.as_ptr(), libc::RENAME_SWAP) } {
        0 => Ok(()),
        _ => Err(io::Error::last_os_error()),
    }
}

fn processes() -> Vec<u32> {
    // SAFETY: the size passed is the size of the buffer.
    unsafe {
        let count = libc::proc_listallpids(std::ptr::null_mut(), 0).max(0) as usize;
        // Some may have started in between.
        let mut pids = vec![0 as libc::pid_t; count + 256];
        let size = mem::size_of_val(&pids[..]) as libc::c_int;
        let count = libc::proc_listallpids(pids.as_mut_ptr().cast(), size).max(0) as usize;
        pids.truncate(count);
        pids.into_iter().map(|pid| pid as u32).collect()
    }
}

/// Another user may have the same installation open. That cannot be ended and
/// does not get in the way.
fn is_mine(pid: u32) -> bool {
    // SAFETY: the size passed is the size of the buffer, which is plain data.
    unsafe {
        let mut info: libc::proc_bsdinfo = mem::zeroed();
        let size = mem::size_of_val(&info) as libc::c_int;
        let got = libc::proc_pidinfo(
            pid as libc::c_int,
            libc::PROC_PIDTBSDINFO,
            0,
            (&raw mut info).cast(),
            size,
        );
        got == size && info.pbi_uid == libc::geteuid()
    }
}

fn program_of(pid: u32) -> Option<PathBuf> {
    let mut path = vec![0u8; libc::PROC_PIDPATHINFO_MAXSIZE as usize];
    // SAFETY: the size passed is the size of the buffer.
    let length = unsafe {
        libc::proc_pidpath(
            pid as libc::c_int,
            path.as_mut_ptr().cast(),
            path.len() as u32,
        )
    };
    let path = path.get(..usize::try_from(length).ok()?)?;
    (!path.is_empty()).then(|| OsStr::from_bytes(path).into())
}

/// Arguments for `open`, which passes on the environment of this process.
pub(super) fn open_arguments(app: &Path, hidden: bool) -> Vec<&OsStr> {
    let mut args = vec!["-n".as_ref()];
    if hidden {
        args.push("-g".as_ref());
    }
    args.push(app.as_os_str());
    if hidden {
        args.extend(["--args", "--hidden"].map(OsStr::new));
    }
    args
}

/// The publisher a new version must have to replace `installed`.
fn required_publisher(installed: &Path) -> Result<Publisher, UpdateError> {
    let details = run(
        "/usr/bin/codesign",
        &[
            "--display".as_ref(),
            "--verbose=2".as_ref(),
            installed.as_ref(),
        ],
    )
    .map_err(|e| {
        log::warn!("cannot read the signature of this program: {e}");
        UpdateError::Publisher
    })?;
    match team(&details) {
        Some(team) => Ok(Publisher::Team(team)),
        None if keys::test_value("ROAMKEY_UPDATE_ALLOW_UNSIGNED").as_deref() == Some("1") => {
            log::warn!("test build: accepting a new version of any publisher");
            Ok(Publisher::Anyone)
        }
        None => {
            log::warn!("this program is not signed by a publisher, so a new one cannot be checked");
            Err(UpdateError::Publisher)
        }
    }
}

/// The team in the output of `codesign --display`.
pub(super) fn team(details: &str) -> Option<String> {
    let team = details
        .lines()
        .find_map(|line| line.strip_prefix("TeamIdentifier="))?;
    // "not set" without one.
    let valid = team.len() == 10 && team.bytes().all(|b| b.is_ascii_alphanumeric());
    valid.then(|| team.to_owned())
}

/// What `codesign` has to find: issued by Apple for distribution outside the
/// App Store, to `team`, and signed as RoamKey.
pub(super) fn requirement(team: &str) -> String {
    format!(
        "=anchor apple generic \
         and certificate 1[field.1.2.840.113635.100.6.2.6] exists \
         and certificate leaf[field.1.2.840.113635.100.6.1.13] exists \
         and certificate leaf[subject.OU] = \"{team}\" \
         and identifier \"{IDENTIFIER}\""
    )
}

pub(super) fn unpack(
    file: &Path,
    version: Version,
    staged: &Path,
    work_dir: &Path,
    publisher: &Publisher,
) -> Result<(), UpdateError> {
    let failed = |e: io::Error| {
        log::warn!("cannot unpack {}: {e}", file.display());
        UpdateError::Install
    };
    let folder = staging_folder(staged).ok_or(UpdateError::Install)?;
    fs::create_dir(folder).map_err(failed)?;
    copy_from_image(file, staged, &mount_point(work_dir)).map_err(failed)?;
    verify(staged, version, publisher)?;
    // Otherwise the system may keep using what it remembers of the old one,
    // which was at the same place.
    if let Err(e) = File::open(staged).and_then(|app| app.set_modified(SystemTime::now())) {
        log::debug!("cannot touch {}: {e}", staged.display());
    }
    // SAFETY: plain system call. The exchange must not reach the disk before
    // the files do.
    unsafe { libc::sync() };
    Ok(())
}

fn mount_point(work_dir: &Path) -> PathBuf {
    work_dir.join("mount")
}

fn copy_from_image(image: &Path, staged: &Path, mount: &Path) -> io::Result<()> {
    if !unmount(mount) {
        return Err(io::Error::other(format!("{} is in use", mount.display())));
    }
    fs::create_dir(mount)?;
    let mut args: Vec<&OsStr> = ["attach", "-readonly", "-nobrowse", "-noautoopen"]
        .map(OsStr::new)
        .to_vec();
    args.extend(["-mountpoint".as_ref(), mount.as_os_str(), image.as_os_str()]);
    let result = run("/usr/bin/hdiutil", &args)
        .and_then(|_| only_app(mount))
        .and_then(|app| {
            let args = ["--noqtn".as_ref(), app.as_os_str(), staged.as_os_str()];
            run("/usr/bin/ditto", &args)
        });
    if !unmount(mount) {
        // Removed at the next start or update.
        log::warn!("cannot unmount {}", mount.display());
    }
    result.map(drop)
}

/// The application in the disk image; the other entries are a link to the
/// Applications folder and the like.
fn only_app(mount: &Path) -> io::Result<PathBuf> {
    let mut apps = Vec::new();
    for entry in fs::read_dir(mount)? {
        let entry = entry?;
        let path = entry.path();
        if entry.file_type()?.is_dir() && path.extension() == Some(OsStr::new("app")) {
            apps.push(path);
        }
    }
    match <[PathBuf; 1]>::try_from(apps) {
        Ok([app]) => Ok(app),
        Err(apps) => Err(io::Error::other(format!(
            "expected one application, found {}",
            apps.len()
        ))),
    }
}

/// Unmount and remove `mount`; true if it is gone.
fn unmount(mount: &Path) -> bool {
    for attempt in 0..5 {
        let Ok(meta) = fs::symlink_metadata(mount) else {
            return true;
        };
        let mounted = mount
            .parent()
            .and_then(|parent| fs::metadata(parent).ok())
            .is_some_and(|parent| parent.dev() != meta.dev());
        if mounted {
            let mut args = vec!["detach".as_ref(), mount.as_os_str()];
            // Something, like the search index, may be looking at it.
            if attempt >= 2 {
                args.push("-force".as_ref());
            }
            if let Err(e) = run("/usr/bin/hdiutil", &args) {
                log::debug!("cannot detach {}: {e}", mount.display());
                thread::sleep(Duration::from_millis(500));
                continue;
            }
        }
        // Never more than an empty folder.
        if fs::remove_dir(mount).is_ok() {
            return true;
        }
        thread::sleep(Duration::from_millis(200));
    }
    false
}

/// Whether `app` is intact, from `publisher`, and `version`.
fn verify(app: &Path, version: Version, publisher: &Publisher) -> Result<(), UpdateError> {
    let mut args: Vec<OsString> = ["--verify", "--deep", "--strict"]
        .map(OsString::from)
        .to_vec();
    if let Publisher::Team(team) = publisher {
        args.push(format!("-R{}", requirement(team)).into());
    }
    args.push(app.into());
    let args: Vec<&OsStr> = args.iter().map(OsString::as_os_str).collect();
    run("/usr/bin/codesign", &args).map_err(|e| {
        log::error!("the new version is not signed by our publisher: {e}");
        UpdateError::Publisher
    })?;
    match bundle_version(app) {
        Ok(found) if found == version.to_string() => Ok(()),
        found => {
            log::error!("expected version {version} in the disk image, found {found:?}");
            Err(UpdateError::Corrupt)
        }
    }
}

fn bundle_version(app: &Path) -> io::Result<String> {
    let info = app.join("Contents/Info.plist");
    let args = ["-extract", "CFBundleShortVersionString", "raw", "-o", "-"];
    let mut args: Vec<&OsStr> = args.map(OsStr::new).to_vec();
    args.push(info.as_os_str());
    run("/usr/bin/plutil", &args).map(|version| version.trim().to_owned())
}

/// Run one of the system's tools and return what it printed.
fn run(program: &str, args: &[&OsStr]) -> io::Result<String> {
    let (mut output, stdout) = io::pipe()?;
    let stderr = stdout.try_clone()?;
    let mut child = {
        // Dropping the command closes this process's ends of the pipe, without
        // which reading it would never finish.
        let mut command = Command::new(program);
        command.args(args).stdin(Stdio::null());
        command.stdout(stdout).stderr(stderr);
        command.spawn()?
    };
    let reader = thread::spawn(move || {
        let mut text = Vec::new();
        let _ = output.read_to_end(&mut text);
        String::from_utf8_lossy(&text).into_owned()
    });
    let deadline = Instant::now() + TOOL_LIMIT;
    let status = loop {
        if let Some(status) = child.try_wait()? {
            break status;
        }
        if Instant::now() >= deadline {
            child.kill()?;
            child.wait()?;
            return Err(io::Error::new(
                io::ErrorKind::TimedOut,
                format!("{program} takes too long"),
            ));
        }
        thread::sleep(Duration::from_millis(10));
    };
    let text = reader.join().unwrap_or_default();
    if status.success() {
        Ok(text)
    } else {
        Err(io::Error::other(format!(
            "{program} failed ({status}): {}",
            text.trim()
        )))
    }
}
