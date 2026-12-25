//! Replacing the installed program (U08) and going back if the new one does
//! not start (U09). Everything here blocks: call it off the runtime.
//!
//! The steps are the same on every system and live here; what differs is
//! behind [`System`]:
//!
//! 1. [`stage`] unpacks and checks the new version next to the installed one.
//! 2. [`launch_swap`] writes the journal and starts this program again as the
//!    "swapper", which outlives the daemon and its frontend.
//! 3. [`apply`], in the swapper, waits for them to end, swaps the two copies,
//!    opens the new version and waits for its [`confirm`]. Without one it puts
//!    the old version back.
//! 4. [`startup`], in whichever version runs next, reads what happened.

use std::{
    env,
    ffi::OsString,
    fs::{self, File, TryLockError},
    io,
    path::{Path, PathBuf},
    sync::{Mutex, MutexGuard},
    thread,
    time::{Duration, Instant},
};

use roamkey_ipc::update::{UpdateError, UpdateSupport};

use super::{feed::Package, keys, version::Version};

#[cfg(any(windows, test))]
mod folders;
pub mod journal;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(windows)]
mod windows;

use journal::{Journal, Relaunch, Status};

/// First argument that turns this program into the one that swaps the
/// installed copies; the second is the path of the journal.
pub const APPLY_ARGUMENT: &str = "--roamkey-apply-update";

/// Environment variable in which a frontend tells the daemon it starts its
/// process id. Read it with [`gui_pid`].
pub const GUI_PID_VARIABLE: &str = "ROAMKEY_GUI_PID";

/// Needed on top of the size of the installer, for the unpacked program.
const SPARE_BYTES: u64 = 400 * 1024 * 1024;

/// A checked new version, unpacked next to the installed one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Staged {
    pub version: Version,
    /// The installed program: the `.app` on macOS, its folder on Windows.
    pub installed: PathBuf,
    /// The new one.
    pub staged: PathBuf,
}

/// What happened to the last installation, found when the program starts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Startup {
    /// Nothing was being installed.
    Nothing,
    /// This is the new version, running for the first time: call [`confirm`]
    /// once it works.
    Confirm(Journal),
    /// Finished, or gone back to the old version. Report `Journal::status`.
    Ended(Journal),
}

/// What replacing the program takes on one kind of system.
trait System: Sync {
    /// The installed program this process belongs to, if it can be replaced.
    fn installed(&self) -> Result<PathBuf, UpdateSupport>;

    /// For example `15.2`.
    fn os_version(&self) -> Option<String>;

    /// Bytes this user can still write to the volume of the existing `path`.
    fn free_space(&self, path: &Path) -> io::Result<u64>;

    fn version_of(&self, installed: &Path) -> Option<Version>;

    /// Paths next to `installed` that an update uses, starting with the one
    /// for the new version. They are recorded before anything is written, and
    /// only recorded paths are ever deleted.
    fn places(&self, installed: &Path) -> Vec<PathBuf>;

    /// Unpack `file` to `staged` and check its publisher and version.
    fn unpack(
        &self,
        file: &Path,
        version: Version,
        installed: &Path,
        staged: &Path,
        work_dir: &Path,
    ) -> Result<(), UpdateError>;

    /// Remove one of [`System::places`]; false if something is left.
    fn remove_place(&self, place: &Path) -> bool;

    /// Remove what [`System::unpack`] left in `work_dir`; false if something
    /// is left.
    fn clean_work_dir(&self, work_dir: &Path) -> bool;

    /// The program to run as the swapper.
    fn swapper(&self, installed: &Path, work_dir: &Path) -> PathBuf;

    /// Start a program that lives on when this process and its session end,
    /// with the environment of this process but none of its open files.
    fn spawn(&self, program: &Path, args: &[OsString], dir: &Path) -> io::Result<Box<dyn Started>>;

    /// Processes of this user, other than this one, whose program lies in
    /// `installed`.
    fn running(&self, installed: &Path) -> Vec<u32>;

    /// Whether `pid` runs but its program cannot be told.
    fn is_unknown(&self, pid: u32) -> bool;

    /// End `pid` if its program lies in `installed`: ask it, or `force` it.
    fn end(&self, pid: u32, installed: &Path, force: bool);

