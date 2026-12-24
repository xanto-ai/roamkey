use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::ptr::addr_of_mut;

use std::default::Default;
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::{Duration, Instant};
use tokio::sync::mpsc::Sender;
use windows::Win32::Foundation::{FALSE, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    DEVMODEW, DISPLAY_DEVICE_ATTACHED_TO_DESKTOP, DISPLAY_DEVICEW, ENUM_CURRENT_SETTINGS,
    EnumDisplayDevicesW, EnumDisplaySettingsW,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::RemoteDesktop::{
    NOTIFY_FOR_THIS_SESSION, WTSRegisterSessionNotification, WTSUnRegisterSessionNotification,
};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::core::{PCWSTR, w};

use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, CreateWindowExW, DispatchMessageW, EDD_GET_DEVICE_INTERFACE_NAME, GetMessageW,
    GetSystemMetrics, HHOOK, KBDLLHOOKSTRUCT, KillTimer, LLKHF_EXTENDED, MSG, MSLLHOOKSTRUCT,
    PostThreadMessageW, RegisterClassW, SM_SWAPBUTTON, SetTimer, SetWindowsHookExW,
    TranslateMessage, UnhookWindowsHookEx, WH_KEYBOARD_LL, WH_MOUSE_LL, WINDOW_STYLE,
    WM_DISPLAYCHANGE, WM_KEYDOWN, WM_KEYUP, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MBUTTONDOWN,
    WM_MBUTTONUP, WM_MOUSEHWHEEL, WM_MOUSEMOVE, WM_MOUSEWHEEL, WM_RBUTTONDOWN, WM_RBUTTONUP,
    WM_SYSKEYDOWN, WM_SYSKEYUP, WM_TIMER, WM_USER, WM_WTSSESSION_CHANGE, WM_XBUTTONDOWN,
    WM_XBUTTONUP, WNDCLASSW, WNDPROC, WTS_SESSION_LOCK, WTS_SESSION_UNLOCK,
};

use input_event::{
    BTN_BACK, BTN_FORWARD, BTN_LEFT, BTN_MIDDLE, BTN_RIGHT, CrossingModifier, Event, KeyboardEvent,
    PointerEvent,
    scancode::{self, Linux},
};

use super::{
    CaptureEvent, Position, display_util,
    drop_probe::{DropProbe, ProbeHandle},
    file_drag, paste,
};
use crate::drag_logic::{
    CANCEL_GRACE, EdgeAction, LocalPaste, OTHER_MODIFIERS, PROBE_TIMEOUT, PrimaryButton,
    ProbeResult, Settle, Source, VK_CONTROL, classify_local_paste, edge_action, primary_button_key,
    source_of, still_swallowing,
};
use crate::outbox::{LIMIT, Outbox};

pub(crate) struct EventThread {
    request_buffer: Arc<Mutex<Vec<ClientUpdate>>>,
    thread: Option<thread::JoinHandle<()>>,
    thread_id: u32,
}

impl EventThread {
    pub(crate) fn new(event_tx: Sender<(Position, CaptureEvent)>) -> Self {
        let request_buffer = Default::default();
        let (thread, thread_id) = start(event_tx, Arc::clone(&request_buffer));
        Self {
            request_buffer,
            thread: Some(thread),
            thread_id,
        }
    }

    pub(crate) fn release_capture(&self) {
        self.signal(RequestType::Release);
    }

    pub(crate) fn create(&self, pos: Position) {
        self.client_update(ClientUpdate::Create(pos));
    }

    pub(crate) fn destroy(&self, pos: Position) {
        self.client_update(ClientUpdate::Destroy(pos));
    }

    pub(crate) fn set_crossing_modifier(&self, pos: Position, modifier: Option<CrossingModifier>) {
        self.client_update(ClientUpdate::SetCrossingModifier(pos, modifier));
    }

    /// Switch an already created edge between grabbing and report-only.
    pub(crate) fn set_report_only(&self, pos: Position, on: bool) {
        self.client_update(ClientUpdate::SetReportOnly(pos, on));
    }

    fn exit(&self) {
        self.signal(RequestType::Exit);
    }

    fn client_update(&self, request: ClientUpdate) {
        {
            let mut requests = self.request_buffer.lock().unwrap();
            requests.push(request);
        }
        self.signal(RequestType::ClientUpdate);
    }

    fn signal(&self, event_type: RequestType) {
        let id = self.thread_id;
        unsafe { PostThreadMessageW(id, WM_USER, WPARAM(event_type as usize), LPARAM(0)).unwrap() };
    }
}

impl Drop for EventThread {
    fn drop(&mut self) {
        self.exit();
        let _ = self.thread.take().expect("thread").join();
    }
}

enum RequestType {
    ClientUpdate = 0,
    Release = 1,
    Exit = 2,
    /// Withdraw the native drag of this computer. Posted by the mouse hook,
    /// which must not inject input itself.
    CancelDrag = 3,
    /// A release was swallowed while nothing is captured, see `settle_button`.
    SettleButton = 4,
}

enum ClientUpdate {
    Create(Position),
    Destroy(Position),
    SetCrossingModifier(Position, Option<CrossingModifier>),
    SetReportOnly(Position, bool),
}

/// `SetTimer` id for the low-level-hook watchdog.
const HOOK_WATCHDOG_TIMER: usize = 1;
/// How often the watchdog checks that the hooks are still live.
const HOOK_WATCHDOG_INTERVAL_MS: u32 = 3000;
/// `SetTimer` id for a postponed `settle_button`.
const SETTLE_TIMER: usize = 2;
/// `SetTimer` id for sending events held back, and the time between two tries.
const OUTBOX_TIMER: usize = 3;
const OUTBOX_RETRY_MS: u32 = 10;

/// Pass an event on, in order and without blocking: a blocked low-level hook
/// freezes input system-wide and the OS then removes the hook outright.
/// `false` if too many events are held back to go on capturing.
fn send_event(pos: Position, event: CaptureEvent) -> bool {
    let room = EVENT_TX.with_borrow(|tx| {
        let tx = tx.as_ref().expect("event channel");
        OUTBOX.with_borrow_mut(|outbox| outbox.push(tx, pos, event))
    });
    if OUTBOX.with_borrow(Outbox::is_waiting) && !OUTBOX_TIMER_SET.get() {
        log::warn!("the capture task is not keeping up; holding events back");
        // SAFETY: the window belongs to this thread and handles the timer.
        let timer = unsafe { SetTimer(MSG_WINDOW.get(), OUTBOX_TIMER, OUTBOX_RETRY_MS, None) };
        if timer == 0 {
            log::warn!("SetTimer failed, held back events wait for the next one");
        }
        OUTBOX_TIMER_SET.set(timer != 0);
    }
    room
}

