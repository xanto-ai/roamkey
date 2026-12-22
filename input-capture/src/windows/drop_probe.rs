//! Finds out whether the drag in progress holds files. Windows offers no way
//! to ask, so an almost invisible window is put under the cursor for a moment
//! and the drag source itself hands its data to the window's `IDropTarget`.
//!
//! Everything OLE happens on a thread of its own: reading the data is a
//! cross-process call that dispatches messages while it waits, which must not
//! happen on the thread running the low-level hooks. The hook side only posts
//! messages and reads atomics.
//!
//! A window left behind would block the user's clicks, so it is only shown
//! after its own hide timer is running, and it disappears on whichever comes
//! first: the first `DragEnter`, before anything slow is done; the end of the
//! press; the timer; a mouse message that proves no drag is under way; or the
//! end of its thread, which destroys it.

use std::{
    cell::{Cell, OnceCell},
    ffi::c_void,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicIsize, Ordering},
        mpsc,
    },
    thread,
    time::{Duration, Instant},
};

use windows::{
    Win32::{
        Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINTL, WPARAM},
        System::{
            Com::{DVASPECT_CONTENT, FORMATETC, IDataObject, STGMEDIUM, TYMED_HGLOBAL},
            LibraryLoader::GetModuleHandleW,
            Memory::{GlobalLock, GlobalSize, GlobalUnlock},
            Ole::{
                CF_HDROP, DROPEFFECT, DROPEFFECT_COPY, DROPEFFECT_NONE, IDropTarget,
                IDropTarget_Impl, OleInitialize, OleUninitialize, RegisterDragDrop,
                ReleaseStgMedium, RevokeDragDrop,
            },
            SystemServices::{MK_LBUTTON, MODIFIERKEYS_FLAGS},
        },
        UI::{
            HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetThreadDpiAwarenessContext},
            WindowsAndMessaging::{
                CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetMessageW,
                HWND_TOPMOST, IsWindowVisible, KillTimer, LWA_ALPHA, MA_NOACTIVATE, MSG,
                PostMessageW, PostQuitMessage, RegisterClassW, SWP_HIDEWINDOW, SWP_NOACTIVATE,
                SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, SWP_SHOWWINDOW, SetLayeredWindowAttributes,
                SetTimer, SetWindowPos, UnregisterClassW, WM_APP, WM_MOUSEACTIVATE, WM_MOUSEFIRST,
                WM_MOUSELAST, WM_MOUSEMOVE, WM_TIMER, WNDCLASSW, WS_EX_LAYERED, WS_EX_NOACTIVATE,
                WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
            },
        },
    },
    core::{Ref, implement, w},
};

use crate::{
    drag_logic::{
        PROBE_TIMEOUT, ProbeCell, pack_point, parse_dropfiles, selection_from_paths, unpack_point,
    },
    file_drag::Selection,
};

/// `wParam` = generation, `lParam` = packed physical position.
const MSG_SHOW: u32 = WM_APP + 1;
const MSG_HIDE: u32 = WM_APP + 2;
const MSG_QUIT: u32 = WM_APP + 3;

const HIDE_TIMER: usize = 1;
/// Edge length of the window in physical pixels.
const SIZE: i32 = 8;
/// How long `stop` waits for a thread that may be inside a cross-process call.
const STOP_TIMEOUT: Duration = Duration::from_secs(1);

/// What the hook thread and the probe thread share.
pub(crate) struct ProbeHandle {
    cell: ProbeCell,
    /// The probe window, or 0 while there is none.
    window: AtomicIsize,
    stop: AtomicBool,
}

impl ProbeHandle {
    fn new() -> Self {
        Self {
            cell: ProbeCell::new(),
            window: AtomicIsize::new(0),
            stop: AtomicBool::new(false),
        }
    }

    pub(crate) fn cell(&self) -> &ProbeCell {
        &self.cell
    }

    /// Centre the probe window on a physical screen point. Only posts a
    /// message; `false` when there is no probe window.
    pub(crate) fn request_show(&self, generation: u32, x: i32, y: i32) -> bool {
        self.post(
            MSG_SHOW,
            WPARAM(generation as usize),
            LPARAM(pack_point((x, y))),
        )
    }

    /// Only posts a message. If it is lost, the hide timer does the job.
    pub(crate) fn request_hide(&self) {
        self.post(MSG_HIDE, WPARAM(0), LPARAM(0));
    }

