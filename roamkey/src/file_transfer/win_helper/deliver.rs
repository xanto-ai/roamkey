//! Watching for new input, dropping files on an app and showing them in
//! Explorer (research R06).

use std::cell::Cell;
use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{
    DRAGDROP_S_CANCEL, DRAGDROP_S_DROP, HANDLE, HINSTANCE, LPARAM, LRESULT, S_OK, WAIT_OBJECT_0,
    WPARAM,
};
use windows::Win32::System::Com::{DVASPECT_CONTENT, FORMATETC, IDataObject, TYMED_HGLOBAL};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Ole::{
    CF_HDROP, DROPEFFECT, DROPEFFECT_COPY, DROPEFFECT_NONE, DROPEFFECT_SCROLL, DoDragDrop,
    IDropSource, IDropSource_Impl,
};
use windows::Win32::System::SystemServices::MODIFIERKEYS_FLAGS;
use windows::Win32::System::Threading::{
    CreateEventW, GetCurrentThread, INFINITE, SetEvent, SetThreadPriority, THREAD_PRIORITY_HIGHEST,
};
use windows::Win32::UI::Shell::Common::ITEMIDLIST;
use windows::Win32::UI::Shell::{
    ILFindLastID, IShellFolder, SHBindToObject, SHOpenFolderAndSelectItems, SHParseDisplayName,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, HC_ACTION, HHOOK, KillTimer, MSG, MWMO_INPUTAVAILABLE,
    MsgWaitForMultipleObjectsEx, PM_REMOVE, PeekMessageW, QS_ALLINPUT, SetTimer, SetWindowsHookExW,
    WH_KEYBOARD_LL, WH_MOUSE_LL, WM_KEYDOWN, WM_LBUTTONDOWN, WM_MBUTTONDOWN, WM_MOUSEHWHEEL,
    WM_MOUSEWHEEL, WM_RBUTTONDOWN, WM_SYSKEYDOWN, WM_XBUTTONDOWN,
};
use windows::core::{BOOL, HRESULT, HSTRING, Owned};
use windows_core::implement;

use super::super::helper_proto::rules::{
    DragReturn, DragStep, drag_step, drop_outcome, is_plain_windows_path, may_deliver, may_reveal,
    shell_path,
};
use super::super::helper_proto::{DeliverResult, decide_delivery};
use super::note;
use super::target::{Baseline, CoMem, foreground_window, pointer, window_at};

// ------------------------------------------------------------ input counter

/// Mouse buttons and keys pressed and wheel steps since the hooks were
/// installed. A count and nothing else: never which key or where.
static NEW_INPUT: AtomicU64 = AtomicU64::new(0);

/// Low-level mouse and keyboard hooks that count and let everything pass.
/// Dropping it removes them.
///
/// They need a thread that always answers at once, because all input in the
/// session waits for it. The delivery thread, which may hang in the target
/// app, must not be the one.
pub(super) struct InputWatch {
    stop: Arc<Event>,
    thread: Option<JoinHandle<()>>,
}

impl InputWatch {
    pub(super) fn start() -> io::Result<Self> {
        let stop = Arc::new(Event::new()?);
        let (ready, installed) = mpsc::channel();
        let on_thread = stop.clone();
        let thread = std::thread::Builder::new()
            .name("input-watch".into())
            .spawn(move || watch_input(&on_thread, &ready))?;
        // From here on every return path drops `watch` or hands it out.
        let mut watch = Self {
            stop,
            thread: Some(thread),
        };
        match installed.recv_timeout(Duration::from_secs(2)) {
            Ok(Ok(())) => Ok(watch),
            Ok(Err(e)) => Err(e.into()),
            Err(_) => {
                // Do not wait for it any longer. When it does get there, it
                // finds nobody listening and removes the hooks again.
                watch.thread = None;
                Err(io::ErrorKind::TimedOut.into())
            }
        }
    }

    pub(super) fn is_alive(&self) -> bool {
        self.thread.as_ref().is_some_and(|t| !t.is_finished())
    }
}

impl Drop for InputWatch {
    fn drop(&mut self) {
        // SAFETY: the event is open as long as `self.stop` lives.
        let signalled = unsafe { SetEvent(*self.stop.0) }.is_ok();
        // Wait, so that "dropped" means "removed". The thread only ever
        // waits for this event.
        if let (true, Some(thread)) = (signalled, self.thread.take()) {
            let _ = thread.join();
        }
    }
}

struct Event(Owned<HANDLE>);

