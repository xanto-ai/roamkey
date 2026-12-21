//! Dummy capture backend.
//!
//! Without `ROAMKEY_DUMMY_SCRIPT` it fires a single "begin capture" on the
//! left edge at the first poll and then emits a motion event every
//! millisecond.
//!
//! With `ROAMKEY_DUMMY_SCRIPT=<file>` (test-only) it instead executes the
//! script, one instruction per line, and stays silent once the script is
//! done. Blank lines and lines starting with `#` are ignored (a trailing
//! `# comment` is stripped too):
//!
//! ```text
//! wait <ms>                       # sleep (async timer, script clock starts at creation)
//! begin <left|right|top|bottom>   # edge hit: start capturing on that edge
//! begin <side> <fraction>         # same, with the hit position along the edge
//!                                 # (0.0..=1.0 across the whole desktop; reported
//!                                 # as `normalized_cursor`: left (0, f), right (1, f),
//!                                 # top (f, 0), bottom (f, 1))
//! waitfile <path>                 # wait (polling) until the file exists, then restart
//!                                 # the script clock so later `wait`s count from here;
//!                                 # the path is one word (no spaces, no `#`)
//! move <dx> <dy>                  # relative pointer motion
//! key <code> <down|up>            # keyboard key; <code> is the decimal scancode
//! button <code> <down|up>         # pointer button; <code> is the decimal button code
//! release                         # the backend ends the capture (like AutoRelease)
//! ```
//!
//! `move`, `key` and `button` are skipped (debug log) while not capturing,
//! i.e. before the first `begin`, and after `release` (either the script
//! instruction or an upper-layer `Capture::release()`), until the next
//! `begin`. `wait` always applies. A missing file or an unparsable line is
//! logged as a warning and skipped; the backend never panics on bad input.
//!
//! # Virtual desktop (`ROAMKEY_DUMMY_SCREEN`)
//!
//! With `ROAMKEY_DUMMY_SCREEN` set (see `input_event::dummy_desktop`) the
//! backend additionally:
//!
//! * reports that desktop through `display_layout` and supports report-only
//!   edges (`set_report_only` returns `true`; without the variable it records
//!   nothing and returns `false`);
//! * subscribes to the boundary hits the dummy emulation backend of the same
//!   process produces. A hit on an edge that was `create`d becomes
//!   `EdgeReport` if that edge is report-only (`set_report_only`) and
//!   `Begin` with the hit fraction otherwise;
//!   hits on edges that were never created are dropped (the cursor just
//!   stays inside);
//! * appends `{"kind":"capture_release","x":..,"y":..}` to `ROAMKEY_DUMMY_LOG`
//!   on every `release` (`x`, `y` are the landing point, `null` when none);
//! * stays silent without a script instead of generating the demo motion, so
//!   an instance without `ROAMKEY_DUMMY_SCRIPT` only reacts to boundary hits.
//!
//! Without the variable none of this happens.

use std::collections::HashSet;
use std::f64::consts::PI;
use std::fs::{File, OpenOptions};
use std::future::Future;
use std::io::Write;
use std::path::PathBuf;
use std::pin::Pin;
use std::task::{Context, Poll, ready};
use std::time::Duration;

use async_trait::async_trait;
use futures_core::Stream;
use input_event::CrossingModifier;
use input_event::KeyboardEvent;
use input_event::PointerEvent;
use input_event::display::{DisplayEdge, DisplayLayout};
use input_event::dummy_desktop::{self, EdgeHit, EdgeQueue};
use tokio::time::{self, Instant, Interval, Sleep};

use super::{Capture, CaptureError, CaptureEvent, Position};

const SCRIPT_ENV: &str = "ROAMKEY_DUMMY_SCRIPT";
const LOG_ENV: &str = "ROAMKEY_DUMMY_LOG";
/// How often `waitfile` looks for its file.
const WAITFILE_POLL: Duration = Duration::from_millis(20);

/// One parsed script instruction.
#[derive(Debug, Clone, PartialEq)]
enum Instruction {
    Wait(u64),
    Begin(Position),
    /// `begin <side> <fraction>`
    BeginAt(Position, f32),
    /// `waitfile <path>`
    WaitFile(PathBuf),
    Move(f64, f64),
    Key {
        key: u32,
        down: bool,
    },
    Button {
        button: u32,
        down: bool,
    },
    Release,
}

