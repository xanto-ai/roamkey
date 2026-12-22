//! Routing between controlled computers on the arrangement grid (feature 003).
//!
//! The host's capture task owns a [`RouteTable`] (data-model E08) and uses
//! it to answer two questions:
//!
//! - which edges a controlled computer must report or return through
//!   ([`exit_spec`], sent to the peer as `ExitEdges`, data-model E09);
//! - what to do when the current target reports that the cursor hit one of
//!   its edges ([`decide_exit`], data-model 3.2 H7–H9 and its five
//!   preconditions), and when a pending retarget has timed out
//!   ([`hop_timeout`], H5–H6).
//!
//! Everything here is synchronous and free of I/O. Whether a computer is
//! online and new enough to be routed through is supplied by the caller as
//! a predicate, because that changes at runtime while the table does not.
//!
//! Neighbour lookup walks in a straight line over offline or unroutable
//! computers (research R08, derivation T2): "host – B – C" in a row with B
//! switched off still lets the cursor reach C, while a computer that can
//! only be reached by turning a corner around an offline one is
//! unreachable until that one comes back.

use std::{
    collections::{HashMap, HashSet, VecDeque},
    time::{Duration, Instant},
};

use input_capture::CaptureHandle;
use roamkey_ipc::{Position, arrangement::Cell};

use crate::connect::ConnectionSession;

/// How long the host waits for the new target's acknowledgement after a
/// retarget (and again after falling back) before giving up (H5, H6).
pub(crate) const HOP_ACK_TIMEOUT: Duration = Duration::from_millis(600);

/// How long a target that failed to acknowledge a retarget is skipped
/// (H5, precondition 3), so the cursor does not bounce back and forth.
pub(crate) const HOP_COOLDOWN: Duration = Duration::from_secs(5);

/// Fraction used when entering the next computer without a reported one.
/// An absent fraction would mean "do not move the cursor" on the peer.
pub(crate) const DEFAULT_ENTRY_FRACTION: f32 = 0.5;

/// All four sides in wire order (left, right, top, bottom).
pub(crate) const ALL_SIDES: [Position; 4] = [
    Position::Left,
    Position::Right,
    Position::Top,
    Position::Bottom,
];

/// One occupant of the grid as seen by the host's capture task.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Node {
    /// The host itself, always at [`Cell::ORIGIN`].
    Host,
    /// A connected or managed computer, by its capture handle.
    Peer(CaptureHandle),
}

/// Where every computer with a capture handle sits (data-model E08).
///
/// Offline computers are kept: whether one can be routed through is decided
/// on every lookup by the caller's `routable` predicate. The revision sent
/// with `ExitEdges` is counted by the capture task, not stored here.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct RouteTable {
    by_cell: HashMap<Cell, CaptureHandle>,
    by_handle: HashMap<CaptureHandle, Cell>,
}

impl RouteTable {
    /// Build the table from the peers' cells; the host is implicitly at
    /// [`Cell::ORIGIN`].
    ///
    /// The arrangement already guarantees one computer per cell, so
    /// conflicting input is only defended against: an entry on the host's
    /// cell, on an already taken cell or repeating a handle is dropped
    /// (first one wins).
    pub(crate) fn from_cells(cells: impl IntoIterator<Item = (CaptureHandle, Cell)>) -> Self {
        let mut table = Self::default();
        for (handle, cell) in cells {
            if cell == Cell::ORIGIN
                || table.by_cell.contains_key(&cell)
                || table.by_handle.contains_key(&handle)
            {
                log::warn!("route table: ignoring conflicting entry {handle} at {cell:?}");
                continue;
            }
            table.by_cell.insert(cell, handle);
            table.by_handle.insert(handle, cell);
        }
        table
    }

    /// The cell of a peer, if it is part of the arrangement.
    pub(crate) fn cell_of(&self, handle: CaptureHandle) -> Option<Cell> {
        self.by_handle.get(&handle).copied()
    }

    fn cell_of_node(&self, node: Node) -> Option<Cell> {
        match node {
            Node::Host => Some(Cell::ORIGIN),
            Node::Peer(handle) => self.cell_of(handle),
        }
    }

    fn node_at(&self, cell: Cell) -> Option<Node> {
        if cell == Cell::ORIGIN {
            Some(Node::Host)
        } else {
            self.by_cell.get(&cell).copied().map(Node::Peer)
        }
    }

