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
//! With `ROAMKEY_DUMMY_SCREEN` set (a virtual desktop, see
//! `input_event::dummy_desktop`) the backend also keeps a virtual cursor and
//! writes these records. They never appear without that variable:
//!
//! | `kind`   | extra fields                                                   |
//! |----------|----------------------------------------------------------------|
//! | `warp`   | `x`, `y` (numbers; virtual desktop coordinates). `handle` is `null` |
//! | `edge`   | `side` (`left`/`right`/`top`/`bottom`), `fraction` (0..1 along the edge, across the bounds of the whole desktop) |
//! | `cursor` | `x`, `y` (numbers; only with `ROAMKEY_DUMMY_LOG_CURSOR=1`)     |
//!
//! `warp` is written when the host asks to put the cursor on an entry edge.
//! A `motion` line is followed by an `edge` line when that motion pushed the
//! virtual cursor into the desktop boundary (the cursor stays clamped on the
//! boundary and every further push reports again), then by a `cursor` line.
//! `edge` and `cursor` carry the handle of the motion that caused them.
//! The `edge` hit is also queued for the dummy capture backend of the same
//! process whether or not a log file is configured.
//!
//! Non-finite numbers are written as `null`. A failed write is warned about
//! once and logging stops; replay is never affected.

use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::Path;
use std::time::Instant;

use async_trait::async_trait;
use input_event::display::DisplayLayout;
use input_event::dummy_desktop::{self, EdgeQueue};
use input_event::{ClipboardEvent, Event, KeyboardEvent, PointerEvent};

use crate::error::EmulationError;

use super::{Emulation, EmulationHandle};

const LOG_ENV: &str = "ROAMKEY_DUMMY_LOG";
const LOG_CURSOR_ENV: &str = "ROAMKEY_DUMMY_LOG_CURSOR";

/// Shared with the dummy capture backend so both write on one clock.
fn process_start() -> Instant {
    dummy_desktop::process_start()
}

/// Virtual desktop state; present only when `ROAMKEY_DUMMY_SCREEN` is set.
struct Desktop {
    layout: DisplayLayout,
    cursor: (f64, f64),
    queue: EdgeQueue,
    log_cursor: bool,
}

impl Desktop {
    fn new(layout: DisplayLayout, queue: EdgeQueue, log_cursor: bool) -> Self {
        let cursor = layout.bounds().map_or((0.0, 0.0), |b| {
            (
                f64::from(b.x()) + f64::from(b.width()) / 2.0,
                f64::from(b.y()) + f64::from(b.height()) / 2.0,
            )
        });
        Self {
            layout,
            cursor,
            queue,
            log_cursor,
        }
    }
}

pub(crate) struct DummyEmulation {
    log: Option<File>,
    desktop: Option<Desktop>,
}

impl Default for DummyEmulation {
    fn default() -> Self {
        Self::new()
    }
}

