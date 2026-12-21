//! Dummy emulation backend: accepts every event and discards it.
//!
//! With `ROAMKEY_DUMMY_LOG=<file>` (test-only) it also appends one JSON object
//! per line to that file, flushed immediately so a test script can follow it
//! while the daemon runs. Every line has `t_ms` (milliseconds since the first
//! dummy backend was created in this process, i.e. effectively process start),
//! `handle` (number, `null` for `terminate`) and `kind`:
//!
//! | `kind`            | extra fields                                           |
//! |-------------------|--------------------------------------------------------|
//! | `create`          | -                                                      |
//! | `destroy`         | -                                                      |
//! | `terminate`       | -                                                      |
//! | `motion`          | `dx`, `dy` (numbers)                                   |
//! | `button`          | `button`, `state` (numbers)                            |
//! | `scroll`          | `axis`, `value` (number), `momentum` (bool)            |
//! | `scroll_discrete` | `axis`, `value` (numbers; 120 = one tick)              |
//! | `key`             | `key`, `state` (numbers; state 1 = down, 0 = up)       |
//! | `modifiers`       | `depressed`, `latched`, `locked`, `group` (numbers)    |
//! | `clipboard_text`  | `len` (text length in bytes; the text is not logged)   |
//! | `clipboard_files` | `count` (number of paths; the paths are not logged)    |
//!
//! Non-finite numbers are written as `null`. A failed write is warned about
//! once and logging stops; replay is never affected.

use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::Path;
use std::sync::OnceLock;
use std::time::Instant;

use async_trait::async_trait;
use input_event::{ClipboardEvent, Event, KeyboardEvent, PointerEvent};

use crate::error::EmulationError;

use super::{Emulation, EmulationHandle};

const LOG_ENV: &str = "ROAMKEY_DUMMY_LOG";

fn process_start() -> Instant {
    static START: OnceLock<Instant> = OnceLock::new();
    *START.get_or_init(Instant::now)
}

pub(crate) struct DummyEmulation {
    log: Option<File>,
}

impl Default for DummyEmulation {
    fn default() -> Self {
        Self::new()
    }
}

impl DummyEmulation {
    pub(crate) fn new() -> Self {
        let path = std::env::var(LOG_ENV).ok().filter(|p| !p.is_empty());
        Self::with_log_path(path.as_deref().map(Path::new))
    }

    fn with_log_path(path: Option<&Path>) -> Self {
        process_start();
        let log =
            path.and_then(
                |path| match OpenOptions::new().create(true).append(true).open(path) {
                    Ok(f) => {
                        log::info!("dummy emulation: logging events to {}", path.display());
                        Some(f)
                    }
                    Err(e) => {
                        log::warn!("dummy emulation: cannot open {}: {e}", path.display());
                        None
                    }
                },
            );
        Self { log }
    }

    fn write_line(&mut self, handle: Option<EmulationHandle>, kind: &str, fields: &str) {
        let Some(file) = self.log.as_mut() else {
            return;
        };
        let handle = handle.map_or_else(|| "null".to_string(), |h| h.to_string());
        let line = format!(
            "{{\"t_ms\":{},\"handle\":{handle},\"kind\":\"{kind}\"{fields}}}\n",
            process_start().elapsed().as_millis()
        );
        if let Err(e) = file.write_all(line.as_bytes()).and_then(|_| file.flush()) {
            log::warn!("dummy emulation: writing event log failed: {e}; logging stopped");
            self.log = None;
        }
    }
}

fn num(v: f64) -> String {
    if v.is_finite() {
        v.to_string()
    } else {
        "null".to_string()
    }
}

/// `(kind, extra JSON fields starting with a comma)` for an event.
fn describe(event: &Event) -> (&'static str, String) {
    match event {
        Event::Pointer(PointerEvent::Motion { dx, dy, .. }) => (
            "motion",
            format!(",\"dx\":{},\"dy\":{}", num(*dx), num(*dy)),
        ),
        Event::Pointer(PointerEvent::Button { button, state, .. }) => {
            ("button", format!(",\"button\":{button},\"state\":{state}"))
        }
        Event::Pointer(PointerEvent::Axis {
            axis,
            value,
            momentum,
            ..
        }) => (
            "scroll",
            format!(
                ",\"axis\":{axis},\"value\":{},\"momentum\":{momentum}",
                num(*value)
            ),
        ),
        Event::Pointer(PointerEvent::AxisDiscrete120 { axis, value }) => (
            "scroll_discrete",
            format!(",\"axis\":{axis},\"value\":{value}"),
        ),
        Event::Keyboard(KeyboardEvent::Key { key, state, .. }) => {
            ("key", format!(",\"key\":{key},\"state\":{state}"))
        }
        Event::Keyboard(KeyboardEvent::Modifiers {
            depressed,
            latched,
            locked,
            group,
        }) => (
            "modifiers",
            format!(
                ",\"depressed\":{depressed},\"latched\":{latched},\"locked\":{locked},\"group\":{group}"
            ),
        ),
        Event::Clipboard(ClipboardEvent::Text(t)) => {
            ("clipboard_text", format!(",\"len\":{}", t.len()))
        }
        Event::Clipboard(ClipboardEvent::Files(f)) => {
            ("clipboard_files", format!(",\"count\":{}", f.len()))
        }
    }
}

