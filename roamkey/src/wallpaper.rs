//! This computer's desktop wallpaper, reduced in one decode to the 8×5
//! colour-block [`Thumb`] that goes into the LAN advertisement (research
//! R10, data-model E07) and to the [`Picture`] that connected hosts get
//! over the encrypted file channel (R16, E11).
//!
//! The service owns one [`WallpaperWatcher`] and calls
//! [`WallpaperWatcher::poll`] every [`POLL_INTERVAL`]. A poll looks up
//! where the wallpaper comes from, compares the source signature (path,
//! modification time and light or dark) with the previous one, and only
//! reads and decodes the file when it changed. Everything that touches the disk or
//! decodes runs on the blocking pool.
//!
//! Privacy (managed derivation T8): on macOS, opening a file in the
//! Desktop / Documents / Downloads folders, iCloud or another app's
//! container raises a system consent prompt. Such locations are refused
//! by path, *before* anything below them is opened or stat'ed, see
//! [`resolve_readable`].
//!
//! Linux-only parsing (GNOME `gsettings`, KDE config) is plain code
//! compiled everywhere except Windows and selected at run time
//! (contracts 9.6), so it is unit-tested on macOS and Linux hosts.

use std::{
    ffi::OsString,
    fs,
    io::{self, Read},
    path::{Component, Path, PathBuf},
    time::{Duration, SystemTime},
};

#[cfg(not(windows))]
use std::collections::BTreeMap;

use roamkey_ipc::{
    picture::{PICTURE_MAX_SIDE, Picture},
    thumb::Thumb,
};

#[cfg(target_os = "macos")]
mod macos;
#[cfg(windows)]
mod windows;

/// Test-only: use this image as the wallpaper (contracts L05).
pub(crate) const WALLPAPER_FILE_ENV: &str = "ROAMKEY_WALLPAPER_FILE";
/// Test-only: behave as if no wallpaper can be read (contracts L06).
pub(crate) const NO_WALLPAPER_ENV: &str = "ROAMKEY_NO_WALLPAPER";
/// Test-only: a file saying `light` or `dark`, read at every poll and used
/// in place of the system setting (contracts L12).
pub(crate) const TEST_APPEARANCE_ENV: &str = "ROAMKEY_TEST_APPEARANCE";

/// How often the service should call [`WallpaperWatcher::poll`] (R10).
pub(crate) const POLL_INTERVAL: Duration = Duration::from_secs(20);

/// Files larger than this are not read. The largest stock macOS
/// wallpaper is about 26 MB.
const MAX_FILE_BYTES: u64 = 64 << 20;
/// Per-side pixel limit for decoding.
const MAX_SIDE: u32 = 16_384;
/// Total pixel limit; a 6K×6K dynamic wallpaper is about 36 M pixels, a
/// 48-megapixel phone photo (8064×6048) slightly more than 48 M.
const MAX_PIXELS: u64 = 50_000_000;
/// Decoder allocation limit passed to `image`.
const MAX_DECODE_ALLOC: u64 = 256 << 20;
/// JPEG quality of the [`Picture`]; the lower ones only if the result is
/// over the size limit (a picture of pure noise).
const JPEG_QUALITIES: [u8; 3] = [80, 60, 35];
/// Symlink hops followed while resolving a path.
const MAX_SYMLINK_HOPS: usize = 32;
#[cfg(not(windows))]
/// Text files read on Linux (KDE config) and property lists read on macOS.
const MAX_TEXT_BYTES: u64 = 1 << 20;

/// This computer's wallpaper in the two sizes that leave this module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Wallpaper {
    /// Published to the whole network.
    pub(crate) thumb: Thumb,
    /// Private: only for hosts connected to this computer.
    pub(crate) picture: Picture,
}

/// Why no wallpaper is available. Logged; never sent anywhere.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Unavailable {
    /// `ROAMKEY_NO_WALLPAPER` is set.
    Disabled,
    /// No picture: solid colour desktop, empty setting, unknown desktop
    /// environment.
    NotSet,
    /// Video / aerial, slideshow, vector or WebP wallpaper.
    UnsupportedKind,
    /// Inside a folder whose access raises a consent prompt or pulls a
    /// cloud file (T8), or a location we cannot judge.
    Protected,
    /// macOS: the lookup was not made on the main thread.
    #[cfg(target_os = "macos")]
    NotMainThread,
    /// The system lookup failed.
    LookupFailed,
    /// File missing, not a regular file or unreadable.
    Unreadable,
    /// File or decoded image exceeds the limits above.
    TooLarge,
    /// Not a supported image or corrupt.
    DecodeFailed,
}

/// Which version of a wallpaper that has two is on the desktop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Appearance {
    Light,
    Dark,
}

/// Wallpaper source signature: when it is unchanged the file is not
/// decoded again (R10).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SourceSig {
    path: PathBuf,
    modified: Option<SystemTime>,
    /// Set where one file may hold both versions.
    appearance: Option<Appearance>,
}

/// Which decoder a located file goes through.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Decoder {
    /// `image` crate (JPEG, PNG, BMP): Windows, Linux and the L05 file
    /// unless that is an HEIC on macOS.
    Image,
    /// The system decoder (macOS, includes HEIC).
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    System,
}

/// Result of the platform lookup.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Located {
    File { path: PathBuf, decoder: Decoder },
    None(Unavailable),
}

/// Test overrides read once from the environment (contracts 8.1).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Overrides {
    file: Option<PathBuf>,
    disabled: bool,
    /// The file named by L12.
    appearance: Option<PathBuf>,
}

impl Overrides {
    fn from_env() -> Self {
        Self::from_values(
            std::env::var_os(WALLPAPER_FILE_ENV),
            std::env::var_os(NO_WALLPAPER_ENV),
            std::env::var_os(TEST_APPEARANCE_ENV),
        )
    }

    /// L05 wins over L06; empty values count as unset.
    fn from_values(
        file: Option<OsString>,
        disabled: Option<OsString>,
        appearance: Option<OsString>,
    ) -> Self {
        let path = |v: Option<OsString>| v.filter(|v| !v.is_empty()).map(PathBuf::from);
        let file = path(file);
        let disabled = file.is_none() && disabled.is_some_and(|v| !v.is_empty());
        Self {
            file,
            disabled,
            appearance: path(appearance),
        }
    }

    fn located(&self) -> Option<Located> {
        if let Some(path) = &self.file {
            let system = cfg!(target_os = "macos") && has_extension(path, &["heic", "heif"]);
            return Some(Located::File {
                path: path.clone(),
                decoder: if system {
                    Decoder::System
                } else {
                    Decoder::Image
                },
            });
        }
        self.disabled
            .then_some(Located::None(Unavailable::Disabled))
    }
}

/// Outcome of one check on the blocking pool.
#[derive(Debug)]
enum Check {
    /// Same signature as last time; nothing was decoded.
    Unchanged,
    Updated {
        sig: Option<SourceSig>,
        wallpaper: Result<Wallpaper, Unavailable>,
    },
}

/// Tracks this computer's wallpaper across polls.
#[derive(Debug, Default)]
pub(crate) struct WallpaperWatcher {
    overrides: Overrides,
    sig: Option<SourceSig>,
    wallpaper: Option<Wallpaper>,
    polled: bool,
}

impl WallpaperWatcher {
    /// Reads the test overrides (L05, L06, L12) once.
    pub(crate) fn new() -> Self {
        Self {
            overrides: Overrides::from_env(),
            ..Self::default()
        }
    }

    /// Check the wallpaper source. Returns `Some(new value)` on the first
    /// call and whenever the wallpaper changed (including to `None`),
    /// `None` otherwise.
    ///
    /// On macOS this must be awaited on the main thread (the service's
    /// `LocalSet` runs there): the screen lookup is AppKit main-thread
    /// API and runs synchronously before the blocking part. Elsewhere it
    /// may run on any runtime thread.
    pub(crate) async fn poll(&mut self) -> Option<Option<Wallpaper>> {
        let located = self.overrides.located().or_else(locate_on_caller_thread);
        let prev = self.sig.clone();
        let test_appearance = self.overrides.appearance.clone();
        let check = tokio::task::spawn_blocking(move || {
            let forced = test_appearance.as_deref().and_then(read_appearance);
            check_source(located, prev.as_ref(), forced)
        });
        let check = match check.await {
            Ok(check) => check,
            Err(e) => {
                log::warn!("wallpaper: check task failed: {e}");
                return None;
            }
        };
        let first = !self.polled;
        self.polled = true;
        match check {
            Check::Unchanged => first.then(|| self.wallpaper.clone()),
            Check::Updated { sig, wallpaper } => {
                let changed = first || wallpaper.as_ref().ok() != self.wallpaper.as_ref();
                match &wallpaper {
                    Ok(_) if !changed => log::debug!("wallpaper: read again, looks the same"),
                    Ok(w) => log::info!("wallpaper: updated, {:?}", w.picture),
                    Err(reason) => log::info!("wallpaper: not available ({reason:?})"),
                }
                self.sig = sig;
                let wallpaper = wallpaper.ok();
                self.wallpaper = wallpaper;
                changed.then(|| self.wallpaper.clone())
            }
        }
    }
}

