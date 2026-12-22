use std::time::{Duration, Instant};

use input_event::display::DisplayLayout;
use windows::Win32::Foundation::RECT;

use crate::{Position, normalize_cursor_in_layout};

/// Minimum spacing between two `EdgeReport`s from the same report-only edge.
pub(crate) const EDGE_REPORT_MIN_INTERVAL: Duration = Duration::from_millis(150);

/// Whether a report-only edge last reported at `last` may report again at
/// `now` (at most once per [`EDGE_REPORT_MIN_INTERVAL`] per edge).
pub(crate) fn edge_report_due(last: Option<Instant>, now: Instant) -> bool {
    last.is_none_or(|last| now.saturating_duration_since(last) >= EDGE_REPORT_MIN_INTERVAL)
}

/// Display topology of the given monitor rectangles. Empty or degenerate
/// rectangles are dropped by `DisplayLayout::new`.
fn display_layout(displays: &[RECT]) -> DisplayLayout {
    DisplayLayout::new(displays.iter().map(|d| {
        (
            d.left,
            d.top,
            d.right.saturating_sub(d.left).max(0) as u32,
            d.bottom.saturating_sub(d.top).max(0) as u32,
        )
    }))
}

/// `point` normalized against the bounding rectangle of all displays (the
/// same convention as `Begin`/`EdgeReport` on every backend). `None` when
/// there are no usable displays.
pub(crate) fn normalized_cursor(displays: &[RECT], point: (i32, i32)) -> Option<(f32, f32)> {
    normalize_cursor_in_layout(&display_layout(displays), point)
}

fn is_within_dp_region(point: (i32, i32), display: &RECT) -> bool {
    [
        Position::Left,
        Position::Right,
        Position::Top,
        Position::Bottom,
    ]
    .iter()
    .all(|&pos| is_within_dp_boundary(point, display, pos))
}

fn is_within_dp_boundary(point: (i32, i32), display: &RECT, pos: Position) -> bool {
    let (x, y) = point;
    match pos {
        Position::Left => display.left <= x,
        Position::Right => display.right > x,
        Position::Top => display.top <= y,
        Position::Bottom => display.bottom > y,
    }
}

/// returns whether the given position is within the display bounds with respect to the given
/// barrier position
///
/// # Arguments
///
/// * `x`:
/// * `y`:
/// * `displays`:
/// * `pos`:
///
/// returns: bool
///
fn in_bounds(point: (i32, i32), displays: &[RECT], pos: Position) -> bool {
    displays
        .iter()
        .any(|d| is_within_dp_boundary(point, d, pos))
}

fn in_display_region(point: (i32, i32), displays: &[RECT]) -> bool {
    displays.iter().any(|d| is_within_dp_region(point, d))
}

fn moved_across_boundary(
    prev_pos: (i32, i32),
    curr_pos: (i32, i32),
    displays: &[RECT],
    pos: Position,
) -> bool {
    /* was within bounds, but is not anymore */
    in_display_region(prev_pos, displays) && !in_bounds(curr_pos, displays, pos)
}

pub(crate) fn entered_barrier(
    prev_pos: (i32, i32),
    curr_pos: (i32, i32),
    displays: &[RECT],
) -> Option<Position> {
    [
        Position::Left,
        Position::Right,
        Position::Top,
        Position::Bottom,
    ]
    .into_iter()
    .find(|&pos| moved_across_boundary(prev_pos, curr_pos, displays, pos))
}

///
/// clamp point to display bounds
///
/// # Arguments
///
/// * `prev_point`: coordinates, the cursor was before entering, within bounds of a display
/// * `entry_point`: point to clamp
///
/// returns: (i32, i32), the corrected entry point
///
pub(crate) fn clamp_to_display_bounds(
    display_regions: &[RECT],
    prev_point: (i32, i32),
    point: (i32, i32),
) -> (i32, i32) {
    /* find display where movement came from */
    let display = display_regions
        .iter()
        .find(|&d| is_within_dp_region(prev_point, d))
        .unwrap();

    /* clamp to bounds (inclusive) */
    let (x, y) = point;
    let (min_x, max_x) = (display.left, display.right - 1);
    let (min_y, max_y) = (display.top, display.bottom - 1);
    (x.clamp(min_x, max_x), y.clamp(min_y, max_y))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(left: i32, top: i32, right: i32, bottom: i32) -> RECT {
        RECT {
            left,
            top,
            right,
            bottom,
        }
    }

    #[test]
    fn normalizes_against_bounding_rectangle_of_all_displays() {
        // Primary 1920x1080 at the origin, secondary 1280x1024 to its left.
        let displays = [rect(0, 0, 1920, 1080), rect(-1280, 0, 0, 1024)];
        // Bounds: x in [-1280, 1920) (width 3200), y in [0, 1080).
        assert_eq!(normalized_cursor(&displays, (-1280, 0)), Some((0.0, 0.0)));
        assert_eq!(normalized_cursor(&displays, (320, 540)), Some((0.5, 0.5)));
        assert_eq!(normalized_cursor(&displays, (1920, 1080)), Some((1.0, 1.0)));
    }

    #[test]
    fn normalization_clamps_and_handles_no_displays() {
        let displays = [rect(0, 0, 100, 200)];
        assert_eq!(normalized_cursor(&displays, (-5, 300)), Some((0.0, 1.0)));
        assert_eq!(normalized_cursor(&[], (0, 0)), None);
    }

    #[test]
    fn edge_report_is_rate_limited() {
        let t0 = Instant::now();
        assert!(edge_report_due(None, t0));
        assert!(!edge_report_due(Some(t0), t0));
        assert!(!edge_report_due(
            Some(t0),
            t0 + EDGE_REPORT_MIN_INTERVAL - Duration::from_millis(1)
        ));
        assert!(edge_report_due(Some(t0), t0 + EDGE_REPORT_MIN_INTERVAL));
        // A clock that went backwards never panics and stays limited.
        assert!(!edge_report_due(Some(t0 + Duration::from_secs(1)), t0));
    }
}
