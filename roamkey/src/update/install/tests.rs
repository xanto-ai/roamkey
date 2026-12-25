use std::sync::atomic::{AtomicBool, Ordering::SeqCst};

use super::*;

/// A folder of its own, removed on drop.
pub(super) struct Scratch(pub PathBuf);

impl Scratch {
    pub fn new() -> Self {
        let name = format!(
            "roamkey-install-{}-{:016x}",
            std::process::id(),
            crate::file_transfer::tls::random_u64()
        );
        // Processes report their path without links.
        let dir = fs::canonicalize(env::temp_dir()).unwrap().join(name);
        fs::create_dir(&dir).unwrap();
        Self(dir)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub(super) const FAST: Timing = Timing {
    exit: Duration::from_millis(300),
    end: Duration::from_secs(1),
    confirm: Duration::from_millis(1500),
    swapper: Duration::from_secs(5),
    settle: Duration::from_millis(100),
    poll: Duration::from_millis(20),
};

pub(super) fn old() -> Version {
    "0.20.0".parse().unwrap()
}

pub(super) fn new() -> Version {
    "0.21.0".parse().unwrap()
}

pub(super) fn wait_for(what: &str, condition: impl Fn() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(30);
    while !condition() {
        assert!(Instant::now() < deadline, "waited in vain for {what}");
        thread::sleep(Duration::from_millis(10));
    }
}

/// A system on which an installed program is a folder with its version in a
/// file, and which can be told what goes wrong.
struct Fake {
    scratch: Scratch,
    /// Versions opened, in turn.
    opened: Mutex<Vec<Version>>,
    /// Processes that run from the installed folder.
    running: Mutex<Vec<u32>>,
    /// The new version confirms when opened.
    new_works: AtomicBool,
    ignores_end: AtomicBool,
    open_fails: AtomicBool,
    swap_fails: AtomicBool,
    swap_back_fails: AtomicBool,
    unpack_fails: AtomicBool,
    free: Mutex<u64>,
}

impl Fake {
    fn new() -> &'static Self {
        let fake = Self {
            scratch: Scratch::new(),
            opened: Mutex::default(),
            running: Mutex::default(),
            new_works: AtomicBool::new(false),
            ignores_end: AtomicBool::new(false),
            open_fails: AtomicBool::new(false),
            swap_fails: AtomicBool::new(false),
            swap_back_fails: AtomicBool::new(false),
            unpack_fails: AtomicBool::new(false),
            free: Mutex::new(u64::MAX),
        };
        fs::create_dir(fake.work_dir()).unwrap();
        fake.make(&fake.program(), old());
        fake.make(&fake.waiting(), new());
        // Threads that clean up outlive the test. The folder goes when the
        // test ends, see `Test`.
        Box::leak(Box::new(fake))
    }

    fn work_dir(&self) -> PathBuf {
        self.scratch.0.join("update")
    }

    fn program(&self) -> PathBuf {
        self.scratch.0.join("RoamKey")
    }

    fn waiting(&self) -> PathBuf {
        self.scratch.0.join("RoamKey.new")
    }

    fn make(&self, folder: &Path, version: Version) {
        fs::create_dir_all(folder).unwrap();
        fs::write(folder.join("version"), version.to_string()).unwrap();
    }

    fn journal(&self) -> Journal {
        Journal {
            run: 7,
            from_version: old(),
            to_version: new(),
            status: Status::Swapping,
            error: None,
            installed: self.program(),
            staged: self.waiting(),
            started_by: None,
            relaunch: Relaunch::App { hidden: true },
            pids: vec![],
            begun: false,
            reported: false,
            updated: 0,
        }
    }

    fn write(&self, change: impl FnOnce(&mut Journal)) {
        let mut journal = self.journal();
        change(&mut journal);
        journal.save(&journal::path(&self.work_dir())).unwrap();
    }

    fn saved(&self) -> Journal {
        Journal::load(&journal::path(&self.work_dir())).unwrap()
    }

    fn outcome(&self) -> (Status, Option<UpdateError>) {
        let journal = self.saved();
        (journal.status, journal.error)
    }

    fn opened(&self) -> Vec<Version> {
        self.opened.lock().unwrap().clone()
    }

    fn swap_now(&self) -> bool {
        Swapper::run(self, &journal::path(&self.work_dir()), &FAST)
    }

    fn start(&'static self, own: Version) -> Startup {
        startup_with(self, &self.work_dir(), own, &FAST)
    }

    fn exchange(&self) -> io::Result<()> {
        let aside = self.scratch.0.join("aside");
        if self.program().exists() {
            fs::rename(self.program(), &aside)?;
        }
        fs::rename(self.waiting(), self.program())?;
        if aside.exists() {
            fs::rename(&aside, self.waiting())?;
        }
        Ok(())
    }

    fn fail_if(&self, flag: &AtomicBool) -> io::Result<()> {
        if flag.load(SeqCst) {
            return Err(io::Error::other("as the test wants"));
        }
        Ok(())
    }
}

/// Removes the folder of a leaked [`Fake`].
struct Test(&'static Fake);

impl std::ops::Deref for Test {
    type Target = &'static Fake;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl Drop for Test {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0.scratch.0);
    }
}

fn test() -> Test {
    Test(Fake::new())
}

impl System for Fake {
    fn installed(&self) -> Result<PathBuf, UpdateSupport> {
        Ok(self.program())
    }
    fn os_version(&self) -> Option<String> {
        Some("15.2".into())
    }
    fn free_space(&self, path: &Path) -> io::Result<u64> {
        assert!(path.exists());
        Ok(*self.free.lock().unwrap())
    }
    fn version_of(&self, installed: &Path) -> Option<Version> {
        let version = fs::read_to_string(installed.join("version")).ok()?;
        version.parse().ok()
    }
    fn places(&self, installed: &Path) -> Vec<PathBuf> {
        vec![folders::new_folder(installed)]
    }
    fn unpack(
        &self,
        _file: &Path,
        version: Version,
        _installed: &Path,
        staged: &Path,
        _work_dir: &Path,
    ) -> Result<(), UpdateError> {
        assert!(!staged.exists());
        self.make(staged, version);
        self.fail_if(&self.unpack_fails)
            .map_err(|_| UpdateError::Publisher)
    }
    fn remove_place(&self, place: &Path) -> bool {
        folders::is_place(place) && remove_tree(place)
    }
    fn clean_work_dir(&self, _work_dir: &Path) -> bool {
        true
    }
    fn swapper(&self, _installed: &Path, _work_dir: &Path) -> PathBuf {
        unreachable!()
    }
    fn spawn(&self, _: &Path, _: &[OsString], _: &Path) -> io::Result<Box<dyn Started>> {
        unreachable!()
    }
    fn running(&self, _installed: &Path) -> Vec<u32> {
        self.running.lock().unwrap().clone()
    }
    fn is_unknown(&self, _pid: u32) -> bool {
        false
    }
    fn end(&self, pid: u32, _installed: &Path, force: bool) {
        if force && !self.ignores_end.load(SeqCst) {
            self.running.lock().unwrap().retain(|&p| p != pid);
        }
    }
    fn swap(&self, _journal: &mut Journal, _path: &Path) -> io::Result<()> {
        assert!(self.running.lock().unwrap().is_empty());
        self.fail_if(&self.swap_fails)?;
        self.exchange()
    }
    fn swap_back(&self, _journal: &mut Journal, _path: &Path) -> io::Result<()> {
        self.fail_if(&self.swap_back_fails)?;
        self.exchange()
    }
    fn open(&self, installed: &Path, _relaunch: &Relaunch) -> io::Result<()> {
        self.fail_if(&self.open_fails)?;
        let version = self.version_of(installed).unwrap();
        self.opened.lock().unwrap().push(version);
        self.running.lock().unwrap().push(99);
        if version == new() {
            assert_eq!(self.saved().status, Status::Starting);
            if self.new_works.load(SeqCst) {
                let mut journal = self.saved();
                journal.status = Status::Confirmed;
                journal.save(&journal::path(&self.work_dir()))?;
            }
        } else {
            // What the old version sees when it starts.
            assert_eq!(self.saved().status, Status::RolledBack);
            assert!(
                Lock::take(&self.work_dir(), Duration::ZERO)
                    .unwrap()
                    .is_some()
            );
        }
        Ok(())
    }
    fn finish(&self, _installed: &Path) {}
}

// --- the swapper ----------------------------------------------------

#[test]
fn a_new_version_that_works_stays() {
    let test = test();
    test.new_works.store(true, SeqCst);
    // Has to be forced to end.
    test.running.lock().unwrap().push(5);
    test.write(|_| {});
    assert!(test.swap_now());
    assert_eq!(test.outcome(), (Status::Confirmed, None));
    assert_eq!(test.version_of(&test.program()), Some(new()));
    assert_eq!(test.opened(), [new()]);
}

#[test]
fn a_new_version_that_does_not_confirm_is_replaced_by_the_old_one() {
    let test = test();
    test.write(|_| {});
    assert!(!test.swap_now());
    assert_eq!(
        test.outcome(),
        (Status::RolledBack, Some(UpdateError::DidNotStart))
    );
    assert_eq!(test.version_of(&test.program()), Some(old()));
    assert_eq!(test.opened(), [new(), old()]);
}

#[test]
fn a_new_version_that_cannot_be_opened_does_not_take_the_whole_wait() {
    let test = test();
    test.open_fails.store(true, SeqCst);
    test.write(|_| {});
    let started = Instant::now();
    assert!(!test.swap_now());
    assert!(started.elapsed() < FAST.confirm);
    assert_eq!(
        test.outcome(),
        (Status::RolledBack, Some(UpdateError::DidNotStart))
    );
}

#[test]
fn a_failed_swap_leaves_the_old_version_and_opens_it() {
    let test = test();
    test.swap_fails.store(true, SeqCst);
    test.write(|_| {});
    assert!(!test.swap_now());
    assert_eq!(
        test.outcome(),
        (Status::RolledBack, Some(UpdateError::Install))
    );
    assert_eq!(test.opened(), [old()]);
}

#[test]
fn nothing_is_swapped_while_roamkey_cannot_be_ended() {
    let test = test();
    test.ignores_end.store(true, SeqCst);
    test.running.lock().unwrap().push(5);
    test.write(|_| {});
    assert!(!test.swap_now());
    assert_eq!(
        test.outcome(),
        (Status::RolledBack, Some(UpdateError::Install))
    );
    // It still runs, so it is not opened a second time.
    assert_eq!(test.opened(), []);
    assert_eq!(test.version_of(&test.program()), Some(old()));
}

#[test]
fn without_a_way_back_the_new_version_goes_on_being_tried() {
    let test = test();
    test.swap_back_fails.store(true, SeqCst);
    test.write(|_| {});
    assert!(!test.swap_now());
    assert_eq!(
        test.outcome(),
        (Status::Starting, Some(UpdateError::Install))
    );
    assert_eq!(test.version_of(&test.program()), Some(new()));
    assert_eq!(test.opened(), [new(), new()]);
}

#[test]
fn after_a_power_cut_before_the_swap_the_old_version_is_left_alone() {
    let test = test();
    test.write(|journal| journal.begun = true);
    assert!(!test.swap_now());
    assert_eq!(
        test.outcome(),
        (Status::RolledBack, Some(UpdateError::Interrupted))
    );
    assert_eq!(test.opened(), []);
    assert_eq!(test.version_of(&test.program()), Some(old()));
}

#[test]
fn after_a_power_cut_within_the_swap_the_old_version_is_put_back() {
    let test = test();
    fs::remove_dir_all(test.program()).unwrap();
    fs::rename(test.waiting(), test.scratch.0.join("gone")).unwrap();
    test.make(&test.waiting(), old());
    test.write(|journal| journal.begun = true);
    assert!(!test.swap_now());
    assert_eq!(
        test.outcome(),
        (Status::RolledBack, Some(UpdateError::Interrupted))
    );
    assert_eq!(test.opened(), [old()]);
}

#[test]
fn after_a_power_cut_behind_the_swap_the_new_version_gets_its_chance() {
    for works in [true, false] {
        let test = test();
        test.new_works.store(works, SeqCst);
        test.exchange().unwrap();
        test.write(|journal| {
            journal.begun = true;
            journal.status = Status::Starting;
        });
        assert_eq!(test.swap_now(), works);
        let expected = if works { new() } else { old() };
        assert_eq!(test.version_of(&test.program()), Some(expected));
        assert!(test.saved().status.is_final());
    }
}

#[test]
fn only_one_swapper_works_and_only_once() {
    let test = test();
    test.write(|_| {});
    let lock = Lock::take(&test.work_dir(), Duration::ZERO)
        .unwrap()
        .unwrap();
    assert!(!test.swap_now());
    drop(lock);
    assert_eq!(test.outcome(), (Status::Swapping, None));

    test.write(|journal| journal.status = Status::RolledBack);
    assert!(!test.swap_now());
    assert_eq!(test.version_of(&test.program()), Some(old()));
    assert_eq!(test.opened(), []);

    fs::remove_file(journal::path(&test.work_dir())).unwrap();
    assert!(!test.swap_now());
}

#[test]
fn the_lock_ends_although_a_starting_process_has_a_copy_of_it() {
    let scratch = Scratch::new();
    let take = || Lock::take(&scratch.0, Duration::ZERO).unwrap();
    let lock = take().unwrap();
    // What a process has between fork and exec.
    let _copy = lock.file.try_clone().unwrap();
    assert!(take().is_none());
    drop(lock);
    assert!(take().is_some());
}

// --- startup and confirmation ---------------------------------------

#[test]
fn nothing_to_report_without_a_journal() {
    let test = test();
    assert_eq!(test.start(old()), Startup::Nothing);
    fs::write(journal::path(&test.work_dir()), "{").unwrap();
    assert_eq!(test.start(old()), Startup::Nothing);
}

#[test]
fn the_new_version_is_asked_to_confirm_until_it_does() {
    let test = test();
    for status in [Status::Swapping, Status::Starting] {
        test.write(|journal| journal.status = status);
        for _ in 0..2 {
            assert!(matches!(test.start(new()), Startup::Confirm(journal)
                if journal.status == status && journal.run == 7));
        }
    }
    // The old copy is still needed.
    assert!(test.waiting().exists());

    record_places(&test.work_dir(), &[test.waiting()]).unwrap();
    confirm_with(*test, &test.work_dir(), new()).unwrap();
    assert_eq!(test.outcome(), (Status::Confirmed, None));
    wait_for("the old version to be removed", || !test.waiting().exists());
    assert!(test.program().exists());
    // Not reported again.
    assert_eq!(test.start(new()), Startup::Nothing);
}

#[test]
fn only_the_new_version_can_confirm_and_only_while_it_is_tried() {
    let test = test();
    confirm_with(*test, &test.work_dir(), new()).unwrap();
    test.write(|journal| journal.status = Status::Starting);
    confirm_with(*test, &test.work_dir(), old()).unwrap();
    assert_eq!(test.outcome().0, Status::Starting);
    test.write(|journal| journal.status = Status::RolledBack);
    confirm_with(*test, &test.work_dir(), new()).unwrap();
    assert_eq!(test.outcome().0, Status::RolledBack);
}

#[test]
fn going_back_is_reported_once() {
    let test = test();
    test.write(|journal| {
        journal.status = Status::RolledBack;
        journal.error = Some(UpdateError::DidNotStart);
    });
    record_places(&test.work_dir(), &[test.waiting()]).unwrap();
    assert!(matches!(test.start(old()), Startup::Ended(journal)
        if journal.error == Some(UpdateError::DidNotStart)));
    assert_eq!(test.start(old()), Startup::Nothing);
    wait_for("the new version to be removed", || !test.waiting().exists());
}

#[test]
fn an_update_that_was_cut_off_is_reported_as_such() {
    for status in [Status::Swapping, Status::Starting] {
        let test = test();
        test.write(|journal| journal.status = status);
        assert!(matches!(test.start(old()), Startup::Ended(journal)
            if journal.status == Status::RolledBack
                && journal.error == Some(UpdateError::Interrupted)));
        assert_eq!(
            test.outcome(),
            (Status::RolledBack, Some(UpdateError::Interrupted))
        );
        assert_eq!(test.start(old()), Startup::Nothing);
    }
}

#[test]
fn opening_the_old_version_during_the_swap_changes_nothing() {
    let test = test();
    test.write(|_| {});
    record_places(&test.work_dir(), &[test.waiting()]).unwrap();
    let before = test.saved();
    let _swapper = Lock::take(&test.work_dir(), Duration::ZERO)
        .unwrap()
        .unwrap();
    assert_eq!(test.start(old()), Startup::Nothing);
    assert_eq!(test.saved(), before);
    assert!(test.waiting().exists());
}

#[test]
fn a_result_written_while_starting_is_not_overwritten() {
    let test = test();
    test.write(|_| {});
    let swapper = Lock::take(&test.work_dir(), Duration::ZERO)
        .unwrap()
        .unwrap();
    let fake = *test;
    let finish = thread::spawn(move || {
        thread::sleep(Duration::from_millis(50));
        fake.write(|journal| {
            journal.status = Status::RolledBack;
            journal.error = Some(UpdateError::Install);
        });
        drop(swapper);
    });
    let timing = Timing {
        settle: Duration::from_secs(5),
        ..FAST
    };
    let startup = startup_with(*test, &test.work_dir(), old(), &timing);
    finish.join().unwrap();
    assert!(matches!(startup, Startup::Ended(journal)
        if journal.error == Some(UpdateError::Install)));
}

#[test]
fn a_version_installed_by_hand_ends_an_update_without_a_word() {
    for status in [Status::Swapping, Status::RolledBack] {
        let test = test();
        test.write(|journal| journal.status = status);
        let other = "0.22.0".parse().unwrap();
        assert_eq!(test.start(other), Startup::Nothing);
        assert!(test.saved().status.is_final());
    }
}

#[test]
fn starting_removes_the_download() {
    let test = test();
    let downloads = download_dir(&test.work_dir());
    fs::create_dir(&downloads).unwrap();
    fs::write(downloads.join("RoamKey.dmg"), "x").unwrap();
    test.start(old());
    assert!(!downloads.exists());
    assert!(test.work_dir().exists());
}

// --- preparing ------------------------------------------------------

#[test]
fn staging_replaces_what_was_staged_before_and_cleans_up_after_itself() {
    let test = test();
    let work_dir = test.work_dir();
    fs::remove_dir_all(test.waiting()).unwrap();
    let staged = stage_with(*test, Path::new("x"), new(), &work_dir).unwrap();
    assert_eq!(staged.installed, test.program());
    assert_eq!(test.version_of(&staged.staged), Some(new()));

    let newer = "0.22.0".parse().unwrap();
    let staged = stage_with(*test, Path::new("x"), newer, &work_dir).unwrap();
    assert_eq!(test.version_of(&staged.staged), Some(newer));

    test.unpack_fails.store(true, SeqCst);
    assert_eq!(
        stage_with(*test, Path::new("x"), newer, &work_dir),
        Err(UpdateError::Publisher)
    );
    assert!(!staged.staged.exists());
    assert!(!places_record(&work_dir).exists());
    assert!(test.program().exists());
}

#[test]
fn nothing_is_removed_while_an_installation_goes_on() {
    let test = test();
    record_places(&test.work_dir(), &[test.waiting()]).unwrap();
    test.write(|_| {});
    assert!(clean(*test, &test.work_dir()));
    assert!(test.waiting().exists());
}

#[test]
fn preflight_checks_system_and_space() {
    let test = test();
    let package = |min_os: &str| Package {
        name: "RoamKey.dmg".into(),
        size: 100,
        sha256: [0; 32],
        min_os: min_os.into(),
        urls: vec![],
    };
    let check = |min_os| {
        let downloads = test.work_dir().join("not/there/yet");
        preflight_with(*test, &package(min_os), &downloads)
    };
    assert_eq!(check("15.0"), Ok(()));
    assert_eq!(check("15.2.0"), Ok(()));
    assert_eq!(check("15.10"), Err(UpdateError::SystemTooOld));
    assert_eq!(check("26"), Err(UpdateError::SystemTooOld));
    assert_eq!(check("new"), Err(UpdateError::BadInfo));
    *test.free.lock().unwrap() = 100 + SPARE_BYTES;
    assert_eq!(check("15.0"), Ok(()));
    *test.free.lock().unwrap() -= 1;
    assert_eq!(check("15.0"), Err(UpdateError::NoSpace));
}

#[test]
fn dotted_versions_compare_by_number() {
    use std::cmp::Ordering::*;
    for (a, b, expected) in [
        ("15.0", "15", Equal),
        ("15.0.1", "15", Greater),
        ("9.9", "10.0", Less),
        ("10.0.19045", "10.0", Greater),
    ] {
        assert_eq!(compare_dotted(a, b), Some(expected), "{a} {b}");
    }
    assert_eq!(compare_dotted("15.x", "15"), None);
    assert_eq!(compare_dotted("", "15"), None);
}

#[test]
fn links_are_not_followed_when_removing() {
    let scratch = Scratch::new();
    let kept = scratch.0.join("kept");
    fs::create_dir(&kept).unwrap();
    assert!(remove_tree(&scratch.0.join("missing")));
    #[cfg(unix)]
    {
        let link = scratch.0.join("RoamKey.old");
        std::os::unix::fs::symlink(&kept, &link).unwrap();
        assert!(!remove_tree(&link));
        assert!(kept.exists() && link.is_symlink());
    }
    assert!(remove_tree(&kept));
}

/// With real applications, disk images and processes, all in a folder of
/// their own. Only processes started here are ever ended.
#[cfg(target_os = "macos")]
mod on_macos {
    use std::{ffi::OsStr, os::unix::fs::PermissionsExt, process::Command};