    /// Posted to the window rather than to the thread: the modal loop of a
    /// COM call throws thread messages away but still delivers these.
    fn post(&self, message: u32, wparam: WPARAM, lparam: LPARAM) -> bool {
        let window = self.window.load(Ordering::SeqCst);
        // SAFETY: posting is safe for any handle value; a stale one fails.
        window != 0
            && unsafe {
                PostMessageW(Some(HWND(window as *mut c_void)), message, wparam, lparam).is_ok()
            }
    }
}

/// Owns the probe thread; dropping it ends the thread.
pub(crate) struct DropProbe {
    handle: Arc<ProbeHandle>,
    finished: mpsc::Receiver<()>,
    thread: Option<thread::JoinHandle<()>>,
}

impl DropProbe {
    /// Returns without waiting for the window. Until it exists, or if it
    /// cannot be created, no drag is recognised as a file drag.
    pub(crate) fn start() -> std::io::Result<Self> {
        let handle = Arc::new(ProbeHandle::new());
        let (finished_tx, finished) = mpsc::channel();
        let shared = Arc::clone(&handle);
        let thread = thread::Builder::new()
            .name("drop-probe".into())
            .spawn(move || {
                // Dropped, and thereby reported, when the thread ends.
                let _finished: mpsc::Sender<()> = finished_tx;
                if let Err(e) = run(&shared) {
                    log::error!("cannot inspect drags, files cannot be dragged out: {e}");
                }
            })?;
        Ok(Self {
            handle,
            finished,
            thread: Some(thread),
        })
    }

    pub(crate) fn handle(&self) -> &Arc<ProbeHandle> {
        &self.handle
    }

    /// Hide the window and end the thread. Blocks up to [`STOP_TIMEOUT`], so
    /// the hooks must be gone by now.
    pub(crate) fn stop(self) {}
}

impl Drop for DropProbe {
    fn drop(&mut self) {
        // The thread checks the flag after publishing its window, so one of
        // the two always reaches it.
        self.handle.stop.store(true, Ordering::SeqCst);
        self.handle.post(MSG_QUIT, WPARAM(0), LPARAM(0));
        if self.finished.recv_timeout(STOP_TIMEOUT) == Err(mpsc::RecvTimeoutError::Timeout) {
            // Stuck in the drag source; its window was hidden before that.
            log::warn!("drop probe thread does not end; leaving it behind");
        } else if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

thread_local! {
    /// State of the probe thread. Nothing here is ever borrowed for longer
    /// than one access, because the window procedure and the drop target
    /// re-enter each other during COM calls.
    static PROBE: Probe = const {
        Probe {
            shared: OnceCell::new(),
            generation: Cell::new(0),
            entered: Cell::new(false),
            reading: Cell::new(false),
            accepted: Cell::new(false),
            deadline: Cell::new(None),
        }
    };
}

struct Probe {
    shared: OnceCell<Arc<ProbeHandle>>,
    /// The press the window was last shown for.
    generation: Cell<u32>,
    /// The drag source has reached the window during that press.
    entered: Cell<bool>,
    /// Inside the possibly slow call to the drag source.
    reading: Cell<bool>,
    /// The last drag held files.
    accepted: Cell<bool>,
    /// When the window must be gone; `None` while it is hidden.
    deadline: Cell<Option<Instant>>,
}

struct Ole;

impl Ole {
    fn initialize() -> windows::core::Result<Self> {
        // SAFETY: first COM call of this thread; paired with the drop below.
        unsafe { OleInitialize(None)? };
        Ok(Self)
    }
}

impl Drop for Ole {
    fn drop(&mut self) {
        // SAFETY: only exists after a successful `OleInitialize` on this
        // thread, and every COM object of the thread is gone by now.
        unsafe { OleUninitialize() };
    }
}

/// The probe window. Destroyed on drop, whatever ended the thread.
struct Window<'a> {
    hwnd: HWND,
    shared: &'a ProbeHandle,
}

impl Drop for Window<'_> {
    fn drop(&mut self) {
        self.shared.window.store(0, Ordering::SeqCst);
        // SAFETY: created by this thread. Revoking fails harmlessly when the
        // registration never succeeded.
        unsafe {
            let _ = RevokeDragDrop(self.hwnd);
            if let Err(e) = DestroyWindow(self.hwnd) {
                log::warn!("could not destroy the drop probe window: {e}");
            }
        }
    }
}

/// The window class, so that a restarted backend can register it again.
struct WindowClass(windows::Win32::Foundation::HINSTANCE);

