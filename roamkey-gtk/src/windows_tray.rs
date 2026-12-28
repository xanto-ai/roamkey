//! Windows notification-area ("system tray") icon — keeps the daemon
//! visible and reachable when the preferences window is closed.
//!
//! Mirrors the role of [`crate::linux_tray`] and
//! [`crate::macos_status_item`]: holds a [`gio::ApplicationHoldGuard`]
//! so the GtkApplication survives its last window closing, exposes
//! Open / Quit, and toggles the window on left-click. Before this,
//! Windows was the one platform with neither a tray nor a menu-bar
//! item, so closing the window quit the process and took input sharing
//! with it — the app had to be left on screen to keep working.
//!
//! Threading: on Windows [`crate::run`] drives GTK on a dedicated
//! "gtk" thread, so the hidden window created here belongs to that
//! thread and its [`wndproc`] is invoked by GDK's Win32 message pump.
//! Callbacks are therefore already on the GTK thread — but they arrive
//! *inside* a `DispatchMessage`, and for the context menu inside
//! `TrackPopupMenu`'s own nested modal loop. Re-entering GTK from
//! there invites reentrancy bugs, so commands are pushed through an
//! `async_channel` and applied by a `glib::spawn_future_local` task
//! once the pump unwinds — the same shape `linux_tray` uses to get off
//! ksni's thread.
//!
//! The icon is owned by a hidden *top-level* window rather than the
//! cheaper `HWND_MESSAGE`-parented message-only window, because
//! message-only windows do not receive broadcasts and we need two of
//! them: `TaskbarCreated` (Explorer restarted and rebuilt the
//! notification area — re-add the icon or it is gone for good) and
//! `WM_SETTINGCHANGE` (the user flipped light/dark — re-tint the
//! glyph).

use std::cell::RefCell;
use std::time::{Duration, Instant};

use adw::prelude::*;
use async_channel::Sender;
use gtk::{gio, glib};

use windows::Win32::Foundation::{E_FAIL, HINSTANCE, HWND, LPARAM, LRESULT, POINT, TRUE, WPARAM};
use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BITMAPINFOHEADER, CreateBitmap, CreateDIBSection, DIB_RGB_COLORS,
    DeleteObject, HBITMAP,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW};
use windows::Win32::UI::Input::KeyboardAndMouse::GetDoubleClickTime;
use windows::Win32::UI::Shell::{
    NIF_ICON, NIF_INFO, NIF_MESSAGE, NIF_TIP, NIIF_INFO, NIM_ADD, NIM_MODIFY, NOTIFYICONDATAW,
    Shell_NotifyIconW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreateIconIndirect, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyIcon,
    DestroyMenu, DestroyWindow, GetCursorPos, GetSystemMetrics, HICON, ICONINFO, MENU_ITEM_FLAGS,
    MF_SEPARATOR, MF_STRING, MFT_RIGHTJUSTIFY, MFT_RIGHTORDER, PostMessageW, RegisterClassW,
    RegisterWindowMessageW, SM_CXSMICON, SM_CYSMICON, SetForegroundWindow, TPM_LEFTALIGN,
    TPM_RETURNCMD, TPM_RIGHTBUTTON, TrackPopupMenu, WM_APP, WM_DESTROY, WM_LBUTTONUP, WM_NULL,
    WM_RBUTTONUP, WM_SETTINGCHANGE, WNDCLASSW, WNDPROC, WS_EX_TOOLWINDOW, WS_OVERLAPPED,
};
use windows::core::{HSTRING, PCWSTR, w};

use crate::i18n::{current_language, tr};

/// Private message `Shell_NotifyIcon` posts back to us for mouse
/// activity on the icon. Any value in `[WM_APP, 0xBFFF]` is ours to
/// pick.
const WM_ROAMKEY_TRAY: u32 = WM_APP + 1;

/// Menu command ids. Both non-zero, because `TrackPopupMenu` with
/// `TPM_RETURNCMD` returns 0 for "dismissed without choosing".
const IDM_OPEN: usize = 1;
const IDM_QUIT: usize = 2;

/// Our icon's id within the owning window. There is only ever one, so
/// the value is arbitrary — it just has to match across add / modify /
/// delete.
const TRAY_ICON_ID: u32 = 1;

#[derive(Debug)]
enum TrayCmd {
    TogglePresent,
    Quit,
}