    use super::*;
    use crate::update::install::macos::{self, MacOs, Publisher};

    /// Writes its version to the file named by its argument, then waits. As
    /// the swapper it holds the lock.
    const PROGRAM: &str = r#"
        #include <fcntl.h>
        #include <libgen.h>
        #include <stdio.h>
        #include <string.h>
        #include <sys/file.h>
        #include <unistd.h>
        int main(int argc, char **argv) {
            alarm(30);
            if (argc > 2 && !strcmp(argv[1], "--roamkey-apply-update")) {
                char path[4096];
                snprintf(path, sizeof path, "%s/install.lock", dirname(argv[2]));
                if (HOLDS_LOCK) flock(open(path, O_RDWR | O_CREAT, 0600), LOCK_EX);
                else return 0;
            } else if (argc > 1) {
                FILE *log = fopen(argv[1], "a");
                fprintf(log, "%s\n", VERSION);
                fclose(log);
            }
            for (;;) pause();
        }
    "#;

    /// The first start of a program just made can take seconds on a busy
    /// computer.
    const PATIENT: Timing = Timing {
        end: Duration::from_secs(5),
        confirm: Duration::from_secs(25),
        swapper: Duration::from_secs(25),
        ..FAST
    };

    struct Mac {
        scratch: Scratch,
        installed: PathBuf,
        staged: PathBuf,
    }