/// Timer tick: send what is held back. Returns whether anything is left.
fn flush_outbox() -> bool {
    EVENT_TX.with_borrow(|tx| {
        let tx = tx.as_ref().expect("event channel");
        OUTBOX.with_borrow_mut(|outbox| {
            outbox.flush(tx);
            outbox.is_waiting()
        })
    })
}

/// Pass on input taken by the capture at `pos`. Gives the capture up when the
/// events held back reach their limit; this one is still delivered.
fn forward_input(pos: Position, event: Event) {
    if send_event(pos, CaptureEvent::Input(event)) {
        return;
    }
    log::error!("{LIMIT} events wait for the capture task; ending the capture");
    ACTIVE_CLIENT.set(None);
    file_drag::cancel();
    send_event(pos, CaptureEvent::AutoRelease);
    /* called from a hook procedure, so the button has to wait */
    if !post_to_self(RequestType::SettleButton) {
        log::warn!("could not request the release of the left button");
    }
}

thread_local! {
    /// all configured clients
    static CLIENTS: RefCell<HashSet<Position>> = RefCell::new(HashSet::new());
    /// currently active client
    static ACTIVE_CLIENT: Cell<Option<Position>> = const { Cell::new(None) };
    /// input event channel
    static EVENT_TX: RefCell<Option<Sender<(Position, CaptureEvent)>>> = const { RefCell::new(None) };
    /// Events the channel had no room for. Nothing may be sent past it.
    static OUTBOX: RefCell<Outbox> = const { RefCell::new(Outbox::new()) };
    /// Whether `OUTBOX_TIMER` is running.
    static OUTBOX_TIMER_SET: Cell<bool> = const { Cell::new(false) };
    /// position of barrier entry
    static ENTRY_POINT: Cell<(i32, i32)> = const { Cell::new((0, 0)) };
    /// previous mouse position
    static PREV_POS: Cell<Option<(i32, i32)>> = const { Cell::new(None) };
    /// displays and generation counter
    static DISPLAYS: RefCell<(Vec<RECT>, i32)> = const { RefCell::new((Vec::new(), 0)) };
    /// True while the host's session is locked. Set/cleared from the
    /// `WM_WTSSESSION_CHANGE` window message. While true, barrier
    /// crossings are suppressed and any active capture is released —
    /// matches macOS's lock-screen suppression and what Wayland does
    /// for free on locked Linux. Without this, low-level mouse hooks
    /// would happily forward motion to the peer while the lock screen
    /// consumes keyboard events, leaving a half-broken state.
    static HOST_LOCKED: Cell<bool> = const { Cell::new(false) };
    /// Momentary modifiers observed by the global low-level keyboard hook,
    /// including presses that happened before an edge activated capture.
    static HOST_MODIFIERS: RefCell<HashSet<Linux>> = RefCell::new(HashSet::new());
    /// Optional per-edge preflight. An absent entry preserves immediate edge
    /// capture without adding any modifier check.
    static CROSSING_MODIFIERS: RefCell<HashMap<Position, CrossingModifier>> = RefCell::new(HashMap::new());
    /// Edges that only report being hit (`EdgeReport`) and never grab.
    static REPORT_ONLY: RefCell<HashSet<Position>> = RefCell::new(HashSet::new());
    /// When each report-only edge last reported, for rate limiting.
    static LAST_EDGE_REPORT: RefCell<HashMap<Position, Instant>> = RefCell::new(HashMap::new());
    /// Handles to the installed low-level hooks. Kept so the
    /// watchdog can unhook the stale handle before re-installing.
    static MOUSE_HOOK: Cell<Option<HHOOK>> = const { Cell::new(None) };
    static KBD_HOOK: Cell<Option<HHOOK>> = const { Cell::new(None) };
    /// The hook saw the primary button go down and not up again. Compare with
    /// `edge_action` for why that alone is not trusted.
    static LEFT_DOWN: Cell<bool> = const { Cell::new(false) };
    /// Whether the system still waits for a release that was swallowed.
    static BUTTON: Cell<PrimaryButton> = Cell::new(PrimaryButton::default());
    /// Window of this thread that receives its timers.
    static MSG_WINDOW: Cell<Option<HWND>> = const { Cell::new(None) };
    /// Access to the drop probe; empty while the hooks are not running.
    static PROBE: RefCell<Option<Arc<ProbeHandle>>> = const { RefCell::new(None) };
    /// Where the probe window was last asked for.
    static PROBE_POINT: Cell<(i32, i32)> = const { Cell::new((0, 0)) };
    /// Last press or repeat of a V that was swallowed and not released yet.
    static SWALLOWED_V: Cell<Option<Instant>> = const { Cell::new(None) };
}

/// Set true by either hook procedure whenever it runs; swapped back
/// to false by the watchdog timer. While a capture is active, a
/// full watchdog interval with this still false means the OS has
/// silently removed the hooks (it does this when a hook proc
/// exceeds `LowLevelHooksTimeout`) and they must be re-installed.
static HOOK_FIRED: AtomicBool = AtomicBool::new(false);

fn get_msg() -> Option<MSG> {
    unsafe {
        let mut msg = std::mem::zeroed();
        let ret = GetMessageW(addr_of_mut!(msg), None, 0, 0);
        match ret.0 {
            0 => None,
            x if x > 0 => Some(msg),
            _ => panic!("error in GetMessageW"),
        }
    }
}

fn start(
    event_tx: Sender<(Position, CaptureEvent)>,
    request_buffer: Arc<Mutex<Vec<ClientUpdate>>>,
) -> (thread::JoinHandle<()>, u32) {
    /* condition variable to wait for thead id */
    let thread_id = Arc::new((Condvar::new(), Mutex::new(None)));
    let thread_id_ = Arc::clone(&thread_id);

    let msg_thread = thread::spawn(|| start_routine(thread_id_, event_tx, request_buffer));

    /* wait for thread to set its id */
    let (cond, thread_id) = &*thread_id;
    let mut thread_id = thread_id.lock().unwrap();
    while (*thread_id).is_none() {
        thread_id = cond.wait(thread_id).expect("channel closed");
    }
    (msg_thread, thread_id.expect("thread id"))
}

