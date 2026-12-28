use arboard::{Clipboard, ImageData};
use input_event::{ClipboardEvent, ClipboardImage, Event};
use roamkey_ipc::AppIdent;
use std::collections::HashSet;
use std::hash::{BuildHasher, RandomState};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};
use tokio::sync::mpsc::{self, Receiver, Sender};
use tokio::task::spawn_blocking;
use tokio::time::interval;

use crate::frontmost_app;
use crate::{CaptureError, CaptureEvent};

const NO_CLIPBOARD_ENV: &str = "ROAMKEY_NO_CLIPBOARD";

/// Test-isolation switch: `ROAMKEY_NO_CLIPBOARD` set to anything non-empty
/// other than `0` disables clipboard monitoring/writing entirely.
fn no_clipboard_value_disables(value: Option<&str>) -> bool {
    matches!(value, Some(v) if !v.is_empty() && v != "0")
}

/// True when the environment disables the clipboard. Logs once per process.
fn clipboard_disabled_by_env() -> bool {
    let disabled = no_clipboard_value_disables(std::env::var(NO_CLIPBOARD_ENV).ok().as_deref());
    if disabled {
        static ONCE: std::sync::Once = std::sync::Once::new();
        ONCE.call_once(|| {
            log::info!("clipboard disabled by ROAMKEY_NO_CLIPBOARD (test isolation)")
        });
    }
    disabled
}

const FAKE_CLIPBOARD_ENV: &str = "ROAMKEY_FAKE_CLIPBOARD";

/// Test seam (L10): `ROAMKEY_FAKE_CLIPBOARD=<dir>` replaces the system
/// clipboard with the files `<dir>/text` and `<dir>/files` (one absolute
/// path per line). Empty value means unset.
fn fake_clipboard_dir_from(value: Option<&str>) -> Option<PathBuf> {
    value.filter(|v| !v.is_empty()).map(PathBuf::from)
}

/// The L10 fake clipboard directory, if configured. L04 takes priority, so
/// callers must check [`clipboard_disabled_by_env`] first. Logs once per
/// process; the line is what test scripts look for.
fn fake_clipboard_dir() -> Option<PathBuf> {
    let dir = fake_clipboard_dir_from(std::env::var(FAKE_CLIPBOARD_ENV).ok().as_deref())?;
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| log::info!("clipboard replaced by ROAMKEY_FAKE_CLIPBOARD (test isolation)"));
    Some(dir)
}

/// File-backed stand-in for the system clipboard (L10).
#[derive(Debug, Clone)]
struct FakeClipboard {
    dir: PathBuf,
}

/// Cheap change signature of one fake clipboard file: (modified, length).
type FileStamp = Option<(std::time::SystemTime, u64)>;

impl FakeClipboard {
    fn stamp(&self, name: &str) -> FileStamp {
        let meta = std::fs::metadata(self.dir.join(name)).ok()?;
        Some((meta.modified().ok()?, meta.len()))
    }

    /// Signature of both files; differs whenever either was rewritten.
    fn signature(&self) -> (FileStamp, FileStamp, FileStamp) {
        (self.stamp("files"), self.stamp("text"), self.stamp("image"))
    }

    fn holds(&self) -> Holds {
        if self.read_files().is_some() || self.read_image().is_some() {
            Holds::Other
        } else if self.stamp("text").is_some() {
            Holds::Text
        } else {
            Holds::Nothing
        }
    }

    /// A file called `remote` stands for the mark of the Universal Clipboard.
    fn remote(&self) -> bool {
        self.stamp("remote").is_some()
    }

    fn read_files(&self) -> Option<Vec<PathBuf>> {
        let content = std::fs::read_to_string(self.dir.join("files")).ok()?;
        let paths = parse_file_lines(&content);
        (!paths.is_empty()).then_some(paths)
    }

    fn read_text(&self) -> Option<String> {
        std::fs::read_to_string(self.dir.join("text")).ok()
    }

    fn read_image(&self) -> Option<ClipboardImage> {
        let bytes = std::fs::read(self.dir.join("image")).ok()?;
        if bytes.len() < 16 {
            return None;
        }
        let width = u64::from_le_bytes(bytes[..8].try_into().ok()?) as usize;
        let height = u64::from_le_bytes(bytes[8..16].try_into().ok()?) as usize;
        let rgba = bytes[16..].to_vec();
        (width.checked_mul(height)?.checked_mul(4)? == rgba.len()).then_some(ClipboardImage {
            width,
            height,
            rgba,
        })
    }
}

/// Which clipboard to look at.
#[derive(Debug, Clone)]
enum Probe {
    Disabled,
    Fake(FakeClipboard),
    System,
}

/// State of the clipboard at one moment. Unknown on systems without a cheap
/// way to tell, which is the default.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ChangeMarker(Option<Marker>);

#[derive(Debug, Clone, PartialEq, Eq)]
enum Marker {
    Fake((FileStamp, FileStamp, FileStamp)),
    #[cfg_attr(not(any(target_os = "macos", windows)), allow(dead_code))]
    Count(i64),
}

impl Probe {
    /// For the clipboard this process uses.
    fn of_process() -> Self {
        if clipboard_disabled_by_env() {
            Self::Disabled
        } else if let Some(dir) = fake_clipboard_dir() {
            Self::Fake(FakeClipboard { dir })
        } else {
            Self::System
        }
    }

    fn marker(&self) -> ChangeMarker {
        ChangeMarker(match self {
            Self::Disabled => None,
            Self::Fake(fake) => Some(Marker::Fake(fake.signature())),
            Self::System => system_change_count().map(Marker::Count),
        })
    }

    fn holds(&self) -> Holds {
        match self {
            Self::Disabled => Holds::Nothing,
            Self::Fake(fake) => fake.holds(),
            Self::System => system_clipboard_holds(),
        }
    }

    fn remote(&self) -> bool {
        match self {
            Self::Disabled => false,
            Self::Fake(fake) => fake.remote(),
            Self::System => is_remote_clipboard(),
        }
    }
}

impl ChangeMarker {
    fn is_known(&self) -> bool {
        self.0.is_some()
    }

    /// Whether the clipboard was changed between `self` and `later`. `false`
    /// on systems that can't tell.
    fn changed_until(&self, later: &Self) -> bool {
        matches!((&self.0, &later.0), (Some(a), Some(b)) if a != b)
    }

    /// Whether the clipboard certainly was not changed between `self` and
    /// `later`.
    pub fn unchanged_until(&self, later: &Self) -> bool {
        self.is_known() && self == later
    }
}

#[cfg(target_os = "macos")]
fn system_change_count() -> Option<i64> {
    let pasteboard = objc2_app_kit::NSPasteboard::generalPasteboard();
    Some(pasteboard.changeCount() as i64)
}

#[cfg(windows)]
fn system_change_count() -> Option<i64> {
    // 0: not permitted.
    Some(win_seq::current()).filter(|n| *n != 0).map(i64::from)
}

#[cfg(not(any(target_os = "macos", windows)))]
fn system_change_count() -> Option<i64> {
    None
}

#[cfg(target_os = "macos")]
fn system_clipboard_holds() -> Holds {
    use objc2_app_kit::{NSPasteboard, NSPasteboardTypeString};

    let types = NSPasteboard::generalPasteboard().types();
    let Some(types) = types.filter(|types| !types.is_empty()) else {
        return Holds::Nothing;
    };
    // SAFETY: a constant of the system.
    let text = unsafe { NSPasteboardTypeString };
    if types.iter().any(|t| t.isEqualToString(text)) {
        Holds::Text
    } else {
        Holds::Other
    }
}

#[cfg(windows)]
fn system_clipboard_holds() -> Holds {
    use ::windows::Win32::System::DataExchange::{
        CountClipboardFormats, IsClipboardFormatAvailable,
    };
    use ::windows::Win32::System::Ole::CF_UNICODETEXT;

    // SAFETY: neither needs the clipboard to be open, or anything else.
    unsafe {
        if CountClipboardFormats() == 0 {
            Holds::Nothing
        } else if IsClipboardFormatAvailable(u32::from(CF_UNICODETEXT.0)).is_ok() {
            Holds::Text
        } else {
            Holds::Other
        }
    }
}

#[cfg(not(any(target_os = "macos", windows)))]
fn system_clipboard_holds() -> Holds {
    Holds::Text
}

/// One path per line; blank lines and a trailing `\r` are ignored.
fn parse_file_lines(content: &str) -> Vec<PathBuf> {
    content
        .lines()
        .map(|l| l.trim_end_matches('\r'))
        .filter(|l| !l.trim().is_empty())
        .map(PathBuf::from)
        .collect()
}

#[cfg(windows)]
mod win_seq {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn GetClipboardSequenceNumber() -> u32;
    }

    /// Current clipboard sequence number; 0 when unavailable.
    pub fn current() -> u32 {
        // SAFETY: takes no arguments and has no preconditions.
        unsafe { GetClipboardSequenceNumber() }
    }
}

/// Outcome of reading the clipboard file list.
enum FilesRead {
    Files(Vec<PathBuf>),
    NoFiles,
    /// The clipboard was locked by another process; read again next tick.
    #[cfg_attr(not(windows), allow(dead_code))]
    Busy,
}