    impl Mac {
        fn new() -> Self {
            let scratch = Scratch::new();
            fs::create_dir(scratch.0.join("update")).unwrap();
            fs::create_dir(scratch.0.join("Applications")).unwrap();
            let installed = scratch.0.join("Applications/RoamKey.app");
            let staged = MacOs.places(&installed).remove(0);
            Self {
                scratch,
                installed,
                staged,
            }
        }

        /// Both versions, the new one already unpacked.
        fn with_apps() -> Self {
            let mac = Self::new();
            mac.make(&mac.installed, old(), true);
            fs::create_dir(mac.staged.parent().unwrap()).unwrap();
            mac.make(&mac.staged, new(), true);
            record_places(&mac.work_dir(), std::slice::from_ref(&mac.staged)).unwrap();
            mac
        }

        fn work_dir(&self) -> PathBuf {
            self.scratch.0.join("update")
        }

        fn log(&self) -> PathBuf {
            self.scratch.0.join("log")
        }

        fn make(&self, app: &Path, version: Version, holds_lock: bool) {
            fs::create_dir_all(app.join("Contents/MacOS")).unwrap();
            fs::write(
                app.join("Contents/Info.plist"),
                format!(
                    r#"<?xml version="1.0" encoding="UTF-8"?>
                    <plist version="1.0"><dict>
                    <key>CFBundleIdentifier</key><string>com.roamkey.test</string>
                    <key>CFBundleExecutable</key><string>roamkey</string>
                    <key>CFBundlePackageType</key><string>APPL</string>
                    <key>CFBundleShortVersionString</key><string>{version}</string>
                    </dict></plist>"#
                ),
            )
            .unwrap();
            let source = self.scratch.0.join("program.c");
            fs::write(&source, PROGRAM).unwrap();
            tool(
                "/usr/bin/cc",
                &[
                    format!("-DVERSION=\"{version}\"").as_ref(),
                    format!("-DHOLDS_LOCK={}", u8::from(holds_lock)).as_ref(),
                    "-o".as_ref(),
                    app.join("Contents/MacOS/roamkey").as_ref(),
                    source.as_ref(),
                ],
            );
            tool(
                "/usr/bin/codesign",
                &[
                    "--force".as_ref(),
                    "--sign".as_ref(),
                    "-".as_ref(),
                    app.as_ref(),
                ],
            );
        }