    /// Put the new version in place of the installed one, which is kept. On an
    /// error the installed one is still, or again, in place if at all possible.
    fn swap(&self, journal: &mut Journal, journal_path: &Path) -> io::Result<()>;

    /// Undo [`System::swap`], also if it was cut off halfway.
    fn swap_back(&self, journal: &mut Journal, journal_path: &Path) -> io::Result<()>;

    fn open(&self, installed: &Path, relaunch: &Relaunch) -> io::Result<()>;

    /// The installation is over, whatever came of it: withdraw precautions
    /// taken by [`System::swap`].
    fn finish(&self, installed: &Path);
}

/// A process started by [`System::spawn`].
trait Started {
    fn has_ended(&mut self) -> bool;
    fn kill(&mut self);
}

/// `None` where RoamKey cannot replace itself.
fn system() -> Option<&'static dyn System> {
    #[cfg(target_os = "macos")]
    return Some(&macos::MacOs);
    #[cfg(windows)]
    return Some(&windows::Windows);
    #[cfg(not(any(target_os = "macos", windows)))]
    None
}

/// How long things may take; shorter in tests.
struct Timing {
    /// For RoamKey to end by itself.
    exit: Duration,
    /// For a process to end after being asked, and again after being forced.
    end: Duration,
    /// For the new version to confirm that it works.
    confirm: Duration,
    /// For the swapper to come up.
    swapper: Duration,
    /// For another process to finish with the journal at startup.
    settle: Duration,
    poll: Duration,
}

const TIMING: Timing = Timing {
    exit: Duration::from_secs(10),
    end: Duration::from_secs(5),
    confirm: Duration::from_secs(40),
    // The first start of a freshly copied program can be held up by a scan.
    swapper: Duration::from_secs(20),
    settle: Duration::from_secs(2),
    poll: Duration::from_millis(200),
};

/// Whether this copy can be replaced. Only looks; changes nothing.
pub fn support() -> UpdateSupport {
    let Some(system) = system() else {
        return UpdateSupport::Platform;
    };
    match system.installed() {
        Err(reason) => reason,
        Ok(_) if keys::trusted().is_empty() => UpdateSupport::NoKeys,
        Ok(_) => UpdateSupport::Yes,
    }
}

/// Whether `package` can be installed here: system version, space for the
/// download in `download_dir` and for the unpacked program, permission.
pub fn preflight(package: &Package, download_dir: &Path) -> Result<(), UpdateError> {
    preflight_with(system().ok_or(UpdateError::Other)?, package, download_dir)
}

fn preflight_with(
    system: &dyn System,
    package: &Package,
    download_dir: &Path,
) -> Result<(), UpdateError> {
    let installed = installed(system)?;
    match system.os_version() {
        Some(version) => {
            let old = compare_dotted(&version, &package.min_os).ok_or(UpdateError::BadInfo)?;
            if old.is_lt() {
                log::warn!("needs system {}, this is {version}", package.min_os);
                return Err(UpdateError::SystemTooOld);
            }
        }
        // The installed version runs, so do not refuse for this.
        None => log::warn!("cannot tell the system version"),
    }
    let needed = package.size.saturating_add(SPARE_BYTES);
    for dir in [download_dir, installed.parent().unwrap_or(&installed)] {
        // The download folder does not have to exist yet.
        let dir = dir.ancestors().find(|dir| dir.is_dir()).unwrap_or(dir);
        match system.free_space(dir) {
            Ok(free) if free < needed => {
                log::warn!(
                    "{} has {free} bytes free, {needed} are needed",
                    dir.display()
                );
                return Err(UpdateError::NoSpace);
            }
            Ok(_) => {}
            Err(e) => log::warn!("cannot tell the free space of {}: {e}", dir.display()),
        }
    }
    Ok(())
}

fn installed(system: &dyn System) -> Result<PathBuf, UpdateError> {
    system.installed().map_err(|reason| {
        log::warn!("this copy cannot be replaced: {reason:?}");
        match reason {
            UpdateSupport::NotWritable | UpdateSupport::DiskImage => UpdateError::NotWritable,
            _ => UpdateError::Other,
        }
    })
}