struct TrayState {
    hwnd: HWND,
    icon: HICON,
    tx: Sender<TrayCmd>,
    /// Runtime-allocated id of the `TaskbarCreated` broadcast, which
    /// Explorer sends when it restarts and rebuilds the notification
    /// area. 0 if registration failed, in which case an Explorer crash
    /// costs the user their icon until the next launch.
    taskbar_created: u32,
    /// Which taskbar tint the current [`TrayState::icon`] was
    /// rasterized for, so a `WM_SETTINGCHANGE` storm doesn't re-render
    /// the glyph on every message.
    light_taskbar: bool,
    /// When the icon last toggled the window, for the double-click
    /// debounce in [`toggle_from_click`].
    last_toggle: Option<Instant>,
}

thread_local! {
    /// The tray lives on the GTK thread and every touch point —
    /// `setup`, the wndproc, the command task — runs there, so a
    /// thread-local is enough and none of this needs to be `Send`.
    static TRAY: RefCell<Option<TrayState>> = const { RefCell::new(None) };
}

/// Register the notification-area icon and arm the lifetime hold.
///
/// Returns `None` if the icon could not be created. That distinction
/// matters to the caller: hide-on-close must only be wired up when
/// there is actually a tray to restore the window from, or the close
/// button would strand a running process with no way back to it.
///
/// The returned guard MUST be kept alive for as long as the tray
/// should run — the call site stashes it in a thread-local, mirroring
/// the Linux and macOS code.
pub(crate) fn setup(
    app: &adw::Application,
    window: &gtk::Window,
) -> Option<gio::ApplicationHoldGuard> {
    let hold = app.hold();
    let (tx, rx) = async_channel::bounded::<TrayCmd>(8);

    if let Err(e) = install(tx) {
        log::warn!(
            "windows_tray: could not create the notification-area icon ({e}) — \
             closing the window will quit RoamKey"
        );
        return None;
    }
    log::debug!("windows_tray: notification-area icon registered");

    let app = app.clone();
    let window = window.clone();
    glib::spawn_future_local(async move {
        while let Ok(cmd) = rx.recv().await {
            match cmd {
                TrayCmd::TogglePresent => {
                    let visible = window.is_visible();
                    log::info!(
                        "windows_tray: TogglePresent — currently visible={visible}, will {}",
                        if visible { "hide" } else { "present" }
                    );
                    if visible {
                        window.set_visible(false);
                    } else {
                        window.present();
                    }
                }
                TrayCmd::Quit => {
                    log::debug!("windows_tray: quit requested via tray menu");
                    // Take the icon down before the loop stops. The
                    // shell only reaps a dead process's icon lazily —
                    // often not until the user happens to sweep the
                    // mouse over the stale one.
                    shutdown();
                    app.quit();
                }
            }
        }
    });

    Some(hold)
}

/// Create the owning window and put the icon in the notification area.
fn install(tx: Sender<TrayCmd>) -> windows::core::Result<()> {
    unsafe {
        let instance: HINSTANCE = GetModuleHandleW(None)?.into();
        register_class(instance)?;

        // Never shown: without `WS_VISIBLE` the window stays hidden,
        // and `WS_EX_TOOLWINDOW` keeps it out of the taskbar and
        // Alt-Tab even so. It exists only to own the icon and to be a
        // top-level window that broadcasts reach.
        let hwnd = CreateWindowExW(
            WS_EX_TOOLWINDOW,
            window_class_name(),
            w!("roamkey-tray"),
            WS_OVERLAPPED,
            0,
            0,
            0,
            0,
            None,
            None,
            Some(instance),
            None,
        )?;

        let light_taskbar = taskbar_is_light();
        let Some(icon) = render_icon(light_taskbar) else {
            // 无可用图标时让 setup 返回 None，保留主窗口入口。
            let _ = DestroyWindow(hwnd);
            return Err(windows::core::Error::from_hresult(E_FAIL));
        };
        let taskbar_created = RegisterWindowMessageW(w!("TaskbarCreated"));
        if taskbar_created == 0 {
            log::warn!(
                "windows_tray: RegisterWindowMessageW(TaskbarCreated) failed — \
                 the icon will not come back if Explorer restarts"
            );
        }

        if !add_icon(hwnd, icon) {
            // `Shell_NotifyIcon` only reports a bare FALSE and does not
            // reliably set last-error, so `from_win32` here would often
            // render as "The operation completed successfully".
            let _ = DestroyWindow(hwnd);
            let _ = DestroyIcon(icon);
            return Err(windows::core::Error::from_hresult(E_FAIL));
        }

        // Publish the state only now that the icon exists. `add_icon`
        // SendMessages the taskbar, and while this thread waits inside
        // that call Windows dispatches incoming *sent* messages — a
        // WM_SETTINGCHANGE landing mid-add would find the state and
        // race `refresh_icon_for_theme` against this construction
        // (destroying the very `icon` the failure path above still
        // owns). With the state unpublished, such a message no-ops.
        TRAY.with(|cell| {
            *cell.borrow_mut() = Some(TrayState {
                hwnd,
                icon,
                tx,
                taskbar_created,
                light_taskbar,
                last_toggle: None,
            });
        });
        Ok(())
    }
}