        /// A disk image like the released one, of an app changed by `change`.
        fn image(&self, change: impl FnOnce(&Path)) -> PathBuf {
            let content = self.scratch.0.join("content");
            self.make(&content.join("RoamKey.app"), new(), true);
            std::os::unix::fs::symlink("/Applications", content.join("Applications")).unwrap();
            change(&content);
            let image = self.scratch.0.join("RoamKey.dmg");
            tool(
                "/usr/bin/hdiutil",
                &[
                    "create".as_ref(),
                    "-quiet".as_ref(),
                    "-fs".as_ref(),
                    "HFS+".as_ref(),
                    "-srcfolder".as_ref(),
                    content.as_ref(),
                    image.as_ref(),
                ],
            );
            image
        }

        fn unpack(
            &self,
            image: &Path,
            version: Version,
            publisher: &Publisher,
        ) -> Result<(), UpdateError> {
            record_places(&self.work_dir(), std::slice::from_ref(&self.staged)).unwrap();
            macos::unpack(image, version, &self.staged, &self.work_dir(), publisher)
        }

        fn write_journal(&self) -> PathBuf {
            let mut journal = Journal {
                run: 7,
                from_version: old(),
                to_version: new(),
                status: Status::Swapping,
                error: None,
                installed: self.installed.clone(),
                staged: self.staged.clone(),
                started_by: None,
                relaunch: Relaunch::Daemon {
                    args: vec![self.log().to_str().unwrap().into()],
                },
                pids: vec![],
                begun: false,
                reported: false,
                updated: 0,
            };
            let path = journal::path(&self.work_dir());
            journal.save(&path).unwrap();
            path
        }