fn start_routine(
    ready: Arc<(Condvar, Mutex<Option<u32>>)>,
    event_tx: Sender<(Position, CaptureEvent)>,
    request_buffer: Arc<Mutex<Vec<ClientUpdate>>>,
) {
    EVENT_TX.replace(Some(event_tx));
    /* communicate thread id */
    {
        let (cnd, mtx) = &*ready;
        let mut ready = mtx.lock().unwrap();
        *ready = Some(unsafe { GetCurrentThreadId() });
        cnd.notify_one();
    }

    let window_proc: WNDPROC = Some(window_proc);

    /* register the low-level input hooks. The capture thread is
     * useless without them, so a failure here is fatal to capture:
     * log loudly and bail rather than spinning a dead message loop
     * that silently captures nothing. (The previous `.unwrap()`
     * panicked this spawned thread, which the joiner swallowed —
     * same silent outcome, no diagnostic.) */
    if let Err(e) = install_hooks() {
        log::error!("failed to install low-level input hooks: {e:?} — capture disabled");
        return;
    }

    /* does not wait for the probe thread, see `DropProbe::start` */
    let drop_probe = DropProbe::start()
        .inspect_err(|e| log::error!("no drop probe, files cannot be dragged out: {e}"))
        .ok();
    PROBE.set(drop_probe.as_ref().map(|probe| Arc::clone(probe.handle())));

    let instance = unsafe { GetModuleHandleW(None).unwrap() };
    let instance = instance.into();
    let window_class: WNDCLASSW = WNDCLASSW {
        lpfnWndProc: window_proc,
        hInstance: instance,
        lpszClassName: w!("roamkey-message-window-class"),
        ..Default::default()
    };

    static WINDOW_CLASS_REGISTERED: AtomicBool = AtomicBool::new(false);
    if WINDOW_CLASS_REGISTERED
        .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
        .is_ok()
    {
        /* register window class if not yet done so */
        unsafe {
            let ret = RegisterClassW(&window_class);
            if ret == 0 {
                panic!("RegisterClassW");
            }
        }
    }

    /* window is used to receive WM_DISPLAYCHANGE and
     * WM_WTSSESSION_CHANGE messages. Keep the HWND so we can register
     * for session notifications and unregister on exit. */
    let msg_window = unsafe {
        CreateWindowExW(
            Default::default(),
            w!("roamkey-message-window-class"),
            w!("roamkey-msg-window"),
            WINDOW_STYLE::default(),
            0,
            0,
            0,
            0,
            None,
            None,
            Some(instance),
            None,
        )
        .expect("CreateWindowExW")
    };
    MSG_WINDOW.set(Some(msg_window));

    /* register for WM_WTSSESSION_CHANGE notifications so we can
     * detect lock/unlock and suppress crossings while locked. Failure
     * is logged but non-fatal — the rest of the capture still works,
     * we just lose the lock-screen suppression. */
    unsafe {
        if let Err(e) = WTSRegisterSessionNotification(msg_window, NOTIFY_FOR_THIS_SESSION) {
            log::warn!(
                "WTSRegisterSessionNotification failed: {e:?} — host-lock suppression disabled"
            );
        }
    }

    /* arm the hook watchdog. Windows silently removes a low-level
     * hook whose proc exceeds LowLevelHooksTimeout; the try_send
     * hot path makes that unlikely but not impossible, and a
     * removed hook would leave this thread alive but capturing
     * nothing. The WM_TIMER tick detects that and re-installs. */
    unsafe {
        if SetTimer(
            Some(msg_window),
            HOOK_WATCHDOG_TIMER,
            HOOK_WATCHDOG_INTERVAL_MS,
            None,
        ) == 0
        {
            log::warn!("SetTimer for hook watchdog failed — hook auto-recovery disabled");
        }
    }

    /* run message loop. mouse / keybrd procs don't actually return
     * a message, so `get_msg() == None` ends the loop; an Exit-typed
     * thread message breaks out from inside the body. */
    while let Some(msg) = get_msg() {
        if msg.hwnd.0.is_null() {
            /* messages sent via PostThreadMessage */
            match msg.wParam.0 {
                x if x == RequestType::Exit as usize => break,
                x if x == RequestType::Release as usize => {
                    /* Answer every release, also when the capture had already
                     * ended by itself. The edge does not matter then: the
                     * wrapper knows which capture it released. The hook
                     * procedures run on this thread as well, so all input the
                     * capture took is already queued. */
                    let released = ACTIVE_CLIENT.take().unwrap_or(Position::Left);
                    send_event(released, CaptureEvent::Stopped);
                    settle_button();
                }
                x if x == RequestType::ClientUpdate as usize => {
                    let requests = {
                        let mut res = vec![];
                        let mut requests = request_buffer.lock().unwrap();
                        for request in requests.drain(..) {
                            res.push(request);
                        }
                        res
                    };

                    for request in requests {
                        update_clients(request)
                    }
                    /* destroying the active client ends the capture */
                    settle_button();
                }
                x if x == RequestType::CancelDrag as usize => {
                    let sent = paste::inject_cancel_escape().then(Instant::now);
                    update_button(|button| button.cancel_done(sent));
                    settle_button();
                }
                x if x == RequestType::SettleButton as usize => settle_button(),
                _ => {}
            }
        } else {
            /* other messages for window_procs */
            unsafe {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
    }

    /* tear down the watchdog timer, session-notification and hooks
     * before the window/thread goes away. */
    unsafe {
        let _ = KillTimer(Some(msg_window), HOOK_WATCHDOG_TIMER);
        let _ = KillTimer(Some(msg_window), SETTLE_TIMER);
        let _ = KillTimer(Some(msg_window), OUTBOX_TIMER);
        let _ = WTSUnRegisterSessionNotification(msg_window);
    }
    uninstall_hooks();
    settle_button_on_exit();
    abandon_press();
    PROBE.take();
    /* may wait a moment, so only now that no hook is left to stall */
    if let Some(probe) = drop_probe {
        probe.stop();
    }
}

/// Install the `WH_MOUSE_LL` / `WH_KEYBOARD_LL` hooks and stash
/// their handles. Must run on the message-loop thread — low-level
/// hooks deliver callbacks to the thread that installed them.
fn install_hooks() -> windows::core::Result<()> {
    let mouse = unsafe { SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_proc), None, 0)? };
    let kbd = unsafe { SetWindowsHookExW(WH_KEYBOARD_LL, Some(kybrd_proc), None, 0)? };
    MOUSE_HOOK.set(Some(mouse));
    KBD_HOOK.set(Some(kbd));
    Ok(())
}