fn window_class_name() -> PCWSTR {
    w!("roamkey-tray-window-class")
}

/// Register the window class, once per process.
///
/// A second `RegisterClassW` for the same name fails with
/// `ERROR_CLASS_ALREADY_EXISTS`, which is harmless and expected if the
/// GUI is ever torn down and rebuilt within one process.
unsafe fn register_class(instance: HINSTANCE) -> windows::core::Result<()> {
    use std::sync::atomic::{AtomicBool, Ordering};
    static REGISTERED: AtomicBool = AtomicBool::new(false);
    if REGISTERED
        .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
        .is_err()
    {
        return Ok(());
    }

    let wndproc: WNDPROC = Some(wndproc);
    let class = WNDCLASSW {
        lpfnWndProc: wndproc,
        hInstance: instance,
        lpszClassName: window_class_name(),
        ..Default::default()
    };
    if unsafe { RegisterClassW(&class) } == 0 {
        REGISTERED.store(false, Ordering::SeqCst);
        return Err(windows::core::Error::from_win32());
    }
    Ok(())
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    // `TaskbarCreated`'s id is only known at runtime, so it cannot be
    // a match arm pattern — read it out (releasing the borrow before
    // any handler runs, since handlers borrow `TRAY` themselves).
    let taskbar_created = TRAY.with(|cell| {
        cell.borrow()
            .as_ref()
            .map(|tray| tray.taskbar_created)
            .filter(|&id| id != 0)
    });

    match msg {
        WM_ROAMKEY_TRAY => {
            // Classic (pre-version-4) callback protocol, which is what
            // you get without an explicit `NIM_SETVERSION`: wParam is
            // the icon id, and lParam's low word is the mouse message.
            match lparam.0 as u32 & 0xffff {
                WM_LBUTTONUP => toggle_from_click(),
                WM_RBUTTONUP => unsafe { show_menu(hwnd) },
                _ => {}
            }
            return LRESULT(0);
        }
        WM_SETTINGCHANGE => {
            refresh_icon_for_theme();
            // Broadcast — let DefWindowProc have it too.
        }
        WM_DESTROY => {
            // Covers both the explicit `shutdown` path and any other
            // route to window destruction.
            unsafe { remove_icon(hwnd) };
            return LRESULT(0);
        }
        _ if Some(msg) == taskbar_created => {
            readd_icon();
            return LRESULT(0);
        }
        _ => {}
    }
    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}

/// Handle a left-click on the icon, debounced against the system
/// double-click interval.
///
/// Double-clicking a tray icon is a common Windows habit, and it
/// arrives here as two `WM_LBUTTONUP`s — toggling on both would show
/// the window and hide it again in the same gesture, so the second is
/// swallowed. `linux_tray` debounces for the same reason, there
/// against SNI hosts that emit duplicate `Activate` signals.
fn toggle_from_click() {
    let now = Instant::now();
    let debounced = TRAY.with(|cell| {
        let mut tray = cell.borrow_mut();
        let Some(tray) = tray.as_mut() else {
            return true;
        };
        let window = Duration::from_millis(u64::from(unsafe { GetDoubleClickTime() }));
        if tray
            .last_toggle
            .is_some_and(|prev| now.duration_since(prev) < window)
        {
            return true;
        }
        tray.last_toggle = Some(now);
        false
    });
    if debounced {
        log::debug!("windows_tray: swallowed a duplicate click within the double-click window");
        return;
    }
    send(TrayCmd::TogglePresent);
}

