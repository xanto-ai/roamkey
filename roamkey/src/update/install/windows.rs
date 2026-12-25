//! Windows: the installer unpacks the new version next to the installed one,
//! and the two folders are swapped by renaming them (T06).
//!
//! A folder cannot be renamed while a program in it runs, so the swapper is a
//! copy of the installed version in the work folder. That copy is also what
//! repairs things at the next login after a power cut between the renames.

use std::{
    ffi::{OsString, c_void},
    fs::{self, File},
    io, mem,
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    ptr, slice, thread,
    time::{Duration, Instant},
};

use roamkey_ipc::update::{UpdateError, UpdateSupport};
use windows::{
    Wdk::System::SystemServices::RtlGetVersion,
    Win32::{
        Foundation::{
            CERT_E_REVOCATION_FAILURE, CRYPT_E_NO_REVOCATION_CHECK, CRYPT_E_REVOCATION_OFFLINE,
            CloseHandle, ERROR_ACCESS_DENIED, ERROR_FILE_NOT_FOUND, ERROR_SUCCESS, HANDLE, HWND,
            INVALID_HANDLE_VALUE, WAIT_OBJECT_0, WIN32_ERROR,
        },
        Security::{
            Cryptography::{CERT_NAME_ATTR_TYPE, CertGetNameStringW},
            WinTrust::{
                WINTRUST_ACTION_GENERIC_VERIFY_V2, WINTRUST_DATA, WINTRUST_DATA_0,
                WINTRUST_FILE_INFO, WTD_CHOICE_FILE, WTD_DISABLE_MD2_MD4,
                WTD_REVOCATION_CHECK_CHAIN_EXCLUDE_ROOT, WTD_REVOKE_NONE, WTD_REVOKE_WHOLECHAIN,
                WTD_STATEACTION_CLOSE, WTD_STATEACTION_VERIFY, WTD_UI_NONE,
                WTHelperGetProvCertFromChain, WTHelperGetProvSignerFromChain,
                WTHelperProvDataFromStateData, WinVerifyTrust,
            },
        },
        Storage::FileSystem::{
            CreateFileW, DELETE, FILE_ADD_SUBDIRECTORY, FILE_FLAG_BACKUP_SEMANTICS,
            FILE_SHARE_DELETE, FILE_SHARE_READ, FILE_SHARE_WRITE, GetDiskFreeSpaceExW,
            GetFileVersionInfoSizeW, GetFileVersionInfoW, OPEN_EXISTING, VS_FIXEDFILEINFO,
            VerQueryValueW,
        },
        System::{
            Diagnostics::ToolHelp::{
                CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW,
                TH32CS_SNAPPROCESS,
            },
            Registry::{
                HKEY_CURRENT_USER, REG_DWORD, REG_SZ, REG_VALUE_TYPE, RRF_RT_REG_SZ,
                RegDeleteKeyValueW, RegGetValueW, RegSetKeyValueW,
            },
            SystemInformation::{GetSystemDirectoryW, OSVERSIONINFOW},
            Threading::{
                CREATE_BREAKAWAY_FROM_JOB, CREATE_NEW_PROCESS_GROUP, CreateProcessW,
                DETACHED_PROCESS, OpenProcess, PROCESS_ACCESS_RIGHTS, PROCESS_INFORMATION,
                PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_TERMINATE,
                QueryFullProcessImageNameW, STARTUPINFOW, TerminateProcess, WaitForSingleObject,
            },
        },
    },
    core::{HRESULT, HSTRING, PCSTR, PCWSTR, PWSTR, s, w},
};

use super::{
    APPLY_ARGUMENT, Started, System, folders,
    folders::PROGRAM,
    journal::{Journal, Relaunch},
    remove_tree,
};
use crate::update::{keys, version::Version};

