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

use std::f64::consts::PI;
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll, ready};
use std::time::Duration;

use async_trait::async_trait;
use futures_core::Stream;
use input_event::CrossingModifier;
use input_event::KeyboardEvent;
use input_event::PointerEvent;
use tokio::time::{self, Instant, Interval, Sleep};

use super::{Capture, CaptureError, CaptureEvent, Position};

const SCRIPT_ENV: &str = "ROAMKEY_DUMMY_SCRIPT";

/// One parsed script instruction.
#[derive(Debug, Clone, PartialEq)]
enum Instruction {
    Wait(u64),
    Begin(Position),
    Move(f64, f64),
    Key { key: u32, down: bool },
    Button { button: u32, down: bool },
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
        "begin" => {
            arity(1)?;
            Instruction::Begin(parse_position(args[0])?)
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

pub struct DummyInputCapture {
    start: Option<Instant>,
    interval: Interval,
    offset: (i32, i32),
    script: Option<Script>,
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
        Self::with_script(script)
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
    async fn create(&mut self, _pos: Position) -> Result<(), CaptureError> {
        Ok(())
    }

    async fn destroy(&mut self, _pos: Position) -> Result<(), CaptureError> {
        Ok(())
    }

    async fn release(&mut self, _warp_target: Option<(i32, i32)>) -> Result<(), CaptureError> {
        if let Some(script) = self.script.as_mut() {
            script.capturing = None;
        }
        Ok(())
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
}
