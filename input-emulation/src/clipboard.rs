use arboard::Clipboard;
use input_event::ClipboardEvent;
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

#[derive(Debug, Error)]
pub enum ClipboardError {
    #[error("clipboard disabled by ROAMKEY_NO_CLIPBOARD (test isolation)")]
    Disabled,
    #[error("Failed to access clipboard: {0}")]
    Access(String),
    #[error("Failed to set clipboard: {0}")]
    Set(String),
}

/// Clipboard emulation that sets clipboard content
#[derive(Clone)]
pub struct ClipboardEmulation {
    // Use Arc<Mutex<>> to share clipboard across threads
    clipboard: Arc<Mutex<Option<Clipboard>>>,
}

impl ClipboardEmulation {
    pub fn new() -> Result<Self, ClipboardError> {
        if clipboard_disabled_by_env() {
            return Err(ClipboardError::Disabled);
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
        })
    }

    /// Set clipboard content from a clipboard event
    pub async fn set(&self, event: ClipboardEvent) -> Result<(), ClipboardError> {
        match event {
            ClipboardEvent::Text(text) => {
                let clipboard_arc = self.clipboard.clone();

                spawn_blocking(move || {
                    let mut clipboard_guard = clipboard_arc.lock().unwrap();

                    // Try to get or create clipboard
                    let clipboard = match clipboard_guard.as_mut() {
                        Some(c) => c,
                        None => {
                            // Try to create a new clipboard instance
                            match Clipboard::new() {
                                Ok(c) => {
                                    *clipboard_guard = Some(c);
                                    clipboard_guard.as_mut().unwrap()
                                }
                                Err(e) => {
                                    return Err(ClipboardError::Access(format!("{e}")));
                                }
                            }
                        }
                    };

                    // Set clipboard text
                    clipboard
                        .set_text(text.clone())
                        .map_err(|e| ClipboardError::Set(format!("{e}")))?;

                    log::debug!("Clipboard set, length: {} bytes", text.len());
                    Ok(())
                })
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
