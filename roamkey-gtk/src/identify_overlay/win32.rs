//! Windows identify overlay: one topmost, click-through, non-activating
//! layered popup per monitor, text drawn with GDI, destroyed by a
//! `WM_TIMER`. Windows are created on the GTK thread, whose GDK message
//! pump dispatches their messages (same arrangement as `windows_tray`).

use std::cell::RefCell;
use std::collections::HashMap;

use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, RECT, TRUE, WPARAM};
use windows::Win32::Graphics::Gdi::{
    ANTIALIASED_QUALITY, BeginPaint, CLIP_DEFAULT_PRECIS, CreateFontW, CreateRoundRectRgn,
    CreateSolidBrush, DEFAULT_CHARSET, DT_CALCRECT, DT_CENTER, DT_END_ELLIPSIS, DT_NOPREFIX,
    DT_SINGLELINE, DT_VCENTER, DeleteObject, DrawTextW, EndPaint, EnumDisplayMonitors, FW_BOLD,
    FillRect, GetDC, GetMonitorInfoW, HDC, HFONT, HMONITOR, MONITORINFO, OUT_DEFAULT_PRECIS,
    PAINTSTRUCT, ReleaseDC, SelectObject, SetBkMode, SetTextColor, SetWindowRgn, TRANSPARENT,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetClientRect, GetMessageW,
    HTTRANSPARENT, HWND_TOPMOST, KillTimer, LWA_ALPHA, MA_NOACTIVATE, MSG, RegisterClassW,
    SW_SHOWNOACTIVATE, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_SHOWWINDOW,
    SetLayeredWindowAttributes, SetTimer, SetWindowPos, ShowWindow, TranslateMessage, WM_DESTROY,
    WM_MOUSEACTIVATE, WM_NCDESTROY, WM_NCHITTEST, WM_PAINT, WM_TIMER, WNDCLASSW, WS_EX_LAYERED,
    WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP,
};
use windows::core::{PCWSTR, w};

use super::{corner_radius, fit_font_size, initial_font_size, max_text_width, panel_size};

const TIMER_ID: usize = 1;
/// Whole-window opacity (0–255).
const ALPHA: u8 = 225;
const BACKGROUND: COLORREF = rgb(24, 24, 24);
const FOREGROUND: COLORREF = rgb(255, 255, 255);

const fn rgb(r: u8, g: u8, b: u8) -> COLORREF {
    COLORREF(r as u32 | (g as u32) << 8 | (b as u32) << 16)
}

struct Overlay {
    text: Vec<u16>,
    font: HFONT,
}

thread_local! {
    /// Live overlays keyed by window handle; only touched on this thread.
    static OVERLAYS: RefCell<HashMap<isize, Overlay>> = RefCell::new(HashMap::new());
}

/// Show `text` on every monitor; returns how many windows went up.
pub(super) fn show(text: &str, secs: u32) -> Result<usize, String> {
    let monitors = monitor_rects();
    if monitors.is_empty() {
        return Err("EnumDisplayMonitors reported no monitors".to_owned());
    }
    let mut shown = 0;
    let mut last_err = String::new();
    for rect in monitors {
        // SAFETY: plain Win32 calls on this thread; handles are checked.
        match unsafe { create_overlay(rect, text, secs) } {
            Ok(()) => shown += 1,
            Err(e) => {
                log::warn!("identify: overlay window failed on one monitor: {e}");
                last_err = e.to_string();
            }
        }
    }
    if shown == 0 {
        return Err(last_err);
    }
    Ok(shown)
}