/// Remove the installed hooks, if any. Unhooking a handle the OS
/// has already removed is a harmless no-op; it is reported as `false`.
fn uninstall_hooks() -> bool {
    let mut intact = true;
    for hook in [MOUSE_HOOK.take(), KBD_HOOK.take()].into_iter().flatten() {
        // SAFETY: a handle returned by `SetWindowsHookExW`; a stale one fails.
        intact &= unsafe { UnhookWindowsHookEx(hook) }.is_ok();
    }
    intact
}

/// Input went unobserved (lock screen, lost hooks, end of the thread): the
/// button and the keys may have been released meanwhile. Drops files being
/// carried and everything remembered about the current press.
fn abandon_press() {
    file_drag::cancel();
    LEFT_DOWN.set(false);
    SWALLOWED_V.set(None);
    end_probe();
}

/// Forget the probe result of the finished press and hide the probe window.
/// Costs one atomic read for a press that never reached an edge.
fn end_probe() {
    PROBE.with_borrow(|probe| {
        if let Some(probe) = probe.as_ref().filter(|probe| probe.cell().started()) {
            probe.cell().reset();
            probe.request_hide();
        }
    });
}

/// Files of the native drag under the current press, if the probe found any.
/// `None` on every thread but the capture thread.
pub(super) fn probed_files() -> Option<file_drag::Selection> {
    PROBE.with_borrow(|probe| match probe.as_ref()?.cell().snapshot() {
        ProbeResult::Files(selection) => Some(selection),
        _ => None,
    })
}

/// Have the message loop withdraw the native drag. `false`, and nothing is
/// sent, on any thread but the capture thread.
pub(super) fn post_cancel_drag() -> bool {
    let posted = PROBE.with_borrow(Option::is_some) && post_to_self(RequestType::CancelDrag);
    if posted {
        update_button(PrimaryButton::cancel_posted);
    }
    posted
}

/// Defer work out of a hook procedure to the message loop of this thread.
fn post_to_self(request: RequestType) -> bool {
    // SAFETY: only posts a message without pointers to the calling thread.
    unsafe {
        PostThreadMessageW(
            GetCurrentThreadId(),
            WM_USER,
            WPARAM(request as usize),
            LPARAM(0),
        )
    }
    .is_ok()
}

fn update_button<T>(update: impl FnOnce(&mut PrimaryButton) -> T) -> T {
    let mut button = BUTTON.get();
    let result = update(&mut button);
    BUTTON.set(button);
    result
}

/// Release the primary button for the system if it saw the press but not the
/// release, and nothing is captured. Injects input, so it must not be called
/// from a hook procedure.
fn settle_button() {
    if ACTIVE_CLIENT.get().is_some() || HOST_LOCKED.get() {
        return;
    }
    match BUTTON.get().settle(Instant::now()) {
        Settle::Nothing => {}
        Settle::Wait(left) => settle_button_in(left),
        Settle::Release => release_button(),
    }
}

fn settle_button_in(delay: Duration) {
    /* rounded up, or the timer could come too early */
    let millis = delay.as_millis() as u32 + 1;
    // SAFETY: the window belongs to this thread and handles the timer.
    if unsafe { SetTimer(MSG_WINDOW.get(), SETTLE_TIMER, millis, None) } == 0 {
        log::warn!("SetTimer failed, the left button may appear held until the next click");
    }
}

/// Last chance to settle: the hooks are gone, so waiting stalls nobody.
fn settle_button_on_exit() {
    if HOST_LOCKED.get() {
        return;
    }
    if let Settle::Wait(left) = BUTTON.get().settle(Instant::now()) {
        thread::sleep(left);
    }
    if BUTTON.get().settle(Instant::now()) == Settle::Release {
        release_button();
    }
}

fn release_button() {
    let button = physical_primary_button();
    /* the system has the last word: never release what is not down */
    if paste::key_down(button) {
        if let Err(e) = paste::inject_button_up(button) {
            log::warn!("could not release the left button: {e}");
            return;
        }
        log::debug!("released the left button for the system");
    }
    update_button(PrimaryButton::settled);
}

/// Ask what is being dragged, or keep the probe window under the cursor while
/// waiting for the answer. Only posts messages.
fn probe_at(point: (i32, i32)) {
    /* after Esc the press is no longer tracked and holds nothing */
    if !file_drag::held() {
        return;
    }
    PROBE.with_borrow(|probe| {
        let Some(probe) = probe else { return };
        let generation = match probe.cell().snapshot() {
            ProbeResult::NotStarted => probe.cell().begin(),
            ProbeResult::Pending { since }
                if since.elapsed() < PROBE_TIMEOUT && PROBE_POINT.get() != point =>
            {
                Some(probe.cell().generation())
            }
            _ => None,
        };
        let Some(generation) = generation else { return };
        PROBE_POINT.set(point);
        if !probe.request_show(generation, point.0, point.1) {
            probe.cell().finish(generation, None);
        }
    });
}

/// Rule out files for the rest of the press.
fn reject_press() {
    PROBE.with_borrow(|probe| {
        if let Some(probe) = probe {
            probe.cell().reject();
            probe.request_hide();
        }
    });
}

fn physical_primary_button() -> u16 {
    // SAFETY: a query without preconditions.
    let swapped = unsafe { GetSystemMetrics(SM_SWAPBUTTON) } != 0;
    primary_button_key(swapped)
}

fn primary_button_down() -> bool {
    paste::key_down(physical_primary_button())
}

/// Watchdog tick (`WM_TIMER`). When a capture is active but no hook
/// callback has fired for a whole interval, the hooks have almost
/// certainly been removed by the OS — re-install them. When no
/// capture is active, silence is expected, so this only resets the
/// flag and waits.
fn hook_watchdog_tick() {
    if ACTIVE_CLIENT.get().is_none() {
        HOOK_FIRED.store(false, Ordering::Relaxed);
        return;
    }
    if !HOOK_FIRED.swap(false, Ordering::Relaxed) {
        log::warn!(
            "no input-hook callbacks during active capture — hooks presumed removed by the OS; re-installing"
        );
        /* a carried file held still for a while also looks like this; only
         * drop it if the hooks really were gone */
        if !uninstall_hooks() {
            abandon_press();
            /* nobody knows whether the button is held now */
            BUTTON.take();
        }
        match install_hooks() {
            Ok(()) => log::warn!("re-installed low-level input hooks"),
            Err(e) => log::error!("failed to re-install low-level input hooks: {e:?}"),
        }
    }
}

