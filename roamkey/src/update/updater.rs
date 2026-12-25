//! Updates as the service sees them: it passes on what happens and carries
//! out the [`Output`]s. Looks for new versions, leads or follows a run, and
//! puts together what the frontends show.

use std::collections::{HashMap, HashSet, VecDeque};

use ring::rand::{SecureRandom, SystemRandom};
use roamkey_ipc::update::{
    ComputerStage, UpdateCheck, UpdateComputer, UpdateError, UpdateLead, UpdateOffer, UpdatePhase,
    UpdatePlan, UpdateRun, UpdateSupport, UpdateView,
};
use roamkey_proto::{
    UPDATE_FLAG_NEEDS_PERMISSION, UPDATE_FLAG_TRANSFERRING, UpdateOrder, UpdateReport, UpdateStep,
};
use tokio::{
    sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel},
    task::spawn_local,
};

use super::{
    feed::{Feed, Release},
    group_run::{Clock, Effect, GroupRun, Input, Status, THIS},
    install::{Startup, journal::Relaunch},
    local::{Backend, Known, Local, Past, System},
    store::{RunRecord, State},
    version::Version,
};

/// Time between two automatic checks.
const CHECK_SECS: u64 = 24 * 60 * 60;
/// After a failed automatic check: soon once, the network may not have been
/// up yet, then every hour.
const RETRY_SECS: [u64; 2] = [60, 60 * 60];
const QUERY_MS: u64 = 30_000;
/// Without an answer, ask again after this time, so many times.
const REPEAT_MS: u64 = 2_000;
const MAX_REPEATS: u32 = 5;
/// How long a host counts as leading after its last order.
const LEAD_MS: u64 = 40_000;
/// How long a frontend has to say that it shows a new version.
const NOTICE_DELAY_MS: u64 = 10_000;
/// The new version counts as working after running this long (U09).
const CONFIRM_MS: u64 = 3_000;
/// Capture and emulation may take this long to start.
const PERMISSION_MS: u64 = 5_000;

/// Something finished in the background.
pub(crate) enum Event {
    /// Genuine information about new versions.
    Feed {
        text: String,
        feed: Feed,
    },
    Checked(Result<(String, Feed), UpdateError>),
    /// The state of [`Local`] changed.
    Local,
    /// The program that replaces this one is running.
    Launched,
    RunSaved(bool),
    Confirmed(bool),
}

/// What the service has to do.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Output {
    /// To a computer this one controls, by fingerprint.
    Order {
        to: String,
        order: UpdateOrder,
    },
    /// To the host of this computer, by fingerprint.
    Report {
        to: String,
        report: UpdateReport,
    },
    View(Box<UpdateView>),
    /// Show a system notification; `host` is where to update.
    Notify {
        version: String,
        host: Option<String>,
    },
    /// End the program, and its frontend, now.
    Quit,
}

/// The user's settings (data-model D06).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Settings {
    pub(crate) auto_check: bool,
    pub(crate) skip: Option<String>,
}

/// A connection with a computer that said what it supports.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Link {
    /// Differs for every connection.
    pub(crate) session: u64,
    /// It announced `CAP_UPDATE_V1`.
    pub(crate) updates: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Member {
    /// Normalized fingerprint, or the tile key of a computer without one.
    pub(crate) key: String,
    pub(crate) name: String,
    pub(crate) link: Option<Link>,
}

/// The surroundings, passed in with every tick.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Situation {
    pub(crate) name: String,
    pub(crate) fingerprint: String,
    /// The computers this one controls.
    pub(crate) members: Vec<Member>,
    /// Fingerprint and name of the host this computer belongs to.
    pub(crate) host: Option<(String, String)>,
    /// Files or long texts are being transferred.
    pub(crate) transferring: bool,
    /// The system does not let RoamKey do its part here.
    pub(crate) denied: bool,
    pub(crate) frontends: usize,
}

/// What is known about a computer this one controls.
#[derive(Debug, Default)]
struct Peer {
    session: Option<u64>,
    /// The last one of this connection.
    report: Option<UpdateReport>,
    asked: Option<u64>,
    /// Queries since the last answer.
    unanswered: u32,
}

/// The host as it showed itself by its orders.
#[derive(Debug)]
struct Host {
    fingerprint: String,
    /// When it last said that it can lead an update.
    led: Option<u64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LastCheck {
    Never,
    Done,
    Failed(UpdateError),
}

/// A file to write; one at a time and in order.
enum Write {
    State(State),
    Run(Option<RunRecord>),
}

pub(crate) struct Updater<B = System> {
    backend: B,
    current: Version,
    support: UpdateSupport,
    settings: Settings,
    state: State,
    feed: Option<Feed>,
    last_check: LastCheck,
    checking: bool,
    /// The user is waiting for the check.
    manual: bool,
    /// Unix seconds.
    next_check: u64,
    failures: usize,
    situation: Situation,
    peers: HashMap<String, Peer>,
    host: Option<Host>,
    local: Local<B>,
    run: Option<GroupRun>,
    /// Number of the last report sent.
    rev: u32,
    /// A new version and when to notify the user of it.
    notice: Option<(Version, u64)>,
    /// First tick.
    since: Option<u64>,
    denied_since: Option<u64>,
    needs_permission: bool,
    /// The installation to confirm needs a frontend first.
    needs_frontend: bool,
    confirming: bool,
    quitting: bool,
    shown: Option<UpdateView>,
    out: VecDeque<Output>,
    writes: UnboundedSender<Write>,
    tx: UnboundedSender<Event>,
    rx: UnboundedReceiver<Event>,
}

impl<B: Backend> Updater<B> {
    /// Must be called within a `LocalSet`.
    pub(crate) async fn new(
        backend: B,
        current: Version,
        settings: Settings,
        clock: Clock,
    ) -> Self {
        let loaded = backend.load().await;
        let support = if backend.has_keys() {
            loaded.support
        } else {
            UpdateSupport::NoKeys
        };
        log::info!("version {current}; can update itself: {support:?}");
        let state = loaded.state;
        let feed = state
            .feed
            .as_deref()
            .filter(|_| backend.has_keys())
            .and_then(|text| backend.open_feed(text, state.seen_sequence));
        let needs_frontend = matches!(
            &loaded.startup,
            Startup::Confirm(journal) if matches!(journal.relaunch, Relaunch::App { .. })
        );
        let past = Past::new(loaded.startup, clock.unix);
        let run = loaded
            .run
            .and_then(|record| GroupRun::restore(record, clock));
        let (tx, rx) = unbounded_channel();
        let (writes, queue) = unbounded_channel();
        spawn_local(write_files(backend.clone(), queue, tx.clone()));
        Self {
            local: Local::new(backend.clone(), current, past, tx.clone()),
            backend,
            current,
            support,
            settings,
            state,
            feed,
            last_check: LastCheck::Never,
            checking: false,
            manual: false,
            next_check: clock.unix,
            failures: 0,
            situation: Situation::default(),
            peers: HashMap::new(),
            host: None,
            run,
            rev: 0,
            notice: None,
            since: None,
            denied_since: None,
            needs_permission: false,
            needs_frontend,
            confirming: false,
            quitting: false,
            shown: None,
            out: VecDeque::new(),
            writes,
            tx,
            rx,
        }
    }

    /// Something to pass to [`Self::on_event`]. Cancel-safe.
    pub(crate) async fn event(&mut self) -> Event {
        self.rx.recv().await.expect("this holds a sender")
    }

    /// The next thing to do. Ask again until there is nothing left, after
    /// every call of the other methods.
    pub(crate) fn output(&mut self) -> Option<Output> {
        self.out.pop_front()
    }

    /// Everything, for a frontend that has just connected.
    pub(crate) fn view(&self, clock: Clock) -> UpdateView {
        self.compose(clock)
    }

