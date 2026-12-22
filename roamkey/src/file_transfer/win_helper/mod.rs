//! Windows native-drop helper process (`--roamkey-native-drop`), contracts
//! 4.6 and 4.7. What to do is decided by `helper_proto::rules`, which is
//! tested on every system; this module only touches the desktop.
//!
//! Threads of a session:
//!
//! - The main thread runs the [`Session`] state machine and is the only
//!   writer of standard output. It never calls into other programs, so its
//!   deadlines hold even if Explorer or the target app hangs.
//! - One reads standard input, one waits for the parent process.
//! - Every call into another program gets a thread with its own STA. If it
//!   gets stuck it is left behind; the process exit ends it.
//! - The input hooks have their own thread ([`deliver::InputWatch`]).

mod deliver;
mod overlay;
mod target;

use std::io::{self, BufRead, Read, Write};
use std::marker::PhantomData;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

use input_event::DragPreview;
use windows::Win32::Foundation::{FILETIME, HANDLE};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
};
use windows::Win32::System::Ole::{OleInitialize, OleUninitialize};
use windows::Win32::System::Threading::{
    GetCurrentProcess, GetProcessTimes, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION,
    PROCESS_SYNCHRONIZE, TerminateProcess, WaitForSingleObject,
};
use windows::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, DPI_AWARENESS_PER_MONITOR_AWARE,
    GetAwarenessFromDpiAwarenessContext, GetThreadDpiAwarenessContext,
    SetProcessDpiAwarenessContext,
};
use windows::Win32::UI::WindowsAndMessaging::{DispatchMessageW, GetMessageW, MSG};
use windows::core::Owned;

use self::deliver::InputWatch;
use self::target::Baseline;
use super::helper_proto::rules::{
    EXIT_BAD_INPUT, EXIT_EXPIRED, EXIT_OK, SESSION_LIFETIME, Session, SessionAction, SessionEvent,
    parse_point,
};
use super::helper_proto::{
    DeliverResult, HelperTarget, MAX_LINE_BYTES, MAX_PREVIEW_BYTES, NoDropReason, parse_command,
    parse_preview,
};

const EXIT_FAILED: i32 = 1;
/// A drag offer lives for 120 s, same as on macOS.
const PREVIEW_LIFETIME: Duration = Duration::from_secs(121);
const PREVIEW_INPUT_TIMEOUT: Duration = Duration::from_secs(5);
/// From "should exit" to being terminated.
const EXIT_GRACE: Duration = Duration::from_secs(3);

/// Entry point of the helper process; returns the exit code.
pub(crate) fn main() -> i32 {
    let dpi_aware = become_dpi_aware();
    let args: Option<Vec<String>> = std::env::args_os()
        .skip(2)
        .map(|a| a.into_string().ok())
        .collect();
    let Some(args) = args else {
        return EXIT_BAD_INPUT;
    };
    match args.split_first() {
        Some((mode, [])) if mode == "--preview" => preview(),
        Some((mode, [])) if mode == "--reveal" => session(None),
        Some((mode, point)) if mode == "--session" => match parse_point(point) {
            Ok(point) => session(Some(Start { point, dpi_aware })),
            Err(_) => EXIT_BAD_INPUT,
        },
        _ => EXIT_BAD_INPUT,
    }
}

/// Without it every coordinate would be a scaled one. Must come before any
/// window or thread exists.
fn become_dpi_aware() -> bool {
    // SAFETY: plain calls without pointers; the context values are
    // constants or come from the call before.
    unsafe {
        if let Err(e) = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) {
            note(format_args!("cannot set DPI awareness: {e}"));
        }
        GetAwarenessFromDpiAwarenessContext(GetThreadDpiAwarenessContext())
            == DPI_AWARENESS_PER_MONITOR_AWARE
    }
}

/// Diagnostics go to standard error, which may not exist. Never names,
/// paths or input.
fn note(text: std::fmt::Arguments) {
    let _ = writeln!(io::stderr(), "native-drop: {text}");
}