fn check_client_activation(wparam: WPARAM, lparam: LPARAM) -> bool {
    if wparam.0 != WM_MOUSEMOVE as usize {
        return ACTIVE_CLIENT.get().is_some();
    }
    let mouse_low_level: MSLLHOOKSTRUCT = unsafe { *(lparam.0 as *const MSLLHOOKSTRUCT) };
    let curr_pos = (mouse_low_level.pt.x, mouse_low_level.pt.y);
    let prev_pos = PREV_POS.get().unwrap_or(curr_pos);
    PREV_POS.replace(Some(curr_pos));

    /* next event is the first actual event */
    let ret = ACTIVE_CLIENT.get().is_some();

    /* client already active, no need to check */
    if ACTIVE_CLIENT.get().is_some() {
        return ret;
    }

    /* host session locked — don't let the cursor leave the lock
     * screen. The lock screen consumes keyboard before our hook sees
     * it; allowing a cross would put the mouse on the peer with no
     * keyboard, a confusing half-broken state. */
    if HOST_LOCKED.get() {
        return ret;
    }

    /* check if a client was activated */
    let entered = DISPLAYS.with_borrow_mut(|(displays, generation)| {
        update_display_regions(displays, generation);
        display_util::entered_barrier(prev_pos, curr_pos, displays)
    });

    let Some(pos) = entered else {
        return ret;
    };

    /* check if a client is registered for the barrier */
    if !CLIENTS.with_borrow(|clients| clients.contains(&pos)) {
        return ret;
    }

    /* report-only edge: never take ownership (no active client, input keeps
     * flowing to local applications), just report the hit, rate limited.
     * The host decides whether a crossing modifier is required, so the
     * modifier preflight below is skipped. */
    if REPORT_ONLY.with_borrow(|edges| edges.contains(&pos)) {
        let clamped = DISPLAYS.with_borrow(|(displays, _)| {
            display_util::clamp_to_display_bounds(displays, prev_pos, curr_pos)
        });
        /* Remember an in-bounds point so that continued pushing against the
         * edge is detected as a fresh crossing (rate limited below). */
        PREV_POS.replace(Some(clamped));
        let now = Instant::now();
        let due = LAST_EDGE_REPORT.with_borrow_mut(|last| {
            let due = display_util::edge_report_due(last.get(&pos).copied(), now);
            if due {
                last.insert(pos, now);
            }
            due
        });
        if due {
            let normalized_cursor = DISPLAYS
                .with_borrow(|(displays, _)| display_util::normalized_cursor(displays, clamped));
            log::debug!("report-only edge {pos:?} hit @ {clamped:?}");
            send_event(pos, CaptureEvent::EdgeReport { normalized_cursor });
        }
        return ret;
    }

    if CROSSING_MODIFIERS.with_borrow(|modifiers| {
        modifiers
            .get(&pos)
            .is_some_and(|modifier| !host_modifier_held(*modifier))
    }) {
        return ret;
    }

    let entry_point = DISPLAYS.with_borrow(|(displays, _)| {
        display_util::clamp_to_display_bounds(displays, prev_pos, curr_pos)
    });

    /* Nobody is ready to take over input while earlier events still wait. Stay
     * inside, so that the next push is recognised as a crossing again. */
    if OUTBOX.with_borrow(Outbox::is_waiting) {
        PREV_POS.replace(Some(entry_point));
        return ret;
    }

    /* with the primary button held, only files may leave */
    let mut returning_files = None;
    if LEFT_DOWN.get() {
        let crossing = file_drag::crossing();
        let stay = match edge_action(true, primary_button_down(), crossing.as_ref()) {
            EdgeAction::Cross => false,
            EdgeAction::Stay => {
                probe_at(entry_point);
                true
            }
            EdgeAction::CrossWithFiles => {
                let continued = crossing == Some(file_drag::Crossing::Continue);
                returning_files = crossing.and_then(|crossing| file_drag::crossed(pos, crossing));
                /* the native drag could not be withdrawn: leave it alone */
                let refused = !continued && returning_files.is_none() && !file_drag::carrying();
                if refused {
                    log::warn!("cannot withdraw the local drag; not crossing");
                    reject_press();
                }
                refused
            }
        };
        if stay {
            /* Remember an in-bounds point, or the next push against the edge
             * would not be recognised as a crossing. */
            PREV_POS.replace(Some(entry_point));
            return ret;
        }
        end_probe();
    }

    /* update active client and entry point */
    ACTIVE_CLIENT.replace(Some(pos));
    ENTRY_POINT.replace(entry_point);
    let normalized_cursor = DISPLAYS
        .with_borrow(|(displays, _)| display_util::normalized_cursor(displays, entry_point));

    /* notify main thread */
    log::debug!("ENTERED @ {prev_pos:?} -> {curr_pos:?}");
    let active = ACTIVE_CLIENT.get().expect("active client");
    let returning = returning_files.is_some();
    send_event(
        active,
        CaptureEvent::Begin {
            cursor: None,
            normalized_cursor,
            returning_files,
        },
    );
    /* returned files end the visit, there is nobody to send modifiers to */
    if !returning {
        for event in host_modifier_snapshot() {
            send_event(active, event);
        }
    }

    ret
}

/// What becomes of a release of the primary button.
struct ButtonUp {
    /// It ended a press with files; the peer must not see it.
    consumed: bool,
    /// The local system gets to see it.
    pass: bool,
}