        fn started(&self) -> Vec<String> {
            let log = fs::read_to_string(self.log()).unwrap_or_default();
            log.lines().map(str::to_owned).collect()
        }

        fn start(&self) {
            let relaunch = Relaunch::Daemon {
                args: vec![self.log().to_str().unwrap().into()],
            };
            MacOs.open(&self.installed, &relaunch).unwrap();
        }

        fn version(&self) -> Option<Version> {
            MacOs.version_of(&self.installed)
        }

        fn end(&self, folder: &Path) {
            for pid in MacOs.running(folder) {
                MacOs.end(pid, folder, true);
            }
        }
    }

    impl Drop for Mac {
        fn drop(&mut self) {
            self.end(&self.scratch.0);
            assert!(MacOs.clean_work_dir(&self.work_dir()));
        }
    }

    fn tool(program: &str, args: &[&OsStr]) {
        let output = Command::new(program).args(args).output().unwrap();
        assert!(output.status.success(), "{program}: {output:?}");
    }

    #[test]
    fn a_running_installation_is_ended_and_replaced_and_the_old_one_removed() {
        let mac = Mac::with_apps();
        mac.start();
        wait_for("the old version", || mac.started() == ["0.20.0"]);
        let running = MacOs.running(&mac.installed);
        assert_eq!(running.len(), 1);

        let path = mac.write_journal();
        let result = thread::scope(|scope| {
            let swapper = scope.spawn(|| Swapper::run(&MacOs, &path, &PATIENT));
            wait_for("the new version", || mac.started() == ["0.20.0", "0.21.0"]);
            assert!(matches!(
                startup_with(&MacOs, &mac.work_dir(), new(), &FAST),
                Startup::Confirm(_)
            ));
            confirm_with(&MacOs, &mac.work_dir(), new()).unwrap();
            swapper.join().unwrap()
        });
        assert!(result);
        assert_eq!(mac.version(), Some(new()));
        let now = MacOs.running(&mac.installed);
        assert!(now.len() == 1 && now != running);
        let folder = mac.staged.parent().unwrap();
        wait_for("the old version to be removed", || !folder.exists());
        assert!(!places_record(&mac.work_dir()).exists());
    }