const UNINSTALLER: &str = "uninstall.exe";
/// The installer's entry in the list of installed programs.
const UNINSTALL_KEY: PCWSTR = w!(r"Software\Microsoft\Windows\CurrentVersion\Uninstall\RoamKey");
const RUN_ONCE_KEY: PCWSTR = w!(r"Software\Microsoft\Windows\CurrentVersion\RunOnce");
/// With the "!" the entry is deleted after the command has run, not before, so
/// another power cut does not lose it.
const RUN_ONCE_VALUE: PCWSTR = w!("!RoamKeyUpdate");
/// Longer commands in `RunOnce` are ignored.
const RUN_ONCE_LIMIT: usize = 260;
/// For virus scanners to let go of a folder.
const PATIENCE: Duration = Duration::from_secs(10);
const INSTALLER_LIMIT: Duration = Duration::from_secs(300);
/// Keeps a console window from flashing up.
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub(super) struct Windows;

impl System for Windows {
    fn installed(&self) -> Result<PathBuf, UpdateSupport> {
        let exe = std::env::current_exe().map_err(|_| UpdateSupport::NotInstalled)?;
        let folder = exe.parent().ok_or(UpdateSupport::NotInstalled)?;
        let is_program = exe
            .file_name()
            .is_some_and(|name| name.eq_ignore_ascii_case(PROGRAM));
        // Only the installer writes an uninstaller.
        if !is_program || !folder.join(UNINSTALLER).is_file() {
            return Err(UpdateSupport::NotInstalled);
        }
        let parent = folder.parent().ok_or(UpdateSupport::NotInstalled)?;
        if is_denied(parent, FILE_ADD_SUBDIRECTORY.0) || is_denied(folder, DELETE.0) {
            return Err(UpdateSupport::NotWritable);
        }
        Ok(folder.to_owned())
    }

    fn os_version(&self) -> Option<String> {
        let mut info = OSVERSIONINFOW {
            dwOSVersionInfoSize: mem::size_of::<OSVERSIONINFOW>() as u32,
            ..Default::default()
        };
        // Unlike the documented functions this does not depend on the manifest.
        // SAFETY: `info` says how large it is.
        let result = unsafe { RtlGetVersion(&mut info) };
        result.is_ok().then(|| {
            format!(
                "{}.{}.{}",
                info.dwMajorVersion, info.dwMinorVersion, info.dwBuildNumber
            )
        })
    }

    fn free_space(&self, path: &Path) -> io::Result<u64> {
        let mut free = 0;
        // SAFETY: `free` outlives the call.
        unsafe { GetDiskFreeSpaceExW(&HSTRING::from(path), Some(&mut free), None, None) }?;
        Ok(free)
    }

    fn version_of(&self, installed: &Path) -> Option<Version> {
        file_version(&installed.join(PROGRAM))
    }

    fn places(&self, installed: &Path) -> Vec<PathBuf> {
        vec![
            folders::new_folder(installed),
            folders::old_folder(installed),
        ]
    }

    fn unpack(
        &self,
        file: &Path,
        version: Version,
        installed: &Path,
        staged: &Path,
        work_dir: &Path,
    ) -> Result<(), UpdateError> {
        // The installer is about to be run, so it comes first.
        let publisher = required_publisher(installed)?;
        verify(file, version, &publisher)?;
        let failed = |what: &str, e: io::Error| {
            log::warn!("cannot {what}: {e}");
            UpdateError::Install
        };
        // Not recorded as ours, or it would have been removed already. Only a
        // copy of RoamKey can be in these places, unless someone put it there.
        for place in self.places(installed) {
            if place.join(PROGRAM).is_file() {
                self.remove_place(&place);
            }
            if place.exists() {
                log::warn!("{} is in the way", place.display());
                return Err(UpdateError::Install);
            }
        }
        folders::copy_tree(installed, &helper(work_dir))
            .map_err(|e| failed("copy the installed version", e))?;
        run_installer(file, staged, work_dir).map_err(|e| failed("unpack the new version", e))?;
        if !staged.join(UNINSTALLER).is_file() {
            log::error!("the new version is not complete");
            return Err(UpdateError::Install);
        }
        verify(&staged.join(PROGRAM), version, &publisher)?;
        flush_programs(staged);
        Ok(())
    }

    fn remove_place(&self, place: &Path) -> bool {
        if folders::is_place(place) {
            remove_tree(place)
        } else {
            log::warn!("{} is not ours to remove", place.display());
            true
        }
    }