impl DummyEmulation {
    pub(crate) fn new() -> Self {
        let path = std::env::var(LOG_ENV).ok().filter(|p| !p.is_empty());
        let mut emulation = Self::with_log_path(path.as_deref().map(Path::new));
        if let Some(layout) = dummy_desktop::configured_layout() {
            let log_cursor = std::env::var(LOG_CURSOR_ENV).is_ok_and(|v| v == "1");
            log::info!(
                "dummy emulation: virtual desktop enabled ({} screen(s))",
                layout.len()
            );
            emulation.desktop = Some(Desktop::new(layout, EdgeQueue::global(), log_cursor));
        }
        emulation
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
        Self { log, desktop: None }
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
    dummy_desktop::json_num(v)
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
        Event::Clipboard(ClipboardEvent::Image(image)) => (
            "clipboard_image",
            format!(
                ",\"width\":{},\"height\":{},\"len\":{}",
                image.width,
                image.height,
                image.rgba.len()
            ),
        ),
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
        // Never the event itself: it may be a key press.
        log::trace!("received an event for client {client_handle}");
        if self.log.is_some() {
            let (kind, fields) = describe(&event);
            self.write_line(Some(client_handle), kind, &fields);
        }
        if let Event::Pointer(PointerEvent::Motion { dx, dy, .. }) = &event {
            self.track_motion(client_handle, *dx, *dy);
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

    fn display_layout(&mut self) -> Option<DisplayLayout> {
        self.desktop.as_ref().map(|d| d.layout.clone())
    }

    fn supports_edge_warp(&self) -> bool {
        self.desktop.is_some()
    }

    async fn warp_cursor_in_layout(
        &mut self,
        x: i32,
        y: i32,
        layout: &DisplayLayout,
    ) -> Result<(), EmulationError> {
        let Some(desktop) = self.desktop.as_mut() else {
            return self.warp_cursor(x, y).await;
        };
        // `x`/`y` are relative to the union origin of the snapshot.
        let (origin_x, origin_y) = layout
            .origin()
            .ok_or(EmulationError::DisplayTopologyUnavailable)?;
        let (gx, gy) = (
            i64::from(origin_x) + i64::from(x),
            i64::from(origin_y) + i64::from(y),
        );
        desktop.cursor = (gx as f64, gy as f64);
        self.write_line(None, "warp", &format!(",\"x\":{gx},\"y\":{gy}"));
        Ok(())
    }
}

impl DummyEmulation {
    /// Integrate a relative motion into the virtual cursor (virtual desktop
    /// only): log and queue a boundary hit, then log the cursor if asked to.
    fn track_motion(&mut self, handle: EmulationHandle, dx: f64, dy: f64) {
        let Some(desktop) = self.desktop.as_mut() else {
            return;
        };
        let (cursor, hit) = dummy_desktop::apply_motion(&desktop.layout, desktop.cursor, dx, dy);
        desktop.cursor = cursor;
        let queue = desktop.queue.clone();
        let log_cursor = desktop.log_cursor;
        if let Some(hit) = hit {
            let fields = format!(
                ",\"side\":\"{}\",\"fraction\":{}",
                dummy_desktop::edge_name(hit.edge),
                num(hit.fraction)
            );
            self.write_line(Some(handle), "edge", &fields);
            queue.push(hit);
        }
        if log_cursor {
            let fields = format!(",\"x\":{},\"y\":{}", num(cursor.0), num(cursor.1));
            self.write_line(Some(handle), "cursor", &fields);
        }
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

    fn desktop_emulation(
        path: Option<&Path>,
        spec: &str,
        queue: &EdgeQueue,
        log_cursor: bool,
    ) -> DummyEmulation {
        let mut emu = DummyEmulation::with_log_path(path);
        let layout = dummy_desktop::parse_screen_spec(spec).unwrap();
        emu.desktop = Some(Desktop::new(layout, queue.clone(), log_cursor));
        emu
    }

    fn motion(dx: f64, dy: f64) -> Event {
        Event::Pointer(PointerEvent::Motion { time: 0, dx, dy })
    }

    /// Log lines with the `t_ms` prefix removed.
    fn bodies(path: &Path) -> Vec<String> {
        std::fs::read_to_string(path)
            .unwrap()
            .lines()
            .map(|l| {
                let rest = l.strip_prefix("{\"t_ms\":").unwrap();
                rest[rest.find(',').unwrap()..].to_string()
            })
            .collect()
    }

    #[tokio::test]
    async fn virtual_desktop_warp_motion_and_edge_are_logged_and_queued() {
        let dir = TempDir::new();
        let path = dir.path().join("events.jsonl");
        let queue = EdgeQueue::new();
        let mut emu = desktop_emulation(Some(&path), "1920x1080", &queue, true);
        assert!(emu.supports_edge_warp());
        assert_eq!(emu.display_layout().unwrap().len(), 1);

        let layout = emu.display_layout().unwrap();
        emu.warp_cursor_in_layout(0, 324, &layout).await.unwrap();
        emu.consume(motion(100.0, 0.0), 4).await.unwrap();
        assert_eq!(queue.try_pop(), None);
        emu.consume(motion(5000.0, 0.0), 4).await.unwrap();

        assert_eq!(
            bodies(&path),
            vec![
                ",\"handle\":null,\"kind\":\"warp\",\"x\":0,\"y\":324}",
                ",\"handle\":4,\"kind\":\"motion\",\"dx\":100,\"dy\":0}",
                ",\"handle\":4,\"kind\":\"cursor\",\"x\":100,\"y\":324}",
                ",\"handle\":4,\"kind\":\"motion\",\"dx\":5000,\"dy\":0}",
                ",\"handle\":4,\"kind\":\"edge\",\"side\":\"right\",\"fraction\":0.3}",
                ",\"handle\":4,\"kind\":\"cursor\",\"x\":1919,\"y\":324}",
            ]
        );
        let hit = queue.try_pop().expect("edge hit queued");
        assert_eq!(hit.edge, input_event::display::DisplayEdge::Right);
        assert!((hit.fraction - 0.3).abs() < 1e-9);
        assert_eq!(queue.try_pop(), None);
    }

    #[tokio::test]
    async fn warp_adds_the_layout_origin_and_cursor_log_is_opt_in() {
        let dir = TempDir::new();
        let path = dir.path().join("events.jsonl");
        let queue = EdgeQueue::new();
        let mut emu = desktop_emulation(Some(&path), "800x600@-800,10", &queue, false);
        let layout = emu.display_layout().unwrap();
        emu.warp_cursor_in_layout(799, 5, &layout).await.unwrap();
        emu.consume(motion(0.0, -100.0), 1).await.unwrap();
        assert_eq!(
            bodies(&path),
            vec![
                ",\"handle\":null,\"kind\":\"warp\",\"x\":-1,\"y\":15}",
                ",\"handle\":1,\"kind\":\"motion\",\"dx\":0,\"dy\":-100}",
                ",\"handle\":1,\"kind\":\"edge\",\"side\":\"top\",\"fraction\":0.99875}",
            ]
        );
    }

    #[tokio::test]
    async fn edge_is_queued_even_without_a_log_file() {
        let queue = EdgeQueue::new();
        let mut emu = desktop_emulation(None, "100x100", &queue, false);
        emu.consume(motion(-1000.0, 0.0), 1).await.unwrap();
        assert_eq!(
            queue.try_pop().map(|h| h.edge),
            Some(input_event::display::DisplayEdge::Left)
        );
    }

    #[tokio::test]
    async fn without_a_virtual_desktop_nothing_extra_happens() {
        let dir = TempDir::new();
        let path = dir.path().join("events.jsonl");
        let mut emu = DummyEmulation::with_log_path(Some(&path));
        assert!(!emu.supports_edge_warp());
        assert!(emu.display_layout().is_none());
        assert!(emu.display_bounds().is_none());
        let layout = DisplayLayout::new([(0, 0, 100, 100)]);
        emu.warp_cursor_in_layout(5, 5, &layout).await.unwrap();
        emu.consume(motion(1.0e6, 0.0), 1).await.unwrap();
        assert_eq!(
            bodies(&path),
            vec![",\"handle\":1,\"kind\":\"motion\",\"dx\":1000000,\"dy\":0}"]
        );
    }

    #[tokio::test]
    async fn without_log_nothing_is_written() {
        let mut emu = DummyEmulation::with_log_path(None);
        emu.create(1).await;
        assert!(emu.log.is_none());
    }
}
