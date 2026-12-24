//! Where each computer sits on the arrangement grid (feature 003).
//!
//! Every computer of a group occupies one cell of an equal-sized grid.
//! `x` grows to the right and `y` grows downwards; cell `(x, y)` covers
//! `[x, x+1) × [y, y+1)` and its centre is `(x + 0.5, y + 0.5)`.
//!
//! Everything here is a pure function: the frontend uses it for the drag
//! preview and the daemon for the final result, so both always agree.
//!
//! Invariants of a valid arrangement (checked with `debug_assert!` before
//! every public function returns, whenever the input itself was valid):
//!
//! - I1: no two computers share a cell.
//! - I2: all cells are 4-connected (offline computers count as well).
//! - I3: the host is present and sits at `(0, 0)`.
//! - I4: apart from `insert*`, `apply_entry` and `remove`, the set of keys
//!   never changes.
//! - I5: a swap or a drop in place does not change the set of occupied
//!   cells (for a swap: before the final normalisation, which may
//!   translate everything when the host took part).
//! - I6: an insertion between two computers only shifts the run that
//!   makes room by one cell along `push`, so apart from the mover's old
//!   cell becoming empty it occupies exactly one extra cell (the one past
//!   the end of that run) and cannot cut anything else off.

use std::{
    cmp::{Ordering, Reverse},
    collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque},
};

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::Position;

/// One cell of the grid (G11). `x` to the right, `y` downwards.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Cell {
    pub x: i32,
    pub y: i32,
}

impl Cell {
    /// The host's cell after normalisation.
    pub const ORIGIN: Cell = Cell { x: 0, y: 0 };

    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    /// The cell directly next to this one on `side`.
    pub fn step(self, side: Position) -> Cell {
        let (dx, dy) = side_offset(side);
        Cell::new(self.x + dx, self.y + dy)
    }

    /// Centre of the cell in grid units (the coordinate system used by
    /// [`Arrangement::pick_target`]).
    pub fn center(self) -> (f64, f64) {
        (f64::from(self.x) + 0.5, f64::from(self.y) + 0.5)
    }

    fn neighbors(self) -> [Cell; 4] {
        [
            Cell::new(self.x + 1, self.y),
            Cell::new(self.x - 1, self.y),
            Cell::new(self.x, self.y + 1),
            Cell::new(self.x, self.y - 1),
        ]
    }

    fn shifted(self, dx: i32, dy: i32) -> Cell {
        Cell::new(self.x + dx, self.y + dy)
    }

    /// Auto placement order (contracts 1.3.1):
    /// `(max(|x|,|y|), min(|x|,|y|), |y|, -x, -y)`, smallest first.
    fn ring_key(self) -> (i64, i64, i64, i64, i64) {
        let (x, y) = (i64::from(self.x), i64::from(self.y));
        let (ax, ay) = (x.abs(), y.abs());
        (ax.max(ay), ax.min(ay), ay, -x, -y)
    }

    /// Row-major order used to break ties: `(y, x)`.
    fn yx(self) -> (i32, i32) {
        (self.y, self.x)
    }
}

fn side_offset(side: Position) -> (i32, i32) {
    match side {
        Position::Left => (-1, 0),
        Position::Right => (1, 0),
        Position::Top => (0, -1),
        Position::Bottom => (0, 1),
    }
}

/// What a drop did (G13).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DropKind {
    /// Dropped back onto its own cell; nothing changed.
    Stay,
    /// Moved to an empty cell (followed by healing and normalisation).
    Move,
    /// Swapped places with the computer with this key.
    Swap(String),
    /// Inserted between two computers; one side made room by one cell.
    Insert,
}

/// How a drag is released (contracts 1.3.2 "插入"): land on `cell` when
/// `push` is `None`; otherwise land on `cell` while whoever sits there,
/// together with the run connected to it towards `push`, moves one cell
/// towards `push`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct DropTarget {
    pub cell: Cell,
    pub push: Option<Position>,
}

impl DropTarget {
    /// Land on `cell` (stay, swap or move).
    pub const fn cell(cell: Cell) -> Self {
        Self { cell, push: None }
    }
}