fn parse_down_up(word: &str) -> Result<bool, String> {
    match word {
        "down" => Ok(true),
        "up" => Ok(false),
        other => Err(format!("expected `down` or `up`, got `{other}`")),
    }
}

fn parse_position(word: &str) -> Result<Position, String> {
    match word {
        "left" => Ok(Position::Left),
        "right" => Ok(Position::Right),
        "top" => Ok(Position::Top),
        "bottom" => Ok(Position::Bottom),
        other => Err(format!(
            "expected `left`, `right`, `top` or `bottom`, got `{other}`"
        )),
    }
}

fn parse_fraction(word: &str) -> Result<f32, String> {
    let v: f32 = parse_num(word, "fraction")?;
    if v.is_finite() && (0.0..=1.0).contains(&v) {
        Ok(v)
    } else {
        Err(format!("fraction `{word}` is outside 0.0..=1.0"))
    }
}

fn parse_num<T: std::str::FromStr>(word: &str, what: &str) -> Result<T, String> {
    word.parse().map_err(|_| format!("invalid {what} `{word}`"))
}

fn parse_delta(word: &str, what: &str) -> Result<f64, String> {
    let v: f64 = parse_num(word, what)?;
    if v.is_finite() {
        Ok(v)
    } else {
        Err(format!("invalid {what} `{word}`"))
    }
}

/// Parse one script line. `Ok(None)` for blank lines and comments.
fn parse_line(line: &str) -> Result<Option<Instruction>, String> {
    let line = line.split('#').next().unwrap_or("").trim();
    if line.is_empty() {
        return Ok(None);
    }
    let words: Vec<&str> = line.split_whitespace().collect();
    let args = &words[1..];
    let arity = |n: usize| -> Result<(), String> {
        if args.len() == n {
            Ok(())
        } else {
            Err(format!(
                "`{}` takes {n} argument(s), got {}",
                words[0],
                args.len()
            ))
        }
    };
    let ins = match words[0] {
        "wait" => {
            arity(1)?;
            Instruction::Wait(parse_num(args[0], "milliseconds")?)
        }
        "begin" => match args.len() {
            1 => Instruction::Begin(parse_position(args[0])?),
            2 => Instruction::BeginAt(parse_position(args[0])?, parse_fraction(args[1])?),
            n => return Err(format!("`begin` takes 1 or 2 argument(s), got {n}")),
        },
        "waitfile" => {
            arity(1)?;
            Instruction::WaitFile(PathBuf::from(args[0]))
        }
        "move" => {
            arity(2)?;
            Instruction::Move(parse_delta(args[0], "dx")?, parse_delta(args[1], "dy")?)
        }
        "key" => {
            arity(2)?;
            Instruction::Key {
                key: parse_num(args[0], "key code")?,
                down: parse_down_up(args[1])?,
            }
        }
        "button" => {
            arity(2)?;
            Instruction::Button {
                button: parse_num(args[0], "button code")?,
                down: parse_down_up(args[1])?,
            }
        }
        "release" => {
            arity(0)?;
            Instruction::Release
        }
        other => return Err(format!("unknown instruction `{other}`")),
    };
    Ok(Some(ins))
}

/// Parse a whole script; bad lines are logged and skipped.
fn parse_script(text: &str, origin: &str) -> Vec<Instruction> {
    let mut out = Vec::new();
    for (i, line) in text.lines().enumerate() {
        match parse_line(line) {
            Ok(Some(ins)) => out.push(ins),
            Ok(None) => {}
            Err(e) => log::warn!("dummy capture script {origin}:{}: {e}; line skipped", i + 1),
        }
    }
    out
}

/// Scripted mode state (see the module documentation).
struct Script {
    instructions: Vec<Instruction>,
    next: usize,
    /// Virtual script clock: creation time plus all `wait`s executed so far.
    next_at: Instant,
    timer: Option<Pin<Box<Sleep>>>,
    /// Edge of the current capture; `None` while not capturing.
    capturing: Option<Position>,
}

/// Virtual desktop state; present only when `ROAMKEY_DUMMY_SCREEN` is set.
struct Desktop {
    layout: DisplayLayout,
    queue: EdgeQueue,
    log: Option<File>,
}