impl WindowClass {
    fn register() -> windows::core::Result<Self> {
        // SAFETY: `None` names this executable, which is never unloaded.
        let instance = unsafe { GetModuleHandleW(None)? }.into();
        let class = WNDCLASSW {
            lpfnWndProc: Some(window_proc),
            hInstance: instance,
            lpszClassName: w!("roamkey-drop-probe"),
            ..Default::default()
        };
        // SAFETY: `class` is complete and its name is static. An existing
        // registration (thread left behind by an earlier backend) has the
        // same procedure, so that failure does not matter; window creation
        // reports a class that really is missing.
        unsafe { RegisterClassW(&class) };
        Ok(Self(instance))
    }
}

impl Drop for WindowClass {
    fn drop(&mut self) {
        // SAFETY: fails harmlessly while another window still uses it.
        let _ = unsafe { UnregisterClassW(w!("roamkey-drop-probe"), Some(self.0)) };
    }
}

fn run(shared: &Arc<ProbeHandle>) -> windows::core::Result<()> {
    // Hook coordinates are physical pixels; so must be those given to
    // `SetWindowPos`, whatever the process declares.
    // SAFETY: affects this thread only, before it creates a window.
    unsafe { SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };

    // Dropped in reverse order.
    let _ole = Ole::initialize()?;
    let class = WindowClass::register()?;
    PROBE.with(|probe| {
        let _ = probe.shared.set(Arc::clone(shared));
    });
    let window = Window {
        // SAFETY: the class is registered. Created hidden, without
        // `WS_VISIBLE`.
        hwnd: unsafe {
            CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                w!("roamkey-drop-probe"),
                None,
                WS_POPUP,
                0,
                0,
                SIZE,
                SIZE,
                None,
                None,
                Some(class.0),
                None,
            )?
        },
        shared,
    };
    // SAFETY: `window` is a live window of this thread; the target it is
    // registered with lives until it is revoked in `Window::drop`.
    unsafe {
        // Alpha 0 would make the window transparent for hit tests as well.
        SetLayeredWindowAttributes(window.hwnd, COLORREF(0), 1, LWA_ALPHA)?;
        RegisterDragDrop(window.hwnd, &IDropTarget::from(ProbeTarget))?;
    }

    shared
        .window
        .store(window.hwnd.0 as isize, Ordering::SeqCst);
    if shared.stop.load(Ordering::SeqCst) {
        return Ok(());
    }

    let mut msg = MSG::default();
    // SAFETY: `msg` is a valid buffer owned by this frame. 0 means quit and
    // -1 an error; both end the thread and thereby destroy the window.
    while unsafe { GetMessageW(&mut msg, None, 0, 0) }.0 > 0 {
        // SAFETY: `msg` was filled in by `GetMessageW`.
        unsafe { DispatchMessageW(&msg) };
        // Timer messages have the lowest priority; do not depend on them.
        if PROBE.with(|probe| overdue(probe.deadline.get())) {
            expire(window.hwnd);
        }
    }
    Ok(())
}

fn overdue(deadline: Option<Instant>) -> bool {
    deadline.is_some_and(|deadline| deadline <= Instant::now())
}

/// Answer the probe of the press the window was last shown for.
fn finish(selection: Option<Selection>) {
    PROBE.with(|probe| {
        if let Some(shared) = probe.shared.get() {
            shared.cell.finish(probe.generation.get(), selection);
        }
    });
}

fn is_pending(generation: u32) -> bool {
    PROBE.with(|probe| {
        probe
            .shared
            .get()
            .is_some_and(|shared| shared.cell.is_pending(generation))
    })
}

/// Show the window, or move it if it is already shown for this press.
fn show(hwnd: HWND, generation: u32, (x, y): (i32, i32)) {
    if !is_pending(generation) {
        // The press ended while the message was on its way.
        return;
    }
    if PROBE.with(|probe| probe.reading.get()) {
        // Still waiting for the source of an earlier drag. This message came
        // through the modal loop of that call, which need not deliver timers.
        PROBE.with(|probe| {
            if let Some(shared) = probe.shared.get() {
                shared.cell.finish(generation, None);
            }
        });
        return;
    }
    PROBE.with(|probe| {
        if probe.generation.replace(generation) != generation {
            probe.entered.set(false);
            probe.deadline.set(None);
        }
    });
    if PROBE.with(|probe| probe.entered.get()) {
        return;
    }
    if PROBE.with(|probe| probe.deadline.get()).is_none() {
        // Moving the window does not extend its time.
        PROBE.with(|probe| probe.deadline.set(Some(Instant::now() + PROBE_TIMEOUT)));
        // SAFETY: `hwnd` is the probe window and this is its thread.
        if unsafe {
            SetTimer(
                Some(hwnd),
                HIDE_TIMER,
                PROBE_TIMEOUT.as_millis() as u32,
                None,
            )
        } == 0
        {
            log::warn!("no timer for the drop probe window; not showing it");
            expire(hwnd);
            return;
        }
    }
    // SAFETY: as above.
    if let Err(e) = unsafe {
        SetWindowPos(
            hwnd,
            Some(HWND_TOPMOST),
            x - SIZE / 2,
            y - SIZE / 2,
            SIZE,
            SIZE,
            SWP_NOACTIVATE | SWP_SHOWWINDOW,
        )
    } {
        log::warn!("could not show the drop probe window: {e}");
        expire(hwnd);
    }
    if !is_pending(generation) {
        hide(hwnd);
    }
}