/// Follow a press of the primary button. `None` unless it was released.
fn track_primary_button(wparam: WPARAM, event: &MSLLHOOKSTRUCT) -> Option<ButtonUp> {
    let active = ACTIVE_CLIENT.get();
    let replay = source_of(event.dwExtraInfo) == Source::Replay;
    if wparam.0 == WM_LBUTTONDOWN as usize {
        end_probe();
        LEFT_DOWN.set(true);
        update_button(|button| button.down(replay, active.is_some()));
        file_drag::down(active, replay);
        return None;
    }
    if wparam.0 != WM_LBUTTONUP as usize {
        return None;
    }
    let consumed = BUTTON.get().owns_release(replay) && finish_press(active, event);
    let pass =
        update_button(|button| button.up(replay, active.is_some(), consumed, Instant::now()));
    /* during a capture this happens when it ends */
    if !pass && active.is_none() && !post_to_self(RequestType::SettleButton) {
        log::warn!("could not request the release of the left button");
    }
    Some(ButtonUp { consumed, pass })
}

/// The tracked press ended. Returns `true` when it carried files, which are
/// dropped now unless they were given up before.
fn finish_press(active: Option<Position>, event: &MSLLHOOKSTRUCT) -> bool {
    end_probe();
    LEFT_DOWN.set(false);
    match file_drag::up() {
        file_drag::Release::Pass => false,
        file_drag::Release::Swallow => true,
        file_drag::Release::Drop(edge, files) => {
            /* Back on this computer nothing is captured any more, and the
             * drop belongs where the button was released. */
            let local_point = active
                .is_none()
                .then(|| (f64::from(event.pt.x), f64::from(event.pt.y)));
            send_event(
                active.unwrap_or(edge),
                CaptureEvent::FileDrop { files, local_point },
            );
            true
        }
    }
}

unsafe extern "system" fn mouse_proc(ncode: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    HOOK_FIRED.store(true, Ordering::Relaxed);
    // SAFETY: the system passes a valid MSLLHOOKSTRUCT with every event.
    let event = unsafe { &*(lparam.0 as *const MSLLHOOKSTRUCT) };
    let source = source_of(event.dwExtraInfo);
    /* the release injected by `release_button` is for the system only */
    if source == Source::Own {
        return CallNextHookEx(None, ncode, wparam, lparam);
    }
    /* before the capture check: files that came back are dropped on this
     * computer, when nothing is captured */
    let button_up = track_primary_button(wparam, event);
    let consumed = button_up.as_ref().is_some_and(|up| up.consumed);
    let captured = !consumed && check_client_activation(wparam, lparam);
    let pass = match button_up {
        Some(up) => up.pass,
        /* the press was replayed to the local system before the capture began,
         * so its release must get there as well */
        None => !captured || (source == Source::Replay && is_button_up(wparam)),
    };

    if captured {
        /* notify mainthread */
        if let Some((pos, event)) = ACTIVE_CLIENT.get().zip(to_mouse_event(wparam, lparam)) {
            forward_input(pos, Event::Pointer(event));
        }
    }

    if pass {
        CallNextHookEx(None, ncode, wparam, lparam)
    } else {
        /* don't pass event to applications */
        LRESULT(1)
    }
}

fn is_button_up(wparam: WPARAM) -> bool {
    matches!(
        wparam.0 as u32,
        WM_LBUTTONUP | WM_RBUTTONUP | WM_MBUTTONUP | WM_XBUTTONUP
    )
}

unsafe extern "system" fn kybrd_proc(ncode: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    HOOK_FIRED.store(true, Ordering::Relaxed);
    /* Our own injected keys are for the local programs only. This comes first
     * so that they do not disturb the modifier state either. */
    // SAFETY: the system passes a valid KBDLLHOOKSTRUCT with every event.
    let source = source_of(unsafe { (*(lparam.0 as *const KBDLLHOOKSTRUCT)).dwExtraInfo });
    if source == Source::Own {
        return CallNextHookEx(None, ncode, wparam, lparam);
    }
    /* convert to key event */
    let Some(key_event) = to_key_event(wparam, lparam) else {
        return CallNextHookEx(None, ncode, wparam, lparam);
    };
    update_host_modifier_state(&key_event);
    if let KeyboardEvent::Key { key, state, .. } = &key_event {
        let (key, down) = (*key, *state != 0);
        if key == Linux::KeyEsc as u32 && down {
            /* carried files are dropped; a native drag ends by itself */
            file_drag::cancel();
            if LEFT_DOWN.get() {
                reject_press();
            }
        } else if key == Linux::KeyV as u32 && source != Source::Replay && swallow_local_paste(down)
        {
            return LRESULT(1);
        }
    }

    /* get active client if any */
    let Some(client) = ACTIVE_CLIENT.get() else {
        return CallNextHookEx(None, ncode, wparam, lparam);
    };

    forward_input(client, Event::Keyboard(key_event));

    /* don't pass event to applications */
    LRESULT(1)
}

/// Whether this V belongs to a paste that has to wait for a peer's files.
/// Lets the key through whenever in doubt. V typed by the controlling
/// computer is judged by the emulation side and never gets here.
fn swallow_local_paste(down: bool) -> bool {
    let now = Instant::now();
    let swallowing = still_swallowing(SWALLOWED_V.get(), now, down);
    let armed = down && ACTIVE_CLIENT.get().is_none() && crate::paste_hook::is_armed();
    let action = HOST_MODIFIERS
        .with_borrow(|held| classify_local_paste(held, Linux::KeyV, down, armed, swallowing));
    let swallow = match action {
        LocalPaste::Pass => false,
        LocalPaste::Swallow => true,
        LocalPaste::Trigger => {
            /* the tracked modifiers can be stale; a wrong guess here would eat
             * a typed letter */
            let ctrl_only =
                paste::key_down(VK_CONTROL) && !OTHER_MODIFIERS.into_iter().any(paste::key_down);
            ctrl_only && crate::paste_hook::trigger()
        }
    };
    if swallow && action == LocalPaste::Trigger {
        log::info!("intercepted a paste for a pending clipboard file offer");
    }
    SWALLOWED_V.set((swallow && down).then_some(now));
    swallow
}

