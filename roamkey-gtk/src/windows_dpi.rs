//! GTK 4.24 的 Win32 后端将系统 DPI 整除 96，导致 150% 仍按 1 倍显示。

fn needs_system_scaling(gtk_minor: u32, dpi: u32, overridden: bool) -> bool {
    !overridden && gtk_minor <= 24 && dpi > 96 && !dpi.is_multiple_of(96)
}

#[cfg(windows)]
fn system_dpi() -> Option<u32> {
    use windows::Win32::UI::HiDpi::{
        DPI_AWARENESS_CONTEXT_SYSTEM_AWARE, GetDpiForSystem, SetThreadDpiAwarenessContext,
    };

    // GTK 尚未初始化，未感知 DPI 的线程直接查询只会得到 96。
    unsafe {
        let previous = SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_SYSTEM_AWARE);
        // -1 是有效的未感知上下文，只有 NULL 表示失败。
        if previous.0.is_null() {
            return None;
        }
        let dpi = GetDpiForSystem();
        if SetThreadDpiAwarenessContext(previous).0.is_null() {
            log::warn!("未能恢复 Windows 界面线程的 DPI 上下文");
            return None;
        }
        Some(dpi)
    }
}

#[cfg(windows)]
pub(super) fn prepare_display() -> Result<(), gtk::glib::BoolError> {
    const DISABLE_HIDPI: &str = "GDK_WIN32_DISABLE_HIDPI";
    let overridden = [
        DISABLE_HIDPI,
        "GDK_WIN32_PER_MONITOR_HIDPI",
        "GDK_SCALE",
        "GDK_DPI_SCALE",
    ]
    .iter()
    .any(|name| std::env::var_os(name).is_some());
    let Some(dpi) = system_dpi() else {
        log::warn!("无法读取 Windows 系统 DPI，沿用 GTK 默认缩放");
        return Ok(());
    };
    if !needs_system_scaling(gtk::minor_version(), dpi, overridden) {
        return Ok(());
    }

    // 只在 GTK 打开显示设备时交给 Windows 缩放，后续子进程不继承此开关。
    log::info!("Windows 系统 DPI 为 {dpi}，启用系统整窗缩放");
    std::env::set_var(DISABLE_HIDPI, "1");
    let result = gtk::init();
    std::env::remove_var(DISABLE_HIDPI);
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fractional_dpi_uses_windows_scaling() {
        for dpi in [120, 144, 168, 216, 240, 264] {
            assert!(needs_system_scaling(24, dpi, false), "{dpi}");
        }
    }

    #[test]
    fn native_scaling_and_explicit_overrides_are_preserved() {
        for dpi in [0, 96, 192, 288] {
            assert!(!needs_system_scaling(24, dpi, false), "{dpi}");
        }
        assert!(!needs_system_scaling(24, 144, true));
        assert!(!needs_system_scaling(26, 144, false));
    }

    #[cfg(windows)]
    #[test]
    fn reading_the_system_dpi_restores_the_thread_context() {
        use windows::Win32::UI::HiDpi::{
            AreDpiAwarenessContextsEqual, GetThreadDpiAwarenessContext,
        };

        let before = unsafe { GetThreadDpiAwarenessContext() };
        assert!(system_dpi().is_some_and(|dpi| dpi >= 96));
        let after = unsafe { GetThreadDpiAwarenessContext() };
        assert!(unsafe { AreDpiAwarenessContextsEqual(before, after) }.as_bool());
    }
}
