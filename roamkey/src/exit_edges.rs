//! The controlled side of multi-hop crossing (feature 003): which barriers
//! to keep for the exits the host sent (`ExitEdges`, data-model E09 and
//! 3.4), which `ExitEdges` to accept (contracts 5.5), and how to turn a
//! report-only edge hit into an `EdgeExit` (fraction and rate limit).
//!
//! Pure functions and plain state only; the emulation task and the service
//! own the sessions and the actual barriers.

use std::{
    collections::HashMap,
    time::{Duration, Instant},
};

use roamkey_ipc::Position;

use crate::route::{ALL_SIDES, ExitSpec};

/// Minimum gap between two `EdgeExit` reports for the same
/// `(serial, side)` (contracts 5.5). Pushing on keeps re-reporting, which
/// doubles as the retransmission of the unacknowledged report.
pub(crate) const EDGE_REPORT_MIN_INTERVAL: Duration = Duration::from_millis(150);

/// The kind of barrier a controlled computer keeps on one side.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum BarrierKind {
    /// Towards the host: grab and hand back at once (the existing
    /// `EnterOnly` return path).
    Return,
    /// Towards another controlled computer: never grab, only report
    /// (`ExitReport`).
    ReportOnly,
}

/// The barriers `spec` asks for, one per side at most, in wire order.
pub(crate) fn plan_barriers(spec: &ExitSpec) -> Vec<(Position, BarrierKind)> {
    ALL_SIDES
        .into_iter()
        .filter_map(|side| {
            if spec.host_side == Some(side) {
                Some((side, BarrierKind::Return))
            } else if spec.reports(side) {
                Some((side, BarrierKind::ReportOnly))
            } else {
                None
            }
        })
        .collect()
}

/// Barrier changes needed to get from one plan to another.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct BarrierDiff {
    /// Barriers to tear down; apply before `create`.
    pub(crate) destroy: Vec<(Position, BarrierKind)>,
    /// Barriers to set up.
    pub(crate) create: Vec<(Position, BarrierKind)>,
}

impl BarrierDiff {
    pub(crate) fn is_empty(&self) -> bool {
        self.destroy.is_empty() && self.create.is_empty()
    }
}

/// Changes from `current` to `wanted`; a side whose kind changes is torn
/// down and set up again.
///
/// While the cursor is still on this computer (`cursor_here`), a current
/// return barrier is kept even if `wanted` drops it or wants a report-only
/// barrier on that side (data-model 3.4): it is the way the user came in
/// and the host decides on its own table where an exit leads anyway. The
/// caller diffs again once the cursor has left.
pub(crate) fn diff_barriers(
    current: &[(Position, BarrierKind)],
    wanted: &[(Position, BarrierKind)],
    cursor_here: bool,
) -> BarrierDiff {
    let kept_return =
        |side: Position| cursor_here && current.contains(&(side, BarrierKind::Return));
    let destroy = current
        .iter()
        .copied()
        .filter(|entry| !wanted.contains(entry))
        .filter(|&(side, kind)| !(kind == BarrierKind::Return && kept_return(side)))
        .collect();
    let create = wanted
        .iter()
        .copied()
        .filter(|entry| !current.contains(entry))
        .filter(|&(side, _)| !kept_return(side))
        .collect();
    BarrierDiff { destroy, create }
}

/// Whether `candidate` is newer than `current`: ahead by less than half the
/// `u32` range, so wrapping counters keep working. Shared by the handover
/// serials in `emulation.rs` and the `ExitEdges` `(serial, rev)` order.
pub(crate) fn serial_is_newer(candidate: u32, current: u32) -> bool {
    candidate != current && candidate.wrapping_sub(current) < (1 << 31)
}

/// Whether an `ExitEdges { serial, rev }` replaces the stored one
/// (data-model E09, contracts 5.5): a newer `serial`, or the same `serial`
/// with a newer `rev`. A duplicate or older one is still acknowledged by
/// the caller, just not applied. Session and capability checks are the
/// caller's.
pub(crate) fn accept_exit_edges(stored: Option<(u32, u32)>, serial: u32, rev: u32) -> bool {
    match stored {
        None => true,
        Some((stored_serial, stored_rev)) => {
            serial_is_newer(serial, stored_serial)
                || (serial == stored_serial && serial_is_newer(rev, stored_rev))
        }
    }
}

/// Position along `side` of a normalized cursor `(nx, ny)` (both over the
/// whole desktop's bounding box, like `Begin` and `EdgeReport`): `ny` for
/// the left and right edges, `nx` for the top and bottom ones. Clamped to
/// `0..=1`; `None` for a non-finite input, which the wire format rejects.
pub(crate) fn fraction_for(side: Position, (nx, ny): (f32, f32)) -> Option<f32> {
    let along = match side {
        Position::Left | Position::Right => ny,
        Position::Top | Position::Bottom => nx,
    };
    along.is_finite().then(|| along.clamp(0.0, 1.0))
}

/// Rate limit for report-only `EdgeExit`s: at most one per
/// `(serial, side)` every [`EDGE_REPORT_MIN_INTERVAL`].
#[derive(Debug, Default)]
pub(crate) struct EdgeReportLimiter {
    last: HashMap<Position, (u32, Instant)>,
}

impl EdgeReportLimiter {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    /// Whether a report for `(serial, side)` may go out at `now`; records
    /// it when it may. A different serial on the same side is never held
    /// back, so at most one entry per side is kept.
    pub(crate) fn allow(&mut self, serial: u32, side: Position, now: Instant) -> bool {
        if let Some(&(last_serial, at)) = self.last.get(&side) {
            if last_serial == serial && now.saturating_duration_since(at) < EDGE_REPORT_MIN_INTERVAL
            {
                return false;
            }
        }
        self.last.insert(side, (serial, now));
        true
    }