unsafe extern "system" fn window_proc(
    hwnd: HWND,
    uint: u32,
    wparam: WPARAM,
    _lparam: LPARAM,
) -> LRESULT {
    if uint == WM_DISPLAYCHANGE {
        log::debug!("display resolution changed");
        DISPLAY_RESOLUTION_GENERATION.fetch_add(1, Ordering::Release);
    } else if uint == WM_TIMER {
        if wparam.0 == HOOK_WATCHDOG_TIMER {
            hook_watchdog_tick();
        } else if wparam.0 == SETTLE_TIMER {
            // SAFETY: a timer of this very window.
            let _ = unsafe { KillTimer(Some(hwnd), SETTLE_TIMER) };
            settle_button();
        } else if wparam.0 == OUTBOX_TIMER && !flush_outbox() {
            // SAFETY: a timer of this very window.
            let _ = unsafe { KillTimer(Some(hwnd), OUTBOX_TIMER) };
            OUTBOX_TIMER_SET.set(false);
            log::info!("all events held back were passed on");
        }
    } else if uint == WM_WTSSESSION_CHANGE {
        match wparam.0 as u32 {
            WTS_SESSION_LOCK => {
                HOST_LOCKED.set(true);
                HOST_MODIFIERS.with_borrow_mut(HashSet::clear);
                abandon_press();
                update_button(PrimaryButton::locked);
                if let Some(pos) = ACTIVE_CLIENT.take() {
                    log::info!("host session locked mid-capture; releasing");
                    send_event(pos, CaptureEvent::AutoRelease);
                } else {
                    log::info!("host session locked");
                }
            }
            WTS_SESSION_UNLOCK => {
                HOST_LOCKED.set(false);
                /* the desktop may not be back yet */
                settle_button_in(CANCEL_GRACE);
                log::info!("host session unlocked");
            }
            _ => {}
        }
    }
    LRESULT(1)
}

fn update_host_modifier_state(event: &KeyboardEvent) {
    let KeyboardEvent::Key { key, state, .. } = event else {
        return;
    };
    let Ok(key) = Linux::try_from(*key) else {
        return;
    };
    if !matches!(
        key,
        Linux::KeyLeftShift
            | Linux::KeyRightShift
            | Linux::KeyLeftCtrl
            | Linux::KeyRightCtrl
            | Linux::KeyLeftAlt
            | Linux::KeyRightalt
            | Linux::KeyLeftMeta
            | Linux::KeyRightmeta
    ) {
        return;
    }
    HOST_MODIFIERS.with_borrow_mut(|pressed| {
        if *state == 0 {
            pressed.remove(&key);
        } else {
            pressed.insert(key);
        }
    });
}

fn host_modifier_snapshot() -> Vec<CaptureEvent> {
    const SHIFT_MASK: u32 = 1 << 0;
    const CONTROL_MASK: u32 = 1 << 2;
    const ALT_MASK: u32 = 1 << 3;
    const SUPER_MASK: u32 = 1 << 6;
    const ORDERED_MODIFIERS: [Linux; 8] = [
        Linux::KeyLeftShift,
        Linux::KeyRightShift,
        Linux::KeyLeftCtrl,
        Linux::KeyRightCtrl,
        Linux::KeyLeftAlt,
        Linux::KeyRightalt,
        Linux::KeyLeftMeta,
        Linux::KeyRightmeta,
    ];

    HOST_MODIFIERS.with_borrow(|pressed| {
        let mut events = ORDERED_MODIFIERS
            .into_iter()
            .filter(|key| pressed.contains(key))
            .map(|key| {
                CaptureEvent::Input(Event::Keyboard(KeyboardEvent::Key {
                    time: 0,
                    key: key as u32,
                    state: 1,
                }))
            })
            .collect::<Vec<_>>();
        let mut depressed = 0;
        for key in pressed {
            depressed |= match key {
                Linux::KeyLeftShift | Linux::KeyRightShift => SHIFT_MASK,
                Linux::KeyLeftCtrl | Linux::KeyRightCtrl => CONTROL_MASK,
                Linux::KeyLeftAlt | Linux::KeyRightalt => ALT_MASK,
                Linux::KeyLeftMeta | Linux::KeyRightmeta => SUPER_MASK,
                _ => 0,
            };
        }
        events.push(CaptureEvent::Input(Event::Keyboard(
            KeyboardEvent::Modifiers {
                depressed,
                latched: 0,
                locked: 0,
                group: 0,
            },
        )));
        events
    })
}

fn host_modifier_held(modifier: CrossingModifier) -> bool {
    HOST_MODIFIERS.with_borrow(|pressed| match modifier {
        CrossingModifier::Control => {
            pressed.contains(&Linux::KeyLeftCtrl) || pressed.contains(&Linux::KeyRightCtrl)
        }
        CrossingModifier::Alt => {
            pressed.contains(&Linux::KeyLeftAlt) || pressed.contains(&Linux::KeyRightalt)
        }
        CrossingModifier::Shift => {
            pressed.contains(&Linux::KeyLeftShift) || pressed.contains(&Linux::KeyRightShift)
        }
        CrossingModifier::Super => {
            pressed.contains(&Linux::KeyLeftMeta) || pressed.contains(&Linux::KeyRightmeta)
        }
    })
}

static DISPLAY_RESOLUTION_GENERATION: AtomicI32 = AtomicI32::new(1);

fn update_display_regions(displays: &mut Vec<RECT>, generation: &mut i32) {
    let global_generation = DISPLAY_RESOLUTION_GENERATION.load(Ordering::Acquire);
    if *generation != global_generation {
        enumerate_displays(displays);
        log::debug!("displays: {displays:?}");
        *generation = global_generation;
    }
}

fn enumerate_displays(display_rects: &mut Vec<RECT>) {
    display_rects.clear();
    unsafe {
        let mut devices = vec![];
        for i in 0.. {
            let mut device: DISPLAY_DEVICEW = std::mem::zeroed();
            device.cb = std::mem::size_of::<DISPLAY_DEVICEW>() as u32;
            let ret = EnumDisplayDevicesW(None, i, &mut device, EDD_GET_DEVICE_INTERFACE_NAME);
            if ret == FALSE {
                break;
            }
            if device
                .StateFlags
                .contains(DISPLAY_DEVICE_ATTACHED_TO_DESKTOP)
            {
                devices.push(device.DeviceName);
            }
        }
        for device in devices {
            let mut dev_mode: DEVMODEW = std::mem::zeroed();
            dev_mode.dmSize = std::mem::size_of::<DEVMODEW>() as u16;
            let ret = EnumDisplaySettingsW(
                PCWSTR::from_raw(&device as *const _),
                ENUM_CURRENT_SETTINGS,
                &mut dev_mode,
            );
            if ret == FALSE {
                log::warn!("no display mode");
            }

            let pos = dev_mode.Anonymous1.Anonymous2.dmPosition;
            let (x, y) = (pos.x, pos.y);
            let (width, height) = (dev_mode.dmPelsWidth, dev_mode.dmPelsHeight);

            display_rects.push(RECT {
                left: x,
                right: x + width as i32,
                top: y,
                bottom: y + height as i32,
            });
        }
    }
}