/// Ends the process without waiting for threads stuck in other programs or
/// for DLL detach routines. Windows removes hooks and windows with it.
fn terminate(code: i32) -> ! {
    // SAFETY: the pseudo handle of this process is always valid.
    unsafe {
        let _ = TerminateProcess(GetCurrentProcess(), code as u32);
    }
    // Not reached; `TerminateProcess` on itself does not return.
    std::process::abort()
}

// ------------------------------------------------------------------- parent

/// Handle of the process that started us.
struct Parent(Owned<HANDLE>);

// SAFETY: a process handle is valid on every thread.
unsafe impl Send for Parent {}

impl Parent {
    /// `None` if it is already gone.
    fn open() -> Option<Self> {
        let pid = parent_pid()?;
        let access = PROCESS_SYNCHRONIZE | PROCESS_QUERY_LIMITED_INFORMATION;
        // SAFETY: a successful call returns a handle that we own.
        let handle = unsafe { Owned::new(OpenProcess(access, false, pid).ok()?) };
        // SAFETY: pseudo handle, never closed.
        let own = created(unsafe { GetCurrentProcess() })?;
        // A process younger than its child has taken over a dead one's id.
        (created(*handle)? <= own).then_some(Self(handle))
    }
}

fn parent_pid() -> Option<u32> {
    let own = std::process::id();
    let mut entry = PROCESSENTRY32W {
        dwSize: size_of::<PROCESSENTRY32W>() as u32,
        ..Default::default()
    };
    // SAFETY: the snapshot handle is owned until the end of the function;
    // `entry` is a live struct with its size set.
    unsafe {
        let snapshot = Owned::new(CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0).ok()?);
        Process32FirstW(*snapshot, &mut entry).ok()?;
        while entry.th32ProcessID != own {
            Process32NextW(*snapshot, &mut entry).ok()?;
        }
    }
    Some(entry.th32ParentProcessID)
}

fn created(process: HANDLE) -> Option<u64> {
    let mut times = [FILETIME::default(); 4];
    let [creation, exit, kernel, user] = &mut times;
    // SAFETY: the caller keeps `process` open; the pointers are to live
    // locals.
    unsafe { GetProcessTimes(process, creation, exit, kernel, user).ok()? };
    Some((u64::from(times[0].dwHighDateTime) << 32) | u64::from(times[0].dwLowDateTime))
}

/// Calls `stop` once the parent is gone or `lifetime` is over, and ends the
/// process shortly after if that did not. This is the backstop for every
/// other limit: it depends on nothing but the scheduler.
fn guard(
    parent: Option<Parent>,
    lifetime: Duration,
    stop: impl FnOnce() + Send + 'static,
) -> io::Result<()> {
    std::thread::Builder::new()
        .name("guard".into())
        .spawn(move || {
            if let Some(parent) = parent {
                let ms = u32::try_from(lifetime.as_millis()).unwrap_or(u32::MAX - 1);
                // SAFETY: `parent` keeps the handle open during the wait.
                unsafe { WaitForSingleObject(*parent.0, ms) };
            } else {
                std::thread::sleep(lifetime);
            }
            stop();
            std::thread::sleep(EXIT_GRACE);
            terminate(EXIT_EXPIRED);
        })
        .map(drop)
}

// ---------------------------------------------------------------------- COM

/// COM and OLE on this thread, as an STA.
struct Ole(PhantomData<*const ()>);

impl Ole {
    fn new() -> windows::core::Result<Self> {
        // SAFETY: balanced by `Drop` on the same thread, `Self` is not Send.
        unsafe { OleInitialize(None)? };
        Ok(Self(PhantomData))
    }
}

impl Drop for Ole {
    fn drop(&mut self) {
        // SAFETY: only exists after a successful `OleInitialize` here.
        unsafe { OleUninitialize() };
    }
}

/// Runs `job` on its own thread, which stays behind if `job` hangs.
fn detached(name: &str, job: impl FnOnce() + Send + 'static) -> io::Result<()> {
    std::thread::Builder::new()
        .name(name.into())
        .spawn(job)
        .map(drop)
}

// ------------------------------------------------------------------ session

struct Start {
    point: Option<(i32, i32)>,
    dpi_aware: bool,
}