fn read_files(clipboard: &mut Option<Clipboard>, fake: Option<&FakeClipboard>) -> FilesRead {
    if let Some(fake) = fake {
        return fake
            .read_files()
            .map_or(FilesRead::NoFiles, FilesRead::Files);
    }
    let Some(clipboard) = clipboard.as_mut() else {
        return FilesRead::NoFiles;
    };
    #[cfg(target_os = "macos")]
    {
        let _ = clipboard;
        crate::pasteboard_files::read_file_urls().map_or(FilesRead::NoFiles, FilesRead::Files)
    }
    #[cfg(windows)]
    {
        match clipboard.get().file_list() {
            Ok(paths) if !paths.is_empty() => FilesRead::Files(paths),
            Err(arboard::Error::ClipboardOccupied) => FilesRead::Busy,
            _ => FilesRead::NoFiles,
        }
    }
    #[cfg(not(any(target_os = "macos", windows)))]
    {
        let _ = clipboard;
        FilesRead::NoFiles
    }
}

fn read_text(
    clipboard: &mut Option<Clipboard>,
    fake: Option<&FakeClipboard>,
) -> Result<String, arboard::Error> {
    if let Some(fake) = fake {
        return fake.read_text().ok_or(arboard::Error::ContentNotAvailable);
    }
    match clipboard.as_mut() {
        Some(c) => c.get_text(),
        None => Err(arboard::Error::ContentNotAvailable),
    }
}

fn read_image(
    clipboard: &mut Option<Clipboard>,
    fake: Option<&FakeClipboard>,
) -> Result<ClipboardImage, arboard::Error> {
    if let Some(fake) = fake {
        return fake.read_image().ok_or(arboard::Error::ContentNotAvailable);
    }
    let Some(clipboard) = clipboard.as_mut() else {
        return Err(arboard::Error::ContentNotAvailable);
    };
    let image: ImageData<'static> = clipboard.get_image()?;
    let expected = image
        .width
        .checked_mul(image.height)
        .and_then(|pixels| pixels.checked_mul(4))
        .ok_or(arboard::Error::ContentNotAvailable)?;
    if expected != image.bytes.len() {
        return Err(arboard::Error::ContentNotAvailable);
    }
    Ok(ClipboardImage {
        width: image.width,
        height: image.height,
        rgba: image.bytes.into_owned(),
    })
}

/// Shared, mutable suppression list. Service owns the canonical
/// `Arc<Mutex<HashSet<AppIdent>>>` and clones the handle into each
/// freshly-spawned [`ClipboardMonitor`]; mutations from
/// `Add/RemoveSuppressedApp` requests take effect immediately on
/// the next clipboard change.
pub type SuppressionList = Arc<Mutex<HashSet<AppIdent>>>;

/// Why a copy stays on this computer.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Withheld {
    /// Marked by a password manager.
    Concealed,
    /// Copied in an app on the suppression list.
    App(AppIdent),
}

impl Withheld {
    fn log(&self, what: &str) {
        match self {
            Self::Concealed => {
                log::debug!("clipboard {what} suppressed (concealed pasteboard type)")
            }
            Self::App(app) => log::debug!(
                "clipboard {what} suppressed (frontmost app `{}`)",
                app.label()
            ),
        }
    }
}

/// What this program knows about the clipboard. Shared by the monitor and
/// whoever writes to the clipboard, so that text put there by this program is
/// not taken for a local copy. Usable from any thread.
///
/// Reading 100 MiB takes seconds, and the clipboard may change meanwhile. So
/// what is concluded about a change is tied to its [`ChangeMarker`].
#[derive(Clone)]
pub struct ClipboardWatch(Arc<Watch>);

struct Watch {
    glance: Box<dyn Glance>,
    /// Held during writes: the monitor decides nothing meanwhile.
    known: Mutex<Known>,
    /// Never held for long.
    times: Mutex<Times>,
}

struct Times {
    looked: Instant,
    /// See [`ClipboardWatch::changed_at`].
    changed: Option<Instant>,
    reported: Option<Reported>,
}

/// What [`ClipboardMonitor`] reported last.
#[derive(Debug, Clone)]
pub struct Reported {
    /// The clipboard with it.
    pub marker: ChangeMarker,
    /// When it was copied. Unknown if it was there before this program started.
    pub copied: Option<Instant>,
}

struct Known {
    /// Of the clipboard when last looked at. The next ones are about it.
    marker: ChangeMarker,
    /// It was there before this program started.
    at_start: bool,
    /// The change happened after this, if only just.
    since: Instant,
    /// [`Times::changed`] without this change.
    changed_before: Option<Instant>,
    /// Copied on another device, and brought here by the Universal Clipboard.
    remote: bool,
    /// Nothing was on the clipboard yet that could tell whether it is remote.
    unsettled: bool,
    /// Written by this program.
    own: Option<ReadBack>,
    /// Whether it stays here, once that was found out. Never asked again: the
    /// user may have switched to another app.
    verdict: Option<Option<Withheld>>,
    /// The text last read or written.
    text: Option<KnownText>,
    /// `text` was copied here but not reported.
    text_withheld: bool,
    /// The last image read or written, represented by dimensions and a hash.
    image: Option<KnownImage>,
    image_withheld: bool,
    /// File list last read or written; `None` while the clipboard holds none.
    files: Option<Vec<PathBuf>>,
    /// When `text` was last replaced.
    text_since: Option<Instant>,
}

#[derive(PartialEq, Eq)]
struct KnownImage {
    width: usize,
    height: usize,
    bytes: usize,
    hash: u64,
}

impl KnownImage {
    fn of(image: &ClipboardImage) -> Self {
        static KEYS: OnceLock<RandomState> = OnceLock::new();
        let keys = KEYS.get_or_init(RandomState::new);
        Self {
            width: image.width,
            height: image.height,
            bytes: image.rgba.len(),
            hash: keys.hash_one(&image.rgba),
        }
    }
}

/// To recognize a text. It may be 100 MiB long, so only short ones are kept.
#[derive(PartialEq, Eq)]
enum KnownText {
    Short(String),
    /// Length and hash. The keys differ on every start, so nobody can make two
    /// texts that look the same.
    Long(usize, u64),
}

impl KnownText {
    const SHORT: usize = 4096;

    fn of(text: &str) -> Self {
        static KEYS: OnceLock<RandomState> = OnceLock::new();
        if text.len() <= Self::SHORT {
            Self::Short(text.to_owned())
        } else {
            let keys = KEYS.get_or_init(RandomState::new);
            Self::Long(text.len(), keys.hash_one(text))
        }
    }
}

/// Whether the monitor reads what this program wrote. That finds a copy made
/// just when the write ended, but takes long for long text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadBack {
    Yes,
    No,
}

impl ClipboardWatch {
    /// For the clipboard this process uses. `suppression` decides what stays
    /// here.
    pub fn new(suppression: SuppressionList) -> Self {
        Self::with(ProcessGlance {
            probe: Probe::of_process(),
            suppression,
        })
    }

    /// For a fake clipboard (L10) in `dir`, where nothing is suppressed.
    pub fn in_directory(dir: PathBuf) -> Self {
        Self::with(ProcessGlance {
            probe: Probe::Fake(FakeClipboard { dir }),
            suppression: Default::default(),
        })
    }

    fn with(glance: impl Glance + 'static) -> Self {
        let now = Instant::now();
        Self(Arc::new(Watch {
            known: Mutex::new(Known {
                marker: pooled(|| glance.marker()),
                at_start: true,
                since: now,
                changed_before: None,
                remote: false,
                unsettled: true,
                own: None,
                verdict: None,
                text: None,
                text_withheld: false,
                image: None,
                image_withheld: false,
                files: None,
                text_since: None,
            }),
            glance: Box::new(glance),
            times: Mutex::new(Times {
                looked: now,
                changed: None,
                reported: None,
            }),
        }))
    }

    /// Blocking. The clipboard as it is once a write in progress is done.
    /// Finds copies the monitor has not read yet.
    pub fn look(&self) -> ChangeMarker {
        self.0.look(&mut self.0.known.lock().unwrap())
    }

    /// When something was last copied on this computer, as far as seen, whether
    /// that was reported or not. Neither what this program writes counts nor
    /// what the Universal Clipboard brings. Rather a little too early than too
    /// late.
    pub fn changed_at(&self) -> Option<Instant> {
        self.0.times.lock().unwrap().changed
    }

    /// What was reported last.
    pub fn reported(&self) -> Option<Reported> {
        self.0.times.lock().unwrap().reported.clone()
    }

    /// Blocking. Run `write`, which puts `text` on the clipboard, and return
    /// the marker of the clipboard with it.
    pub fn record_text<E>(
        &self,
        text: &str,
        read_back: ReadBack,
        write: impl FnOnce() -> Result<(), E>,
    ) -> Result<ChangeMarker, E> {
        let text = KnownText::of(text);
        let mut known = self.0.known.lock().unwrap();
        let marker = self.0.write(&mut known, read_back, write)?;
        known.text = Some(text);
        known.text_withheld = false;
        known.image = None;
        known.image_withheld = false;
        Ok(marker)
    }

