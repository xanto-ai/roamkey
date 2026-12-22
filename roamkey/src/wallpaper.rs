//! This computer's desktop wallpaper, reduced to the 8×5 colour-block
//! [`Thumb`] that goes into the LAN advertisement (research R10,
//! data-model E07).
//!
//! The service owns one [`WallpaperWatcher`] and calls
//! [`WallpaperWatcher::poll`] every [`POLL_INTERVAL`]. A poll looks up
//! where the wallpaper comes from, compares the source signature (path
//! plus modification time) with the previous one, and only reads and
//! decodes the file when it changed. Everything that touches the disk or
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

use roamkey_ipc::thumb::Thumb;

#[cfg(target_os = "macos")]
mod macos;
#[cfg(windows)]
mod windows;

/// Test-only: use this image as the wallpaper (contracts L05).
pub(crate) const WALLPAPER_FILE_ENV: &str = "ROAMKEY_WALLPAPER_FILE";
/// Test-only: behave as if no wallpaper can be read (contracts L06).
pub(crate) const NO_WALLPAPER_ENV: &str = "ROAMKEY_NO_WALLPAPER";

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
/// Symlink hops followed while resolving a path.
const MAX_SYMLINK_HOPS: usize = 32;
#[cfg(not(windows))]
/// Text files read on Linux (KDE config) and macOS (`.madesktop`).
const MAX_TEXT_BYTES: u64 = 1 << 20;

/// Why no thumbnail is available. Logged; never sent anywhere.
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

/// Wallpaper source signature: when it is unchanged the file is not
/// decoded again (R10).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SourceSig {
    path: PathBuf,
    modified: Option<SystemTime>,
}

/// Which decoder a located file goes through.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Decoder {
    /// `image` crate (JPEG, PNG, BMP): Windows, Linux and the L05 file.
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
}

impl Overrides {
    fn from_env() -> Self {
        Self::from_values(
            std::env::var_os(WALLPAPER_FILE_ENV),
            std::env::var_os(NO_WALLPAPER_ENV),
        )
    }

    /// L05 wins over L06; empty values count as unset.
    fn from_values(file: Option<OsString>, disabled: Option<OsString>) -> Self {
        let file = file.filter(|v| !v.is_empty()).map(PathBuf::from);
        let disabled = file.is_none() && disabled.is_some_and(|v| !v.is_empty());
        Self { file, disabled }
    }