/// `start` is `None` for `--reveal`.
fn session(start: Option<Start>) -> i32 {
    let (events, inbox) = mpsc::channel();
    let mut session = Session::new(Instant::now(), start.is_some());

    let on_parent_exit = events.clone();
    let on_input = events.clone();
    // Standard input closes with the parent too, so not finding the parent
    // process is no reason to give up here.
    let started = guard(Parent::open(), SESSION_LIFETIME, move || {
        let _ = on_parent_exit.send(SessionEvent::Closed);
    })
    .and_then(|()| detached("stdin", move || read_commands(&on_input)));
    if let Err(e) = started {
        note(format_args!("cannot start a thread: {e}"));
        return EXIT_FAILED;
    }

    let mut work = Work {
        events,
        baseline: Arc::default(),
        folder: None,
        watch: None,
        abandoned: Arc::default(),
    };
    if let Some(start) = start {
        work.resolve(start);
    }
    loop {
        let wait = session.deadline().saturating_duration_since(Instant::now());
        let event = match inbox.recv_timeout(wait) {
            Ok(event) => event,
            Err(RecvTimeoutError::Timeout) => SessionEvent::Tick,
            Err(RecvTimeoutError::Disconnected) => SessionEvent::Closed,
        };
        if let SessionEvent::Resolved(HelperTarget::Folder(dir)) = &event {
            work.folder = Some(dir.clone());
        }
        for action in session.on(event, Instant::now()) {
            work.perform(action);
        }
    }
}

/// Everything the state machine asks for.
struct Work {
    events: Sender<SessionEvent>,
    baseline: Arc<OnceLock<Baseline>>,
    folder: Option<PathBuf>,
    /// The input hooks, removed when dropped.
    watch: Option<InputWatch>,
    /// See [`SessionAction::AbandonDelivery`].
    abandoned: Arc<AtomicBool>,
}

impl Work {
    fn perform(&mut self, action: SessionAction) {
        match action {
            SessionAction::Send(line) => {
                let mut out = io::stdout().lock();
                if out
                    .write_all(line.as_bytes())
                    .and_then(|()| out.flush())
                    .is_err()
                {
                    // Nobody is listening any more.
                    let _ = self.events.send(SessionEvent::Closed);
                }
            }
            SessionAction::ArmHooks => match InputWatch::start() {
                Ok(watch) => self.watch = Some(watch),
                Err(e) => {
                    note(format_args!("cannot watch for input: {e}"));
                    let _ = self.events.send(SessionEvent::HooksFailed);
                }
            },
            SessionAction::DisarmHooks => self.watch = None,
            SessionAction::AbandonDelivery => self.abandoned.store(true, Ordering::SeqCst),
            SessionAction::Deliver { serial, dir } => self.deliver(serial, dir),
            SessionAction::Reveal { serial, paths } => self.reveal(serial, paths),
            SessionAction::Exit(code) => {
                self.watch = None;
                terminate(code);
            }
        }
    }

    fn resolve(&self, start: Start) {
        let (events, baseline) = (self.events.clone(), self.baseline.clone());
        let result = detached("resolve", move || {
            let unknown = HelperTarget::NoDrop(NoDropReason::Unknown);
            let target = match Ole::new() {
                Ok(_ole) if start.dpi_aware => {
                    let (target, base) = target::resolve(start.point);
                    if let Some(base) = base {
                        let _ = baseline.set(base);
                    }
                    target
                }
                _ => unknown,
            };
            let _ = events.send(SessionEvent::Resolved(target));
        });
        if result.is_err() {
            let unknown = HelperTarget::NoDrop(NoDropReason::Unknown);
            let _ = self.events.send(SessionEvent::Resolved(unknown));
        }
    }

    fn deliver(&self, serial: u64, dir: PathBuf) {
        let failed = SessionEvent::Delivered {
            serial,
            result: DeliverResult::Error,
        };
        // Without working hooks new input would go unnoticed.
        let watching = self.watch.as_ref().is_some_and(InputWatch::is_alive);
        let (Some(base), true) = (self.baseline.get().copied(), watching) else {
            let _ = self.events.send(failed);
            return;
        };
        let (events, abandoned) = (self.events.clone(), self.abandoned.clone());
        let result = detached("deliver", move || {
            let ole = Ole::new();
            let result = match &ole {
                Ok(_) => deliver::deliver(&dir, &base, &abandoned),
                Err(_) => DeliverResult::Error,
            };
            let _ = events.send(SessionEvent::Delivered { serial, result });
            // The target may still hold our data object. Calls to it need
            // this apartment, so keep serving them until the process ends.
            pump_forever();
        });
        if result.is_err() {
            let _ = self.events.send(failed);
        }
    }