    /// Blocking. Run `write`, which puts an image on the clipboard, and record
    /// enough metadata to avoid reporting this process's own write.
    pub fn record_image<E>(
        &self,
        image: &ClipboardImage,
        read_back: ReadBack,
        write: impl FnOnce() -> Result<(), E>,
    ) -> Result<ChangeMarker, E> {
        let image = KnownImage::of(image);
        let mut known = self.0.known.lock().unwrap();
        let marker = self.0.write(&mut known, read_back, write)?;
        known.image = Some(image);
        known.image_withheld = false;
        known.text = None;
        known.text_withheld = false;
        Ok(marker)
    }

    /// Blocking. Same for `write` that puts files on the clipboard.
    pub fn record_files<E>(
        &self,
        paths: Vec<PathBuf>,
        write: impl FnOnce() -> Result<(), E>,
    ) -> Result<ChangeMarker, E> {
        let mut known = self.0.known.lock().unwrap();
        let marker = self.0.write(&mut known, ReadBack::Yes, write)?;
        known.files = Some(canonical_paths(paths));
        known.image = None;
        known.image_withheld = false;
        Ok(marker)
    }
}

impl Watch {
    /// Why what was copied just now stays here, if it does.
    fn withheld(&self) -> Option<Withheld> {
        if self.glance.concealed() {
            return Some(Withheld::Concealed);
        }
        self.glance.private_app().map(Withheld::App)
    }

    /// Take note of a change since the last look.
    fn look(&self, known: &mut Known) -> ChangeMarker {
        pooled(|| {
            let now = Instant::now();
            let marker = self.glance.marker();
            let changed = known.marker.changed_until(&marker);
            // The clipboard is cleared before anything is put there, and only
            // clearing it changes the marker.
            let settling = marker.is_known() && !changed && known.unsettled && !known.at_start;
            if changed || settling {
                known.remote = self.glance.remote() && self.glance.marker() == marker;
                known.unsettled = !known.remote && self.glance.holds() == Holds::Nothing;
            }
            {
                let mut times = self.times.lock().unwrap();
                if changed {
                    known.since = times.looked;
                    known.changed_before = times.changed;
                }
                if changed || settling {
                    times.changed = if known.remote {
                        known.changed_before
                    } else {
                        Some(known.since)
                    };
                }
                times.looked = now.max(times.looked);
            }
            if changed {
                known.at_start = false;
                known.own = None;
                known.verdict = Some(self.withheld());
            }
            if marker.is_known() {
                known.marker = marker.clone();
            }
            marker
        })
    }

    fn write<E>(
        &self,
        known: &mut Known,
        read_back: ReadBack,
        write: impl FnOnce() -> Result<(), E>,
    ) -> Result<ChangeMarker, E> {
        // Not to be mistaken for the write.
        self.look(known);
        let result = pooled(write);
        let now = Instant::now();
        // Also after a failure: the clipboard may have been cleared.
        known.text_since = Some(now);
        result?;
        known.marker = pooled(|| self.glance.marker());
        known.at_start = false;
        known.since = now;
        known.remote = false;
        known.unsettled = false;
        known.own = Some(read_back);
        known.verdict = None;
        self.times.lock().unwrap().looked = Instant::now();
        Ok(known.marker.clone())
    }
}

/// Run `f`, which uses the clipboard. On macOS that leaves autoreleased
/// objects behind, among them the text. The threads this runs on have no pool
/// of their own, and would keep these for as long as they live.
fn pooled<T>(f: impl FnOnce() -> T) -> T {
    #[cfg(target_os = "macos")]
    return objc2::rc::autoreleasepool(|_| f());
    #[cfg(not(target_os = "macos"))]
    f()
}

/// What is on the clipboard, without reading it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Holds {
    Nothing,
    /// At least it says so.
    Text,
    Other,
}

/// What can be told about a copy without reading it. Replaced in tests.
trait Glance: Send + Sync {
    fn marker(&self) -> ChangeMarker;
    /// Only asked where the system has change markers.
    fn holds(&self) -> Holds;
    /// Whether a password manager marked it.
    fn concealed(&self) -> bool;
    /// Whether the Universal Clipboard brought it from another device.
    fn remote(&self) -> bool;
    /// The app in front, if what is copied there stays here.
    fn private_app(&self) -> Option<AppIdent>;
}

/// The clipboard this process uses.
struct ProcessGlance {
    probe: Probe,
    suppression: SuppressionList,
}

impl Glance for ProcessGlance {
    fn marker(&self) -> ChangeMarker {
        self.probe.marker()
    }

    fn holds(&self) -> Holds {
        self.probe.holds()
    }

    fn concealed(&self) -> bool {
        concealed_clipboard(!matches!(self.probe, Probe::System))
    }

    fn remote(&self) -> bool {
        self.probe.remote()
    }

    fn private_app(&self) -> Option<AppIdent> {
        is_suppressed(&self.suppression)
    }
}

/// What is on the clipboard, for the monitor. Replaced in tests.
trait Source {
    fn files(&mut self) -> FilesRead;
    fn image(&mut self) -> Result<ClipboardImage, arboard::Error>;
    fn text(&mut self) -> Result<String, arboard::Error>;
}

/// The clipboard this process uses, opened when it is first read.
struct ProcessClipboard {
    /// Never set with the fake.
    clipboard: Option<Clipboard>,
    fake: Option<FakeClipboard>,
}

impl Source for ProcessClipboard {
    fn files(&mut self) -> FilesRead {
        if self.fake.is_none() && self.clipboard.is_none() {
            match Clipboard::new() {
                Ok(clipboard) => self.clipboard = Some(clipboard),
                Err(e) => {
                    log::debug!("Failed to create clipboard: {e}");
                    return FilesRead::Busy;
                }
            }
        }
        read_files(&mut self.clipboard, self.fake.as_ref())
    }

    fn text(&mut self) -> Result<String, arboard::Error> {
        read_text(&mut self.clipboard, self.fake.as_ref())
    }

    fn image(&mut self) -> Result<ClipboardImage, arboard::Error> {
        read_image(&mut self.clipboard, self.fake.as_ref())
    }
}

enum Content {
    Files(Vec<PathBuf>, Option<String>),
    Image(ClipboardImage),
    Text(String),
    Neither,
}

/// `None` if another program is using the clipboard.
fn read(source: &mut impl Source) -> Option<Content> {
    match source.files() {
        FilesRead::Busy => None,
        // A file copy (Finder, Explorer) may also carry the names as text;
        // the files are offered instead of that text.
        FilesRead::Files(paths) => Some(Content::Files(canonical_paths(paths), source.text().ok())),
        FilesRead::NoFiles => match source.image() {
            Ok(image) => {
                log::trace!(
                    "Clipboard image read: {}x{}, {} bytes",
                    image.width,
                    image.height,
                    image.rgba.len()
                );
                Some(Content::Image(image))
            }
            Err(arboard::Error::ClipboardOccupied) => None,
            Err(_) => match source.text() {
                Ok(text) => {
                    log::trace!("Clipboard text read: {} bytes", text.len());
                    Some(Content::Text(text))
                }
                Err(arboard::Error::ClipboardOccupied) => None,
                Err(e) => {
                    // Clipboard might be empty or contain non-text data
                    log::trace!("Failed to get clipboard text: {e}");
                    Some(Content::Neither)
                }
            },
        },
    }
}

/// A change right after the last one waits for this long. It is not lost.
const DEBOUNCE: Duration = Duration::from_millis(200);
/// On macOS only clearing the clipboard changes the marker, not putting text
/// there, which takes a while if it is long. So nothing, or text that can't be
/// read, may still become text for this long.
const WRITE_TIME: Duration = Duration::from_secs(30);

/// Tells text that is offered to peers from text that is sent to them.
type IsLong = Arc<dyn Fn(&str) -> bool + Send + Sync>;

/// Finds out what was copied, one [`Poller::poll`] at a time.
#[derive(Clone)]
struct Poller {
    watch: ClipboardWatch,
    is_long: IsLong,
    events: Sender<CaptureEvent>,
    /// The clipboard that needs no further attention. Never an unknown one.
    done: Option<ChangeMarker>,
    /// What was there when this program started was read.
    started: bool,
}

impl Poller {
    fn new(watch: ClipboardWatch, is_long: IsLong, events: Sender<CaptureEvent>) -> Self {
        Self {
            watch,
            is_long,
            events,
            done: None,
            started: false,
        }
    }

    /// Whether nothing happened since the last poll. Cheap.
    fn idle(&self) -> bool {
        let watch = &self.watch.0;
        let now = Instant::now();
        let idle = self.done.is_some() && self.done == Some(pooled(|| watch.glance.marker()));
        if idle {
            let mut times = watch.times.lock().unwrap();
            times.looked = now.max(times.looked);
        }
        idle
    }

    /// Blocking. Report what was copied, if it was. Whatever can't be decided
    /// now is left for the next poll.
    fn poll(&mut self, source: &mut impl Source) {
        let event = pooled(|| self.find_copy(source));
        if let Some(event) = event {
            let event = CaptureEvent::Input(Event::Clipboard(event));
            let _ = self.events.blocking_send(event);
        }
    }

