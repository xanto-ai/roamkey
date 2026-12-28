use arboard::{Clipboard, ImageData};
use input_event::{ClipboardEvent, ClipboardImage};
use std::borrow::Cow;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use thiserror::Error;
use tokio::task::spawn_blocking;

const NO_CLIPBOARD_ENV: &str = "ROAMKEY_NO_CLIPBOARD";

/// Test-isolation switch: `ROAMKEY_NO_CLIPBOARD` set to anything non-empty
/// other than `0` disables clipboard monitoring/writing entirely.
fn no_clipboard_value_disables(value: Option<&str>) -> bool {
    matches!(value, Some(v) if !v.is_empty() && v != "0")
}

/// True when the environment disables the clipboard. Logs once per process.
pub fn clipboard_disabled_by_env() -> bool {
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
/// clipboard with files in that directory. Empty value means unset.
fn fake_clipboard_dir_from(value: Option<&str>) -> Option<PathBuf> {
    value.filter(|v| !v.is_empty()).map(PathBuf::from)
}

/// The L10 directory, if configured. L04 takes priority, so callers check
/// [`clipboard_disabled_by_env`] first. Logs once per process; test scripts
/// look for this line.
fn fake_clipboard_dir() -> Option<PathBuf> {
    let dir = fake_clipboard_dir_from(std::env::var(FAKE_CLIPBOARD_ENV).ok().as_deref())?;
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| log::info!("clipboard replaced by ROAMKEY_FAKE_CLIPBOARD (test isolation)"));
    Some(dir)
}

fn write_fake_text(dir: &std::path::Path, text: &str) -> Result<(), ClipboardError> {
    // Replaced as a whole, because it is being polled.
    std::fs::create_dir_all(dir)
        .and_then(|()| std::fs::write(dir.join("text.new"), text))
        .and_then(|()| std::fs::rename(dir.join("text.new"), dir.join("text")))
        .map_err(|e| ClipboardError::Set(format!("{e}")))
}

fn read_fake_text(dir: &std::path::Path) -> Result<String, ClipboardError> {
    std::fs::read_to_string(dir.join("text")).map_err(|e| ClipboardError::Access(format!("{e}")))
}

#[derive(Debug, Error)]
pub enum ClipboardError {
    #[error("clipboard disabled by ROAMKEY_NO_CLIPBOARD (test isolation)")]
    Disabled,
    #[error("Failed to access clipboard: {0}")]
    Access(String),
    #[error("Failed to set clipboard: {0}")]
    Set(String),
    /// Nothing was changed; it may work a little later.
    #[error("another program is using the clipboard")]
    Occupied,
}

/// The clipboard while nobody else in this process writes to it, see
/// [`ClipboardEmulation::locked`].
pub struct LockedClipboard<'a> {
    clipboard: &'a mut Option<Clipboard>,
    fake: Option<&'a std::path::Path>,
}

impl LockedClipboard<'_> {
    /// Blocking.
    pub fn set_text(&mut self, text: &str) -> Result<(), ClipboardError> {
        if let Some(dir) = self.fake {
            return write_fake_text(dir, text);
        }
        if self.clipboard.is_none() {
            let created = Clipboard::new().map_err(|e| ClipboardError::Access(format!("{e}")))?;
            *self.clipboard = Some(created);
        }
        self.clipboard
            .as_mut()
            .expect("created above")
            .set_text(text)
            .map_err(|e| match e {
                arboard::Error::ClipboardOccupied => ClipboardError::Occupied,
                e => ClipboardError::Set(format!("{e}")),
            })?;
        log::debug!("Clipboard set, length: {} bytes", text.len());
        Ok(())
    }

    /// Blocking. Write normalized RGBA image data to the system clipboard.
    pub fn set_image(&mut self, image: &ClipboardImage) -> Result<(), ClipboardError> {
        if image.width == 0
            || image.height == 0
            || image
                .width
                .checked_mul(image.height)
                .and_then(|pixels| pixels.checked_mul(4))
                != Some(image.rgba.len())
        {
            return Err(ClipboardError::Set(
                "invalid clipboard image dimensions".into(),
            ));
        }
        if let Some(dir) = self.fake {
            return write_fake_image(dir, image);
        }
        if self.clipboard.is_none() {
            let created = Clipboard::new().map_err(|e| ClipboardError::Access(format!("{e}")))?;
            *self.clipboard = Some(created);
        }
        self.clipboard
            .as_mut()
            .expect("created above")
            .set_image(ImageData {
                width: image.width,
                height: image.height,
                bytes: Cow::Borrowed(&image.rgba),
            })
            .map_err(|e| match e {
                arboard::Error::ClipboardOccupied => ClipboardError::Occupied,
                e => ClipboardError::Set(format!("{e}")),
            })
    }
}

fn write_fake_image(dir: &std::path::Path, image: &ClipboardImage) -> Result<(), ClipboardError> {
    let mut bytes = Vec::with_capacity(16 + image.rgba.len());
    bytes.extend_from_slice(&(image.width as u64).to_le_bytes());
    bytes.extend_from_slice(&(image.height as u64).to_le_bytes());
    bytes.extend_from_slice(&image.rgba);
    std::fs::create_dir_all(dir)
        .and_then(|()| std::fs::write(dir.join("image.new"), bytes))
        .and_then(|()| std::fs::rename(dir.join("image.new"), dir.join("image")))
        .map_err(|e| ClipboardError::Set(format!("{e}")))
}

/// Clipboard emulation that sets clipboard content
#[derive(Clone)]
pub struct ClipboardEmulation {
    // Use Arc<Mutex<>> to share clipboard across threads
    clipboard: Arc<Mutex<Option<Clipboard>>>,
    /// L10 fake clipboard directory; when set, `clipboard` is never used.
    fake: Option<PathBuf>,
}