    // ----- what happens -----------------------------------------------

    pub(crate) fn on_event(&mut self, event: Event, clock: Clock) {
        match event {
            Event::Feed { text, feed } => self.adopt(text, feed, clock),
            Event::Checked(result) => self.checked(result, clock),
            Event::Local => {
                self.report_this(clock);
                self.report_to_host(None);
            }
            Event::Launched => {
                log::info!("handing over to the new version");
                self.quitting = true;
                self.out.push_back(Output::Quit);
            }
            Event::RunSaved(saved) => self.drive(Input::Saved(saved), clock),
            Event::Confirmed(works) => {
                self.confirming = false;
                if let Some(past) = self.local.past.as_mut().filter(|_| works) {
                    log::info!("the new version works");
                    past.stage = ComputerStage::Done;
                }
                self.report_this(clock);
                self.report_to_host(None);
            }
        }
        self.refresh(clock);
    }

    /// Call at least twice a second.
    pub(crate) fn tick(&mut self, situation: Situation, clock: Clock) {
        if self.quitting {
            return;
        }
        self.since.get_or_insert(clock.ms);
        self.situate(situation, clock);
        self.confirm(clock);
        self.local.tick(clock);
        if self.settings.auto_check && self.backend.has_keys() && self.check_is_due(clock.unix) {
            self.start_check(clock);
        }
        self.report_this(clock);
        self.drive(Input::Tick, clock);
        self.query(clock);
        self.refresh(clock);
        self.notify(clock);
    }

    /// `order` from the host with that fingerprint. The caller made sure that
    /// it is the one this computer belongs to.
    pub(crate) fn on_order(&mut self, from: &str, order: &UpdateOrder, clock: Clock) {
        if self.host.as_ref().is_none_or(|h| h.fingerprint != from) {
            self.host = Some(Host {
                fingerprint: from.to_owned(),
                led: None,
            });
        }
        if let Some(host) = &mut self.host {
            host.led = order.can_lead.then_some(clock.ms);
        }
        let name = match &self.situation.host {
            Some((fingerprint, name)) if fingerprint == from => name.clone(),
            _ => String::new(),
        };
        let refused = self.order_this(order, Some(&name), clock);
        self.report_to_host(refused.map(|error| (order, error)));
        if order.step == UpdateStep::Query {
            // Not waiting for the result of an installation, or not anymore.
            self.local.acknowledge();
        }
        self.refresh(clock);
    }

    /// `report` from the computer with that fingerprint, which the caller
    /// made sure is controlled by this one.
    pub(crate) fn on_report(&mut self, from: &str, report: UpdateReport, clock: Clock) {
        let peer = self.peers.entry(from.to_owned()).or_default();
        if peer
            .report
            .as_ref()
            .is_some_and(|last| report.rev <= last.rev)
        {
            log::debug!("ignoring a report that arrived late");
            return;
        }
        peer.unanswered = 0;
        let status = Status {
            run: report.run,
            attempt: report.attempt,
            version: report.version.parse().ok(),
            stage: stage_of(&report),
            percent: report.percent,
            error: UpdateError::from_code(report.error),
            transferring: report.flags & UPDATE_FLAG_TRANSFERRING != 0,
        };
        peer.report = Some(report);
        let from = from.to_owned();
        self.drive(Input::Report { from, status }, clock);
        self.refresh(clock);
    }

    // ----- what the user asks for ---------------------------------------

    pub(crate) fn check_now(&mut self, clock: Clock) {
        if self.backend.has_keys() {
            self.manual = true;
            self.start_check(clock);
        } else {
            self.last_check = LastCheck::Failed(UpdateError::NoInfo);
        }
        self.refresh(clock);
    }

    pub(crate) fn start(&mut self, version: &str, situation: Situation, clock: Clock) {
        // Who is there right now, not at the last tick.
        self.situate(situation, clock);
        if let Err(why) = self.try_start(version, clock) {
            log::warn!("not updating to {version:?}: {why}");
        }
        self.refresh(clock);
    }

    fn try_start(&mut self, version: &str, clock: Clock) -> Result<(), &'static str> {
        if let UpdateLead::Host { .. } = self.lead(clock.ms) {
            return Err("the host of this computer is there to do it");
        }
        if !self.can_lead() {
            return Err("this computer cannot lead an update");
        }
        if self.run.as_ref().is_some_and(GroupRun::active) || self.local.installing() {
            return Err("an update is going on");
        }
        let version: Version = version.parse().map_err(|_| "not a version")?;
        // Not only the newest one: another one may have come out since the
        // user was shown this.
        if self.release(version).is_none() {
            return Err("it is not offered");
        }
        let computers: Vec<_> = self
            .computers(Some(version), clock.ms)
            .into_iter()
            .filter(|computer| computer.plan == UpdatePlan::Update)
            .map(|computer| {
                let key = if computer.this {
                    THIS.to_owned()
                } else {
                    computer.key
                };
                (key, computer.name)
            })
            .collect();
        if computers.is_empty() {
            return Err("no computer can be updated");
        }
        let id = random_id();
        log::info!(
            "updating {} computers to {version} (run {id:016x})",
            computers.len()
        );
        // The result of the previous one is not needed anymore.
        if self.run.take().is_some() {
            self.write(Write::Run(None));
        }
        self.local.past = None;
        self.run = Some(GroupRun::new(id, version, computers, clock.ms));
        self.drive(Input::Tick, clock);
        Ok(())
    }

    pub(crate) fn retry(&mut self, clock: Clock) {
        self.drive(Input::Retry, clock);
        self.refresh(clock);
    }

    pub(crate) fn without_failed(&mut self, clock: Clock) {
        self.drive(Input::WithoutFailed, clock);
        self.refresh(clock);
    }

    pub(crate) fn cancel(&mut self, clock: Clock) {
        self.drive(Input::Cancel, clock);
        self.refresh(clock);
    }

    pub(crate) fn dismiss(&mut self, clock: Clock) {
        if self.run.as_ref().is_some_and(|run| !run.active()) {
            self.run = None;
            self.write(Write::Run(None));
        }
        if !self.local.installing() {
            self.local.past = None;
        }
        self.refresh(clock);
    }

    pub(crate) fn set_settings(&mut self, settings: Settings, clock: Clock) {
        if settings.auto_check && !self.settings.auto_check {
            self.next_check = match self.state.last_check {
                Some(last) if last <= clock.unix => last.saturating_add(CHECK_SECS),
                _ => clock.unix,
            };
        }
        self.settings = settings;
        self.refresh(clock);
    }

    /// A frontend shows `version` to the user.
    pub(crate) fn seen(&mut self, version: &str) {
        if let Ok(version) = version.parse() {
            self.set_notified(version);
        }
    }

    // ----- looking for new versions ---------------------------------------

    fn check_is_due(&self, unix: u64) -> bool {
        // Wall-clock time, which goes on while the computer sleeps. If it was
        // set back a lot, do not wait for it to catch up.
        unix >= self.next_check || self.next_check - unix > CHECK_SECS
    }

    fn start_check(&mut self, clock: Clock) {
        if self.checking {
            return;
        }
        self.checking = true;
        // Not before the next try is due, whatever becomes of this one.
        self.next_check = clock.unix + RETRY_SECS[1];
        let (backend, tx) = (self.backend.clone(), self.tx.clone());
        let seen = self.state.seen_sequence;
        spawn_local(async move {
            let result = backend.fetch_feed(seen, None).await;
            let _ = tx.send(Event::Checked(result));
        });
    }