    fn find_copy(&mut self, source: &mut impl Source) -> Option<ClipboardEvent> {
        let watch = self.watch.clone();
        let watch = &*watch.0;
        let mut known = watch.known.lock().unwrap();
        let marker = watch.look(&mut known);
        if marker.is_known() {
            if self.done.as_ref() == Some(&marker) {
                return None;
            }
            if known.own == Some(ReadBack::No) {
                known.files = None;
                self.finish(marker);
                return None;
            }
            if known.at_start {
                known.remote = watch.glance.remote();
            }
            if known.own.is_none() && known.verdict.is_none() {
                known.verdict = Some(watch.withheld());
            }
        } else {
            (known.since, known.own, known.verdict) = (Instant::now(), None, None);
            known.at_start = !self.started;
        }
        let text_since = known.text_since;
        if text_since.is_some_and(|at| at.elapsed() <= DEBOUNCE) {
            log::trace!("Clipboard changed but debounced (too recent)");
            return None;
        }
        let arriving = marker.is_known() && known.since.elapsed() < WRITE_TIME;
        drop(known);

        let holds = watch.glance.holds();
        if arriving && holds == Holds::Nothing {
            return None;
        }
        let content = read(source)?;
        // The mark is not there before the content.
        let concealed = watch.glance.concealed();

        // This program writes nothing while this is locked.
        let mut known = watch.known.lock().unwrap();
        if watch.look(&mut known) != marker || known.text_since != text_since {
            log::debug!("clipboard changed while it was read; reading it again");
            return None;
        }
        if concealed {
            known.verdict = Some(Some(Withheld::Concealed));
        }
        let event = match content {
            Content::Neither => {
                if arriving && holds == Holds::Text {
                    return None;
                }
                known.files = None;
                None
            }
            Content::Files(paths, names) => self.files(watch, &mut known, paths, names),
            Content::Image(image) => {
                // A Universal Clipboard image already came from another
                // computer, so RoamKey must not send it around again.
                if known.remote {
                    known.image = Some(KnownImage::of(&image));
                    known.image_withheld = false;
                    None
                } else {
                    self.image(watch, &mut known, &marker, image)
                }
            }
            Content::Text(text) => {
                // Re-copying the same files after other content must emit again.
                known.files = None;
                known.image = None;
                known.image_withheld = false;
                self.text(watch, &mut known, &marker, text)
            }
        };
        if event.is_some() {
            watch.times.lock().unwrap().reported = Some(Reported {
                marker: marker.clone(),
                copied: (!known.at_start).then_some(known.since),
            });
        }
        drop(known);
        self.finish(marker);
        event
    }

    fn finish(&mut self, marker: ChangeMarker) {
        self.done = marker.is_known().then_some(marker);
        self.started = true;
    }

    fn files(
        &self,
        watch: &Watch,
        known: &mut Known,
        paths: Vec<PathBuf>,
        names: Option<String>,
    ) -> Option<ClipboardEvent> {
        if known.files.as_ref() == Some(&paths) {
            return None;
        }
        known.files = Some(paths.clone());
        // Keep the text path from sending those names later.
        if let Some(names) = names {
            known.text = Some(KnownText::of(&names));
            known.text_withheld = false;
        }
        if let Some(why) = watch.verdict(known) {
            why.log("file change");
            return None;
        }
        log::info!("Clipboard changed: {} file(s)", paths.len());
        Some(ClipboardEvent::Files(paths))
    }

    fn text(
        &self,
        watch: &Watch,
        known: &mut Known,
        marker: &ChangeMarker,
        text: String,
    ) -> Option<ClipboardEvent> {
        let is_long = (self.is_long)(&text);
        if known.remote && is_long {
            // RoamKey gets it from where it was copied. There is no telling
            // short text from long text without reading it.
            log::debug!("long text from the Universal Clipboard is left to it");
            return None;
        }
        let this = KnownText::of(&text);
        if known.text.as_ref() == Some(&this) {
            // Copied again, maybe because it did not arrive. If a clipboard
            // manager did it, peers notice that they have the text already.
            let again = marker.is_known() && known.own.is_none() && !known.text_withheld && is_long;
            if !again {
                return None;
            }
        }
        let withheld = watch.verdict(known);
        // Also if it is withheld. Otherwise every poll would find a change,
        // and as soon as the user switches to another app, report it.
        known.text = Some(this);
        known.text_withheld = withheld.is_some();
        known.text_since = Some(Instant::now());
        if !known.at_start && !known.remote {
            let changed = &mut watch.times.lock().unwrap().changed;
            *changed = Some(known.since).max(*changed);
        }
        if let Some(why) = withheld {
            why.log("change");
            return None;
        }
        log::info!("Clipboard changed, length: {} bytes", text.len());
        Some(ClipboardEvent::Text(text))
    }

    fn image(
        &self,
        watch: &Watch,
        known: &mut Known,
        _marker: &ChangeMarker,
        image: ClipboardImage,
    ) -> Option<ClipboardEvent> {
        let this = KnownImage::of(&image);
        if known.image.as_ref() == Some(&this) {
            return None;
        }
        let withheld = watch.verdict(known);
        known.image = Some(this);
        known.image_withheld = withheld.is_some();
        known.text = None;
        known.text_withheld = false;
        known.text_since = Some(Instant::now());
        if !known.at_start && !known.remote {
            let changed = &mut watch.times.lock().unwrap().changed;
            *changed = Some(known.since).max(*changed);
        }
        if let Some(why) = withheld {
            why.log("image change");
            return None;
        }
        log::info!(
            "Clipboard image changed: {}x{}, {} bytes",
            image.width,
            image.height,
            image.rgba.len()
        );
        Some(ClipboardEvent::Image(image))
    }
}

impl Watch {
    /// Why what the clipboard holds stays here. Only asked now if it could
    /// not be found out before reading.
    fn verdict(&self, known: &mut Known) -> Option<Withheld> {
        known.verdict.get_or_insert_with(|| self.withheld()).clone()
    }
}

/// Clipboard monitor that watches for clipboard changes
pub struct ClipboardMonitor {
    event_rx: Receiver<CaptureEvent>,
    _event_tx: Sender<CaptureEvent>,
    watch: ClipboardWatch,
    enabled: Arc<Mutex<bool>>,
}

impl ClipboardMonitor {
    /// Construct without app-source suppression, and for text that is all
    /// short. For callers that don't care about either (CLI smoke tests,
    /// future per-platform unit tests).
    pub fn new() -> Result<Self, CaptureError> {
        Self::with_suppression(SuppressionList::default(), |_| false)
    }

    /// Construct a monitor that consults `suppression` on every clipboard
    /// change and does not report it when [`frontmost_app::frontmost_app()`]
    /// reports an app whose [`AppIdent`] is in the list. Text that `is_long`
    /// is reported again when it is copied again.
    pub fn with_suppression(
        suppression: SuppressionList,
        is_long: impl Fn(&str) -> bool + Send + Sync + 'static,
    ) -> Result<Self, CaptureError> {
        if clipboard_disabled_by_env() {
            return Err(CaptureError::ClipboardDisabled);
        }
        let fake = fake_clipboard_dir().map(|dir| FakeClipboard { dir });
        let watch = ClipboardWatch::new(suppression);
        let open = move || ProcessClipboard {
            clipboard: None,
            fake: fake.clone(),
        };
        Ok(Self::start(watch, open, Arc::new(is_long)))
    }

    /// Monitor the fake clipboard (L10) in `dir`, whatever the environment
    /// says.
    pub fn in_directory(
        dir: PathBuf,
        is_long: impl Fn(&str) -> bool + Send + Sync + 'static,
    ) -> Self {
        let watch = ClipboardWatch::in_directory(dir.clone());
        let open = move || ProcessClipboard {
            clipboard: None,
            fake: Some(FakeClipboard { dir: dir.clone() }),
        };
        Self::start(watch, open, Arc::new(is_long))
    }

