//! Taking several computers through an update together (U10): all prepare,
//! then all install, the one that leads last.
//!
//! A pure state machine: time comes in as a parameter, and what has to be
//! sent or written comes out as [`Effect`]s. This computer takes part like
//! the others, under the key [`THIS`].

use roamkey_ipc::update::{ComputerStage, UpdateError, UpdatePhase};
use roamkey_proto::{UpdateOrder, UpdateStep};

use super::{
    store::{Outcome, RunComputer, RunPhase, RunRecord},
    version::Version,
};

/// The key of this computer in a run and its record.
pub(crate) const THIS: &str = "this";

const COUNTDOWN_MS: u64 = 10_000;
/// How long a computer may be away before preparing goes on without it.
const AWAY_MS: u64 = 15_000;
/// Orders are repeated every second, less some room for a late tick.
const RESEND_MS: u64 = 900;
/// This computer waits at most this long for the others to start installing.
const START_MS: u64 = 5_000;
/// How long a computer may take to come back with the new version.
const RETURN_MS: u64 = 180_000;
/// How long a cancellation is repeated to computers that have not confirmed it.
const CANCEL_MS: u64 = 5_000;
/// A record of an installation older than this is not picked up again.
const RECORD_MAX_SECS: u64 = 60 * 60;

/// The two clocks everything here goes by.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Clock {
    /// Monotonic milliseconds.
    pub(crate) ms: u64,
    /// Unix seconds.
    pub(crate) unix: u64,
}

/// What a computer says about itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Status {
    /// The run `stage` is about, 0 for none.
    pub(crate) run: u64,
    pub(crate) attempt: u8,
    pub(crate) version: Option<Version>,
    pub(crate) stage: ComputerStage,
    pub(crate) percent: u8,
    pub(crate) error: Option<UpdateError>,
    pub(crate) transferring: bool,
}

#[derive(Clone, Debug)]
pub(crate) enum Input {
    /// Reports have to come in the order they were made.
    Report {
        from: String,
        status: Status,
    },
    /// The connection with a computer came up or ended.
    Online {
        key: String,
        online: bool,
    },
    /// Have the computers that are not ready try again.
    Retry,
    /// Go on without the computers that are not ready.
    WithoutFailed,
    Cancel,
    /// Whether the record of [`Effect::Save`] is on disk.
    Saved(bool),
    Tick,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Effect {
    /// `can_lead` is for the sender to fill in.
    Order { to: String, order: UpdateOrder },
    /// Write this and answer with [`Input::Saved`].
    Save(RunRecord),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Preparing,
    WaitingForFiles,
    Blocked,
    Countdown {
        until: u64,
    },
    /// The countdown is over; nobody installs before the record is on disk.
    Saving,
    Installing {
        since: u64,
    },
    Finished,
    Cancelled {
        since: u64,
    },
}

#[derive(Clone, Debug)]
struct Member {
    key: String,
    name: String,
    /// Goes on with the run, as opposed to left out after a failure.
    included: bool,
    attempt: u8,
    /// Since when there is no connection.
    offline_since: Option<u64>,
    heard: u64,
    version: Option<Version>,
    /// Of this run and attempt.
    stage: ComputerStage,
    percent: u8,
    error: Option<UpdateError>,
    transferring: bool,
    /// Holds something for this run that a cancellation makes it remove.
    engaged: bool,
    outcome: Outcome,
}

impl Member {
    fn new(key: String, name: String, now: u64) -> Self {
        Self {
            key,
            name,
            included: true,
            attempt: 1,
            offline_since: None,
            heard: now,
            version: None,
            stage: ComputerStage::Idle,
            percent: 0,
            error: None,
            transferring: false,
            engaged: false,
            outcome: Outcome::Waiting,
        }
    }

    fn away(&self, now: u64, limit: u64) -> bool {
        self.offline_since
            .is_some_and(|since| now.saturating_sub(since) >= limit)
            || now.saturating_sub(self.heard) >= AWAY_MS
    }

    fn is_new(&self, version: Version) -> bool {
        self.version.is_some_and(|v| v >= version) && self.stage != ComputerStage::Installing
    }

    fn failed(&self) -> bool {
        matches!(
            self.stage,
            ComputerStage::Failed | ComputerStage::RolledBack
        )
    }

    fn conclude(&mut self, outcome: Outcome, error: Option<UpdateError>) {
        self.outcome = outcome;
        self.error = error;
    }
}

/// How far a computer is with preparing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Readiness {
    Pending,
    Ready,
    /// Has the version already.
    Done,
    Problem(UpdateError),
}

/// How a computer of the run is shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Shown {
    pub(crate) stage: ComputerStage,
    pub(crate) percent: u8,
    pub(crate) error: Option<UpdateError>,
}

#[derive(Clone, Debug)]
pub(crate) struct GroupRun {
    id: u64,
    version: Version,
    phase: Phase,
    members: Vec<Member>,
    /// Unix seconds when the installation began.
    started: u64,
    /// This computer may install now.
    last_turn: bool,
    /// When the orders went out last.
    sent: Option<u64>,
}