    fn located(&self) -> Option<Located> {
        if let Some(path) = &self.file {
            return Some(Located::File {
                path: path.clone(),
                decoder: Decoder::Image,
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
        thumb: Result<Thumb, Unavailable>,
    },
}

/// Tracks this computer's wallpaper thumbnail across polls.
#[derive(Debug, Default)]
pub(crate) struct WallpaperWatcher {
    overrides: Overrides,
    sig: Option<SourceSig>,
    thumb: Option<Thumb>,
    polled: bool,
}

impl WallpaperWatcher {
    /// Reads the test overrides (L05, L06) once.
    pub(crate) fn new() -> Self {
        Self {
            overrides: Overrides::from_env(),
            ..Self::default()
        }
    }

    /// Check the wallpaper source. Returns `Some(new value)` on the first
    /// call and whenever the thumbnail changed (including to `None`),
    /// `None` otherwise.
    ///
    /// On macOS this must be awaited on the main thread (the service's
    /// `LocalSet` runs there): the screen lookup is AppKit main-thread
    /// API and runs synchronously before the blocking part. Elsewhere it
    /// may run on any runtime thread.
    pub(crate) async fn poll(&mut self) -> Option<Option<Thumb>> {
        let located = self.overrides.located().or_else(locate_on_caller_thread);
        let prev = self.sig.clone();
        let check =
            match tokio::task::spawn_blocking(move || check_source(located, prev.as_ref())).await {
                Ok(check) => check,
                Err(e) => {
                    log::warn!("wallpaper: check task failed: {e}");
                    return None;
                }
            };
        let first = !self.polled;
        self.polled = true;
        match check {
            Check::Unchanged => first.then(|| self.thumb.clone()),
            Check::Updated { sig, thumb } => {
                match &thumb {
                    Ok(_) => log::info!("wallpaper: thumbnail updated"),
                    Err(reason) => log::info!("wallpaper: not available ({reason:?})"),
                }
                self.sig = sig;
                let thumb = thumb.ok();
                let changed = first || thumb != self.thumb;
                self.thumb = thumb;
                changed.then(|| self.thumb.clone())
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

/// The lookup that may block (runs on the blocking pool).
fn locate_blocking() -> Located {
    #[cfg(windows)]
    {
        windows::locate()
    }
    #[cfg(not(windows))]
    {
        if cfg!(target_os = "linux") {
            linux_locate()
        } else {
            Located::None(Unavailable::LookupFailed)
        }
    }
}

/// Blocking: resolve, guard, compare the signature and decode if needed.
fn check_source(located: Option<Located>, prev: Option<&SourceSig>) -> Check {
    let unavailable = |reason| Check::Updated {
        sig: None,
        thumb: Err(reason),
    };
    let (path, decoder) = match located.unwrap_or_else(locate_blocking) {
        Located::File { path, decoder } => (path, decoder),
        Located::None(reason) => return unavailable(reason),
    };
    log::debug!("wallpaper: source {}", path.display());
    let path = match guard(&path) {
        Ok(path) => path,
        Err(reason) => return unavailable(reason),
    };
    #[cfg(target_os = "macos")]
    let path = if has_extension(&path, &["madesktop"]) {
        // A pointer file; the picture it names goes through the guard too.
        match macos::madesktop_target(&path).ok_or(Unavailable::Unreadable) {
            Ok(target) => match guard(&target) {
                Ok(target) => target,
                Err(reason) => return unavailable(reason),
            },
            Err(reason) => return unavailable(reason),
        }
    } else {
        path
    };
    let sig = match signature(&path) {
        Ok(sig) => sig,
        Err(reason) => return unavailable(reason),
    };
    if prev == Some(&sig) {
        return Check::Unchanged;
    }
    let thumb = read_limited(&path, MAX_FILE_BYTES).and_then(|bytes| decode(&bytes, decoder));
    if let Err(reason) = &thumb {
        log::debug!("wallpaper: {} not usable: {reason:?}", path.display());
    }
    Check::Updated {
        sig: Some(sig),
        thumb,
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

fn decode(bytes: &[u8], decoder: Decoder) -> Result<Thumb, Unavailable> {
    let image = match decoder {
        Decoder::Image => decode_with_image(bytes, &Limits::DEFAULT)?,
        #[cfg(target_os = "macos")]
        Decoder::System => macos::decode(bytes, &Limits::DEFAULT)?,
        #[cfg(not(target_os = "macos"))]
        Decoder::System => return Err(Unavailable::DecodeFailed),
    };
    log::debug!("wallpaper: decoded {}x{}", image.width, image.height);
    Thumb::from_rgb(image.width, image.height, &image.rgb).ok_or(Unavailable::DecodeFailed)
}

/// Decoded pixels, row-major RGB, 3 bytes each.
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
/// (Windows' transcoded wallpaper has no extension).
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
    let decoder = reader.into_decoder().map_err(map_image_error)?;
    let (width, height) = decoder.dimensions();
    limits.check(u64::from(width), u64::from(height))?;
    let rgb = image::DynamicImage::from_decoder(decoder)
        .map_err(map_image_error)?
        .into_rgb8();
    Ok(RgbImage {
        width: width as usize,
        height: height as usize,
        rgb: rgb.into_raw(),
    })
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
/// Linux lookup: KDE Plasma by config file, otherwise GNOME settings.
fn linux_locate() -> Located {
    let desktop = std::env::var("XDG_CURRENT_DESKTOP")
        .unwrap_or_default()
        .to_ascii_lowercase();
    let path = if desktop.contains("kde") {
        kde_locate()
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
fn kde_locate() -> Result<PathBuf, Unavailable> {
    let config = std::env::var_os("XDG_CONFIG_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .ok_or(Unavailable::LookupFailed)?;
    let bytes = read_limited(
        &config.join("plasma-org.kde.plasma.desktop-appletsrc"),
        MAX_TEXT_BYTES,
    )?;
    let image = match parse_kde_appletsrc(&String::from_utf8_lossy(&bytes)) {
        KdeWallpaper::Image(image) => image,
        KdeWallpaper::Unsupported => return Err(Unavailable::UnsupportedKind),
        KdeWallpaper::NotSet => return Err(Unavailable::NotSet),
    };
    let path = path_from_uri(&image).ok_or(Unavailable::UnsupportedKind)?;
    if !path.is_dir() {
        return Ok(path);
    }
    let images = path.join("contents").join("images");
    let names: Vec<String> = fs::read_dir(&images)
        .map_err(|_| Unavailable::Unreadable)?
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
        .collect();
    pick_kde_package_image(&names)
        .map(|name| images.join(name))
        .ok_or(Unavailable::UnsupportedKind)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};
    // The parent imports it only off Windows.
    #[cfg(windows)]
    use std::collections::BTreeMap;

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
                decode(&bytes, Decoder::Image),
                Ok(expected.clone()),
                "{format:?}"
            );
        }
    }

    #[test]
    fn jpeg_decodes_to_a_close_thumb() {
        let expected = Thumb::from_rgb(64, 40, &pixels(64, 40)).unwrap();
        let got = decode(&encode(64, 40, image::ImageFormat::Jpeg), Decoder::Image).unwrap();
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
                Check::Updated { thumb, .. } => Some(thumb.clone()),
            }
        }
    }

    fn watcher_for(path: &Path) -> WallpaperWatcher {
        WallpaperWatcher {
            overrides: Overrides {
                file: Some(path.to_path_buf()),
                disabled: false,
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
        assert_eq!(w.thumb.as_ref(), first.as_ref());

        // A new mtime means "wallpaper changed": decoded again.
        let later = mtime + Duration::from_secs(5);
        fs::File::options()
            .write(true)
            .open(&path)
            .unwrap()
            .set_modified(later)
            .unwrap();
        assert_eq!(w.poll().await, Some(None));
        assert_eq!(w.thumb.as_ref(), None);

        fs::write(&path, encode(48, 30, image::ImageFormat::Bmp)).unwrap();
        let again = later + Duration::from_secs(5);
        fs::File::options()
            .write(true)
            .open(&path)
            .unwrap()
            .set_modified(again)
            .unwrap();
        let third = w.poll().await.expect("changed");
        assert_eq!(third, Thumb::from_rgb(48, 30, &pixels(48, 30)));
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
        let none = Overrides::from_values(None, None);
        assert_eq!(none.located(), None);
        let off = Overrides::from_values(None, Some("1".into()));
        assert_eq!(off.located(), Some(Located::None(Unavailable::Disabled)));
        let both = Overrides::from_values(Some("/tmp/w.png".into()), Some("1".into()));
        assert_eq!(
            both.located(),
            Some(Located::File {
                path: "/tmp/w.png".into(),
                decoder: Decoder::Image
            })
        );
        let empty = Overrides::from_values(Some("".into()), Some("".into()));
        assert_eq!(empty, Overrides::default());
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
}