    fn clean_work_dir(&self, work_dir: &Path) -> bool {
        remove_tree(&helper(work_dir))
    }

    fn swapper(&self, _installed: &Path, work_dir: &Path) -> PathBuf {
        helper(work_dir).join(PROGRAM)
    }

    fn spawn(&self, program: &Path, args: &[OsString], dir: &Path) -> io::Result<Box<dyn Started>> {
        spawn_detached(program, args, dir).map(|process| Box::new(process) as Box<dyn Started>)
    }

    fn running(&self, installed: &Path) -> Vec<u32> {
        let folder = comparable(installed);
        let own = std::process::id();
        processes()
            .into_iter()
            .filter(|&pid| pid != own)
            .filter(|&pid| {
                Process::open(pid, PROCESS_QUERY_LIMITED_INFORMATION)
                    .and_then(|process| process.program())
                    .filter(|program| {
                        let name = program.file_name().unwrap_or_default();
                        name.eq_ignore_ascii_case(PROGRAM)
                    })
                    .is_some_and(|program| comparable(&program).starts_with(&folder))
            })
            .collect()
    }

    fn is_unknown(&self, _pid: u32) -> bool {
        // The path of a process of the same user can always be read.
        false
    }

    fn end(&self, pid: u32, installed: &Path, force: bool) {
        let access = PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_TERMINATE;
        let Some(process) = Process::open(pid, access) else {
            return;
        };
        // While the handle is open the number cannot come to mean another one.
        let ours = process
            .program()
            .is_some_and(|program| comparable(&program).starts_with(comparable(installed)));
        if !ours {
            return;
        }
        if force {
            // SAFETY: the handle is valid.
            if let Err(e) = unsafe { TerminateProcess(process.0, 1) } {
                log::warn!("cannot end process {pid}: {e}");
            }
        } else {
            // Without /F this closes its windows.
            let result = Command::new(system_directory().join("taskkill.exe"))
                .args(["/PID", &pid.to_string()])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .creation_flags(CREATE_NO_WINDOW)
                .status();
            if let Err(e) = result {
                log::debug!("cannot ask process {pid} to end: {e}");
            }
        }
    }

    fn swap(&self, journal: &mut Journal, journal_path: &Path) -> io::Result<()> {
        let work_dir = journal_path.parent().unwrap_or(journal_path);
        schedule_repair(&helper(work_dir).join(PROGRAM), journal_path)?;
        folders::swap(&journal.installed, PATIENCE)?;
        journal.staged = folders::old_folder(&journal.installed);
        register(&journal.installed, journal.to_version);
        Ok(())
    }

    fn swap_back(&self, journal: &mut Journal, journal_path: &Path) -> io::Result<()> {
        let work_dir = journal_path.parent().unwrap_or(journal_path);
        folders::swap_back(&journal.installed, &helper(work_dir), PATIENCE)?;
        journal.staged = folders::new_folder(&journal.installed);
        register(&journal.installed, journal.from_version);
        Ok(())
    }

    fn open(&self, installed: &Path, relaunch: &Relaunch) -> io::Result<()> {
        let (args, dir) = match relaunch {
            // The same folder as when opened from the Start menu.
            Relaunch::App { hidden } => (
                hidden.then(|| "--hidden".into()).into_iter().collect(),
                installed.to_owned(),
            ),
            Relaunch::Daemon { args } => (
                args.iter().map(OsString::from).collect::<Vec<_>>(),
                std::env::current_dir().unwrap_or_else(|_| installed.to_owned()),
            ),
        };
        spawn_detached(&installed.join(PROGRAM), &args, &dir).map(drop)
    }

    fn finish(&self, installed: &Path) {
        if !installed.join(PROGRAM).is_file() {
            // Still to be repaired.
            return;
        }
        // SAFETY: the strings are constants.
        let result = unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN_ONCE_KEY, RUN_ONCE_VALUE) };
        if result != ERROR_SUCCESS && result != ERROR_FILE_NOT_FOUND {
            log::warn!("cannot remove the repair at the next login: {result:?}");
        }
    }
}