/// Compare version numbers of any length, a missing part counting as 0.
/// `None` if either is something else.
fn compare_dotted(a: &str, b: &str) -> Option<std::cmp::Ordering> {
    let parts = |text: &str| {
        let mut parts = text
            .split('.')
            .map(|part| part.parse::<u32>().ok())
            .collect::<Option<Vec<_>>>()?;
        while parts.last() == Some(&0) {
            parts.pop();
        }
        Some(parts)
    };
    Some(parts(a)?.cmp(&parts(b)?))
}

/// The same as [`super::store::Store::download_dir`].
fn download_dir(work_dir: &Path) -> PathBuf {
    work_dir.join("download")
}

/// Unpack `file`, a download that matched its checksum, next to the installed
/// program, and check that its publisher is the one of this program and its
/// version is `version`. Leaves nothing behind on an error.
pub fn stage(file: &Path, version: Version, work_dir: &Path) -> Result<Staged, UpdateError> {
    if version <= Version::current() {
        return Err(UpdateError::NotOffered);
    }
    stage_with(system().ok_or(UpdateError::Other)?, file, version, work_dir)
}

fn stage_with(
    system: &dyn System,
    file: &Path,
    version: Version,
    work_dir: &Path,
) -> Result<Staged, UpdateError> {
    let installed = installed(system)?;
    let mut leftovers = Leftovers::lock();
    leftovers.generation += 1;
    leftovers.work_dir = Some(work_dir.to_owned());
    if !clean(system, work_dir) {
        log::warn!("remains of an earlier update are in the way");
        return Err(UpdateError::Install);
    }
    let places = system.places(&installed);
    let staged = places[0].clone();
    record_places(work_dir, &places).map_err(|e| {
        log::warn!("cannot write to {}: {e}", work_dir.display());
        UpdateError::Install
    })?;
    if let Err(error) = system.unpack(file, version, &installed, &staged, work_dir) {
        clean(system, work_dir);
        return Err(error);
    }
    log::info!("version {version} is ready in {}", staged.display());
    Ok(Staged {
        version,
        installed,
        staged,
    })
}

/// Remove what [`stage`] made.
pub fn discard(staged: &Staged) {
    let Some(system) = system() else { return };
    let leftovers = Leftovers::lock();
    let done = match &leftovers.work_dir {
        Some(work_dir) => clean(system, work_dir),
        None => system.remove_place(&staged.staged),
    };
    if !done {
        log::warn!("could not remove all of {}", staged.staged.display());
    }
}

/// Guards what [`stage`] made against the thread that removes leftovers.
struct Leftovers {
    /// Goes up with every [`stage`].
    generation: u64,
    /// Used by the last [`stage`].
    work_dir: Option<PathBuf>,
}

impl Leftovers {
    fn lock() -> MutexGuard<'static, Self> {
        static LEFTOVERS: Mutex<Leftovers> = Mutex::new(Leftovers {
            generation: 0,
            work_dir: None,
        });
        LEFTOVERS.lock().unwrap_or_else(|e| e.into_inner())
    }
}

fn places_record(work_dir: &Path) -> PathBuf {
    work_dir.join("places.json")
}

fn record_places(work_dir: &Path, places: &[PathBuf]) -> io::Result<()> {
    fs::create_dir_all(work_dir)?;
    journal::write_atomically(&places_record(work_dir), &serde_json::to_vec(places)?)
}

/// Remove everything an update that is over has left. False if some of it
/// could not be removed yet.
fn clean(system: &dyn System, work_dir: &Path) -> bool {
    let journal = Journal::load(&journal::path(work_dir));
    if journal.is_some_and(|journal| !journal.status.is_final()) {
        // Still needed, for the new version or to go back.
        return true;
    }
    let record = places_record(work_dir);
    let places: Vec<PathBuf> = match fs::read(&record) {
        Ok(text) => serde_json::from_slice(&text).unwrap_or_else(|e| {
            log::warn!("ignoring {}: {e}", record.display());
            Vec::new()
        }),
        Err(_) => Vec::new(),
    };
    let mut done = system.clean_work_dir(work_dir);
    for place in places {
        done &= system.remove_place(&place);
    }
    if done {
        let _ = fs::remove_file(&record);
    }
    done
}