/// The part of the lookup that must run on the caller's thread.
#[cfg(target_os = "macos")]
fn locate_on_caller_thread() -> Option<Located> {
    Some(macos::locate())
}

#[cfg(not(target_os = "macos"))]
fn locate_on_caller_thread() -> Option<Located> {
    None
}

/// The lookup that may block (runs on the blocking pool). `forced` replaces
/// the system's light or dark setting (L12).
fn locate_blocking(forced: Option<Appearance>) -> Located {
    #[cfg(windows)]
    {
        // Windows has no wallpapers with two versions.
        let _ = forced;
        windows::locate()
    }
    #[cfg(not(windows))]
    {
        if cfg!(target_os = "linux") {
            linux_locate(forced)
        } else {
            Located::None(Unavailable::LookupFailed)
        }
    }
}

/// The content of the L12 file; `None` if it is unusable. Blocking.
fn read_appearance(path: &Path) -> Option<Appearance> {
    let bytes = read_limited(path, 64).ok()?;
    match std::str::from_utf8(&bytes).ok()?.trim() {
        "light" => Some(Appearance::Light),
        "dark" => Some(Appearance::Dark),
        _ => None,
    }
}

/// Blocking: resolve, guard, compare the signature and decode if needed.
/// `forced` replaces the system's light or dark setting (L12).
fn check_source(
    located: Option<Located>,
    prev: Option<&SourceSig>,
    forced: Option<Appearance>,
) -> Check {
    let unavailable = |reason| Check::Updated {
        sig: None,
        wallpaper: Err(reason),
    };
    let (path, decoder) = match located.unwrap_or_else(|| locate_blocking(forced)) {
        Located::File { path, decoder } => (path, decoder),
        Located::None(reason) => return unavailable(reason),
    };
    log::debug!("wallpaper: source {}", path.display());
    #[cfg(target_os = "macos")]
    let appearance = (decoder == Decoder::System).then(|| macos::appearance_of(&path, forced));
    // Elsewhere the two versions are separate files.
    #[cfg(not(target_os = "macos"))]
    let appearance = None;
    #[cfg(target_os = "macos")]
    let path = if decoder == Decoder::System && macos::is_default_desktop(&path) {
        // Also what the system names when it cannot tell the real picture.
        match macos::default_desktop_source(path) {
            Ok(path) => path,
            Err(reason) => return unavailable(reason),
        }
    } else {
        path
    };
    let path = match guard(&path) {
        Ok(path) => path,
        Err(reason) => return unavailable(reason),
    };
    #[cfg(target_os = "macos")]
    let path = if has_extension(&path, &["madesktop"]) {
        // A pointer file; the picture it names goes through the guard too.
        match macos::madesktop_source(&path, appearance, guard) {
            Ok(target) => target,
            Err(reason) => return unavailable(reason),
        }
    } else {
        path
    };
    let sig = match signature(&path) {
        Ok(sig) => SourceSig { appearance, ..sig },
        Err(reason) => return unavailable(reason),
    };
    if prev == Some(&sig) {
        return Check::Unchanged;
    }
    let wallpaper =
        read_limited(&path, MAX_FILE_BYTES).and_then(|bytes| decode(&bytes, decoder, appearance));
    if let Err(reason) = &wallpaper {
        log::debug!("wallpaper: {} not usable: {reason:?}", path.display());
    }
    Check::Updated {
        sig: Some(sig),
        wallpaper,
    }
}

/// Kind check and (macOS) the privacy guard; returns the path to read.
fn guard(path: &Path) -> Result<PathBuf, Unavailable> {
    if let Some(reason) = unsupported_kind(path) {
        return Err(reason);
    }
    if !cfg!(target_os = "macos") {
        return Ok(path.to_path_buf());
    }
    let Some(home) = std::env::var_os("HOME").filter(|h| !h.is_empty()) else {
        return Err(Unavailable::Protected);
    };
    // The home folder itself is not protected, so resolving it is safe;
    // both spellings are checked (`HOME` may go through a symlink).
    let home = PathBuf::from(home);
    let real_home = fs::canonicalize(&home).unwrap_or_else(|_| home.clone());
    let resolved = resolve_readable(path, &[&home, &real_home], |p| fs::read_link(p).ok())
        .ok_or(Unavailable::Protected)?;
    // A symlink may have led to a different kind of file.
    match unsupported_kind(&resolved) {
        Some(reason) => Err(reason),
        None => Ok(resolved),
    }
}

/// `appearance`: which version to take from a file that has two.
#[cfg_attr(not(target_os = "macos"), allow(unused_variables))]
fn decode(
    bytes: &[u8],
    decoder: Decoder,
    appearance: Option<Appearance>,
) -> Result<Wallpaper, Unavailable> {
    let image = match decoder {
        Decoder::Image => decode_with_image(bytes, &Limits::DEFAULT)?,
        #[cfg(target_os = "macos")]
        Decoder::System => macos::decode(bytes, &Limits::DEFAULT, appearance)?,
        #[cfg(not(target_os = "macos"))]
        Decoder::System => return Err(Unavailable::DecodeFailed),
    };
    log::debug!("wallpaper: reduced to {}x{}", image.width, image.height);
    Ok(Wallpaper {
        thumb: Thumb::from_rgb(image.width, image.height, &image.rgb)
            .ok_or(Unavailable::DecodeFailed)?,
        picture: encode_picture(&image)?,
    })
}

fn encode_picture(image: &RgbImage) -> Result<Picture, Unavailable> {
    let (width, height) = (image.width as u32, image.height as u32);
    JPEG_QUALITIES
        .iter()
        .find_map(|quality| {
            let mut jpeg = Vec::new();
            image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, *quality)
                .encode(&image.rgb, width, height, image::ExtendedColorType::Rgb8)
                .ok()?;
            Picture::new(jpeg)
        })
        .ok_or(Unavailable::DecodeFailed)
}

/// The whole wallpaper, upright and at most [`PICTURE_MAX_SIDE`] pixels
/// on its longest side: row-major sRGB, 3 bytes per pixel.
struct RgbImage {
    width: usize,
    height: usize,
    rgb: Vec<u8>,
}

/// Decode-size limits.
#[derive(Debug, Clone, Copy)]
struct Limits {
    max_side: u32,
    max_pixels: u64,
    max_alloc: u64,
}

impl Limits {
    const DEFAULT: Limits = Limits {
        max_side: MAX_SIDE,
        max_pixels: MAX_PIXELS,
        max_alloc: MAX_DECODE_ALLOC,
    };

    fn check(&self, width: u64, height: u64) -> Result<(), Unavailable> {
        if width == 0 || height == 0 {
            return Err(Unavailable::DecodeFailed);
        }
        let side = u64::from(self.max_side);
        if width > side || height > side || width * height > self.max_pixels {
            return Err(Unavailable::TooLarge);
        }
        Ok(())
    }
}

/// JPEG, PNG or BMP via `image`; the format is sniffed from the content
/// (Windows' transcoded wallpaper has no extension). Wide-gamut colours are
/// taken as sRGB: such files are rare where this decoder is used.
fn decode_with_image(bytes: &[u8], limits: &Limits) -> Result<RgbImage, Unavailable> {
    use image::{ImageDecoder, ImageFormat};

    let mut reader = image::ImageReader::new(io::Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|_| Unavailable::DecodeFailed)?;
    match reader.format() {
        Some(ImageFormat::Jpeg | ImageFormat::Png | ImageFormat::Bmp) => {}
        Some(ImageFormat::WebP) => return Err(Unavailable::UnsupportedKind),
        _ => return Err(Unavailable::DecodeFailed),
    }
    let mut image_limits = image::Limits::default();
    image_limits.max_image_width = Some(limits.max_side);
    image_limits.max_image_height = Some(limits.max_side);
    image_limits.max_alloc = Some(limits.max_alloc);
    reader.limits(image_limits);
    let mut decoder = reader.into_decoder().map_err(map_image_error)?;
    let (width, height) = decoder.dimensions();
    limits.check(u64::from(width), u64::from(height))?;
    // Phone photos are often stored lying on their side with a note to turn
    // them; a damaged note is no reason to refuse the picture.
    let orientation = decoder
        .orientation()
        .unwrap_or(image::metadata::Orientation::NoTransforms);
    let mut image = shrink(image::DynamicImage::from_decoder(decoder).map_err(map_image_error)?);
    image.apply_orientation(orientation);
    let rgb = image.into_rgb8();
    Ok(RgbImage {
        width: rgb.width() as usize,
        height: rgb.height() as usize,
        rgb: rgb.into_raw(),
    })
}