/// Whether process `pid` runs the same program file as this one.
pub(super) fn runs_this_program(pid: u32) -> bool {
    let program =
        Process::open(pid, PROCESS_QUERY_LIMITED_INFORMATION).and_then(|process| process.program());
    match (program, std::env::current_exe()) {
        (Some(program), Ok(own)) => comparable(&program) == comparable(&own),
        _ => false,
    }
}

/// The copy of the installed version that the swapper runs from.
fn helper(work_dir: &Path) -> PathBuf {
    work_dir.join("helper")
}

/// The same for every way to write the path of an existing file.
fn comparable(path: &Path) -> PathBuf {
    let path = fs::canonicalize(path).unwrap_or_else(|_| path.to_owned());
    path.to_string_lossy().to_lowercase().into()
}

/// Whether this user may not open `folder` for `access`. Leaves no trace.
fn is_denied(folder: &Path, access: u32) -> bool {
    // SAFETY: the path outlives the call; the handle is closed right away.
    let result = unsafe {
        CreateFileW(
            &HSTRING::from(folder),
            access,
            FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
            None,
            OPEN_EXISTING,
            FILE_FLAG_BACKUP_SEMANTICS,
            None,
        )
        .map(|handle| CloseHandle(handle))
    };
    // Being in use, for example, says nothing about permissions.
    matches!(result, Err(e) if e.code() == HRESULT::from(ERROR_ACCESS_DENIED))
}

fn system_directory() -> PathBuf {
    let mut path = [0u16; 260];
    // SAFETY: the length passed is that of the buffer.
    let length = unsafe { GetSystemDirectoryW(Some(&mut path)) } as usize;
    match path.get(..length) {
        Some(path) if length > 0 => String::from_utf16_lossy(path).into(),
        _ => r"C:\Windows\System32".into(),
    }
}

// --- processes ------------------------------------------------------

/// An open process.
struct Process(HANDLE);

impl Process {
    fn open(pid: u32, access: PROCESS_ACCESS_RIGHTS) -> Option<Self> {
        // SAFETY: plain system call.
        unsafe { OpenProcess(access, false, pid) }.ok().map(Self)
    }

    fn program(&self) -> Option<PathBuf> {
        let mut path = vec![0u16; 32768];
        let mut length = path.len() as u32;
        // SAFETY: `length` is the size of the buffer.
        unsafe {
            QueryFullProcessImageNameW(
                self.0,
                PROCESS_NAME_WIN32,
                PWSTR(path.as_mut_ptr()),
                &mut length,
            )
        }
        .ok()?;
        Some(String::from_utf16_lossy(&path[..length as usize]).into())
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        // SAFETY: the handle belongs to this value.
        let _ = unsafe { CloseHandle(self.0) };
    }
}

impl Started for Process {
    fn has_ended(&mut self) -> bool {
        // SAFETY: the handle is valid.
        unsafe { WaitForSingleObject(self.0, 0) == WAIT_OBJECT_0 }
    }

    fn kill(&mut self) {
        // SAFETY: the handle is valid.
        let _ = unsafe { TerminateProcess(self.0, 1) };
    }
}