fn monitor_rects() -> Vec<RECT> {
    unsafe extern "system" fn collect(
        monitor: HMONITOR,
        _hdc: HDC,
        _clip: *mut RECT,
        data: LPARAM,
    ) -> windows::core::BOOL {
        // SAFETY: `data` is the `&mut Vec<RECT>` passed below, alive for
        // the whole synchronous enumeration.
        let rects = unsafe { &mut *(data.0 as *mut Vec<RECT>) };
        let mut info = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if unsafe { GetMonitorInfoW(monitor, &mut info) }.as_bool() {
            rects.push(info.rcMonitor);
        }
        TRUE
    }
    let mut rects: Vec<RECT> = Vec::new();
    // SAFETY: the callback only runs during this call.
    let _ = unsafe {
        EnumDisplayMonitors(
            None,
            None,
            Some(collect),
            LPARAM(&mut rects as *mut Vec<RECT> as isize),
        )
    };
    rects
}

unsafe fn make_font(px: f64) -> HFONT {
    unsafe {
        CreateFontW(
            -(px.round() as i32),
            0,
            0,
            0,
            FW_BOLD.0 as i32,
            0,
            0,
            0,
            DEFAULT_CHARSET,
            OUT_DEFAULT_PRECIS,
            CLIP_DEFAULT_PRECIS,
            ANTIALIASED_QUALITY,
            0,
            w!("Segoe UI"),
        )
    }
}

/// Width and height of `text` in `font`, in pixels.
unsafe fn measure(font: HFONT, text: &mut [u16]) -> (f64, f64) {
    unsafe {
        let hdc = GetDC(None);
        let old = SelectObject(hdc, font.into());
        let mut rc = RECT::default();
        DrawTextW(
            hdc,
            text,
            &mut rc,
            DT_CALCRECT | DT_SINGLELINE | DT_NOPREFIX,
        );
        SelectObject(hdc, old);
        ReleaseDC(None, hdc);
        (f64::from(rc.right - rc.left), f64::from(rc.bottom - rc.top))
    }
}

unsafe fn create_overlay(monitor: RECT, text: &str, secs: u32) -> windows::core::Result<()> {
    unsafe {
        let instance = GetModuleHandleW(None)?.into();
        register_class(instance)?;

        let sw = f64::from(monitor.right - monitor.left);
        let sh = f64::from(monitor.bottom - monitor.top);
        let mut wide: Vec<u16> = text.encode_utf16().collect();

        // Estimate, measure, then shrink once if the real glyphs are wider.
        let mut px = initial_font_size(sw, sh, text);
        let mut font = make_font(px);
        if font.is_invalid() {
            return Err(windows::core::Error::from_win32());
        }
        let (mut tw, mut th) = measure(font, &mut wide);
        let fitted = fit_font_size(px, tw, sw);
        if fitted < px {
            let smaller = make_font(fitted);
            if !smaller.is_invalid() {
                let _ = DeleteObject(font.into());
                font = smaller;
                px = fitted;
                (tw, th) = measure(font, &mut wide);
            }
        }
        // Past MIN_FONT, DT_END_ELLIPSIS truncates when painting.
        let tw = tw.min(max_text_width(sw, px));
        let (pw, ph) = panel_size(tw, th, px, sw);
        let (pw, ph) = (pw as i32, ph as i32);
        let x = monitor.left + (monitor.right - monitor.left - pw) / 2;
        let y = monitor.top + (monitor.bottom - monitor.top - ph) / 2;

        let hwnd = match CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            class_name(),
            w!("roamkey-identify"),
            WS_POPUP,
            x,
            y,
            pw,
            ph,
            None,
            None,
            Some(instance),
            None,
        ) {
            Ok(hwnd) => hwnd,
            Err(e) => {
                let _ = DeleteObject(font.into());
                return Err(e);
            }
        };
        OVERLAYS.with(|o| {
            o.borrow_mut()
                .insert(hwnd.0 as isize, Overlay { text: wide, font })
        });

        if let Err(e) = SetLayeredWindowAttributes(hwnd, COLORREF(0), ALPHA, LWA_ALPHA) {
            let _ = DestroyWindow(hwnd);
            return Err(e);
        }
        let r = corner_radius(f64::from(ph)) as i32 * 2;
        let rgn = CreateRoundRectRgn(0, 0, pw + 1, ph + 1, r, r);
        if !rgn.is_invalid() {
            // On success the system owns the region.
            if SetWindowRgn(hwnd, Some(rgn), false) == 0 {
                let _ = DeleteObject(rgn.into());
            }
        }
        if SetTimer(Some(hwnd), TIMER_ID, secs.saturating_mul(1000), None) == 0 {
            let e = windows::core::Error::from_win32();
            let _ = DestroyWindow(hwnd);
            return Err(e);
        }
        let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        let _ = SetWindowPos(
            hwnd,
            Some(HWND_TOPMOST),
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW,
        );
        Ok(())
    }
}