impl GroupRun {
    /// `computers` are the keys and names of those that take part.
    pub(crate) fn new(
        id: u64,
        version: Version,
        computers: Vec<(String, String)>,
        now: u64,
    ) -> Self {
        Self {
            id,
            version,
            phase: Phase::Preparing,
            members: computers
                .into_iter()
                .map(|(key, name)| Member::new(key, name, now))
                .collect(),
            started: 0,
            last_turn: false,
            sent: None,
        }
    }

    /// Go on with a run after this program was started again. `None` if the
    /// record is too old for that.
    pub(crate) fn restore(record: RunRecord, clock: Clock) -> Option<Self> {
        let phase = match record.phase {
            RunPhase::Finished => Phase::Finished,
            RunPhase::Installing if clock.unix.saturating_sub(record.started) > RECORD_MAX_SECS => {
                return None;
            }
            RunPhase::Installing => Phase::Installing { since: clock.ms },
        };
        let members = record
            .computers
            .into_iter()
            .map(|computer| {
                let away = (computer.fingerprint != THIS).then_some(clock.ms);
                Member {
                    attempt: 0,
                    offline_since: away,
                    outcome: computer.outcome,
                    error: computer.error,
                    ..Member::new(computer.fingerprint, computer.name, clock.ms)
                }
            })
            .collect();
        Some(Self {
            id: record.id,
            version: record.version,
            phase,
            members,
            started: record.started,
            last_turn: false,
            sent: None,
        })
    }

    pub(crate) fn version(&self) -> Version {
        self.version
    }

    /// `None` once cancelled: there is nothing to show then.
    pub(crate) fn phase(&self, now: u64) -> Option<UpdatePhase> {
        Some(match self.phase {
            Phase::Preparing => UpdatePhase::Preparing,
            Phase::WaitingForFiles => UpdatePhase::WaitingForFiles,
            Phase::Blocked => UpdatePhase::Blocked,
            Phase::Countdown { until } => UpdatePhase::Countdown {
                secs: secs_left(until, now),
            },
            Phase::Saving | Phase::Installing { .. } => UpdatePhase::Installing,
            Phase::Finished => UpdatePhase::Finished,
            Phase::Cancelled { .. } => return None,
        })
    }

    /// Neither finished nor cancelled.
    pub(crate) fn active(&self) -> bool {
        !matches!(self.phase, Phase::Finished | Phase::Cancelled { .. })
    }

    /// Cancelled, and nobody has to be told anymore.
    pub(crate) fn over(&self, now: u64) -> bool {
        match self.phase {
            Phase::Cancelled { since } => {
                now.saturating_sub(since) >= CANCEL_MS || !self.members.iter().any(|m| m.engaged)
            }
            _ => false,
        }
    }

    /// Whether `key` gets the orders of this run, so that nothing else has to
    /// ask it for reports.
    pub(crate) fn directs(&self, key: &str) -> bool {
        self.active() && self.members.iter().any(|m| m.key == key && m.included)
    }

    /// Keys of the other computers in the run.
    pub(crate) fn others(&self) -> impl Iterator<Item = &str> {
        let keys = self.members.iter().map(|m| m.key.as_str());
        keys.filter(|key| *key != THIS)
    }

    pub(crate) fn shown(&self, key: &str, now: u64) -> Option<Shown> {
        let m = self.members.iter().find(|m| m.key == key)?;
        let failed = |error| Shown {
            stage: match m.stage {
                ComputerStage::RolledBack => ComputerStage::RolledBack,
                _ => ComputerStage::Failed,
            },
            percent: m.percent,
            error,
        };
        let plain = |stage, percent| Shown {
            stage,
            percent,
            error: None,
        };
        Some(match m.outcome {
            Outcome::Done => plain(ComputerStage::Done, 100),
            Outcome::Failed | Outcome::Missing => failed(m.error),
            Outcome::Waiting => match (self.phase, self.readiness(m, now)) {
                (Phase::Saving | Phase::Installing { .. }, _) => {
                    plain(ComputerStage::Installing, 100)
                }
                (_, Readiness::Done) => plain(ComputerStage::Done, 100),
                (_, Readiness::Problem(error)) => failed(Some(error)),
                _ => plain(m.stage, m.percent),
            },
        })
    }

    pub(crate) fn handle(&mut self, input: Input, clock: Clock) -> Vec<Effect> {
        let now = clock.ms;
        let mut out = Vec::new();
        match input {
            Input::Report { from, status } => self.report(&from, status, now),
            Input::Online { key, online } => self.online(&key, online, now),
            Input::Retry if self.phase == Phase::Blocked => self.retry(now),
            Input::WithoutFailed if self.phase == Phase::Blocked => self.without_failed(now),
            Input::Cancel if self.can_cancel() => self.enter(Phase::Cancelled { since: now }),
            Input::Retry | Input::WithoutFailed | Input::Cancel => {
                log::info!("update: too late for that request ({:?})", self.phase);
            }
            Input::Saved(saved) => self.saved(saved, now),
            Input::Tick => {}
        }
        self.advance(clock, &mut out);
        let due = |sent| now.saturating_sub(sent) >= RESEND_MS;
        if self.sent.is_none_or(due) {
            self.sent = Some(now);
            self.push_orders(now, &mut out);
        }
        out
    }