impl ClipboardEmulation {
    pub fn new() -> Result<Self, ClipboardError> {
        if clipboard_disabled_by_env() {
            return Err(ClipboardError::Disabled);
        }
        // Decided before any `Clipboard::new()`: the fake never touches the system.
        if let Some(dir) = fake_clipboard_dir() {
            return Ok(Self {
                clipboard: Arc::new(Mutex::new(None)),
                fake: Some(dir),
            });
        }
        // Try to create initial clipboard instance
        let clipboard = match Clipboard::new() {
            Ok(c) => Some(c),
            Err(e) => {
                log::warn!("Failed to create clipboard instance: {e}");
                None
            }
        };

        Ok(Self {
            clipboard: Arc::new(Mutex::new(clipboard)),
            fake: None,
        })
    }

    /// A fake clipboard (L10) in `dir`, whatever the environment says.
    pub fn in_directory(dir: PathBuf) -> Self {
        Self {
            clipboard: Arc::new(Mutex::new(None)),
            fake: Some(dir),
        }
    }

    /// Blocking. Run `f` with the clipboard locked. Everything written through
    /// this instance or its clones uses the same lock, so a check made in `f`
    /// still holds, as far as this program is concerned, when `f` writes.
    pub fn locked<T>(&self, f: impl FnOnce(&mut LockedClipboard) -> T) -> T {
        let mut clipboard = self.clipboard.lock().unwrap();
        f(&mut LockedClipboard {
            clipboard: &mut clipboard,
            fake: self.fake.as_deref(),
        })
    }

    /// Set clipboard content from a clipboard event
    pub async fn set(&self, event: ClipboardEvent) -> Result<(), ClipboardError> {
        match event {
            ClipboardEvent::Text(text) => {
                let this = self.clone();
                spawn_blocking(move || this.locked(|clipboard| clipboard.set_text(&text)))
                    .await
                    .map_err(|e| ClipboardError::Access(format!("Task join error: {e}")))?
            }
            ClipboardEvent::Image(image) => {
                let this = self.clone();
                spawn_blocking(move || this.locked(|clipboard| clipboard.set_image(&image)))
                    .await
                    .map_err(|e| ClipboardError::Access(format!("Task join error: {e}")))?
            }
            // File lists are staged and written by the daemon's file
            // transfer module, which owns the pasteboard file-URL format.
            ClipboardEvent::Files(_) => Err(ClipboardError::Set(
                "file lists are not written through ClipboardEmulation".into(),
            )),
        }
    }

    /// Get current clipboard content (for testing/verification)
    pub async fn get(&self) -> Result<String, ClipboardError> {
        if let Some(dir) = self.fake.clone() {
            return spawn_blocking(move || read_fake_text(&dir))
                .await
                .map_err(|e| ClipboardError::Access(format!("Task join error: {e}")))?;
        }
        let clipboard_arc = self.clipboard.clone();

        spawn_blocking(move || {
            let mut clipboard_guard = clipboard_arc.lock().unwrap();

            let clipboard = match clipboard_guard.as_mut() {
                Some(c) => c,
                None => match Clipboard::new() {
                    Ok(c) => {
                        *clipboard_guard = Some(c);
                        clipboard_guard.as_mut().unwrap()
                    }
                    Err(e) => {
                        return Err(ClipboardError::Access(format!("{e}")));
                    }
                },
            };

            clipboard
                .get_text()
                .map_err(|e| ClipboardError::Access(format!("{e}")))
        })
        .await
        .map_err(|e| ClipboardError::Access(format!("Task join error: {e}")))?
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
    fn fake_text_round_trips_through_directory() {
        let dir = std::env::temp_dir().join(format!("roamkey-fake-emu-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        assert!(read_fake_text(&dir).is_err());
        // The directory is created on first write.
        write_fake_text(&dir, "héllo\nworld").unwrap();
        assert_eq!(read_fake_text(&dir).unwrap(), "héllo\nworld");
        write_fake_text(&dir, "second").unwrap();
        assert_eq!(read_fake_text(&dir).unwrap(), "second");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[tokio::test]
    async fn set_and_get_use_fake_without_system_clipboard() {
        let dir = std::env::temp_dir().join(format!("roamkey-fake-emu2-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        // `new()` reads the process environment.
        let emu = ClipboardEmulation::in_directory(dir.clone());
        emu.set(ClipboardEvent::Text("abc".into())).await.unwrap();
        assert_eq!(emu.get().await.unwrap(), "abc");
        assert_eq!(std::fs::read_to_string(dir.join("text")).unwrap(), "abc");
        assert!(emu.clipboard.lock().unwrap().is_none());
        // Clones share the lock between a check and the write after it.
        let other = emu.clone();
        emu.locked(|clipboard| {
            assert!(other.clipboard.try_lock().is_err());
            clipboard.set_text("def").unwrap();
        });
        assert_eq!(other.get().await.unwrap(), "def");
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn fake_image_is_written_with_dimensions_and_rgba_bytes() {
        let dir = std::env::temp_dir().join(format!("roamkey-fake-image-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let image = ClipboardImage {
            width: 2,
            height: 1,
            rgba: vec![1, 2, 3, 4, 5, 6, 7, 8],
        };
        let emu = ClipboardEmulation::in_directory(dir.clone());
        emu.locked(|clipboard| clipboard.set_image(&image)).unwrap();
        let bytes = std::fs::read(dir.join("image")).unwrap();
        assert_eq!(u64::from_le_bytes(bytes[..8].try_into().unwrap()), 2);
        assert_eq!(u64::from_le_bytes(bytes[8..16].try_into().unwrap()), 1);
        assert_eq!(&bytes[16..], image.rgba);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