    #[test]
    fn without_confirmation_the_old_installation_runs_again() {
        let mac = Mac::with_apps();
        let path = mac.write_journal();
        assert!(!Swapper::run(&MacOs, &path, &FAST));
        // The new one may have been ended before it could write anything.
        wait_for("the old version", || {
            mac.started().last().is_some_and(|last| last == "0.20.0")
        });
        assert_eq!(mac.version(), Some(old()));
        // Only the old one: the new one was ended, wherever it is now.
        assert_eq!(MacOs.running(&mac.scratch.0).len(), 1);
        assert!(matches!(
            startup_with(&MacOs, &mac.work_dir(), old(), &FAST),
            Startup::Ended(journal) if journal.error == Some(UpdateError::DidNotStart)
        ));
        wait_for("the new version to be removed", || {
            !mac.staged.parent().unwrap().exists()
        });
    }

    #[test]
    fn a_disk_image_is_unpacked_and_checked() {
        let mac = Mac::new();
        let image = mac.image(|_| {});
        mac.unpack(&image, new(), &Publisher::Anyone).unwrap();
        assert_eq!(MacOs.version_of(&mac.staged), Some(new()));
        assert!(!mac.work_dir().join("mount").exists());

        assert!(clean(&MacOs, &mac.work_dir()));
        assert!(!mac.staged.parent().unwrap().exists());

        // Another version than the one that was asked for.
        let other = "0.22.0".parse().unwrap();
        assert_eq!(
            mac.unpack(&image, other, &Publisher::Anyone),
            Err(UpdateError::Corrupt)
        );
        assert!(clean(&MacOs, &mac.work_dir()));

        // Not signed by the team that signed this version.
        let team = Publisher::Team("ABCDE12345".into());
        assert_eq!(
            mac.unpack(&image, new(), &team),
            Err(UpdateError::Publisher)
        );
        assert!(clean(&MacOs, &mac.work_dir()));

        fs::write(&image, "not a disk image").unwrap();
        assert_eq!(
            mac.unpack(&image, new(), &Publisher::Anyone),
            Err(UpdateError::Install)
        );
        assert!(!mac.work_dir().join("mount").exists());
        assert!(clean(&MacOs, &mac.work_dir()));
        assert!(!mac.staged.parent().unwrap().exists());
    }