// SAFETY: event handles may be used from every thread at the same time.
unsafe impl Send for Event {}
// SAFETY: as above.
unsafe impl Sync for Event {}

impl Event {
    fn new() -> io::Result<Self> {
        // SAFETY: a successful call returns a handle that we own.
        Ok(Self(unsafe {
            Owned::new(CreateEventW(None, true, false, None)?)
        }))
    }
}

fn watch_input(stop: &Event, ready: &mpsc::Sender<windows::core::Result<()>>) {
    // SAFETY: the pseudo handle of this thread. Failing is harmless.
    let _ = unsafe { SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_HIGHEST) };
    // Removed at the end of this function, by the thread that set them.
    let _hooks = match install_hooks() {
        Ok(hooks) => hooks,
        Err(e) => {
            let _ = ready.send(Err(e));
            return;
        }
    };
    if ready.send(Ok(())).is_err() {
        return;
    }
    let mut msg = MSG::default();
    loop {
        // SAFETY: `stop` keeps the handle open.
        let wake = unsafe {
            MsgWaitForMultipleObjectsEx(
                Some(&[*stop.0]),
                INFINITE,
                QS_ALLINPUT,
                MWMO_INPUTAVAILABLE,
            )
        };
        // `+ 1` is "messages waiting"; anything else is `stop` or an error.
        if wake.0 != WAIT_OBJECT_0.0 + 1 {
            return;
        }
        // The hooks are called from in here. There is no window to
        // dispatch to.
        // SAFETY: `msg` is a live local.
        while unsafe { PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE) }.as_bool() {}
    }
}

fn install_hooks() -> windows::core::Result<[Owned<HHOOK>; 2]> {
    // SAFETY: the hook procedures are functions of this executable, which
    // stays loaded, and they do not unwind. Each hook is owned as soon as
    // it exists, so failing at the second one removes the first.
    unsafe {
        let module = HINSTANCE::from(GetModuleHandleW(None)?);
        let mouse = SetWindowsHookExW(WH_MOUSE_LL, Some(on_mouse), Some(module), 0)?;
        let mouse = Owned::new(mouse);
        let keyboard = SetWindowsHookExW(WH_KEYBOARD_LL, Some(on_key), Some(module), 0)?;
        Ok([mouse, Owned::new(keyboard)])
    }
}

extern "system" fn on_mouse(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    let pressed = matches!(
        wparam.0 as u32,
        WM_LBUTTONDOWN
            | WM_RBUTTONDOWN
            | WM_MBUTTONDOWN
            | WM_XBUTTONDOWN
            | WM_MOUSEWHEEL
            | WM_MOUSEHWHEEL
    );
    count_and_pass(pressed, code, wparam, lparam)
}

extern "system" fn on_key(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    let pressed = matches!(wparam.0 as u32, WM_KEYDOWN | WM_SYSKEYDOWN);
    count_and_pass(pressed, code, wparam, lparam)
}

fn count_and_pass(pressed: bool, code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if pressed && code == HC_ACTION as i32 {
        NEW_INPUT.fetch_add(1, Ordering::SeqCst);
    }
    // SAFETY: the arguments of the hook procedure, unchanged.
    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}

// ----------------------------------------------------------------- delivery

/// Drops the contents of the staging directory `dir` at the pointer, if it
/// is still where it was and nothing else happened. Needs OLE. Only returns
/// once the target app lets it.
pub(super) fn deliver(dir: &Path, base: &Baseline, abandoned: &Arc<AtomicBool>) -> DeliverResult {
    let started = Instant::now();
    let Some(dir) = drops_root().and_then(|root| staged(&root, dir)) else {
        note(format_args!("refused a path outside the receive folder"));
        return DeliverResult::Error;
    };
    if let Some(why) = changed(base) {
        return why;
    }
    let data = match data_object(&dir) {
        Ok(data) => data,
        Err(e) => {
            note(format_args!("cannot offer the files: {e}"));
            return DeliverResult::Error;
        }
    };
    let state = Rc::new(DragState::default());
    let source: IDropSource = Source {
        base: *base,
        started,
        abandoned: abandoned.clone(),
        state: state.clone(),
    }
    .into();
    let _ticks = Ticks::start();
    let mut effect = DROPEFFECT_NONE;
    // Copy only: the app must not take our files for its own.
    // SAFETY: OLE is initialized on this thread, both objects belong to it
    // and `effect` outlives the call.
    let hr = unsafe { DoDragDrop(&data, &source, DROPEFFECT_COPY, &mut effect) };
    let returned = if hr == DRAGDROP_S_DROP {
        DragReturn::Dropped
    } else if hr == DRAGDROP_S_CANCEL {
        DragReturn::Cancelled
    } else {
        note(format_args!("drag failed: {:#010x}", hr.0));
        DragReturn::Failed
    };
    drop_outcome(returned, allows(effect), state.cancelled_for.get())
}