    /// The next computer on `from`'s `side` that the cursor can enter.
    ///
    /// Walks cell by cell in a straight line: the host stops the walk, a
    /// peer for which `routable` is true is the answer, any other peer
    /// (offline, or too old to be an exit) is skipped, and an empty cell
    /// means there is no neighbour. `None` as well when `from` is not in
    /// the table.
    pub(crate) fn neighbor(
        &self,
        from: Node,
        side: Position,
        routable: &dyn Fn(CaptureHandle) -> bool,
    ) -> Option<Node> {
        let mut cell = self.cell_of_node(from)?;
        // Occupied cells are finite, so a straight walk always reaches an
        // empty cell; the bound only guards against a corrupted table.
        for _ in 0..=self.by_cell.len() {
            cell = cell.step(side);
            match self.node_at(cell)? {
                Node::Host => return Some(Node::Host),
                Node::Peer(handle) if routable(handle) => return Some(Node::Peer(handle)),
                Node::Peer(_) => continue,
            }
        }
        None
    }

    /// Peers the cursor can get to from the host by repeatedly crossing to
    /// [`RouteTable::neighbor`]s (each step may skip offline computers in a
    /// straight line, but never turns a corner around one).
    ///
    /// The first step out of the host uses the same predicate; a legacy
    /// peer directly next to the host is entered through the host's own
    /// barrier and has to be accounted for by the caller.
    pub(crate) fn reachable_from_host(
        &self,
        routable: &dyn Fn(CaptureHandle) -> bool,
    ) -> HashSet<CaptureHandle> {
        let mut seen = HashSet::new();
        let mut queue = VecDeque::from([Node::Host]);
        while let Some(node) = queue.pop_front() {
            for side in ALL_SIDES {
                if let Some(Node::Peer(next)) = self.neighbor(node, side, routable) {
                    if seen.insert(next) {
                        queue.push_back(Node::Peer(next));
                    }
                }
            }
        }
        seen
    }
}

/// Bit of `side` in `ExitEdges.report_mask`: `1 << wire value`
/// (left 1, right 2, top 4, bottom 8; contracts 5.1).
pub(crate) fn mask_bit(side: Position) -> u8 {
    match side {
        Position::Left => 1 << 0,
        Position::Right => 1 << 1,
        Position::Top => 1 << 2,
        Position::Bottom => 1 << 3,
    }
}

fn to_proto(side: Position) -> roamkey_proto::Position {
    match side {
        Position::Left => roamkey_proto::Position::Left,
        Position::Right => roamkey_proto::Position::Right,
        Position::Top => roamkey_proto::Position::Top,
        Position::Bottom => roamkey_proto::Position::Bottom,
    }
}

fn from_proto(side: roamkey_proto::Position) -> Position {
    match side {
        roamkey_proto::Position::Left => Position::Left,
        roamkey_proto::Position::Right => Position::Right,
        roamkey_proto::Position::Top => Position::Top,
        roamkey_proto::Position::Bottom => Position::Bottom,
    }
}

/// Which edges a controlled computer needs (data-model E09).
///
/// Invariant: `host_side` is never also set in `report_mask`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct ExitSpec {
    /// Sides with another controlled computer behind them ("report only").
    pub(crate) report_mask: u8,
    /// Side the host lies on (straight line over offline computers).
    pub(crate) host_side: Option<Position>,
}

impl ExitSpec {
    /// Whether `side` is a report-only edge.
    pub(crate) fn reports(&self, side: Position) -> bool {
        self.report_mask & mask_bit(side) != 0
    }

    /// Fields for `ProtoEvent::ExitEdges`.
    pub(crate) fn to_wire(self) -> (u8, Option<roamkey_proto::Position>) {
        (self.report_mask, self.host_side.map(to_proto))
    }

    /// Spec from a decoded `ProtoEvent::ExitEdges` (the decoder has already
    /// rejected high mask bits and a `host_side` inside the mask).
    pub(crate) fn from_wire(report_mask: u8, host_side: Option<roamkey_proto::Position>) -> Self {
        Self {
            report_mask: report_mask & 0x0f,
            host_side: host_side.map(from_proto),
        }
    }
}