fn processes() -> Vec<u32> {
    let mut pids = Vec::new();
    // SAFETY: `entry` says how large it is; the snapshot is closed at the end.
    unsafe {
        let Ok(snapshot) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else {
            return pids;
        };
        let mut entry = PROCESSENTRY32W {
            dwSize: mem::size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        let mut next = Process32FirstW(snapshot, &mut entry);
        while next.is_ok() {
            pids.push(entry.th32ProcessID);
            next = Process32NextW(snapshot, &mut entry);
        }
        let _ = CloseHandle(snapshot);
    }
    pids
}

/// Start a program that this process, its console and its job have no hold on.
/// `std::process` would let it inherit handles, for example of the port that
/// the next daemon wants to listen on.
fn spawn_detached(program: &Path, args: &[OsString], dir: &Path) -> io::Result<Process> {
    let command = folders::command_line(program.as_os_str(), args);
    let detached = DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP;
    let start = |flags| {
        let mut command: Vec<u16> = command.encode_utf16().chain([0]).collect();
        let startup = STARTUPINFOW {
            cb: mem::size_of::<STARTUPINFOW>() as u32,
            ..Default::default()
        };
        let mut process = PROCESS_INFORMATION::default();
        // SAFETY: everything passed outlives the call, and the command line may
        // be changed by it.
        unsafe {
            CreateProcessW(
                &HSTRING::from(program),
                Some(PWSTR(command.as_mut_ptr())),
                None,
                None,
                false,
                flags,
                None,
                &HSTRING::from(dir),
                &startup,
                &mut process,
            )?;
            let _ = CloseHandle(process.hThread);
        }
        Ok(Process(process.hProcess))
    };
    // Not every job lets its processes leave.
    start(detached | CREATE_BREAKAWAY_FROM_JOB).or_else(|_: windows::core::Error| {
        start(detached).map_err(|e: windows::core::Error| io::Error::from(e))
    })
}

fn run_installer(installer: &Path, staged: &Path, work_dir: &Path) -> io::Result<()> {
    let mut child = Command::new(installer)
        .arg("/S")
        .raw_arg(format!("/STAGE=\"{}\"", staged.display()))
        .current_dir(work_dir)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    let deadline = Instant::now() + INSTALLER_LIMIT;
    loop {
        match child.try_wait()? {
            Some(status) if status.success() => return Ok(()),
            Some(status) => {
                return Err(io::Error::other(format!("the installer failed: {status}")));
            }
            None if Instant::now() >= deadline => {
                child.kill()?;
                child.wait()?;
                return Err(io::Error::new(
                    io::ErrorKind::TimedOut,
                    "the installer takes too long",
                ));
            }
            None => thread::sleep(Duration::from_millis(100)),
        }
    }
}

/// Have the programs on the disk before the folders are swapped, as far as
/// that is possible.
fn flush_programs(folder: &Path) {
    let Ok(entries) = fs::read_dir(folder) else {
        return;
    };
    for path in entries.flatten().map(|entry| entry.path()) {
        if path.is_file() {
            let result = File::options()
                .write(true)
                .open(&path)
                .and_then(|file| file.sync_all());
            if let Err(e) = result {
                log::debug!("cannot flush {}: {e}", path.display());
            }
        }
    }
}

// --- registry -------------------------------------------------------

/// Have `program` look at the journal at the next login, in case the power
/// goes while there is no installed folder.
fn schedule_repair(program: &Path, journal: &Path) -> io::Result<()> {
    let command = folders::command_line(
        program.as_os_str(),
        &[APPLY_ARGUMENT.into(), journal.as_os_str().to_owned()],
    );
    if command.encode_utf16().count() > RUN_ONCE_LIMIT {
        return Err(io::Error::other(
            "the path is too long to be started at the next login",
        ));
    }
    set_text(RUN_ONCE_KEY, RUN_ONCE_VALUE, &command)
}

/// Show `version` in the list of installed programs.
fn register(installed: &Path, version: Version) {
    // Not if that entry belongs to a copy somewhere else.
    let listed = text(UNINSTALL_KEY, w!("InstallLocation"));
    if listed.is_none_or(|listed| comparable(listed.as_ref()) != comparable(installed)) {
        log::debug!("not in the list of installed programs");
        return;
    }
    let result =
        set_text(UNINSTALL_KEY, w!("DisplayVersion"), &version.to_string()).and_then(|()| {
            let kilobytes = (folders::size(installed)? / 1024) as u32;
            // SAFETY: the length passed is that of the value.
            check(unsafe {
                RegSetKeyValueW(
                    HKEY_CURRENT_USER,
                    UNINSTALL_KEY,
                    w!("EstimatedSize"),
                    REG_DWORD.0,
                    Some((&raw const kilobytes).cast()),
                    4,
                )
            })
        });
    if let Err(e) = result {
        log::warn!("cannot update the list of installed programs: {e}");
    }
}

fn text(key: PCWSTR, name: PCWSTR) -> Option<String> {
    let mut value = vec![0u16; 2048];
    let mut size = (value.len() * 2) as u32;
    // SAFETY: `size` is the size of the buffer.
    let result = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            key,
            name,
            RRF_RT_REG_SZ,
            None::<*mut REG_VALUE_TYPE>,
            Some(value.as_mut_ptr().cast()),
            Some(&mut size),
        )
    };
    let length = value.iter().position(|&unit| unit == 0)?;
    (result == ERROR_SUCCESS).then(|| String::from_utf16_lossy(&value[..length]))
}

