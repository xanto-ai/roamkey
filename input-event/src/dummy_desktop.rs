//! Virtual desktop shared by the dummy capture and emulation backends.
//!
//! Test-only. It lets several RoamKey instances on one machine walk a cursor
//! across each other without touching a real keyboard or mouse:
//!
//! * `ROAMKEY_DUMMY_SCREEN` (see [`parse_screen_spec`]) describes the virtual
//!   desktop. The feature is enabled only when the variable is set to a
//!   non-empty value; [`configured_layout`] returns `None` otherwise and both
//!   dummy backends then behave exactly as they did before this module existed.
//! * The dummy emulation backend integrates the relative motion it receives
//!   with [`apply_motion`] and, when the cursor hits the desktop boundary,
//!   pushes an [`EdgeHit`] to the process-wide [`EdgeQueue`].
//! * The dummy capture backend of the same process pops those hits and turns
//!   them into capture events.
//!
//! The module also holds the small helpers both backends need to append lines
//! to the shared `ROAMKEY_DUMMY_LOG` file with one clock.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};
use std::task::{Context, Poll, Waker};
use std::time::Instant;

use thiserror::Error;

use crate::display::{DisplayEdge, DisplayLayout, DisplayRect};

/// Environment variable describing the virtual desktop.
pub const SCREEN_ENV: &str = "ROAMKEY_DUMMY_SCREEN";

/// Size used by a single screen when only the dimensions are of interest.
/// It is the documented default of [`SCREEN_ENV`]; the backends do not apply
/// it when the variable is unset (the feature stays off then).
pub const DEFAULT_SCREEN: &str = "1920x1080";

/// Why a `ROAMKEY_DUMMY_SCREEN` value was rejected.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ScreenSpecError {
    #[error("the screen description is empty")]
    Empty,
    #[error("invalid screen `{0}`: expected `WIDTHxHEIGHT` or `WIDTHxHEIGHT@X,Y`")]
    Syntax(String),
    #[error("invalid screen `{0}`: width and height must be positive and fit a 32-bit range")]
    Size(String),
    #[error("screen `{0}` has no origin; several screens need `WIDTHxHEIGHT@X,Y` each")]
    MissingOrigin(String),
    #[error("screens `{0}` and `{1}` overlap")]
    Overlap(String, String),
}

fn digits(s: &str) -> Option<&str> {
    let s = s.trim();
    (!s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())).then_some(s)
}

/// Parse a `ROAMKEY_DUMMY_SCREEN` value.
///
/// Grammar: `screen (';' screen)*` with `screen = WIDTH 'x' HEIGHT ['@' X ',' Y]`.
/// Whitespace around tokens is ignored. A lone screen may omit its origin
/// (it is then placed at `0,0`); with several screens every one needs an
/// origin. Origins may be negative. Screens must not overlap.
pub fn parse_screen_spec(spec: &str) -> Result<DisplayLayout, ScreenSpecError> {
    if spec.trim().is_empty() {
        return Err(ScreenSpecError::Empty);
    }
    let entries: Vec<&str> = spec.split(';').map(str::trim).collect();
    let several = entries.len() > 1;
    let mut rects: Vec<(String, DisplayRect)> = Vec::new();
    for entry in entries {
        let syntax = || ScreenSpecError::Syntax(entry.to_string());
        let (size, origin) = match entry.split_once('@') {
            Some((size, origin)) => (size.trim(), Some(origin.trim())),
            None => (entry, None),
        };
        let (w, h) = size.split_once('x').ok_or_else(syntax)?;
        let (w, h) = (digits(w).ok_or_else(syntax)?, digits(h).ok_or_else(syntax)?);
        let size_err = || ScreenSpecError::Size(entry.to_string());
        let width: u32 = w.parse().map_err(|_| size_err())?;
        let height: u32 = h.parse().map_err(|_| size_err())?;
        let (x, y) = match origin {
            Some(origin) => {
                let (x, y) = origin.split_once(',').ok_or_else(syntax)?;
                (
                    x.trim().parse::<i32>().map_err(|_| syntax())?,
                    y.trim().parse::<i32>().map_err(|_| syntax())?,
                )
            }
            None if several => return Err(ScreenSpecError::MissingOrigin(entry.to_string())),
            None => (0, 0),
        };
        let rect = DisplayRect::new(x, y, width, height).ok_or_else(size_err)?;
        rects.push((entry.to_string(), rect));
    }
    for (i, (name_a, a)) in rects.iter().enumerate() {
        for (name_b, b) in &rects[i + 1..] {
            let overlap =
                a.x() < b.right() && b.x() < a.right() && a.y() < b.bottom() && b.y() < a.bottom();
            if overlap {
                return Err(ScreenSpecError::Overlap(name_a.clone(), name_b.clone()));
            }
        }
    }
    Ok(DisplayLayout::from_rects(rects.into_iter().map(|(_, r)| r)))
}