pub struct DummyInputCapture {
    start: Option<Instant>,
    interval: Interval,
    offset: (i32, i32),
    script: Option<Script>,
    desktop: Option<Desktop>,
    /// Edges that were `create`d (only consulted for virtual-desktop hits).
    created: HashSet<Position>,
    /// Edges switched to report-only; cleared by `destroy`.
    report_only: HashSet<Position>,
}

/// Normalized hit point on the `pos` edge for a cross-axis `fraction`.
fn normalized_edge_point(pos: Position, fraction: f32) -> (f32, f32) {
    match pos {
        Position::Left => (0.0, fraction),
        Position::Right => (1.0, fraction),
        Position::Top => (fraction, 0.0),
        Position::Bottom => (fraction, 1.0),
    }
}

fn position_of(edge: DisplayEdge) -> Position {
    match edge {
        DisplayEdge::Left => Position::Left,
        DisplayEdge::Right => Position::Right,
        DisplayEdge::Top => Position::Top,
        DisplayEdge::Bottom => Position::Bottom,
    }
}

impl DummyInputCapture {
    pub fn new() -> Self {
        let path = std::env::var(SCRIPT_ENV).ok().filter(|p| !p.is_empty());
        let script = path.map(|path| match std::fs::read_to_string(&path) {
            Ok(text) => {
                log::info!("dummy capture: running script {path}");
                parse_script(&text, &path)
            }
            Err(e) => {
                log::warn!("dummy capture: cannot read script {path}: {e}");
                Vec::new()
            }
        });
        let layout = dummy_desktop::configured_layout();
        // Without a script the demo motion would swamp the boundary hits, so
        // a virtual-desktop instance stays silent instead.
        let script = match (&layout, script) {
            (Some(_), None) => Some(Vec::new()),
            (_, script) => script,
        };
        let capture = Self::with_script(script);
        let Some(layout) = layout else {
            return capture;
        };
        let log = std::env::var(LOG_ENV)
            .ok()
            .filter(|p| !p.is_empty())
            .and_then(|path| {
                OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(&path)
                    .map_err(|e| log::warn!("dummy capture: cannot open {path}: {e}"))
                    .ok()
            });
        capture.with_desktop(layout, EdgeQueue::global(), log)
    }

    /// Enable the virtual desktop (see the module documentation).
    fn with_desktop(mut self, layout: DisplayLayout, queue: EdgeQueue, log: Option<File>) -> Self {
        log::info!(
            "dummy capture: virtual desktop enabled ({} screen(s))",
            layout.len()
        );
        self.desktop = Some(Desktop { layout, queue, log });
        self
    }

    fn with_script(script: Option<Vec<Instruction>>) -> Self {
        Self {
            start: None,
            interval: time::interval(Duration::from_millis(1)),
            offset: (0, 0),
            script: script.map(|instructions| Script {
                instructions,
                next: 0,
                next_at: Instant::now(),
                timer: None,
                capturing: None,
            }),
            desktop: None,
            created: HashSet::new(),
            report_only: HashSet::new(),
        }
    }

    /// Turn a boundary hit of the virtual desktop into a capture event.
    fn edge_event(&mut self, hit: EdgeHit) -> Option<(Position, CaptureEvent)> {
        let pos = position_of(hit.edge);
        if !self.created.contains(&pos) {
            log::debug!("dummy capture: hit on {pos} ignored, no capture created there");
            return None;
        }
        let normalized_cursor = Some(normalized_edge_point(pos, hit.fraction as f32));
        if self.report_only.contains(&pos) {
            return Some((pos, CaptureEvent::EdgeReport { normalized_cursor }));
        }
        if let Some(script) = self.script.as_mut() {
            script.capturing = Some(pos);
        }
        Some((
            pos,
            CaptureEvent::Begin {
                cursor: None,
                normalized_cursor,
                #[cfg(target_os = "macos")]
                returning_files: None,
            },
        ))
    }

    /// Append a `capture_release` record to the shared dummy log.
    fn log_release(&mut self, target: Option<(i32, i32)>) {
        let Some(desktop) = self.desktop.as_mut() else {
            return;
        };
        let Some(file) = desktop.log.as_mut() else {
            return;
        };
        let fields = match target {
            Some((x, y)) => format!(",\"x\":{x},\"y\":{y}"),
            None => ",\"x\":null,\"y\":null".to_string(),
        };
        let line = dummy_desktop::log_line(None, "capture_release", &fields);
        if let Err(e) = file.write_all(line.as_bytes()).and_then(|_| file.flush()) {
            log::warn!("dummy capture: writing event log failed: {e}; logging stopped");
            desktop.log = None;
        }
    }
}

