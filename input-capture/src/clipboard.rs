use arboard::Clipboard;
use input_event::{ClipboardEvent, Event};
use roamkey_ipc::AppIdent;
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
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
    fn signature(&self) -> (FileStamp, FileStamp) {
        (self.stamp("files"), self.stamp("text"))
    }

    fn read_files(&self) -> Option<Vec<PathBuf>> {
        let content = std::fs::read_to_string(self.dir.join("files")).ok()?;
        let paths = parse_file_lines(&content);
        (!paths.is_empty()).then_some(paths)
    }

    fn read_text(&self) -> Option<String> {
        std::fs::read_to_string(self.dir.join("text")).ok()
    }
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

/// Windows clipboard sequence precheck: true when the clipboard changed since
/// the last committed number. `0` means the call is not permitted (no window
/// station access); then every tick must read the clipboard as before.
#[cfg_attr(not(windows), allow(dead_code))]
fn sequence_advanced(last: Option<u32>, now: u32) -> bool {
    now == 0 || last != Some(now)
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

/// Shared, mutable suppression list. Service owns the canonical
/// `Arc<Mutex<HashSet<AppIdent>>>` and clones the handle into each
/// freshly-spawned [`ClipboardMonitor`]; mutations from
/// `Add/RemoveSuppressedApp` requests take effect immediately on
/// the next clipboard poll.
pub type SuppressionList = Arc<Mutex<HashSet<AppIdent>>>;

/// Clipboard monitor that watches for clipboard changes
pub struct ClipboardMonitor {
    event_rx: Receiver<CaptureEvent>,
    _event_tx: Sender<CaptureEvent>,
    last_content: Arc<Mutex<Option<String>>>,
    last_change: Arc<Mutex<Option<Instant>>>,
    /// File list last emitted or written by us; `None` while the
    /// pasteboard holds no files.
    last_files: Arc<Mutex<Option<Vec<PathBuf>>>>,
    enabled: Arc<Mutex<bool>>,
}

impl ClipboardMonitor {
    /// Construct without app-source suppression. Equivalent to
    /// `with_suppression(Default::default())` — provided as a
    /// convenience for callers that don't care about suppression
    /// (CLI smoke tests, future per-platform unit tests).
    pub fn new() -> Result<Self, CaptureError> {
        Self::with_suppression(SuppressionList::default())
    }

    /// Construct a monitor that consults `suppression` on every
    /// detected clipboard change and skips both the emit AND the
    /// `last_content` update when [`frontmost_app::frontmost_app()`]
    /// reports an app whose [`AppIdent`] is in the list. Skipping
    /// the `last_content` update is intentional: it keeps the
    /// monitor "blind" to the suppressed content so a later non-
    /// suppressed copy of the same string still emits normally.
    pub fn with_suppression(suppression: SuppressionList) -> Result<Self, CaptureError> {
        if clipboard_disabled_by_env() {
            return Err(CaptureError::ClipboardDisabled);
        }
        // Decided before any `Clipboard::new()`: the fake never touches the system.
        let fake = fake_clipboard_dir().map(|dir| FakeClipboard { dir });
        let (event_tx, event_rx) = mpsc::channel(16);
        let last_content: Arc<Mutex<Option<String>>> = Arc::new(Mutex::new(None));
        let last_change: Arc<Mutex<Option<Instant>>> = Arc::new(Mutex::new(None));
        let last_files: Arc<Mutex<Option<Vec<PathBuf>>>> = Arc::new(Mutex::new(None));
        let enabled = Arc::new(Mutex::new(true));

        let last_content_clone = last_content.clone();
        let last_change_clone = last_change.clone();
        let last_files_clone = last_files.clone();
        let enabled_clone = enabled.clone();
        let event_tx_clone = event_tx.clone();
        let suppression_clone = suppression.clone();

        // Spawn monitoring task. Cadence: 100 ms on macOS (cheap
        // because `pasteboard_change_count_advanced` short-circuits
        // 99% of ticks via a single integer compare); 500 ms
        // elsewhere (no cheap precheck, full content read every
        // tick). Tighter cadence on macOS shrinks the
        // frontmost-app suppression race window from 500 ms →
        // 100 ms — the user would have to Cmd+Tab faster than
        // human reaction time after copying to defeat the check.
        #[cfg(target_os = "macos")]
        const POLL_MS: u64 = 100;
        #[cfg(not(target_os = "macos"))]
        const POLL_MS: u64 = 500;

        tokio::spawn(async move {
            let mut check_interval = interval(Duration::from_millis(POLL_MS));
            #[cfg(windows)]
            let mut last_seq: Option<u32> = None;
            let mut last_fake_sig = None;

            loop {
                check_interval.tick().await;

                // Check if enabled
                let is_enabled = {
                    let enabled = enabled_clone.lock().unwrap();
                    *enabled
                };

                if !is_enabled {
                    continue;
                }

                // macOS: skip the expensive content-read entirely
                // when NSPasteboard.changeCount hasn't advanced
                // since last tick. This is the canonical clipboard-
                // monitor optimization (Maccy / Alfred / Paste all
                // do it). Single integer compare per idle tick.
                // L10: the fake has its own change marker below, so the real
                // pasteboard counter must not gate (or even be read) then.
                #[cfg(target_os = "macos")]
                if fake.is_none() && !pasteboard_change_count_advanced() {
                    continue;
                }

                // Windows: skip the read while the sequence number is
                // unchanged. 0 (not permitted) always reads.
                #[cfg(windows)]
                let seq_now = win_seq::current();
                #[cfg(windows)]
                if fake.is_none() && !sequence_advanced(last_seq, seq_now) {
                    continue;
                }
                // L10: skip while neither fake file was rewritten.
                let fake_sig = fake.as_ref().map(FakeClipboard::signature);
                if fake_sig.is_some() && fake_sig == last_fake_sig {
                    continue;
                }

                // Read clipboard in blocking task
                let last_content_clone2 = last_content_clone.clone();
                let last_change_clone2 = last_change_clone.clone();
                let last_files_clone2 = last_files_clone.clone();
                let event_tx_clone2 = event_tx_clone.clone();
                let suppression_clone2 = suppression_clone.clone();

                let fake_clone = fake.clone();
                let done = spawn_blocking(move || -> bool {
                    let fake = fake_clone.as_ref();
                    // Create clipboard instance (never with the fake).
                    let mut clipboard = if fake.is_some() {
                        None
                    } else {
                        match Clipboard::new() {
                            Ok(c) => Some(c),
                            Err(e) => {
                                log::debug!("Failed to create clipboard: {e}");
                                return false;
                            }
                        }
                    };

                    // A file copy (Finder, Explorer) may also carry the
                    // names as text; offer the files instead of that text.
                    match read_files(&mut clipboard, fake) {
                        FilesRead::Busy => return false,
                        FilesRead::Files(paths) => {
                            let paths = canonical_paths(paths);
                            let mut last_files = last_files_clone2.lock().unwrap();
                            if last_files.as_ref() == Some(&paths) {
                                return true;
                            }
                            *last_files = Some(paths.clone());
                            // Keep the text path from sending those names later.
                            if let Ok(text) = read_text(&mut clipboard, fake) {
                                *last_content_clone2.lock().unwrap() = Some(text);
                            }
                            if concealed_clipboard(fake.is_some()) {
                                log::debug!(
                                    "clipboard file change suppressed (concealed pasteboard type)"
                                );
                            } else if let Some(app) = is_suppressed(&suppression_clone2) {
                                log::debug!(
                                    "clipboard file change suppressed (frontmost app `{}`)",
                                    app.label()
                                );
                            } else {
                                log::info!("Clipboard changed: {} file(s)", paths.len());
                                let event = CaptureEvent::Input(Event::Clipboard(
                                    ClipboardEvent::Files(paths),
                                ));
                                let _ = event_tx_clone2.blocking_send(event);
                            }
                            return true;
                        }
                        FilesRead::NoFiles => {}
                    }
                    // Re-copying the same files after other content must emit again.
                    *last_files_clone2.lock().unwrap() = None;

                    // Get current clipboard text
                    let current_text = match read_text(&mut clipboard, fake) {
                        Ok(text) => {
                            log::trace!("Clipboard text read: {} bytes", text.len());
                            text
                        }
                        Err(e) => {
                            // Clipboard might be empty or contain non-text data
                            log::trace!("Failed to get clipboard text: {e}");
                            // A locked clipboard is retried on the next tick.
                            return !matches!(e, arboard::Error::ClipboardOccupied);
                        }
                    };

                    // Check if content changed
                    let mut last_content = last_content_clone2.lock().unwrap();
                    let mut last_change = last_change_clone2.lock().unwrap();

                    let last_change_elapsed = last_change.map(|t| t.elapsed());
                    // App-source suppression. Frontmost-app lookup
                    // and the macOS concealed-pasteboard probe both
                    // run only after we've decided the content
                    // actually changed (see PollDecision::classify).
                    // Pre-compute the inputs here so the classifier
                    // stays a pure function.
                    let needs_decision = PollDecision::content_might_emit(
                        &current_text,
                        last_content.as_deref(),
                        last_change_elapsed,
                    );
                    let (concealed, suppressed) = if needs_decision {
                        let concealed = concealed_clipboard(fake.is_some());
                        let suppressed = if concealed {
                            None
                        } else {
                            is_suppressed(&suppression_clone2)
                        };
                        (concealed, suppressed)
                    } else {
                        (false, None)
                    };
                    let decision = PollDecision::classify(
                        &current_text,
                        last_content.as_deref(),
                        last_change_elapsed,
                        concealed,
                        suppressed.is_some(),
                    );
                    // Always advance `last_content` after a state-
                    // changing decision (Suppressed or Emit),
                    // regardless of which suppression branch
                    // fired. The earlier "blind to suppressed
                    // value" approach left `last_content` at the
                    // previous emitted value, which made every
                    // subsequent 500ms poll see the SAME
                    // suppressed content as "changed" and re-run
                    // the suppression check. Any focus shift
                    // between polls (user alt-tabs after copying
                    // a password) would then find a non-
                    // suppressed frontmost and leak the password.
                    // PollDecision::advances_state pins this
                    // contract — see the unit tests at the
                    // bottom of this file.
                    if decision.advances_state() {
                        *last_content = Some(current_text.clone());
                        *last_change = Some(Instant::now());
                    }
                    let completed = decision.completes_poll();
                    match decision {
                        PollDecision::Unchanged => {}
                        PollDecision::Debounced => {
                            log::trace!("Clipboard changed but debounced (too recent)");
                        }
                        PollDecision::Suppressed if concealed => {
                            log::debug!("clipboard change suppressed (concealed pasteboard type)");
                        }
                        PollDecision::Suppressed => {
                            if let Some(app) = suppressed.as_ref() {
                                log::debug!(
                                    "clipboard change suppressed (frontmost app `{}`)",
                                    app.label()
                                );
                            }
                        }
                        PollDecision::Emit => {
                            log::info!("Clipboard changed, length: {} bytes", current_text.len());
                            let event = CaptureEvent::Input(Event::Clipboard(
                                ClipboardEvent::Text(current_text),
                            ));
                            let _ = event_tx_clone2.blocking_send(event);
                        }
                    }
                    completed
                })
                .await
                .unwrap_or(false);
                // Commit the change marker only after a completed read, so a
                // locked clipboard is retried on the next tick.
                if done {
                    #[cfg(windows)]
                    {
                        last_seq = (seq_now != 0).then_some(seq_now);
                    }
                    last_fake_sig = fake_sig;
                }
            }
        });

        Ok(Self {
            event_rx,
            _event_tx: event_tx,
            last_content,
            last_change,
            last_files,
            enabled,
        })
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

    /// Update the last known clipboard content (called when we set the clipboard)
    /// This prevents detecting our own clipboard changes as external changes
    /// Record files we are about to put on the pasteboard so the next poll
    /// doesn't offer them back to peers.
    pub fn update_last_files(&self, paths: Vec<PathBuf>) {
        *self.last_files.lock().unwrap() = Some(canonical_paths(paths));
    }

    pub fn update_last_content(&self, content: String) {
        let mut last_content = self.last_content.lock().unwrap();
        let mut last_change = self.last_change.lock().unwrap();
        *last_content = Some(content);
        *last_change = Some(Instant::now());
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
#[cfg(target_os = "macos")]
fn is_concealed_clipboard() -> bool {
    use objc2_app_kit::NSPasteboard;
    use objc2_foundation::NSString;

    let pasteboard = NSPasteboard::generalPasteboard();
    let Some(types) = pasteboard.types() else {
        return false;
    };
    let concealed = NSString::from_str("org.nspasteboard.ConcealedType");
    types.iter().any(|t| t.isEqualToString(&concealed))
}

#[cfg(not(target_os = "macos"))]
fn is_concealed_clipboard() -> bool {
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

/// Returns `true` the first time it's called, and on every later
/// call where `NSPasteboard.generalPasteboard.changeCount` has
/// advanced since the previous call. Used as a cheap precheck so
/// the polling loop only invokes `arboard::Clipboard::get_text`
/// (which round-trips through `pboardd` via XPC) on ticks where
/// the pasteboard actually mutated.
///
/// `changeCount` reads are an Apple-blessed background-thread
/// operation — the property is designed for exactly this kind of
/// polling. No autorelease pool needed: the return value is a
/// primitive `NSInteger`, not an Objective-C object.
#[cfg(target_os = "macos")]
fn pasteboard_change_count_advanced() -> bool {
    use objc2_app_kit::NSPasteboard;
    use std::sync::atomic::{AtomicI64, Ordering};

    // Initial sentinel `i64::MIN` ensures the first call always
    // returns `true` so we read once at startup to seed the
    // diff-against-`last_content` machinery downstream.
    static LAST: AtomicI64 = AtomicI64::new(i64::MIN);

    let pb = NSPasteboard::generalPasteboard();
    let now = pb.changeCount() as i64;
    let prev = LAST.swap(now, Ordering::Relaxed);
    prev != now
}

/// Outcome of a single clipboard-poll cycle. Pulled into a pure
/// function so the focus-race invariant — "advance `last_content`
/// on every state-changing decision, even when we suppress" — is
/// pinned by unit tests rather than implicit in the closure
/// body.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PollDecision {
    /// Current text equals last recorded — nothing to do.
    Unchanged,
    /// Content changed but the 200 ms debounce window from the
    /// previous advance hasn't elapsed yet.
    Debounced,
    /// Content changed, debounce passed, but suppression
    /// (concealed pasteboard or app-list match) tells us not to
    /// emit. State must still advance so subsequent polls don't
    /// re-check the same content and leak on a focus shift.
    Suppressed,
    /// Content changed, debounce passed, suppression cleared.
    /// Caller emits the event and advances state.
    Emit,
}

impl PollDecision {
    /// Cheap pre-flight: `true` when the next call to
    /// [`PollDecision::classify`] could return `Suppressed` or
    /// `Emit`. The poll loop uses this to skip the relatively
    /// expensive `is_concealed_clipboard()` / `frontmost_app()` /
    /// `is_suppressed()` calls when the content hasn't changed
    /// or the debounce window blocks emission anyway.
    fn content_might_emit(
        current_text: &str,
        last_content: Option<&str>,
        last_change_elapsed: Option<Duration>,
    ) -> bool {
        if last_content == Some(current_text) {
            return false;
        }
        last_change_elapsed.is_none_or(|d| d > Duration::from_millis(200))
    }

    /// Decide what to do with this poll cycle. Pure function — no
    /// I/O, no global state — so the focus-race invariant is
    /// expressible as a series of `assert_eq!` calls.
    fn classify(
        current_text: &str,
        last_content: Option<&str>,
        last_change_elapsed: Option<Duration>,
        concealed: bool,
        suppressed_match: bool,
    ) -> Self {
        if last_content == Some(current_text) {
            return Self::Unchanged;
        }
        let debounce_passed = last_change_elapsed.is_none_or(|d| d > Duration::from_millis(200));
        if !debounce_passed {
            return Self::Debounced;
        }
        if concealed || suppressed_match {
            Self::Suppressed
        } else {
            Self::Emit
        }
    }

    /// False when the change marker (Windows sequence number, fake file
    /// stamp) must stay uncommitted so the next tick reads again. A debounced
    /// change is not consumed yet; committing the marker would lose it. On
    /// macOS the change count is consumed before the read, so this only
    /// affects Windows and the fake clipboard; `last_content` is untouched
    /// by `Debounced`, so the retry emits at most once.
    fn completes_poll(self) -> bool {
        !matches!(self, Self::Debounced)
    }

    /// True when this decision must advance `last_content` /
    /// `last_change` in the caller. Both `Suppressed` and `Emit`
    /// are state-changing — the focus-race fix lives here.
    fn advances_state(self) -> bool {
        matches!(self, Self::Suppressed | Self::Emit)
    }
}

#[cfg(test)]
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

    #[test]
    fn classify_unchanged_when_text_matches_last_content() {
        let d = PollDecision::classify(
            "secret",
            Some("secret"),
            Some(Duration::from_secs(60)),
            false,
            false,
        );
        assert_eq!(d, PollDecision::Unchanged);
        assert!(!d.advances_state());
    }

    #[test]
    fn classify_debounced_when_recent_change() {
        // Content differs but only 100ms since last advance —
        // hold off so a peer's set_clipboard echo doesn't bounce
        // back as a fresh local emit.
        let d = PollDecision::classify(
            "new",
            Some("old"),
            Some(Duration::from_millis(100)),
            false,
            false,
        );
        assert_eq!(d, PollDecision::Debounced);
        assert!(!d.advances_state());
    }

    #[test]
    fn classify_emit_when_changed_unsuppressed() {
        let d = PollDecision::classify(
            "new",
            Some("old"),
            Some(Duration::from_secs(1)),
            false,
            false,
        );
        assert_eq!(d, PollDecision::Emit);
        assert!(d.advances_state());
    }

    #[test]
    fn classify_emit_on_first_change() {
        // No prior advance: the first poll always falls through
        // to Emit (assuming nothing's suppressed) so the very
        // first clipboard read after startup is broadcast.
        let d = PollDecision::classify("first", None, None, false, false);
        assert_eq!(d, PollDecision::Emit);
    }

    #[test]
    fn classify_suppressed_when_concealed() {
        let d = PollDecision::classify(
            "password",
            Some("plain"),
            Some(Duration::from_secs(1)),
            true,
            false,
        );
        assert_eq!(d, PollDecision::Suppressed);
    }

    #[test]
    fn classify_suppressed_when_app_list_matches() {
        let d = PollDecision::classify(
            "password",
            Some("plain"),
            Some(Duration::from_secs(1)),
            false,
            true,
        );
        assert_eq!(d, PollDecision::Suppressed);
    }

    /// The focus-race invariant: a Suppressed decision MUST tell
    /// the caller to advance `last_content`. If this assert
    /// fails, the regression we hit live (1Password password
    /// leaks on Ghostty alt-tab after copy) is back.
    #[test]
    fn only_debounced_leaves_the_change_marker_uncommitted() {
        assert!(!PollDecision::Debounced.completes_poll());
        for d in [
            PollDecision::Unchanged,
            PollDecision::Suppressed,
            PollDecision::Emit,
        ] {
            assert!(d.completes_poll());
        }
    }

    #[test]
    fn suppressed_decision_advances_state() {
        let d = PollDecision::classify(
            "password",
            Some("plain"),
            Some(Duration::from_secs(1)),
            false,
            true,
        );
        assert!(
            d.advances_state(),
            "Suppressed must advance last_content; otherwise the \
             same content gets re-checked on the next poll and a \
             focus shift between polls will leak the password."
        );
    }

    /// Companion: Unchanged and Debounced must NOT advance state.
    /// Advancing on Debounced would defeat the 200 ms window and
    /// turn every peer-driven clipboard sync into a fresh local
    /// emit (echo loop).
    #[test]
    fn non_state_changing_decisions_do_not_advance() {
        for (current, last, elapsed) in [
            ("same", Some("same"), Some(Duration::from_secs(1))),
            ("new", Some("old"), Some(Duration::from_millis(50))),
        ] {
            let d = PollDecision::classify(current, last, elapsed, false, false);
            assert!(
                !d.advances_state(),
                "{d:?} should not advance state (current={current:?} last={last:?} elapsed={elapsed:?})"
            );
        }
    }

    #[test]
    fn content_might_emit_skips_unchanged_and_debounced() {
        // Used by the poll loop to short-circuit the expensive
        // suppression probes. Same matrix as `classify`'s "no
        // emission possible" cases.
        assert!(!PollDecision::content_might_emit(
            "same",
            Some("same"),
            None
        ));
        assert!(!PollDecision::content_might_emit(
            "new",
            Some("old"),
            Some(Duration::from_millis(50))
        ));
        assert!(PollDecision::content_might_emit(
            "new",
            Some("old"),
            Some(Duration::from_secs(1))
        ));
        assert!(PollDecision::content_might_emit("new", None, None));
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
        assert_eq!(empty, (None, None));
        std::fs::write(dir.join("text"), "a").unwrap();
        let one = fake.signature();
        assert_ne!(one, empty);
        std::fs::write(dir.join("text"), "ab").unwrap();
        assert_ne!(fake.signature(), one);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn sequence_precheck_reads_on_zero_and_on_change_only() {
        assert!(sequence_advanced(None, 5));
        assert!(!sequence_advanced(Some(5), 5));
        assert!(sequence_advanced(Some(5), 6));
        // 0 = no permission: always fall back to reading.
        assert!(sequence_advanced(Some(0), 0));
        assert!(sequence_advanced(None, 0));
        assert!(sequence_advanced(Some(7), 0));
    }
}