/// Reason not to drop (any more).
fn changed(base: &Baseline) -> Option<DeliverResult> {
    let (moved, same_window) = match pointer() {
        Some(at) => {
            let (dx, dy) = (
                f64::from(at.0) - f64::from(base.point.0),
                f64::from(at.1) - f64::from(base.point.1),
            );
            (dx.hypot(dy), window_at(at) == Some((base.window, base.pid)))
        }
        None => (f64::INFINITY, false),
    };
    let foreground_changed = foreground_window() != base.foreground;
    // Pointer first and counter last, so that a click that moved something
    // is reported as a click. A window that is merely elsewhere under a
    // moved pointer has not changed.
    let elsewhere = moved > super::super::helper_proto::MOVE_TOLERANCE_PX;
    decide_delivery(
        NEW_INPUT.load(Ordering::SeqCst) != 0,
        foreground_changed,
        moved,
        same_window || elsewhere,
    )
}

fn allows(effect: DROPEFFECT) -> bool {
    effect.0 & !DROPEFFECT_SCROLL.0 != DROPEFFECT_NONE.0
}

#[derive(Default)]
struct DragState {
    calls: Cell<u32>,
    target_agrees: Cell<bool>,
    cancelled_for: Cell<Option<DeliverResult>>,
}

/// Answers for the mouse button that nobody is holding.
#[implement(IDropSource)]
struct Source {
    base: Baseline,
    started: Instant,
    abandoned: Arc<AtomicBool>,
    state: Rc<DragState>,
}

impl IDropSource_Impl for Source_Impl {
    fn QueryContinueDrag(&self, escape: BOOL, _keys: MODIFIERKEYS_FLAGS) -> HRESULT {
        let calls = self.state.calls.get().saturating_add(1);
        self.state.calls.set(calls);
        // Checked up to the last moment: `DoDragDrop` drops on whatever is
        // under the pointer now.
        let step = drag_step(
            self.abandoned.load(Ordering::SeqCst),
            escape.as_bool(),
            self.started.elapsed(),
            calls,
            self.state.target_agrees.get(),
            changed(&self.base),
        );
        match step {
            DragStep::Continue => S_OK,
            DragStep::Drop => DRAGDROP_S_DROP,
            DragStep::Cancel(why) => {
                self.state.cancelled_for.set(Some(why));
                DRAGDROP_S_CANCEL
            }
        }
    }

    fn GiveFeedback(&self, effect: DROPEFFECT) -> HRESULT {
        self.state.target_agrees.set(allows(effect));
        // S_OK: we take care of the cursor, by leaving it alone.
        S_OK
    }
}

/// The drag loop sleeps until there is a message, and the mouse may be at
/// rest: a thread timer keeps it going, and with it our time limit.
struct Ticks(usize);

impl Ticks {
    fn start() -> Self {
        // SAFETY: a timer of this thread without window or callback.
        Self(unsafe { SetTimer(None, 0, 30, None) })
    }
}

impl Drop for Ticks {
    fn drop(&mut self) {
        if self.0 != 0 {
            // SAFETY: created by `start` on this thread, `Ticks` stays
            // local to `deliver`.
            let _ = unsafe { KillTimer(None, self.0) };
        }
    }
}

// ----------------------------------------------------------- shell plumbing

type IdList = CoMem<ITEMIDLIST>;

fn parse(path: &str) -> windows::core::Result<IdList> {
    let mut id = std::ptr::null_mut();
    // SAFETY: the string lives during the call; the result is freed by
    // `CoMem`.
    unsafe { SHParseDisplayName(&HSTRING::from(path), None, &mut id, 0, None)? };
    Ok(CoMem(id))
}

/// ID of the item within its folder. Points into `id`.
fn last(id: &IdList) -> *const ITEMIDLIST {
    // SAFETY: `id` is a valid ID list from `parse`.
    unsafe { ILFindLastID(id.0) }
}