    #[test]
    fn a_changed_application_is_refused() {
        let mac = Mac::new();
        let image = mac.image(|content| {
            let info = content.join("RoamKey.app/Contents/Info.plist");
            let text = fs::read_to_string(&info).unwrap();
            fs::write(&info, text.replace("com.roamkey.test", "com.example")).unwrap();
        });
        assert_eq!(
            mac.unpack(&image, new(), &Publisher::Anyone),
            Err(UpdateError::Publisher)
        );
    }

    #[test]
    fn a_disk_image_with_two_applications_is_refused() {
        let mac = Mac::new();
        let image = mac.image(|content| fs::create_dir(content.join("Other.app")).unwrap());
        assert_eq!(
            mac.unpack(&image, new(), &Publisher::Anyone),
            Err(UpdateError::Install)
        );
        assert!(!mac.work_dir().join("mount").exists());
    }

    #[test]
    fn where_an_installation_can_be_replaced() {
        let mac = Mac::new();
        fs::create_dir_all(mac.installed.join("Contents/MacOS")).unwrap();
        let exe = mac.installed.join("Contents/MacOS/roamkey");
        assert_eq!(macos::locate(&exe), Ok(mac.installed.clone()));
        assert_eq!(
            macos::locate(&mac.scratch.0.join("roamkey")),
            Err(UpdateSupport::NotInstalled)
        );
        assert_eq!(
            macos::locate(Path::new(
                "/private/var/folders/x/AppTranslocation/y/d/RoamKey.app/Contents/MacOS/roamkey"
            )),
            Err(UpdateSupport::DiskImage)
        );
        // A volume that is always there and read-only.
        assert_eq!(
            macos::locate(Path::new(
                "/System/Library/CoreServices/Finder.app/Contents/MacOS/Finder"
            )),
            Err(UpdateSupport::DiskImage)
        );
        let folder = mac.installed.parent().unwrap();
        let mode = |mode| fs::set_permissions(folder, fs::Permissions::from_mode(mode)).unwrap();
        mode(0o555);
        let result = macos::locate(&exe);
        mode(0o755);
        assert_eq!(result, Err(UpdateSupport::NotWritable));
        assert_eq!(fs::read_dir(folder).unwrap().count(), 1);
    }