/// Queue a command for the GTK main loop.
fn send(cmd: TrayCmd) {
    TRAY.with(|cell| {
        let Some(tray) = cell.borrow().as_ref().map(|tray| tray.tx.clone()) else {
            return;
        };
        // `try_send`, never `send_blocking`: the receiving task runs on
        // this very thread's main loop, so blocking here would
        // deadlock. Dropping a click when the queue is somehow full is
        // the right trade for a tray.
        if tray.try_send(cmd).is_err() {
            log::debug!("windows_tray: dropped a tray command (channel full or closed)");
        }
    });
}

/// Pop the Open / Quit menu at the cursor.
unsafe fn show_menu(hwnd: HWND) {
    let mut point = POINT::default();
    if let Err(e) = unsafe { GetCursorPos(&mut point) } {
        log::warn!("windows_tray: GetCursorPos failed: {e}");
        return;
    }
    let menu = match unsafe { CreatePopupMenu() } {
        Ok(menu) => menu,
        Err(e) => {
            log::warn!("windows_tray: CreatePopupMenu failed: {e}");
            return;
        }
    };

    // Built anew each time, so it is always in the current language.
    let text = if current_language().is_rtl() {
        MF_STRING | MENU_ITEM_FLAGS(MFT_RIGHTORDER.0 | MFT_RIGHTJUSTIFY.0)
    } else {
        MF_STRING
    };
    let open = HSTRING::from(tr!("tray-open"));
    let quit = HSTRING::from(tr!("tray-quit"));

    unsafe {
        let _ = AppendMenuW(menu, text, IDM_OPEN, &open);
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
        let _ = AppendMenuW(menu, text, IDM_QUIT, &quit);

        // The documented dance (KB135788): a tray menu only dismisses
        // on an outside click while its owner is the foreground
        // window, and the trailing WM_NULL is what lets it close once
        // focus moves on. Skip either and the menu sticks on screen.
        let _ = SetForegroundWindow(hwnd);
        // With TPM_RETURNCMD the return value is the chosen command id
        // rather than a success flag — 0 means the user dismissed it.
        let choice = TrackPopupMenu(
            menu,
            TPM_LEFTALIGN | TPM_RIGHTBUTTON | TPM_RETURNCMD,
            point.x,
            point.y,
            None,
            hwnd,
            None,
        );
        let _ = PostMessageW(Some(hwnd), WM_NULL, WPARAM(0), LPARAM(0));
        let _ = DestroyMenu(menu);

        match choice.0 as usize {
            IDM_OPEN => send(TrayCmd::TogglePresent),
            IDM_QUIT => send(TrayCmd::Quit),
            _ => {}
        }
    }
}

/// Fill in the parts of `NOTIFYICONDATAW` every message shares.
fn icon_data(hwnd: HWND) -> NOTIFYICONDATAW {
    NOTIFYICONDATAW {
        cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: TRAY_ICON_ID,
        ..Default::default()
    }
}

unsafe fn add_icon(hwnd: HWND, icon: HICON) -> bool {
    let mut data = icon_data(hwnd);
    data.uFlags = NIF_MESSAGE | NIF_TIP | NIF_ICON;
    data.uCallbackMessage = WM_ROAMKEY_TRAY;
    data.hIcon = icon;
    write_tip(&mut data.szTip, "RoamKey");
    unsafe { Shell_NotifyIconW(NIM_ADD, &data) }.as_bool()
}

unsafe fn modify_icon(hwnd: HWND, icon: HICON) -> bool {
    let mut data = icon_data(hwnd);
    data.uFlags = NIF_ICON;
    data.hIcon = icon;
    unsafe { Shell_NotifyIconW(NIM_MODIFY, &data) }.as_bool()
}

/// Longest balloon text: `szInfo` has 256 units, one is the terminator.
const BALLOON_MAX_UNITS: usize = 255;