/// The entries of `dir` as Explorer would offer them.
fn data_object(dir: &str) -> io::Result<IDataObject> {
    let mut items = Vec::new();
    for entry in std::fs::read_dir(dir)? {
        let path = entry?.path();
        let path = path.to_str().ok_or(io::ErrorKind::InvalidData)?;
        items.push(parse(path)?);
    }
    if items.is_empty() {
        return Err(io::ErrorKind::NotFound.into());
    }
    let folder = parse(dir)?;
    let children: Vec<_> = items.iter().map(last).collect();
    let hdrop = FORMATETC {
        cfFormat: CF_HDROP.0,
        ptd: std::ptr::null_mut(),
        dwAspect: DVASPECT_CONTENT.0,
        lindex: -1,
        tymed: TYMED_HGLOBAL.0 as u32,
    };
    // SAFETY: COM is initialized on this thread. `folder` and `items` keep
    // the ID lists alive during the calls; the data object copies them.
    unsafe {
        let folder: IShellFolder = SHBindToObject(None, folder.0, None)?;
        let data: IDataObject = folder.GetUIObjectOf(Default::default(), &children, None)?;
        // What practically every app looks for.
        // S_FALSE is a "no" as well.
        if data.QueryGetData(&hdrop) != S_OK {
            return Err(io::ErrorKind::Unsupported.into());
        }
        Ok(data)
    }
}

/// Selects the files in Explorer. `folder` is the drop target of this
/// session, whose entries may be shown as well.
pub(super) fn reveal(paths: &[PathBuf], folder: Option<&Path>) -> bool {
    let Some(groups) = revealable(paths, drops_root().as_deref(), folder) else {
        note(format_args!("refused to show a path"));
        return false;
    };
    // Show as much as possible, but report any failure.
    let mut ok = true;
    for (parent, files) in groups {
        if let Err(e) = select(&parent, &files) {
            note(format_args!("cannot show the files: {e}"));
            ok = false;
        }
    }
    ok
}

fn select(parent: &str, files: &[String]) -> windows::core::Result<()> {
    let folder = parse(parent)?;
    let items = files
        .iter()
        .map(|f| parse(f))
        .collect::<Result<Vec<_>, _>>()?;
    let children: Vec<_> = items.iter().map(last).collect();
    // SAFETY: COM is initialized; the ID lists live until after the call.
    unsafe { SHOpenFolderAndSelectItems(folder.0, Some(&children), 0) }
}

// -------------------------------------------------------------- path checks

/// Same place as `drag::windows::drops_root`, worked out here on purpose:
/// standard input must not be able to move it.
fn drops_root() -> Option<PathBuf> {
    let base = PathBuf::from(std::env::var_os("LOCALAPPDATA")?);
    base.is_absolute()
        .then(|| base.join("RoamKey").join("Cache").join("drops"))
}

/// The real path as stored on disk: long names, on-disk case, links and
/// `\\?\` resolved. Paths that rely on `..` and the like are refused before
/// the file system gets to see them.
fn canonical(path: &Path) -> Option<String> {
    if !is_plain_windows_path(path.to_str()?) {
        return None;
    }
    let real = std::fs::canonicalize(path).ok()?;
    real.into_os_string().into_string().ok()
}

/// `dir` if it is a staging directory in the receive folder `root`.
fn staged(root: &Path, dir: &Path) -> Option<String> {
    let dir = canonical(dir)?;
    (may_deliver(&canonical(root)?, &dir) && Path::new(&dir).is_dir())
        .then(|| shell_path(&dir))
        .flatten()
}

/// Paths by parent folder, `None` if any of them may not be shown.
fn revealable(
    paths: &[PathBuf],
    drops: Option<&Path>,
    folder: Option<&Path>,
) -> Option<BTreeMap<String, Vec<String>>> {
    let drops = drops.and_then(canonical);
    let folder = folder.and_then(canonical);
    let mut groups = BTreeMap::<_, Vec<_>>::new();
    for path in paths {
        let real = canonical(path)?;
        if !may_reveal(drops.as_deref(), folder.as_deref(), &real) {
            return None;
        }
        let real = shell_path(&real)?;
        let parent = Path::new(&real).parent()?.to_str()?.to_owned();
        groups.entry(parent).or_default().push(real);
    }
    (!groups.is_empty()).then_some(groups)
}

/// Temporary directories only: no windows, hooks or helper process.
#[cfg(test)]
mod tests {
    use super::*;
    use std::os::windows::ffi::{OsStrExt, OsStringExt};
    use windows::Win32::Storage::FileSystem::GetShortPathNameW;
    use windows::core::PCWSTR;