/// [`clean`] in the background, repeated while the swapper, or a virus
/// scanner, still uses some of it.
fn clean_later(system: &'static dyn System, work_dir: &Path) {
    let work_dir = work_dir.to_owned();
    let generation = Leftovers::lock().generation;
    let clean = move || {
        for _ in 0..24 {
            let leftovers = Leftovers::lock();
            if leftovers.generation != generation || clean(system, &work_dir) {
                return;
            }
            drop(leftovers);
            thread::sleep(Duration::from_secs(5));
        }
        log::warn!("leaving remains of the last update for the next start");
    };
    if let Err(e) = thread::Builder::new()
        .name("roamkey-update-cleanup".into())
        .spawn(clean)
    {
        log::warn!("cannot remove remains of the last update: {e}");
    }
}

/// Delete `dir`, never following a link; true if it is gone.
fn remove_tree(dir: &Path) -> bool {
    match fs::symlink_metadata(dir) {
        Err(e) => e.kind() == io::ErrorKind::NotFound,
        Ok(meta) if !meta.is_dir() => {
            log::warn!("{} is not a folder of ours", dir.display());
            false
        }
        Ok(_) => match fs::remove_dir_all(dir) {
            Ok(()) => true,
            Err(e) => {
                log::debug!("cannot remove {} yet: {e}", dir.display());
                false
            }
        },
    }
}

/// Held by the swapper as long as it works. Unlike a process id, it cannot be
/// left behind or mean something else later.
struct Lock {
    file: File,
}

impl Lock {
    /// `None` if another process still has it after `wait`.
    fn take(work_dir: &Path, wait: Duration) -> io::Result<Option<Self>> {
        let file = File::options()
            .create(true)
            .truncate(false)
            .write(true)
            .open(work_dir.join("install.lock"))?;
        let deadline = Instant::now() + wait;
        loop {
            match file.try_lock() {
                Ok(()) => return Ok(Some(Self { file })),
                Err(TryLockError::Error(e)) => return Err(e),
                Err(TryLockError::WouldBlock) if Instant::now() >= deadline => return Ok(None),
                Err(TryLockError::WouldBlock) => thread::sleep(Duration::from_millis(20)),
            }
        }
    }
}

impl Drop for Lock {
    fn drop(&mut self) {
        // Closing the file is not enough: a process being started by another
        // thread has a copy of it for a moment, which would keep the lock.
        let _ = self.file.unlock();
    }
}

/// Process id of the frontend that started this daemon and still runs. `None`
/// for a daemon without one.
pub fn gui_pid() -> Option<u32> {
    let pid = env::var(GUI_PID_VARIABLE).ok()?.parse().ok()?;
    #[cfg(unix)]
    let started_this = std::os::unix::process::parent_id() == pid;
    #[cfg(windows)]
    let started_this = windows::runs_this_program(pid);
    #[cfg(not(any(unix, windows)))]
    let started_this = false;
    started_this.then_some(pid)
}

/// Write the journal into `work_dir` and start the program that swaps the
/// copies. The caller has to end this process, and its frontend, right after.
///
/// Returns once that program is known to work; on an error none is running and
/// the caller can go on.
pub fn launch_swap(
    staged: &Staged,
    run: u64,
    started_by: Option<String>,
    relaunch: Relaunch,
    work_dir: &Path,
) -> Result<(), UpdateError> {
    let system = system().ok_or(UpdateError::Other)?;
    // The swapper gets the path as an argument and may run in another folder.
    let work_dir = std::path::absolute(work_dir).map_err(|_| UpdateError::Install)?;
    let mut journal = Journal {
        run,
        from_version: Version::current(),
        to_version: staged.version,
        status: Status::Swapping,
        error: None,
        installed: staged.installed.clone(),
        staged: staged.staged.clone(),
        started_by,
        relaunch,
        pids: [std::process::id()].into_iter().chain(gui_pid()).collect(),
        begun: false,
        reported: false,
        updated: 0,
    };
    launch_swap_with(system, &mut journal, &work_dir, &TIMING).map_err(|e| {
        log::error!("cannot start replacing the program: {e}");
        UpdateError::Install
    })
}