impl Script {
    fn poll_next(&mut self, cx: &mut Context<'_>) -> Poll<(Position, CaptureEvent)> {
        loop {
            if let Some(timer) = self.timer.as_mut() {
                ready!(timer.as_mut().poll(cx));
                self.timer = None;
            }
            // Script finished: stay quiet forever.
            let Some(ins) = self.instructions.get(self.next).cloned() else {
                return Poll::Pending;
            };
            self.next += 1;
            let pointer = |e| CaptureEvent::Input(input_event::Event::Pointer(e));
            let event = match ins {
                Instruction::Wait(ms) => {
                    self.next_at += Duration::from_millis(ms);
                    self.timer = Some(Box::pin(time::sleep_until(self.next_at)));
                    continue;
                }
                Instruction::Begin(pos) => {
                    self.capturing = Some(pos);
                    (
                        pos,
                        CaptureEvent::Begin {
                            cursor: None,
                            normalized_cursor: None,
                            #[cfg(target_os = "macos")]
                            returning_files: None,
                        },
                    )
                }
                Instruction::BeginAt(pos, fraction) => {
                    self.capturing = Some(pos);
                    (
                        pos,
                        CaptureEvent::Begin {
                            cursor: None,
                            normalized_cursor: Some(normalized_edge_point(pos, fraction)),
                            #[cfg(target_os = "macos")]
                            returning_files: None,
                        },
                    )
                }
                Instruction::WaitFile(path) => {
                    if path.exists() {
                        // The file's arrival is the new time zero for `wait`.
                        self.next_at = Instant::now();
                    } else {
                        self.next -= 1;
                        self.timer = Some(Box::pin(time::sleep(WAITFILE_POLL)));
                    }
                    continue;
                }
                Instruction::Release => match self.capturing.take() {
                    Some(pos) => (pos, CaptureEvent::AutoRelease),
                    None => {
                        log::debug!("dummy capture script: `release` while not capturing; skipped");
                        continue;
                    }
                },
                other => {
                    let Some(pos) = self.capturing else {
                        log::debug!("dummy capture script: {other:?} skipped, not capturing");
                        continue;
                    };
                    let event = match other {
                        Instruction::Move(dx, dy) => {
                            pointer(PointerEvent::Motion { time: 0, dx, dy })
                        }
                        Instruction::Key { key, down } => {
                            CaptureEvent::Input(input_event::Event::Keyboard(KeyboardEvent::Key {
                                time: 0,
                                key,
                                state: down as u8,
                            }))
                        }
                        Instruction::Button { button, down } => pointer(PointerEvent::Button {
                            time: 0,
                            button,
                            state: down as u32,
                        }),
                        _ => unreachable!("handled above"),
                    };
                    (pos, event)
                }
            };
            return Poll::Ready(event);
        }
    }
}

impl Default for DummyInputCapture {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl Capture for DummyInputCapture {
    async fn create(&mut self, pos: Position) -> Result<(), CaptureError> {
        self.created.insert(pos);
        Ok(())
    }

    async fn destroy(&mut self, pos: Position) -> Result<(), CaptureError> {
        self.created.remove(&pos);
        self.report_only.remove(&pos);
        Ok(())
    }

    async fn release(&mut self, warp_target: Option<(i32, i32)>) -> Result<(), CaptureError> {
        if let Some(script) = self.script.as_mut() {
            script.capturing = None;
        }
        self.log_release(warp_target);
        Ok(())
    }

    async fn set_report_only(&mut self, pos: Position, on: bool) -> Result<bool, CaptureError> {
        // Without a virtual desktop there is no cursor that could hit an
        // edge, so report-only edges are unsupported (the trait default).
        if self.desktop.is_none() {
            return Ok(false);
        }
        if on {
            self.report_only.insert(pos);
        } else {
            self.report_only.remove(&pos);
        }
        Ok(true)
    }

    fn display_layout(&self) -> Option<DisplayLayout> {
        self.desktop.as_ref().map(|d| d.layout.clone())
    }