#[async_trait]
impl Emulation for DummyEmulation {
    async fn consume(
        &mut self,
        event: Event,
        client_handle: EmulationHandle,
    ) -> Result<(), EmulationError> {
        log::info!("received event: ({client_handle}) {event}");
        if self.log.is_some() {
            let (kind, fields) = describe(&event);
            self.write_line(Some(client_handle), kind, &fields);
        }
        Ok(())
    }
    async fn create(&mut self, handle: EmulationHandle) {
        self.write_line(Some(handle), "create", "");
    }
    async fn destroy(&mut self, handle: EmulationHandle) {
        self.write_line(Some(handle), "destroy", "");
    }
    async fn terminate(&mut self) {
        self.write_line(None, "terminate", "");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicUsize, Ordering};

    /// Unique temp directory, removed on drop (no `tempfile` dependency here).
    struct TempDir(PathBuf);

    impl TempDir {
        fn new() -> Self {
            static N: AtomicUsize = AtomicUsize::new(0);
            let dir = std::env::temp_dir().join(format!(
                "roamkey-dummy-test-{}-{}",
                std::process::id(),
                N.fetch_add(1, Ordering::Relaxed)
            ));
            std::fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }
        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[tokio::test]
    async fn events_are_appended_as_json_lines() {
        let dir = TempDir::new();
        let path = dir.path().join("events.jsonl");
        let mut emu = DummyEmulation::with_log_path(Some(&path));
        emu.create(7).await;
        emu.consume(
            Event::Pointer(PointerEvent::Motion {
                time: 0,
                dx: 5.0,
                dy: -2.5,
            }),
            7,
        )
        .await
        .unwrap();
        emu.consume(
            Event::Keyboard(KeyboardEvent::Key {
                time: 0,
                key: 30,
                state: 1,
            }),
            7,
        )
        .await
        .unwrap();
        emu.consume(
            Event::Pointer(PointerEvent::Button {
                time: 0,
                button: 272,
                state: 0,
            }),
            7,
        )
        .await
        .unwrap();
        emu.consume(
            Event::Pointer(PointerEvent::Axis {
                time: 0,
                axis: 0,
                value: f64::NAN,
                momentum: true,
            }),
            7,
        )
        .await
        .unwrap();
        emu.consume(Event::Clipboard(ClipboardEvent::Text("a\"b\n".into())), 7)
            .await
            .unwrap();
        emu.destroy(7).await;
        emu.terminate().await;

        let text = std::fs::read_to_string(&path).unwrap();
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines.len(), 8);
        let strip_t = |l: &str| {
            let rest = l.strip_prefix("{\"t_ms\":").expect("t_ms first");
            rest[rest.find(',').unwrap()..].to_string()
        };
        assert_eq!(strip_t(lines[0]), ",\"handle\":7,\"kind\":\"create\"}");
        assert_eq!(
            strip_t(lines[1]),
            ",\"handle\":7,\"kind\":\"motion\",\"dx\":5,\"dy\":-2.5}"
        );
        assert_eq!(
            strip_t(lines[2]),
            ",\"handle\":7,\"kind\":\"key\",\"key\":30,\"state\":1}"
        );
        assert_eq!(
            strip_t(lines[3]),
            ",\"handle\":7,\"kind\":\"button\",\"button\":272,\"state\":0}"
        );
        assert_eq!(
            strip_t(lines[4]),
            ",\"handle\":7,\"kind\":\"scroll\",\"axis\":0,\"value\":null,\"momentum\":true}"
        );
        assert_eq!(
            strip_t(lines[5]),
            ",\"handle\":7,\"kind\":\"clipboard_text\",\"len\":4}"
        );
        assert_eq!(strip_t(lines[6]), ",\"handle\":7,\"kind\":\"destroy\"}");
        assert_eq!(
            strip_t(lines[7]),
            ",\"handle\":null,\"kind\":\"terminate\"}"
        );
        // t_ms is a non-decreasing integer.
        let ts: Vec<u128> = lines
            .iter()
            .map(|l| {
                let rest = l.strip_prefix("{\"t_ms\":").unwrap();
                rest[..rest.find(',').unwrap()].parse().unwrap()
            })
            .collect();
        assert!(ts.windows(2).all(|w| w[0] <= w[1]));
    }

    #[tokio::test]
    async fn existing_log_is_appended_to() {
        let dir = TempDir::new();
        let path = dir.path().join("events.jsonl");
        DummyEmulation::with_log_path(Some(&path)).create(1).await;
        DummyEmulation::with_log_path(Some(&path)).create(2).await;
        assert_eq!(std::fs::read_to_string(&path).unwrap().lines().count(), 2);
    }

    #[tokio::test]
    async fn unwritable_log_does_not_affect_replay() {
        let mut emu = DummyEmulation::with_log_path(Some(Path::new("/nonexistent-dir/x.jsonl")));
        assert!(emu.log.is_none());
        emu.create(1).await;
        emu.consume(
            Event::Pointer(PointerEvent::Motion {
                time: 0,
                dx: 1.0,
                dy: 1.0,
            }),
            1,
        )
        .await
        .unwrap();
        emu.terminate().await;
    }

    #[tokio::test]
    async fn without_log_nothing_is_written() {
        let mut emu = DummyEmulation::with_log_path(None);
        emu.create(1).await;
        assert!(emu.log.is_none());
    }
}