    struct Place {
        _tmp: tempfile::TempDir,
        base: PathBuf,
        drops: PathBuf,
        stage: PathBuf,
    }

    fn place() -> Place {
        let tmp = tempfile::tempdir().unwrap();
        let base = tmp.path().to_path_buf();
        let drops = base.join("receive drops");
        let stage = drops.join(".roamkey-Ab12");
        std::fs::create_dir_all(&stage).unwrap();
        std::fs::write(stage.join("a.txt"), b"a").unwrap();
        for other in ["receive drops2", "outside"] {
            let dir = base.join(other).join(".roamkey-Ab12");
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join("a.txt"), b"a").unwrap();
        }
        Place {
            _tmp: tmp,
            base,
            drops,
            stage,
        }
    }

    fn short(path: &Path) -> PathBuf {
        let wide: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
        let mut buf = [0u16; 1024];
        // SAFETY: NUL-terminated input, output with its length.
        let len = unsafe { GetShortPathNameW(PCWSTR(wide.as_ptr()), Some(&mut buf)) } as usize;
        assert!(len > 0 && len < buf.len());
        std::ffi::OsString::from_wide(&buf[..len]).into()
    }

    #[test]
    fn every_spelling_of_the_staging_directory_is_accepted() {
        let p = place();
        let plain = staged(&p.drops, &p.stage).unwrap();
        assert!(!plain.starts_with(r"\\?\"));
        let text = p.stage.to_str().unwrap();
        for same in [
            text.to_uppercase(),
            text.to_lowercase(),
            format!(r"\\?\{text}"),
            format!(r"{text}\"),
            // The long name again where 8.3 names are turned off.
            short(&p.stage).to_str().unwrap().to_owned(),
        ] {
            assert_eq!(
                staged(&p.drops, Path::new(&same)),
                Some(plain.clone()),
                "{same}"
            );
        }
        assert_eq!(staged(&short(&p.drops), &p.stage), Some(plain));
    }

    #[test]
    fn nothing_outside_the_receive_folder_is_delivered() {
        let p = place();
        let drops = p.drops.to_str().unwrap();
        for bad in [
            format!(r"{drops}2\.roamkey-Ab12"),
            format!(r"{drops}\..\outside\.roamkey-Ab12"),
            format!(r"{drops}\..\receive drops\.roamkey-Ab12"),
            format!(r"\\?\{drops}\..\outside\.roamkey-Ab12"),
            format!(r"{drops}\.roamkey-Ab12\a.txt"),
            format!(r"{drops}\.roamkey-Ab12::$INDEX_ALLOCATION"),
            format!(r"{drops}\missing"),
            drops.to_owned(),
            ".roamkey-Ab12".to_owned(),
        ] {
            assert_eq!(staged(&p.drops, Path::new(&bad)), None, "{bad}");
        }
        let elsewhere = short(&p.base.join("receive drops2").join(".roamkey-Ab12"));
        assert_eq!(staged(&p.drops, &elsewhere), None);
    }

    #[test]
    fn only_received_files_and_fresh_entries_are_shown() {
        let p = place();
        let file = p.stage.join("a.txt");
        std::fs::write(p.stage.join("b.txt"), b"b").unwrap();
        let shown = revealable(&[file.clone(), p.stage.join("b.txt")], Some(&p.drops), None);
        let shown = shown.unwrap();
        assert_eq!(shown.len(), 1);
        assert_eq!(shown.values().next().unwrap().len(), 2);

        let target = p.base.join("outside");
        let entry = target.join(".roamkey-Ab12");
        assert!(revealable(std::slice::from_ref(&entry), Some(&p.drops), Some(&target)).is_some());
        assert!(revealable(std::slice::from_ref(&entry), Some(&p.drops), None).is_none());
        // One bad path spoils the request; deeper is not "just moved here".
        assert!(revealable(&[file, entry.clone()], Some(&p.drops), None).is_none());
        assert!(revealable(&[entry.join("a.txt")], None, Some(&target)).is_none());
        assert!(revealable(&[], Some(&p.drops), None).is_none());
    }

    #[test]
    fn desktop_hooks_come_and_go() {
        let watch = InputWatch::start().unwrap();
        assert!(watch.is_alive());
        drop(watch);
    }

    #[test]
    fn desktop_staged_files_are_offered_as_a_file_list() {
        let _ole = super::super::Ole::new().unwrap();
        let p = place();
        data_object(&staged(&p.drops, &p.stage).unwrap()).unwrap();
    }
}
