//! Icon, name and number of the files next to the pointer while they are
//! being dragged from another computer (research R05).
//!
//! The window never takes part in input: it is transparent to hit tests and
//! cannot be activated. It has no owner and calls into no other program.

use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use input_event::DragPreview;
use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, BitBlt, CLEARTYPE_QUALITY, CLIP_DEFAULT_PRECIS, COLOR_HIGHLIGHT,
    COLOR_HIGHLIGHTTEXT, CreateCompatibleBitmap, CreateCompatibleDC, CreateFontW,
    CreateRoundRectRgn, CreateSolidBrush, DEFAULT_CHARSET, DRAW_TEXT_FORMAT, DT_CENTER,
    DT_NOPREFIX, DT_SINGLELINE, DT_VCENTER, DeleteDC, DrawTextW, EndPaint, FW_BOLD, FW_NORMAL,
    FillRect, GetDC, GetMonitorInfoW, GetStockObject, GetSysColor, GetSysColorBrush,
    GetTextExtentPoint32W, HBITMAP, HDC, HFONT, HGDIOBJ, HMONITOR, InvalidateRect,
    MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromPoint, NULL_PEN, OUT_DEFAULT_PRECIS,
    PAINTSTRUCT, ReleaseDC, RoundRect, SRCCOPY, SelectObject, SetBkMode, SetTextColor,
    SetWindowRgn, TRANSPARENT,
};
use windows::Win32::Storage::FileSystem::{FILE_ATTRIBUTE_DIRECTORY, FILE_ATTRIBUTE_NORMAL};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::Shell::{
    SHFILEINFOW, SHGFI_ICON, SHGFI_LARGEICON, SHGFI_SMALLICON, SHGFI_USEFILEATTRIBUTES,
    SHGetFileInfoW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DI_NORMAL, DefWindowProcW, DestroyWindow, DispatchMessageW, DrawIconEx, HICON,
    HTTRANSPARENT, HWND_TOPMOST, LWA_ALPHA, MA_NOACTIVATE, MSG, MsgWaitForMultipleObjects,
    PM_REMOVE, PeekMessageW, QS_ALLINPUT, RegisterClassExW, SW_HIDE, SWP_NOACTIVATE,
    SWP_NOOWNERZORDER, SWP_SHOWWINDOW, SetLayeredWindowAttributes, SetWindowPos, ShowWindow,
    WM_DPICHANGED, WM_ERASEBKGND, WM_MOUSEACTIVATE, WM_NCHITTEST, WM_PAINT, WM_QUIT, WNDCLASSEXW,
    WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP,
};
use windows::core::{Error, HSTRING, Owned, PCWSTR, Result, w};

use super::super::helper_proto::rules::{
    OVERLAY_MAX_LABEL, OverlayLayout, ScreenRect, badge_text, icon_probe_name, middle_ellipsis,
    overlay_layout, overlay_origin, scaled,
};
use super::target::pointer;
use super::{PREVIEW_LIFETIME, terminate};

const FRAME_MS: u32 = 16;
/// 0.92 of 255.
const OPACITY: u8 = 235;
const BADGE_COLOR: COLORREF = COLORREF(0x0030_3BFF); // 0x00BBGGRR
const WHITE: COLORREF = COLORREF(0x00FF_FFFF);

thread_local! {
    /// What `WM_PAINT` copies to the window.
    static SURFACE: RefCell<Option<Surface>> = const { RefCell::new(None) };
}

/// Shows `image` until `stop` or the end of its lifetime. Needs COM.
pub(super) fn run_preview(image: &DragPreview, stop: &AtomicBool) -> Result<()> {
    let started = Instant::now();
    let window = Window::new()?;
    let mut shown: Option<(u32, OverlayLayout)> = None;
    let mut last = None;
    while !stop.load(Ordering::SeqCst) && started.elapsed() < PREVIEW_LIFETIME {
        match pointer().and_then(|at| Some((at, Screen::at(at)?))) {
            Some((at, screen)) => {
                let layout = match shown {
                    Some((dpi, layout)) if dpi == screen.dpi => layout,
                    _ => {
                        let surface = Surface::render(image, screen.dpi)?;
                        let layout = surface.layout;
                        window.reshape(&layout);
                        // The old one is dropped outside of the borrow.
                        let old = SURFACE.with(|s| s.replace(Some(surface)));
                        drop(old);
                        window.invalidate();
                        shown = Some((screen.dpi, layout));
                        last = None;
                        layout
                    }
                };
                let size = (layout.width, layout.height);
                let origin = overlay_origin(at, size, screen.area, screen.dpi);
                if last != Some(origin) {
                    window.place(origin, size);
                    last = Some(origin);
                }
            }
            // Locked or on the secure desktop.
            None if last.take().is_some() => window.hide(),
            None => {}
        }
        if !pump() {
            break;
        }
    }
    Ok(())
}