    async fn set_crossing_modifier(
        &mut self,
        _pos: Position,
        _modifier: Option<CrossingModifier>,
    ) -> Result<(), CaptureError> {
        Ok(())
    }

    async fn terminate(&mut self) -> Result<(), CaptureError> {
        Ok(())
    }
}

const FREQUENCY_HZ: f64 = 1.0;
const RADIUS: f64 = 100.0;

impl Stream for DummyInputCapture {
    type Item = Result<(Position, CaptureEvent), CaptureError>;

    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        if let Some(queue) = self.desktop.as_ref().map(|d| d.queue.clone()) {
            while let Poll::Ready(hit) = queue.poll_pop(cx) {
                if let Some(item) = self.edge_event(hit) {
                    return Poll::Ready(Some(Ok(item)));
                }
            }
        }
        if let Some(script) = self.script.as_mut() {
            let (pos, event) = ready!(script.poll_next(cx));
            return Poll::Ready(Some(Ok((pos, event))));
        }
        let current = ready!(self.interval.poll_tick(cx));
        let event = match self.start {
            None => {
                self.start.replace(current);
                CaptureEvent::Begin {
                    cursor: None,
                    normalized_cursor: None,
                    #[cfg(target_os = "macos")]
                    returning_files: None,
                }
            }
            Some(start) => {
                let elapsed = start.elapsed();
                let elapsed_sec_f64 = elapsed.as_secs_f64();
                let second_fraction = elapsed_sec_f64 - elapsed_sec_f64 as u64 as f64;
                let radians = second_fraction * 2. * PI * FREQUENCY_HZ;
                let offset = (radians.cos() * RADIUS * 2., (radians * 2.).sin() * RADIUS);
                let offset = (offset.0 as i32, offset.1 as i32);
                let relative_motion = (offset.0 - self.offset.0, offset.1 - self.offset.1);
                self.offset = offset;
                let (dx, dy) = (relative_motion.0 as f64, relative_motion.1 as f64);
                CaptureEvent::Input(input_event::Event::Pointer(PointerEvent::Motion {
                    time: 0,
                    dx,
                    dy,
                }))
            }
        };
        Poll::Ready(Some(Ok((Position::Left, event))))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use input_event::Event;
    use std::future::poll_fn;

    async fn next(c: &mut DummyInputCapture) -> (Position, CaptureEvent) {
        let item = poll_fn(|cx| Pin::new(&mut *c).poll_next(cx)).await;
        item.expect("stream ended").expect("capture error")
    }

    async fn is_silent(c: &mut DummyInputCapture) -> bool {
        tokio::time::timeout(Duration::from_millis(100), next(c))
            .await
            .is_err()
    }

    fn ok(line: &str) -> Instruction {
        parse_line(line).unwrap().unwrap()
    }

    #[test]
    fn parses_every_instruction() {
        assert_eq!(ok("wait 500"), Instruction::Wait(500));
        assert_eq!(ok("begin right"), Instruction::Begin(Position::Right));
        assert_eq!(ok("begin left"), Instruction::Begin(Position::Left));
        assert_eq!(ok("begin top"), Instruction::Begin(Position::Top));
        assert_eq!(ok("begin bottom"), Instruction::Begin(Position::Bottom));
        assert_eq!(ok("move 5 -3"), Instruction::Move(5.0, -3.0));
        assert_eq!(ok("move 1.5 0"), Instruction::Move(1.5, 0.0));
        assert_eq!(
            ok("key 30 down"),
            Instruction::Key {
                key: 30,
                down: true
            }
        );
        assert_eq!(
            ok("key 30 up"),
            Instruction::Key {
                key: 30,
                down: false
            }
        );
        assert_eq!(
            ok("button 272 down"),
            Instruction::Button {
                button: 272,
                down: true
            }
        );
        assert_eq!(ok("release"), Instruction::Release);
    }

    #[test]
    fn ignores_comments_blank_lines_and_extra_whitespace() {
        assert_eq!(parse_line(""), Ok(None));
        assert_eq!(parse_line("   \t "), Ok(None));
        assert_eq!(parse_line("# comment"), Ok(None));
        assert_eq!(parse_line("   # indented comment"), Ok(None));
        assert_eq!(ok("  wait   10  # trailing"), Instruction::Wait(10));
    }