    fn reveal(&self, serial: u64, paths: Vec<PathBuf>) {
        let (events, folder) = (self.events.clone(), self.folder.clone());
        let result = detached("reveal", move || {
            let ok = Ole::new().is_ok_and(|_ole| deliver::reveal(&paths, folder.as_deref()));
            let _ = events.send(SessionEvent::Revealed { serial, ok });
        });
        if result.is_err() {
            let _ = self
                .events
                .send(SessionEvent::Revealed { serial, ok: false });
        }
    }
}

fn pump_forever() -> ! {
    let mut msg = MSG::default();
    // SAFETY: `msg` is a live local and dispatched unchanged. -1 (an error)
    // ends the loop like WM_QUIT.
    while unsafe { GetMessageW(&mut msg, None, 0, 0) }.0 > 0 {
        // SAFETY: as above.
        unsafe { DispatchMessageW(&msg) };
    }
    loop {
        std::thread::park();
    }
}

/// A line without a terminator is a command cut short: it counts as "input
/// closed", never as a command.
fn read_commands(events: &Sender<SessionEvent>) {
    let mut input = io::stdin().lock();
    loop {
        let mut line = Vec::new();
        let read = input
            .by_ref()
            .take(MAX_LINE_BYTES as u64 + 1)
            .read_until(b'\n', &mut line);
        let event = match read {
            Err(_) => SessionEvent::Closed,
            Ok(_) if line.len() > MAX_LINE_BYTES => SessionEvent::BadInput,
            Ok(_) if !line.ends_with(b"\n") => SessionEvent::Closed,
            Ok(_) => std::str::from_utf8(&line)
                .ok()
                .and_then(|line| parse_command(line).ok())
                .map_or(SessionEvent::BadInput, SessionEvent::Command),
        };
        let last = matches!(event, SessionEvent::Closed | SessionEvent::BadInput);
        if events.send(event).is_err() || last {
            return;
        }
    }
}

// ------------------------------------------------------------------ preview

/// The name may contain anything but control characters, so the end of the
/// input is the only end marker: closing standard input means "complete",
/// not "stop". Stopping is up to the parent (kill) and [`guard`].
fn preview() -> i32 {
    let Some(parent) = Parent::open() else {
        return EXIT_FAILED;
    };
    let stop = Arc::new(AtomicBool::new(false));
    let on_end = stop.clone();
    if guard(Some(parent), PREVIEW_LIFETIME, move || {
        on_end.store(true, Ordering::SeqCst);
    })
    .is_err()
    {
        return EXIT_FAILED;
    }
    let (done, input) = mpsc::channel();
    let reader = detached("stdin", move || {
        let mut text = String::new();
        let read = io::stdin()
            .take(MAX_PREVIEW_BYTES as u64 + 1)
            .read_to_string(&mut text);
        let _ = done.send(read.map(|_| text));
    });
    if reader.is_err() {
        return EXIT_FAILED;
    }
    let Ok(Ok(text)) = input.recv_timeout(PREVIEW_INPUT_TIMEOUT) else {
        return EXIT_BAD_INPUT;
    };
    let Ok((count, folder, name)) = parse_preview(&text) else {
        return EXIT_BAD_INPUT;
    };
    let image = DragPreview {
        name,
        folder,
        count,
    };
    if !image.valid() {
        return EXIT_BAD_INPUT;
    }
    let Ok(_ole) = Ole::new() else {
        return EXIT_FAILED;
    };
    match overlay::run_preview(&image, &stop) {
        Ok(()) => EXIT_OK,
        Err(e) => {
            note(format_args!("cannot show the drag image: {e}"));
            EXIT_FAILED
        }
    }
}