/// Handles messages for one frame. False on `WM_QUIT`.
fn pump() -> bool {
    let mut msg = MSG::default();
    // SAFETY: no handles; `msg` is a live local and dispatched unchanged.
    unsafe {
        MsgWaitForMultipleObjects(None, false, FRAME_MS, QS_ALLINPUT);
        while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
            if msg.message == WM_QUIT {
                return false;
            }
            DispatchMessageW(&msg);
        }
    }
    true
}

struct Screen {
    area: ScreenRect,
    dpi: u32,
}

impl Screen {
    fn at(point: (i32, i32)) -> Option<Self> {
        let point = POINT {
            x: point.0,
            y: point.1,
        };
        let mut info = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        // SAFETY: "nearest" always yields a monitor; if it is unplugged
        // before the next call, that one fails.
        let monitor: HMONITOR = unsafe { MonitorFromPoint(point, MONITOR_DEFAULTTONEAREST) };
        // SAFETY: `info` is a live struct with its size set.
        if !unsafe { GetMonitorInfoW(monitor, &mut info) }.as_bool() {
            return None;
        }
        let (mut dpi, mut dpi_y) = (0, 0);
        // SAFETY: the pointers are to live locals.
        let read = unsafe { GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi, &mut dpi_y) };
        let r = info.rcMonitor;
        Some(Self {
            area: ScreenRect {
                left: r.left,
                top: r.top,
                right: r.right,
                bottom: r.bottom,
            },
            dpi: if read.is_ok() && dpi > 0 { dpi } else { 96 },
        })
    }
}

// ------------------------------------------------------------------- window

struct Window(HWND);

impl Window {
    fn new() -> Result<Self> {
        let class = w!("RoamKeyDragImage");
        // SAFETY: `window_proc` stays loaded with this executable and has
        // the right signature; all strings are static. The window belongs
        // to this thread, which also destroys it.
        unsafe {
            let module = GetModuleHandleW(None)?;
            let registered = RegisterClassExW(&WNDCLASSEXW {
                cbSize: size_of::<WNDCLASSEXW>() as u32,
                lpfnWndProc: Some(window_proc),
                hInstance: module.into(),
                lpszClassName: class,
                ..Default::default()
            });
            if registered == 0 {
                return Err(Error::from_win32());
            }
            let window = Self(CreateWindowExW(
                WS_EX_LAYERED
                    | WS_EX_TRANSPARENT
                    | WS_EX_NOACTIVATE
                    | WS_EX_TOOLWINDOW
                    | WS_EX_TOPMOST,
                class,
                PCWSTR::null(),
                WS_POPUP,
                0,
                0,
                0,
                0,
                None,
                None,
                Some(module.into()),
                None,
            )?);
            SetLayeredWindowAttributes(window.0, COLORREF(0), OPACITY, LWA_ALPHA)?;
            Ok(window)
        }
    }

    fn reshape(&self, layout: &OverlayLayout) {
        // SAFETY: the window is alive. It takes over the region unless the
        // call fails.
        unsafe {
            let region = CreateRoundRectRgn(
                0,
                0,
                layout.width + 1,
                layout.height + 1,
                layout.radius,
                layout.radius,
            );
            if SetWindowRgn(self.0, Some(region), true) == 0 {
                drop(Owned::new(region));
            }
        }
    }

    fn invalidate(&self) {
        // SAFETY: the window is alive.
        let _ = unsafe { InvalidateRect(Some(self.0), None, false) };
    }

    /// Position and size in one step, so it never shows at the wrong scale
    /// when crossing monitors.
    fn place(&self, origin: (i32, i32), size: (i32, i32)) {
        // SAFETY: the window is alive.
        let _ = unsafe {
            SetWindowPos(
                self.0,
                Some(HWND_TOPMOST),
                origin.0,
                origin.1,
                size.0,
                size.1,
                SWP_NOACTIVATE | SWP_NOOWNERZORDER | SWP_SHOWWINDOW,
            )
        };
    }