/// The virtual desktop requested through [`SCREEN_ENV`].
///
/// `None` when the variable is unset or empty, which means "feature off".
/// An invalid value is reported with a warning and also means "feature off",
/// so a typo cannot silently change how the backends behave.
pub fn configured_layout() -> Option<DisplayLayout> {
    let value = std::env::var(SCREEN_ENV).ok().filter(|v| !v.is_empty())?;
    match parse_screen_spec(&value) {
        Ok(layout) => Some(layout),
        Err(e) => {
            log::warn!("dummy desktop: ignoring {SCREEN_ENV}={value}: {e}");
            None
        }
    }
}

/// A cursor that ran into the boundary of the virtual desktop.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EdgeHit {
    pub edge: DisplayEdge,
    /// Position along the edge, `0.0..=1.0`, measured across the bounding
    /// rectangle of the whole desktop (same convention as `Begin`).
    pub fraction: f64,
}

/// Lower-case name of an edge as used in the dummy log and script.
pub fn edge_name(edge: DisplayEdge) -> &'static str {
    match edge {
        DisplayEdge::Left => "left",
        DisplayEdge::Right => "right",
        DisplayEdge::Top => "top",
        DisplayEdge::Bottom => "bottom",
    }
}

/// Fraction of `point` along `edge`, measured across the layout's bounds.
pub fn edge_fraction(layout: &DisplayLayout, edge: DisplayEdge, point: (f64, f64)) -> f64 {
    let Some(bounds) = layout.bounds() else {
        return 0.0;
    };
    let (start, length, value) = match edge {
        DisplayEdge::Left | DisplayEdge::Right => (bounds.y(), bounds.height(), point.1),
        DisplayEdge::Top | DisplayEdge::Bottom => (bounds.x(), bounds.width(), point.0),
    };
    ((value - f64::from(start)) / f64::from(length)).clamp(0.0, 1.0)
}

/// Move `cursor` by `(dx, dy)` inside `layout`.
///
/// Returns the new cursor and, when the motion tried to leave the desktop,
/// the edge that was hit. The cursor is clamped to the nearest display, so a
/// motion that ends in a gap between displays also counts as a hit on the
/// side it overshot most (ties prefer the horizontal axis). The fraction is
/// taken from the clamped position. A non-finite delta or an empty layout
/// leaves the cursor unchanged. A cursor already outside the layout is first
/// snapped back without reporting a hit.
pub fn apply_motion(
    layout: &DisplayLayout,
    cursor: (f64, f64),
    dx: f64,
    dy: f64,
) -> ((f64, f64), Option<EdgeHit>) {
    if !dx.is_finite() || !dy.is_finite() {
        return (cursor, None);
    }
    let Some(start) = layout.clamp_to_nearest_display(cursor) else {
        return (cursor, None);
    };
    let target = (start.0 + dx, start.1 + dy);
    let Some(clamped) = layout.clamp_to_nearest_display(target) else {
        return (start, None);
    };
    let (over_x, over_y) = (target.0 - clamped.0, target.1 - clamped.1);
    if over_x == 0.0 && over_y == 0.0 {
        return (clamped, None);
    }
    let edge = if over_x.abs() >= over_y.abs() {
        if over_x > 0.0 {
            DisplayEdge::Right
        } else {
            DisplayEdge::Left
        }
    } else if over_y > 0.0 {
        DisplayEdge::Bottom
    } else {
        DisplayEdge::Top
    };
    let fraction = edge_fraction(layout, edge, clamped);
    (clamped, Some(EdgeHit { edge, fraction }))
}

#[derive(Default)]
struct QueueState {
    hits: VecDeque<EdgeHit>,
    waker: Option<Waker>,
}