fn class_name() -> PCWSTR {
    w!("roamkey-identify-overlay")
}

/// Register the window class once per process.
unsafe fn register_class(
    instance: windows::Win32::Foundation::HINSTANCE,
) -> windows::core::Result<()> {
    use std::sync::atomic::{AtomicBool, Ordering};
    static REGISTERED: AtomicBool = AtomicBool::new(false);
    if REGISTERED.swap(true, Ordering::SeqCst) {
        return Ok(());
    }
    let class = WNDCLASSW {
        lpfnWndProc: Some(wndproc),
        hInstance: instance,
        lpszClassName: class_name(),
        ..Default::default()
    };
    if unsafe { RegisterClassW(&class) } == 0 {
        REGISTERED.store(false, Ordering::SeqCst);
        return Err(windows::core::Error::from_win32());
    }
    Ok(())
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            // Belt and braces next to WS_EX_TRANSPARENT: never take clicks.
            WM_NCHITTEST => LRESULT(HTTRANSPARENT as isize),
            WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
            WM_PAINT => {
                paint(hwnd);
                LRESULT(0)
            }
            WM_TIMER if wparam.0 == TIMER_ID => {
                let _ = KillTimer(Some(hwnd), TIMER_ID);
                let _ = DestroyWindow(hwnd);
                LRESULT(0)
            }
            WM_DESTROY => LRESULT(0),
            WM_NCDESTROY => {
                if let Some(o) = OVERLAYS.with(|o| o.borrow_mut().remove(&(hwnd.0 as isize))) {
                    let _ = DeleteObject(o.font.into());
                }
                DefWindowProcW(hwnd, msg, wparam, lparam)
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }
}

unsafe fn paint(hwnd: HWND) {
    unsafe {
        let mut ps = PAINTSTRUCT::default();
        let hdc = BeginPaint(hwnd, &mut ps);
        let mut rc = RECT::default();
        let _ = GetClientRect(hwnd, &mut rc);
        let brush = CreateSolidBrush(BACKGROUND);
        FillRect(hdc, &rc, brush);
        let _ = DeleteObject(brush.into());

        OVERLAYS.with(|o| {
            if let Some(overlay) = o.borrow_mut().get_mut(&(hwnd.0 as isize)) {
                SetBkMode(hdc, TRANSPARENT);
                SetTextColor(hdc, FOREGROUND);
                let old = SelectObject(hdc, overlay.font.into());
                DrawTextW(
                    hdc,
                    &mut overlay.text,
                    &mut rc,
                    DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX | DT_END_ELLIPSIS,
                );
                SelectObject(hdc, old);
            }
        });
        let _ = EndPaint(hwnd, &ps);
    }
}

/// Development entry: show once and pump this thread's messages until
/// every overlay window has been destroyed by its timer.
pub(super) fn dev_run(text: &str, secs: u32) {
    match show(text, secs) {
        Ok(n) => log::info!("identify: dev overlay on {n} monitor(s) for {secs}s"),
        Err(e) => {
            log::error!("identify: dev overlay failed: {e}");
            return;
        }
    }
    let mut msg = MSG::default();
    while OVERLAYS.with(|o| !o.borrow().is_empty()) {
        // SAFETY: standard message loop on the thread that owns the windows.
        unsafe {
            if GetMessageW(&mut msg, None, 0, 0).0 <= 0 {
                break;
            }
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}