/// The exits of `target`: the host's side becomes the return edge, every
/// side with a routable peer behind it a report-only edge. `None` when
/// `target` has no cell (e.g. a legacy manual connection; the caller then
/// uses the side it was entered from as `host_side` and no report edges).
pub(crate) fn exit_spec(
    table: &RouteTable,
    target: CaptureHandle,
    routable: &dyn Fn(CaptureHandle) -> bool,
) -> Option<ExitSpec> {
    table.cell_of(target)?;
    let mut spec = ExitSpec::default();
    for side in ALL_SIDES {
        match table.neighbor(Node::Peer(target), side, routable) {
            Some(Node::Host) => spec.host_side = Some(side),
            Some(Node::Peer(_)) => spec.report_mask |= mask_bit(side),
            None => {}
        }
    }
    debug_assert!(spec.host_side.is_none_or(|side| !spec.reports(side)));
    Some(spec)
}

/// Whether the cursor on `target` can no longer get back to the host, e.g.
/// because the computer at the corner between them went offline. A target
/// outside the table, or one that is not routable (entered through the
/// host's own edge the 002 way), does not depend on the table.
pub(crate) fn stranded(
    table: &RouteTable,
    target: CaptureHandle,
    routable: &dyn Fn(CaptureHandle) -> bool,
) -> bool {
    table.cell_of(target).is_some()
        && routable(target)
        && !table.reachable_from_host(routable).contains(&target)
}

/// Mouse buttons the host has forwarded to the current target and not yet
/// released (precondition 4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum HeldButtons {
    /// No button is down.
    None,
    /// An ordinary drag (e.g. selecting text): never retarget (T11).
    Plain,
    /// A file drag started on the host and still in progress (R09).
    HostFileDrag,
}

/// Runtime facts [`decide_exit`] needs about the candidate next computer.
pub(crate) struct ExitContext<'a> {
    /// Online, Hello received with ATOMIC, TRANSACTIONAL and GRID (E08).
    pub(crate) routable: &'a dyn Fn(CaptureHandle) -> bool,
    /// Still inside its cooldown after a failed retarget.
    pub(crate) cooling: &'a dyn Fn(CaptureHandle) -> bool,
    /// Buttons currently held on the target.
    pub(crate) buttons: HeldButtons,
    /// Hello carried `CAP_FILE_DRAG_V1`.
    pub(crate) supports_file_drag: &'a dyn Fn(CaptureHandle) -> bool,
    /// The crossing modifier from this computer's connection settings is
    /// held, or it requires none.
    pub(crate) modifier_ok: &'a dyn Fn(CaptureHandle) -> bool,
}

/// Why an `EdgeExit` leaves the cursor where it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum IgnoreReason {
    /// The reporting computer is not in the table.
    UnknownSource,
    /// Nothing enterable on that side (empty cell after skipping).
    NoNeighbor,
    /// Precondition 3.
    CoolingDown,
    /// Precondition 4: an ordinary drag is in progress.
    ButtonsHeld,
    /// Precondition 4: a host file drag, but the next computer lacks
    /// `CAP_FILE_DRAG_V1`.
    FileDragUnsupported,
    /// Precondition 5.
    ModifierNotHeld,
}

/// What the host does with an `EdgeExit` from the current target.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum ExitDecision {
    /// H7: release and put the host cursor on `host_edge` (the host's edge
    /// facing the target) at `fraction`; `None` keeps the grab position.
    ReturnHost {
        host_edge: Position,
        fraction: Option<f32>,
    },
    /// H8: leave the target and enter `to` on its `entry` edge.
    Retarget {
        to: CaptureHandle,
        entry: Position,
        fraction: f32,
    },
    /// H9: leave the cursor inside the target's edge.
    Ignore(IgnoreReason),
}

