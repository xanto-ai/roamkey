//! Windows: the wallpaper path recorded by the system, preferring the
//! transcoded copy Windows keeps under `%APPDATA%` (blocking pool).

use std::{ffi::OsString, os::windows::ffi::OsStringExt, path::PathBuf};

use ::windows::Win32::UI::WindowsAndMessaging::{
    SPI_GETDESKWALLPAPER, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SystemParametersInfoW,
};

use super::{Decoder, Located, Unavailable, transcoded_wallpaper_path};

/// `MAX_PATH`-sized buffer is what `SPI_GETDESKWALLPAPER` documents; a
/// larger one does no harm.
const PATH_CHARS: usize = 1024;

pub(super) fn locate() -> Located {
    let mut buf = [0u16; PATH_CHARS];
    // SAFETY: `buf` is writable for `PATH_CHARS` UTF-16 units, the size
    // passed in `uiparam`.
    let ok = unsafe {
        SystemParametersInfoW(
            SPI_GETDESKWALLPAPER,
            PATH_CHARS as u32,
            Some(buf.as_mut_ptr().cast()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
    };
    if let Err(e) = ok {
        log::debug!("wallpaper: SPI_GETDESKWALLPAPER failed: {e}");
        return Located::None(Unavailable::LookupFailed);
    }
    let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    // An empty path means a solid colour desktop; a stale transcoded
    // copy may still exist then, so it must not be used.
    if len == 0 {
        return Located::None(Unavailable::NotSet);
    }
    let original = PathBuf::from(OsString::from_wide(&buf[..len]));
    let path = transcoded_wallpaper_path(std::env::var_os("APPDATA"))
        .filter(|p| p.is_file())
        .unwrap_or(original);
    Located::File {
        path,
        decoder: Decoder::Image,
    }
}