fn launch_swap_with(
    system: &dyn System,
    journal: &mut Journal,
    work_dir: &Path,
    timing: &Timing,
) -> io::Result<()> {
    let path = journal::path(work_dir);
    journal.save(&path)?;
    let result = start_swapper(system, journal, work_dir, timing);
    if result.is_err() {
        let _ = fs::remove_file(&path);
    }
    result
}

fn start_swapper(
    system: &dyn System,
    journal: &Journal,
    work_dir: &Path,
    timing: &Timing,
) -> io::Result<()> {
    let program = system.swapper(&journal.installed, work_dir);
    // Arguments of a daemon to start again can contain relative paths, so keep
    // the folder - unless it is the one about to be renamed.
    let real = |path: &Path| fs::canonicalize(path).unwrap_or_else(|_| path.to_owned());
    let dir = env::current_dir()
        .ok()
        .filter(|dir| !real(dir).starts_with(real(&journal.installed)))
        .unwrap_or_else(|| work_dir.to_owned());
    let args = [APPLY_ARGUMENT.into(), journal::path(work_dir).into()];
    let mut swapper = system.spawn(&program, &args, &dir)?;
    let deadline = Instant::now() + timing.swapper;
    let problem = loop {
        // It holds the lock while it works.
        match Lock::take(work_dir, Duration::ZERO) {
            Ok(None) => return Ok(()),
            Ok(Some(_)) if swapper.has_ended() => break "ended at once".to_owned(),
            Ok(Some(_)) if Instant::now() >= deadline => break "does not respond".to_owned(),
            Ok(Some(_)) => {}
            Err(e) => break e.to_string(),
        }
        thread::sleep(Duration::from_millis(100));
    };
    swapper.kill();
    Err(io::Error::other(format!(
        "{}: {problem}",
        program.display()
    )))
}

/// Entry point for [`APPLY_ARGUMENT`]; returns the exit code.
pub fn apply(journal: &Path) -> i32 {
    // Not true for what this process starts.
    env::remove_var(GUI_PID_VARIABLE);
    match system() {
        Some(system) if Swapper::run(system, journal, &TIMING) => 0,
        _ => 1,
    }
}

struct Swapper<'a> {
    system: &'a dyn System,
    timing: &'a Timing,
    path: &'a Path,
    journal: Journal,
}