/// Queue of [`EdgeHit`]s with a waker for the (single) consumer.
///
/// Clones share the same queue. [`EdgeQueue::global`] is the one both dummy
/// backends of a process use; tests create private queues with
/// [`EdgeQueue::new`].
#[derive(Clone, Default)]
pub struct EdgeQueue {
    state: Arc<Mutex<QueueState>>,
}

impl EdgeQueue {
    pub fn new() -> Self {
        Self::default()
    }

    /// The process-wide queue.
    pub fn global() -> Self {
        static GLOBAL: OnceLock<EdgeQueue> = OnceLock::new();
        GLOBAL.get_or_init(EdgeQueue::new).clone()
    }

    fn lock(&self) -> MutexGuard<'_, QueueState> {
        self.state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// Append a hit and wake the consumer.
    pub fn push(&self, hit: EdgeHit) {
        let waker = {
            let mut state = self.lock();
            state.hits.push_back(hit);
            state.waker.take()
        };
        if let Some(waker) = waker {
            waker.wake();
        }
    }

    /// Take the oldest hit without waiting.
    pub fn try_pop(&self) -> Option<EdgeHit> {
        self.lock().hits.pop_front()
    }

    /// Take the oldest hit, or remember the task's waker and return pending.
    pub fn poll_pop(&self, cx: &mut Context<'_>) -> Poll<EdgeHit> {
        let mut state = self.lock();
        match state.hits.pop_front() {
            Some(hit) => Poll::Ready(hit),
            None => {
                state.waker = Some(cx.waker().clone());
                Poll::Pending
            }
        }
    }
}

/// Instant of the first call in this process. Both dummy backends stamp their
/// log lines with the time elapsed since it, so lines written by the capture
/// and the emulation side share one clock.
pub fn process_start() -> Instant {
    static START: OnceLock<Instant> = OnceLock::new();
    *START.get_or_init(Instant::now)
}

/// One line of the dummy event log (`ROAMKEY_DUMMY_LOG`), newline included.
///
/// `fields` is either empty or starts with a comma, e.g. `,"x":1,"y":2`.
pub fn log_line(handle: Option<u64>, kind: &str, fields: &str) -> String {
    let handle = handle.map_or_else(|| "null".to_string(), |h| h.to_string());
    format!(
        "{{\"t_ms\":{},\"handle\":{handle},\"kind\":\"{kind}\"{fields}}}\n",
        process_start().elapsed().as_millis()
    )
}