    /// `open` gives access to the clipboard for one poll.
    fn start<S: Source + Send + 'static>(
        watch: ClipboardWatch,
        open: impl Fn() -> S + Send + 'static,
        is_long: IsLong,
    ) -> Self {
        let (event_tx, event_rx) = mpsc::channel(16);
        let enabled = Arc::new(Mutex::new(true));
        let enabled_clone = enabled.clone();
        let mut poller = Poller::new(watch.clone(), is_long, event_tx.clone());

        // Spawn monitoring task. Cadence: 100 ms on macOS; 500 ms elsewhere.
        // Tighter cadence on macOS shrinks the frontmost-app suppression race
        // window from 500 ms → 100 ms — the user would have to Cmd+Tab faster
        // than human reaction time after copying to defeat the check.
        #[cfg(target_os = "macos")]
        const POLL_MS: u64 = 100;
        #[cfg(not(target_os = "macos"))]
        const POLL_MS: u64 = 500;

        tokio::spawn(async move {
            let mut check_interval = interval(Duration::from_millis(POLL_MS));
            loop {
                check_interval.tick().await;

                // Check if enabled
                let is_enabled = {
                    let enabled = enabled_clone.lock().unwrap();
                    *enabled
                };
                if !is_enabled || poller.idle() {
                    continue;
                }

                let (mut next, watch) = (poller.clone(), poller.watch.clone());
                let mut source = open();
                let mut poll = spawn_blocking(move || {
                    next.poll(&mut source);
                    next
                });
                loop {
                    tokio::select! {
                        result = &mut poll => {
                            if let Ok(next) = result {
                                poller = next;
                            }
                            break;
                        }
                        // Reading may take seconds. When, and in which app,
                        // something else is copied meanwhile matters.
                        _ = check_interval.tick() => {
                            let watch = watch.clone();
                            let _ = spawn_blocking(move || watch.look()).await;
                        }
                    }
                }
            }
        });

        Self {
            event_rx,
            _event_tx: event_tx,
            watch,
            enabled,
        }
    }

    /// Receive the next clipboard event
    pub async fn recv(&mut self) -> Option<CaptureEvent> {
        self.event_rx.recv().await
    }

    /// Enable clipboard monitoring
    pub fn enable(&self) {
        let mut enabled = self.enabled.lock().unwrap();
        *enabled = true;
        log::info!("Clipboard monitoring enabled");
    }

    /// Disable clipboard monitoring
    pub fn disable(&self) {
        let mut enabled = self.enabled.lock().unwrap();
        *enabled = false;
        log::info!("Clipboard monitoring disabled");
    }

    /// What is known about the clipboard, which writes have to be recorded with.
    pub fn watch(&self) -> ClipboardWatch {
        self.watch.clone()
    }
}

/// Resolve symlinks (e.g. `/var` → `/private/var`) so file lists we
/// wrote compare equal to what the pasteboard hands back.
#[cfg(not(windows))]
fn canonical_paths(paths: Vec<PathBuf>) -> Vec<PathBuf> {
    paths
        .into_iter()
        .map(|p| p.canonicalize().unwrap_or(p))
        .collect()
}

/// Resolve the folders only: a copied symlink or junction must stay the link
/// itself instead of turning into its target.
#[cfg(windows)]
fn canonical_paths(paths: Vec<PathBuf>) -> Vec<PathBuf> {
    paths
        .into_iter()
        .map(|path| {
            let resolved = path
                .parent()
                .zip(path.file_name())
                .and_then(|(parent, name)| Some(parent.canonicalize().ok()?.join(name)));
            resolved.unwrap_or(path)
        })
        .collect()
}

/// Concealed-type probe that never reads the real pasteboard while the L10
/// fake clipboard is active (the fake has no concealed types).
fn concealed_clipboard(fake_active: bool) -> bool {
    !fake_active && is_concealed_clipboard()
}

/// macOS password managers stamp `org.nspasteboard.ConcealedType`
/// on the general pasteboard so cooperating apps skip syncing
/// passwords. Returns `true` when that UTI is present on the
/// current pasteboard contents. Always `false` on non-macOS.
///
/// This is the standard "nspasteboard.com" convention — see
/// <https://nspasteboard.org/>.
fn is_concealed_clipboard() -> bool {
    system_clipboard_has_type("org.nspasteboard.ConcealedType")
}

/// Whether macOS brought the contents from another device with the same Apple
/// account (Universal Clipboard). The type is not documented; Maccy relies on
/// it too.
fn is_remote_clipboard() -> bool {
    system_clipboard_has_type("com.apple.is-remote-clipboard")
}

#[cfg(target_os = "macos")]
fn system_clipboard_has_type(name: &str) -> bool {
    use objc2_app_kit::NSPasteboard;
    use objc2_foundation::NSString;

    let pasteboard = NSPasteboard::generalPasteboard();
    let Some(types) = pasteboard.types() else {
        return false;
    };
    let name = NSString::from_str(name);
    types.iter().any(|t| t.isEqualToString(&name))
}

#[cfg(not(target_os = "macos"))]
fn system_clipboard_has_type(_: &str) -> bool {
    false
}

/// If [`frontmost_app::frontmost_app()`] reports an app whose ident
/// is in the suppression list, return that ident. Otherwise return
/// `None`. Snapshotting the lock guard short keeps us from holding
/// the mutex across the platform call (which on Linux can shell
/// out to hyprctl/swaymsg).
fn is_suppressed(list: &SuppressionList) -> Option<AppIdent> {
    let snapshot: Vec<AppIdent> = {
        let Ok(guard) = list.lock() else {
            log::debug!("clipboard suppression: lock poisoned");
            return None;
        };
        if guard.is_empty() {
            log::debug!("clipboard suppression: list is empty");
            return None;
        }
        guard.iter().cloned().collect()
    };
    let active = frontmost_app::frontmost_app();
    log::debug!("clipboard suppression check: list={snapshot:?} active={active:?}");
    let active = active?;
    snapshot.into_iter().find(|s| s.matches(&active))
}

#[cfg(all(test, any(windows, target_os = "macos")))]
mod tests {
    use super::*;

    #[cfg(windows)]
    #[test]
    fn copied_links_keep_their_own_path() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        std::fs::create_dir(root.join("target")).unwrap();
        std::fs::write(root.join("target").join("a.txt"), "a").unwrap();
        // Relative names, because `cmd` does not take `\\?\` paths. Junctions
        // need no administrator.
        let made = std::process::Command::new("cmd")
            .args(["/c", "mklink", "/J", "link", "target"])
            .current_dir(dir.path())
            .output()
            .unwrap();
        assert!(made.status.success(), "{made:?}");