impl From<Cell> for DropTarget {
    fn from(cell: Cell) -> Self {
        Self::cell(cell)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ArrangeError {
    #[error("the host cannot be removed from the arrangement")]
    RemoveHost,
}

/// Key → cell of every computer of the group, the host included (G12).
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Arrangement {
    cells: BTreeMap<String, Cell>,
}

impl FromIterator<(String, Cell)> for Arrangement {
    fn from_iter<T: IntoIterator<Item = (String, Cell)>>(iter: T) -> Self {
        Self {
            cells: iter.into_iter().collect(),
        }
    }
}

impl Arrangement {
    /// An arrangement holding only the host, at the origin.
    pub fn new(host: &str) -> Self {
        let out: Self = [(host.to_owned(), Cell::ORIGIN)].into_iter().collect();
        debug_assert!(out.is_valid(host));
        out
    }

    pub fn get(&self, key: &str) -> Option<Cell> {
        self.cells.get(key).copied()
    }

    pub fn contains(&self, key: &str) -> bool {
        self.cells.contains_key(key)
    }

    /// Who sits on `cell`, if anybody.
    pub fn key_at(&self, cell: Cell) -> Option<&str> {
        self.cells
            .iter()
            .find(|(_, c)| **c == cell)
            .map(|(k, _)| k.as_str())
    }

    /// All computers in key order.
    pub fn iter(&self) -> impl Iterator<Item = (&str, Cell)> + '_ {
        self.cells.iter().map(|(k, c)| (k.as_str(), *c))
    }

    pub fn len(&self) -> usize {
        self.cells.len()
    }

    pub fn is_empty(&self) -> bool {
        self.cells.is_empty()
    }

    /// Translate everything so that the host sits at `(0, 0)`.
    /// No-op when the host is not part of the arrangement.
    pub fn normalize(&mut self, host: &str) {
        let Some(h) = self.get(host) else {
            return;
        };
        if h != Cell::ORIGIN {
            for c in self.cells.values_mut() {
                *c = c.shifted(-h.x, -h.y);
            }
        }
        debug_assert_eq!(self.get(host), Some(Cell::ORIGIN));
    }

    /// I1–I3 of data-model E01.
    pub fn is_valid(&self, host: &str) -> bool {
        if self.get(host) != Some(Cell::ORIGIN) {
            return false;
        }
        let set = self.cell_set();
        set.len() == self.cells.len() && is_connected(&set)
    }

    /// Where a newly discovered computer goes (contracts 1.3.1): the
    /// empty cell next to an existing computer with the smallest ring key.
    /// Assumes a normalised arrangement (host at the origin); an empty
    /// arrangement yields the origin.
    pub fn auto_place(&self) -> Cell {
        let occupied = self.cell_set();
        let cell = occupied
            .iter()
            .flat_map(|c| c.neighbors())
            .filter(|c| !occupied.contains(c))
            .min_by_key(|c| c.ring_key())
            .unwrap_or(Cell::ORIGIN);
        debug_assert!(!occupied.contains(&cell));
        debug_assert!(occupied.is_empty() || cell.neighbors().iter().any(|n| occupied.contains(n)));
        cell
    }

    /// Add `key` at its auto placement. Returned unchanged when `key` is
    /// already part of the arrangement.
    pub fn insert(&self, host: &str, key: &str) -> Arrangement {
        let valid_in = cfg!(debug_assertions) && self.is_valid(host);
        let mut out = self.clone();
        if !self.contains(key) {
            out.cells.insert(key.to_owned(), self.auto_place());
            out.normalize(host);
        }
        debug_assert!(!valid_in || out.is_valid(host), "insert broke I1–I3");
        debug_assert!(
            out.contains(key) && out.len() == self.len() + usize::from(!self.contains(key))
        );
        out
    }

    /// A returning computer goes back to `cell` when that cell is empty and
    /// next to some other computer; otherwise it is auto placed. Returned
    /// unchanged when `key` is already part of the arrangement.
    pub fn insert_at(&self, host: &str, key: &str, cell: Cell) -> Arrangement {
        if self.contains(key) {
            return self.clone();
        }
        let occupied = self.cell_set();
        let fits =
            !occupied.contains(&cell) && cell.neighbors().iter().any(|n| occupied.contains(n));
        if !fits {
            return self.insert(host, key);
        }
        let valid_in = cfg!(debug_assertions) && self.is_valid(host);
        let mut out = self.clone();
        out.cells.insert(key.to_owned(), cell);
        out.normalize(host);
        debug_assert!(!valid_in || out.is_valid(host), "insert_at broke I1–I3");
        debug_assert!(out.len() == self.len() + 1);
        out
    }

    /// Remove `key` and heal around the host's piece. Removing the host is
    /// an error; removing an unknown key returns the arrangement unchanged.
    pub fn remove(&self, host: &str, key: &str) -> Result<Arrangement, ArrangeError> {
        if key == host {
            return Err(ArrangeError::RemoveHost);
        }
        let valid_in = cfg!(debug_assertions) && self.is_valid(host);
        let mut out = self.clone();
        if out.cells.remove(key).is_some() {
            out.heal(host);
            out.normalize(host);
        }
        debug_assert!(!valid_in || out.is_valid(host), "remove broke I1–I3");
        debug_assert!(
            !out.contains(key)
                && self
                    .cells
                    .keys()
                    .filter(|k| k.as_str() != key)
                    .eq(out.cells.keys()),
            "remove changed other keys"
        );
        Ok(out)
    }

    /// Cells `mover` may be dropped on (contracts 1.3.2), in `(y, x)`
    /// order: its own cell, every other computer's cell (swap) and every
    /// empty cell next to another computer (the mover itself does not
    /// count as a neighbour). Empty when `mover` is unknown.
    pub fn drop_candidates(&self, mover: &str) -> Vec<Cell> {
        let Some(own) = self.get(mover) else {
            return Vec::new();
        };
        let others = self.others(mover);
        let mut out: BTreeSet<(i32, i32)> = BTreeSet::new();
        out.insert(own.yx());
        for c in &others {
            out.insert(c.yx());
            for n in c.neighbors() {
                out.insert(n.yx());
            }
        }
        let out: Vec<Cell> = out.into_iter().map(|(y, x)| Cell::new(x, y)).collect();
        debug_assert!(out.contains(&own));
        debug_assert!(others.iter().all(|c| out.contains(c)));
        out
    }

    /// The candidate a drag released with the dragged tile's centre at
    /// `center` (grid units, see [`Cell::center`]) lands on: the nearest
    /// candidate centre; ties go to the own cell, then a swap, then the
    /// smallest `(y, x)`. When `mover` is unknown the cell under `center`
    /// is returned.
    pub fn pick_target(&self, mover: &str, center: (f64, f64)) -> Cell {
        let Some(own) = self.get(mover) else {
            return Cell::new(center.0.floor() as i32, center.1.floor() as i32);
        };
        let others = self.others(mover);
        let candidates = self.drop_candidates(mover);
        let rank = |c: &Cell| {
            let (cx, cy) = c.center();
            let dist2 = (cx - center.0).powi(2) + (cy - center.1).powi(2);
            let tier: u8 = if *c == own {
                0
            } else if others.contains(c) {
                1
            } else {
                2
            };
            (dist2, tier, c.yx())
        };
        let target = candidates
            .iter()
            .copied()
            .min_by(|a, b| {
                let (da, ta, ya) = rank(a);
                let (db, tb, yb) = rank(b);
                // A NaN centre compares equal everywhere, so the own cell wins.
                da.partial_cmp(&db)
                    .unwrap_or(Ordering::Equal)
                    .then(ta.cmp(&tb))
                    .then(ya.cmp(&yb))
            })
            .unwrap_or(own);
        debug_assert!(candidates.contains(&target));
        target
    }

    /// Drop `mover` on `target`. A target that is not among the drop
    /// candidates is replaced by `pick_target` with that cell's centre.
    /// Own cell: nothing changes. Another computer's cell: the two swap
    /// (no healing). Empty cell: move, heal around the mover's piece,
    /// normalise. An unknown `mover` yields the input and `Stay`.
    pub fn apply_drop(&self, host: &str, mover: &str, target: Cell) -> (Arrangement, DropKind) {
        let Some(own) = self.get(mover) else {
            return (self.clone(), DropKind::Stay);
        };
        let valid_in = cfg!(debug_assertions) && self.is_valid(host);
        let target = if self.drop_candidates(mover).contains(&target) {
            target
        } else {
            self.pick_target(mover, target.center())
        };
        if target == own {
            return (self.clone(), DropKind::Stay);
        }
        let mut out = self.clone();
        let kind = match self.key_at(target) {
            Some(other) => {
                let other = other.to_owned();
                out.cells.insert(other.clone(), own);
                out.cells.insert(mover.to_owned(), target);
                // I5: same occupied cells before normalisation.
                debug_assert_eq!(out.cell_set(), self.cell_set(), "swap changed the cells");
                out.normalize(host);
                DropKind::Swap(other)
            }
            None => {
                out.cells.insert(mover.to_owned(), target);
                out.heal(mover);
                out.normalize(host);
                DropKind::Move
            }
        };
        debug_assert!(!valid_in || out.is_valid(host), "apply_drop broke I1–I3");
        debug_assert!(
            self.cells.keys().eq(out.cells.keys()),
            "apply_drop broke I4"
        );
        (out, kind)
    }

    /// How a drag released with the dragged tile's centre at `center`
    /// lands (contracts 1.3.2 "插入"): the nearest of the drop candidates'
    /// centres (as in [`Self::pick_target`]) and the insertion points, the
    /// midpoints of the edges shared by two side-by-side computers other
    /// than `mover`. Ties: own cell, swap, insertion, empty cell; between
    /// insertions the smaller `(y, x)` of the landing cell, then a
    /// left/right pair before a top/bottom pair. When `mover` is unknown
    /// the cell under `center` is returned without `push`.
    pub fn pick_drop(&self, mover: &str, center: (f64, f64)) -> DropTarget {
        let Some(own) = self.get(mover) else {
            return DropTarget::cell(Cell::new(center.0.floor() as i32, center.1.floor() as i32));
        };
        let others = self.others(mover);
        let dist2 = |(x, y): (f64, f64)| (x - center.0).powi(2) + (y - center.1).powi(2);
        // (distance², tier, landing cell (y, x), 0 = left/right 1 = top/bottom)
        type Rank = (f64, u8, (i32, i32), u8);
        let better = |a: &Rank, b: &Rank| {
            // A NaN centre compares equal everywhere, so the own cell wins.
            a.0.partial_cmp(&b.0)
                .unwrap_or(Ordering::Equal)
                .then(a.1.cmp(&b.1))
                .then(a.2.cmp(&b.2))
                .then(a.3.cmp(&b.3))
                == Ordering::Less
        };
        let mut best: (Rank, DropTarget) =
            ((dist2(own.center()), 0, own.yx(), 0), DropTarget::cell(own));
        for c in self.drop_candidates(mover) {
            let tier = if c == own {
                0
            } else if others.contains(&c) {
                1
            } else {
                3
            };
            let rank = (dist2(c.center()), tier, c.yx(), 0);
            if better(&rank, &best.0) {
                best = (rank, DropTarget::cell(c));
            }
        }
        for (point, target, orientation) in insertion_points(&others) {
            let rank = (dist2(point), 2, target.cell.yx(), orientation);
            if better(&rank, &best.0) {
                best = (rank, target);
            }
        }
        let target = best.1;
        debug_assert!(match target.push {
            None => self.drop_candidates(mover).contains(&target.cell),
            Some(push) => insertion_is_legal(&others, own, target.cell, push),
        });
        target
    }

    /// Drop `mover` as described by `target`. Without `push`, or when
    /// `push` is not a legal insertion (the landing cell is the mover's
    /// own, or the landing cell or the cell behind it against `push` is
    /// not another computer), this is [`Self::apply_drop`] on
    /// `target.cell`. Otherwise the mover is lifted out, the run of
    /// computers starting at `target.cell` towards `push` moves one cell
    /// towards `push`, the mover lands on `target.cell`, the mover's piece
    /// anchors the healing and everything is normalised. An unknown
    /// `mover` yields the input and `Stay`.
    pub fn apply_target(
        &self,
        host: &str,
        mover: &str,
        target: DropTarget,
    ) -> (Arrangement, DropKind) {
        let Some(own) = self.get(mover) else {
            return (self.clone(), DropKind::Stay);
        };
        let others = self.others(mover);
        let Some(push) = target
            .push
            .filter(|push| insertion_is_legal(&others, own, target.cell, *push))
        else {
            return self.apply_drop(host, mover, target.cell);
        };
        let valid_in = cfg!(debug_assertions) && self.is_valid(host);

        let mut run: HashSet<Cell> = HashSet::new();
        let mut past_end = target.cell;
        while others.contains(&past_end) {
            run.insert(past_end);
            past_end = past_end.step(push);
        }
        let (dx, dy) = side_offset(push);
        let mut out = self.clone();
        out.cells.remove(mover);
        for c in out.cells.values_mut() {
            if run.contains(c) {
                *c = c.shifted(dx, dy);
            }
        }
        out.cells.insert(mover.to_owned(), target.cell);
        // I6: the others' cells plus the one past the end of the run.
        debug_assert_eq!(
            out.cell_set(),
            others.iter().copied().chain([past_end]).collect(),
            "insertion changed more than the run"
        );
        out.heal(mover);
        out.normalize(host);

        debug_assert!(!valid_in || out.is_valid(host), "apply_target broke I1–I3");
        debug_assert!(
            self.cells.keys().eq(out.cells.keys()),
            "apply_target broke I4"
        );
        (out, DropKind::Insert)
    }

    /// How a computer that is not part of the arrangement yet lands when
    /// it is released with its centre at `center` (feature 013, contracts
    /// E13-01). The nearest of three kinds of points decides: the centre
    /// of a computer's cell ("blocked"), the insertion points between two
    /// side-by-side computers (as in [`Self::pick_drop`]) and the centres
    /// of the empty cells next to a computer. Ties: blocked, insertion,
    /// empty cell; within a kind the smaller `(y, x)` of the landing cell,
    /// between insertions then a left/right pair before a top/bottom pair.
    ///
    /// A newcomer has no cell to give in return, so "blocked" neither
    /// swaps nor pushes: it lands on the empty cell nearest to `center`
    /// (ties by `(y, x)`). A NaN centre, or an arrangement without any
    /// computer, yields the auto placement.
    ///
    /// The result is always legal for [`Self::apply_entry`]: without
    /// `push` the cell is empty and next to a computer, with `push` the
    /// cell and the one behind it (against `push`) both hold a computer.
    pub fn pick_entry(&self, center: (f64, f64)) -> DropTarget {
        let occupied = self.cell_set();
        if occupied.is_empty() || center.0.is_nan() || center.1.is_nan() {
            return DropTarget::cell(self.auto_place());
        }
        let dist2 = |(x, y): (f64, f64)| (x - center.0).powi(2) + (y - center.1).powi(2);
        let nearer = |a: f64, b: f64| a.partial_cmp(&b).unwrap_or(Ordering::Equal);
        let free = free_cells(&occupied);
        // (distance², tier, landing cell (y, x), 0 = left/right 1 = top/bottom)
        type Rank = (f64, u8, (i32, i32), u8);
        // `None` stands for "blocked".
        let blocked = occupied
            .iter()
            .map(|c| -> (Rank, Option<DropTarget>) { ((dist2(c.center()), 0, c.yx(), 0), None) });
        let between =
            insertion_points(&occupied)
                .into_iter()
                .map(|(point, target, orientation)| {
                    let rank: Rank = (dist2(point), 1, target.cell.yx(), orientation);
                    (rank, Some(target))
                });
        let empty = free.iter().map(|c| {
            let rank: Rank = (dist2(c.center()), 2, c.yx(), 0);
            (rank, Some(DropTarget::cell(*c)))
        });
        let nearest = blocked
            .chain(between)
            .chain(empty)
            .min_by(|(a, _), (b, _)| {
                nearer(a.0, b.0)
                    .then(a.1.cmp(&b.1))
                    .then(a.2.cmp(&b.2))
                    .then(a.3.cmp(&b.3))
            })
            .and_then(|(_, target)| target);
        let target = nearest.unwrap_or_else(|| {
            let cell = free
                .iter()
                .copied()
                .min_by(|a, b| {
                    nearer(dist2(a.center()), dist2(b.center())).then(a.yx().cmp(&b.yx()))
                })
                .unwrap_or_else(|| self.auto_place());
            DropTarget::cell(cell)
        });
        debug_assert!(entry_is_legal(&occupied, target));
        target
    }

    /// Add `key`, a computer that is not part of the arrangement yet, as
    /// `target` says (feature 013, contracts E13-02). With a legal `push`
    /// (a computer on `target.cell` and another right behind it, against
    /// `push`) the run of computers starting at `target.cell` towards
    /// `push` moves one cell towards `push` and `key` lands on
    /// `target.cell`; without `push` it lands on `target.cell` when that
    /// is an empty cell next to a computer. Any other target (a stale or
    /// forged request) is replaced by [`Self::pick_entry`] with the centre
    /// of `target.cell`. Normalised at the end, which only translates
    /// anything when the host was part of the run. Returned unchanged when
    /// `key` is already part of the arrangement.
    pub fn apply_entry(&self, host: &str, key: &str, target: DropTarget) -> Arrangement {
        if self.contains(key) {
            return self.clone();
        }
        let valid_in = cfg!(debug_assertions) && self.is_valid(host);
        let occupied = self.cell_set();
        let target = if entry_is_legal(&occupied, target) {
            target
        } else {
            self.pick_entry(target.cell.center())
        };
        let mut out = self.clone();
        let mut past_end = None;
        if let Some(push) = target.push {
            let mut run: HashSet<Cell> = HashSet::new();
            let mut end = target.cell;
            while occupied.contains(&end) {
                run.insert(end);
                end = end.step(push);
            }
            let (dx, dy) = side_offset(push);
            for c in out.cells.values_mut() {
                if run.contains(c) {
                    *c = c.shifted(dx, dy);
                }
            }
            past_end = Some(end);
        }
        out.cells.insert(key.to_owned(), target.cell);
        // Nobody left a cell: the old cells plus either the landing cell or
        // the one past the end of the run, each next to a cell that was
        // already taken, so the arrangement stays in one piece (as I6).
        debug_assert_eq!(
            out.cell_set(),
            occupied
                .iter()
                .copied()
                .chain([past_end.unwrap_or(target.cell)])
                .collect(),
            "entry changed more than the run"
        );
        out.normalize(host);

        debug_assert!(!valid_in || out.is_valid(host), "apply_entry broke I1–I3");
        debug_assert!(
            out.contains(key) && out.len() == self.len() + 1,
            "apply_entry did not add exactly one computer"
        );
        out
    }

    /// Move `mover` one step towards `dir` (arrow keys and menu, contracts
    /// 1.3.2): swap with whoever sits on the target cell; else move there
    /// when it is a drop candidate; else move to the empty candidate beyond
    /// the current cell in that direction that is closest to the target
    /// cell (ties by `(y, x)`). `None` when there is nowhere to go (or
    /// `mover` is unknown).
    pub fn apply_step(&self, host: &str, mover: &str, dir: Position) -> Option<Arrangement> {
        let own = self.get(mover)?;
        let valid_in = cfg!(debug_assertions) && self.is_valid(host);
        let t = own.step(dir);
        let others = self.others(mover);
        let candidates = self.drop_candidates(mover);
        let dest = if others.contains(&t) || candidates.contains(&t) {
            Some(t)
        } else {
            let beyond = |c: &Cell| match dir {
                Position::Top => c.y < own.y,
                Position::Bottom => c.y > own.y,
                Position::Left => c.x < own.x,
                Position::Right => c.x > own.x,
            };
            candidates
                .iter()
                .copied()
                .filter(|c| *c != own && !others.contains(c) && beyond(c))
                .min_by_key(|c| {
                    let (dx, dy) = (i64::from(c.x - t.x), i64::from(c.y - t.y));
                    (dx * dx + dy * dy, c.yx())
                })
        };
        let out = dest.map(|cell| self.apply_drop(host, mover, cell).0);
        if let Some(out) = &out {
            debug_assert!(!valid_in || out.is_valid(host), "apply_step broke I1–I3");
            debug_assert!(
                self.cells.keys().eq(out.cells.keys()),
                "apply_step broke I4"
            );
        }
        out
    }

    /// Pull every piece that is not 4-connected to `anchor`'s piece back
    /// onto it (contracts 1.3.2). The anchor's piece never moves. Other
    /// pieces are handled largest first (ties: smallest key); each is
    /// translated by the first shift, in order of increasing Manhattan
    /// length, that overlaps nothing and touches the anchor's piece, and is
    /// then merged into it. No-op when `anchor` is unknown.
    pub fn heal(&mut self, anchor: &str) {
        let Some(anchor_cell) = self.get(anchor) else {
            return;
        };
        let keys_before: Vec<String> = self.cells.keys().cloned().collect();
        let no_dups_in = cfg!(debug_assertions) && self.cell_set().len() == self.cells.len();

        let all = self.cell_set();
        let mut anchored = component_of(&all, anchor_cell);
        let rest: HashSet<Cell> = all.difference(&anchored).copied().collect();
        let mut pieces: Vec<(HashSet<Cell>, usize, String)> = components(&rest)
            .into_iter()
            .map(|piece| {
                let keys: Vec<&String> = self
                    .cells
                    .iter()
                    .filter(|(_, c)| piece.contains(c))
                    .map(|(k, _)| k)
                    .collect();
                let min_key = keys.iter().min().map(|k| (*k).clone()).unwrap_or_default();
                (piece, keys.len(), min_key)
            })
            .collect();
        pieces.sort_by(|a, b| (Reverse(a.1), &a.2).cmp(&(Reverse(b.1), &b.2)));

        let mut pending = rest;
        for (piece, _, _) in pieces {
            for c in &piece {
                pending.remove(c);
            }
            let moved: HashMap<Cell, Cell> = match find_shift(&piece, &anchored, &pending) {
                Some((dx, dy)) => piece.iter().map(|c| (*c, c.shifted(dx, dy))).collect(),
                None => attach_one_by_one(&piece, &anchored, &pending),
            };
            for c in self.cells.values_mut() {
                if let Some(to) = moved.get(c) {
                    *c = *to;
                }
            }
            anchored.extend(moved.values().copied());
        }

        debug_assert!(self.cells.keys().eq(keys_before.iter()), "heal broke I4");
        debug_assert!(
            !no_dups_in
                || (self.cell_set().len() == self.cells.len() && is_connected(&self.cell_set())),
            "heal left the arrangement split or overlapping"
        );
    }

    /// Pairs of side-by-side computers and the edge they share, for the
    /// blue seams: `(a, b, side)` means `b` is directly on `a`'s `side`
    /// (only `Right` and `Bottom` are reported, so each pair appears once).
    pub fn seams(&self) -> Vec<(String, String, Position)> {
        let by_cell = self.by_cell();
        let mut out = Vec::new();
        for (key, cell) in &self.cells {
            for side in [Position::Right, Position::Bottom] {
                if let Some(other) = by_cell.get(&cell.step(side)) {
                    out.push((key.clone(), (*other).to_owned(), side));
                }
            }
        }
        debug_assert!(
            out.iter()
                .all(|(a, b, side)| { self.get(a).map(|c| c.step(*side)) == self.get(b) })
        );
        out
    }

    /// Who sits directly on `key`'s `side` (online or not).
    pub fn neighbor(&self, key: &str, side: Position) -> Option<&str> {
        let out = self.key_at(self.get(key)?.step(side));
        debug_assert!(out != Some(key));
        out
    }

    /// Migrate a configuration that only knew the four sides (data-model
    /// section 4): the host at the origin, the first connection of each
    /// side on the cell next to the host on that side, every further
    /// connection of an already used side auto placed (in input order).
    /// Duplicate keys and the host's own key are ignored.
    ///
    /// Takes `host` in addition to the contract's signature: the result
    /// must contain the host (I3) and the sides alone do not name it.
    pub fn from_legacy_sides(host: &str, sides: &[(String, Position)]) -> Arrangement {
        let mut out = Arrangement::new(host);
        let mut used: Vec<Position> = Vec::new();
        let mut later: Vec<&str> = Vec::new();
        for (key, side) in sides {
            if key == host || out.contains(key) || later.contains(&key.as_str()) {
                continue;
            }
            if used.contains(side) {
                later.push(key);
            } else {
                used.push(*side);
                out.cells.insert(key.clone(), Cell::ORIGIN.step(*side));
            }
        }
        for key in later {
            out = out.insert(host, key);
        }
        debug_assert!(out.is_valid(host), "from_legacy_sides broke I1–I3");
        out
    }

    fn cell_set(&self) -> HashSet<Cell> {
        self.cells.values().copied().collect()
    }

    fn others(&self, mover: &str) -> HashSet<Cell> {
        self.cells
            .iter()
            .filter(|(k, _)| k.as_str() != mover)
            .map(|(_, c)| *c)
            .collect()
    }

    fn by_cell(&self) -> HashMap<Cell, &str> {
        let mut out = HashMap::new();
        for (k, c) in &self.cells {
            out.entry(*c).or_insert(k.as_str());
        }
        out
    }
}

fn component_of(all: &HashSet<Cell>, start: Cell) -> HashSet<Cell> {
    let mut seen = HashSet::from([start]);
    let mut queue = VecDeque::from([start]);
    while let Some(c) = queue.pop_front() {
        for n in c.neighbors() {
            if all.contains(&n) && seen.insert(n) {
                queue.push_back(n);
            }
        }
    }
    seen
}

fn components(cells: &HashSet<Cell>) -> Vec<HashSet<Cell>> {
    let mut left = cells.clone();
    let mut out = Vec::new();
    // Deterministic start order is not required: pieces are sorted later.
    while let Some(start) = left.iter().next().copied() {
        let piece = component_of(&left, start);
        for c in &piece {
            left.remove(c);
        }
        out.push(piece);
    }
    out
}

/// Number of cells of `cells` in a row starting at `start` towards `dir`
/// (0 when `start` itself is not in `cells`).
fn run_len(cells: &HashSet<Cell>, start: Cell, dir: Position) -> usize {
    let mut n = 0;
    let mut c = start;
    while cells.contains(&c) {
        n += 1;
        c = c.step(dir);
    }
    n
}

/// Every insertion point between two side-by-side cells of `others`
/// (contracts 1.3.2 "插入"): the midpoint of their shared edge, the landing
/// cell with the side that makes room, and 0 for a left/right pair or 1
/// for a top/bottom pair. For the pair `a`, `b = a + d` (`d` right or
/// down) the side with fewer computers in a row makes room; on a tie the
/// right (or lower) side does. Yielded in `(y, x)` order of `a`.
fn insertion_points(others: &HashSet<Cell>) -> Vec<((f64, f64), DropTarget, u8)> {
    let mut cells: Vec<Cell> = others.iter().copied().collect();
    cells.sort_by_key(|c| c.yx());
    let mut out = Vec::new();
    for a in cells {
        for (d, orientation) in [(Position::Right, 0), (Position::Bottom, 1)] {
            let b = a.step(d);
            if !others.contains(&b) {
                continue;
            }
            let point = match d {
                Position::Right => (f64::from(b.x), f64::from(a.y) + 0.5),
                _ => (f64::from(a.x) + 0.5, f64::from(b.y)),
            };
            let n_plus = run_len(others, b, d);
            let n_minus = run_len(others, a, d.opposite());
            let target = if n_plus <= n_minus {
                DropTarget {
                    cell: b,
                    push: Some(d),
                }
            } else {
                DropTarget {
                    cell: a,
                    push: Some(d.opposite()),
                }
            };
            // Both `a` and `b` are others, so the cell behind the landing
            // cell (against `push`) is the other one of the pair.
            debug_assert!(target.push.is_some_and(|push| {
                others.contains(&target.cell) && [a, b].contains(&target.cell.step(push.opposite()))
            }));
            out.push((point, target, orientation));
        }
    }
    out
}

/// An insertion landing on `cell` and pushing towards `push` needs another
/// computer on `cell` and on the cell behind it (against `push`), and
/// `cell` must not be the mover's own cell `own`.
fn insertion_is_legal(others: &HashSet<Cell>, own: Cell, cell: Cell, push: Position) -> bool {
    cell != own && others.contains(&cell) && others.contains(&cell.step(push.opposite()))
}

/// The empty cells directly next to a cell of `occupied`, in `(y, x)`
/// order.
fn free_cells(occupied: &HashSet<Cell>) -> Vec<Cell> {
    let free: BTreeSet<(i32, i32)> = occupied
        .iter()
        .flat_map(|c| c.neighbors())
        .filter(|c| !occupied.contains(c))
        .map(|c| c.yx())
        .collect();
    free.into_iter().map(|(y, x)| Cell::new(x, y)).collect()
}

/// Whether a computer from outside the arrangement can land as `target`
/// says (feature 013, contracts 1.2): with `push`, on a computer's cell
/// with another computer right behind it (against `push`); without, on an
/// empty cell next to a computer.
fn entry_is_legal(occupied: &HashSet<Cell>, target: DropTarget) -> bool {
    match target.push {
        Some(push) => {
            occupied.contains(&target.cell) && occupied.contains(&target.cell.step(push.opposite()))
        }
        // Looked up from the occupied side: `target.cell` may come straight
        // from a request, and stepping off an extreme cell would overflow.
        None => {
            !occupied.contains(&target.cell)
                && occupied
                    .iter()
                    .any(|c| c.neighbors().contains(&target.cell))
        }
    }
}

fn is_connected(cells: &HashSet<Cell>) -> bool {
    match cells.iter().next() {
        None => true,
        Some(start) => component_of(cells, *start).len() == cells.len(),
    }
}

/// First shift for `piece` in the order of contracts 1.3.2 step 2 that
/// overlaps neither `anchored` nor `pending` and touches `anchored`.
///
/// The search is exhaustive: a shift longer than the summed spans of
/// `anchored ∪ piece` (plus 2) can never touch `anchored`, so stopping
/// there changes no result. `None` means no such shift exists at all.
fn find_shift(
    piece: &HashSet<Cell>,
    anchored: &HashSet<Cell>,
    pending: &HashSet<Cell>,
) -> Option<(i32, i32)> {
    let (min_x, max_x, min_y, max_y) = piece.iter().chain(anchored.iter()).fold(
        (i32::MAX, i32::MIN, i32::MAX, i32::MIN),
        |(a, b, c, d), cell| (a.min(cell.x), b.max(cell.x), c.min(cell.y), d.max(cell.y)),
    );
    if piece.is_empty() || anchored.is_empty() {
        return None;
    }
    let max_r = i64::from(max_x) - i64::from(min_x) + i64::from(max_y) - i64::from(min_y) + 2;
    let max_r = i32::try_from(max_r).unwrap_or(i32::MAX);
    let fits = |dx: i32, dy: i32| {
        let mut touches = false;
        for c in piece {
            let s = c.shifted(dx, dy);
            if anchored.contains(&s) || pending.contains(&s) {
                return false;
            }
            touches = touches || s.neighbors().iter().any(|n| anchored.contains(n));
        }
        touches
    };
    for r in 0..=max_r {
        for dx in -r..=r {
            let rem = r - dx.abs();
            if fits(dx, rem) {
                return Some((dx, rem));
            }
            if rem != 0 && fits(dx, -rem) {
                return Some((dx, -rem));
            }
        }
    }
    None
}

/// Last resort when no translation of a whole piece fits (not reachable
/// by any case known to the tests): place its cells one by one, in
/// `(y, x)` order, on the empty cell next to the anchored piece that comes
/// first in `(y, x)` order. Keeps I1 and I2; gives up on the shape.
fn attach_one_by_one(
    piece: &HashSet<Cell>,
    anchored: &HashSet<Cell>,
    pending: &HashSet<Cell>,
) -> HashMap<Cell, Cell> {
    if cfg!(test) {
        panic!("heal found no translation for a piece");
    }
    let mut anchored = anchored.clone();
    let mut order: Vec<Cell> = piece.iter().copied().collect();
    order.sort_by_key(|c| c.yx());
    let mut out = HashMap::new();
    for from in order {
        let to = anchored
            .iter()
            .flat_map(|c| c.neighbors())
            .filter(|n| !anchored.contains(n) && !pending.contains(n))
            .min_by_key(|n| n.yx());
        let to = to.unwrap_or(from);
        anchored.insert(to);
        out.insert(from, to);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use Position::*;

    const HOST: &str = "sample-host";

    fn arr(cells: &[(&str, i32, i32)]) -> Arrangement {
        cells
            .iter()
            .map(|(k, x, y)| ((*k).to_owned(), Cell::new(*x, *y)))
            .collect()
    }

    fn c(x: i32, y: i32) -> Cell {
        Cell::new(x, y)
    }

    /// Only the host, then `n` computers inserted one after another.
    fn grown(n: usize) -> Arrangement {
        let mut a = Arrangement::new(HOST);
        for i in 0..n {
            a = a.insert(HOST, &format!("sample-{i:03}"));
        }
        a
    }

    // ---- auto placement (contracts 1.3.1) ----

    #[test]
    fn auto_place_fills_first_two_rings_in_order() {
        let expected = [
            // ring 1
            (1, 0),
            (-1, 0),
            (0, 1),
            (0, -1),
            (1, 1),
            (1, -1),
            (-1, 1),
            (-1, -1),
            // ring 2
            (2, 0),
            (-2, 0),
            (0, 2),
            (0, -2),
            (2, 1),
            (2, -1),
            (-2, 1),
            (-2, -1),
            (1, 2),
            (1, -2),
            (-1, 2),
            (-1, -2),
            (2, 2),
            (2, -2),
            (-2, 2),
            (-2, -2),
        ];
        let mut a = Arrangement::new(HOST);
        for (i, (x, y)) in expected.iter().enumerate() {
            let key = format!("sample-{i:02}");
            assert_eq!(a.auto_place(), c(*x, *y), "computer {}", i + 1);
            a = a.insert(HOST, &key);
            assert_eq!(a.get(&key), Some(c(*x, *y)));
            assert!(a.is_valid(HOST));
        }
    }

    #[test]
    fn auto_place_prefers_inner_ring_over_extending_a_row() {
        let a = arr(&[(HOST, 0, 0), ("sample-b", 1, 0), ("sample-c", 2, 0)]);
        assert_eq!(a.auto_place(), c(-1, 0));
    }

    #[test]
    fn auto_place_follows_the_host_after_it_was_dragged_away() {
        // host – B – C in a row; drag the host to the right of C.
        let a = arr(&[(HOST, 0, 0), ("sample-b", 1, 0), ("sample-c", 2, 0)]);
        let (a, kind) = a.apply_drop(HOST, HOST, c(3, 0));
        assert_eq!(kind, DropKind::Move);
        assert_eq!(
            a,
            arr(&[(HOST, 0, 0), ("sample-b", -2, 0), ("sample-c", -1, 0)])
        );
        // Rings are counted around the host's new place.
        let a = a.insert(HOST, "sample-d");
        assert_eq!(a.get("sample-d"), Some(c(1, 0)));
        let a = a.insert(HOST, "sample-e");
        assert_eq!(a.get("sample-e"), Some(c(0, 1)));
    }

    #[test]
    fn many_inserts_stay_valid_without_a_radius_limit() {
        for n in [30, 100] {
            let a = grown(n);
            assert_eq!(a.len(), n + 1);
            assert!(a.is_valid(HOST), "{n} computers");
        }
        // 100 computers reach ring 5 (ring 4 holds only 81 cells).
        let a = grown(100);
        assert!(a.iter().any(|(_, c)| c.x.abs().max(c.y.abs()) == 5));
    }

    #[test]
    fn insert_existing_key_is_a_no_op() {
        let a = grown(3);
        assert_eq!(a.insert(HOST, "sample-001"), a);
        assert_eq!(a.insert(HOST, HOST), a);
    }

    #[test]
    fn insert_at_returns_to_the_old_cell_or_falls_back() {
        let a = arr(&[(HOST, 0, 0), ("sample-b", 1, 0)]);
        // Free and next to someone: back to its old cell.
        let back = a.insert_at(HOST, "sample-c", c(1, 1));
        assert_eq!(back.get("sample-c"), Some(c(1, 1)));
        // Taken: auto placement.
        let taken = a.insert_at(HOST, "sample-c", c(1, 0));
        assert_eq!(taken.get("sample-c"), Some(c(-1, 0)));
        // No longer next to anybody: auto placement.
        let lonely = a.insert_at(HOST, "sample-c", c(5, 5));
        assert_eq!(lonely.get("sample-c"), Some(c(-1, 0)));
        // Already present: unchanged.
        assert_eq!(back.insert_at(HOST, "sample-c", c(-1, 0)), back);
        for x in [back, taken, lonely] {
            assert!(x.is_valid(HOST));
        }
    }

    // ---- dragging (contracts 1.3.2) ----

    #[test]
    fn drop_candidates_ignore_the_mover_as_a_neighbour() {
        let a = arr(&[(HOST, 0, 0), ("sample-b", 1, 0)]);
        assert_eq!(
            a.drop_candidates("sample-b"),
            vec![c(0, -1), c(-1, 0), c(0, 0), c(1, 0), c(0, 1)]
        );
        assert!(a.drop_candidates("sample-unknown").is_empty());
    }

    #[test]
    fn drop_on_another_computer_swaps_without_healing() {
        // host – B – C with D under C. Swapping B and D would split the
        // row if healing ran on the old cells; a swap keeps the cells.
        let a = arr(&[
            (HOST, 0, 0),
            ("sample-b", 1, 0),
            ("sample-c", 2, 0),
            ("sample-d", 2, 1),
        ]);
        let (out, kind) = a.apply_drop(HOST, "sample-b", c(2, 1));
        assert_eq!(kind, DropKind::Swap("sample-d".into()));
        assert_eq!(
            out,
            arr(&[
                (HOST, 0, 0),
                ("sample-b", 2, 1),
                ("sample-c", 2, 0),
                ("sample-d", 1, 0),
            ])
        );
    }

    #[test]
    fn swap_with_the_host_renormalises() {
        let a = arr(&[(HOST, 0, 0), ("sample-b", 1, 0), ("sample-c", 2, 0)]);
        let (out, kind) = a.apply_drop(HOST, "sample-b", c(0, 0));
        assert_eq!(kind, DropKind::Swap(HOST.into()));
        assert_eq!(
            out,
            arr(&[(HOST, 0, 0), ("sample-b", -1, 0), ("sample-c", 1, 0)])
        );
    }

    #[test]
    fn drop_on_an_adjacent_empty_cell_moves() {
        let a = arr(&[(HOST, 0, 0), ("sample-b", 1, 0)]);
        let (out, kind) = a.apply_drop(HOST, "sample-b", c(-1, 0));
        assert_eq!(kind, DropKind::Move);
        assert_eq!(out, arr(&[(HOST, 0, 0), ("sample-b", -1, 0)]));
        let (out, _) = a.apply_drop(HOST, "sample-b", c(0, -1));
        assert_eq!(out, arr(&[(HOST, 0, 0), ("sample-b", 0, -1)]));
    }

    #[test]
    fn drop_in_place_changes_nothing() {
        let a = grown(5);
        for (key, cell) in a.iter() {
            assert_eq!(a.apply_drop(HOST, key, cell), (a.clone(), DropKind::Stay));
        }
    }

    #[test]
    fn pick_target_uses_cell_centres() {
        let a = arr(&[(HOST, 0, 0), ("sample-b", 1, 0)]);
        assert_eq!(a.pick_target("sample-b", c(1, 0).center()), c(1, 0));
        assert_eq!(a.pick_target("sample-b", (0.5, 1.5)), c(0, 1));
        // Slightly off-centre still lands on the cell it is over.
        assert_eq!(a.pick_target("sample-b", (0.9, 1.9)), c(0, 1));
    }

    #[test]
    fn pick_target_snaps_far_blank_space_to_the_nearest_candidate() {
        let a = arr(&[(HOST, 0, 0), ("sample-b", 1, 0)]);
        assert_eq!(a.pick_target("sample-b", (-10.5, 0.5)), c(-1, 0));
        assert_eq!(a.pick_target("sample-b", (0.5, -20.0)), c(0, -1));
        assert_eq!(a.pick_target("sample-b", (0.5, 30.0)), c(0, 1));
    }

    #[test]
    fn pick_target_ties_prefer_own_cell_then_swap_then_y_x() {
        let a = arr(&[(HOST, 0, 0), ("sample-b", 1, 0)]);
        // Exactly between B's own cell and the host's: own cell.
        assert_eq!(a.pick_target("sample-b", (1.0, 0.5)), c(1, 0));
        // Exactly between the host (swap) and the empty (0, 1): swap.
        let three = arr(&[(HOST, 0, 0), ("sample-b", 1, 0), ("sample-c", 2, 0)]);
        assert_eq!(three.pick_target("sample-c", (0.5, 1.0)), c(0, 0));
        // Two empty cells at the same distance: smaller (y, x) first.
        assert_eq!(a.pick_target("sample-b", (-0.5, -0.5)), c(0, -1));
        // NaN never panics; it stays put.
        assert_eq!(a.pick_target("sample-b", (f64::NAN, 0.5)), c(1, 0));
    }

    #[test]
    fn invalid_drop_cell_reuses_pick_target_with_its_centre() {
        let a = arr(&[(HOST, 0, 0), ("sample-b", 1, 0), ("sample-c", 0, 1)]);
        assert!(!a.drop_candidates("sample-c").contains(&c(3, 3)));
        let expected = a.pick_target("sample-c", c(3, 3).center());
        assert_eq!(expected, c(1, 1));
        let (out, kind) = a.apply_drop(HOST, "sample-c", c(3, 3));
        assert_eq!(kind, DropKind::Move);
        assert_eq!(out, a.apply_drop(HOST, "sample-c", c(1, 1)).0);
        assert_eq!(out.get("sample-c"), Some(c(1, 1)));
    }

    // ---- inserting between two computers (contracts 1.3.2 "插入") ----

    /// Contracts 1.3.2: the host A, B and C in a row, D under B.
    fn three_over_one() -> Arrangement {
        arr(&[
            (HOST, 0, 0),
            ("sample-b", 1, 0),
            ("sample-c", 2, 0),
            ("sample-d", 1, 1),
        ])
    }

    fn insert_at(cell: Cell, push: Position) -> DropTarget {
        DropTarget {
            cell,
            push: Some(push),
        }
    }

    #[test]
    fn contract_example_between_the_host_and_b() {
        let a = three_over_one();
        let target = a.pick_drop("sample-d", (1.0, 0.5));
        // n⁺ = 2 (B, C), n⁻ = 1 (A): the left side makes room.
        assert_eq!(target, insert_at(c(0, 0), Left));
        let (out, kind) = a.apply_target(HOST, "sample-d", target);
        assert_eq!(kind, DropKind::Insert);
        assert_eq!(
            out,
            arr(&[
                (HOST, 0, 0),
                ("sample-d", 1, 0),
                ("sample-b", 2, 0),
                ("sample-c", 3, 0),
            ])
        );
    }

    #[test]
    fn contract_example_between_b_and_c() {
        let a = three_over_one();
        let target = a.pick_drop("sample-d", (2.0, 0.5));
        // n⁺ = 1 (C), n⁻ = 2 (B, A): the right side makes room.
        assert_eq!(target, insert_at(c(2, 0), Right));
        let (out, kind) = a.apply_target(HOST, "sample-d", target);
        assert_eq!(kind, DropKind::Insert);
        assert_eq!(
            out,
            arr(&[
                (HOST, 0, 0),
                ("sample-b", 1, 0),
                ("sample-d", 2, 0),
                ("sample-c", 3, 0),
            ])
        );
    }

    #[test]
    fn contract_example_on_the_middle_of_b_still_swaps() {
        let a = three_over_one();
        let target = a.pick_drop("sample-d", (1.5, 0.5));
        assert_eq!(target, DropTarget::cell(c(1, 0)));
        let (out, kind) = a.apply_target(HOST, "sample-d", target);
        assert_eq!(kind, DropKind::Swap("sample-b".into()));
        assert_eq!(out, a.apply_drop(HOST, "sample-d", c(1, 0)).0);
        // The middle half of B swaps, the outer quarters insert.
        assert_eq!(
            a.pick_drop("sample-d", (1.3, 0.5)),
            DropTarget::cell(c(1, 0))
        );
        assert_eq!(
            a.pick_drop("sample-d", (1.7, 0.5)),
            DropTarget::cell(c(1, 0))
        );
        assert_eq!(
            a.pick_drop("sample-d", (1.2, 0.5)),
            insert_at(c(0, 0), Left)
        );
        assert_eq!(
            a.pick_drop("sample-d", (1.8, 0.5)),
            insert_at(c(2, 0), Right)
        );
    }

    #[test]
    fn insert_between_two_computers_above_each_other() {
        // A column host, B, C with D right of the host.
        let a = arr(&[
            (HOST, 0, 0),
            ("sample-b", 0, 1),
            ("sample-c", 0, 2),
            ("sample-d", 1, 0),
        ]);
        // Between B and C: n⁺ = 1 (C), n⁻ = 2 (B, A) → the lower side.
        let target = a.pick_drop("sample-d", (0.5, 2.0));
        assert_eq!(target, insert_at(c(0, 2), Bottom));
        let (out, kind) = a.apply_target(HOST, "sample-d", target);
        assert_eq!(kind, DropKind::Insert);
        assert_eq!(
            out,
            arr(&[
                (HOST, 0, 0),
                ("sample-b", 0, 1),
                ("sample-d", 0, 2),
                ("sample-c", 0, 3),
            ])
        );
        // Between the host and B: n⁺ = 2, n⁻ = 1 → the upper side moves up.
        let target = a.pick_drop("sample-d", (0.5, 1.0));
        assert_eq!(target, insert_at(c(0, 0), Top));
        let (out, _) = a.apply_target(HOST, "sample-d", target);
        assert_eq!(
            out,
            arr(&[
                (HOST, 0, 0),
                ("sample-d", 0, 1),
                ("sample-b", 0, 2),
                ("sample-c", 0, 3),
            ])
        );
    }

    #[test]
    fn insert_between_two_computers_above_each_other_boundaries() {
        // Same column as above: the middle half of B swaps, the outer
        // quarters insert above or below it.
        let a = arr(&[
            (HOST, 0, 0),
            ("sample-b", 0, 1),
            ("sample-c", 0, 2),
            ("sample-d", 1, 0),
        ]);
        let swap = DropTarget::cell(c(0, 1));
        assert_eq!(a.pick_drop("sample-d", (0.5, 1.3)), swap);
        assert_eq!(a.pick_drop("sample-d", (0.5, 1.7)), swap);
        assert_eq!(a.pick_drop("sample-d", (0.5, 1.2)), insert_at(c(0, 0), Top));
        assert_eq!(
            a.pick_drop("sample-d", (0.5, 1.8)),
            insert_at(c(0, 2), Bottom)
        );
    }

    #[test]
    fn insertion_heals_around_the_mover_not_the_host() {
        // Lifting B out leaves the host alone; the mover's piece (M, B, C,
        // D) is the anchor, so the host is pulled over to it. With the host
        // as anchor the other four would move instead.
        let a = arr(&[
            (HOST, 0, 0),
            ("sample-b", 0, 1),
            ("sample-m", 1, 1),
            ("sample-c", 2, 1),
            ("sample-d", 2, 0),
        ]);
        let (out, kind) = a.apply_target(HOST, "sample-b", insert_at(c(2, 1), Bottom));
        assert_eq!(kind, DropKind::Insert);
        assert_eq!(
            out,
            arr(&[
                (HOST, 0, 0),
                ("sample-b", 2, 0),
                ("sample-c", 2, 1),
                ("sample-d", 2, -1),
                ("sample-m", 1, 0),
            ])
        );
    }

    #[test]
    fn insert_within_the_movers_own_row() {
        let row = arr(&[
            (HOST, 0, 0),
            ("sample-b", 1, 0),
            ("sample-c", 2, 0),
            ("sample-d", 3, 0),
        ]);
        // D between A and B: D's old cell counts as empty, so n⁺ = 2
        // (B, C) and n⁻ = 1 → A D B C.
        let target = row.pick_drop("sample-d", (1.0, 0.5));
        assert_eq!(target, insert_at(c(0, 0), Left));
        let (out, kind) = row.apply_target(HOST, "sample-d", target);
        assert_eq!(kind, DropKind::Insert);
        assert_eq!(
            out,
            arr(&[
                (HOST, 0, 0),
                ("sample-d", 1, 0),
                ("sample-b", 2, 0),
                ("sample-c", 3, 0),
            ])
        );
        // The middle one, B, between C and D: n⁺ = 1, n⁻ = 1 (B's cell is
        // empty) → the right side makes room; the host is healed back.
        let target = row.pick_drop("sample-b", (3.0, 0.5));
        assert_eq!(target, insert_at(c(3, 0), Right));
        let (out, kind) = row.apply_target(HOST, "sample-b", target);
        assert_eq!(kind, DropKind::Insert);
        assert_eq!(
            out,
            arr(&[
                (HOST, 0, 0),
                ("sample-c", 1, 0),
                ("sample-b", 2, 0),
                ("sample-d", 3, 0),
            ])
        );
        // No insertion point across B's own (now empty) cell: between A and
        // B's own cell the own cell wins.
        assert_eq!(
            row.pick_drop("sample-b", (1.0, 0.5)),
            DropTarget::cell(c(1, 0))
        );
    }

    #[test]
    fn insert_ties_follow_own_swap_insert_empty() {
        // Own cell, a swap and an insertion at the same distance: own.
        let a = arr(&[(HOST, 0, 0), ("sample-b", 1, 0), ("sample-m", 0, 1)]);
        assert_eq!(
            a.pick_drop("sample-m", (0.75, 1.0)),
            DropTarget::cell(c(0, 1))
        );
        // A swap and an insertion: swap.
        let b = three_over_one();
        assert_eq!(
            b.pick_drop("sample-d", (1.25, 0.5)),
            DropTarget::cell(c(1, 0))
        );
        // An insertion and two empty cells: insertion.
        let m = arr(&[(HOST, 0, 0), ("sample-b", 1, 0), ("sample-m", -1, 0)]);
        assert_eq!(
            m.pick_drop("sample-m", (1.0, 1.125)),
            insert_at(c(1, 0), Right)
        );
        // Four insertions around a corner: smallest (y, x) landing cell.
        let block = arr(&[
            (HOST, 0, 0),
            ("sample-b", 1, 0),
            ("sample-c", 0, 1),
            ("sample-e", 1, 1),
            ("sample-m", 2, 0),
        ]);
        assert_eq!(
            block.pick_drop("sample-m", (1.0, 1.0)),
            insert_at(c(1, 0), Right)
        );
        // Two insertions landing on the same cell E: left/right first.
        assert_eq!(
            block.pick_drop("sample-m", (1.125, 1.125)),
            insert_at(c(1, 1), Right)
        );
    }

    #[test]
    fn illegal_push_falls_back_to_the_cell() {
        let a = three_over_one();
        let d = "sample-d";
        // Nobody behind C against Left: a plain swap with C.
        let (out, kind) = a.apply_target(HOST, d, insert_at(c(2, 0), Left));
        assert_eq!(
            (out, kind),
            a.apply_drop(HOST, d, c(2, 0)),
            "behind the cell is empty"
        );
        // Landing cell empty: a plain move.
        let (out, kind) = a.apply_target(HOST, d, insert_at(c(-1, 0), Left));
        assert_eq!(kind, DropKind::Move);
        assert_eq!(out, a.apply_drop(HOST, d, c(-1, 0)).0);
        // Landing on its own cell: nothing happens.
        assert_eq!(
            a.apply_target(HOST, d, insert_at(c(1, 1), Bottom)),
            (a.clone(), DropKind::Stay)
        );
        // The cell behind B against Top is D's own: not an insertion either.
        assert_eq!(
            a.apply_target(HOST, d, insert_at(c(1, 0), Top)),
            a.apply_drop(HOST, d, c(1, 0))
        );
        // Far away and not a candidate: same as apply_drop.
        assert_eq!(
            a.apply_target(HOST, d, insert_at(c(9, 9), Right)),
            a.apply_drop(HOST, d, c(9, 9))
        );
        // Without push it is apply_drop.
        for cell in a.drop_candidates(d) {
            assert_eq!(
                a.apply_target(HOST, d, DropTarget::cell(cell)),
                a.apply_drop(HOST, d, cell)
            );
        }
    }

    #[test]
    fn the_host_can_be_inserted_too() {
        let a = three_over_one();
        // The host between B and C: n⁺ = 1, n⁻ = 1 (the host's cell is
        // empty) → C makes room to the right.
        let target = a.pick_drop(HOST, (2.0, 0.5));
        assert_eq!(target, insert_at(c(2, 0), Right));
        let (out, kind) = a.apply_target(HOST, HOST, target);
        assert_eq!(kind, DropKind::Insert);
        assert_eq!(
            out,
            arr(&[
                (HOST, 0, 0),
                ("sample-b", -1, 0),
                ("sample-c", 1, 0),
                ("sample-d", -1, 1),
            ])
        );
    }

    #[test]
    fn unknown_mover_never_inserts() {
        let a = three_over_one();
        assert_eq!(
            a.pick_drop("sample-unknown", (1.0, 0.5)),
            DropTarget::cell(c(1, 0))
        );
        assert_eq!(
            a.pick_drop("sample-unknown", (-0.25, 2.75)),
            DropTarget::cell(c(-1, 2))
        );
        assert_eq!(
            a.apply_target(HOST, "sample-unknown", insert_at(c(0, 0), Left)),
            (a.clone(), DropKind::Stay)
        );
        // NaN never panics; it stays put.
        assert_eq!(
            a.pick_drop("sample-d", (f64::NAN, 0.5)),
            DropTarget::cell(c(1, 1))
        );
    }

    #[test]
    fn drop_target_serde() {
        let t = insert_at(c(2, -1), Right);
        let json = serde_json::to_string(&t).unwrap();
        assert_eq!(json, r#"{"cell":{"x":2,"y":-1},"push":"right"}"#);
        assert_eq!(serde_json::from_str::<DropTarget>(&json).unwrap(), t);
    }

    // ---- healing ----

    #[test]
    fn taking_the_middle_of_a_row_pulls_the_tail_to_the_host() {
        let a = arr(&[(HOST, 0, 0), ("sample-b", 1, 0), ("sample-c", 2, 0)]);
        let (out, kind) = a.apply_drop(HOST, "sample-b", c(0, 1));
        assert_eq!(kind, DropKind::Move);
        assert_eq!(
            out,
            arr(&[(HOST, 0, 0), ("sample-b", 0, 1), ("sample-c", 1, 0)])
        );
    }

    #[test]
    fn dropping_next_to_the_cut_off_computer_matches_the_preview() {
        // host – B – C; drop B to the right of C. C is cut off from the
        // host, but the mover's piece (B, C) is the anchor and stays; the
        // host is pulled over instead, so B ends up right of C exactly as
        // the dashed preview showed.
        let a = arr(&[(HOST, 0, 0), ("sample-b", 1, 0), ("sample-c", 2, 0)]);
        let (out, kind) = a.apply_drop(HOST, "sample-b", c(3, 0));
        assert_eq!(kind, DropKind::Move);
        assert_eq!(out.neighbor("sample-c", Right), Some("sample-b"));
        assert_eq!(
            out,
            arr(&[(HOST, 0, 0), ("sample-b", 2, 0), ("sample-c", 1, 0)])
        );
        // Same below C.
        let (out, _) = a.apply_drop(HOST, "sample-b", c(2, 1));
        assert_eq!(out.neighbor("sample-c", Bottom), Some("sample-b"));
        assert!(out.is_valid(HOST));
    }

    fn cross() -> Vec<(&'static str, i32, i32)> {
        // M sits in the middle of four arms: the host, P, the two-cell
        // arm Q–Q2 and R.
        vec![
            (HOST, 0, 0),
            ("sample-m", 1, 0),
            ("sample-p", 2, 0),
            ("sample-q", 1, 1),
            ("sample-q2", 1, 2),
            ("sample-r", 1, -1),
        ]
    }

    #[test]
    fn cutting_off_three_pieces_has_a_unique_result() {
        let expected = arr(&[
            (HOST, 0, 0),
            ("sample-m", -1, 0),
            ("sample-p", 1, 0),
            ("sample-q", 0, 1),
            ("sample-q2", 0, 2),
            ("sample-r", 1, -1),
        ]);
        let mut cells = cross();
        for _ in 0..cells.len() {
            // Construction order must not matter.
            cells.rotate_left(1);
            let (out, kind) = arr(&cells).apply_drop(HOST, "sample-m", c(-1, 0));
            assert_eq!(kind, DropKind::Move);
            assert_eq!(out, expected);
        }
    }

    #[test]
    fn a_later_piece_can_touch_an_earlier_one_without_moving() {
        // In the cross above, Q–Q2 (largest) is attached first, then P
        // (key "sample-p" < "sample-r") lands on (1, 0), which already
        // touches R at (1, -1): R keeps its place (shift 0).
        let mut a = arr(&cross());
        a.cells.insert("sample-m".into(), c(-1, 0));
        a.heal("sample-m");
        assert_eq!(a.get("sample-r"), Some(c(1, -1)));
        assert_eq!(a.get("sample-p"), Some(c(1, 0)));
        assert!(a.is_valid(HOST));
    }

    #[test]
    fn heal_tries_shifts_in_the_documented_order() {
        // A lone piece two cells away: (dx, dy) = (-1, 0) is tried before
        // (0, ±1) and (1, 0) at length 1, and (-2, 0) at length 2.
        let mut a = arr(&[(HOST, 0, 0), ("sample-b", 2, 0)]);
        a.heal(HOST);
        assert_eq!(a, arr(&[(HOST, 0, 0), ("sample-b", 1, 0)]));
        // Nothing fits at lengths 1 and 2; at length 3 the order is
        // dx = -3, then dx = -2 with dy = +1 → (0, -1) touches the host.
        let mut a = arr(&[(HOST, 0, 0), ("sample-b", 2, -2)]);
        a.heal(HOST);
        assert_eq!(a, arr(&[(HOST, 0, 0), ("sample-b", 0, -1)]));
        // Unknown anchor: nothing happens.
        let mut a = arr(&[(HOST, 0, 0), ("sample-b", 5, 5)]);
        a.heal("sample-unknown");
        assert_eq!(a.get("sample-b"), Some(c(5, 5)));
    }

    #[test]
    fn remove_heals_around_the_host_and_refuses_the_host() {
        let a = arr(&[(HOST, 0, 0), ("sample-b", 1, 0), ("sample-c", 2, 0)]);
        let out = a.remove(HOST, "sample-b").unwrap();
        assert_eq!(out, arr(&[(HOST, 0, 0), ("sample-c", 1, 0)]));
        assert_eq!(a.remove(HOST, HOST), Err(ArrangeError::RemoveHost));
        assert_eq!(a.remove(HOST, "sample-unknown").unwrap(), a);
    }

    // ---- arrow keys (contracts 1.3.2, US7) ----

    #[test]
    fn step_onto_a_computer_swaps() {
        let a = arr(&[(HOST, 0, 0), ("sample-b", 1, 0), ("sample-c", -1, 0)]);
        let out = a.apply_step(HOST, "sample-b", Left).unwrap();
        assert_eq!(
            out,
            arr(&[(HOST, 0, 0), ("sample-b", -1, 0), ("sample-c", -2, 0)])
        );
    }

    #[test]
    fn step_onto_a_free_candidate_moves() {
        let a = arr(&[(HOST, 0, 0), ("sample-b", 1, 0), ("sample-c", 0, 1)]);
        let out = a.apply_step(HOST, "sample-b", Bottom).unwrap();
        assert_eq!(out.get("sample-b"), Some(c(1, 1)));
        assert!(out.is_valid(HOST));
    }

    #[test]
    fn step_from_the_right_to_the_top_with_the_keyboard_only() {
        let a = arr(&[(HOST, 0, 0), ("sample-b", 1, 0)]);
        // Up: (1, -1) touches nobody; the only free cell above is (0, -1).
        let up = a.apply_step(HOST, "sample-b", Top).unwrap();
        assert_eq!(up, arr(&[(HOST, 0, 0), ("sample-b", 0, -1)]));
        // Right: (1, -1) still touches nobody; back to (1, 0).
        let right = up.apply_step(HOST, "sample-b", Right).unwrap();
        assert_eq!(right, a);
        // Up again from (0, -1): nothing above row -1.
        assert_eq!(up.apply_step(HOST, "sample-b", Top), None);
    }

    #[test]
    fn step_moves_to_the_nearest_farther_free_cell() {
        // host – B – C in a row, E under C.
        let a = arr(&[
            (HOST, 0, 0),
            ("sample-b", 1, 0),
            ("sample-c", 2, 0),
            ("sample-e", 2, 1),
        ]);
        // C up: (2, -1) touches only C itself, so it is not a candidate.
        // Free candidates above row 0: (0, -1) at distance 2, (1, -1) at
        // distance 1 from the target cell → (1, -1). E, cut off from the
        // others, is healed back next to B.
        let out = a.apply_step(HOST, "sample-c", Top).unwrap();
        assert_eq!(
            out,
            arr(&[
                (HOST, 0, 0),
                ("sample-b", 1, 0),
                ("sample-c", 1, -1),
                ("sample-e", 1, 1),
            ])
        );
        // Column host, B, C; C right: (1, 2) touches nobody. Free cells
        // right of x = 0: (1, 1) at distance 1, (1, 0) at distance 2.
        let col = arr(&[(HOST, 0, 0), ("sample-b", 0, 1), ("sample-c", 0, 2)]);
        let out = col.apply_step(HOST, "sample-c", Right).unwrap();
        assert_eq!(out.get("sample-c"), Some(c(1, 1)));
    }

    #[test]
    fn step_tie_between_two_farther_cells_takes_smaller_y_x() {
        // B left and C right of the host; the host moves down. (0, 1)
        // touches nobody but the host itself. Below row 0, (-1, 1) and
        // (1, 1) are both at distance 1 → the smaller (y, x): (-1, 1).
        // C is cut off and healed next to B; then everything is
        // normalised around the host.
        let a = arr(&[(HOST, 0, 0), ("sample-b", -1, 0), ("sample-c", 1, 0)]);
        let out = a.apply_step(HOST, HOST, Bottom).unwrap();
        assert_eq!(
            out,
            arr(&[(HOST, 0, 0), ("sample-b", 0, -1), ("sample-c", 1, -1)])
        );
    }

    #[test]
    fn step_unknown_mover_is_none() {
        let a = grown(2);
        assert_eq!(a.apply_step(HOST, "sample-unknown", Top), None);
    }

    // ---- seams, neighbours, normalisation ----

    #[test]
    fn seams_and_neighbours() {
        let a = arr(&[
            (HOST, 0, 0),
            ("sample-b", 1, 0),
            ("sample-c", 0, 1),
            ("sample-d", 1, 1),
        ]);
        // Key order, then Right before Bottom for each key.
        assert_eq!(
            a.seams(),
            vec![
                ("sample-b".to_owned(), "sample-d".to_owned(), Bottom),
                ("sample-c".to_owned(), "sample-d".to_owned(), Right),
                (HOST.to_owned(), "sample-b".to_owned(), Right),
                (HOST.to_owned(), "sample-c".to_owned(), Bottom),
            ]
        );
        assert_eq!(a.neighbor(HOST, Right), Some("sample-b"));
        assert_eq!(a.neighbor("sample-d", Left), Some("sample-c"));
        assert_eq!(a.neighbor(HOST, Left), None);
        assert_eq!(a.neighbor("sample-unknown", Left), None);
    }

    #[test]
    fn is_valid_checks_i1_to_i3() {
        assert!(arr(&[(HOST, 0, 0), ("sample-b", 1, 0)]).is_valid(HOST));
        // I1: two on one cell.
        assert!(!arr(&[(HOST, 0, 0), ("sample-b", 1, 0), ("sample-c", 1, 0)]).is_valid(HOST));
        // I2: diagonal only is not connected.
        assert!(!arr(&[(HOST, 0, 0), ("sample-b", 1, 1)]).is_valid(HOST));
        // I3: host missing or not at the origin.
        assert!(!arr(&[("sample-b", 0, 0)]).is_valid(HOST));
        assert!(!arr(&[(HOST, 1, 0), ("sample-b", 0, 0)]).is_valid(HOST));
        assert!(!Arrangement::default().is_valid(HOST));
    }

    #[test]
    fn normalize_moves_the_host_to_the_origin_and_keeps_adjacency() {
        let mut a = arr(&[(HOST, 3, -2), ("sample-b", 4, -2), ("sample-c", 3, -1)]);
        let seams = a.seams();
        a.normalize(HOST);
        assert_eq!(
            a,
            arr(&[(HOST, 0, 0), ("sample-b", 1, 0), ("sample-c", 0, 1)])
        );
        assert_eq!(a.seams(), seams);
    }

    // ---- serialisation and legacy migration ----

    #[test]
    fn serde_round_trip() {
        let a = grown(6);
        let json = serde_json::to_string(&a).unwrap();
        assert_eq!(serde_json::from_str::<Arrangement>(&json).unwrap(), a);
        let cell = c(-3, 7);
        let json = serde_json::to_string(&cell).unwrap();
        assert_eq!(json, r#"{"x":-3,"y":7}"#);
        assert_eq!(serde_json::from_str::<Cell>(&json).unwrap(), cell);
    }

    #[test]
    fn legacy_four_sides_each_get_their_cell() {
        let sides = [
            ("sample-r".to_owned(), Right),
            ("sample-l".to_owned(), Left),
            ("sample-t".to_owned(), Top),
            ("sample-b".to_owned(), Bottom),
        ];
        let a = Arrangement::from_legacy_sides(HOST, &sides);
        assert_eq!(
            a,
            arr(&[
                (HOST, 0, 0),
                ("sample-r", 1, 0),
                ("sample-l", -1, 0),
                ("sample-t", 0, -1),
                ("sample-b", 0, 1),
            ])
        );
    }

    #[test]
    fn legacy_second_entry_on_a_side_is_auto_placed() {
        let sides = [
            ("sample-b".to_owned(), Right),
            ("sample-c".to_owned(), Right),
            ("sample-d".to_owned(), Left),
        ];
        let a = Arrangement::from_legacy_sides(HOST, &sides);
        // D keeps the left side even though C comes first: the side was
        // used by no earlier connection.
        assert_eq!(
            a,
            arr(&[
                (HOST, 0, 0),
                ("sample-b", 1, 0),
                ("sample-c", 0, 1),
                ("sample-d", -1, 0),
            ])
        );
        assert!(a.is_valid(HOST));
        // The host's own key and duplicates are ignored.
        let dup = [
            (HOST.to_owned(), Left),
            ("sample-b".to_owned(), Right),
            ("sample-b".to_owned(), Top),
        ];
        assert_eq!(
            Arrangement::from_legacy_sides(HOST, &dup),
            arr(&[(HOST, 0, 0), ("sample-b", 1, 0)])
        );
    }

    // ---- property tests with a fixed-seed LCG ----

    struct Lcg(u64);

    impl Lcg {
        fn next(&mut self) -> u64 {
            self.0 = self
                .0
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            self.0 >> 33
        }

        fn below(&mut self, n: usize) -> usize {
            (self.next() % n as u64) as usize
        }

        fn range(&mut self, lo: i32, hi: i32) -> i32 {
            lo + self.below((hi - lo + 1) as usize) as i32
        }
    }

    const DIRS: [Position; 4] = [Left, Right, Top, Bottom];

    fn random_key(rng: &mut Lcg, a: &Arrangement) -> String {
        let keys: Vec<&str> = a.iter().map(|(k, _)| k).collect();
        keys[rng.below(keys.len())].to_owned()
    }

    fn bounds(a: &Arrangement) -> (i32, i32, i32, i32) {
        a.iter().fold((0, 0, 0, 0), |(x0, x1, y0, y1), (_, c)| {
            (x0.min(c.x), x1.max(c.x), y0.min(c.y), y1.max(c.y))
        })
    }

    /// Check the swap / move guarantees of one drop against its input.
    fn check_drop(a: &Arrangement, mover: &str, target: Cell, out: &Arrangement, kind: &DropKind) {
        let own = a.get(mover).unwrap();
        match kind {
            DropKind::Stay => assert_eq!(out, a),
            DropKind::Swap(other) => {
                // I5: everybody keeps a cell of the old set, up to the
                // normalising translation.
                let other_old = a.get(other).unwrap();
                let s = (
                    out.get(mover).unwrap().x - other_old.x,
                    out.get(mover).unwrap().y - other_old.y,
                );
                for (k, old) in a.iter() {
                    let want = if k == mover {
                        other_old
                    } else if k == other {
                        own
                    } else {
                        old
                    };
                    assert_eq!(out.get(k), Some(want.shifted(s.0, s.1)), "swap moved {k}");
                }
            }
            DropKind::Move => {
                // The dashed preview: the mover sits next to the same
                // neighbours, on the same sides, as at `target`.
                let m = out.get(mover).unwrap();
                for (k, old) in a.iter() {
                    if k != mover && target.neighbors().contains(&old) {
                        let o = out.get(k).unwrap();
                        assert_eq!(
                            (m.x - o.x, m.y - o.y),
                            (target.x - old.x, target.y - old.y),
                            "{mover} moved away from {k}"
                        );
                    }
                }
            }
            DropKind::Insert => panic!("apply_drop never inserts"),
        }
    }

    /// Check one `apply_target` against its input: an insertion puts the
    /// mover between the two computers it was dropped between, and the run
    /// that made room keeps its order behind the mover; everything else is
    /// what `apply_drop` guarantees.
    fn check_target(
        a: &Arrangement,
        mover: &str,
        target: DropTarget,
        out: &Arrangement,
        kind: &DropKind,
    ) {
        let own = a.get(mover).unwrap();
        let others = a.others(mover);
        let legal = target
            .push
            .is_some_and(|push| insertion_is_legal(&others, own, target.cell, push));
        if !legal {
            assert_ne!(kind, &DropKind::Insert);
            assert_eq!(
                (out.clone(), kind.clone()),
                a.apply_drop(HOST, mover, target.cell)
            );
            let picked = if a.drop_candidates(mover).contains(&target.cell) {
                target.cell
            } else {
                a.pick_target(mover, target.cell.center())
            };
            check_drop(a, mover, picked, out, kind);
            return;
        }
        assert_eq!(kind, &DropKind::Insert);
        let push = target.push.unwrap();
        let behind = a.key_at(target.cell.step(push.opposite())).unwrap();
        let mut run: Vec<&str> = Vec::new();
        let mut cell = target.cell;
        while let Some(k) = a.key_at(cell).filter(|k| *k != mover) {
            run.push(k);
            cell = cell.step(push);
        }
        assert_eq!(out.neighbor(mover, push.opposite()), Some(behind));
        let mut prev = mover;
        for k in run {
            assert_eq!(out.neighbor(prev, push), Some(k), "{k} left the run");
            prev = k;
        }
    }

    fn run_random(seed: u64, steps: usize) {
        let mut rng = Lcg(seed);
        let mut a = Arrangement::new(HOST);
        let mut next_id = 0usize;
        let mut inserts = 0usize;
        for step in 0..steps {
            let before = a.clone();
            let keys_before: Vec<String> = a.iter().map(|(k, _)| k.to_owned()).collect();
            let op = rng.below(12);
            let mut keys_may_change = false;
            match op {
                // insert (keep sizes in a range where removes matter)
                0 | 1 if a.len() < 40 => {
                    let key = format!("sample-{next_id:05}");
                    next_id += 1;
                    a = if rng.below(2) == 0 {
                        a.insert(HOST, &key)
                    } else {
                        let (x0, x1, y0, y1) = bounds(&a);
                        let cell = c(rng.range(x0 - 2, x1 + 2), rng.range(y0 - 2, y1 + 2));
                        a.insert_at(HOST, &key, cell)
                    };
                    keys_may_change = true;
                }
                // remove
                2 if a.len() > 1 => {
                    let key = random_key(&mut rng, &a);
                    if key == HOST {
                        assert_eq!(a.remove(HOST, &key), Err(ArrangeError::RemoveHost));
                    } else {
                        a = a.remove(HOST, &key).unwrap();
                        keys_may_change = true;
                    }
                }
                // drop on a candidate
                3..=5 => {
                    let mover = random_key(&mut rng, &a);
                    let cands = a.drop_candidates(&mover);
                    let target = cands[rng.below(cands.len())];
                    let (out, kind) = a.apply_drop(HOST, &mover, target);
                    check_drop(&a, &mover, target, &out, &kind);
                    a = out;
                }
                // drop anywhere (not necessarily a candidate)
                6 => {
                    let mover = random_key(&mut rng, &a);
                    let (x0, x1, y0, y1) = bounds(&a);
                    let cell = c(rng.range(x0 - 3, x1 + 3), rng.range(y0 - 3, y1 + 3));
                    let picked = if a.drop_candidates(&mover).contains(&cell) {
                        cell
                    } else {
                        a.pick_target(&mover, cell.center())
                    };
                    let (out, kind) = a.apply_drop(HOST, &mover, cell);
                    assert_eq!(
                        (out.clone(), kind.clone()),
                        a.apply_drop(HOST, &mover, picked)
                    );
                    check_drop(&a, &mover, picked, &out, &kind);
                    a = out;
                }
                // release at a random point
                7 => {
                    let mover = random_key(&mut rng, &a);
                    let (x0, x1, y0, y1) = bounds(&a);
                    let center = (
                        f64::from(rng.range((x0 - 3) * 8, (x1 + 4) * 8)) / 8.0,
                        f64::from(rng.range((y0 - 3) * 8, (y1 + 4) * 8)) / 8.0,
                    );
                    let target = a.pick_target(&mover, center);
                    assert!(a.drop_candidates(&mover).contains(&target));
                    let (out, kind) = a.apply_drop(HOST, &mover, target);
                    check_drop(&a, &mover, target, &out, &kind);
                    a = out;
                }
                // release at a random point, insertions included; points on
                // a 1/8 grid hit the insertion points exactly now and then
                10 => {
                    let mover = random_key(&mut rng, &a);
                    let (x0, x1, y0, y1) = bounds(&a);
                    let center = (
                        f64::from(rng.range((x0 - 2) * 8, (x1 + 3) * 8)) / 8.0,
                        f64::from(rng.range((y0 - 2) * 8, (y1 + 3) * 8)) / 8.0,
                    );
                    let target = a.pick_drop(&mover, center);
                    if target.push.is_none() {
                        assert_eq!(target.cell, a.pick_target(&mover, center));
                    }
                    let (out, kind) = a.apply_target(HOST, &mover, target);
                    assert_eq!(target.push.is_some(), kind == DropKind::Insert);
                    inserts += usize::from(kind == DropKind::Insert);
                    check_target(&a, &mover, target, &out, &kind);
                    a = out;
                }
                // a random (often illegal) target, as a stale or forged
                // request would send
                11 => {
                    let mover = random_key(&mut rng, &a);
                    let (x0, x1, y0, y1) = bounds(&a);
                    let cell = c(rng.range(x0 - 1, x1 + 1), rng.range(y0 - 1, y1 + 1));
                    let push = match rng.below(5) {
                        4 => None,
                        i => Some(DIRS[i]),
                    };
                    let target = DropTarget { cell, push };
                    let (out, kind) = a.apply_target(HOST, &mover, target);
                    inserts += usize::from(kind == DropKind::Insert);
                    check_target(&a, &mover, target, &out, &kind);
                    a = out;
                }
                // arrow key
                _ => {
                    let mover = random_key(&mut rng, &a);
                    let dir = DIRS[rng.below(4)];
                    if let Some(out) = a.apply_step(HOST, &mover, dir) {
                        a = out;
                    }
                }
            }
            assert!(
                a.is_valid(HOST),
                "seed {seed} step {step} op {op}: {before:?} -> {a:?}"
            );
            let keys_after: Vec<String> = a.iter().map(|(k, _)| k.to_owned()).collect();
            if !keys_may_change {
                assert_eq!(keys_before, keys_after, "seed {seed} step {step}: I4");
            }
            // Normalising a translated copy restores it and keeps seams.
            if step % 97 == 0 {
                let (dx, dy) = (rng.range(-50, 50), rng.range(-50, 50));
                let mut moved: Arrangement = a
                    .iter()
                    .map(|(k, c)| (k.to_owned(), c.shifted(dx, dy)))
                    .collect();
                let seams = moved.seams();
                moved.normalize(HOST);
                assert_eq!(moved, a);
                assert_eq!(moved.seams(), seams);
            }
        }
        assert!(inserts > 0, "seed {seed}: no insertion was exercised");
    }

    #[test]
    fn random_operations_keep_invariants_seed_1() {
        run_random(1, 10_000);
    }

    #[test]
    fn random_operations_keep_invariants_other_seeds() {
        for seed in [0x5eed, 0xdead_beef, 42] {
            run_random(seed, 3_000);
        }
    }

    #[test]
    fn random_removals_from_large_grids_stay_connected() {
        let mut rng = Lcg(7);
        for _ in 0..20 {
            let mut a = grown(60);
            // Scramble with drags first so the shapes are irregular.
            for _ in 0..200 {
                let mover = random_key(&mut rng, &a);
                let cands = a.drop_candidates(&mover);
                a = a.apply_drop(HOST, &mover, cands[rng.below(cands.len())]).0;
            }
            while a.len() > 1 {
                let key = random_key(&mut rng, &a);
                if key == HOST {
                    continue;
                }
                a = a.remove(HOST, &key).unwrap();
                assert!(a.is_valid(HOST));
            }
        }
    }

    // ---- a new computer dragged in (feature 013, contracts 1.1, 1.2) ----

    const NEW: &str = "sample-new";

    /// The host A with B on its right (contracts 1.1).
    fn host_and_b() -> Arrangement {
        arr(&[(HOST, 0, 0), ("sample-b", 1, 0)])
    }

    /// What `apply_entry` must return for a legal `target`, worked out
    /// cell by cell: the run from `target.cell` towards `push` moves one
    /// cell, nobody else moves, and only a host that was part of the run
    /// makes the normalisation translate anything.
    fn entered(a: &Arrangement, key: &str, target: DropTarget) -> Arrangement {
        let occupied = a.cell_set();
        let run = target
            .push
            .map_or(0, |push| run_len(&occupied, target.cell, push));
        let in_run = |cell: Cell| {
            let mut c = target.cell;
            (0..run).any(|_| {
                let hit = c == cell;
                c = c.step(target.push.unwrap());
                hit
            })
        };
        let moved = |cell: Cell| match target.push {
            Some(push) if in_run(cell) => cell.step(push),
            _ => cell,
        };
        let host = moved(a.get(HOST).unwrap());
        a.iter()
            .map(|(k, cell)| (k.to_owned(), moved(cell)))
            .chain([(key.to_owned(), target.cell)])
            .map(|(k, cell)| (k, cell.shifted(-host.x, -host.y)))
            .collect()
    }

    #[test]
    fn entry_contract_examples_next_to_the_host_and_b() {
        let a = host_and_b();
        // Left of the host.
        assert_eq!(a.pick_entry((-0.5, 0.5)), DropTarget::cell(c(-1, 0)));
        // The middle of the shared edge: between the two, B makes room.
        assert_eq!(a.pick_entry((1.0, 0.5)), insert_at(c(1, 0), Right));
        // The middle of B: blocked, so the nearest empty cell; (1, -1),
        // (1, 1) and (2, 0) are equally near, the smallest (y, x) wins.
        assert_eq!(a.pick_entry((1.5, 0.5)), DropTarget::cell(c(1, -1)));
        // 0.2 from the insertion point, 0.3 from B's centre: insertion.
        assert_eq!(a.pick_entry((1.2, 0.5)), insert_at(c(1, 0), Right));
        // 0.2 from B's centre, 0.3 from the insertion point: blocked.
        assert_eq!(a.pick_entry((1.3, 0.5)), DropTarget::cell(c(1, -1)));
        // The other outer quarter of B is no insertion: nobody beyond it.
        assert_eq!(a.pick_entry((1.8, 0.5)), DropTarget::cell(c(2, 0)));
    }

    #[test]
    fn entry_contract_example_between_two_computers_above_each_other() {
        let a = arr(&[(HOST, 0, 0), ("sample-c", 0, 1)]);
        let target = a.pick_entry((0.5, 1.0));
        assert_eq!(target, insert_at(c(0, 1), Bottom));
        assert_eq!(
            a.apply_entry(HOST, NEW, target),
            arr(&[(HOST, 0, 0), (NEW, 0, 1), ("sample-c", 0, 2)])
        );
    }

    #[test]
    fn entry_far_away_snaps_to_the_nearest_empty_cell() {
        let a = host_and_b();
        // Contracts 1.1: far to the right.
        assert_eq!(a.pick_entry((9.0, 0.5)), DropTarget::cell(c(2, 0)));
        assert_eq!(a.pick_entry((-10.5, 0.5)), DropTarget::cell(c(-1, 0)));
        assert_eq!(a.pick_entry((0.5, -20.0)), DropTarget::cell(c(0, -1)));
        assert_eq!(a.pick_entry((1.5, 30.0)), DropTarget::cell(c(1, 1)));
        // Far off diagonally: (1, 1) is nearer than (2, 0).
        assert_eq!(a.pick_entry((9.5, 9.5)), DropTarget::cell(c(1, 1)));
        for center in [(9.0, 0.5), (-10.5, 0.5), (0.5, -20.0), (9.5, 9.5)] {
            let target = a.pick_entry(center);
            let out = a.apply_entry(HOST, NEW, target);
            assert_eq!(out.get(NEW), Some(target.cell));
            assert!(out.is_valid(HOST));
        }
    }

    #[test]
    fn entry_on_the_middle_of_a_computer_neither_swaps_nor_pushes() {
        let a = host_and_b();
        // On B.
        let target = a.pick_entry(c(1, 0).center());
        assert_eq!(target, DropTarget::cell(c(1, -1)));
        assert_eq!(
            a.apply_entry(HOST, NEW, target),
            arr(&[(HOST, 0, 0), ("sample-b", 1, 0), (NEW, 1, -1)])
        );
        // On the host: the same rule, the host stays where it is.
        let target = a.pick_entry(c(0, 0).center());
        assert_eq!(target, DropTarget::cell(c(0, -1)));
        assert_eq!(
            a.apply_entry(HOST, NEW, target),
            arr(&[(HOST, 0, 0), ("sample-b", 1, 0), (NEW, 0, -1)])
        );
        // Anywhere on any tile of a larger arrangement: everybody keeps
        // their cell and the newcomer gets an empty one.
        let a = grown(7);
        for (_, cell) in a.iter() {
            let target = a.pick_entry(cell.center());
            assert_eq!(target.push, None);
            assert_eq!(a.key_at(target.cell), None);
            let out = a.apply_entry(HOST, NEW, target);
            for (key, old) in a.iter() {
                assert_eq!(out.get(key), Some(old), "{key} was moved");
            }
            assert_eq!(out.get(NEW), Some(target.cell));
        }
    }

    #[test]
    fn entry_ties_follow_blocked_insert_empty() {
        let a = host_and_b();
        // B's centre and the insertion point at the same distance: blocked.
        assert_eq!(a.pick_entry((1.25, 0.5)), DropTarget::cell(c(1, -1)));
        // The insertion point and two empty cells: insertion.
        assert_eq!(a.pick_entry((1.0, 1.125)), insert_at(c(1, 0), Right));
        // A computer's centre and an empty cell's: blocked, which then
        // takes the nearest empty cell.
        let alone = Arrangement::new(HOST);
        assert_eq!(alone.pick_entry((1.0, 0.5)), DropTarget::cell(c(1, 0)));
        // Two empty cells at the same distance: smaller (y, x) first.
        assert_eq!(a.pick_entry((-0.5, -0.5)), DropTarget::cell(c(0, -1)));
        // Four insertions around a corner: smallest (y, x) landing cell.
        let block = arr(&[
            (HOST, 0, 0),
            ("sample-b", 1, 0),
            ("sample-c", 0, 1),
            ("sample-e", 1, 1),
        ]);
        assert_eq!(block.pick_entry((1.0, 1.0)), insert_at(c(1, 0), Right));
        // Two insertions landing on the same cell E: left/right first.
        assert_eq!(block.pick_entry((1.125, 1.125)), insert_at(c(1, 1), Right));
    }

    #[test]
    fn entry_with_a_nan_centre_is_auto_placed() {
        let a = host_and_b();
        let auto = DropTarget::cell(a.auto_place());
        assert_eq!(auto, DropTarget::cell(c(-1, 0)));
        assert_eq!(a.pick_entry((f64::NAN, 0.5)), auto);
        assert_eq!(a.pick_entry((0.5, f64::NAN)), auto);
        assert_eq!(a.pick_entry((f64::NAN, f64::NAN)), auto);
        // Infinite centres never panic and still give a legal target.
        for center in [
            (f64::INFINITY, 0.5),
            (0.5, f64::NEG_INFINITY),
            (f64::NEG_INFINITY, f64::INFINITY),
        ] {
            let target = a.pick_entry(center);
            assert!(entry_is_legal(&a.cell_set(), target), "{center:?}");
        }
        // Nobody there at all: the origin.
        let nobody = Arrangement::default();
        assert_eq!(nobody.pick_entry((3.5, 3.5)), DropTarget::cell(c(0, 0)));
    }

    #[test]
    fn apply_entry_makes_room_in_a_row() {
        // US1 scenario 4: host – C, B dragged between them.
        let a = arr(&[(HOST, 0, 0), ("sample-c", 1, 0)]);
        let target = a.pick_entry((1.0, 0.5));
        assert_eq!(target, insert_at(c(1, 0), Right));
        assert_eq!(
            a.apply_entry(HOST, "sample-b", target),
            arr(&[(HOST, 0, 0), ("sample-b", 1, 0), ("sample-c", 2, 0)])
        );
        // Between B and C of host – B – C with D under B: n⁺ = 1 (C),
        // n⁻ = 2 (B, A) → C makes room; D and the others stay.
        let a = three_over_one();
        let target = a.pick_entry((2.0, 0.5));
        assert_eq!(target, insert_at(c(2, 0), Right));
        assert_eq!(
            a.apply_entry(HOST, NEW, target),
            arr(&[
                (HOST, 0, 0),
                ("sample-b", 1, 0),
                (NEW, 2, 0),
                ("sample-c", 3, 0),
                ("sample-d", 1, 1),
            ])
        );
        // Between the host and B: n⁺ = 2, n⁻ = 1 → the host makes room to
        // the left, and normalising brings it back to the origin. The row
        // reads host, new, B, C and D is still under B.
        let target = a.pick_entry((1.0, 0.5));
        assert_eq!(target, insert_at(c(0, 0), Left));
        let out = a.apply_entry(HOST, NEW, target);
        assert_eq!(
            out,
            arr(&[
                (HOST, 0, 0),
                (NEW, 1, 0),
                ("sample-b", 2, 0),
                ("sample-c", 3, 0),
                ("sample-d", 2, 1),
            ])
        );
        assert_eq!(out.neighbor(HOST, Right), Some(NEW));
        assert_eq!(out.neighbor(NEW, Right), Some("sample-b"));
        assert_eq!(out.neighbor("sample-b", Right), Some("sample-c"));
        assert_eq!(out.neighbor("sample-b", Bottom), Some("sample-d"));
    }

    #[test]
    fn apply_entry_makes_room_in_a_column() {
        // A column host, B, C with D right of the host.
        let a = arr(&[
            (HOST, 0, 0),
            ("sample-b", 0, 1),
            ("sample-c", 0, 2),
            ("sample-d", 1, 0),
        ]);
        // Between B and C: n⁺ = 1 (C), n⁻ = 2 (B, A) → C moves down.
        let target = a.pick_entry((0.5, 2.0));
        assert_eq!(target, insert_at(c(0, 2), Bottom));
        let out = a.apply_entry(HOST, NEW, target);
        assert_eq!(
            out,
            arr(&[
                (HOST, 0, 0),
                ("sample-b", 0, 1),
                (NEW, 0, 2),
                ("sample-c", 0, 3),
                ("sample-d", 1, 0),
            ])
        );
        assert_eq!(out.neighbor("sample-b", Bottom), Some(NEW));
        assert_eq!(out.neighbor(NEW, Bottom), Some("sample-c"));
        // Between the host and B: n⁺ = 2, n⁻ = 1 → the host moves up; the
        // column reads host, new, B, C. D's row did not move, so it is now
        // next to the newcomer.
        let target = a.pick_entry((0.5, 1.0));
        assert_eq!(target, insert_at(c(0, 0), Top));
        let out = a.apply_entry(HOST, NEW, target);
        assert_eq!(
            out,
            arr(&[
                (HOST, 0, 0),
                (NEW, 0, 1),
                ("sample-b", 0, 2),
                ("sample-c", 0, 3),
                ("sample-d", 1, 1),
            ])
        );
        assert_eq!(out.neighbor(HOST, Bottom), Some(NEW));
        assert_eq!(out.neighbor(NEW, Bottom), Some("sample-b"));
        assert_eq!(out.neighbor("sample-b", Bottom), Some("sample-c"));
    }

    #[test]
    fn apply_entry_lands_on_an_empty_cell_next_to_a_computer() {
        let a = three_over_one();
        let free = free_cells(&a.cell_set());
        assert_eq!(
            free,
            vec![
                c(0, -1),
                c(1, -1),
                c(2, -1),
                c(-1, 0),
                c(3, 0),
                c(0, 1),
                c(2, 1),
                c(1, 2),
            ]
        );
        for cell in free {
            let out = a.apply_entry(HOST, NEW, DropTarget::cell(cell));
            assert_eq!(out.get(NEW), Some(cell));
            assert_eq!(out.len(), a.len() + 1);
            for (key, old) in a.iter() {
                assert_eq!(out.get(key), Some(old), "{key} was moved");
            }
            assert!(out.is_valid(HOST));
        }
    }

    #[test]
    fn apply_entry_replaces_an_illegal_target() {
        let a = host_and_b();
        let fallback = |cell: Cell| a.apply_entry(HOST, NEW, a.pick_entry(cell.center()));
        // A taken cell without `push`: the nearest empty cell instead.
        let out = a.apply_entry(HOST, NEW, DropTarget::cell(c(1, 0)));
        assert_eq!(out, fallback(c(1, 0)));
        assert_eq!(out, arr(&[(HOST, 0, 0), ("sample-b", 1, 0), (NEW, 1, -1)]));
        // Nobody behind B against Left: not an insertion.
        let out = a.apply_entry(HOST, NEW, insert_at(c(1, 0), Left));
        assert_eq!(out, fallback(c(1, 0)));
        assert_eq!(out.get("sample-b"), Some(c(1, 0)));
        // `push` on an empty cell next to a computer: it just lands there.
        let out = a.apply_entry(HOST, NEW, insert_at(c(-1, 0), Left));
        assert_eq!(out, arr(&[(HOST, 0, 0), ("sample-b", 1, 0), (NEW, -1, 0)]));
        // An empty cell that touches nobody, with and without `push`.
        for target in [DropTarget::cell(c(9, 9)), insert_at(c(9, 9), Top)] {
            let out = a.apply_entry(HOST, NEW, target);
            assert_eq!(out, fallback(c(9, 9)));
            assert_eq!(out.get(NEW), Some(c(1, 1)));
        }
        // Cells at the edge of the coordinate range never overflow.
        for cell in [c(i32::MAX, i32::MIN), c(i32::MIN, i32::MAX)] {
            for push in [None, Some(Left), Some(Right), Some(Top), Some(Bottom)] {
                let out = a.apply_entry(HOST, NEW, DropTarget { cell, push });
                assert_eq!(out, fallback(cell));
                assert!(out.is_valid(HOST) && out.len() == 3);
            }
        }
    }

    #[test]
    fn apply_entry_of_a_known_key_changes_nothing() {
        let a = three_over_one();
        for target in [
            DropTarget::cell(c(-1, 0)),
            DropTarget::cell(c(1, 0)),
            insert_at(c(1, 0), Right),
            insert_at(c(9, 9), Top),
        ] {
            assert_eq!(a.apply_entry(HOST, "sample-d", target), a);
            assert_eq!(a.apply_entry(HOST, HOST, target), a);
        }
    }

    #[test]
    fn apply_entry_keeps_the_invariants_for_every_legal_target() {
        for n in [0, 1, 4, 9, 23] {
            let a = grown(n);
            let occupied = a.cell_set();
            let targets: Vec<DropTarget> = free_cells(&occupied)
                .into_iter()
                .map(DropTarget::cell)
                .chain(insertion_points(&occupied).into_iter().map(|(_, t, _)| t))
                .collect();
            assert!(!targets.is_empty());
            for target in targets {
                assert!(entry_is_legal(&occupied, target));
                let out = a.apply_entry(HOST, NEW, target);
                // I1–I3: no shared cell, one piece, the host at the origin.
                assert!(out.is_valid(HOST), "{n} computers, {target:?}");
                assert_eq!(out.cell_set().len(), out.len());
                assert_eq!(out.get(HOST), Some(Cell::ORIGIN));
                // Exactly one more, and it is the newcomer.
                assert_eq!(out.len(), a.len() + 1);
                assert!(a.iter().all(|(k, _)| out.contains(k)) && out.contains(NEW));
                assert_eq!(out, entered(&a, NEW, target));
            }
        }
    }

    /// Random arrangements, random release points: the result is always
    /// valid and the newcomer lands on the cell `pick_entry` named (the
    /// same cell before normalisation, which only translates when the
    /// host was pushed). Stale and forged targets are thrown in as well.
    fn run_random_entries(seed: u64, steps: usize) {
        let mut rng = Lcg(seed);
        let mut a = Arrangement::new(HOST);
        let (mut inserts, mut blocked, mut host_pushed, mut replaced) = (0, 0, 0, 0);
        for step in 0..steps {
            // Keep the size in a range where the shapes stay irregular.
            while a.len() > 30 {
                let key = random_key(&mut rng, &a);
                if key != HOST {
                    a = a.remove(HOST, &key).unwrap();
                }
            }
            if rng.below(4) == 0 {
                let mover = random_key(&mut rng, &a);
                let cands = a.drop_candidates(&mover);
                a = a.apply_drop(HOST, &mover, cands[rng.below(cands.len())]).0;
            }
            let key = format!("sample-{step:05}");
            let occupied = a.cell_set();
            let (x0, x1, y0, y1) = bounds(&a);
            let out = if rng.below(5) == 0 {
                // As a stale or forged request would send it.
                let cell = c(rng.range(x0 - 2, x1 + 2), rng.range(y0 - 2, y1 + 2));
                let push = match rng.below(5) {
                    4 => None,
                    i => Some(DIRS[i]),
                };
                let target = DropTarget { cell, push };
                let out = a.apply_entry(HOST, &key, target);
                let used = if entry_is_legal(&occupied, target) {
                    target
                } else {
                    replaced += 1;
                    a.pick_entry(cell.center())
                };
                assert_eq!(out, entered(&a, &key, used), "seed {seed} step {step}");
                out
            } else {
                // Points on a 1/8 grid hit centres and insertion points
                // exactly now and then.
                let center = (
                    f64::from(rng.range((x0 - 3) * 8, (x1 + 4) * 8)) / 8.0,
                    f64::from(rng.range((y0 - 3) * 8, (y1 + 4) * 8)) / 8.0,
                );
                let target = a.pick_entry(center);
                assert!(
                    entry_is_legal(&occupied, target),
                    "seed {seed} step {step}: {center:?} -> {target:?}"
                );
                let under = c(center.0.floor() as i32, center.1.floor() as i32);
                inserts += usize::from(target.push.is_some());
                blocked += usize::from(target.push.is_none() && occupied.contains(&under));
                let out = a.apply_entry(HOST, &key, target);
                let expected = entered(&a, &key, target);
                host_pushed += usize::from(expected.get(&key) != Some(target.cell));
                assert_eq!(
                    out, expected,
                    "seed {seed} step {step}: {center:?} -> {target:?}"
                );
                out
            };
            assert!(
                out.is_valid(HOST),
                "seed {seed} step {step}: {a:?} -> {out:?}"
            );
            assert_eq!(out.len(), a.len() + 1);
            assert_eq!(out.cell_set().len(), out.len());
            assert!(a.iter().all(|(k, _)| out.contains(k)) && out.contains(&key));
            // Dragging it in again changes nothing.
            assert_eq!(out.apply_entry(HOST, &key, DropTarget::cell(c(0, 0))), out);
            a = out;
        }
        assert!(
            inserts > 0 && blocked > 0 && host_pushed > 0 && replaced > 0,
            "seed {seed}: not every case was exercised \
             ({inserts} {blocked} {host_pushed} {replaced})"
        );
    }

    #[test]
    fn random_entries_land_where_pick_entry_said() {
        run_random_entries(13, 4_000);
        for seed in [0x5eed, 0xdead_beef, 42] {
            run_random_entries(seed, 1_500);
        }
    }
}