    #[test]
    fn rejects_invalid_lines() {
        for bad in [
            "wait",
            "wait abc",
            "wait -5",
            "wait 1 2",
            "begin",
            "begin middle",
            "begin Left",
            "move 1",
            "move a b",
            "move nan 0",
            "move inf 0",
            "key 30",
            "key 30 sideways",
            "key -1 down",
            "key 99999999999 down",
            "button x down",
            "button 1",
            "release now",
            "jump 3",
        ] {
            assert!(parse_line(bad).is_err(), "`{bad}` should be rejected");
        }
    }

    #[test]
    fn bad_lines_are_skipped_not_fatal() {
        let script = parse_script("wait 1\nbogus\n\n# c\nrelease\nmove x\n", "test");
        assert_eq!(script, vec![Instruction::Wait(1), Instruction::Release]);
    }

    #[tokio::test]
    async fn missing_script_file_leaves_backend_silent() {
        // `new()` reads the environment; exercise the same fallback directly.
        let text = std::fs::read_to_string("/nonexistent/roamkey-dummy-script");
        assert!(text.is_err());
        let mut c = DummyInputCapture::with_script(Some(Vec::new()));
        assert!(is_silent(&mut c).await);
    }

    #[tokio::test]
    async fn without_script_behaviour_is_unchanged() {
        let mut c = DummyInputCapture::with_script(None);
        let (pos, ev) = next(&mut c).await;
        assert_eq!(pos, Position::Left);
        assert!(matches!(
            ev,
            CaptureEvent::Begin {
                cursor: None,
                normalized_cursor: None,
                ..
            }
        ));
        let (pos, ev) = next(&mut c).await;
        assert_eq!(pos, Position::Left);
        assert!(matches!(
            ev,
            CaptureEvent::Input(Event::Pointer(PointerEvent::Motion { .. }))
        ));
    }

    #[tokio::test]
    async fn script_runs_in_order_and_then_stays_silent() {
        let script = parse_script(
            "wait 20\nbegin right\nwait 5\nmove 5 0\nkey 30 down\nkey 30 up\nbutton 272 down\nrelease\nmove 1 1\n",
            "test",
        );
        let started = Instant::now();
        let mut c = DummyInputCapture::with_script(Some(script));

        let (pos, ev) = next(&mut c).await;
        assert!(started.elapsed() >= Duration::from_millis(20));
        assert_eq!(pos, Position::Right);
        assert!(matches!(ev, CaptureEvent::Begin { cursor: None, .. }));

        let (pos, ev) = next(&mut c).await;
        assert_eq!(pos, Position::Right);
        assert!(matches!(
            ev,
            CaptureEvent::Input(Event::Pointer(PointerEvent::Motion {
                dx, dy, ..
            })) if dx == 5.0 && dy == 0.0
        ));
        let (_, ev) = next(&mut c).await;
        assert!(matches!(
            ev,
            CaptureEvent::Input(Event::Keyboard(KeyboardEvent::Key {
                key: 30,
                state: 1,
                ..
            }))
        ));
        let (_, ev) = next(&mut c).await;
        assert!(matches!(
            ev,
            CaptureEvent::Input(Event::Keyboard(KeyboardEvent::Key {
                key: 30,
                state: 0,
                ..
            }))
        ));
        let (_, ev) = next(&mut c).await;
        assert!(matches!(
            ev,
            CaptureEvent::Input(Event::Pointer(PointerEvent::Button {
                button: 272,
                state: 1,
                ..
            }))
        ));
        let (pos, ev) = next(&mut c).await;
        assert_eq!(pos, Position::Right);
        assert!(matches!(ev, CaptureEvent::AutoRelease));
        // `move 1 1` after release is skipped, and the script is over.
        assert!(is_silent(&mut c).await);
    }

    #[tokio::test]
    async fn input_before_begin_and_after_upper_layer_release_is_skipped() {
        let script = parse_script(
            "move 1 1\nbegin top\nmove 2 2\nwait 50\nmove 3 3\nbegin left\nmove 4 4\n",
            "test",
        );
        let mut c = DummyInputCapture::with_script(Some(script));
        let (pos, _) = next(&mut c).await;
        assert_eq!(pos, Position::Top);
        let (_, ev) = next(&mut c).await;
        assert!(matches!(
            ev,
            CaptureEvent::Input(Event::Pointer(PointerEvent::Motion { dx, .. })) if dx == 2.0
        ));
        // Upper layer releases while the script is waiting: `move 3 3` is skipped.
        c.release(None).await.unwrap();
        let (pos, ev) = next(&mut c).await;
        assert_eq!(pos, Position::Left);
        assert!(matches!(ev, CaptureEvent::Begin { .. }));
        let (_, ev) = next(&mut c).await;
        assert!(matches!(
            ev,
            CaptureEvent::Input(Event::Pointer(PointerEvent::Motion { dx, .. })) if dx == 4.0
        ));
    }