    fn hide(&self) {
        // SAFETY: the window is alive.
        let _ = unsafe { ShowWindow(self.0, SW_HIDE) };
    }
}

impl Drop for Window {
    fn drop(&mut self) {
        // SAFETY: created by this thread; `Window` is neither Send nor Copy.
        if unsafe { DestroyWindow(self.0) }.is_err() {
            // An orphaned picture on the screen would be worse.
            terminate(super::EXIT_FAILED);
        }
    }
}

extern "system" fn window_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_NCHITTEST => LRESULT(HTTRANSPARENT as isize),
        WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
        // The loop in `run_preview` sizes the window itself.
        WM_DPICHANGED => LRESULT(0),
        WM_ERASEBKGND => LRESULT(1),
        WM_PAINT => {
            let mut paint = PAINTSTRUCT::default();
            // SAFETY: paired calls for the window being painted. The source
            // DC is owned by the borrowed surface.
            unsafe {
                let dc = BeginPaint(hwnd, &mut paint);
                SURFACE.with(|s| {
                    if let Ok(Some(surface)) = s.try_borrow().as_deref() {
                        let size = &surface.layout;
                        let from = Some(surface.dc.0);
                        let _ = BitBlt(dc, 0, 0, size.width, size.height, from, 0, 0, SRCCOPY);
                    }
                });
                let _ = EndPaint(hwnd, &paint);
            }
            LRESULT(0)
        }
        // SAFETY: the arguments of the window procedure, unchanged.
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}

// ------------------------------------------------------------------ picture

struct MemoryDc(HDC);

impl Drop for MemoryDc {
    fn drop(&mut self) {
        // SAFETY: created with CreateCompatibleDC and owned here.
        let _ = unsafe { DeleteDC(self.0) };
    }
}

struct ScreenDc(HDC);

impl Drop for ScreenDc {
    fn drop(&mut self) {
        // SAFETY: from GetDC(None) on this thread.
        unsafe { ReleaseDC(None, self.0) };
    }
}

/// An object selected into a DC. Must go before either of them.
struct Selected {
    dc: HDC,
    old: HGDIOBJ,
}

impl Selected {
    fn new(dc: HDC, object: HGDIOBJ) -> Self {
        // SAFETY: callers pass live objects and drop `Self` first.
        let old = unsafe { SelectObject(dc, object) };
        Self { dc, old }
    }
}

impl Drop for Selected {
    fn drop(&mut self) {
        // SAFETY: see `new`.
        unsafe { SelectObject(self.dc, self.old) };
    }
}

/// The finished picture. Fields are dropped in this order.
struct Surface {
    _selected: Selected,
    _bitmap: Owned<HBITMAP>,
    dc: MemoryDc,
    layout: OverlayLayout,
}