/// Decide an `EdgeExit` of `from` on its `side` (data-model 3.2).
///
/// Precondition 1 and 2 are the table lookup itself: [`RouteTable::neighbor`]
/// only ever answers with a routable peer. Preconditions 3–5 only apply
/// when moving to another peer; returning to the host needs none of them.
pub(crate) fn decide_exit(
    table: &RouteTable,
    from: CaptureHandle,
    side: Position,
    fraction: Option<f32>,
    ctx: &ExitContext<'_>,
) -> ExitDecision {
    if table.cell_of(from).is_none() {
        return ExitDecision::Ignore(IgnoreReason::UnknownSource);
    }
    let to = match table.neighbor(Node::Peer(from), side, ctx.routable) {
        None => return ExitDecision::Ignore(IgnoreReason::NoNeighbor),
        Some(Node::Host) => {
            return ExitDecision::ReturnHost {
                host_edge: side.opposite(),
                fraction,
            };
        }
        Some(Node::Peer(to)) => to,
    };
    debug_assert!((ctx.routable)(to));
    if (ctx.cooling)(to) {
        return ExitDecision::Ignore(IgnoreReason::CoolingDown);
    }
    match ctx.buttons {
        HeldButtons::None => {}
        HeldButtons::Plain => return ExitDecision::Ignore(IgnoreReason::ButtonsHeld),
        HeldButtons::HostFileDrag if !(ctx.supports_file_drag)(to) => {
            return ExitDecision::Ignore(IgnoreReason::FileDragUnsupported);
        }
        HeldButtons::HostFileDrag => {}
    }
    if !(ctx.modifier_ok)(to) {
        return ExitDecision::Ignore(IgnoreReason::ModifierNotHeld);
    }
    ExitDecision::Retarget {
        to,
        entry: side.opposite(),
        fraction: fraction.unwrap_or(DEFAULT_ENTRY_FRACTION),
    }
}

/// A retarget waiting for the new target's acknowledgement (H8).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct HopCtx {
    /// The computer the cursor came from.
    pub(crate) prev: CaptureHandle,
    /// Its session at the time of the retarget.
    pub(crate) prev_session: ConnectionSession,
    /// The computer being entered (or, once fallen back, the one that
    /// failed and is cooling down).
    pub(crate) to: CaptureHandle,
    /// The edge of `prev` the cursor left through.
    pub(crate) side: Position,
    /// The fraction sent with the `HandoverEnter`.
    pub(crate) fraction: f32,
    /// When to stop waiting.
    pub(crate) deadline: Instant,
    /// Already re-entering `prev` (H6 instead of H5).
    pub(crate) is_fallback: bool,
}

impl HopCtx {
    /// Context for a retarget decided at `now`.
    pub(crate) fn new(
        prev: CaptureHandle,
        prev_session: ConnectionSession,
        to: CaptureHandle,
        side: Position,
        fraction: f32,
        now: Instant,
    ) -> Self {
        Self {
            prev,
            prev_session,
            to,
            side,
            fraction,
            deadline: now + HOP_ACK_TIMEOUT,
            is_fallback: false,
        }
    }
}

/// Outcome of [`hop_timeout`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum HopTimeout {
    /// Keep waiting for the acknowledgement.
    Wait,
    /// H5: cool `cool` down until `cool_until`, clean it up as if left, and
    /// re-enter `prev` with a new serial on `entry` at `fraction` (the
    /// edge it was left through), keeping queued input; continue with
    /// `next`.
    FallBack {
        cool: CaptureHandle,
        cool_until: Instant,
        prev: CaptureHandle,
        prev_session: ConnectionSession,
        entry: Position,
        fraction: f32,
        next: HopCtx,
    },
    /// H6: the fallback failed too; release, cursor back to the grab point.
    Release,
}