/// V11: show `text` as a balloon on the notification-area icon.
///
/// Must run on the GTK thread (the icon's owner). Without an icon (install
/// failed or after `shutdown`) only a log line is written. The text itself
/// is never logged: it can carry file names.
pub(crate) fn show_notice(text: &str) {
    let Some(hwnd) = TRAY.with(|cell| cell.borrow().as_ref().map(|tray| tray.hwnd)) else {
        log::info!("windows_tray: no notification-area icon; desktop notice not shown");
        return;
    };
    let mut data = icon_data(hwnd);
    data.uFlags = NIF_INFO;
    data.dwInfoFlags = NIIF_INFO;
    write_units(
        &mut data.szInfoTitle,
        &"RoamKey".encode_utf16().collect::<Vec<_>>(),
    );
    write_units(
        &mut data.szInfo,
        &crate::truncate_utf16_units(text, BALLOON_MAX_UNITS),
    );
    // SAFETY: `data` is fully initialised, `cbSize` is set by `icon_data`,
    // and `hwnd` is the live window that owns the icon (checked above on
    // this same thread).
    if !unsafe { Shell_NotifyIconW(NIM_MODIFY, &data) }.as_bool() {
        log::warn!("windows_tray: NIM_MODIFY (balloon) failed");
    }
}

/// Copy `units` into a zeroed fixed buffer, leaving room for the terminator.
fn write_units(dst: &mut [u16], units: &[u16]) {
    let limit = dst.len().saturating_sub(1);
    for (slot, unit) in dst.iter_mut().zip(units.iter().take(limit)) {
        *slot = *unit;
    }
}

unsafe fn remove_icon(hwnd: HWND) {
    use windows::Win32::UI::Shell::NIM_DELETE;
    let data = icon_data(hwnd);
    if !unsafe { Shell_NotifyIconW(NIM_DELETE, &data) }.as_bool() {
        log::debug!("windows_tray: NIM_DELETE reported failure (icon likely already gone)");
    }
}

/// Copy a tooltip into `szTip`'s fixed UTF-16 buffer, truncating rather
/// than overflowing. The buffer arrives zeroed, and stopping one short
/// of the end guarantees the null terminator survives.
fn write_tip(dst: &mut [u16; 128], text: &str) {
    let limit = dst.len() - 1;
    for (slot, unit) in dst.iter_mut().zip(text.encode_utf16().take(limit)) {
        *slot = unit;
    }
}

/// Explorer restarted: the notification area it rebuilt has no memory
/// of our icon, so add it again.
fn readd_icon() {
    let Some((hwnd, icon)) =
        TRAY.with(|cell| cell.borrow().as_ref().map(|tray| (tray.hwnd, tray.icon)))
    else {
        return;
    };
    if unsafe { add_icon(hwnd, icon) } {
        log::info!("windows_tray: notification area was rebuilt — icon re-added");
    } else {
        log::warn!("windows_tray: failed to re-add the icon after an Explorer restart");
    }
}

/// Re-tint the glyph when the user flips between light and dark.
///
/// Decide, render, and swap under a single borrow, *before* the
/// `Shell_NotifyIcon` call. A theme switch broadcasts several
/// `WM_SETTINGCHANGE`s, and while `modify_icon`'s SendMessage to the
/// taskbar blocks, Windows dispatches the next one of the burst
/// straight into this function re-entrantly — a swap *after* the
/// modify would let both calls claim the same stale icon and destroy
/// it twice. Swapping first means the re-entrant call sees the
/// updated tint and bails, and each icon handle has exactly one
/// owner at all times. (The render inside the borrow is fine: GDI
/// and gdk-pixbuf calls don't pump messages; only SendMessage-style
/// calls do.)
fn refresh_icon_for_theme() {
    let light_taskbar = taskbar_is_light();
    let Some((hwnd, icon, stale_icon)) = TRAY.with(|cell| {
        let mut tray = cell.borrow_mut();
        let tray = tray.as_mut()?;
        // WM_SETTINGCHANGE fires for far more than the colour scheme;
        // only re-rasterize when the taskbar actually flipped.
        if tray.light_taskbar == light_taskbar {
            return None;
        }
        let Some(icon) = render_icon(light_taskbar) else {
            // Keep the old (wrongly tinted, but visible) glyph; the
            // stale flag makes the next WM_SETTINGCHANGE retry.
            log::warn!("windows_tray: re-render for theme change failed — keeping the old glyph");
            return None;
        };
        let stale_icon = std::mem::replace(&mut tray.icon, icon);
        tray.light_taskbar = light_taskbar;
        Some((tray.hwnd, icon, stale_icon))
    }) else {
        return;
    };

    if !unsafe { modify_icon(hwnd, icon) } {
        log::warn!("windows_tray: NIM_MODIFY failed after a theme change");
    }
    // The shell copies the icon on add/modify, so the swapped-out
    // handle is ours to free even if it is still on screen.
    let _ = unsafe { DestroyIcon(stale_icon) };
}