    fn can_cancel(&self) -> bool {
        matches!(
            self.phase,
            Phase::Preparing | Phase::WaitingForFiles | Phase::Blocked | Phase::Countdown { .. }
        )
    }

    /// Go to `phase` and tell everybody at once.
    fn enter(&mut self, phase: Phase) {
        log::info!(
            "update {:016x} to {}: {phase:?}, was {:?}",
            self.id,
            self.version,
            self.phase
        );
        self.phase = phase;
        self.sent = None;
    }

    fn report(&mut self, from: &str, status: Status, now: u64) {
        let (id, version, phase) = (self.id, self.version, self.phase);
        let Some(m) = self.members.iter_mut().find(|m| m.key == from) else {
            return;
        };
        m.heard = now;
        m.version = status.version;
        m.transferring = status.transferring;
        let ours = status.run == id;
        m.engaged = ours && status.stage != ComputerStage::Idle;
        match phase {
            Phase::Installing { .. } | Phase::Saving | Phase::Finished if ours => {
                (m.stage, m.percent) = (status.stage, status.percent);
                if matches!(m.outcome, Outcome::Waiting | Outcome::Missing) && m.failed() {
                    m.error = status.error;
                }
            }
            // It runs the old version and knows nothing of the update: it was
            // cut off before it could replace anything.
            Phase::Installing { .. }
                if m.outcome == Outcome::Waiting && m.version.is_some_and(|v| v < version) =>
            {
                m.stage = ComputerStage::Failed;
                m.error = Some(UpdateError::Interrupted);
            }
            Phase::Installing { .. } | Phase::Finished | Phase::Cancelled { .. } => {}
            _ if ours && status.attempt == m.attempt => {
                (m.stage, m.percent, m.error) = (status.stage, status.percent, status.error);
            }
            // It gave up what it had ready.
            _ if !ours && m.stage == ComputerStage::Ready => {
                m.stage = ComputerStage::Failed;
                m.error = Some(UpdateError::Interrupted);
            }
            _ => {}
        }
    }

    fn online(&mut self, key: &str, online: bool, now: u64) {
        let Some(m) = self.members.iter_mut().find(|m| m.key == key) else {
            return;
        };
        if online == m.offline_since.is_none() {
            return;
        }
        if online {
            m.offline_since = None;
            m.heard = now;
            self.sent = None;
        } else {
            m.offline_since = Some(now);
        }
    }

    fn retry(&mut self, now: u64) {
        for i in 0..self.members.len() {
            let problem = self.problem(&self.members[i], now).is_some();
            let m = &mut self.members[i];
            if !m.included || !problem {
                continue;
            }
            m.attempt = m.attempt.saturating_add(1);
            (m.stage, m.percent, m.error) = (ComputerStage::Idle, 0, None);
            // Another chance to come back, too.
            m.heard = now;
            m.offline_since = m.offline_since.map(|_| now);
        }
        self.enter(Phase::Preparing);
    }

    fn without_failed(&mut self, now: u64) {
        for i in 0..self.members.len() {
            if let Some(error) = self.problem(&self.members[i], now) {
                let m = &mut self.members[i];
                if m.included {
                    m.included = false;
                    m.conclude(Outcome::Failed, Some(error));
                }
            }
        }
        self.enter(Phase::Preparing);
    }

    fn saved(&mut self, saved: bool, now: u64) {
        if self.phase != Phase::Saving {
            return;
        }
        let this = self.members.iter_mut().find(|m| m.key == THIS);
        match this.filter(|m| m.included && !saved) {
            // Without the record nobody would know about this run after the
            // restart. Nothing was installed yet, so the user can decide.
            Some(m) => {
                m.stage = ComputerStage::Failed;
                m.error = Some(UpdateError::Other);
                self.enter(Phase::Blocked);
            }
            None => self.enter(Phase::Installing { since: now }),
        }
    }

    fn readiness(&self, m: &Member, now: u64) -> Readiness {
        // A lost connection is given time while the others are still busy.
        let limit = match self.phase {
            Phase::Preparing => AWAY_MS,
            _ => 0,
        };
        if m.is_new(self.version) {
            Readiness::Done
        } else if m.failed() {
            Readiness::Problem(m.error.unwrap_or(UpdateError::Other))
        } else if m.away(now, limit) {
            Readiness::Problem(UpdateError::Offline)
        } else if m.stage == ComputerStage::Ready && m.offline_since.is_none() {
            Readiness::Ready
        } else {
            Readiness::Pending
        }
    }

    fn problem(&self, m: &Member, now: u64) -> Option<UpdateError> {
        match self.readiness(m, now) {
            Readiness::Problem(error) => Some(error),
            _ => None,
        }
    }