/// Check a pending retarget at `now`. `failed` reports that the computer
/// currently being entered disconnected or a send to it failed.
pub(crate) fn hop_timeout(hop: &HopCtx, now: Instant, failed: bool) -> HopTimeout {
    if !failed && now < hop.deadline {
        return HopTimeout::Wait;
    }
    if hop.is_fallback {
        return HopTimeout::Release;
    }
    HopTimeout::FallBack {
        cool: hop.to,
        cool_until: now + HOP_COOLDOWN,
        prev: hop.prev,
        prev_session: hop.prev_session,
        entry: hop.side,
        fraction: hop.fraction,
        next: HopCtx {
            deadline: now + HOP_ACK_TIMEOUT,
            is_fallback: true,
            ..*hop
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const B: CaptureHandle = 1;
    const C: CaptureHandle = 2;
    const D: CaptureHandle = 3;
    const E: CaptureHandle = 4;

    fn all(_: CaptureHandle) -> bool {
        true
    }

    fn none(_: CaptureHandle) -> bool {
        false
    }

    fn table(cells: &[(CaptureHandle, i32, i32)]) -> RouteTable {
        RouteTable::from_cells(cells.iter().map(|&(h, x, y)| (h, Cell::new(x, y))))
    }

    fn ctx<'a>(routable: &'a dyn Fn(CaptureHandle) -> bool) -> ExitContext<'a> {
        ExitContext {
            routable,
            cooling: &none,
            buttons: HeldButtons::None,
            supports_file_drag: &all,
            modifier_ok: &all,
        }
    }

    #[test]
    fn direct_neighbors() {
        // B right of host, C below B.
        let t = table(&[(B, 1, 0), (C, 1, 1)]);
        assert_eq!(
            t.neighbor(Node::Host, Position::Right, &all),
            Some(Node::Peer(B))
        );
        assert_eq!(
            t.neighbor(Node::Peer(B), Position::Left, &all),
            Some(Node::Host)
        );
        assert_eq!(
            t.neighbor(Node::Peer(B), Position::Bottom, &all),
            Some(Node::Peer(C))
        );
        assert_eq!(
            t.neighbor(Node::Peer(C), Position::Top, &all),
            Some(Node::Peer(B))
        );
        assert_eq!(t.neighbor(Node::Peer(B), Position::Right, &all), None);
        assert_eq!(t.neighbor(Node::Host, Position::Left, &all), None);
        assert_eq!(t.neighbor(Node::Peer(D), Position::Left, &all), None);
    }

    #[test]
    fn skips_one_and_two_offline_computers() {
        let t = table(&[(B, 1, 0), (C, 2, 0), (D, 3, 0)]);
        let b_off = |h| h != B;
        assert_eq!(
            t.neighbor(Node::Host, Position::Right, &b_off),
            Some(Node::Peer(C))
        );
        assert_eq!(
            t.neighbor(Node::Peer(C), Position::Left, &b_off),
            Some(Node::Host)
        );

        let b_c_off = |h| h == D;
        assert_eq!(
            t.neighbor(Node::Host, Position::Right, &b_c_off),
            Some(Node::Peer(D))
        );
        assert_eq!(
            t.neighbor(Node::Peer(D), Position::Left, &b_c_off),
            Some(Node::Host)
        );
    }

    #[test]
    fn skipping_ends_at_an_empty_cell() {
        // Host, B, gap, C: with B offline the walk stops at the gap.
        let t = table(&[(B, 1, 0), (C, 3, 0)]);
        assert_eq!(t.neighbor(Node::Host, Position::Right, &|h| h != B), None);
        assert_eq!(t.neighbor(Node::Peer(C), Position::Left, &|h| h != B), None);
        // Everything offline behind the host: nothing.
        assert_eq!(t.neighbor(Node::Host, Position::Right, &none), None);
    }

    #[test]
    fn turning_a_corner_is_unreachable() {
        // Host, B right of it, C below B. With B offline C is online but
        // only reachable around the corner.
        let t = table(&[(B, 1, 0), (C, 1, 1)]);
        let b_off = |h| h != B;
        assert!(t.reachable_from_host(&b_off).is_empty());
        assert_eq!(t.reachable_from_host(&all), HashSet::from([B, C]));

        // In a straight line C stays reachable.
        let t = table(&[(B, 1, 0), (C, 2, 0), (D, 2, 1)]);
        assert_eq!(t.reachable_from_host(&b_off), HashSet::from([C, D]));
    }

    #[test]
    fn legacy_peer_is_not_an_exit() {
        // B is online but too old to be routed through: C beyond it is
        // reached directly, and B is no one's exit.
        let t = table(&[(B, 1, 0), (C, 2, 0), (D, 1, 1)]);
        let legacy_b = |h| h != B;
        assert_eq!(
            t.neighbor(Node::Peer(D), Position::Top, &legacy_b),
            None,
            "walking up from D passes B and hits an empty cell"
        );
        assert_eq!(
            exit_spec(&t, C, &legacy_b),
            Some(ExitSpec {
                report_mask: 0,
                host_side: Some(Position::Left),
            })
        );
        assert!(!t.reachable_from_host(&legacy_b).contains(&B));
    }

    #[test]
    fn exit_spec_marks_host_and_report_sides() {
        //        C
        // Host - B - D
        let t = table(&[(B, 1, 0), (C, 1, -1), (D, 2, 0)]);
        let spec = exit_spec(&t, B, &all).unwrap();
        assert_eq!(spec.host_side, Some(Position::Left));
        assert_eq!(
            spec.report_mask,
            mask_bit(Position::Right) | mask_bit(Position::Top)
        );
        assert!(spec.reports(Position::Top));
        assert!(!spec.reports(Position::Left));

        // C has nobody routable but B below it; the host is not in line.
        let spec = exit_spec(&t, C, &all).unwrap();
        assert_eq!(spec.host_side, None);
        assert_eq!(spec.report_mask, mask_bit(Position::Bottom));

        // With B offline, D's host side lies over B.
        let spec = exit_spec(&t, D, &|h| h != B).unwrap();
        assert_eq!(spec.host_side, Some(Position::Left));
        assert_eq!(spec.report_mask, 0);

        assert_eq!(exit_spec(&t, E, &all), None);
    }

    #[test]
    fn exit_spec_wire_round_trip() {
        let spec = ExitSpec {
            report_mask: mask_bit(Position::Right) | mask_bit(Position::Bottom),
            host_side: Some(Position::Left),
        };
        let (mask, host) = spec.to_wire();
        assert_eq!(mask, 0b1010);
        assert!(matches!(host, Some(roamkey_proto::Position::Left)));
        assert_eq!(ExitSpec::from_wire(mask, host), spec);
        assert_eq!(ExitSpec::from_wire(0, None), ExitSpec::default());
    }

    #[test]
    fn mask_bits_follow_wire_order() {
        let bits: Vec<u8> = ALL_SIDES.into_iter().map(mask_bit).collect();
        assert_eq!(bits, [1, 2, 4, 8]);
        for side in ALL_SIDES {
            assert_eq!(mask_bit(side), 1 << u8::from(to_proto(side)));
        }
    }

    #[test]
    fn from_cells_drops_conflicts() {
        let t = table(&[(B, 0, 0), (C, 1, 0), (D, 1, 0), (C, 2, 0)]);
        assert_eq!(t.cell_of(B), None);
        assert_eq!(t.cell_of(C), Some(Cell::new(1, 0)));
        assert_eq!(t.cell_of(D), None);
    }

    #[test]
    fn decide_return_host_and_retarget() {
        let t = table(&[(B, 1, 0), (C, 2, 0)]);
        assert_eq!(
            decide_exit(&t, B, Position::Left, Some(0.25), &ctx(&all)),
            ExitDecision::ReturnHost {
                host_edge: Position::Right,
                fraction: Some(0.25),
            }
        );
        assert_eq!(
            decide_exit(&t, B, Position::Right, Some(0.25), &ctx(&all)),
            ExitDecision::Retarget {
                to: C,
                entry: Position::Left,
                fraction: 0.25,
            }
        );
        assert_eq!(
            decide_exit(&t, B, Position::Right, None, &ctx(&all)),
            ExitDecision::Retarget {
                to: C,
                entry: Position::Left,
                fraction: DEFAULT_ENTRY_FRACTION,
            }
        );
        // Returning to the host ignores the retarget preconditions.
        let strict = ExitContext {
            routable: &all,
            cooling: &all,
            buttons: HeldButtons::Plain,
            supports_file_drag: &none,
            modifier_ok: &none,
        };
        assert!(matches!(
            decide_exit(&t, B, Position::Left, None, &strict),
            ExitDecision::ReturnHost { fraction: None, .. }
        ));
        assert_eq!(
            decide_exit(&t, E, Position::Left, None, &ctx(&all)),
            ExitDecision::Ignore(IgnoreReason::UnknownSource)
        );
    }

    #[test]
    fn precondition_1_neighbor_must_exist() {
        let t = table(&[(B, 1, 0), (C, 2, 0)]);
        assert_eq!(
            decide_exit(&t, B, Position::Top, Some(0.5), &ctx(&all)),
            ExitDecision::Ignore(IgnoreReason::NoNeighbor)
        );
    }

    #[test]
    fn precondition_2_unroutable_is_skipped() {
        // C unroutable with nothing behind it: no neighbour.
        let t = table(&[(B, 1, 0), (C, 2, 0)]);
        assert_eq!(
            decide_exit(&t, B, Position::Right, None, &ctx(&|h| h != C)),
            ExitDecision::Ignore(IgnoreReason::NoNeighbor)
        );
        // C unroutable with D behind it: go to D instead.
        let t = table(&[(B, 1, 0), (C, 2, 0), (D, 3, 0)]);
        assert!(matches!(
            decide_exit(&t, B, Position::Right, None, &ctx(&|h| h != C)),
            ExitDecision::Retarget { to: D, .. }
        ));
    }

    #[test]
    fn precondition_3_cooldown() {
        let t = table(&[(B, 1, 0), (C, 2, 0)]);
        let c = ExitContext {
            cooling: &|h| h == C,
            ..ctx(&all)
        };
        assert_eq!(
            decide_exit(&t, B, Position::Right, None, &c),
            ExitDecision::Ignore(IgnoreReason::CoolingDown)
        );
    }

    #[test]
    fn precondition_4_buttons() {
        let t = table(&[(B, 1, 0), (C, 2, 0)]);
        let plain = ExitContext {
            buttons: HeldButtons::Plain,
            ..ctx(&all)
        };
        assert_eq!(
            decide_exit(&t, B, Position::Right, None, &plain),
            ExitDecision::Ignore(IgnoreReason::ButtonsHeld)
        );
        let drag_unsupported = ExitContext {
            buttons: HeldButtons::HostFileDrag,
            supports_file_drag: &none,
            ..ctx(&all)
        };
        assert_eq!(
            decide_exit(&t, B, Position::Right, None, &drag_unsupported),
            ExitDecision::Ignore(IgnoreReason::FileDragUnsupported)
        );
        let drag = ExitContext {
            buttons: HeldButtons::HostFileDrag,
            ..ctx(&all)
        };
        assert!(matches!(
            decide_exit(&t, B, Position::Right, None, &drag),
            ExitDecision::Retarget { to: C, .. }
        ));
    }

    #[test]
    fn precondition_5_crossing_modifier_of_next_computer() {
        let t = table(&[(B, 1, 0), (C, 2, 0)]);
        let c = ExitContext {
            modifier_ok: &|h| h != C,
            ..ctx(&all)
        };
        assert_eq!(
            decide_exit(&t, B, Position::Right, None, &c),
            ExitDecision::Ignore(IgnoreReason::ModifierNotHeld)
        );
    }

    #[test]
    fn hop_waits_then_falls_back_then_releases() {
        let start = Instant::now();
        let hop = HopCtx::new(B, 7, C, Position::Right, 0.3, start);
        assert_eq!(hop.deadline, start + HOP_ACK_TIMEOUT);
        assert_eq!(hop_timeout(&hop, start, false), HopTimeout::Wait);
        assert_eq!(
            hop_timeout(&hop, start + Duration::from_millis(599), false),
            HopTimeout::Wait
        );

        // H5: deadline reached.
        let at = start + HOP_ACK_TIMEOUT;
        let HopTimeout::FallBack {
            cool,
            cool_until,
            prev,
            prev_session,
            entry,
            fraction,
            next,
        } = hop_timeout(&hop, at, false)
        else {
            panic!("expected a fallback");
        };
        assert_eq!((cool, cool_until), (C, at + HOP_COOLDOWN));
        assert_eq!(
            (prev, prev_session, entry, fraction),
            (B, 7, Position::Right, 0.3)
        );
        assert!(next.is_fallback);
        assert_eq!(next.deadline, at + HOP_ACK_TIMEOUT);

        // H6: the fallback times out too.
        assert_eq!(hop_timeout(&next, at, false), HopTimeout::Wait);
        assert_eq!(
            hop_timeout(&next, at + HOP_ACK_TIMEOUT, false),
            HopTimeout::Release
        );
    }

    #[test]
    fn hop_failure_short_circuits_the_deadline() {
        let start = Instant::now();
        let hop = HopCtx::new(B, 7, C, Position::Bottom, 0.5, start);
        // H5: new target disconnected or a send failed.
        assert!(matches!(
            hop_timeout(&hop, start, true),
            HopTimeout::FallBack {
                cool: C,
                prev: B,
                entry: Position::Bottom,
                ..
            }
        ));
        // H6: same while already falling back.
        let fallback = HopCtx {
            is_fallback: true,
            ..hop
        };
        assert_eq!(hop_timeout(&fallback, start, true), HopTimeout::Release);
    }
}