        let copied = ["target", "link", r"link\a.txt"].map(|name| dir.path().join(name));
        let paths = canonical_paths(copied.to_vec());
        assert_eq!(paths[0], root.join("target"));
        assert_eq!(paths[1], root.join("link"), "not its target");
        assert_eq!(paths[2], root.join("target").join("a.txt"));
        // Stable, or our own clipboard writes would be offered back.
        assert_eq!(canonical_paths(paths.clone()), paths);
        std::fs::remove_dir(root.join("link")).unwrap();
    }

    #[cfg(windows)]
    #[test]
    fn a_drive_root_stays_as_it_is() {
        let root = vec![PathBuf::from(r"C:\")];
        assert_eq!(canonical_paths(root.clone()), root);
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn copied_links_are_resolved_on_macos() {
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("target");
        std::fs::write(&target, "a").unwrap();
        let link = dir.path().join("link");
        std::os::unix::fs::symlink(&target, &link).unwrap();
        assert_eq!(
            canonical_paths(vec![link]),
            [target.canonicalize().unwrap()]
        );
    }
}

#[cfg(test)]
mod no_clipboard_tests {
    use super::no_clipboard_value_disables as f;

    #[test]
    fn env_value_decides_whether_clipboard_is_disabled() {
        assert!(!f(None));
        assert!(!f(Some("")));
        assert!(!f(Some("0")));
        assert!(f(Some("1")));
        assert!(f(Some("true")));
        assert!(f(Some("yes")));
        assert!(f(Some("00")));
    }
}

#[cfg(test)]
mod fake_clipboard_tests {
    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("roamkey-fake-clip-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn env_value_selects_fake_directory() {
        assert_eq!(fake_clipboard_dir_from(None), None);
        assert_eq!(fake_clipboard_dir_from(Some("")), None);
        assert_eq!(
            fake_clipboard_dir_from(Some("/tmp/x")),
            Some(PathBuf::from("/tmp/x"))
        );
    }

    #[test]
    fn file_lines_skip_blanks_and_carriage_returns() {
        let paths = parse_file_lines("/a/b\r\n\n  \n/c d/e\n");
        assert_eq!(paths, vec![PathBuf::from("/a/b"), PathBuf::from("/c d/e")]);
        assert!(parse_file_lines("").is_empty());
    }

    #[test]
    fn fake_reads_text_and_files_from_directory() {
        let dir = temp_dir("read");
        let fake = FakeClipboard { dir: dir.clone() };
        assert_eq!(fake.read_files(), None);
        assert_eq!(fake.read_text(), None);

        std::fs::write(dir.join("text"), "hello").unwrap();
        std::fs::write(dir.join("files"), "/x/one\n/x/two\n").unwrap();
        assert_eq!(fake.read_text().as_deref(), Some("hello"));
        assert_eq!(
            fake.read_files(),
            Some(vec![PathBuf::from("/x/one"), PathBuf::from("/x/two")])
        );

        // An emptied `files` means "no files on the clipboard".
        std::fs::write(dir.join("files"), "").unwrap();
        assert_eq!(fake.read_files(), None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn read_helpers_use_fake_without_system_clipboard() {
        let dir = temp_dir("helpers");
        std::fs::write(dir.join("text"), "t").unwrap();
        let fake = FakeClipboard { dir: dir.clone() };
        // No `arboard::Clipboard` is ever created: the slot stays `None`.
        let mut slot: Option<Clipboard> = None;
        assert_eq!(read_text(&mut slot, Some(&fake)).unwrap(), "t");
        assert!(matches!(
            read_files(&mut slot, Some(&fake)),
            FilesRead::NoFiles
        ));
        std::fs::write(dir.join("files"), "/p\n").unwrap();
        assert!(matches!(
            read_files(&mut slot, Some(&fake)),
            FilesRead::Files(p) if p == vec![PathBuf::from("/p")]
        ));
        assert!(slot.is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn fake_clipboard_is_never_reported_concealed() {
        // Must hold on every platform, whatever the real pasteboard holds.
        assert!(!concealed_clipboard(true));
    }

    #[test]
    fn signature_changes_when_a_file_is_rewritten() {
        let dir = temp_dir("sig");
        let fake = FakeClipboard { dir: dir.clone() };
        let empty = fake.signature();
        assert_eq!(empty, (None, None, None));
        std::fs::write(dir.join("text"), "a").unwrap();
        let one = fake.signature();
        assert_ne!(one, empty);
        std::fs::write(dir.join("text"), "ab").unwrap();
        assert_ne!(fake.signature(), one);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn markers_differ_once_the_clipboard_was_written() {
        let dir = temp_dir("marker");
        let probe = Probe::Fake(FakeClipboard { dir: dir.clone() });
        let before = probe.marker();
        assert!(!before.changed_until(&probe.marker()));
        std::fs::write(dir.join("text"), "a").unwrap();
        assert!(before.changed_until(&probe.marker()));
        // Where the system can't tell, nothing counts as a change.
        let unknown = Probe::Disabled.marker();
        assert!(!unknown.changed_until(&probe.marker()));
        assert!(!before.changed_until(&unknown));
        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[cfg(test)]
mod poll_tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};
    use tempfile::TempDir;
    use tokio::sync::mpsc::error::TryRecvError;

    /// A computer whose clipboard is polled by hand. Text of more than ten
    /// bytes is long.
    struct Computer {
        dir: TempDir,
        watch: ClipboardWatch,
        poller: Poller,
        events: Receiver<CaptureEvent>,
        /// Name of the app in front, if it is on the list.
        app: Arc<Mutex<Option<&'static str>>>,
        concealed: Arc<AtomicBool>,
        remote: Arc<AtomicBool>,
        /// Instead of what there is.
        holds: Arc<Mutex<Option<Holds>>>,
    }

    struct FakeGlance {
        probe: Probe,
        app: Arc<Mutex<Option<&'static str>>>,
        concealed: Arc<AtomicBool>,
        remote: Arc<AtomicBool>,
        holds: Arc<Mutex<Option<Holds>>>,
    }

    impl Glance for FakeGlance {
        fn marker(&self) -> ChangeMarker {
            self.probe.marker()
        }

        fn holds(&self) -> Holds {
            let holds = *self.holds.lock().unwrap();
            holds.unwrap_or_else(|| self.probe.holds())
        }

        fn concealed(&self) -> bool {
            self.concealed.load(Ordering::SeqCst)
        }

        fn remote(&self) -> bool {
            self.remote.load(Ordering::SeqCst)
        }

        fn private_app(&self) -> Option<AppIdent> {
            let app = *self.app.lock().unwrap();
            app.map(|name| AppIdent::MacBundle(name.into()))
        }
    }

    const LONG: &str = "a text of more than ten bytes";

    /// Reading takes a while, during which `meanwhile` happens.
    struct Slow<'a> {
        fake: FakeClipboard,
        /// There is no text yet.
        empty: bool,
        reads: usize,
        meanwhile: Option<&'a dyn Fn()>,
    }

    impl Source for Slow<'_> {
        fn files(&mut self) -> FilesRead {
            read_files(&mut None, Some(&self.fake))
        }

        fn image(&mut self) -> Result<ClipboardImage, arboard::Error> {
            read_image(&mut None, Some(&self.fake))
        }

        fn text(&mut self) -> Result<String, arboard::Error> {
            self.reads += 1;
            if self.empty {
                return Err(arboard::Error::ContentNotAvailable);
            }
            let text = read_text(&mut None, Some(&self.fake));
            if let Some(meanwhile) = self.meanwhile.take() {
                meanwhile();
            }
            text
        }
    }

    impl Computer {
        /// After the first poll, with an empty clipboard.
        fn new() -> Self {
            Self::with_probe(|fake| Probe::Fake(fake.clone()))
        }

        fn with_probe(probe: impl Fn(&FakeClipboard) -> Probe) -> Self {
            let dir = tempfile::tempdir().unwrap();
            let fake = FakeClipboard {
                dir: dir.path().to_owned(),
            };
            let app: Arc<Mutex<Option<&'static str>>> = Default::default();
            let (concealed, remote): (Arc<AtomicBool>, Arc<AtomicBool>) = Default::default();
            let holds: Arc<Mutex<Option<Holds>>> = Default::default();
            let watch = ClipboardWatch::with(FakeGlance {
                probe: probe(&fake),
                app: app.clone(),
                concealed: concealed.clone(),
                remote: remote.clone(),
                holds: holds.clone(),
            });
            let (tx, events) = mpsc::channel(16);
            let is_long: IsLong = Arc::new(|text| text.len() > 10);
            Self {
                dir,
                poller: Poller {
                    started: true,
                    ..Poller::new(watch.clone(), is_long, tx)
                },
                watch,
                events,
                app,
                concealed,
                remote,
                holds,
            }
        }

        fn copy(&self, text: &str) {
            // Longer than the time stamps of some file systems are coarse.
            std::thread::sleep(Duration::from_millis(10));
            std::fs::write(self.dir.path().join("text"), text).unwrap();
        }

        fn copy_image(&self, image: &ClipboardImage) {
            std::thread::sleep(Duration::from_millis(10));
            let mut bytes = Vec::with_capacity(16 + image.rgba.len());
            bytes.extend_from_slice(&(image.width as u64).to_le_bytes());
            bytes.extend_from_slice(&(image.height as u64).to_le_bytes());
            bytes.extend_from_slice(&image.rgba);
            std::fs::write(self.dir.path().join("image"), bytes).unwrap();
        }

        fn switch_to(&self, app: Option<&'static str>) {
            *self.app.lock().unwrap() = app;
        }

        /// This program puts text on the clipboard.
        fn write(&self, text: &str, read_back: ReadBack) -> ChangeMarker {
            let write = || {
                self.copy(text);
                Ok::<_, ()>(())
            };
            self.watch.record_text(text, read_back, write).unwrap()
        }

        fn rest(&self) {
            rest(&self.watch);
        }

        /// What one poll reports, and how often it reads text.
        fn poll_during(&mut self, meanwhile: Option<&dyn Fn()>) -> (Vec<ClipboardEvent>, usize) {
            self.poll_with(meanwhile, None)
        }

        /// The marker has changed, but the clipboard has only `holds`.
        fn poll_when(&mut self, holds: Holds) -> (Vec<ClipboardEvent>, usize) {
            self.poll_with(None, Some(holds))
        }

        fn poll_with(
            &mut self,
            meanwhile: Option<&dyn Fn()>,
            holds: Option<Holds>,
        ) -> (Vec<ClipboardEvent>, usize) {
            let mut source = Slow {
                fake: FakeClipboard {
                    dir: self.dir.path().to_owned(),
                },
                empty: holds.is_some(),
                reads: 0,
                meanwhile,
            };
            *self.holds.lock().unwrap() = holds;
            self.poller.poll(&mut source);
            *self.holds.lock().unwrap() = None;
            let mut events = Vec::new();
            loop {
                match self.events.try_recv() {
                    Ok(CaptureEvent::Input(Event::Clipboard(event))) => events.push(event),
                    Ok(other) => panic!("{other:?}"),
                    Err(e) => {
                        assert_eq!(e, TryRecvError::Empty);
                        return (events, source.reads);
                    }
                }
            }
        }

        fn poll(&mut self) -> Vec<ClipboardEvent> {
            self.poll_during(None).0
        }

        /// What is reported once everything is settled.
        fn settle(&mut self) -> Vec<ClipboardEvent> {
            let mut events = Vec::new();
            for _ in 0..4 {
                self.rest();
                events.extend(self.poll());
            }
            events
        }
    }

    /// The debounce time is over.
    fn rest(watch: &ClipboardWatch) {
        watch.0.known.lock().unwrap().text_since = Instant::now().checked_sub(DEBOUNCE * 2);
    }

    fn text(text: &str) -> Vec<ClipboardEvent> {
        vec![ClipboardEvent::Text(text.into())]
    }

    fn image() -> Vec<ClipboardEvent> {
        vec![ClipboardEvent::Image(ClipboardImage {
            width: 2,
            height: 1,
            rgba: vec![1, 2, 3, 4, 5, 6, 7, 8],
        })]
    }

    #[test]
    fn a_copied_image_is_reported_once_and_not_as_text() {
        let mut computer = Computer::new();
        computer.copy_image(&ClipboardImage {
            width: 2,
            height: 1,
            rgba: vec![1, 2, 3, 4, 5, 6, 7, 8],
        });
        assert_eq!(computer.settle(), image());
        assert!(computer.poller.idle());
        assert_eq!(computer.poll(), []);
    }

    #[test]
    fn a_copy_is_reported_once() {
        let mut computer = Computer::new();
        computer.copy("one");
        assert_eq!(computer.settle(), text("one"));
        assert!(computer.poller.idle());
        // Copied again: still nothing new, and it was read to find out.
        computer.copy("one");
        assert!(!computer.poller.idle());
        assert_eq!(computer.poll_during(None), (vec![], 1));
        assert_eq!(computer.poll_during(None), (vec![], 0));
        computer.copy("two");
        assert_eq!(computer.settle(), text("two"));
    }

    #[test]
    fn a_later_write_is_not_undone_by_what_was_being_read() {
        let mut computer = Computer::new();
        // Another program put it there; it takes seconds to read.
        computer.copy(LONG);
        let (watch, path) = (computer.watch.clone(), computer.dir.path().join("text"));
        let write = move || {
            let write = || std::fs::write(&path, "newer");
            watch.record_text("newer", ReadBack::Yes, write).unwrap();
            // Reading takes much longer.
            rest(&watch);
        };
        assert_eq!(computer.poll_during(Some(&write)), (vec![], 1));
        assert_eq!(computer.settle(), []);
    }

    #[test]
    fn what_is_copied_during_a_read_is_reported_afterwards() {
        let mut computer = Computer::new();
        computer.copy(LONG);
        let path = computer.dir.path().join("text");
        let copy = || std::fs::write(&path, "newer").unwrap();
        assert_eq!(computer.poll_during(Some(&copy)), (vec![], 1));
        assert_eq!(computer.settle(), text("newer"));
    }

    #[test]
    fn debounce_only_delays() {
        let mut computer = Computer::new();
        computer.copy("one");
        assert_eq!(computer.poll(), text("one"));
        computer.copy("two");
        // Too early: not even read.
        assert_eq!(computer.poll_during(None), (vec![], 0));
        assert!(!computer.poller.idle());
        assert_eq!(computer.settle(), text("two"));
    }

    #[test]
    fn switching_apps_while_a_private_copy_is_read_does_not_reveal_it() {
        let mut computer = Computer::new();
        computer.copy("one");
        assert_eq!(computer.settle(), text("one"));
        for private in ["secret", LONG] {
            computer.switch_to(Some("private"));
            computer.copy(private);
            computer.rest();
            let app = computer.app.clone();
            let switch = move || *app.lock().unwrap() = None;
            assert_eq!(computer.poll_during(Some(&switch)), (vec![], 1));
            assert_eq!(computer.settle(), []);
            // Not even if a clipboard manager writes it once more.
            computer.copy(private);
            assert_eq!(computer.settle(), []);
        }
    }

    #[test]
    fn the_first_verdict_about_a_copy_stays() {
        let mut computer = Computer::new();
        computer.copy("one");
        assert_eq!(computer.poll(), text("one"));
        computer.switch_to(Some("private"));
        computer.copy("secret");
        // Debounced. The next poll is for the same marker.
        assert_eq!(computer.poll(), []);
        computer.switch_to(None);
        assert_eq!(computer.settle(), []);
        // And the other way round.
        computer.copy("public");
        assert_eq!(computer.poll(), text("public"));
        computer.copy("public 2");
        assert_eq!(computer.poll(), []);
        computer.switch_to(Some("private"));
        assert_eq!(computer.settle(), text("public 2"));
    }

    /// The monitor looks while it reads.
    #[test]
    fn a_private_copy_during_a_read_is_recognized_when_it_happens() {
        let mut computer = Computer::new();
        computer.copy(LONG);
        let (watch, app) = (computer.watch.clone(), computer.app.clone());
        let path = computer.dir.path().join("text");
        let private = move || {
            *app.lock().unwrap() = Some("private");
            std::fs::write(&path, "secret").unwrap();
            watch.look();
            *app.lock().unwrap() = None;
        };
        assert_eq!(computer.poll_during(Some(&private)), (vec![], 1));
        assert_eq!(computer.settle(), []);
    }

    #[test]
    fn long_text_that_is_copied_again_is_reported_again() {
        let mut computer = Computer::new();
        for _ in 0..2 {
            computer.copy(LONG);
            assert_eq!(computer.settle(), text(LONG));
        }
        let reported = computer.watch.reported().unwrap();
        assert_eq!(reported.marker, computer.watch.look());
    }

    #[test]
    fn what_this_program_writes_is_not_reported() {
        let mut computer = Computer::new();
        computer.write(LONG, ReadBack::No);
        computer.rest();
        // Would take seconds.
        assert_eq!(computer.poll_during(None), (vec![], 0));
        assert!(computer.poller.idle());
        // Short text is read, in case something was copied just then.
        computer.write("short", ReadBack::Yes);
        computer.rest();
        assert_eq!(computer.poll_during(None), (vec![], 1));
        assert!(computer.poller.idle());
        assert_eq!(computer.watch.changed_at(), None);
        // Written once more by a clipboard manager.
        computer.copy("short");
        assert_eq!(computer.settle(), []);
    }

    #[test]
    fn a_failed_write_changes_nothing() {
        let mut computer = Computer::new();
        computer.copy(LONG);
        assert_eq!(computer.settle(), text(LONG));
        let write = || Err("busy");
        let failed = computer.watch.record_text("other", ReadBack::No, write);
        assert_eq!(failed.unwrap_err(), "busy");
        assert_eq!(computer.settle(), []);
        computer.copy("other");
        assert_eq!(computer.settle(), text("other"));
    }

    #[test]
    fn files_written_here_are_not_reported_but_copied_ones_are() {
        let mut computer = Computer::new();
        let files = computer.dir.path().join("files");
        let copied = computer.dir.path().canonicalize().unwrap().join("text");
        let list = copied.to_str().unwrap();
        std::fs::write(&copied, "names").unwrap();
        let write = || std::fs::write(&files, list);
        let paths = vec![copied.clone()];
        computer.watch.record_files(paths, write).unwrap();
        assert_eq!(computer.settle(), []);
        // Other content in between.
        std::fs::remove_file(&files).unwrap();
        std::fs::write(&copied, "").unwrap();
        computer.settle();
        std::fs::write(&files, list).unwrap();
        assert_eq!(computer.settle(), [ClipboardEvent::Files(vec![copied])]);
    }

    /// Like on macOS: the marker changes when the clipboard is cleared, and
    /// long text only follows a few hundred milliseconds later.
    #[test]
    fn text_that_follows_the_change_marker_is_waited_for() {
        let mut computer = Computer::new();
        computer.copy(LONG);
        for _ in 0..5 {
            // Not even read.
            assert_eq!(computer.poll_when(Holds::Nothing), (vec![], 0));
            // Announced, but not there yet.
            assert_eq!(computer.poll_when(Holds::Text), (vec![], 1));
            assert!(!computer.poller.idle());
        }
        // The time it was copied, not the time it arrived.
        let copied = computer.watch.changed_at().unwrap();
        assert_eq!(computer.poll(), text(LONG));
        assert_eq!(computer.watch.reported().unwrap().copied, Some(copied));
        assert_eq!(computer.settle(), []);
        assert!(computer.poller.idle());
    }

    #[test]
    fn nothing_is_not_waited_for_forever() {
        for holds in [Holds::Nothing, Holds::Text] {
            let mut computer = Computer::new();
            computer.copy(LONG);
            assert_eq!(computer.poll_when(holds).0, []);
            assert!(!computer.poller.idle());
            let long_ago = Instant::now().checked_sub(WRITE_TIME).unwrap();
            computer.watch.0.known.lock().unwrap().since = long_ago;
            assert_eq!(computer.poll_when(holds).0, []);
            assert!(computer.poller.idle());
        }
    }

    #[test]
    fn a_picture_is_no_text_to_wait_for() {
        let mut computer = Computer::new();
        computer.copy("picture");
        assert_eq!(computer.poll_when(Holds::Other).0, []);
        assert!(computer.poller.idle());
    }

    #[test]
    fn a_late_password_mark_counts_as_much_as_an_early_one() {
        for early in [true, false] {
            let mut computer = Computer::new();
            computer.concealed.store(early, Ordering::SeqCst);
            computer.copy("password");
            assert_eq!(computer.poll_when(Holds::Nothing).0, []);
            computer.concealed.store(!early, Ordering::SeqCst);
            assert_eq!(computer.settle(), []);
            computer.concealed.store(false, Ordering::SeqCst);
            assert_eq!(computer.settle(), []);
        }
        // The app that was in front when the clipboard was cleared.
        let mut computer = Computer::new();
        computer.switch_to(Some("private"));
        computer.copy(LONG);
        assert_eq!(computer.poll_when(Holds::Nothing).0, []);
        computer.switch_to(None);
        assert_eq!(computer.settle(), []);
    }

    #[test]
    fn a_long_write_of_this_program_is_not_seen_half_done() {
        let mut computer = Computer::new();
        let (watch, path) = (computer.watch.clone(), computer.dir.path().join("text"));
        let (cleared, wait) = std::sync::mpsc::channel();
        let writer = std::thread::spawn(move || {
            let write = || {
                std::fs::write(&path, "")?;
                cleared.send(()).unwrap();
                std::thread::sleep(Duration::from_millis(50));
                std::fs::write(&path, LONG)
            };
            watch.record_text(LONG, ReadBack::No, write).unwrap();
        });
        wait.recv().unwrap();
        assert!(!computer.poller.idle());
        assert_eq!(computer.poll_during(None), (vec![], 0));
        writer.join().unwrap();
        computer.rest();
        assert_eq!(computer.poll_during(None), (vec![], 0));
        assert!(computer.poller.idle());
        assert_eq!(computer.watch.changed_at(), None);
    }

    #[test]
    fn the_time_of_a_copy_is_known_without_reading_it() {
        let mut computer = Computer::new();
        computer.copy("before");
        computer.settle();
        let before = Instant::now();
        assert!(computer.poller.idle());
        computer.switch_to(Some("private"));
        computer.copy("private");
        // The program's own write comes right after it.
        computer.write(LONG, ReadBack::No);
        let changed = computer.watch.changed_at().unwrap();
        assert!(changed >= before && changed < Instant::now());
        assert_eq!(computer.settle(), []);
        assert_eq!(computer.watch.changed_at(), Some(changed));
    }

    /// Like on Linux.
    #[test]
    fn without_markers_every_poll_reads() {
        let mut computer = Computer::with_probe(|_| Probe::Disabled);
        computer.copy(LONG);
        computer.rest();
        assert_eq!(computer.poll_during(None), (text(LONG), 1));
        let changed = computer.watch.changed_at();
        assert!(changed.is_some());
        computer.rest();
        assert_eq!(computer.poll_during(None), (vec![], 1));
        assert_eq!(computer.watch.changed_at(), changed);
        // Written meanwhile: what was read is outdated.
        computer.copy("copied");
        computer.rest();
        let (watch, path) = (computer.watch.clone(), computer.dir.path().join("text"));
        let write = move || {
            let write = || std::fs::write(&path, "newer");
            watch.record_text("newer", ReadBack::Yes, write).unwrap();
            // Reading takes much longer.
            rest(&watch);
        };
        assert_eq!(computer.poll_during(Some(&write)), (vec![], 1));
        assert_eq!(computer.settle(), []);
        // Withheld only while the app is in front, but then for good.
        computer.switch_to(Some("private"));
        computer.copy("secret");
        computer.rest();
        assert_eq!(computer.poll(), []);
        computer.switch_to(None);
        assert_eq!(computer.settle(), []);
    }

    #[tokio::test]
    async fn the_monitor_reports_what_is_copied() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("text"), "at the start").unwrap();
        let mut monitor =
            ClipboardMonitor::in_directory(dir.path().to_owned(), |text| text.len() > 10);
        async fn next(monitor: &mut ClipboardMonitor) -> Vec<ClipboardEvent> {
            let event = tokio::time::timeout(Duration::from_secs(10), monitor.recv());
            match event.await.expect("a report") {
                Some(CaptureEvent::Input(Event::Clipboard(event))) => vec![event],
                other => panic!("{other:?}"),
            }
        }
        assert_eq!(next(&mut monitor).await, text("at the start"));
        // When that was copied is not known.
        assert_eq!(monitor.watch().changed_at(), None);
        assert_eq!(monitor.watch().reported().unwrap().copied, None);
        std::fs::write(dir.path().join("text"), "and later on").unwrap();
        assert_eq!(next(&mut monitor).await, text("and later on"));
        let changed = monitor.watch().changed_at();
        assert!(changed.is_some());
        assert_eq!(monitor.watch().reported().unwrap().copied, changed);
    }

    /// A clipboard that can only be read to the end once that is allowed.
    struct Blocked(FakeClipboard, Arc<AtomicBool>);

    impl Source for Blocked {
        fn files(&mut self) -> FilesRead {
            read_files(&mut None, Some(&self.0))
        }

        fn image(&mut self) -> Result<ClipboardImage, arboard::Error> {
            read_image(&mut None, Some(&self.0))
        }

        fn text(&mut self) -> Result<String, arboard::Error> {
            let text = read_text(&mut None, Some(&self.0));
            // Not forever, or a failed test would never end.
            let start = Instant::now();
            while !self.1.load(Ordering::SeqCst) && start.elapsed() < Duration::from_secs(20) {
                std::thread::sleep(Duration::from_millis(5));
            }
            text
        }
    }

    /// When something was copied after `since`, which the monitor finds out.
    async fn changed_after(watch: &ClipboardWatch, since: Option<Instant>) -> Option<Instant> {
        let start = Instant::now();
        while watch.changed_at() == since {
            assert!(start.elapsed() < Duration::from_secs(10), "it doesn't look");
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        watch.changed_at()
    }

    #[tokio::test]
    async fn the_monitor_keeps_looking_while_it_reads() {
        let computer = Computer::new();
        computer.copy(LONG);
        let done = Arc::new(AtomicBool::new(false));
        let (dir, may_end) = (computer.dir.path().to_owned(), done.clone());
        let open = move || Blocked(FakeClipboard { dir: dir.clone() }, may_end.clone());
        let is_long: IsLong = Arc::new(|text| text.len() > 10);
        let watch = computer.watch.clone();
        let mut monitor = ClipboardMonitor::start(watch.clone(), open, is_long);
        let long = changed_after(&watch, None).await;
        // Copied in a private app, which is left before the read is over.
        computer.switch_to(Some("private"));
        computer.copy("secret");
        changed_after(&watch, long).await;
        // The app is asked for with this locked.
        drop(watch.0.known.lock().unwrap());
        computer.switch_to(None);
        done.store(true, Ordering::SeqCst);

        tokio::time::sleep(Duration::from_millis(1500)).await;
        assert!(monitor.event_rx.try_recv().is_err());
        computer.copy("public");
        let event = tokio::time::timeout(Duration::from_secs(10), monitor.recv());
        let Some(CaptureEvent::Input(Event::Clipboard(event))) = event.await.unwrap() else {
            panic!("something else")
        };
        assert_eq!(event, ClipboardEvent::Text("public".into()));
    }

    #[test]
    fn the_universal_clipboard_does_not_count_as_a_copy() {
        let mut computer = Computer::new();
        computer.copy("copied");
        assert_eq!(computer.settle(), text("copied"));
        let copied = computer.watch.changed_at();
        assert!(copied.is_some());

        computer.remote.store(true, Ordering::SeqCst);
        computer.copy(LONG);
        assert_eq!(computer.settle(), [], "too long to be reported");
        assert!(computer.poller.idle());
        assert_eq!(computer.watch.changed_at(), copied);
        // As before.
        computer.copy("short");
        assert_eq!(computer.settle(), text("short"));
        assert_eq!(computer.watch.changed_at(), copied);

        // Copied here at last, even if it is the same text.
        computer.copy(LONG);
        assert_eq!(computer.settle(), []);
        computer.remote.store(false, Ordering::SeqCst);
        computer.copy(LONG);
        assert_eq!(computer.settle(), text(LONG));
        assert!(computer.watch.changed_at() > copied);
    }

    #[test]
    fn a_copy_right_before_the_universal_clipboard_is_not_forgotten() {
        let computer = Computer::new();
        computer.copy("private");
        computer.watch.look();
        let copied = computer.watch.changed_at();
        assert!(copied.is_some());
        computer.remote.store(true, Ordering::SeqCst);
        for text in [LONG, "short"] {
            computer.copy(text);
            computer.watch.look();
            assert_eq!(computer.watch.changed_at(), copied);
        }
    }

    /// The mark comes with the contents, after the marker has changed.
    #[test]
    fn a_late_mark_of_the_universal_clipboard_is_seen() {
        let mut computer = Computer::new();
        computer.copy(LONG);
        assert_eq!(computer.poll_when(Holds::Nothing), (vec![], 0));
        // For all that is known, it was copied here.
        assert!(computer.watch.changed_at().is_some());
        computer.remote.store(true, Ordering::SeqCst);
        assert_eq!(computer.settle(), []);
        assert_eq!(computer.watch.changed_at(), None);
        // And if there is no mark, it stays that way.
        computer.remote.store(false, Ordering::SeqCst);
        computer.copy(LONG);
        assert_eq!(computer.poll_when(Holds::Nothing), (vec![], 0));
        let copied = computer.watch.changed_at();
        assert!(copied.is_some());
        assert_eq!(computer.settle(), text(LONG));
        assert_eq!(computer.watch.changed_at(), copied);
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn what_macos_leaves_behind_is_freed_at_once() {
        use objc2::rc::{Retained, Weak};
        use objc2::runtime::NSObject;

        std::thread::spawn(|| {
            let object = NSObject::new();
            let left = Weak::from_retained(&object);
            pooled(|| _ = Retained::autorelease_ptr(object));
            assert!(left.load().is_none());
        })
        .join()
        .unwrap();
    }

    #[test]
    fn long_text_is_not_kept_but_recognized() {
        let long = "x".repeat(KnownText::SHORT + 1);
        assert!(KnownText::of(&long) == KnownText::of(&long));
        assert!(matches!(KnownText::of(&long), KnownText::Long(..)));
        let other = "x".repeat(KnownText::SHORT) + "y";
        assert!(KnownText::of(&long) != KnownText::of(&other));
        assert!(KnownText::of("a") != KnownText::of("b"));
    }
}