    fn checked(&mut self, result: Result<(String, Feed), UpdateError>, clock: Clock) {
        self.checking = false;
        let manual = std::mem::take(&mut self.manual);
        match result {
            Ok((text, feed)) => {
                log::info!(
                    "newest version is {} (information {})",
                    feed.latest().version,
                    feed.sequence
                );
                self.adopt(text, feed, clock);
            }
            Err(error) => {
                let wait = RETRY_SECS[self.failures.min(RETRY_SECS.len() - 1)];
                self.failures += 1;
                self.next_check = clock.unix + wait;
                log::warn!("could not look for a new version: {error:?}");
                // Only somebody who asked wants to know.
                if manual {
                    self.last_check = LastCheck::Failed(error);
                }
            }
        }
    }

    fn adopt(&mut self, text: String, feed: Feed, clock: Clock) {
        self.last_check = LastCheck::Done;
        self.failures = 0;
        self.next_check = clock.unix + CHECK_SECS;
        self.state.last_check = Some(clock.unix);
        if feed.sequence >= self.state.seen_sequence {
            self.state.seen_sequence = feed.sequence;
            self.state.feed = Some(text);
            self.feed = Some(feed);
        }
        self.write(Write::State(self.state.clone()));
    }

    fn release(&self, version: Version) -> Option<&Release> {
        self.feed.as_ref()?.release(version)
    }

    fn latest(&self) -> Option<&Release> {
        self.feed.as_ref().map(Feed::latest)
    }

    // ----- running updates ------------------------------------------------

    /// Pass `input` to the run, and carry out what comes of it.
    fn drive(&mut self, input: Input, clock: Clock) {
        let mut inputs = VecDeque::from([input]);
        while let Some(input) = inputs.pop_front() {
            let Some(run) = &mut self.run else {
                return;
            };
            let effects = run.handle(input, clock);
            let over = run.over(clock.ms);
            for effect in effects {
                match effect {
                    Effect::Order { to, order } if to == THIS => {
                        let refused = self.order_this(&order, None, clock);
                        let status = self.status(refused.map(|error| (&order, error)));
                        inputs.push_back(Input::Report { from: to, status });
                    }
                    Effect::Order { to, mut order } => {
                        order.can_lead = self.can_lead();
                        self.out.push_back(Output::Order { to, order });
                    }
                    Effect::Save(record) => self.write(Write::Run(Some(record))),
                }
            }
            if over {
                self.run = None;
            }
        }
    }

    fn order_this(
        &mut self,
        order: &UpdateOrder,
        host: Option<&str>,
        clock: Clock,
    ) -> Option<UpdateError> {
        let known = Known {
            seen_sequence: self.state.seen_sequence,
            feed: self.feed.as_ref(),
        };
        self.local.order(order, host, known, clock.ms)
    }

    /// The state of this computer, or that it refuses an order.
    fn status(&self, refused: Option<(&UpdateOrder, UpdateError)>) -> Status {
        let part = self.local.part();
        let status = Status {
            run: part.run,
            attempt: part.attempt,
            version: Some(self.current),
            stage: part.stage,
            percent: part.percent,
            error: part.error,
            transferring: self.situation.transferring,
        };
        match refused {
            Some((order, error)) => Status {
                run: order.run,
                attempt: order.attempt,
                stage: ComputerStage::Failed,
                percent: 0,
                error: Some(error),
                ..status
            },
            None => status,
        }
    }

    fn report_this(&mut self, clock: Clock) {
        let from = THIS.to_owned();
        let status = self.status(None);
        self.drive(Input::Report { from, status }, clock);
    }

    /// Only a host that has sent an order understands reports.
    fn report_to_host(&mut self, refused: Option<(&UpdateOrder, UpdateError)>) {
        let Some(host) = &self.host else {
            return;
        };
        let to = host.fingerprint.clone();
        let status = self.status(refused);
        self.rev = self.rev.wrapping_add(1);
        let mut flags = 0;
        if status.transferring {
            flags |= UPDATE_FLAG_TRANSFERRING;
        }
        if self.needs_permission {
            flags |= UPDATE_FLAG_NEEDS_PERMISSION;
        }
        let report = UpdateReport {
            run: status.run,
            attempt: status.attempt,
            rev: self.rev,
            version: self.current.to_string(),
            support: self.support.code(),
            state: status.stage.code(),
            percent: status.percent,
            error: status.error.map_or(0, UpdateError::code),
            flags,
        };
        self.out.push_back(Output::Report { to, report });
    }

    /// Take over the surroundings and tell the run who is there.
    fn situate(&mut self, situation: Situation, clock: Clock) {
        self.situation = situation;
        self.denied_since = match self.denied_since {
            _ if !self.situation.denied => None,
            None => Some(clock.ms),
            since => since,
        };
        // Not while capture and emulation are still starting.
        self.needs_permission = self
            .denied_since
            .is_some_and(|since| clock.ms.saturating_sub(since) >= PERMISSION_MS);
        let host = self.situation.host.as_ref().map(|(fp, _)| fp);
        if self
            .host
            .as_ref()
            .is_some_and(|h| Some(&h.fingerprint) != host)
        {
            self.host = None;
        }
        let members = &self.situation.members;
        let known: HashSet<&str> = members.iter().map(|m| m.key.as_str()).collect();
        self.peers.retain(|key, _| known.contains(key.as_str()));
        let mut online = HashSet::new();
        for member in members {
            let peer = self.peers.entry(member.key.clone()).or_default();
            let session = member.link.map(|link| link.session);
            if peer.session != session {
                *peer = Peer {
                    session,
                    ..Peer::default()
                };
            }
            if member.link.is_some_and(|link| link.updates) {
                online.insert(member.key.clone());
            }
        }
        let others: Vec<String> = match &self.run {
            Some(run) => run.others().map(str::to_owned).collect(),
            None => return,
        };
        for key in others {
            let online = online.contains(&key);
            self.drive(Input::Online { key, online }, clock);
        }
    }

    /// Ask the computers that no run directs how they are.
    fn query(&mut self, clock: Clock) {
        let can_lead = self.can_lead();
        for member in &self.situation.members {
            let directed = self
                .run
                .as_ref()
                .is_some_and(|run| run.directs(&member.key));
            if directed || !member.link.is_some_and(|link| link.updates) {
                continue;
            }
            let Some(peer) = self.peers.get_mut(&member.key) else {
                continue;
            };
            let wait = match peer.unanswered {
                1..=MAX_REPEATS => REPEAT_MS,
                _ => QUERY_MS,
            };
            if peer
                .asked
                .is_some_and(|asked| clock.ms.saturating_sub(asked) < wait)
            {
                continue;
            }
            peer.asked = Some(clock.ms);
            peer.unanswered += 1;
            let order = UpdateOrder {
                run: 0,
                attempt: 0,
                step: UpdateStep::Query,
                secs: 0,
                can_lead,
                version: String::new(),
            };
            let to = member.key.clone();
            self.out.push_back(Output::Order { to, order });
        }
    }

    /// Say that this version works once it does (U09).
    fn confirm(&mut self, clock: Clock) {
        let new = |past: &Past| past.stage == ComputerStage::Installing;
        let running = clock.ms.saturating_sub(self.since.unwrap_or(clock.ms));
        if self.confirming
            || !self.local.past.as_ref().is_some_and(new)
            || running < CONFIRM_MS
            || self.needs_frontend && self.situation.frontends == 0
        {
            return;
        }
        self.confirming = true;
        let (backend, tx) = (self.backend.clone(), self.tx.clone());
        spawn_local(async move {
            let result = backend.confirm().await;
            if let Err(error) = &result {
                log::error!("could not confirm the new version: {error:?}");
            }
            let _ = tx.send(Event::Confirmed(result.is_ok()));
        });
    }

    fn write(&self, write: Write) {
        let _ = self.writes.send(write);
    }

    // ----- what is shown ----------------------------------------------------

    /// macOS and Windows with release keys, wherever this copy is.
    fn can_lead(&self) -> bool {
        !matches!(
            self.support,
            UpdateSupport::Platform | UpdateSupport::NoKeys
        )
    }