fn set_text(key: PCWSTR, name: PCWSTR, value: &str) -> io::Result<()> {
    let value: Vec<u16> = value.encode_utf16().chain([0]).collect();
    // SAFETY: the length passed is that of the value.
    check(unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            key,
            name,
            REG_SZ.0,
            Some(value.as_ptr().cast()),
            (value.len() * 2) as u32,
        )
    })
}

fn check(result: WIN32_ERROR) -> io::Result<()> {
    match result {
        ERROR_SUCCESS => Ok(()),
        WIN32_ERROR(code) => Err(io::Error::from_raw_os_error(code as i32)),
    }
}

// --- publisher and version --------------------------------------------

/// Whose signature a new version needs.
enum Publisher {
    Signer(Signer),
    /// Any, or none, for test builds.
    Anyone,
}

/// Name and organization in the certificate a file is signed with. The rest of
/// the subject, such as the address, can change when it is renewed.
#[derive(Debug, PartialEq, Eq)]
struct Signer {
    name: String,
    organization: String,
}

/// The publisher a new version must have to replace the one in `installed`.
fn required_publisher(installed: &Path) -> Result<Publisher, UpdateError> {
    match signer(&installed.join(PROGRAM), false) {
        Ok(signer) => Ok(Publisher::Signer(signer)),
        Err(_) if keys::test_value("ROAMKEY_UPDATE_ALLOW_UNSIGNED").as_deref() == Some("1") => {
            log::warn!("test build: accepting a new version of any publisher");
            Ok(Publisher::Anyone)
        }
        Err(e) => {
            log::warn!("this program has no valid signature to compare a new one with: {e}");
            Err(UpdateError::Publisher)
        }
    }
}

/// Whether `file`, an exe, is intact, from `publisher`, and `version`.
fn verify(file: &Path, version: Version, publisher: &Publisher) -> Result<(), UpdateError> {
    if let Publisher::Signer(expected) = publisher {
        let found = signer(file, true).map_err(|e| {
            log::error!("{} has no valid signature: {e}", file.display());
            UpdateError::Publisher
        })?;
        if found != *expected {
            log::error!("{} is signed by {found:?}", file.display());
            return Err(UpdateError::Publisher);
        }
    }
    let found = file_version(file);
    if found != Some(version) {
        log::error!("expected version {version}, found {found:?}");
        return Err(UpdateError::Corrupt);
    }
    Ok(())
}

/// Who signed `file`, if the signature is valid and Windows trusts it.
///
/// `revocation` also asks the certificate authority whether it has withdrawn a
/// certificate. That answer cannot always be had, for example behind a
/// firewall, and must not keep such computers from updating: the file has
/// already been compared with information signed with RoamKey's own key. So
/// only a clear "withdrawn" counts.
fn signer(file: &Path, revocation: bool) -> windows::core::Result<Signer> {
    let result = check_signature(file, revocation);
    let undecided = [
        CRYPT_E_REVOCATION_OFFLINE,
        CRYPT_E_NO_REVOCATION_CHECK,
        CERT_E_REVOCATION_FAILURE,
    ];
    match result {
        Err(e) if revocation && undecided.contains(&e.code()) => {
            log::warn!("cannot find out whether the certificate was withdrawn: {e}");
            check_signature(file, false)
        }
        result => result,
    }
}