    fn desktop_capture(
        script: &str,
        queue: &EdgeQueue,
        log: Option<&std::path::Path>,
    ) -> DummyInputCapture {
        let layout = dummy_desktop::parse_screen_spec("1920x1080").unwrap();
        let log = log.map(|p| {
            OpenOptions::new()
                .create(true)
                .append(true)
                .open(p)
                .unwrap()
        });
        DummyInputCapture::with_script(Some(parse_script(script, "test"))).with_desktop(
            layout,
            queue.clone(),
            log,
        )
    }

    fn hit(edge: DisplayEdge, fraction: f64) -> EdgeHit {
        EdgeHit { edge, fraction }
    }

    #[test]
    fn parses_new_instructions() {
        assert_eq!(
            ok("begin right 0.30"),
            Instruction::BeginAt(Position::Right, 0.3)
        );
        assert_eq!(ok("begin top 0"), Instruction::BeginAt(Position::Top, 0.0));
        assert_eq!(
            ok("begin left 1"),
            Instruction::BeginAt(Position::Left, 1.0)
        );
        assert_eq!(
            ok("waitfile /tmp/x-sync # go"),
            Instruction::WaitFile(PathBuf::from("/tmp/x-sync"))
        );
        // The old spelling still works.
        assert_eq!(ok("begin right"), Instruction::Begin(Position::Right));
        for bad in [
            "begin right 1.5",
            "begin right -0.1",
            "begin right nan",
            "begin right x",
            "begin middle 0.5",
            "begin right 0.5 0.5",
            "waitfile",
            "waitfile a b",
        ] {
            assert!(parse_line(bad).is_err(), "`{bad}` should be rejected");
        }
    }

    #[tokio::test]
    async fn begin_with_fraction_reports_the_normalized_point() {
        let mut c = DummyInputCapture::with_script(Some(parse_script(
            "begin right 0.25\nbegin top 0.5\n",
            "test",
        )));
        let (pos, ev) = next(&mut c).await;
        assert_eq!(pos, Position::Right);
        assert!(matches!(
            ev,
            CaptureEvent::Begin {
                cursor: None,
                normalized_cursor: Some((nx, ny)),
                ..
            } if nx == 1.0 && ny == 0.25
        ));
        let (pos, ev) = next(&mut c).await;
        assert_eq!(pos, Position::Top);
        assert!(matches!(
            ev,
            CaptureEvent::Begin { normalized_cursor: Some((nx, ny)), .. } if nx == 0.5 && ny == 0.0
        ));
    }