/// Take the icon down and release everything it owns.
fn shutdown() {
    // Take the state out *before* destroying the window: DestroyWindow
    // sends WM_DESTROY synchronously, and that handler would otherwise
    // re-enter a live `RefCell` borrow.
    let Some(tray) = TRAY.with(|cell| cell.borrow_mut().take()) else {
        return;
    };
    unsafe {
        // WM_DESTROY is what actually issues the NIM_DELETE.
        let _ = DestroyWindow(tray.hwnd);
        let _ = DestroyIcon(tray.icon);
    }
}

/// Whether the taskbar is currently light.
///
/// Windows exposes no API for "what colour is the notification area",
/// so this reads the value every shell app reads. Absent — older
/// builds, some managed profiles — means the shipped default, which is
/// a dark taskbar.
fn taskbar_is_light() -> bool {
    let mut value: u32 = 0;
    let mut size = std::mem::size_of::<u32>() as u32;
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize"),
            w!("SystemUsesLightTheme"),
            RRF_RT_REG_DWORD,
            None,
            Some(std::ptr::from_mut(&mut value).cast()),
            Some(&mut size),
        )
    };
    status.0 == 0 && value != 0
}

fn render_icon(light_taskbar: bool) -> Option<HICON> {
    let width = unsafe { GetSystemMetrics(SM_CXSMICON) }.max(16);
    let height = unsafe { GetSystemMetrics(SM_CYSMICON) }.max(16);
    let pixels = crate::windows_tray_icon::render(width, height, light_taskbar)?;
    let byte_len = width as usize * height as usize * 4;
    if pixels.len() != byte_len {
        return None;
    }

    let info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: width,
            // 负高度让位图的首行位于顶部。
            biHeight: -height,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };

    let mut bits: *mut core::ffi::c_void = std::ptr::null_mut();
    let color = match unsafe { CreateDIBSection(None, &info, DIB_RGB_COLORS, &mut bits, None, 0) } {
        Ok(color) if !bits.is_null() => color,
        Ok(color) => {
            let _ = unsafe { DeleteObject(color.into()) };
            log::warn!("windows_tray: CreateDIBSection returned no pixel buffer");
            return None;
        }
        Err(e) => {
            log::warn!("windows_tray: CreateDIBSection failed: {e}");
            return None;
        }
    };

    // 两侧都是每像素四字节的紧密排列，DIB 的行无需额外填充。
    unsafe { std::ptr::copy_nonoverlapping(pixels.as_ptr(), bits.cast::<u8>(), byte_len) };

    let Some(mask) = (unsafe { create_blank_mask(width, height) }) else {
        let _ = unsafe { DeleteObject(color.into()) };
        return None;
    };

    let icon_info = ICONINFO {
        fIcon: TRUE,
        xHotspot: 0,
        yHotspot: 0,
        hbmMask: mask,
        hbmColor: color,
    };
    let icon = unsafe { CreateIconIndirect(&icon_info) };

    // CreateIconIndirect copies both bitmaps, so ours are ours to free
    // either way.
    unsafe {
        let _ = DeleteObject(color.into());
        let _ = DeleteObject(mask.into());
    }

    match icon {
        Ok(icon) => Some(icon),
        Err(e) => {
            log::warn!("windows_tray: CreateIconIndirect failed: {e}");
            None
        }
    }
}

/// An all-zero 1-bpp mask bitmap: "no pixel is masked out".
///
/// 1-bpp DDB scanlines are WORD-aligned, hence the rounding up to
/// whole 16-pixel groups.
unsafe fn create_blank_mask(width: i32, height: i32) -> Option<HBITMAP> {
    let stride = ((width as usize).div_ceil(16)) * 2;
    let zeros = vec![0u8; stride * height as usize];
    let mask = unsafe { CreateBitmap(width, height, 1, 1, Some(zeros.as_ptr().cast())) };
    if mask.is_invalid() {
        log::warn!("windows_tray: CreateBitmap for the icon mask failed");
        return None;
    }
    Some(mask)
}

#[test]
fn native_tray_icon_can_be_created_for_both_themes() {
    for light in [true, false] {
        let icon = render_icon(light).expect("应能从内嵌模板创建 Windows 托盘图标");
        unsafe { DestroyIcon(icon) }.expect("应能释放新建的图标");
    }
}