/// JSON number for a log field; non-finite values become `null`.
pub fn json_num(v: f64) -> String {
    if v.is_finite() {
        v.to_string()
    } else {
        "null".to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::task::Wake;

    fn single() -> DisplayLayout {
        parse_screen_spec("1920x1080").unwrap()
    }

    fn two() -> DisplayLayout {
        parse_screen_spec("1920x1080@0,0;1280x800@1920,0").unwrap()
    }

    #[test]
    fn spec_single_screen_defaults_to_origin() {
        let layout = single();
        assert_eq!(layout.len(), 1);
        let b = layout.bounds().unwrap();
        assert_eq!((b.x(), b.y(), b.width(), b.height()), (0, 0, 1920, 1080));
        assert_eq!(parse_screen_spec(DEFAULT_SCREEN).unwrap(), layout);
        assert_eq!(parse_screen_spec(" 800 x 600 @ -10 , 5 ").unwrap().len(), 1);
    }

    #[test]
    fn spec_single_screen_with_origin_and_multi_screen() {
        let layout = parse_screen_spec("640x480@-640,10").unwrap();
        let b = layout.bounds().unwrap();
        assert_eq!((b.x(), b.y(), b.width(), b.height()), (-640, 10, 640, 480));

        let layout = two();
        assert_eq!(layout.len(), 2);
        let b = layout.bounds().unwrap();
        assert_eq!((b.x(), b.y(), b.width(), b.height()), (0, 0, 3200, 1080));
        // Touching screens do not overlap.
        assert!(parse_screen_spec("100x100@0,0;100x100@100,0;100x100@0,100").is_ok());
    }

    #[test]
    fn spec_rejects_bad_values() {
        assert_eq!(parse_screen_spec(""), Err(ScreenSpecError::Empty));
        assert_eq!(parse_screen_spec("  "), Err(ScreenSpecError::Empty));
        for bad in [
            "1920",
            "1920x",
            "x1080",
            "1920*1080",
            "axb",
            "-1920x1080",
            "1920x1080@",
            "1920x1080@5",
            "1920x1080@a,b",
            "1920x1080@1,2,3",
        ] {
            assert!(
                matches!(parse_screen_spec(bad), Err(ScreenSpecError::Syntax(_))),
                "`{bad}` should be a syntax error, got {:?}",
                parse_screen_spec(bad)
            );
        }
        for bad in ["1920x1080;", ";1920x1080", "1920x1080@0,0;;1280x800@1920,0"] {
            assert!(parse_screen_spec(bad).is_err(), "`{bad}`");
        }
        for bad in ["0x1080", "1920x0", "99999999999x10"] {
            assert!(
                matches!(parse_screen_spec(bad), Err(ScreenSpecError::Size(_))),
                "`{bad}`"
            );
        }
        assert!(matches!(
            parse_screen_spec("1920x1080;1280x800@1920,0"),
            Err(ScreenSpecError::MissingOrigin(_))
        ));
        assert!(matches!(
            parse_screen_spec("1920x1080@0,0;1280x800@1000,0"),
            Err(ScreenSpecError::Overlap(_, _))
        ));
    }

    fn assert_hit(actual: Option<EdgeHit>, edge: DisplayEdge, fraction: f64) {
        let h = actual.expect("expected an edge hit");
        assert_eq!(h.edge, edge);
        assert!(
            (h.fraction - fraction).abs() < 1e-9,
            "fraction {} != {fraction}",
            h.fraction
        );
    }

    #[test]
    fn motion_inside_the_desktop_moves_without_a_hit() {
        let (c, h) = apply_motion(&single(), (100.0, 200.0), 5.5, -20.0);
        assert_eq!(c, (105.5, 180.0));
        assert_eq!(h, None);
        // Landing exactly on the last pixel is still inside.
        let (c, h) = apply_motion(&single(), (1900.0, 0.0), 19.0, 0.0);
        assert_eq!((c, h), ((1919.0, 0.0), None));
    }

    #[test]
    fn single_screen_edges() {
        let l = single();
        let (c, h) = apply_motion(&l, (1900.0, 324.0), 50.0, 0.0);
        assert_eq!(c, (1919.0, 324.0));
        assert_hit(h, DisplayEdge::Right, 0.3);
        let (c, h) = apply_motion(&l, (10.0, 540.0), -50.0, 0.0);
        assert_eq!(c, (0.0, 540.0));
        assert_hit(h, DisplayEdge::Left, 0.5);
        let (c, h) = apply_motion(&l, (960.0, 10.0), 0.0, -50.0);
        assert_eq!(c, (960.0, 0.0));
        assert_hit(h, DisplayEdge::Top, 0.5);
        let (c, h) = apply_motion(&l, (480.0, 1070.0), 0.0, 50.0);
        assert_eq!(c, (480.0, 1079.0));
        assert_hit(h, DisplayEdge::Bottom, 0.25);
    }

    #[test]
    fn pushing_along_an_edge_keeps_reporting() {
        let l = single();
        let (c, h) = apply_motion(&l, (1919.0, 540.0), 1.0, 0.0);
        assert_eq!(c, (1919.0, 540.0));
        assert_hit(h, DisplayEdge::Right, 0.5);
    }

    #[test]
    fn motion_across_a_shared_border_is_not_a_hit() {
        let (c, h) = apply_motion(&two(), (1900.0, 500.0), 100.0, 0.0);
        assert_eq!(c, (2000.0, 500.0));
        assert_eq!(h, None);
        // Outer right edge of the second screen.
        let (c, h) = apply_motion(&two(), (3100.0, 400.0), 500.0, 0.0);
        assert_eq!(c, (3199.0, 400.0));
        assert_hit(h, DisplayEdge::Right, 400.0 / 1080.0);
    }

    #[test]
    fn gap_in_a_stepped_layout_counts_as_a_hit_on_the_overshot_side() {
        // The second screen is shorter: below it (x >= 1920, y >= 800) is a gap.
        let (c, h) = apply_motion(&two(), (1900.0, 900.0), 100.0, 0.0);
        assert_eq!(c, (1919.0, 900.0));
        assert_hit(h, DisplayEdge::Right, 900.0 / 1080.0);
        let (c, h) = apply_motion(&two(), (2500.0, 700.0), 0.0, 200.0);
        assert_eq!(c, (2500.0, 799.0));
        assert_hit(h, DisplayEdge::Bottom, 2500.0 / 3200.0);
    }

    #[test]
    fn corner_hit_takes_the_axis_with_the_larger_overshoot() {
        let l = single();
        let (c, h) = apply_motion(&l, (1900.0, 1070.0), 100.0, 20.0);
        assert_eq!(c, (1919.0, 1079.0));
        assert_hit(h, DisplayEdge::Right, 1079.0 / 1080.0);
        let (_, h) = apply_motion(&l, (1900.0, 1070.0), 20.0, 100.0);
        assert_eq!(h.unwrap().edge, DisplayEdge::Bottom);
        // Equal overshoot: horizontal wins.
        let (c, h) = apply_motion(&l, (0.0, 0.0), -10.0, -10.0);
        assert_eq!(c, (0.0, 0.0));
        assert_hit(h, DisplayEdge::Left, 0.0);
    }

    #[test]
    fn far_out_of_bounds_is_clamped_to_the_edge() {
        let l = single();
        let (c, h) = apply_motion(&l, (100.0, 100.0), 1.0e9, -1.0e8);
        assert_eq!(c, (1919.0, 0.0));
        assert_hit(h, DisplayEdge::Right, 0.0);
        let (c, h) = apply_motion(&l, (100.0, 100.0), -3000.0, 40.0);
        assert_eq!(c, (0.0, 140.0));
        assert_hit(h, DisplayEdge::Left, 140.0 / 1080.0);
    }

    #[test]
    fn invalid_motion_is_ignored() {
        let l = single();
        assert_eq!(
            apply_motion(&l, (5.0, 5.0), f64::NAN, 0.0),
            ((5.0, 5.0), None)
        );
        assert_eq!(
            apply_motion(&l, (5.0, 5.0), 0.0, f64::INFINITY),
            ((5.0, 5.0), None)
        );
        let empty = DisplayLayout::default();
        assert_eq!(
            apply_motion(&empty, (5.0, 5.0), 1.0, 1.0),
            ((5.0, 5.0), None)
        );
        // A cursor outside the desktop is snapped back first, without a hit.
        let (c, h) = apply_motion(&l, (-50.0, 10.0), 5.0, 0.0);
        assert_eq!((c, h), ((5.0, 10.0), None));
    }

    struct CountWaker(AtomicUsize);

    impl Wake for CountWaker {
        fn wake(self: Arc<Self>) {
            self.0.fetch_add(1, Ordering::SeqCst);
        }
    }

    #[test]
    fn queue_is_fifo_and_wakes_the_consumer() {
        let queue = EdgeQueue::new();
        let counter = Arc::new(CountWaker(AtomicUsize::new(0)));
        let waker = Waker::from(counter.clone());
        let mut cx = Context::from_waker(&waker);

        assert!(queue.poll_pop(&mut cx).is_pending());
        queue.push(EdgeHit {
            edge: DisplayEdge::Left,
            fraction: 0.1,
        });
        assert_eq!(counter.0.load(Ordering::SeqCst), 1);
        // A second push before the consumer re-polls does not wake twice.
        queue.clone().push(EdgeHit {
            edge: DisplayEdge::Top,
            fraction: 0.2,
        });
        assert_eq!(counter.0.load(Ordering::SeqCst), 1);

        match queue.poll_pop(&mut cx) {
            Poll::Ready(h) => assert_eq!(h.edge, DisplayEdge::Left),
            Poll::Pending => panic!("expected a hit"),
        }
        assert_eq!(queue.try_pop().unwrap().edge, DisplayEdge::Top);
        assert_eq!(queue.try_pop(), None);
    }

    #[test]
    fn log_line_format() {
        let line = log_line(Some(3), "edge", ",\"side\":\"right\"");
        assert!(line.starts_with("{\"t_ms\":"));
        assert!(line.ends_with(",\"handle\":3,\"kind\":\"edge\",\"side\":\"right\"}\n"));
        assert!(log_line(None, "warp", "").contains("\"handle\":null"));
        assert_eq!(json_num(1.5), "1.5");
        assert_eq!(json_num(f64::NAN), "null");
        assert_eq!(edge_name(DisplayEdge::Bottom), "bottom");
    }
}