impl Swapper<'_> {
    /// Whether the new version is in place and works.
    fn run(system: &dyn System, path: &Path, timing: &Timing) -> bool {
        let work_dir = path.parent().unwrap_or(path);
        let lock = match Lock::take(work_dir, timing.exit) {
            Ok(Some(lock)) => lock,
            Ok(None) => {
                log::error!("another process is already replacing the program");
                return false;
            }
            Err(e) => {
                log::error!("cannot use {}: {e}", work_dir.display());
                return false;
            }
        };
        let Some(journal) = Journal::load(path) else {
            log::error!("no journal at {}", path.display());
            return false;
        };
        let mut swapper = Swapper {
            system,
            timing,
            path,
            journal,
        };
        if swapper.journal.status.is_final() {
            system.finish(&swapper.journal.installed);
            return swapper.journal.status == Status::Confirmed;
        }
        log::info!(
            "replacing {} {} with {}",
            swapper.journal.installed.display(),
            swapper.journal.from_version,
            swapper.journal.to_version,
        );
        let was_cut_off = std::mem::replace(&mut swapper.journal.begun, true);
        swapper.save();
        let result = if was_cut_off {
            swapper.resume()
        } else {
            swapper.replace()
        };
        // Let go of the lock first: whatever is opened or already running asks
        // for it to see whether the journal is still being worked on.
        drop(lock);
        let confirmed = match result {
            Ok(()) => true,
            Err(Ended { open }) => {
                if open {
                    swapper.open_or_log();
                }
                false
            }
        };
        // The version that is opened removes the other one.
        system.finish(&swapper.journal.installed);
        log::info!("done: {:?}", swapper.journal.status);
        confirmed
    }

    fn replace(&mut self) -> Result<(), Ended> {
        if !self.wait_until_gone(self.timing.exit) && !self.end_all() {
            return Err(self.ended(UpdateError::Install));
        }
        let Self {
            system,
            path,
            journal,
            ..
        } = self;
        if let Err(e) = system.swap(journal, path) {
            log::error!("cannot swap the copies: {e}");
            if !journal.installed.exists() {
                if let Err(e) = system.swap_back(journal, path) {
                    // Left for the next start of the system to repair.
                    log::error!("cannot put the old version back: {e}");
                    return Err(Ended { open: false });
                }
            }
            return Err(self.ended(UpdateError::Install));
        }
        self.journal.status = Status::Starting;
        self.save();
        log::info!("the new version is in place");
        self.open_and_watch()
    }

    /// Carry on after a power cut or the like.
    fn resume(&mut self) -> Result<(), Ended> {
        let present = self.system.version_of(&self.journal.installed);
        log::warn!("was cut off before; the installed version is {present:?}");
        if present == Some(self.journal.to_version) {
            // Starting with the system, it may be on its way already.
            let deadline = Instant::now() + self.timing.exit;
            while !self.is_running() && !self.is_confirmed() && Instant::now() < deadline {
                thread::sleep(self.timing.poll);
            }
            return if self.is_running() || self.is_confirmed() {
                self.watch()
            } else {
                self.open_and_watch()
            };
        }
        let open = present != Some(self.journal.from_version);
        if open {
            if let Err(e) = self.system.swap_back(&mut self.journal, self.path) {
                log::error!("cannot put the old version back: {e}");
                return Err(Ended { open });
            }
        }
        // Unless it had to be put back, it starts with the system as usual.
        self.ended(UpdateError::Interrupted);
        Err(Ended { open })
    }

    fn open_and_watch(&mut self) -> Result<(), Ended> {
        let Journal {
            installed,
            relaunch,
            ..
        } = &self.journal;
        if let Err(e) = self.system.open(installed, relaunch) {
            log::error!("cannot open the new version: {e}");
            return self.go_back();
        }
        self.watch()
    }

    fn watch(&mut self) -> Result<(), Ended> {
        let deadline = Instant::now() + self.timing.confirm;
        while Instant::now() < deadline {
            if self.is_confirmed() {
                return Ok(());
            }
            thread::sleep(self.timing.poll);
        }
        log::error!("the new version did not say that it works");
        self.go_back()
    }

    fn go_back(&mut self) -> Result<(), Ended> {
        self.end_all();
        // It may have said so just before it was ended.
        if self.is_confirmed() {
            self.open_or_log();
            return Ok(());
        }
        if let Err(e) = self.system.swap_back(&mut self.journal, self.path) {
            // The journal still says that the new version is being tried,
            // which is what is installed.
            log::error!("cannot put the old version back: {e}");
            self.journal.error = Some(UpdateError::Install);
            self.save();
            return Err(Ended { open: true });
        }
        log::info!("the old version is back in place");
        Err(self.ended(UpdateError::DidNotStart))
    }

    fn ended(&mut self, error: UpdateError) -> Ended {
        self.journal.status = Status::RolledBack;
        self.journal.error = Some(error);
        self.save();
        Ended { open: true }
    }

    fn save(&mut self) {
        if let Err(e) = self.journal.save(self.path) {
            log::error!("cannot write {}: {e}", self.path.display());
        }
    }

    /// Also remembers it.
    fn is_confirmed(&mut self) -> bool {
        let saved = Journal::load(self.path);
        let confirmed = saved.filter(|saved| saved.status == Status::Confirmed);
        if let Some(saved) = confirmed {
            self.journal = saved;
            return true;
        }
        false
    }

    fn open_or_log(&self) {
        if self.is_running() {
            return;
        }
        let Journal {
            installed,
            relaunch,
            ..
        } = &self.journal;
        if let Err(e) = self.system.open(installed, relaunch) {
            log::error!("cannot open {}: {e}", installed.display());
        }
    }

    fn is_running(&self) -> bool {
        !self.system.running(&self.journal.installed).is_empty()
    }

    fn wait_until_gone(&self, limit: Duration) -> bool {
        let deadline = Instant::now() + limit;
        loop {
            let unknown = |&pid: &u32| self.system.is_unknown(pid);
            if !self.is_running() && !self.journal.pids.iter().any(unknown) {
                return true;
            }
            if Instant::now() >= deadline {
                return !self.is_running();
            }
            thread::sleep(self.timing.poll);
        }
    }

    /// End every RoamKey of this installation; false if one is left.
    fn end_all(&self) -> bool {
        let installed = &self.journal.installed;
        for force in [false, true] {
            let mut told = Vec::new();
            let deadline = Instant::now() + self.timing.end;
            loop {
                let running = self.system.running(installed);
                if running.is_empty() {
                    return true;
                }
                if Instant::now() >= deadline {
                    break;
                }
                // Look again each time: a frontend may restart its daemon.
                for pid in running {
                    if !told.contains(&pid) {
                        log::info!("ending process {pid} (force: {force})");
                        self.system.end(pid, installed, force);
                        told.push(pid);
                    }
                }
                thread::sleep(self.timing.poll);
            }
        }
        log::error!("RoamKey is still running");
        false
    }
}