/// Scale down to [`PICTURE_MAX_SIDE`]; smaller images are left alone.
fn shrink(image: image::DynamicImage) -> image::DynamicImage {
    const SIDE: u32 = PICTURE_MAX_SIDE;
    let longest = |image: &image::DynamicImage| image.width().max(image.height());
    let mut image = image;
    if longest(&image) > 2 * SIDE {
        // Cheap block averaging does the bulk of a large picture; it is too
        // coarse for the last step.
        image = image.thumbnail(2 * SIDE, 2 * SIDE);
    }
    if longest(&image) > SIDE {
        image = image.resize(SIDE, SIDE, image::imageops::FilterType::Triangle);
    }
    image
}

fn map_image_error(e: image::ImageError) -> Unavailable {
    match e {
        image::ImageError::Limits(_) => Unavailable::TooLarge,
        _ => Unavailable::DecodeFailed,
    }
}

/// Path plus modification time of the file that would be decoded.
fn signature(path: &Path) -> Result<SourceSig, Unavailable> {
    let meta = fs::metadata(path).map_err(|_| Unavailable::Unreadable)?;
    if !meta.is_file() {
        return Err(Unavailable::Unreadable);
    }
    Ok(SourceSig {
        path: path.to_path_buf(),
        modified: meta.modified().ok(),
        appearance: None,
    })
}

/// Read at most `max` bytes; larger files are refused.
fn read_limited(path: &Path, max: u64) -> Result<Vec<u8>, Unavailable> {
    let file = fs::File::open(path).map_err(|_| Unavailable::Unreadable)?;
    let len = file.metadata().map_err(|_| Unavailable::Unreadable)?.len();
    if len > max {
        return Err(Unavailable::TooLarge);
    }
    let mut bytes = Vec::with_capacity(len as usize);
    file.take(max + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| Unavailable::Unreadable)?;
    if bytes.len() as u64 > max {
        return Err(Unavailable::TooLarge);
    }
    Ok(bytes)
}

fn has_extension(path: &Path, list: &[&str]) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| list.iter().any(|x| e.eq_ignore_ascii_case(x)))
}

/// Wallpaper kinds that never yield a thumbnail: empty path, video /
/// aerial, slideshow description, vector image, WebP.
fn unsupported_kind(path: &Path) -> Option<Unavailable> {
    const VIDEO: &[&str] = &["mov", "mp4", "m4v", "avi", "mkv", "webm", "mpg", "mpeg"];
    const OTHER: &[&str] = &["xml", "svg", "svgz", "webp"];
    if path.as_os_str().is_empty() {
        return Some(Unavailable::NotSet);
    }
    (has_extension(path, VIDEO) || has_extension(path, OTHER))
        .then_some(Unavailable::UnsupportedKind)
}

// ---------------------------------------------------------------------
// Privacy guard (T8)
// ---------------------------------------------------------------------

/// Lowercased normal components of an absolute path after lexical `.`
/// and `..` handling; `None` for relative paths.
fn normalized_components(path: &Path) -> Option<Vec<String>> {
    let mut out: Vec<String> = Vec::new();
    let mut absolute = false;
    for component in path.components() {
        match component {
            Component::Prefix(_) | Component::RootDir => absolute = true,
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            Component::Normal(name) => out.push(name.to_string_lossy().to_lowercase()),
        }
    }
    absolute.then_some(out)
}

/// Folders (relative to a home directory) whose contents are never read.
const HOME_PROTECTED: &[&[&str]] = &[
    &["desktop"],
    &["documents"],
    &["downloads"],
    &["library", "mobile documents"],
    &["library", "cloudstorage"],
    &["library", "containers"],
    &["library", "group containers"],
];

/// Whether reading `path` could raise a macOS consent prompt or pull a
/// file from the cloud. `path` must be absolute; anything else is
/// treated as protected. Comparison ignores case and trailing slashes
/// (APFS is case-insensitive by default). Applies to `home` and to every
/// `/Users/<name>` home.
fn is_protected(path: &Path, home: &Path) -> bool {
    let Some(parts) = normalized_components(path) else {
        return true;
    };
    let Some(home) = normalized_components(home) else {
        return true;
    };
    let refs: Vec<&str> = parts.iter().map(String::as_str).collect();
    // Removable and network volumes have their own consent prompts.
    if matches!(refs.as_slice(), ["volumes", _, ..] | ["network", ..]) {
        return true;
    }
    if refs
        .iter()
        .any(|p| p.ends_with(".photoslibrary") || p.starts_with("icloud drive"))
    {
        return true;
    }
    let mut rests: Vec<&[&str]> = Vec::new();
    if !home.is_empty() && refs.len() > home.len() && refs[..home.len()] == home[..] {
        rests.push(&refs[home.len()..]);
    }
    if let ["users", _, rest @ ..] = refs.as_slice() {
        rests.push(rest);
    }
    rests
        .iter()
        .any(|rest| HOME_PROTECTED.iter().any(|dir| rest.starts_with(dir)))
}

/// Resolve `path` component by component, following symlinks with
/// `read_link`, and refuse (return `None`) as soon as any intermediate
/// or final location is protected. Nothing at or below a protected
/// location is ever passed to `read_link`, so the check never touches
/// those folders. `..` is applied to the resolved prefix, as the kernel
/// does. Every entry of `homes` is treated as the user's home.
fn resolve_readable(
    path: &Path,
    homes: &[&Path],
    mut read_link: impl FnMut(&Path) -> Option<PathBuf>,
) -> Option<PathBuf> {
    if !path.is_absolute() {
        return None;
    }
    let mut pending: Vec<OsString> = Vec::new();
    push_components(&mut pending, path);
    let mut resolved = root_of(path);
    let mut hops = 0;
    while let Some(name) = pending.pop() {
        if name == "." {
            continue;
        }
        if name == ".." {
            resolved.pop();
            continue;
        }
        let candidate = resolved.join(&name);
        if homes.iter().any(|home| is_protected(&candidate, home)) {
            return None;
        }
        match read_link(&candidate) {
            Some(target) => {
                hops += 1;
                if hops > MAX_SYMLINK_HOPS {
                    return None;
                }
                if target.is_absolute() {
                    resolved = root_of(&target);
                }
                push_components(&mut pending, &target);
            }
            None => resolved = candidate,
        }
    }
    (!homes.iter().any(|home| is_protected(&resolved, home))).then_some(resolved)
}

/// Push the components of `path` so that the first one is popped first.
fn push_components(stack: &mut Vec<OsString>, path: &Path) {
    let names: Vec<OsString> = path
        .components()
        .filter_map(|c| match c {
            Component::Normal(n) => Some(n.to_os_string()),
            Component::CurDir => Some(".".into()),
            Component::ParentDir => Some("..".into()),
            Component::Prefix(_) | Component::RootDir => None,
        })
        .collect();
    stack.extend(names.into_iter().rev());
}

/// The prefix and root of an absolute path (`/` or `C:\`).
fn root_of(path: &Path) -> PathBuf {
    path.components()
        .take_while(|c| matches!(c, Component::Prefix(_) | Component::RootDir))
        .collect()
}

// ---------------------------------------------------------------------
// Windows: plain helpers (the Win32 lookup is in `windows.rs`)
// ---------------------------------------------------------------------

/// Where Windows keeps its transcoded copy of the wallpaper, given
/// `%APPDATA%`. `None` when `APPDATA` is unset or empty.
#[cfg_attr(not(windows), allow(dead_code))]
fn transcoded_wallpaper_path(appdata: Option<OsString>) -> Option<PathBuf> {
    let appdata = PathBuf::from(appdata.filter(|v| !v.is_empty())?);
    Some(
        appdata
            .join("Microsoft")
            .join("Windows")
            .join("Themes")
            .join("TranscodedWallpaper"),
    )
}

// ---------------------------------------------------------------------
// Linux: parsing compiled on every non-Windows host, lookup only called
// on Linux
// ---------------------------------------------------------------------

#[cfg(not(windows))]
/// Parse one `gsettings get` string value (`'text'`, optionally typed as
/// `@s 'text'`). `None` for anything that is not a non-empty string.
fn parse_gsettings_string(output: &str) -> Option<String> {
    let text = output.trim();
    let text = text.strip_prefix("@s ").unwrap_or(text).trim();
    let quote = text.chars().next().filter(|c| *c == '\'' || *c == '"')?;
    let inner = text.strip_prefix(quote)?.strip_suffix(quote)?;
    let mut value = String::with_capacity(inner.len());
    let mut chars = inner.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            value.push(chars.next()?);
        } else {
            value.push(c);
        }
    }
    (!value.is_empty()).then_some(value)
}

#[cfg(not(windows))]
/// GNOME uses `picture-uri-dark` when the colour scheme prefers dark and
/// that key is set; otherwise `picture-uri`.
fn choose_gnome_uri(
    light: Option<String>,
    dark: Option<String>,
    color_scheme: Option<&str>,
) -> Option<String> {
    let prefers_dark = color_scheme == Some("prefer-dark");
    if prefers_dark {
        if let Some(dark) = dark.filter(|d| !d.is_empty()) {
            return Some(dark);
        }
    }
    light.filter(|l| !l.is_empty())
}