    #[test]
    fn only_processes_of_the_installation_are_ended() {
        let mac = Mac::with_apps();
        let mut other = Command::new("/bin/sleep").arg("30").spawn().unwrap();
        MacOs.end(other.id(), &mac.installed, true);
        thread::sleep(Duration::from_millis(100));
        assert!(other.try_wait().unwrap().is_none());
        assert!(!MacOs.running(&mac.installed).contains(&other.id()));
        other.kill().unwrap();
        other.wait().unwrap();
    }

    #[test]
    fn only_our_own_folders_are_removed() {
        let mac = Mac::with_apps();
        record_places(
            &mac.work_dir(),
            &[
                mac.installed.clone(),
                mac.scratch.0.join(".RoamKey-update-/RoamKey.app"),
                mac.scratch.0.join("Applications"),
                "RoamKey.app".into(),
            ],
        )
        .unwrap();
        assert!(clean(&MacOs, &mac.work_dir()));
        assert!(mac.installed.exists() && mac.staged.exists());
    }

    #[test]
    fn the_swapper_is_waited_for_and_has_a_session_of_its_own() {
        let mac = Mac::with_apps();
        let path = mac.write_journal();
        let mut journal = Journal::load(&path).unwrap();
        launch_swap_with(&MacOs, &mut journal, &mac.work_dir(), &PATIENT).unwrap();
        let running = MacOs.running(&mac.installed);
        assert_eq!(running.len(), 1);
        // SAFETY: plain system calls.
        let (its, own) = unsafe { (libc::getsid(running[0] as i32), libc::getsid(0)) };
        assert!(its != own && its == running[0] as i32);
        assert!(path.exists());
    }

    #[test]
    fn a_swapper_that_does_not_work_is_noticed() {
        let mac = Mac::new();
        mac.make(&mac.installed, old(), false);
        let path = mac.write_journal();
        let mut journal = Journal::load(&path).unwrap();
        launch_swap_with(&MacOs, &mut journal, &mac.work_dir(), &FAST).unwrap_err();
        assert!(!path.exists());
    }

    #[test]
    fn opening_hidden_is_also_opening_in_the_background() {
        let app = Path::new("/Applications/RoamKey.app");
        assert_eq!(
            macos::open_arguments(app, false),
            ["-n", "/Applications/RoamKey.app"]
        );
        assert_eq!(
            macos::open_arguments(app, true),
            [
                "-n",
                "-g",
                "/Applications/RoamKey.app",
                "--args",
                "--hidden"
            ]
        );
    }

    #[test]
    fn the_team_is_read_from_a_signature() {
        let details = "Identifier=com.roamkey.RoamKey\nTeamIdentifier=ABCDE12345\nSealed=2";
        assert_eq!(macos::team(details).as_deref(), Some("ABCDE12345"));
        assert_eq!(macos::team("TeamIdentifier=not set\n"), None);
        assert_eq!(macos::team("TeamIdentifier=ABC\" or \"\n"), None);
        assert_eq!(macos::team(""), None);
        // Whether it means what it should is up to `codesign`, which at least
        // has to understand it.
        let mac = Mac::new();
        mac.make(&mac.installed, old(), true);
        let output = Command::new("/usr/bin/codesign")
            .args([
                "--verify",
                &format!("-R{}", macos::requirement("ABCDE12345")),
            ])
            .arg(&mac.installed)
            .output()
            .unwrap();
        let text = String::from_utf8_lossy(&output.stderr);
        assert!(text.contains("failed to satisfy"), "{text}");
    }

    #[test]
    fn the_system_answers() {
        let version = MacOs.os_version().unwrap();
        assert!(
            compare_dotted(&version, "15.0").unwrap().is_ge(),
            "{version}"
        );
        assert!(MacOs.free_space(&env::temp_dir()).unwrap() > 0);
        assert!(!MacOs.is_unknown(std::process::id()));
    }
}