fn update_clients(request: ClientUpdate) {
    match request {
        ClientUpdate::Create(pos) => {
            CLIENTS.with_borrow_mut(|clients| clients.insert(pos));
        }
        ClientUpdate::Destroy(pos) => {
            if let Some(active_pos) = ACTIVE_CLIENT.get() {
                if pos == active_pos {
                    file_drag::cancel();
                    let _ = ACTIVE_CLIENT.take();
                }
            }
            CLIENTS.with_borrow_mut(|clients| clients.remove(&pos));
            CROSSING_MODIFIERS.with_borrow_mut(|modifiers| modifiers.remove(&pos));
            /* a destroyed edge loses its report-only mode */
            REPORT_ONLY.with_borrow_mut(|edges| edges.remove(&pos));
            LAST_EDGE_REPORT.with_borrow_mut(|last| last.remove(&pos));
        }
        ClientUpdate::SetReportOnly(pos, on) => {
            if !CLIENTS.with_borrow(|clients| clients.contains(&pos)) {
                log::warn!("set_report_only({pos}, {on}) ignored: no capture created at {pos}");
                return;
            }
            REPORT_ONLY.with_borrow_mut(|edges| {
                if on {
                    edges.insert(pos);
                } else {
                    edges.remove(&pos);
                }
            });
            /* a mode switch starts a fresh rate-limit window */
            LAST_EDGE_REPORT.with_borrow_mut(|last| last.remove(&pos));
        }
        ClientUpdate::SetCrossingModifier(pos, modifier) => {
            CROSSING_MODIFIERS.with_borrow_mut(|modifiers| {
                if let Some(modifier) = modifier {
                    modifiers.insert(pos, modifier);
                } else {
                    modifiers.remove(&pos);
                }
            });
        }
    }
}

fn to_key_event(wparam: WPARAM, lparam: LPARAM) -> Option<KeyboardEvent> {
    let kybrdllhookstruct: KBDLLHOOKSTRUCT = unsafe { *(lparam.0 as *const KBDLLHOOKSTRUCT) };
    let mut scan_code = kybrdllhookstruct.scanCode;
    /* never log which key: this would record everything typed */
    if kybrdllhookstruct.flags.contains(LLKHF_EXTENDED) {
        scan_code |= 0xE000;
    }
    let Ok(win_scan_code) = scancode::Windows::try_from(scan_code) else {
        log::warn!("ignoring a key with an unknown scan code");
        return None;
    };
    let Ok(linux_scan_code): Result<Linux, ()> = win_scan_code.try_into() else {
        log::warn!("ignoring a key without a Linux scan code");
        return None;
    };
    let scan_code = linux_scan_code as u32;
    match wparam {
        WPARAM(p) if p == WM_KEYDOWN as usize => Some(KeyboardEvent::Key {
            time: 0,
            key: scan_code,
            state: 1,
        }),
        WPARAM(p) if p == WM_KEYUP as usize => Some(KeyboardEvent::Key {
            time: 0,
            key: scan_code,
            state: 0,
        }),
        WPARAM(p) if p == WM_SYSKEYDOWN as usize => Some(KeyboardEvent::Key {
            time: 0,
            key: scan_code,
            state: 1,
        }),
        WPARAM(p) if p == WM_SYSKEYUP as usize => Some(KeyboardEvent::Key {
            time: 0,
            key: scan_code,
            state: 0,
        }),
        _ => None,
    }
}

fn to_mouse_event(wparam: WPARAM, lparam: LPARAM) -> Option<PointerEvent> {
    let mouse_low_level: MSLLHOOKSTRUCT = unsafe { *(lparam.0 as *const MSLLHOOKSTRUCT) };
    match wparam {
        WPARAM(p) if p == WM_LBUTTONDOWN as usize => Some(PointerEvent::Button {
            time: 0,
            button: BTN_LEFT,
            state: 1,
        }),
        WPARAM(p) if p == WM_MBUTTONDOWN as usize => Some(PointerEvent::Button {
            time: 0,
            button: BTN_MIDDLE,
            state: 1,
        }),
        WPARAM(p) if p == WM_RBUTTONDOWN as usize => Some(PointerEvent::Button {
            time: 0,
            button: BTN_RIGHT,
            state: 1,
        }),
        WPARAM(p) if p == WM_LBUTTONUP as usize => Some(PointerEvent::Button {
            time: 0,
            button: BTN_LEFT,
            state: 0,
        }),
        WPARAM(p) if p == WM_MBUTTONUP as usize => Some(PointerEvent::Button {
            time: 0,
            button: BTN_MIDDLE,
            state: 0,
        }),
        WPARAM(p) if p == WM_RBUTTONUP as usize => Some(PointerEvent::Button {
            time: 0,
            button: BTN_RIGHT,
            state: 0,
        }),
        WPARAM(p) if p == WM_MOUSEMOVE as usize => {
            let (x, y) = (mouse_low_level.pt.x, mouse_low_level.pt.y);
            let (ex, ey) = ENTRY_POINT.get();
            let (dx, dy) = (x - ex, y - ey);
            let (dx, dy) = (dx as f64, dy as f64);
            Some(PointerEvent::Motion { time: 0, dx, dy })
        }
        WPARAM(p) if p == WM_MOUSEWHEEL as usize => Some(PointerEvent::AxisDiscrete120 {
            axis: 0,
            value: -(mouse_low_level.mouseData as i32 >> 16),
        }),
        WPARAM(p) if p == WM_XBUTTONDOWN as usize || p == WM_XBUTTONUP as usize => {
            let hb = mouse_low_level.mouseData >> 16;
            let button = match hb {
                1 => BTN_BACK,
                2 => BTN_FORWARD,
                _ => {
                    log::warn!("unknown mouse button");
                    return None;
                }
            };
            Some(PointerEvent::Button {
                time: 0,
                button,
                state: if p == WM_XBUTTONDOWN as usize { 1 } else { 0 },
            })
        }
        WPARAM(p) if p == WM_MOUSEHWHEEL as usize => Some(PointerEvent::AxisDiscrete120 {
            axis: 1, // Horizontal
            value: mouse_low_level.mouseData as i32 >> 16,
        }),
        w => {
            log::warn!("unknown mouse event: {w:?}");
            None
        }
    }
}