#[cfg(not(windows))]
/// `picture-options` of `'none'` means a solid colour desktop.
fn gnome_shows_picture(picture_options: Option<&str>) -> bool {
    picture_options != Some("none")
}

#[cfg(not(windows))]
/// A `file://` URI (percent-decoded) or an absolute path. Other schemes
/// and relative paths yield `None`.
fn path_from_uri(uri: &str) -> Option<PathBuf> {
    let uri = uri.trim();
    if uri.starts_with('/') {
        return Some(PathBuf::from(uri));
    }
    let rest = uri.strip_prefix("file://")?;
    let rest = rest.strip_prefix("localhost").unwrap_or(rest);
    if !rest.starts_with('/') {
        return None;
    }
    let bytes = rest.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            let hex = std::str::from_utf8(bytes.get(i + 1..i + 3)?).ok()?;
            out.push(u8::from_str_radix(hex, 16).ok()?);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok().map(PathBuf::from)
}

#[cfg(not(windows))]
/// The picture KDE Plasma shows on the primary screen's desktop.
#[derive(Debug, Clone, PartialEq, Eq)]
enum KdeWallpaper {
    /// `Image=` of the `org.kde.image` plugin, as written (URI or path).
    Image(String),
    /// Another wallpaper plugin (slideshow, colour, …).
    Unsupported,
    /// No desktop containment or no image configured.
    NotSet,
}

#[cfg(not(windows))]
/// Parse `plasma-org.kde.plasma.desktop-appletsrc`: among desktop
/// containments (those with `wallpaperplugin`), take the one on the
/// lowest screen number; read its `org.kde.image` setting.
fn parse_kde_appletsrc(text: &str) -> KdeWallpaper {
    let mut sections: BTreeMap<String, BTreeMap<String, String>> = BTreeMap::new();
    let mut current: Option<String> = None;
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
            continue;
        }
        if line.starts_with('[') {
            current = Some(line.to_string());
            sections.entry(line.to_string()).or_default();
            continue;
        }
        let (Some(section), Some((key, value))) = (&current, line.split_once('=')) else {
            continue;
        };
        sections
            .entry(section.clone())
            .or_default()
            .insert(key.trim().to_string(), value.trim().to_string());
    }
    let mut best: Option<(i64, &str, &str)> = None;
    for (name, keys) in &sections {
        let Some(id) = name
            .strip_prefix("[Containments][")
            .and_then(|s| s.strip_suffix(']'))
            .filter(|id| !id.contains('['))
        else {
            continue;
        };
        let Some(plugin) = keys.get("wallpaperplugin") else {
            continue;
        };
        let screen = keys
            .get("lastScreen")
            .or_else(|| keys.get("screen"))
            .and_then(|s| s.parse::<i64>().ok())
            .filter(|s| *s >= 0)
            .unwrap_or(i64::MAX);
        if best.is_none_or(|(s, _, _)| screen < s) {
            best = Some((screen, id, plugin));
        }
    }
    let Some((_, id, plugin)) = best else {
        return KdeWallpaper::NotSet;
    };
    if plugin != "org.kde.image" {
        return KdeWallpaper::Unsupported;
    }
    let key = format!("[Containments][{id}][Wallpaper][org.kde.image][General]");
    match sections.get(&key).and_then(|k| k.get("Image")) {
        Some(image) if !image.is_empty() => KdeWallpaper::Image(image.clone()),
        _ => KdeWallpaper::NotSet,
    }
}

#[cfg(not(windows))]
/// In a KDE wallpaper package (`contents/images/<W>x<H>.<ext>`), the
/// raster file with the largest area.
fn pick_kde_package_image(names: &[String]) -> Option<String> {
    names
        .iter()
        .filter_map(|name| {
            let (stem, ext) = name.rsplit_once('.')?;
            if !["jpg", "jpeg", "png"]
                .iter()
                .any(|e| ext.eq_ignore_ascii_case(e))
            {
                return None;
            }
            let (w, h) = stem.split_once('x')?;
            let area = w.parse::<u64>().ok()? * h.parse::<u64>().ok()?;
            Some((area, name))
        })
        .max_by_key(|(area, _)| *area)
        .map(|(_, name)| name.clone())
}

#[cfg(not(windows))]
/// The picture to use from the KDE wallpaper package `dir`: for a dark
/// desktop one of `contents/images_dark` if there is any.
fn kde_package_image(dir: &Path, appearance: Appearance) -> Result<PathBuf, Unavailable> {
    let pick = |folder: &str| {
        let folder = dir.join("contents").join(folder);
        let names: Vec<String> = fs::read_dir(&folder)
            .map_err(|_| Unavailable::Unreadable)?
            .filter_map(|e| e.ok()?.file_name().into_string().ok())
            .collect();
        pick_kde_package_image(&names)
            .map(|name| folder.join(name))
            .ok_or(Unavailable::UnsupportedKind)
    };
    match appearance {
        Appearance::Dark => pick("images_dark").or_else(|_| pick("images")),
        Appearance::Light => pick("images"),
    }
}

#[cfg(not(windows))]
/// Split off what recent versions of Plasma append to `Image=` for a
/// package with two versions: `#light` or `#dark` for a fixed choice,
/// `#day-night` for a change by time of day (treated as no choice).
fn split_kde_variant(image: &str) -> (&str, Option<Appearance>) {
    match image.rsplit_once('#') {
        Some((image, "light")) => (image, Some(Appearance::Light)),
        Some((image, "dark")) => (image, Some(Appearance::Dark)),
        Some((image, "day-night")) => (image, None),
        _ => (image, None),
    }
}

#[cfg(not(windows))]
/// Whether the colours in `kdeglobals` are dark, judged as Plasma does for
/// wallpapers: the grey value (`qGray`) of the window background is below
/// 192 (plasma-workspace, `wallpapers/image/plugin/utils/mediaproxy.cpp`,
/// `MediaProxy::isDarkColorScheme`; the same in 5.27, 6.5 and master).
/// Without colours in the file Plasma's own default applies, a light one.
fn kde_appearance(kdeglobals: &str) -> Appearance {
    let mut in_window_colours = false;
    let mut background = None;
    for line in kdeglobals.lines().map(str::trim) {
        if line.starts_with('[') {
            in_window_colours = line == "[Colors:Window]";
        } else if let (true, Some((key, value))) = (in_window_colours, line.split_once('=')) {
            if key.trim() == "BackgroundNormal" {
                background = Some(value);
            }
        }
    }
    let rgb: Vec<u32> = background
        .unwrap_or_default()
        .split(',')
        .map_while(|v| v.trim().parse::<u8>().ok())
        .map(u32::from)
        .collect();
    match rgb[..] {
        [r, g, b, ..] if (r * 11 + g * 16 + b * 5) / 32 < 192 => Appearance::Dark,
        _ => Appearance::Light,
    }
}

#[cfg(not(windows))]
/// Linux lookup: KDE Plasma by config file, otherwise GNOME settings.
/// `forced` replaces KDE's light or dark setting (L12).
fn linux_locate(forced: Option<Appearance>) -> Located {
    let desktop = std::env::var("XDG_CURRENT_DESKTOP")
        .unwrap_or_default()
        .to_ascii_lowercase();
    let path = if desktop.contains("kde") {
        kde_locate(forced)
    } else {
        gnome_locate()
    };
    match path {
        Ok(path) => Located::File {
            path,
            decoder: Decoder::Image,
        },
        Err(reason) => Located::None(reason),
    }
}

#[cfg(not(windows))]
fn gsettings(schema: &str, key: &str) -> Option<String> {
    let out = std::process::Command::new("gsettings")
        .args(["get", schema, key])
        .output()
        .map_err(|e| log::debug!("wallpaper: gsettings failed: {e}"))
        .ok()?;
    if !out.status.success() {
        return None;
    }
    parse_gsettings_string(&String::from_utf8_lossy(&out.stdout))
}

#[cfg(not(windows))]
fn gnome_locate() -> Result<PathBuf, Unavailable> {
    const BG: &str = "org.gnome.desktop.background";
    if !gnome_shows_picture(gsettings(BG, "picture-options").as_deref()) {
        return Err(Unavailable::NotSet);
    }
    let scheme = gsettings("org.gnome.desktop.interface", "color-scheme");
    let uri = choose_gnome_uri(
        gsettings(BG, "picture-uri"),
        gsettings(BG, "picture-uri-dark"),
        scheme.as_deref(),
    )
    .ok_or(Unavailable::NotSet)?;
    path_from_uri(&uri).ok_or(Unavailable::UnsupportedKind)
}