    fn advance(&mut self, clock: Clock, out: &mut Vec<Effect>) {
        let now = clock.ms;
        // Every pass gets closer to installing or stops.
        while let Some(next) = self.next_phase(now) {
            self.enter(next);
            if next == Phase::Saving {
                self.started = clock.unix;
                out.push(Effect::Save(self.record()));
            }
        }
        self.collect_outcomes(now, out);
        if let Phase::Installing { since } = self.phase {
            if !self.last_turn && self.others_started(since, now) {
                self.last_turn = true;
                self.sent = None;
            }
        }
    }

    fn next_phase(&self, now: u64) -> Option<Phase> {
        let included = || self.members.iter().filter(|m| m.included);
        let count = |wanted: fn(Readiness) -> bool| {
            included()
                .filter(|m| wanted(self.readiness(m, now)))
                .count()
        };
        let pending = count(|r| r == Readiness::Pending);
        let problems = count(|r| matches!(r, Readiness::Problem(_)));
        let ready = count(|r| r == Readiness::Ready);
        let transferring = included().any(|m| m.transferring);
        match self.phase {
            Phase::Preparing if pending > 0 => None,
            Phase::Preparing if problems > 0 => Some(Phase::Blocked),
            Phase::Preparing if ready == 0 => Some(Phase::Cancelled { since: now }),
            Phase::Preparing => Some(Phase::WaitingForFiles),
            Phase::WaitingForFiles | Phase::Countdown { .. } if pending + problems > 0 => {
                Some(Phase::Blocked)
            }
            Phase::WaitingForFiles if transferring => None,
            Phase::WaitingForFiles => Some(Phase::Countdown {
                until: now + COUNTDOWN_MS,
            }),
            Phase::Countdown { .. } if transferring => Some(Phase::WaitingForFiles),
            Phase::Countdown { until } if now >= until => Some(Phase::Saving),
            _ => None,
        }
    }

    /// What became of the computers once they install.
    fn collect_outcomes(&mut self, now: u64, out: &mut Vec<Effect>) {
        let since = match self.phase {
            Phase::Installing { since } => since,
            // A computer that came back later than expected.
            Phase::Finished => u64::MAX,
            _ => return,
        };
        let mut changed = false;
        for m in &mut self.members {
            if m.outcome == Outcome::Done {
                continue;
            }
            if m.is_new(self.version) {
                m.conclude(Outcome::Done, None);
            } else if m.outcome == Outcome::Failed {
                continue;
            } else if m.failed() {
                m.conclude(Outcome::Failed, Some(m.error.unwrap_or(UpdateError::Other)));
            } else if m.outcome == Outcome::Missing {
                continue;
            } else if now.saturating_sub(since) >= RETURN_MS {
                if m.away(now, 0) {
                    m.conclude(Outcome::Missing, Some(UpdateError::Missing));
                } else {
                    m.conclude(Outcome::Failed, Some(UpdateError::Install));
                }
            } else {
                continue;
            }
            log::info!("update {:016x}: a computer is {:?}", self.id, m.outcome);
            changed = true;
        }
        let waiting = self.members.iter().any(|m| m.outcome == Outcome::Waiting);
        if self.phase != Phase::Finished && !waiting {
            self.enter(Phase::Finished);
            changed = true;
        }
        if changed {
            out.push(Effect::Save(self.record()));
        }
    }

    fn record(&self) -> RunRecord {
        RunRecord {
            id: self.id,
            version: self.version,
            phase: match self.phase {
                Phase::Finished => RunPhase::Finished,
                _ => RunPhase::Installing,
            },
            started: self.started,
            computers: self
                .members
                .iter()
                .map(|m| RunComputer {
                    fingerprint: m.key.clone(),
                    name: m.name.clone(),
                    outcome: m.outcome,
                    error: m.error,
                })
                .collect(),
        }
    }

    /// This computer goes last: its restart interrupts the connections.
    fn others_started(&self, since: u64, now: u64) -> bool {
        now.saturating_sub(since) >= START_MS
            || self.members.iter().all(|m| {
                m.key == THIS
                    || m.outcome != Outcome::Waiting
                    || m.offline_since.is_some()
                    || m.stage == ComputerStage::Installing
            })
    }

    fn step(&self, m: &Member, now: u64) -> Option<(UpdateStep, u8)> {
        if !m.included {
            return m.engaged.then_some((UpdateStep::Cancel, 0));
        }
        Some(match self.phase {
            Phase::Preparing => (UpdateStep::Prepare, 0),
            Phase::WaitingForFiles | Phase::Blocked => (UpdateStep::Hold, 0),
            Phase::Countdown { until } => (UpdateStep::Countdown, secs_left(until, now)),
            Phase::Saving => (UpdateStep::Countdown, 0),
            Phase::Installing { .. } if m.outcome != Outcome::Waiting => return None,
            // Counts as an order, so that this computer keeps waiting.
            Phase::Installing { .. } if m.key == THIS && !self.last_turn => {
                (UpdateStep::Countdown, 0)
            }
            Phase::Installing { .. } => (UpdateStep::Install, 0),
            Phase::Finished => return None,
            Phase::Cancelled { .. } => (UpdateStep::Cancel, 0),
        })
    }