    fn lead(&self, now: u64) -> UpdateLead {
        let led = self.host.as_ref().and_then(|host| host.led);
        match (&self.situation.host, led) {
            (Some((_, name)), Some(at)) if now.saturating_sub(at) < LEAD_MS => {
                UpdateLead::Host { name: name.clone() }
            }
            _ => UpdateLead::Here,
        }
    }

    fn compose(&self, clock: Clock) -> UpdateView {
        let now = clock.ms;
        let latest = self.latest();
        let computers = self.computers(latest.map(|release| release.version), now);
        let old = |plan: UpdatePlan| matches!(plan, UpdatePlan::Update | UpdatePlan::Manual(_));
        let available = latest.is_some() && computers.iter().any(|c| old(c.plan));
        let too_old = computers.iter().any(|c| c.plan == UpdatePlan::TooOld);
        let offer = latest.filter(|_| available || too_old);
        let skipped = |release: &Release| {
            self.settings.skip.as_deref() == Some(release.version.to_string().as_str())
        };
        UpdateView {
            current: self.current.to_string(),
            auto_check: self.settings.auto_check,
            support: self.support,
            check: match self.last_check {
                _ if self.manual => UpdateCheck::Checking,
                LastCheck::Failed(error) => UpdateCheck::Failed(error),
                _ if available => UpdateCheck::Available,
                LastCheck::Never => UpdateCheck::Never,
                LastCheck::Done => UpdateCheck::UpToDate,
            },
            offer: offer.map(|release| UpdateOffer {
                version: release.version.to_string(),
                published: release.published.clone(),
                notes: release.notes.clone(),
                page: release.page.clone(),
                skipped: skipped(release),
            }),
            lead: self.lead(now),
            computers,
            run: self.run_shown(now),
        }
    }

    /// Whether RoamKey would update each computer to `target`.
    fn computers(&self, target: Option<Version>, now: u64) -> Vec<UpdateComputer> {
        let plan = |version: Option<Version>, support: UpdateSupport| match (version, target) {
            (_, None) => UpdatePlan::Current,
            // It has not answered yet, so a click now would leave it out.
            (None, _) => UpdatePlan::Offline,
            (Some(version), Some(target)) if version >= target => UpdatePlan::Current,
            _ if support != UpdateSupport::Yes => UpdatePlan::Manual(support),
            _ => UpdatePlan::Update,
        };
        let part = self.local.part();
        let past = self.past();
        let this = UpdateComputer {
            key: self.situation.fingerprint.clone(),
            name: self.situation.name.clone(),
            this: true,
            version: Some(self.current.to_string()),
            plan: plan(Some(self.current), self.support),
            in_run: self.local.led().is_some() || past.is_some(),
            stage: part.stage,
            percent: part.percent,
            error: part.error,
            needs_permission: self.needs_permission,
        };
        let this = match past {
            // Also after the host was told.
            Some(past) => UpdateComputer {
                stage: past.stage,
                error: past.error,
                ..this
            },
            None => this,
        };
        let others = self.situation.members.iter().map(|member| {
            let report = self
                .peers
                .get(&member.key)
                .and_then(|peer| peer.report.as_ref())
                .filter(|_| member.link.is_some());
            let version = report.and_then(|r| r.version.parse::<Version>().ok());
            let support = report
                .and_then(|r| UpdateSupport::from_code(r.support))
                .unwrap_or(UpdateSupport::Yes);
            UpdateComputer {
                key: member.key.clone(),
                name: member.name.clone(),
                this: false,
                version: version.map(|version| version.to_string()),
                plan: match member.link {
                    None => UpdatePlan::Offline,
                    Some(link) if !link.updates => UpdatePlan::TooOld,
                    Some(_) => plan(version, support),
                },
                in_run: false,
                stage: report.map_or(ComputerStage::Idle, stage_of),
                percent: report.map_or(0, |r| r.percent),
                error: report.and_then(|r| UpdateError::from_code(r.error)),
                needs_permission: report
                    .is_some_and(|r| r.flags & UPDATE_FLAG_NEEDS_PERMISSION != 0),
            }
        });
        let mut computers: Vec<_> = std::iter::once(this).chain(others).collect();
        let run = self.run.as_ref().filter(|run| run.phase(now).is_some());
        for computer in &mut computers {
            let key = if computer.this { THIS } else { &computer.key };
            if let Some(shown) = run.and_then(|run| run.shown(key, now)) {
                computer.in_run = true;
                computer.stage = shown.stage;
                computer.percent = shown.percent;
                computer.error = shown.error;
            }
        }
        computers
    }

    /// The last installation, if there is something to show. The result of a
    /// run that was started here is in its record, until dismissed.
    fn past(&self) -> Option<&Past> {
        let past = self.local.past.as_ref();
        past.filter(|p| p.started_by.is_some() || p.stage == ComputerStage::Installing)
    }

    fn run_shown(&self, now: u64) -> Option<UpdateRun> {
        if let Some(run) = &self.run {
            if let Some(phase) = run.phase(now) {
                return Some(UpdateRun {
                    version: run.version().to_string(),
                    started_by: None,
                    phase,
                });
            }
        }
        if let Some(led) = self.local.led() {
            return Some(UpdateRun {
                version: led.version.to_string(),
                started_by: Some(led.host),
                phase: match led.step {
                    _ if self.local.installing() => UpdatePhase::Installing,
                    (UpdateStep::Install, _) => UpdatePhase::Installing,
                    (UpdateStep::Countdown, secs) => UpdatePhase::Countdown { secs },
                    // All this computer can say about what the host waits for.
                    (UpdateStep::Hold, _) if self.situation.transferring => {
                        UpdatePhase::WaitingForFiles
                    }
                    _ => UpdatePhase::Preparing,
                },
            });
        }
        let past = self.past()?;
        Some(UpdateRun {
            version: past.version.to_string(),
            started_by: past.started_by.clone(),
            phase: match past.stage {
                ComputerStage::Installing => UpdatePhase::Installing,
                _ => UpdatePhase::Finished,
            },
        })
    }

    /// Send the view if it changed.
    fn refresh(&mut self, clock: Clock) {
        let view = self.compose(clock);
        if self.shown.as_ref() != Some(&view) {
            self.shown = Some(view.clone());
            self.out.push_back(Output::View(Box::new(view)));
        }
    }

    /// Tell the user about a new version, once, if no window did.
    fn notify(&mut self, clock: Clock) {
        let Some(view) = &self.shown else {
            return;
        };
        let version = match &view.offer {
            Some(offer) if !offer.skipped && view.check == UpdateCheck::Available => offer
                .version
                .parse::<Version>()
                .ok()
                .filter(|version| Some(*version) != self.state.notified),
            _ => None,
        };
        let Some(version) = version.filter(|_| self.run.is_none() && view.run.is_none()) else {
            self.notice = None;
            return;
        };
        match self.notice {
            Some((noticed, at)) if noticed == version => {
                // Elsewhere than on macOS a frontend has to show it.
                let possible = cfg!(target_os = "macos") || self.situation.frontends > 0;
                if clock.ms < at || !possible {
                    return;
                }
                let host = match &view.lead {
                    UpdateLead::Host { name } => Some(name.clone()),
                    UpdateLead::Here => None,
                };
                self.out.push_back(Output::Notify {
                    version: version.to_string(),
                    host,
                });
                self.set_notified(version);
            }
            _ => self.notice = Some((version, clock.ms + NOTICE_DELAY_MS)),
        }
    }

    fn set_notified(&mut self, version: Version) {
        self.notice = None;
        if self.state.notified != Some(version) {
            self.state.notified = Some(version);
            self.write(Write::State(self.state.clone()));
        }
    }
}