fn check_signature(file: &Path, revocation: bool) -> windows::core::Result<Signer> {
    let path = HSTRING::from(file);
    let mut file_info = WINTRUST_FILE_INFO {
        cbStruct: mem::size_of::<WINTRUST_FILE_INFO>() as u32,
        pcwszFilePath: PCWSTR(path.as_ptr()),
        ..Default::default()
    };
    let mut data = WINTRUST_DATA {
        cbStruct: mem::size_of::<WINTRUST_DATA>() as u32,
        dwUIChoice: WTD_UI_NONE,
        fdwRevocationChecks: if revocation {
            WTD_REVOKE_WHOLECHAIN
        } else {
            WTD_REVOKE_NONE
        },
        dwUnionChoice: WTD_CHOICE_FILE,
        Anonymous: WINTRUST_DATA_0 {
            pFile: &mut file_info,
        },
        dwStateAction: WTD_STATEACTION_VERIFY,
        dwProvFlags: if revocation {
            WTD_REVOCATION_CHECK_CHAIN_EXCLUDE_ROOT | WTD_DISABLE_MD2_MD4
        } else {
            WTD_DISABLE_MD2_MD4
        },
        ..Default::default()
    };
    let mut action = WINTRUST_ACTION_GENERIC_VERIFY_V2;
    // No window: never ask the user.
    let window = HWND(INVALID_HANDLE_VALUE.0);
    // SAFETY: `data` and what it points to outlive both calls, and the
    // certificate is read before the second one frees it.
    unsafe {
        let result = WinVerifyTrust(window, &mut action, (&raw mut data).cast());
        let signer = if result == 0 {
            read_signer(data.hWVTStateData)
                .ok_or_else(|| windows::core::Error::from(windows::Win32::Foundation::E_FAIL))
        } else {
            Err(HRESULT(result).into())
        };
        data.dwStateAction = WTD_STATEACTION_CLOSE;
        WinVerifyTrust(window, &mut action, (&raw mut data).cast());
        signer
    }
}

/// # Safety
/// `state` is that of a `WinVerifyTrust` that has not been closed.
unsafe fn read_signer(state: HANDLE) -> Option<Signer> {
    // SAFETY: each pointer is checked before it is used.
    unsafe {
        let provider = WTHelperProvDataFromStateData(state);
        if provider.is_null() {
            return None;
        }
        let signer = WTHelperGetProvSignerFromChain(provider, 0, false, 0);
        if signer.is_null() {
            return None;
        }
        let certificate = WTHelperGetProvCertFromChain(signer, 0);
        if certificate.is_null() || (*certificate).pCert.is_null() {
            return None;
        }
        let attribute = |id: PCSTR| {
            let mut value = [0u16; 512];
            let length = CertGetNameStringW(
                (*certificate).pCert,
                CERT_NAME_ATTR_TYPE,
                0,
                Some(id.as_ptr().cast::<c_void>()),
                Some(&mut value),
            );
            // The length includes the final 0; just that means "none".
            let text = &value[..(length as usize).saturating_sub(1)];
            String::from_utf16_lossy(text)
        };
        let signer = Signer {
            name: attribute(s!("2.5.4.3")),
            organization: attribute(s!("2.5.4.10")),
        };
        (!signer.name.is_empty()).then_some(signer)
    }
}

/// From the version information of an exe.
fn file_version(file: &Path) -> Option<Version> {
    let path = HSTRING::from(file);
    // SAFETY: the buffer has the size asked for, and `info` points into it.
    unsafe {
        let size = GetFileVersionInfoSizeW(&path, None);
        if size == 0 {
            return None;
        }
        let mut data = vec![0u8; size as usize];
        GetFileVersionInfoW(&path, None, size, data.as_mut_ptr().cast()).ok()?;
        let mut info: *mut c_void = ptr::null_mut();
        let mut length = 0;
        let found = VerQueryValueW(data.as_ptr().cast(), w!(r"\"), &mut info, &mut length);
        if !found.as_bool() || (length as usize) < mem::size_of::<VS_FIXEDFILEINFO>() {
            return None;
        }
        let info = slice::from_raw_parts(info.cast::<u8>(), length as usize)
            .as_ptr()
            .cast::<VS_FIXEDFILEINFO>()
            .read_unaligned();
        Some(Version {
            major: info.dwFileVersionMS >> 16,
            minor: info.dwFileVersionMS & 0xffff,
            patch: info.dwFileVersionLS >> 16,
        })
    }
}