impl Surface {
    fn render(image: &DragPreview, dpi: u32) -> Result<Self> {
        let px = |v| scaled(v, dpi);
        // SAFETY: every handle is checked and owned as soon as it exists;
        // rectangles and text buffers are live locals.
        unsafe {
            let screen = ScreenDc(GetDC(None));
            if screen.0.is_invalid() {
                return Err(Error::from_win32());
            }
            let dc = MemoryDc(CreateCompatibleDC(Some(screen.0)));
            if dc.0.is_invalid() {
                return Err(Error::from_win32());
            }
            let label_font = font(px(12), false);
            let badge_font = font(px(10), true);
            let badge = badge_text(image.count);

            let (label, label_width) = {
                let _font = Selected::new(dc.0, (*label_font).into());
                let label =
                    middle_ellipsis(&image.name, px(OVERLAY_MAX_LABEL), |s| text_width(dc.0, s));
                let width = text_width(dc.0, &label);
                (label, width)
            };
            let badge_width = badge.as_ref().map_or(0, |text| {
                let _font = Selected::new(dc.0, (*badge_font).into());
                (text_width(dc.0, text) + px(6)).max(px(14))
            });
            let layout = overlay_layout(image.count, label_width, badge_width, dpi);

            let bitmap = CreateCompatibleBitmap(screen.0, layout.width, layout.height);
            if bitmap.is_invalid() {
                return Err(Error::from_win32());
            }
            let bitmap = Owned::new(bitmap);
            let selected = Selected::new(dc.0, (*bitmap).into());

            let all = RECT {
                left: 0,
                top: 0,
                right: layout.width,
                bottom: layout.height,
            };
            FillRect(dc.0, &all, GetSysColorBrush(COLOR_HIGHLIGHT));
            SetBkMode(dc.0, TRANSPARENT);

            if let Some(icon) = icon(&image.name, image.folder, layout.icon) {
                let size = layout.icon;
                let front = (layout.height - size - layout.step * (layout.layers - 1)) / 2;
                for layer in (0..layout.layers).rev() {
                    let offset = layout.step * layer;
                    let (x, y) = (layout.inset + offset, front + offset);
                    let _ = DrawIconEx(dc.0, x, y, *icon, size, size, 0, None, DI_NORMAL);
                }
            }

            SetTextColor(dc.0, COLORREF(GetSysColor(COLOR_HIGHLIGHTTEXT)));
            let label_area = RECT {
                left: layout.label_x,
                right: layout.width,
                ..all
            };
            draw_text(dc.0, *label_font, &label, label_area, DRAW_TEXT_FORMAT(0));

            if let Some(text) = badge {
                let area = RECT {
                    left: px(2),
                    top: px(2),
                    right: px(2) + badge_width,
                    bottom: px(2) + px(14),
                };
                let brush = Owned::new(CreateSolidBrush(BADGE_COLOR));
                {
                    let _brush = Selected::new(dc.0, (*brush).into());
                    let _pen = Selected::new(dc.0, GetStockObject(NULL_PEN));
                    // Without a pen the shape is one pixel short.
                    let (right, bottom) = (area.right + 1, area.bottom + 1);
                    let _ = RoundRect(dc.0, area.left, area.top, right, bottom, px(14), px(14));
                }
                SetTextColor(dc.0, WHITE);
                draw_text(dc.0, *badge_font, &text, area, DT_CENTER);
            }
            Ok(Self {
                _selected: selected,
                _bitmap: bitmap,
                dc,
                layout,
            })
        }
    }
}

/// Null if it cannot be created; the DC then keeps its default font.
fn font(height: i32, bold: bool) -> Owned<HFONT> {
    let weight = if bold { FW_BOLD } else { FW_NORMAL };
    // SAFETY: the face name is static; the font is owned by the caller.
    // Missing scripts come from font linking.
    unsafe {
        Owned::new(CreateFontW(
            -height,
            0,
            0,
            0,
            weight.0 as i32,
            0,
            0,
            0,
            DEFAULT_CHARSET,
            OUT_DEFAULT_PRECIS,
            CLIP_DEFAULT_PRECIS,
            CLEARTYPE_QUALITY,
            0,
            w!("Segoe UI"),
        ))
    }
}

fn text_width(dc: HDC, text: &str) -> i32 {
    let wide: Vec<u16> = text.encode_utf16().collect();
    let mut size = SIZE::default();
    // SAFETY: `size` is a live local.
    let _ = unsafe { GetTextExtentPoint32W(dc, &wide, &mut size) };
    size.cx
}

fn draw_text(dc: HDC, font: HFONT, text: &str, mut area: RECT, format: DRAW_TEXT_FORMAT) {
    let mut wide: Vec<u16> = text.encode_utf16().collect();
    let _font = Selected::new(dc, font.into());
    let format = format | DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX;
    // SAFETY: both buffers are live locals, and none of the flags makes the
    // function write to the text.
    unsafe { DrawTextW(dc, &mut wide, &mut area, format) };
}

/// The system icon for this kind of file. Nothing is opened: with
/// `USEFILEATTRIBUTES` only the extension counts.
fn icon(name: &str, folder: bool, size: i32) -> Option<Owned<HICON>> {
    let mut info = SHFILEINFOW::default();
    let attributes = if folder {
        FILE_ATTRIBUTE_DIRECTORY
    } else {
        FILE_ATTRIBUTE_NORMAL
    };
    let best = if size > 16 {
        SHGFI_LARGEICON
    } else {
        SHGFI_SMALLICON
    };
    // SAFETY: the string lives during the call, `info` is a live struct
    // passed with its size, and the returned icon is ours.
    unsafe {
        let found = SHGetFileInfoW(
            &HSTRING::from(icon_probe_name(name, folder)),
            attributes,
            Some(&mut info),
            size_of::<SHFILEINFOW>() as u32,
            SHGFI_ICON | SHGFI_USEFILEATTRIBUTES | best,
        );
        (found != 0 && !info.hIcon.is_invalid()).then(|| Owned::new(info.hIcon))
    }
}