fn stage_of(report: &UpdateReport) -> ComputerStage {
    ComputerStage::from_code(report.state).unwrap_or(ComputerStage::Idle)
}

/// Never 0, which stands for no run.
fn random_id() -> u64 {
    let mut bytes = [0; 8];
    SystemRandom::new().fill(&mut bytes).expect("system RNG");
    u64::from_ne_bytes(bytes).max(1)
}

async fn write_files<B: Backend>(
    backend: B,
    mut queue: UnboundedReceiver<Write>,
    tx: UnboundedSender<Event>,
) {
    while let Some(write) = queue.recv().await {
        let result = match write {
            Write::State(state) => backend.save_state(state).await,
            Write::Run(run) => {
                let result = backend.save_run(run).await;
                let _ = tx.send(Event::RunSaved(result.is_ok()));
                result
            }
        };
        if let Err(e) = result {
            log::warn!("could not save the state of updates: {e}");
        }
    }
}

#[cfg(test)]
mod tests {
    use tokio::task::{LocalSet, yield_now};

    use super::*;
    use crate::update::{
        install::journal::{Journal, Status as JournalStatus},
        local::fake::{self, Fake, World},
    };

    const HOST: &str = "fp-host";
    const MEMBER: &str = "fp-member";

    /// A computer with an updater; time passes only when a test says so.
    struct Computer {
        world: Fake,
        updater: Updater<Fake>,
        clock: Clock,
        situation: Situation,
        /// Frames to other computers since they were last taken.
        frames: Vec<Output>,
        notices: Vec<(String, Option<String>)>,
        quit: bool,
    }

    fn situation(fingerprint: &str) -> Situation {
        Situation {
            name: format!("name of {fingerprint}"),
            fingerprint: fingerprint.into(),
            frontends: 1,
            ..Situation::default()
        }
    }

    fn member(key: &str, session: u64) -> Member {
        Member {
            key: key.into(),
            name: format!("name of {key}"),
            link: Some(Link {
                session,
                updates: true,
            }),
        }
    }

    impl Computer {
        async fn start(world: Fake, version: &str, situation: Situation) -> Self {
            let clock = Clock {
                ms: 0,
                unix: 2_000_000_000,
            };
            Self::start_at(world, version, situation, clock).await
        }

        async fn start_at(world: Fake, version: &str, situation: Situation, clock: Clock) -> Self {
            let settings = Settings {
                auto_check: true,
                skip: None,
            };
            let version = version.parse().unwrap();
            let updater = Updater::new(world.clone(), version, settings, clock).await;
            Self {
                world,
                updater,
                clock,
                situation,
                frames: Vec::new(),
                notices: Vec::new(),
                quit: false,
            }
        }

        /// One that has looked for new versions already.
        async fn checked(world: Fake, situation: Situation) -> Self {
            let mut computer = Self::start(world, "0.20.0", situation).await;
            computer.pass(500).await;
            computer
        }

        async fn settle(&mut self) {
            for _ in 0..30 {
                yield_now().await;
                while let Ok(event) = self.updater.rx.try_recv() {
                    self.updater.on_event(event, self.clock);
                }
            }
            while let Some(output) = self.updater.output() {
                match output {
                    Output::Order { .. } | Output::Report { .. } => self.frames.push(output),
                    Output::View(view) => assert_eq!(view.current, self.view().current),
                    Output::Notify { version, host } => self.notices.push((version, host)),
                    Output::Quit => self.quit = true,
                }
            }
        }

        /// Let time pass the way the service does.
        async fn pass(&mut self, ms: u64) {
            for _ in 0..ms / 500 {
                self.clock.ms += 500;
                if self.clock.ms.is_multiple_of(1_000) {
                    self.clock.unix += 1;
                }
                self.updater.tick(self.situation.clone(), self.clock);
                self.settle().await;
            }
        }

        fn view(&self) -> UpdateView {
            self.updater.view(self.clock)
        }

        fn world(&self) -> std::cell::RefMut<'_, World> {
            self.world.0.borrow_mut()
        }

        fn phase(&self) -> Option<UpdatePhase> {
            self.view().run.map(|run| run.phase)
        }

        async fn click(&mut self) {
            let version = self.view().offer.expect("an offer").version;
            self.updater
                .start(&version, self.situation.clone(), self.clock);
            self.settle().await;
        }

        /// An order of the host this computer belongs to.
        async fn ordered(&mut self, step: UpdateStep, can_lead: bool) {
            let order = UpdateOrder {
                run: u64::from(step != UpdateStep::Query) * 7,
                attempt: 1,
                step,
                secs: 0,
                can_lead,
                version: "0.21.0".into(),
            };
            self.updater.on_order(HOST, &order, self.clock);
            self.settle().await;
        }

        fn reports(&mut self) -> Vec<UpdateReport> {
            let frames = std::mem::take(&mut self.frames).into_iter();
            frames
                .filter_map(|frame| match frame {
                    Output::Report { report, .. } => Some(report),
                    _ => None,
                })
                .collect()
        }