/// Hide the window and stop its timer.
fn hide(hwnd: HWND) {
    PROBE.with(|probe| probe.deadline.set(None));
    // SAFETY: `hwnd` is the probe window and this is its thread.
    unsafe {
        // Not `ShowWindow`, whose first call in a process may be overridden
        // by the program that started it.
        let _ = SetWindowPos(
            hwnd,
            None,
            0,
            0,
            0,
            0,
            SWP_HIDEWINDOW | SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER,
        );
        let _ = KillTimer(Some(hwnd), HIDE_TIMER);
        if IsWindowVisible(hwnd).as_bool() {
            // Not expected. Rather give up probing than block clicks.
            log::error!("the drop probe window does not hide; destroying it");
            PostQuitMessage(0);
        }
    }
}

/// No drag reached the window in time: this press is not a drag.
fn expire(hwnd: HWND) {
    hide(hwnd);
    if !PROBE.with(|probe| probe.entered.get()) {
        finish(None);
    }
}

unsafe extern "system" fn window_proc(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match message {
        MSG_SHOW => show(hwnd, wparam.0 as u32, unpack_point(lparam.0)),
        MSG_HIDE => hide(hwnd),
        MSG_QUIT => {
            hide(hwnd);
            // SAFETY: no preconditions; ends this thread's message loop.
            unsafe { PostQuitMessage(0) };
        }
        WM_TIMER if wparam.0 == HIDE_TIMER => expire(hwnd),
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
        // During a drag its source has the mouse captured. An ordinary mouse
        // message therefore means that nothing is being dragged and that the
        // window is in the user's way.
        WM_MOUSEFIRST..=WM_MOUSELAST
            if message != WM_MOUSEMOVE || wparam.0 & MK_LBUTTON.0 as usize == 0 =>
        {
            expire(hwnd)
        }
        // SAFETY: forwards the arguments the system passed in.
        _ => return unsafe { DefWindowProcW(hwnd, message, wparam, lparam) },
    }
    LRESULT(0)
}

#[implement(IDropTarget)]
struct ProbeTarget;

impl IDropTarget_Impl for ProbeTarget_Impl {
    fn DragEnter(
        &self,
        data: Ref<'_, IDataObject>,
        _keys: MODIFIERKEYS_FLAGS,
        _point: &POINTL,
        effect: *mut DROPEFFECT,
    ) -> windows::core::Result<()> {
        // Before talking to the drag source, which may take its time.
        PROBE.with(|probe| {
            probe.entered.set(true);
            let window = probe
                .shared
                .get()
                .map_or(0, |shared| shared.window.load(Ordering::SeqCst));
            if window != 0 {
                hide(HWND(window as *mut c_void));
            }
            probe.reading.set(true);
        });
        let selection = data.as_ref().and_then(dragged_files);
        log::debug!(
            "drag at the edge holds {} files",
            selection.as_ref().map_or(0, |s| s.paths.len())
        );
        PROBE.with(|probe| {
            probe.reading.set(false);
            probe.accepted.set(selection.is_some());
        });
        finish(selection);
        set_effect(effect, offered_effect());
        Ok(())
    }

    fn DragOver(
        &self,
        _keys: MODIFIERKEYS_FLAGS,
        _point: &POINTL,
        effect: *mut DROPEFFECT,
    ) -> windows::core::Result<()> {
        set_effect(effect, offered_effect());
        Ok(())
    }

    fn DragLeave(&self) -> windows::core::Result<()> {
        Ok(())
    }

    fn Drop(
        &self,
        _data: Ref<'_, IDataObject>,
        _keys: MODIFIERKEYS_FLAGS,
        _point: &POINTL,
        effect: *mut DROPEFFECT,
    ) -> windows::core::Result<()> {
        // Nothing is ever taken here, so the source must not delete anything.
        set_effect(effect, DROPEFFECT_NONE);
        Ok(())
    }
}

fn offered_effect() -> DROPEFFECT {
    if PROBE.with(|probe| probe.accepted.get()) {
        DROPEFFECT_COPY
    } else {
        DROPEFFECT_NONE
    }
}