    #[tokio::test]
    async fn waitfile_blocks_until_the_file_exists_and_restarts_the_clock() {
        let dir = std::env::temp_dir().join(format!("roamkey-dummy-cap-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let flag = dir.join("go");
        let _ = std::fs::remove_file(&flag);
        let script = format!(
            "wait 10\nwaitfile {}\nwait 60\nbegin left\n",
            flag.display()
        );
        let mut c = DummyInputCapture::with_script(Some(parse_script(&script, "test")));
        assert!(is_silent(&mut c).await, "must wait for the file");
        std::fs::write(&flag, b"").unwrap();
        let created = Instant::now();
        let (pos, _) = next(&mut c).await;
        assert_eq!(pos, Position::Left);
        // The 60 ms wait counts from the file's arrival, not from creation.
        assert!(created.elapsed() >= Duration::from_millis(55));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[tokio::test]
    async fn hits_become_edge_reports_or_returning_begins() {
        let queue = EdgeQueue::new();
        let mut c = desktop_capture("", &queue, None);
        c.create(Position::Right).await.unwrap();
        c.create(Position::Left).await.unwrap();
        assert!(c.set_report_only(Position::Right, true).await.unwrap());
        assert_eq!(c.display_layout().unwrap().len(), 1);

        queue.push(hit(DisplayEdge::Right, 0.4));
        let (pos, ev) = next(&mut c).await;
        assert_eq!(pos, Position::Right);
        assert_eq!(
            ev,
            CaptureEvent::EdgeReport {
                normalized_cursor: Some((1.0, 0.4))
            }
        );
        // Not created: dropped. Created and not report-only: Begin with fraction.
        queue.push(hit(DisplayEdge::Top, 0.1));
        queue.push(hit(DisplayEdge::Left, 0.75));
        let (pos, ev) = next(&mut c).await;
        assert_eq!(pos, Position::Left);
        assert!(matches!(
            ev,
            CaptureEvent::Begin { cursor: None, normalized_cursor: Some((nx, ny)), .. }
                if nx == 0.0 && ny == 0.75
        ));
        assert!(is_silent(&mut c).await);

        // Switching back to an ordinary grab, and destroy clearing the mode.
        assert!(c.set_report_only(Position::Right, false).await.unwrap());
        queue.push(hit(DisplayEdge::Right, 0.2));
        assert!(matches!(next(&mut c).await.1, CaptureEvent::Begin { .. }));
        assert!(c.set_report_only(Position::Right, true).await.unwrap());
        c.destroy(Position::Right).await.unwrap();
        c.create(Position::Right).await.unwrap();
        queue.push(hit(DisplayEdge::Right, 0.2));
        assert!(matches!(next(&mut c).await.1, CaptureEvent::Begin { .. }));
    }

    #[tokio::test]
    async fn a_hit_wakes_a_waiting_stream() {
        let queue = EdgeQueue::new();
        let mut c = desktop_capture("", &queue, None);
        c.create(Position::Bottom).await.unwrap();
        let q = queue.clone();
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(30)).await;
            q.push(hit(DisplayEdge::Bottom, 0.5));
        });
        let item = tokio::time::timeout(Duration::from_secs(2), next(&mut c)).await;
        assert_eq!(item.expect("woken").0, Position::Bottom);
    }

    #[tokio::test]
    async fn release_writes_capture_release_only_with_a_desktop() {
        let dir = std::env::temp_dir().join(format!("roamkey-dummy-rel-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let log = dir.join("events.jsonl");
        let _ = std::fs::remove_file(&log);
        let queue = EdgeQueue::new();
        let mut c = desktop_capture("", &queue, Some(&log));
        c.release(Some((10, 324))).await.unwrap();
        c.release(None).await.unwrap();
        let text = std::fs::read_to_string(&log).unwrap();
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines.len(), 2);
        assert!(
            lines[0].ends_with(",\"handle\":null,\"kind\":\"capture_release\",\"x\":10,\"y\":324}")
        );
        assert!(lines[1].ends_with(",\"kind\":\"capture_release\",\"x\":null,\"y\":null}"));

        // Without a desktop nothing is written (and nothing can be).
        let mut plain = DummyInputCapture::with_script(None);
        plain.release(Some((1, 1))).await.unwrap();
        assert_eq!(std::fs::read_to_string(&log).unwrap().lines().count(), 2);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[tokio::test]
    async fn without_a_desktop_the_backend_ignores_the_global_queue() {
        let mut c = DummyInputCapture::with_script(Some(Vec::new()));
        c.create(Position::Right).await.unwrap();
        assert!(c.display_layout().is_none());
        assert!(c.display_bounds().is_none());
        EdgeQueue::global().push(hit(DisplayEdge::Right, 0.5));
        assert!(is_silent(&mut c).await);
        // Drain what we pushed so other tests in this process are unaffected.
        while EdgeQueue::global().try_pop().is_some() {}
    }

    #[tokio::test]
    async fn report_only_is_supported_only_with_a_desktop() {
        let mut plain = DummyInputCapture::with_script(Some(Vec::new()));
        plain.create(Position::Left).await.unwrap();
        assert!(!plain.set_report_only(Position::Left, true).await.unwrap());
        assert!(plain.report_only.is_empty());

        let queue = EdgeQueue::new();
        let mut c = desktop_capture("", &queue, None);
        c.create(Position::Left).await.unwrap();
        assert!(c.set_report_only(Position::Left, true).await.unwrap());
        assert!(c.report_only.contains(&Position::Left));
        assert!(c.set_report_only(Position::Left, false).await.unwrap());
        assert!(c.report_only.is_empty());
    }
}