    /// Forget everything, e.g. when ownership is revoked.
    pub(crate) fn clear(&mut self) {
        self.last.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::route::mask_bit;

    use BarrierKind::{ReportOnly, Return};
    use Position::{Bottom, Left, Right, Top};

    fn spec(host_side: Option<Position>, report: &[Position]) -> ExitSpec {
        ExitSpec {
            report_mask: report
                .iter()
                .map(|&side| mask_bit(side))
                .fold(0, |a, b| a | b),
            host_side,
        }
    }

    #[test]
    fn plan_follows_spec() {
        assert_eq!(
            plan_barriers(&spec(Some(Left), &[Right, Top])),
            vec![(Left, Return), (Right, ReportOnly), (Top, ReportOnly)]
        );
        assert_eq!(
            plan_barriers(&spec(None, &[Bottom])),
            vec![(Bottom, ReportOnly)]
        );
        assert!(plan_barriers(&ExitSpec::default()).is_empty());
    }

    #[test]
    fn diff_adds_removes_and_swaps_kind() {
        let current = plan_barriers(&spec(Some(Left), &[Right]));
        let wanted = plan_barriers(&spec(Some(Left), &[Top]));
        assert_eq!(
            diff_barriers(&current, &wanted, false),
            BarrierDiff {
                destroy: vec![(Right, ReportOnly)],
                create: vec![(Top, ReportOnly)],
            }
        );
        assert!(diff_barriers(&current, &current, false).is_empty());

        // The host moved: the old return side becomes a report side.
        let wanted = plan_barriers(&spec(Some(Top), &[Left]));
        assert_eq!(
            diff_barriers(&current, &wanted, false),
            BarrierDiff {
                destroy: vec![(Left, Return), (Right, ReportOnly)],
                create: vec![(Left, ReportOnly), (Top, Return)],
            }
        );

        assert_eq!(
            diff_barriers(&[], &current, false),
            BarrierDiff {
                destroy: vec![],
                create: current.clone(),
            }
        );
    }

    #[test]
    fn diff_keeps_return_while_cursor_here() {
        let current = plan_barriers(&spec(Some(Left), &[Right]));
        let wanted = plan_barriers(&spec(Some(Top), &[Left]));
        assert_eq!(
            diff_barriers(&current, &wanted, true),
            BarrierDiff {
                destroy: vec![(Right, ReportOnly)],
                create: vec![(Top, Return)],
            }
        );
        // Report-only barriers are not protected.
        let wanted = plan_barriers(&spec(Some(Left), &[]));
        assert_eq!(
            diff_barriers(&current, &wanted, true),
            BarrierDiff {
                destroy: vec![(Right, ReportOnly)],
                create: vec![],
            }
        );
    }

    #[test]
    fn accepts_only_newer_serial_rev() {
        assert!(accept_exit_edges(None, 5, 0));
        assert!(
            accept_exit_edges(Some((5, 3)), 6, 0),
            "newer serial, older rev"
        );
        assert!(
            accept_exit_edges(Some((5, 3)), 5, 4),
            "same serial, newer rev"
        );
        assert!(!accept_exit_edges(Some((5, 3)), 5, 3), "duplicate");
        assert!(
            !accept_exit_edges(Some((5, 3)), 5, 2),
            "same serial, older rev"
        );
        assert!(!accept_exit_edges(Some((5, 3)), 4, 9), "older serial");
        // Wrapping counters.
        assert!(accept_exit_edges(Some((u32::MAX, 0)), 1, 0));
        assert!(accept_exit_edges(Some((5, u32::MAX)), 5, 0));
        assert!(!accept_exit_edges(Some((1, 0)), u32::MAX, 0));
    }

    #[test]
    fn fraction_follows_edge_axis() {
        assert_eq!(fraction_for(Left, (0.0, 0.25)), Some(0.25));
        assert_eq!(fraction_for(Right, (1.0, 0.75)), Some(0.75));
        assert_eq!(fraction_for(Top, (0.4, 0.0)), Some(0.4));
        assert_eq!(fraction_for(Bottom, (0.6, 1.0)), Some(0.6));
        assert_eq!(fraction_for(Left, (0.5, 1.2)), Some(1.0));
        assert_eq!(fraction_for(Top, (-0.1, 0.5)), Some(0.0));
        assert_eq!(fraction_for(Right, (0.5, f32::NAN)), None);
        assert_eq!(fraction_for(Bottom, (f32::INFINITY, 0.5)), None);
        // The other axis does not matter.
        assert_eq!(fraction_for(Left, (f32::NAN, 0.5)), Some(0.5));
    }

    #[test]
    fn limiter_allows_one_report_per_150ms() {
        let start = Instant::now();
        let mut limiter = EdgeReportLimiter::new();
        assert!(limiter.allow(9, Right, start));
        assert!(!limiter.allow(9, Right, start + Duration::from_millis(149)));
        // Other sides and other serials are independent.
        assert!(limiter.allow(9, Top, start + Duration::from_millis(10)));
        assert!(limiter.allow(10, Right, start + Duration::from_millis(20)));
        assert!(!limiter.allow(10, Right, start + Duration::from_millis(100)));
        assert!(limiter.allow(10, Right, start + Duration::from_millis(170)));
        // A rejected attempt does not push the window.
        let mut limiter = EdgeReportLimiter::new();
        assert!(limiter.allow(9, Left, start));
        assert!(!limiter.allow(9, Left, start + Duration::from_millis(100)));
        assert!(limiter.allow(9, Left, start + EDGE_REPORT_MIN_INTERVAL));
        limiter.clear();
        assert!(limiter.allow(9, Left, start + EDGE_REPORT_MIN_INTERVAL));
    }
}