/// The new version is not in use; `open` says whether to open what is.
struct Ended {
    open: bool,
}

/// What the last installation came to. Repairs a journal whose swapping
/// program was cut off and removes leftovers. Call once per start.
///
/// The outcome of an installation is returned once, and a success only as
/// [`Startup::Confirm`].
pub fn startup(work_dir: &Path) -> Startup {
    match system() {
        Some(system) => startup_with(system, work_dir, Version::current(), &TIMING),
        None => Startup::Nothing,
    }
}

fn startup_with(
    system: &'static dyn System,
    work_dir: &Path,
    own: Version,
    timing: &Timing,
) -> Startup {
    // Right here, before a new download can start.
    remove_tree(&download_dir(work_dir));
    let path = journal::path(work_dir);
    let Some(mut journal) = Journal::load(&path) else {
        clean_later(system, work_dir);
        return Startup::Nothing;
    };
    if !journal.status.is_final() {
        if own == journal.to_version {
            // Also while the status is still `Swapping`: this version runs, so
            // it is in place, and the swapper was cut off before noting it.
            return Startup::Confirm(journal);
        }
        match Lock::take(work_dir, timing.settle) {
            // The user opened RoamKey while it is being replaced. The swapper
            // will end this process.
            Ok(None) => return Startup::Nothing,
            Ok(Some(_lock)) => {
                // The swapper may have finished just now.
                if let Some(latest) = Journal::load(&path) {
                    journal = latest;
                }
                if !journal.status.is_final() {
                    log::warn!("the last update was cut off");
                    journal.status = Status::RolledBack;
                    journal.error = Some(UpdateError::Interrupted);
                    system.finish(&journal.installed);
                }
            }
            Err(e) => {
                log::warn!("cannot use {}: {e}", work_dir.display());
                return Startup::Nothing;
            }
        }
    }
    let news = !journal.reported;
    if news {
        journal.reported = true;
        if let Err(e) = journal.save(&path) {
            log::warn!("cannot write {}: {e}", path.display());
        }
    }
    clean_later(system, work_dir);
    // Another version than either was installed by hand since: old news.
    if news && journal.status == Status::RolledBack && own == journal.from_version {
        Startup::Ended(journal)
    } else {
        Startup::Nothing
    }
}

/// The new version works (U09). Does nothing unless [`startup`] returned
/// [`Startup::Confirm`].
pub fn confirm(work_dir: &Path) -> Result<(), UpdateError> {
    confirm_with(
        system().ok_or(UpdateError::Other)?,
        work_dir,
        Version::current(),
    )
}

fn confirm_with(
    system: &'static dyn System,
    work_dir: &Path,
    own: Version,
) -> Result<(), UpdateError> {
    let path = journal::path(work_dir);
    let Some(mut journal) = Journal::load(&path) else {
        return Ok(());
    };
    if journal.status.is_final() || own != journal.to_version {
        return Ok(());
    }
    journal.status = Status::Confirmed;
    journal.error = None;
    journal.reported = true;
    journal.save(&path).map_err(|e| {
        log::error!("cannot write {}: {e}", path.display());
        UpdateError::Install
    })?;
    log::info!("version {own} works; removing the old one");
    system.finish(&journal.installed);
    clean_later(system, work_dir);
    Ok(())
}

#[cfg(test)]
mod tests;