        fn plans(&self) -> Vec<UpdatePlan> {
            self.view().computers.iter().map(|c| c.plan).collect()
        }
    }

    fn report(version: &str, rev: u32) -> UpdateReport {
        UpdateReport {
            run: 0,
            attempt: 0,
            rev,
            version: version.into(),
            support: 0,
            state: 0,
            percent: 0,
            error: 0,
            flags: 0,
        }
    }

    fn journal(status: JournalStatus, run: u64, started_by: Option<&str>, unix: u64) -> Journal {
        Journal {
            run,
            from_version: "0.20.0".parse().unwrap(),
            to_version: "0.21.0".parse().unwrap(),
            status,
            error: None,
            installed: "RoamKey".into(),
            staged: "RoamKey.new".into(),
            started_by: started_by.map(str::to_owned),
            relaunch: Relaunch::App {
                hidden: started_by.is_some(),
            },
            pids: Vec::new(),
            begun: true,
            reported: false,
            updated: unix,
        }
    }

    /// Runs a test with timers and tasks of its own.
    macro_rules! local_test {
        ($(#[$meta:meta])* $name:ident, $body:block) => {
            $(#[$meta])*
            #[tokio::test]
            async fn $name() {
                LocalSet::new().run_until(async $body).await;
            }
        };
    }

    local_test!(
        /// US1-1, US1-2 and US1-4.
        a_single_computer_is_offered_the_version_and_updated_on_a_click,
        {
            let mut c = Computer::checked(Fake::new(), situation(HOST)).await;
            c.pass(60_000).await;
            let view = c.view();
            assert_eq!(view.offer.as_ref().unwrap().version, "0.21.0");
            assert_eq!(view.check, UpdateCheck::Available);
            assert_eq!(view.current, "0.20.0");
            assert_eq!(view.run, None);
            // Nothing happens without a click.
            assert_eq!(c.world().fetches, 1);
            assert_eq!(c.world().downloads, 0);

            c.click().await;
            assert_eq!(c.phase(), Some(UpdatePhase::Countdown { secs: 10 }));
            c.pass(9_500).await;
            assert!(!c.quit);
            c.pass(2_000).await;
            assert!(c.quit);
            assert_eq!(c.world().launched.len(), 1);
            assert_eq!(c.world().launched[0].1, None);
            assert!(c.world().run.is_some(), "to go on after the restart");
        }
    );

    local_test!(
        /// US1-5, FR-003.
        a_failed_automatic_check_is_not_shown_and_repeated_later,
        {
            let world = Fake::new();
            world.0.borrow_mut().feed = Err(UpdateError::NoInfo);
            let mut c = Computer::checked(world, situation(HOST)).await;
            assert_eq!(c.view().check, UpdateCheck::Never);
            assert_eq!((c.view().offer, c.world().fetches), (None, 1));
            c.pass(59_000).await;
            assert_eq!(c.world().fetches, 1);
            c.pass(2_000).await;
            assert_eq!(c.world().fetches, 2);
            c.clock.unix += 3_500;
            c.pass(1_000).await;
            assert_eq!(c.world().fetches, 2);
            c.clock.unix += 100;
            c.world().feed = Ok(fake::feed(1, &["0.20.0"]));
            c.pass(1_000).await;
            assert_eq!(c.world().fetches, 3);
            assert_eq!(c.view().check, UpdateCheck::UpToDate);
            assert_eq!(c.view().offer, None);
            assert!(c.notices.is_empty());
        }
    );

    local_test!(
        /// US4-1, SC-005: two days without a request.
        turned_off_nothing_is_asked_by_itself,
        {
            let mut c = Computer::start(Fake::new(), "0.20.0", situation(HOST)).await;
            let off = Settings::default();
            c.updater.set_settings(off, c.clock);
            for _ in 0..48 * 60 {
                c.clock.unix += 60;
                c.clock.ms += 59_500;
                c.pass(500).await;
            }
            assert_eq!(c.world().fetches, 0);
            // Asking still works.
            c.updater.check_now(c.clock);
            assert_eq!(c.view().check, UpdateCheck::Checking);
            c.settle().await;
            assert_eq!(c.world().fetches, 1);
            assert_eq!(c.view().check, UpdateCheck::Available);
        }
    );

    local_test!(
        /// FR-001.
        checks_come_once_a_day_and_after_sleeping,
        {
            let mut c = Computer::checked(Fake::new(), situation(HOST)).await;
            assert_eq!(c.world().fetches, 1);
            // Asleep: the monotonic clock stands still.
            c.clock.unix += CHECK_SECS - 60;
            c.pass(1_000).await;
            assert_eq!(c.world().fetches, 1);
            c.clock.unix += 60;
            c.pass(1_000).await;
            assert_eq!(c.world().fetches, 2);
            // The clock was wrong before.
            c.clock.unix -= 10 * CHECK_SECS;
            c.pass(1_000).await;
            assert_eq!(c.world().fetches, 3);
        }
    );

    local_test!(
        /// US4-2.
        a_manual_check_has_one_of_three_results,
        {
            let mut c = Computer::checked(Fake::new(), situation(HOST)).await;
            for (feed, expected) in [
                (Ok(fake::feed(2, &["0.20.0"])), UpdateCheck::UpToDate),
                (Ok(fake::feed(3, &["0.22.0"])), UpdateCheck::Available),
                (
                    Err(UpdateError::NoInfo),
                    UpdateCheck::Failed(UpdateError::NoInfo),
                ),
                // Older than what was seen.
                (
                    Ok(fake::feed(1, &["0.23.0"])),
                    UpdateCheck::Failed(UpdateError::BadInfo),
                ),
            ] {
                c.world().feed = feed;
                c.updater.check_now(c.clock);
                c.settle().await;
                assert_eq!(c.view().check, expected);
            }
            assert_eq!(c.world().state.seen_sequence, 3);

            let world = Fake::new();
            world.0.borrow_mut().keys = false;
            let mut c = Computer::checked(world, situation(HOST)).await;
            assert_eq!(c.view().support, UpdateSupport::NoKeys);
            c.updater.check_now(c.clock);
            c.settle().await;
            let failed = UpdateCheck::Failed(UpdateError::NoInfo);
            assert_eq!((c.view().check, c.world().fetches), (failed, 0));
        }
    );

    local_test!(
        /// US4-3, US4-4, FR-007.
        each_version_is_notified_of_once_unless_seen_or_skipped,
        {
            let mut c = Computer::checked(Fake::new(), situation(HOST)).await;
            c.pass(9_000).await;
            assert!(c.notices.is_empty(), "a window may still show it");
            c.pass(120_000).await;
            assert_eq!(c.notices, [("0.21.0".to_owned(), None)]);
            // Not again after a restart either.
            let mut c = Computer::checked(c.world.clone(), situation(HOST)).await;
            c.pass(60_000).await;
            assert!(c.notices.is_empty());

            // A window shows the next one.
            c.world().feed = Ok(fake::feed(2, &["0.22.0"]));
            c.updater.check_now(c.clock);
            c.settle().await;
            c.pass(1_000).await;
            c.updater.seen("0.22.0");
            c.pass(60_000).await;
            assert!(c.notices.is_empty());

            // The one after that is skipped, and only that.
            let skip = Settings {
                auto_check: true,
                skip: Some("0.23.0".into()),
            };
            c.updater.set_settings(skip, c.clock);
            for (sequence, version, skipped) in [(3, "0.23.0", true), (4, "0.24.0", false)] {
                c.world().feed = Ok(fake::feed(sequence, &[version]));
                c.updater.check_now(c.clock);
                c.settle().await;
                c.pass(60_000).await;
                assert_eq!(c.view().offer.unwrap().skipped, skipped);
            }
            assert_eq!(c.notices, [("0.24.0".to_owned(), None)]);
        }
    );

    local_test!(
        /// US2-8, US2-9.
        a_controlled_computer_points_to_its_host_while_that_can_lead,
        {
            let mut belongs = situation(MEMBER);
            belongs.host = Some((HOST.into(), "studio".into()));
            let mut c = Computer::checked(Fake::new(), belongs).await;
            assert_eq!(c.view().lead, UpdateLead::Here, "no word from it yet");
            c.ordered(UpdateStep::Query, true).await;
            let lead = UpdateLead::Host {
                name: "studio".into(),
            };
            assert_eq!(c.view().lead, lead);
            c.click().await;
            assert_eq!((c.phase(), c.world().downloads), (None, 0));
            c.pass(20_000).await;
            let notice = ("0.21.0".to_owned(), Some("studio".to_owned()));
            assert_eq!(c.notices, [notice]);
            // It went away.
            c.pass(20_500).await;
            assert_eq!(c.view().lead, UpdateLead::Here);
            // Or runs Linux.
            c.ordered(UpdateStep::Query, true).await;
            c.ordered(UpdateStep::Query, false).await;
            assert_eq!(c.view().lead, UpdateLead::Here);
            c.click().await;
            assert_eq!(c.phase(), Some(UpdatePhase::Countdown { secs: 10 }));
            // Now the host has to wait.
            c.frames.clear();
            c.ordered(UpdateStep::Prepare, true).await;
            let busy = &c.reports()[0];
            assert_eq!((busy.run, busy.attempt), (7, 1));
            assert_eq!(busy.error, UpdateError::Busy.code());
        }
    );

    local_test!(
        /// US2-6, US2-7, FR-010.
        every_computer_is_listed_with_what_will_happen_to_it,
        {
            let mut group = situation(HOST);
            group.members = vec![
                member("old", 1),
                member("new", 2),
                member("linux", 3),
                member("before", 4),
                member("away", 5),
                member("silent", 6),
            ];
            group.members[3].link = Some(Link {
                session: 4,
                updates: false,
            });
            group.members[4].link = None;
            let mut c = Computer::checked(Fake::new(), group).await;
            let asked: Vec<_> = c
                .frames
                .iter()
                .filter_map(|frame| match frame {
                    Output::Order { to, order } if order.step == UpdateStep::Query => {
                        assert!(order.can_lead);
                        Some(to.as_str())
                    }
                    _ => None,
                })
                .collect();
            assert_eq!(asked, ["old", "new", "linux", "silent"]);
            c.updater.on_report("old", report("0.20.0", 1), c.clock);
            c.updater.on_report("new", report("0.21.0", 1), c.clock);
            let linux = UpdateReport {
                support: UpdateSupport::Platform.code(),
                ..report("0.20.0", 1)
            };
            c.updater.on_report("linux", linux, c.clock);
            let expected = [
                UpdatePlan::Update,
                UpdatePlan::Update,
                UpdatePlan::Current,
                UpdatePlan::Manual(UpdateSupport::Platform),
                UpdatePlan::TooOld,
                UpdatePlan::Offline,
                UpdatePlan::Offline,
            ];
            assert_eq!(c.plans(), expected);
            assert_eq!(c.view().computers[6].version, None, "unknown");
            assert!(c.view().computers[0].this);
            c.click().await;
            let view = c.view();
            let taking_part: Vec<bool> = view.computers.iter().map(|c| c.in_run).collect();
            assert_eq!(
                taking_part,
                [true, true, false, false, false, false, false]
            );
        }
    );

    local_test!(
        /// US2-6, FR-018: the host is new, a computer that was away is not.
        one_that_was_away_can_be_updated_later,
        {
            let mut group = situation(HOST);
            group.members = vec![member(MEMBER, 1)];
            group.members[0].link = None;
            let mut c = Computer::start(Fake::new(), "0.21.0", group).await;
            c.pass(1_000).await;
            assert_eq!(c.view().check, UpdateCheck::UpToDate);
            assert_eq!(c.plans(), [UpdatePlan::Current, UpdatePlan::Offline]);
            c.situation.members = vec![member(MEMBER, 2)];
            c.pass(500).await;
            c.updater.on_report(MEMBER, report("0.20.0", 1), c.clock);
            assert_eq!(c.view().check, UpdateCheck::Available);
            c.frames.clear();
            c.pass(5_000).await;
            assert_eq!(c.phase(), None, "not without a click");
            c.click().await;
            assert_eq!(c.phase(), Some(UpdatePhase::Preparing));
            let Some(Output::Order { to, order }) = c.frames.last() else {
                panic!("an order");
            };
            assert_eq!((to.as_str(), order.step), (MEMBER, UpdateStep::Prepare));
            assert_eq!(c.world().downloads, 0, "this one has it already");
        }
    );

    local_test!(late_and_repeated_reports_are_ignored, {
        let mut group = situation(HOST);
        group.members = vec![member(MEMBER, 1)];
        let mut c = Computer::checked(Fake::new(), group).await;
        let version = |c: &Computer| c.view().computers[1].version.clone();
        c.updater.on_report(MEMBER, report("0.20.0", 5), c.clock);
        c.updater.on_report(MEMBER, report("0.19.0", 4), c.clock);
        c.updater.on_report(MEMBER, report("0.19.0", 5), c.clock);
        assert_eq!(version(&c).as_deref(), Some("0.20.0"));
        // On another connection the numbers start over.
        c.situation.members = vec![member(MEMBER, 2)];
        c.pass(500).await;
        assert_eq!(version(&c), None);
        c.updater.on_report(MEMBER, report("0.21.0", 1), c.clock);
        assert_eq!(version(&c).as_deref(), Some("0.21.0"));
    });

    local_test!(a_computer_without_an_answer_is_asked_again, {
        let mut group = situation(HOST);
        group.members = vec![member(MEMBER, 1)];
        let mut c = Computer::checked(Fake::new(), group).await;
        c.pass(20_000).await;
        assert_eq!(c.frames.len(), 1 + MAX_REPEATS as usize);
        c.updater.on_report(MEMBER, report("0.20.0", 1), c.clock);
        c.frames.clear();
        c.pass(60_000).await;
        // Every 30 s, repeated while there is no answer to that.
        assert!(c.frames.len() <= 2 * (1 + MAX_REPEATS as usize));
        assert!(!c.frames.is_empty());
    });

    local_test!(a_failed_installation_leaves_this_version_running, {
        let world = Fake::new();
        world.0.borrow_mut().launch = Err(UpdateError::Install);
        let mut c = Computer::checked(world, situation(HOST)).await;
        c.click().await;
        c.pass(12_000).await;
        assert!(!c.quit);
        assert_eq!(c.phase(), Some(UpdatePhase::Finished));
        let this = &c.view().computers[0];
        assert_eq!(this.stage, ComputerStage::Failed);
        assert_eq!(this.error, Some(UpdateError::Install));
        assert_eq!(c.world().staged, 0);
        // Once more, without waiting for anything.
        c.world().launch = Ok(());
        c.click().await;
        c.pass(12_000).await;
        assert!(c.quit);
    });

    local_test!(the_new_version_is_confirmed_once_it_works, {
        let world = Fake::new();
        let unix = 2_000_000_000;
        world.0.borrow_mut().startup =
            Startup::Confirm(journal(JournalStatus::Starting, 7, Some("studio"), unix));
        let mut belongs = situation(MEMBER);
        belongs.host = Some((HOST.into(), "studio".into()));
        belongs.frontends = 0;
        let mut c = Computer::start(world, "0.21.0", belongs).await;
        c.pass(10_000).await;
        assert_eq!(c.world().confirmed, 0, "its window is missing");
        assert_eq!(c.phase(), Some(UpdatePhase::Installing));
        c.situation.frontends = 1;
        c.pass(500).await;
        assert_eq!(c.world().confirmed, 1);
        let run = c.view().run.unwrap();
        assert_eq!(run.started_by.as_deref(), Some("studio"));
        assert_eq!(run.phase, UpdatePhase::Finished);
        // Told until the host no longer waits for it.
        c.ordered(UpdateStep::Install, true).await;
        c.ordered(UpdateStep::Query, true).await;
        c.ordered(UpdateStep::Query, true).await;
        let told: Vec<_> = c.reports().iter().map(|r| (r.run, r.state)).collect();
        let done = (7, ComputerStage::Done.code());
        assert_eq!(told, [done, done, (0, ComputerStage::Idle.code())]);
        // Still shown here, until dismissed.
        assert_eq!(c.view().computers[0].stage, ComputerStage::Done);
        c.updater.dismiss(c.clock);
        assert_eq!(c.view().run, None);
        assert_eq!(c.view().computers[0].stage, ComputerStage::Idle);
    });

    local_test!(a_missing_permission_is_reported_after_a_moment, {
        let mut c = Computer::checked(Fake::new(), situation(MEMBER)).await;
        c.situation.denied = true;
        c.pass(5_000).await;
        assert!(!c.view().computers[0].needs_permission);
        c.pass(500).await;
        assert!(c.view().computers[0].needs_permission);
        c.situation.denied = false;
        c.pass(500).await;
        assert!(!c.view().computers[0].needs_permission);
    });

    /// A host and a computer it controls, with a network that loses frames.
    struct Pair {
        host: Computer,
        member: Computer,
        /// Every so many frames one is lost; the others arrive twice.
        lose: usize,
        sent: usize,
        connected: bool,
    }

    impl Pair {
        async fn new(lose: usize) -> Self {
            let mut leads = situation(HOST);
            leads.members = vec![member(MEMBER, 1)];
            let mut belongs = situation(MEMBER);
            belongs.host = Some((HOST.into(), "studio".into()));
            Self {
                host: Computer::start(Fake::new(), "0.20.0", leads).await,
                member: Computer::start(Fake::new(), "0.20.0", belongs).await,
                lose,
                sent: 0,
                connected: true,
            }
        }

        async fn deliver(&mut self) {
            loop {
                let mut frames = std::mem::take(&mut self.host.frames);
                frames.append(&mut self.member.frames);
                if frames.is_empty() {
                    return;
                }
                for frame in frames {
                    self.sent += 1;
                    if !self.connected || self.lose > 0 && self.sent.is_multiple_of(self.lose) {
                        continue;
                    }
                    for _ in 0..2 {
                        match &frame {
                            Output::Order { order, .. } => {
                                let clock = self.member.clock;
                                self.member.updater.on_order(HOST, order, clock);
                            }
                            Output::Report { report, .. } => {
                                let clock = self.host.clock;
                                let report = report.clone();
                                self.host.updater.on_report(MEMBER, report, clock);
                            }
                            _ => unreachable!("only frames"),
                        }
                    }
                }
                self.host.settle().await;
                self.member.settle().await;
                // The answers to these come with the next round, or two
                // computers would talk forever.
                if self.sent > 100_000 {
                    panic!("the network does not calm down");
                }
            }
        }

        async fn pass(&mut self, ms: u64) {
            for _ in 0..ms / 500 {
                self.host.pass(500).await;
                self.member.pass(500).await;
                self.deliver().await;
            }
        }

        fn connect(&mut self, session: Option<u64>) {
            self.connected = session.is_some();
            let mut there = member(MEMBER, session.unwrap_or(0));
            there.link = there.link.filter(|_| session.is_some());
            self.host.situation.members = vec![there];
        }

        async fn click(&mut self) {
            self.host.click().await;
            self.deliver().await;
        }
    }

    local_test!(
        /// US2-1, from the click to the results, with lost frames.
        host_and_controlled_computer_update_together,
        {
            let mut pair = Pair::new(3).await;
            pair.pass(3_000).await;
            assert_eq!(
                pair.host.plans(),
                [UpdatePlan::Update, UpdatePlan::Update]
            );
            pair.member.world().hold_download = true;
            pair.click().await;
            pair.pass(5_000).await;
            assert_eq!(pair.host.phase(), Some(UpdatePhase::Preparing));
            assert_eq!(pair.host.view().computers[1].percent, 50);
            let run = pair.member.view().run.expect("shown there, too");
            assert_eq!(run.started_by.as_deref(), Some("studio"));
            assert!(pair.host.world().launched.is_empty());

            pair.member.world().hold_download = false;
            pair.pass(4_000).await;
            let counting = |phase| matches!(phase, Some(UpdatePhase::Countdown { .. }));
            assert!(counting(pair.host.phase()));
            assert!(counting(pair.member.phase()));
            assert!(!pair.host.quit && !pair.member.quit);
            pair.pass(12_000).await;
            assert!(pair.host.quit && pair.member.quit);
            let run = pair.host.world().launched[0].0;
            assert_eq!(pair.host.world().launched, [(run, None)]);
            let by_host = (run, Some("studio".to_owned()));
            assert_eq!(pair.member.world().launched, [by_host]);

            // Both come back; the member is not let in at once.
            let clock = pair.host.clock;
            for (computer, started_by) in
                [(&mut pair.host, None), (&mut pair.member, Some("studio"))]
            {
                let world = computer.world.clone();
                world.0.borrow_mut().staged = 0;
                world.0.borrow_mut().startup = Startup::Confirm(journal(
                    JournalStatus::Starting,
                    run,
                    started_by,
                    clock.unix,
                ));
                let situation = computer.situation.clone();
                *computer = Computer::start_at(world, "0.21.0", situation, clock).await;
            }
            pair.connect(None);
            pair.pass(5_000).await;
            assert_eq!(pair.host.phase(), Some(UpdatePhase::Installing));
            assert_eq!(
                pair.host.view().computers[0].stage,
                ComputerStage::Done,
                "confirmed"
            );
            pair.connect(Some(2));
            pair.pass(5_000).await;
            assert_eq!(pair.host.phase(), Some(UpdatePhase::Finished));
            assert_eq!(pair.member.phase(), Some(UpdatePhase::Finished));
            for computer in pair.host.view().computers {
                assert_eq!(computer.stage, ComputerStage::Done);
                assert_eq!(computer.version.as_deref(), Some("0.21.0"));
                assert_eq!(computer.plan, UpdatePlan::Current);
            }
            assert_eq!(pair.host.view().offer, None);
            pair.host.updater.dismiss(pair.host.clock);
            pair.host.settle().await;
            assert_eq!(pair.host.phase(), None);
            assert!(pair.host.world().run.is_none());
        }
    );

    local_test!(
        /// US2-3.
        cancelling_reaches_the_other_computer,
        {
            let mut pair = Pair::new(0).await;
            pair.pass(2_000).await;
            pair.click().await;
            pair.pass(5_000).await;
            pair.host.updater.cancel(pair.host.clock);
            pair.host.settle().await;
            pair.deliver().await;
            assert_eq!((pair.host.phase(), pair.member.phase()), (None, None));
            pair.pass(60_000).await;
            assert!(!pair.host.quit && !pair.member.quit);
            assert_eq!(pair.host.world().staged, 0);
            assert_eq!(pair.member.world().staged, 0);
            // And it can be started again.
            pair.click().await;
            pair.pass(15_000).await;
            assert!(pair.host.quit && pair.member.quit);
        }
    );

    local_test!(
        /// The host disappears after everybody is ready.
        without_the_host_nobody_installs,
        {
            let mut pair = Pair::new(0).await;
            pair.pass(2_000).await;
            pair.click().await;
            pair.pass(5_000).await;
            pair.connect(None);
            pair.pass(500).await;
            assert_eq!(pair.host.phase(), Some(UpdatePhase::Blocked));
            for _ in 0..70 {
                pair.member.pass(500).await;
            }
            assert!(!pair.member.quit);
            assert_eq!(pair.member.phase(), None);
            assert_eq!(pair.member.world().staged, 0);
        }
    );

    local_test!(
        /// US2-4 with the transfer on the other computer.
        files_on_the_other_computer_are_waited_for,
        {
            let mut pair = Pair::new(0).await;
            pair.member.situation.transferring = true;
            pair.pass(2_000).await;
            pair.click().await;
            pair.pass(60_000).await;
            assert_eq!(pair.host.phase(), Some(UpdatePhase::WaitingForFiles));
            assert_eq!(pair.member.phase(), Some(UpdatePhase::WaitingForFiles));
            pair.member.situation.transferring = false;
            pair.pass(2_000).await;
            let phase = pair.host.phase();
            assert!(matches!(phase, Some(UpdatePhase::Countdown { .. })));
        }
    );

    local_test!(
        /// US3-5: one goes back to the old version and can be tried again.
        a_rolled_back_computer_is_named_and_updated_again,
        {
            let mut pair = Pair::new(0).await;
            pair.pass(2_000).await;
            pair.click().await;
            pair.pass(12_000).await;
            assert!(pair.host.quit && pair.member.quit);
            let run = pair.host.world().launched[0].0;
            let clock = pair.host.clock;
            let startup = Startup::Confirm(journal(JournalStatus::Starting, run, None, clock.unix));
            pair.host.world().startup = startup;
            pair.host.world().staged = 0;
            let (world, there) = (pair.host.world.clone(), pair.host.situation.clone());
            pair.host = Computer::start_at(world, "0.21.0", there, clock).await;
            let mut back = journal(JournalStatus::RolledBack, run, Some("studio"), clock.unix);
            back.error = Some(UpdateError::DidNotStart);
            pair.member.world().startup = Startup::Ended(back);
            pair.member.world().staged = 0;
            let (world, there) = (pair.member.world.clone(), pair.member.situation.clone());
            pair.member = Computer::start_at(world, "0.20.0", there, clock).await;
            pair.pass(6_000).await;

            let view = pair.host.view();
            assert_eq!(view.run.unwrap().phase, UpdatePhase::Finished);
            assert_eq!(view.computers[0].stage, ComputerStage::Done);
            assert_eq!(view.computers[1].stage, ComputerStage::RolledBack);
            assert_eq!(view.computers[1].error, Some(UpdateError::DidNotStart));
            assert_eq!(view.computers[1].plan, UpdatePlan::Update);
            assert_eq!(view.check, UpdateCheck::Available);
            // Only that one takes part now.
            pair.click().await;
            let view = pair.host.view();
            assert!(!view.computers[0].in_run && view.computers[1].in_run);
            pair.pass(12_000).await;
            assert!(pair.member.quit && !pair.host.quit);
        }
    );
}