/// Narrow the effects the source allows to `wanted`.
fn set_effect(effect: *mut DROPEFFECT, wanted: DROPEFFECT) {
    // SAFETY: OLE passes a pointer valid for the duration of the call; null
    // is ruled out by `as_mut`.
    if let Some(effect) = unsafe { effect.as_mut() } {
        *effect = DROPEFFECT(effect.0 & wanted.0);
    }
}

/// A medium received from the drag source, released on drop.
struct Medium(STGMEDIUM);

impl Drop for Medium {
    fn drop(&mut self) {
        // SAFETY: filled in by a successful `GetData` and released once.
        unsafe { ReleaseStgMedium(&mut self.0) };
    }
}

/// The files on disk that `data` holds, if any.
fn dragged_files(data: &IDataObject) -> Option<Selection> {
    let format = FORMATETC {
        cfFormat: CF_HDROP.0,
        ptd: std::ptr::null_mut(),
        dwAspect: DVASPECT_CONTENT.0,
        lindex: -1,
        tymed: TYMED_HGLOBAL.0 as u32,
    };
    // SAFETY: `format` outlives the call.
    if unsafe { data.QueryGetData(&format) }.0 != 0 {
        return None;
    }
    // SAFETY: as above; ownership of the medium passes to the guard.
    let medium = Medium(
        unsafe { data.GetData(&format) }
            .inspect_err(|e| log::debug!("the drag source keeps its files to itself: {e}"))
            .ok()?,
    );
    if medium.0.tymed != TYMED_HGLOBAL.0 as u32 {
        return None;
    }
    // SAFETY: `tymed` says that the union holds an HGLOBAL, which stays
    // allocated until `medium` is dropped. While it is locked, `GlobalSize`
    // bytes are readable, and they are copied out before the unlock.
    let paths = unsafe {
        let block = medium.0.u.hGlobal;
        let start = GlobalLock(block).cast::<u8>().cast_const();
        if start.is_null() {
            return None;
        }
        let paths = parse_dropfiles(std::slice::from_raw_parts(start, GlobalSize(block)));
        let _ = GlobalUnlock(block);
        paths?
    };
    // Some sources announce files they only create on a drop.
    let first_is_dir = std::fs::symlink_metadata(paths.first()?)
        .inspect_err(|e| log::debug!("the dragged file is not on disk: {}", e.kind()))
        .ok()?
        .is_dir();
    selection_from_paths(paths, first_is_dir)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Shows a real (invisible) window: only for a desktop session.
    #[test]
    #[ignore = "creates a window"]
    fn desktop_probe_window_always_disappears() {
        fn eventually(what: &str, mut done: impl FnMut() -> bool) {
            let start = Instant::now();
            while !done() {
                assert!(start.elapsed() < Duration::from_secs(3), "{what}");
                thread::sleep(Duration::from_millis(5));
            }
        }
        let probe = DropProbe::start().unwrap();
        let handle = Arc::clone(probe.handle());
        eventually("window", || handle.window.load(Ordering::SeqCst) != 0);
        let window = handle.window.load(Ordering::SeqCst);
        // SAFETY: a query that accepts any handle value.
        let visible = || unsafe { IsWindowVisible(HWND(window as *mut c_void)) }.as_bool();
        assert!(!visible());

        // Nobody asks for hiding: the timer does it.
        let generation = handle.cell.begin().unwrap();
        assert!(handle.request_show(generation, 0, 0));
        eventually("timer", || !handle.cell.is_pending(generation));
        eventually("hidden by timer", || !visible());

        for _ in 0..200 {
            handle.cell.reset();
            let generation = handle.cell.begin().unwrap();
            handle.request_show(generation, 0, 0);
            handle.cell.reset();
            handle.request_hide();
        }
        eventually("hidden after bursts", || !visible());

        let generation = handle.cell.reset();
        handle.cell.begin().unwrap();
        handle.request_show(generation, 0, 0);
        probe.stop();
        assert!(!visible());
        assert_eq!(handle.window.load(Ordering::SeqCst), 0);
    }

    /// Starts the thread but shows nothing; also passes where no window can
    /// be created.
    #[test]
    #[ignore = "creates a window"]
    fn desktop_probe_stops_right_after_starting() {
        for _ in 0..20 {
            let started = Instant::now();
            DropProbe::start().unwrap().stop();
            assert!(started.elapsed() < STOP_TIMEOUT);
        }
    }

    #[test]
    fn requests_without_a_window_are_refused() {
        let handle = ProbeHandle::new();
        assert!(!handle.request_show(0, 1, 2));
        handle.request_hide();
    }
}