    fn push_orders(&mut self, now: u64, out: &mut Vec<Effect>) {
        for i in 0..self.members.len() {
            let Some((step, secs)) = self.step(&self.members[i], now) else {
                continue;
            };
            let m = &mut self.members[i];
            if m.offline_since.is_some() {
                continue;
            }
            m.engaged |= step == UpdateStep::Prepare;
            out.push(Effect::Order {
                to: m.key.clone(),
                order: UpdateOrder {
                    run: self.id,
                    attempt: m.attempt,
                    step,
                    secs,
                    can_lead: false,
                    version: self.version.to_string(),
                },
            });
        }
    }
}

fn secs_left(until: u64, now: u64) -> u8 {
    u8::try_from(until.saturating_sub(now).div_ceil(1000)).unwrap_or(u8::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    const A: &str = "aa";
    const B: &str = "bb";
    const RUN: u64 = 7;

    fn v(text: &str) -> Version {
        text.parse().unwrap()
    }

    /// A run with its clock. Every call advances nothing but what it says.
    struct Group {
        run: GroupRun,
        ms: u64,
        /// Of the last call.
        orders: Vec<(String, UpdateOrder)>,
        saves: Vec<RunRecord>,
        /// Whether records can be written.
        disk: bool,
    }

    impl Group {
        fn new(keys: &[&str]) -> Self {
            let computers = keys.iter().map(|k| (k.to_string(), format!("name {k}")));
            let mut group = Self {
                run: GroupRun::new(RUN, v("0.21.0"), computers.collect(), 1_000),
                ms: 1_000,
                orders: Vec::new(),
                saves: Vec::new(),
                disk: true,
            };
            group.input(Input::Tick);
            group
        }

        fn clock(&self) -> Clock {
            Clock {
                ms: self.ms,
                unix: 1_000_000 + self.ms / 1000,
            }
        }

        fn input(&mut self, input: Input) {
            self.orders.clear();
            let mut inputs = vec![input];
            while let Some(input) = inputs.pop() {
                for effect in self.run.handle(input, self.clock()) {
                    match effect {
                        Effect::Order { to, order } => self.orders.push((to, order)),
                        Effect::Save(record) => {
                            self.saves.push(record);
                            inputs.push(Input::Saved(self.disk));
                        }
                    }
                }
            }
        }

        fn say(&mut self, from: &str, change: impl FnOnce(&mut Status)) {
            let mut status = Status {
                run: RUN,
                attempt: 1,
                version: Some(v("0.20.0")),
                stage: ComputerStage::Ready,
                percent: 100,
                error: None,
                transferring: false,
            };
            change(&mut status);
            let from = from.to_owned();
            self.input(Input::Report { from, status });
        }

        fn stage(&mut self, from: &str, stage: ComputerStage) {
            self.say(from, |s| s.stage = stage);
        }

        fn fail(&mut self, from: &str, error: UpdateError) {
            self.say(from, |s| {
                (s.stage, s.error) = (ComputerStage::Failed, Some(error));
            });
        }

        fn online(&mut self, key: &str, online: bool) {
            let key = key.to_owned();
            self.input(Input::Online { key, online });
        }

        /// Let time pass, with everybody in `alive` repeating that it is ready.
        fn wait(&mut self, ms: u64, alive: &[&str]) {
            for _ in 0..ms / 500 {
                self.ms += 500;
                for key in alive {
                    self.stage(key, ComputerStage::Ready);
                }
                self.input(Input::Tick);
            }
        }

        fn phase(&self) -> Option<UpdatePhase> {
            self.run.phase(self.ms)
        }

        /// The step the last orders contain for `key`.
        fn step(&self, key: &str) -> Option<UpdateStep> {
            let last = self.orders.iter().rev().find(|(to, _)| to == key);
            last.map(|(_, order)| order.step)
        }

        /// The step `key` is told again a second later.
        fn next_step(&mut self, key: &str) -> Option<UpdateStep> {
            self.ms += 1_000;
            self.input(Input::Tick);
            self.step(key)
        }

        fn shown(&self, key: &str) -> (ComputerStage, Option<UpdateError>) {
            let shown = self.run.shown(key, self.ms).expect("takes part");
            (shown.stage, shown.error)
        }

        /// Everybody is ready and the countdown is over.
        fn installing(keys: &[&str]) -> Self {
            let mut group = Self::new(keys);
            for key in keys {
                group.stage(key, ComputerStage::Ready);
            }
            group.wait(COUNTDOWN_MS, keys);
            assert_eq!(group.phase(), Some(UpdatePhase::Installing));
            group
        }
    }

    #[test]
    fn all_prepare_then_all_install_and_this_computer_last() {
        let mut g = Group::new(&[THIS, A]);
        assert_eq!(g.step(THIS), Some(UpdateStep::Prepare));
        assert_eq!(g.step(A), Some(UpdateStep::Prepare));
        g.stage(THIS, ComputerStage::Ready);
        g.stage(A, ComputerStage::Downloading);
        assert_eq!(g.phase(), Some(UpdatePhase::Preparing));
        g.stage(A, ComputerStage::Ready);
        assert_eq!(g.phase(), Some(UpdatePhase::Countdown { secs: 10 }));
        assert_eq!(g.step(A), Some(UpdateStep::Countdown), "told at once");
        assert!(g.saves.is_empty());
        g.wait(9_500, &[THIS, A]);
        assert_eq!(g.phase(), Some(UpdatePhase::Countdown { secs: 1 }));
        g.wait(500, &[]);
        assert_eq!(g.phase(), Some(UpdatePhase::Installing));
        assert_eq!(g.saves.len(), 1, "written before anybody installs");
        assert_eq!(g.saves[0].phase, RunPhase::Installing);
        assert_eq!(g.step(A), Some(UpdateStep::Install));
        assert_ne!(g.step(THIS), Some(UpdateStep::Install));
        g.stage(A, ComputerStage::Installing);
        assert_eq!(g.step(THIS), Some(UpdateStep::Install));
    }

    #[test]
    fn this_computer_does_not_wait_forever_for_the_others_to_start() {
        // No word from A about installing.
        let mut g = Group::installing(&[THIS, A]);
        g.wait(4_500, &[]);
        assert_ne!(g.step(THIS), Some(UpdateStep::Install));
        g.wait(500, &[]);
        assert_eq!(g.step(THIS), Some(UpdateStep::Install));
        // Gone, probably because it is installing.
        let mut g = Group::installing(&[THIS, A]);
        g.online(A, false);
        assert_eq!(g.step(THIS), Some(UpdateStep::Install));
    }

    #[test]
    fn nobody_installs_when_the_record_cannot_be_written() {
        let mut g = Group::new(&[THIS, A]);
        g.disk = false;
        g.stage(THIS, ComputerStage::Ready);
        g.stage(A, ComputerStage::Ready);
        g.wait(10_000, &[THIS, A]);
        assert_eq!(g.phase(), Some(UpdatePhase::Blocked));
        assert_eq!(g.shown(THIS).0, ComputerStage::Failed);
        assert_eq!(g.next_step(A), Some(UpdateStep::Hold));
    }

    /// US2-3
    #[test]
    fn cancelling_the_countdown_releases_everybody() {
        let mut g = Group::new(&[THIS, A]);
        g.stage(THIS, ComputerStage::Ready);
        g.stage(A, ComputerStage::Ready);
        g.wait(5_000, &[THIS, A]);
        g.input(Input::Cancel);
        assert_eq!(g.phase(), None);
        assert_eq!(g.step(THIS), Some(UpdateStep::Cancel));
        assert_eq!(g.step(A), Some(UpdateStep::Cancel));
        assert!(g.saves.is_empty());
        // Repeated until A says that it let go.
        g.say(THIS, |s| (s.run, s.stage) = (0, ComputerStage::Idle));
        g.wait(1_000, &[]);
        assert_eq!(g.step(A), Some(UpdateStep::Cancel));
        assert!(!g.run.over(g.ms));
        g.say(A, |s| (s.run, s.stage) = (0, ComputerStage::Idle));
        assert!(g.run.over(g.ms));
        // Nothing can be cancelled once the installation began.
        let mut g = Group::installing(&[THIS, A]);
        g.input(Input::Cancel);
        assert_eq!(g.phase(), Some(UpdatePhase::Installing));
    }

    /// US2-4
    #[test]
    fn transfers_are_waited_for() {
        let mut g = Group::new(&[THIS, A]);
        g.stage(THIS, ComputerStage::Ready);
        g.say(A, |s| s.transferring = true);
        assert_eq!(g.phase(), Some(UpdatePhase::WaitingForFiles));
        assert_eq!(g.step(THIS), Some(UpdateStep::Hold));
        for _ in 0..120 {
            g.ms += 500;
            g.stage(THIS, ComputerStage::Ready);
            g.say(A, |s| s.transferring = true);
        }
        assert_eq!(g.phase(), Some(UpdatePhase::WaitingForFiles));
        g.stage(A, ComputerStage::Ready);
        assert_eq!(g.phase(), Some(UpdatePhase::Countdown { secs: 10 }));
        // One that begins during the countdown stops it, and it starts over.
        g.wait(7_000, &[THIS, A]);
        g.say(THIS, |s| s.transferring = true);
        assert_eq!(g.phase(), Some(UpdatePhase::WaitingForFiles));
        g.stage(THIS, ComputerStage::Ready);
        assert_eq!(g.phase(), Some(UpdatePhase::Countdown { secs: 10 }));
    }

    /// US2-5: stops and says who and why.
    fn blocked() -> Group {
        let mut g = Group::new(&[THIS, A, B]);
        g.fail(A, UpdateError::Download);
        assert_eq!(g.phase(), Some(UpdatePhase::Preparing), "others go on");
        g.stage(THIS, ComputerStage::Ready);
        g.stage(B, ComputerStage::Ready);
        assert_eq!(g.phase(), Some(UpdatePhase::Blocked));
        assert_eq!(
            g.shown(A),
            (ComputerStage::Failed, Some(UpdateError::Download))
        );
        assert_eq!(g.shown(B), (ComputerStage::Ready, None));
        for _ in 0..60 {
            g.ms += 1_000;
            g.stage(THIS, ComputerStage::Ready);
            g.stage(B, ComputerStage::Ready);
            g.fail(A, UpdateError::Download);
        }
        assert_eq!(g.phase(), Some(UpdatePhase::Blocked), "no way on by itself");
        assert_eq!(g.next_step(B), Some(UpdateStep::Hold));
        g
    }

    #[test]
    fn blocked_then_retry() {
        let mut g = blocked();
        g.input(Input::Retry);
        assert_eq!(g.phase(), Some(UpdatePhase::Preparing));
        let attempt = |g: &Group, key: &str| {
            let (_, order) = g.orders.iter().find(|(to, _)| to == key).unwrap();
            (order.step, order.attempt)
        };
        assert_eq!(attempt(&g, A), (UpdateStep::Prepare, 2));
        assert_eq!(attempt(&g, B), (UpdateStep::Prepare, 1), "stays ready");
        // A late report about the first attempt does not count.
        g.fail(A, UpdateError::Download);
        assert_eq!(g.phase(), Some(UpdatePhase::Preparing));
        g.say(A, |s| s.attempt = 2);
        assert_eq!(g.phase(), Some(UpdatePhase::Countdown { secs: 10 }));
    }

    #[test]
    fn blocked_then_without_the_failed_one() {
        let mut g = blocked();
        g.input(Input::WithoutFailed);
        assert_eq!(g.phase(), Some(UpdatePhase::Countdown { secs: 10 }));
        assert_eq!(g.step(A), Some(UpdateStep::Cancel));
        g.say(A, |s| (s.run, s.stage) = (0, ComputerStage::Idle));
        g.wait(10_000, &[THIS, B]);
        assert_eq!(g.next_step(B), Some(UpdateStep::Install));
        assert_eq!(g.step(A), None);
        // It stays in the results.
        let failed = (ComputerStage::Failed, Some(UpdateError::Download));
        assert_eq!(g.shown(A), failed);
        let record = &g.saves[0].computers[1];
        assert_eq!(record.outcome, Outcome::Failed);
        assert_eq!(record.error, Some(UpdateError::Download));
    }

    #[test]
    fn blocked_then_cancel() {
        let mut g = blocked();
        g.input(Input::Cancel);
        assert_eq!(g.phase(), None);
        for key in [THIS, A, B] {
            assert_eq!(g.step(key), Some(UpdateStep::Cancel));
        }
    }

    #[test]
    fn without_failed_ends_when_nobody_is_left() {
        let mut g = Group::new(&[THIS]);
        g.fail(THIS, UpdateError::NoSpace);
        assert_eq!(g.phase(), Some(UpdatePhase::Blocked));
        g.input(Input::WithoutFailed);
        assert_eq!(g.phase(), None);
    }

    #[test]
    fn a_short_absence_while_preparing_is_ignored_and_a_long_one_is_not() {
        let mut g = Group::new(&[THIS, A]);
        g.stage(THIS, ComputerStage::Ready);
        g.stage(A, ComputerStage::Downloading);
        g.online(A, false);
        assert_eq!(g.step(A), None, "nobody there to get orders");
        g.wait(14_500, &[THIS]);
        assert_eq!(g.phase(), Some(UpdatePhase::Preparing));
        g.online(A, true);
        assert_eq!(g.step(A), Some(UpdateStep::Prepare), "told at once");
        g.stage(A, ComputerStage::Downloading);
        g.online(A, false);
        g.wait(15_000, &[THIS]);
        assert_eq!(g.phase(), Some(UpdatePhase::Blocked));
        assert_eq!(
            g.shown(A),
            (ComputerStage::Failed, Some(UpdateError::Offline))
        );
    }

    #[test]
    fn a_computer_that_stops_answering_counts_as_offline() {
        let mut g = Group::new(&[THIS, A]);
        g.wait(15_000, &[THIS]);
        assert_eq!(g.phase(), Some(UpdatePhase::Blocked));
        assert_eq!(g.shown(A).1, Some(UpdateError::Offline));
    }

    #[test]
    fn leaving_during_the_countdown_stops_it() {
        let mut g = Group::new(&[THIS, A]);
        g.stage(THIS, ComputerStage::Ready);
        g.stage(A, ComputerStage::Ready);
        g.wait(3_000, &[THIS, A]);
        g.online(A, false);
        assert_eq!(g.phase(), Some(UpdatePhase::Blocked));
        assert_eq!(g.shown(A).1, Some(UpdateError::Offline));
        // Back and still ready: the user decides, and it need not start over.
        g.online(A, true);
        g.stage(A, ComputerStage::Ready);
        assert_eq!(g.phase(), Some(UpdatePhase::Blocked));
        assert_eq!(g.shown(A), (ComputerStage::Ready, None));
        g.input(Input::Retry);
        assert_eq!(g.phase(), Some(UpdatePhase::Countdown { secs: 10 }));
    }

    #[test]
    fn giving_up_what_was_ready_stops_the_countdown() {
        let mut g = Group::new(&[THIS, A]);
        g.stage(THIS, ComputerStage::Ready);
        g.stage(A, ComputerStage::Ready);
        g.say(A, |s| (s.run, s.stage) = (0, ComputerStage::Idle));
        assert_eq!(g.phase(), Some(UpdatePhase::Blocked));
        assert_eq!(g.shown(A).1, Some(UpdateError::Interrupted));
    }

    #[test]
    fn a_run_without_this_computer_goes_on_in_place() {
        let mut g = Group::installing(&[A]);
        assert_eq!(g.next_step(A), Some(UpdateStep::Install));
        g.stage(A, ComputerStage::Installing);
        g.online(A, false);
        g.wait(20_000, &[]);
        g.online(A, true);
        // The new version runs, but may still turn out not to work.
        g.say(A, |s| {
            (s.version, s.stage) = (Some(v("0.21.0")), ComputerStage::Installing);
        });
        assert_eq!(g.phase(), Some(UpdatePhase::Installing));
        g.say(A, |s| {
            (s.version, s.stage) = (Some(v("0.21.0")), ComputerStage::Done);
        });
        assert_eq!(g.phase(), Some(UpdatePhase::Finished));
        assert_eq!(g.shown(A), (ComputerStage::Done, None));
        assert_eq!(g.saves.last().unwrap().phase, RunPhase::Finished);
        g.wait(2_000, &[]);
        assert!(g.orders.is_empty());
    }

    /// US3-5, and after a restart: the results come in one by one.
    #[test]
    fn a_restored_run_collects_the_results() {
        let g = Group::installing(&[THIS, A, B]);
        let record = g.saves[0].clone();
        let clock = Clock {
            ms: 0,
            unix: record.started + 20,
        };
        let run = GroupRun::restore(record, clock).unwrap();
        let mut g = Group {
            run,
            ms: 0,
            orders: Vec::new(),
            saves: Vec::new(),
            disk: true,
        };
        g.say(THIS, |s| {
            (s.attempt, s.version, s.stage) = (0, Some(v("0.21.0")), ComputerStage::Done);
        });
        g.online(A, true);
        g.say(A, |s| {
            (s.attempt, s.stage) = (0, ComputerStage::RolledBack);
            s.error = Some(UpdateError::DidNotStart);
        });
        assert_eq!(g.phase(), Some(UpdatePhase::Installing));
        assert_eq!(g.shown(B).0, ComputerStage::Installing);
        g.wait(179_500, &[]);
        assert_eq!(g.phase(), Some(UpdatePhase::Installing));
        g.wait(500, &[]);
        assert_eq!(g.phase(), Some(UpdatePhase::Finished));
        assert_eq!(g.shown(THIS), (ComputerStage::Done, None));
        assert_eq!(
            g.shown(A),
            (ComputerStage::RolledBack, Some(UpdateError::DidNotStart))
        );
        assert_eq!(
            g.shown(B),
            (ComputerStage::Failed, Some(UpdateError::Missing))
        );
        // Better late than never.
        g.online(B, true);
        g.say(B, |s| {
            (s.run, s.version, s.stage) = (0, Some(v("0.21.0")), ComputerStage::Idle);
        });
        assert_eq!(g.shown(B), (ComputerStage::Done, None));
        let saved = g.saves.last().unwrap();
        assert_eq!(saved.computers[2].outcome, Outcome::Done);
        // The results are still there after another start.
        let run = GroupRun::restore(saved.clone(), clock).unwrap();
        assert_eq!(run.phase(0), Some(UpdatePhase::Finished));
    }

    #[test]
    fn a_computer_cut_off_before_the_swap_is_interrupted() {
        let g = Group::installing(&[THIS]);
        let record = g.saves[0].clone();
        let clock = Clock {
            ms: 0,
            unix: record.started + 60,
        };
        let mut run = GroupRun::restore(record.clone(), clock).unwrap();
        let status = Status {
            run: 0,
            attempt: 0,
            version: Some(v("0.20.0")),
            stage: ComputerStage::Idle,
            percent: 0,
            error: None,
            transferring: false,
        };
        let from = THIS.to_owned();
        run.handle(Input::Report { from, status }, clock);
        assert_eq!(run.phase(0), Some(UpdatePhase::Finished));
        let error = run.shown(THIS, 0).unwrap().error;
        assert_eq!(error, Some(UpdateError::Interrupted));
        // Not picked up again much later.
        let late = Clock {
            unix: record.started + RECORD_MAX_SECS + 1,
            ..clock
        };
        assert!(GroupRun::restore(record, late).is_none());
    }

    #[test]
    fn repeated_reports_change_nothing_and_orders_come_once_a_second() {
        let mut g = Group::new(&[THIS, A]);
        for _ in 0..5 {
            g.stage(A, ComputerStage::Downloading);
            assert!(g.orders.is_empty());
        }
        g.ms += 1_000;
        g.input(Input::Tick);
        assert_eq!(g.orders.len(), 2);
    }
}