#[cfg(not(windows))]
fn kde_locate(forced: Option<Appearance>) -> Result<PathBuf, Unavailable> {
    let config = std::env::var_os("XDG_CONFIG_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .ok_or(Unavailable::LookupFailed)?;
    kde_locate_in(&config, forced)
}

#[cfg(not(windows))]
/// [`kde_locate`] with the folder of the configuration files.
fn kde_locate_in(config: &Path, forced: Option<Appearance>) -> Result<PathBuf, Unavailable> {
    let bytes = read_limited(
        &config.join("plasma-org.kde.plasma.desktop-appletsrc"),
        MAX_TEXT_BYTES,
    )?;
    let image = match parse_kde_appletsrc(&String::from_utf8_lossy(&bytes)) {
        KdeWallpaper::Image(image) => image,
        KdeWallpaper::Unsupported => return Err(Unavailable::UnsupportedKind),
        KdeWallpaper::NotSet => return Err(Unavailable::NotSet),
    };
    let (image, fixed) = split_kde_variant(&image);
    let path = path_from_uri(image).ok_or(Unavailable::UnsupportedKind)?;
    if !path.is_dir() {
        return Ok(path);
    }
    let appearance = fixed.or(forced).unwrap_or_else(|| {
        read_limited(&config.join("kdeglobals"), MAX_TEXT_BYTES)
            .map_or(Appearance::Light, |bytes| {
                kde_appearance(&String::from_utf8_lossy(&bytes))
            })
    });
    kde_package_image(&path, appearance)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};

    /// A scratch directory under the system temp dir, removed on drop.
    struct Scratch(PathBuf);

    impl Scratch {
        fn new(tag: &str) -> Self {
            static N: AtomicU32 = AtomicU32::new(0);
            let dir = std::env::temp_dir().join(format!(
                "roamkey-wallpaper-{tag}-{}-{}",
                std::process::id(),
                N.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn decode(bytes: &[u8], decoder: Decoder) -> Result<Wallpaper, Unavailable> {
        super::decode(bytes, decoder, None)
    }

    fn pixels(w: u32, h: u32) -> Vec<u8> {
        let mut rgb = Vec::with_capacity((w * h * 3) as usize);
        for y in 0..h {
            for x in 0..w {
                rgb.extend_from_slice(&[(x * 7) as u8, (y * 11) as u8, ((x + y) * 3) as u8]);
            }
        }
        rgb
    }

    fn encode(w: u32, h: u32, format: image::ImageFormat) -> Vec<u8> {
        let img = image::RgbImage::from_raw(w, h, pixels(w, h)).unwrap();
        let mut out = io::Cursor::new(Vec::new());
        img.write_to(&mut out, format).unwrap();
        out.into_inner()
    }

    /// A JPEG of `w`×`h` pixels stored red on the left and blue on the
    /// right, with a note that it is to be shown with EXIF `orientation`.
    pub(super) fn sideways_jpeg(w: u32, h: u32, orientation: u8) -> Vec<u8> {
        let img = image::RgbImage::from_fn(w, h, |x, _| {
            image::Rgb(if x < w / 2 {
                [220, 20, 20]
            } else {
                [20, 20, 220]
            })
        });
        let mut out = io::Cursor::new(Vec::new());
        img.write_to(&mut out, image::ImageFormat::Jpeg).unwrap();
        let mut jpeg = out.into_inner();
        // One-entry TIFF directory: tag 0x0112 (orientation), type SHORT.
        let mut exif = b"Exif\0\0MM\0\x2a\0\0\0\x08\0\x01\x01\x12\0\x03\0\0\0\x01\0".to_vec();
        exif.extend([orientation, 0, 0, 0, 0, 0, 0]);
        let mut segment = vec![0xff, 0xe1];
        segment.extend((exif.len() as u16 + 2).to_be_bytes());
        segment.extend(exif);
        jpeg.splice(2..2, segment);
        jpeg
    }

    /// The mean colour of the top and of the bottom half.
    pub(super) fn halves(image: &RgbImage) -> [[u32; 3]; 2] {
        let half = image.width * (image.height / 2) * 3;
        let mean = |rgb: &[u8]| {
            let n = rgb.len() as u32 / 3;
            [0, 1, 2].map(|c| {
                rgb.iter()
                    .skip(c)
                    .step_by(3)
                    .map(|v| u32::from(*v))
                    .sum::<u32>()
                    / n
            })
        };
        [
            mean(&image.rgb[..half]),
            mean(&image.rgb[image.rgb.len() - half..]),
        ]
    }

    fn home() -> &'static Path {
        Path::new("/Users/alice")
    }

    fn protected(p: &str) -> bool {
        is_protected(Path::new(p), home())
    }

    // --- privacy guard -------------------------------------------------

    #[test]
    fn protected_home_folders_and_subfolders_are_refused() {
        for p in [
            "/Users/alice/Desktop",
            "/Users/alice/Desktop/a.jpg",
            "/Users/alice/Documents/pics/deep/a.png",
            "/Users/alice/Downloads/a.heic",
        ] {
            assert!(protected(p), "{p}");
        }
    }

    #[test]
    fn icloud_and_cloud_locations_are_refused() {
        for p in [
            "/Users/alice/Library/Mobile Documents/com~apple~CloudDocs/a.jpg",
            "/Users/alice/Library/CloudStorage/OneDrive/a.jpg",
            "/Users/alice/Library/Containers/com.example/Data/a.jpg",
            "/Users/alice/Library/Group Containers/x/a.jpg",
            "/Users/alice/Pictures/Photos Library.photoslibrary/originals/a.jpg",
            "/Users/alice/iCloud Drive (Archive)/a.jpg",
            "/Volumes/USB/a.jpg",
            "/Network/Servers/a.jpg",
        ] {
            assert!(protected(p), "{p}");
        }
    }

    #[test]
    fn case_and_trailing_slash_do_not_bypass_the_guard() {
        for p in [
            "/users/ALICE/desktop/a.jpg",
            "/Users/alice/DOWNLOADS/",
            "/Users/alice/Documents/",
            "/Users/alice//Desktop//a.jpg",
            "/Users/alice/./Desktop/a.jpg",
        ] {
            assert!(protected(p), "{p}");
        }
        assert!(is_protected(
            Path::new("/Users/alice/desktop/a.jpg"),
            Path::new("/Users/Alice/")
        ));
    }

    #[test]
    fn dot_dot_is_normalized_before_judging() {
        assert!(protected("/Users/alice/Pictures/../Desktop/a.jpg"));
        assert!(protected("/Library/../Users/alice/Documents/a.jpg"));
        assert!(!protected("/Users/alice/Desktop/../Pictures/a.jpg"));
    }

    #[test]
    fn ordinary_locations_are_readable() {
        for p in [
            "/System/Library/Desktop Pictures/Sonoma.heic",
            "/Library/Desktop Pictures/a.jpg",
            "/Users/alice/Pictures/a.jpg",
            "/Users/alice/Library/Application Support/com.apple.wallpaper/a.heic",
            "/Users/Shared/a.jpg",
            "/Volumes",
        ] {
            assert!(!protected(p), "{p}");
        }
    }

    #[test]
    fn relative_or_rootless_paths_are_refused() {
        assert!(protected("Pictures/a.jpg"));
        assert!(protected(""));
        assert!(is_protected(Path::new("/a.jpg"), Path::new("relative")));
    }

    // The guard only runs on macOS, and these paths are not absolute on Windows.
    #[cfg(unix)]
    #[test]
    fn symlink_into_protected_folder_is_refused_without_reading_it() {
        let links: BTreeMap<PathBuf, PathBuf> = [
            ("/Users/alice/Pictures/wall.jpg", "../Desktop/x.jpg"),
            (
                "/Users/alice/Pictures/abs.jpg",
                "/Users/alice/Downloads/x.jpg",
            ),
            (
                "/Users/alice/Pictures/ok.jpg",
                "/Library/Desktop Pictures/x.jpg",
            ),
            ("/Users/alice/Pictures/dir", "/Users/alice/Documents"),
            ("/Users/alice/Pictures/loop", "/Users/alice/Pictures/loop"),
        ]
        .into_iter()
        .map(|(a, b)| (PathBuf::from(a), PathBuf::from(b)))
        .collect();
        let mut asked = Vec::new();
        let mut resolve = |p: &str| {
            resolve_readable(Path::new(p), &[home()], |q| {
                asked.push(q.to_path_buf());
                links.get(q).cloned()
            })
        };
        assert_eq!(resolve("/Users/alice/Pictures/wall.jpg"), None);
        assert_eq!(resolve("/Users/alice/Pictures/abs.jpg"), None);
        assert_eq!(resolve("/Users/alice/Pictures/dir/a.jpg"), None);
        assert_eq!(resolve("/Users/alice/Pictures/loop"), None);
        assert_eq!(
            resolve("/Users/alice/Pictures/ok.jpg"),
            Some(PathBuf::from("/Library/Desktop Pictures/x.jpg"))
        );
        assert_eq!(
            resolve("/Users/alice/Pictures/./sub/../a.jpg"),
            Some(PathBuf::from("/Users/alice/Pictures/a.jpg"))
        );
        assert_eq!(resolve("relative/a.jpg"), None);
        for q in &asked {
            assert!(!is_protected(q, home()), "probed {}", q.display());
        }
    }

    #[cfg(unix)]
    #[test]
    fn real_symlink_into_protected_folder_is_refused() {
        let s = Scratch::new("link");
        let home = s.0.join("home");
        fs::create_dir_all(home.join("Desktop")).unwrap();
        fs::create_dir_all(home.join("Pictures")).unwrap();
        fs::write(home.join("Desktop/a.png"), b"x").unwrap();
        fs::write(home.join("Pictures/b.png"), b"x").unwrap();
        std::os::unix::fs::symlink(home.join("Desktop/a.png"), home.join("Pictures/a.png"))
            .unwrap();
        let real_home = fs::canonicalize(&home).unwrap();
        let homes = [home.as_path(), real_home.as_path()];
        let read = |p: &Path| fs::read_link(p).ok();
        assert_eq!(
            resolve_readable(&home.join("Pictures/a.png"), &homes, read),
            None
        );
        let ok = resolve_readable(&home.join("Pictures/b.png"), &homes, read).unwrap();
        assert_eq!(ok.file_name().unwrap(), "b.png");
    }

    // --- kinds ---------------------------------------------------------

    #[test]
    fn video_slideshow_vector_webp_and_empty_are_unavailable() {
        for p in [
            "/a/b.mov",
            "/a/b.MP4",
            "/a/slides.xml",
            "/a/b.svg",
            "/a/b.svgz",
            "/a/b.webp",
        ] {
            assert_eq!(
                unsupported_kind(Path::new(p)),
                Some(Unavailable::UnsupportedKind),
                "{p}"
            );
        }
        assert_eq!(unsupported_kind(Path::new("")), Some(Unavailable::NotSet));
        assert_eq!(unsupported_kind(Path::new("/a/b.heic")), None);
        assert_eq!(unsupported_kind(Path::new("/a/TranscodedWallpaper")), None);
        assert_eq!(
            check_source(
                Some(Located::File {
                    path: PathBuf::new(),
                    decoder: Decoder::Image
                }),
                None,
                None
            )
            .thumb_result(),
            Some(Err(Unavailable::NotSet))
        );
    }

    #[test]
    fn webp_content_is_unavailable() {
        let mut webp = b"RIFF\x24\0\0\0WEBPVP8 ".to_vec();
        webp.resize(64, 0);
        assert_eq!(
            decode_with_image(&webp, &Limits::DEFAULT).err(),
            Some(Unavailable::UnsupportedKind)
        );
    }

    // --- decoding ------------------------------------------------------

    #[test]
    fn png_and_bmp_decode_to_the_exact_thumb() {
        let expected = Thumb::from_rgb(40, 25, &pixels(40, 25)).unwrap();
        for format in [image::ImageFormat::Png, image::ImageFormat::Bmp] {
            let bytes = encode(40, 25, format);
            assert_eq!(
                decode(&bytes, Decoder::Image).map(|w| w.thumb),
                Ok(expected.clone()),
                "{format:?}"
            );
        }
    }

    #[test]
    fn jpeg_decodes_to_a_close_thumb() {
        let expected = Thumb::from_rgb(64, 40, &pixels(64, 40)).unwrap();
        let jpeg = encode(64, 40, image::ImageFormat::Jpeg);
        let got = decode(&jpeg, Decoder::Image).unwrap().thumb;
        for (a, b) in got.rgb().iter().zip(expected.rgb()) {
            assert!(a.abs_diff(*b) <= 12, "{a} vs {b}");
        }
    }

    #[test]
    fn corrupt_or_tiny_images_are_unavailable_without_panicking() {
        assert_eq!(
            decode(b"", Decoder::Image).err(),
            Some(Unavailable::DecodeFailed)
        );
        assert_eq!(
            decode(b"not an image", Decoder::Image).err(),
            Some(Unavailable::DecodeFailed)
        );
        let mut png = encode(40, 25, image::ImageFormat::Png);
        png.truncate(png.len() / 2);
        assert_eq!(
            decode(&png, Decoder::Image).err(),
            Some(Unavailable::DecodeFailed)
        );
        // Smaller than 8×5: `Thumb::from_rgb` refuses it.
        let small = encode(4, 4, image::ImageFormat::Png);
        assert_eq!(
            decode(&small, Decoder::Image).err(),
            Some(Unavailable::DecodeFailed)
        );
    }

    #[test]
    fn pictures_are_reduced_to_the_limit_in_proportion_and_never_enlarged() {
        let max = PICTURE_MAX_SIDE as usize;
        for ((w, h), expected) in [
            ((3840, 2160), (max, 360)),
            ((700, 1400), (320, max)),
            ((800, 600), (max, 480)),
            ((640, 400), (640, 400)),
            ((100, 60), (100, 60)),
        ] {
            let bytes = encode(w, h, image::ImageFormat::Bmp);
            let small = decode_with_image(&bytes, &Limits::DEFAULT).unwrap();
            assert_eq!((small.width, small.height), expected, "{w}x{h}");
            assert_eq!(small.rgb.len(), small.width * small.height * 3);

            let picture = decode(&bytes, Decoder::Image).unwrap().picture;
            let back =
                image::load_from_memory_with_format(picture.jpeg(), image::ImageFormat::Jpeg)
                    .unwrap();
            let size = (back.width() as usize, back.height() as usize);
            assert_eq!(size, expected, "{w}x{h}");
        }
    }

    #[test]
    fn photos_with_a_rotation_note_are_turned_upright() {
        // 6: turn by 90° clockwise, the stored left edge is the top.
        let up = decode_with_image(&sideways_jpeg(1600, 800, 6), &Limits::DEFAULT).unwrap();
        assert_eq!((up.width, up.height), (320, 640));
        let [top, bottom] = halves(&up);
        assert!(top[0] > 200 && top[2] < 50, "{top:?}");
        assert!(bottom[2] > 200 && bottom[0] < 50, "{bottom:?}");
        // 8: the other way round.
        let up = decode_with_image(&sideways_jpeg(64, 32, 8), &Limits::DEFAULT).unwrap();
        assert_eq!((up.width, up.height), (32, 64));
        let [top, _] = halves(&up);
        assert!(top[2] > 200 && top[0] < 50, "{top:?}");
        // The colour blocks follow: 1 means "as stored".
        let turned = decode(&sideways_jpeg(64, 32, 6), Decoder::Image).unwrap();
        let stored = decode(&sideways_jpeg(64, 32, 1), Decoder::Image).unwrap();
        assert_ne!(turned.thumb, stored.thumb);
    }

    /// Noise compresses worst.
    #[test]
    fn a_picture_of_noise_stays_within_the_size_limit() {
        let side = PICTURE_MAX_SIDE as usize;
        let mut state = 1u32;
        let rgb = (0..side * side * 3)
            .map(|_| {
                state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                (state >> 24) as u8
            })
            .collect();
        let image = RgbImage {
            width: side,
            height: side,
            rgb,
        };
        let picture = encode_picture(&image).unwrap();
        assert!(picture.jpeg().len() <= roamkey_ipc::picture::PICTURE_MAX_BYTES);
    }

    #[test]
    fn sixteen_bit_grey_and_transparent_images_decode() {
        let mut out = io::Cursor::new(Vec::new());
        image::ImageBuffer::<image::Luma<u16>, _>::from_fn(900, 30, |x, _| {
            image::Luma([x as u16 * 72])
        })
        .write_to(&mut out, image::ImageFormat::Png)
        .unwrap();
        let grey = decode_with_image(out.get_ref(), &Limits::DEFAULT).unwrap();
        assert_eq!((grey.width, grey.height), (640, 21));
        assert!(grey.rgb.chunks(3).all(|p| p[0] == p[1] && p[1] == p[2]));

        let mut out = io::Cursor::new(Vec::new());
        image::RgbaImage::from_pixel(20, 10, image::Rgba([10, 200, 30, 128]))
            .write_to(&mut out, image::ImageFormat::Png)
            .unwrap();
        assert!(decode(out.get_ref(), Decoder::Image).is_ok());
    }

    #[test]
    fn oversized_images_are_refused() {
        let bytes = encode(40, 25, image::ImageFormat::Png);
        let side = Limits {
            max_side: 30,
            ..Limits::DEFAULT
        };
        assert_eq!(
            decode_with_image(&bytes, &side).err(),
            Some(Unavailable::TooLarge)
        );
        let pixels = Limits {
            max_pixels: 999,
            ..Limits::DEFAULT
        };
        assert_eq!(
            decode_with_image(&bytes, &pixels).err(),
            Some(Unavailable::TooLarge)
        );
        assert!(decode_with_image(&bytes, &Limits::DEFAULT).is_ok());
        assert!(Limits::DEFAULT.check(8064, 6048).is_ok(), "D16");
        assert!(Limits::DEFAULT.check(8192, 8192).is_err());
    }

    #[test]
    fn oversized_files_are_not_read() {
        let s = Scratch::new("size");
        let path = s.0.join("big.bin");
        fs::write(&path, vec![0u8; 100]).unwrap();
        assert_eq!(read_limited(&path, 99).err(), Some(Unavailable::TooLarge));
        assert_eq!(read_limited(&path, 100).unwrap().len(), 100);
        assert_eq!(
            read_limited(&s.0.join("missing"), 100).err(),
            Some(Unavailable::Unreadable)
        );
        assert_eq!(signature(&s.0).err(), Some(Unavailable::Unreadable));
    }

    // --- signature and watcher -----------------------------------------

    impl Check {
        fn thumb_result(&self) -> Option<Result<Thumb, Unavailable>> {
            match self {
                Check::Unchanged => None,
                Check::Updated { wallpaper, .. } => Some(wallpaper.clone().map(|w| w.thumb)),
            }
        }
    }

    fn watcher_for(path: &Path) -> WallpaperWatcher {
        WallpaperWatcher {
            overrides: Overrides {
                file: Some(path.to_path_buf()),
                ..Overrides::default()
            },
            ..WallpaperWatcher::default()
        }
    }

    #[tokio::test]
    async fn unchanged_signature_skips_decoding() {
        let s = Scratch::new("sig");
        let path = s.0.join("wall.png");
        fs::write(&path, encode(40, 25, image::ImageFormat::Png)).unwrap();
        let mtime = fs::metadata(&path).unwrap().modified().unwrap();

        let mut w = watcher_for(&path);
        let first = w.poll().await.expect("first poll reports");
        assert!(first.is_some());
        assert_eq!(w.poll().await, None);

        // New bytes but the same mtime: not decoded, old thumb kept.
        fs::write(&path, b"garbage").unwrap();
        fs::File::options()
            .write(true)
            .open(&path)
            .unwrap()
            .set_modified(mtime)
            .unwrap();
        assert_eq!(w.poll().await, None);
        assert_eq!(w.wallpaper.as_ref(), first.as_ref());

        // A new mtime means "wallpaper changed": decoded again.
        let later = mtime + Duration::from_secs(5);
        fs::File::options()
            .write(true)
            .open(&path)
            .unwrap()
            .set_modified(later)
            .unwrap();
        assert_eq!(w.poll().await, Some(None));
        assert_eq!(w.wallpaper.as_ref(), None);

        fs::write(&path, encode(48, 30, image::ImageFormat::Bmp)).unwrap();
        let again = later + Duration::from_secs(5);
        fs::File::options()
            .write(true)
            .open(&path)
            .unwrap()
            .set_modified(again)
            .unwrap();
        let third = w.poll().await.expect("changed");
        assert_eq!(
            third.map(|w| w.thumb),
            Thumb::from_rgb(48, 30, &pixels(48, 30))
        );
    }

    #[tokio::test]
    async fn unavailable_is_reported_once() {
        let s = Scratch::new("none");
        let mut w = watcher_for(&s.0.join("missing.png"));
        assert_eq!(w.poll().await, Some(None));
        assert_eq!(w.poll().await, None);
    }

    #[test]
    fn signature_changes_with_path_or_mtime() {
        let s = Scratch::new("sig2");
        let a = s.0.join("a.png");
        let b = s.0.join("b.png");
        fs::write(&a, b"1").unwrap();
        fs::write(&b, b"1").unwrap();
        let t = SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000);
        for p in [&a, &b] {
            fs::File::options()
                .write(true)
                .open(p)
                .unwrap()
                .set_modified(t)
                .unwrap();
        }
        let sa = signature(&a).unwrap();
        assert_eq!(signature(&a).unwrap(), sa);
        assert_ne!(signature(&b).unwrap(), sa);
        let looks = [Appearance::Light, Appearance::Dark].map(|appearance| SourceSig {
            appearance: Some(appearance),
            ..sa.clone()
        });
        assert_ne!(looks[0], looks[1]);
        fs::File::options()
            .write(true)
            .open(&a)
            .unwrap()
            .set_modified(t + Duration::from_secs(1))
            .unwrap();
        assert_ne!(signature(&a).unwrap(), sa);
    }

    // --- test overrides (L05, L06) --------------------------------------

    #[test]
    fn env_overrides_follow_contracts() {
        let none = Overrides::from_values(None, None, None);
        assert_eq!(none.located(), None);
        let off = Overrides::from_values(None, Some("1".into()), None);
        assert_eq!(off.located(), Some(Located::None(Unavailable::Disabled)));
        let both = Overrides::from_values(Some("/tmp/w.png".into()), Some("1".into()), None);
        assert_eq!(
            both.located(),
            Some(Located::File {
                path: "/tmp/w.png".into(),
                decoder: Decoder::Image
            })
        );
        let empty = Overrides::from_values(Some("".into()), Some("".into()), Some("".into()));
        assert_eq!(empty, Overrides::default());
        // An HEIC needs the system decoder, which only macOS has.
        for name in ["/tmp/w.heic", "/tmp/w.HEIF"] {
            let heic = Overrides::from_values(Some(name.into()), None, None);
            let decoder = if cfg!(target_os = "macos") {
                Decoder::System
            } else {
                Decoder::Image
            };
            let path = name.into();
            assert_eq!(heic.located(), Some(Located::File { path, decoder }));
        }
    }

    #[test]
    fn the_test_appearance_file_says_light_or_dark() {
        let s = Scratch::new("appearance");
        let path = s.0.join("appearance");
        assert_eq!(read_appearance(&path), None);
        for (text, expected) in [
            ("light", Some(Appearance::Light)),
            (" dark\n", Some(Appearance::Dark)),
            ("", None),
            ("blue", None),
            (&"dark".repeat(100), None),
        ] {
            fs::write(&path, text).unwrap();
            assert_eq!(read_appearance(&path), expected, "{text}");
        }
    }

    // --- Windows helpers -----------------------------------------------

    #[test]
    fn transcoded_wallpaper_path_is_under_appdata_themes() {
        let base = PathBuf::from("C:\\Users\\x\\AppData\\Roaming");
        assert_eq!(
            transcoded_wallpaper_path(Some(base.clone().into_os_string())),
            Some(
                base.join("Microsoft")
                    .join("Windows")
                    .join("Themes")
                    .join("TranscodedWallpaper")
            )
        );
        assert_eq!(transcoded_wallpaper_path(None), None);
        assert_eq!(transcoded_wallpaper_path(Some("".into())), None);
    }

    // --- Linux parsing -------------------------------------------------

    #[cfg(not(windows))]
    #[test]
    fn gsettings_strings_are_parsed() {
        assert_eq!(
            parse_gsettings_string("'file:///usr/share/backgrounds/a.jpg'\n").as_deref(),
            Some("file:///usr/share/backgrounds/a.jpg")
        );
        assert_eq!(
            parse_gsettings_string("@s 'prefer-dark'").as_deref(),
            Some("prefer-dark")
        );
        assert_eq!(parse_gsettings_string("'it\\'s'").as_deref(), Some("it's"));
        assert_eq!(parse_gsettings_string("''"), None);
        assert_eq!(parse_gsettings_string(""), None);
        assert_eq!(parse_gsettings_string("No such key"), None);
        assert_eq!(parse_gsettings_string("'unterminated"), None);
    }

    #[cfg(not(windows))]
    #[test]
    fn gnome_picks_dark_uri_only_when_dark_is_preferred() {
        let light = || Some("file:///l.jpg".to_string());
        let dark = || Some("file:///d.jpg".to_string());
        assert_eq!(
            choose_gnome_uri(light(), dark(), Some("prefer-dark")),
            dark()
        );
        assert_eq!(choose_gnome_uri(light(), dark(), Some("default")), light());
        assert_eq!(
            choose_gnome_uri(light(), dark(), Some("prefer-light")),
            light()
        );
        assert_eq!(choose_gnome_uri(light(), dark(), None), light());
        assert_eq!(
            choose_gnome_uri(light(), None, Some("prefer-dark")),
            light()
        );
        assert_eq!(choose_gnome_uri(None, None, Some("prefer-dark")), None);
        assert!(!gnome_shows_picture(Some("none")));
        assert!(gnome_shows_picture(Some("zoom")));
        assert!(gnome_shows_picture(None));
    }

    #[cfg(not(windows))]
    #[test]
    fn file_uris_become_paths() {
        assert_eq!(
            path_from_uri("file:///home/a/My%20Pics/x.jpg"),
            Some(PathBuf::from("/home/a/My Pics/x.jpg"))
        );
        assert_eq!(
            path_from_uri("file://localhost/x.jpg"),
            Some(PathBuf::from("/x.jpg"))
        );
        assert_eq!(
            path_from_uri("/plain/x.png"),
            Some(PathBuf::from("/plain/x.png"))
        );
        assert_eq!(path_from_uri("https://example.com/x.jpg"), None);
        assert_eq!(path_from_uri("file://host/x.jpg"), None);
        assert_eq!(path_from_uri("file:///bad%2"), None);
        assert_eq!(path_from_uri("relative.jpg"), None);
    }

    #[cfg(not(windows))]
    #[test]
    fn gnome_slideshow_and_svg_are_unavailable() {
        for uri in [
            "file:///usr/share/backgrounds/gnome/adwaita-timed.xml",
            "file:///usr/share/backgrounds/gnome/blobs-l.svg",
        ] {
            let path = path_from_uri(uri).unwrap();
            assert_eq!(
                unsupported_kind(&path),
                Some(Unavailable::UnsupportedKind),
                "{uri}"
            );
        }
    }

    #[cfg(not(windows))]
    const KDE_IMAGE: &str = "\
[ActionPlugins][0]
RightButton;NoModifier=org.kde.contextmenu

[Containments][7]
activityId=
formfactor=2
location=4
plugin=org.kde.panel
wallpaperplugin=org.kde.image

[Containments][2]
activityId=abc
lastScreen=1
plugin=org.kde.plasma.folder
wallpaperplugin=org.kde.image

[Containments][2][Wallpaper][org.kde.image][General]
Image=file:///home/a/second.jpg

[Containments][1]
activityId=abc
lastScreen=0
plugin=org.kde.plasma.folder
wallpaperplugin=org.kde.image

[Containments][1][Wallpaper][org.kde.image][General]
Image=file:///home/a/My%20Pictures/first.png
SlidePaths=/usr/share/wallpapers/
";

    #[cfg(not(windows))]
    #[test]
    fn kde_config_yields_primary_screen_image() {
        assert_eq!(
            parse_kde_appletsrc(KDE_IMAGE),
            KdeWallpaper::Image("file:///home/a/My%20Pictures/first.png".into())
        );
    }

    #[cfg(not(windows))]
    #[test]
    fn kde_slideshow_or_missing_image_is_unavailable() {
        let slideshow = KDE_IMAGE.replace(
            "lastScreen=0\nplugin=org.kde.plasma.folder\nwallpaperplugin=org.kde.image",
            "lastScreen=0\nplugin=org.kde.plasma.folder\nwallpaperplugin=org.kde.slideshow",
        );
        assert_eq!(parse_kde_appletsrc(&slideshow), KdeWallpaper::Unsupported);
        let no_image = "[Containments][1]\nlastScreen=0\nwallpaperplugin=org.kde.image\n";
        assert_eq!(parse_kde_appletsrc(no_image), KdeWallpaper::NotSet);
        assert_eq!(parse_kde_appletsrc(""), KdeWallpaper::NotSet);
        assert_eq!(
            parse_kde_appletsrc("garbage\n[[[\n=\n"),
            KdeWallpaper::NotSet
        );
    }

    #[cfg(not(windows))]
    #[test]
    fn kde_package_picks_largest_raster() {
        let names: Vec<String> = [
            "1920x1080.png",
            "5120x2880.jpg",
            "3840x2160.png",
            "screenshot.png",
            "9999x9999.svg",
        ]
        .into_iter()
        .map(String::from)
        .collect();
        assert_eq!(
            pick_kde_package_image(&names).as_deref(),
            Some("5120x2880.jpg")
        );
        assert_eq!(pick_kde_package_image(&["a.svg".to_string()]), None);
    }

    #[cfg(not(windows))]
    #[test]
    fn kde_colours_are_dark_below_plasmas_limit() {
        let colours = |window: &str| {
            kde_appearance(&format!(
                "[Colors:View]\nBackgroundNormal=1,1,1\n\n[Colors:Window]\n\
                 BackgroundAlternate=1,1,1\nBackgroundNormal={window}\n\n\
                 [Colors:Window][Inactive]\nBackgroundNormal=1,1,1\n[General]\nColorScheme=X\n"
            ))
        };
        // Breeze Dark, just below the limit, with an opacity.
        for dark in ["32,35,38", "191,191,191", "0, 0, 0", "32,35,38,255"] {
            assert_eq!(colours(dark), Appearance::Dark, "{dark}");
        }
        // Breeze Light, at the limit, green counting most; unusable values.
        for light in [
            "239,240,241",
            "192,192,192",
            "150,255,150",
            "",
            "1,2",
            "a,b,c",
            "300,0,0",
        ] {
            assert_eq!(colours(light), Appearance::Light, "{light}");
        }
        for text in [
            "",
            "[Colors:Window]\n",
            "BackgroundNormal=0,0,0",
            "[[[\n=\n",
        ] {
            assert_eq!(kde_appearance(text), Appearance::Light, "{text}");
        }
    }

    #[cfg(not(windows))]
    #[test]
    fn kde_packages_have_an_optional_dark_folder() {
        let s = Scratch::new("kde");
        let light = s.0.join("contents/images");
        let dark = s.0.join("contents/images_dark");
        let pick = |appearance| kde_package_image(&s.0, appearance);
        assert_eq!(pick(Appearance::Dark), Err(Unavailable::Unreadable));
        for (dir, names) in [
            (&light, &["1920x1080.png", "3840x2160.png"][..]),
            (&dark, &["readme.txt"][..]),
        ] {
            fs::create_dir_all(dir).unwrap();
            for name in names {
                fs::write(dir.join(name), b"x").unwrap();
            }
        }
        // Nothing usable for the dark: the light one, as Plasma does.
        assert_eq!(pick(Appearance::Dark), Ok(light.join("3840x2160.png")));
        fs::write(dark.join("1920x1080.jpg"), b"x").unwrap();
        fs::write(dark.join("2560x1440.jpg"), b"x").unwrap();
        assert_eq!(pick(Appearance::Dark), Ok(dark.join("2560x1440.jpg")));
        assert_eq!(pick(Appearance::Light), Ok(light.join("3840x2160.png")));
    }

    #[cfg(not(windows))]
    #[test]
    fn kde_marks_a_fixed_version_behind_the_address() {
        let uri = "file:///usr/share/wallpapers/Next/";
        for (mark, expected) in [
            ("", None),
            ("#dark", Some(Appearance::Dark)),
            ("#light", Some(Appearance::Light)),
            ("#day-night", None),
        ] {
            let image = format!("{uri}{mark}");
            assert_eq!(split_kde_variant(&image), (uri, expected));
        }
        let odd = "/home/a/pic #1.png";
        assert_eq!(split_kde_variant(odd), (odd, None));
    }

    #[cfg(not(windows))]
    #[test]
    fn kde_fixed_version_goes_before_the_test_file_and_that_before_the_colours() {
        use Appearance::{Dark, Light};

        let s = Scratch::new("kde-config");
        let package = s.0.join("Next");
        let [light, dark] = ["images", "images_dark"].map(|folder| {
            let folder = package.join("contents").join(folder);
            fs::create_dir_all(&folder).unwrap();
            let image = folder.join("1920x1080.png");
            fs::write(&image, b"x").unwrap();
            image
        });
        let config = s.0.join("config");
        fs::create_dir_all(&config).unwrap();
        let locate = |image: &str, forced, colours: Option<&str>| {
            fs::write(
                config.join("plasma-org.kde.plasma.desktop-appletsrc"),
                format!(
                    "[Containments][1]\nlastScreen=0\nwallpaperplugin=org.kde.image\n\n\
                     [Containments][1][Wallpaper][org.kde.image][General]\nImage={image}\n"
                ),
            )
            .unwrap();
            let kdeglobals = config.join("kdeglobals");
            let _ = fs::remove_file(&kdeglobals);
            if let Some(colours) = colours {
                let text = format!("[Colors:Window]\nBackgroundNormal={colours}\n");
                fs::write(&kdeglobals, text).unwrap();
            }
            kde_locate_in(&config, forced)
        };
        let next = format!("file://{}/", package.display());
        let (light_colours, dark_colours) = (Some("239,240,241"), Some("32,35,38"));
        for (mark, forced, colours, expected) in [
            // Fixed: neither of the others has a say.
            ("#dark", Some(Light), light_colours, &dark),
            ("#dark", None, light_colours, &dark),
            ("#light", Some(Dark), dark_colours, &light),
            ("#light", None, dark_colours, &light),
            // Not fixed.
            ("", Some(Dark), light_colours, &dark),
            ("", Some(Light), dark_colours, &light),
            ("#day-night", Some(Dark), light_colours, &dark),
            ("", None, dark_colours, &dark),
            ("", None, light_colours, &light),
            ("#day-night", None, dark_colours, &dark),
            ("", None, None, &light),
        ] {
            assert_eq!(
                locate(&format!("{next}{mark}"), forced, colours).as_ref(),
                Ok(expected),
                "{mark} {forced:?} {colours:?}"
            );
        }
        // A plain picture has one version.
        let plain = format!("file://{}", light.display());
        assert_eq!(locate(&plain, Some(Dark), dark_colours), Ok(light));
    }
}
