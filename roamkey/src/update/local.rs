//! This computer's own part in an update: get the version, check it, unpack
//! it, and replace the program when told to. The orders come from the host it
//! belongs to or from a run started here; both are treated the same.

use std::{cell::RefCell, collections::VecDeque, env, io, path::PathBuf, rc::Rc, sync::Arc};

use roamkey_ipc::update::{ComputerStage, UpdateError, UpdateSupport};
use roamkey_proto::{UpdateOrder, UpdateStep};
use tokio::{
    sync::mpsc::{UnboundedSender, unbounded_channel},
    task::{JoinHandle, spawn_blocking, spawn_local},
};
use tokio_util::sync::{CancellationToken, DropGuard};

use super::{
    feed::{self, Feed, Package, Release, TrustedKey},
    fetch::Client,
    group_run::Clock,
    install::{
        self, Staged, Startup,
        journal::{Relaunch, Status as JournalStatus},
    },
    keys,
    store::{RunRecord, State, Store},
    updater::Event,
    version::Version,
};

/// Without an order for this long, a computer gives up what it prepared.
const ORDER_TIMEOUT_MS: u64 = 30_000;
/// How long the result of an installation is told after a restart.
const RESULT_MAX_SECS: u64 = 60 * 60;
/// Cancelled runs whose late orders are still recognized.
const MAX_RETIRED: usize = 8;

/// What is read once when the program starts.
pub(crate) struct Loaded {
    pub(crate) support: UpdateSupport,
    pub(crate) state: State,
    pub(crate) run: Option<RunRecord>,
    pub(crate) startup: Startup,
}

/// Everything updates need from outside. Tests replace it, so that they
/// neither use the network nor replace a program.
pub(crate) trait Backend: Clone + 'static {
    async fn load(&self) -> Loaded;
    /// Whether this build has release keys.
    fn has_keys(&self) -> bool;
    /// Check information stored earlier once more.
    fn open_feed(&self, text: &str, seen_sequence: u64) -> Option<Feed>;
    async fn fetch_feed(
        &self,
        seen_sequence: u64,
        want: Option<Version>,
    ) -> Result<(String, Feed), UpdateError>;
    fn package(&self, release: &Release) -> Option<Package>;
    async fn preflight(&self, package: &Package) -> Result<(), UpdateError>;
    /// Returns once the download has really ended, also when cancelled.
    async fn download(
        &self,
        package: &Package,
        cancel: CancellationToken,
        progress: UnboundedSender<u8>,
    ) -> Result<PathBuf, UpdateError>;
    async fn remove_downloads(&self);
    async fn stage(&self, file: PathBuf, version: Version) -> Result<Staged, UpdateError>;
    async fn discard(&self, staged: Staged);
    /// Start replacing the program; this process has to end after `Ok`.
    async fn launch(
        &self,
        staged: Staged,
        run: u64,
        started_by: Option<String>,
    ) -> Result<(), UpdateError>;
    async fn confirm(&self) -> Result<(), UpdateError>;
    async fn save_state(&self, state: State) -> io::Result<()>;
    async fn save_run(&self, run: Option<RunRecord>) -> io::Result<()>;
}

/// The real thing.
#[derive(Clone)]
pub(crate) struct System {
    store: Arc<Store>,
    keys: Arc<Vec<TrustedKey>>,
    sources: Arc<Vec<String>>,
}

impl System {
    pub(crate) fn new(store: Store) -> Self {
        Self {
            store: Arc::new(store),
            keys: Arc::new(keys::trusted()),
            sources: Arc::new(keys::sources()),
        }
    }
}

/// Run `f` off the event loop. `None` if it panicked.
async fn blocking<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> Option<T> {
    let result = spawn_blocking(f).await;
    result
        .inspect_err(|e| log::error!("update: a background task failed: {e}"))
        .ok()
}

/// How to open RoamKey again: the way it is running now. A computer updated
/// by its host does not show its window for that.
fn relaunch(has_frontend: bool, by_host: bool, args: Vec<String>) -> Relaunch {
    if has_frontend {
        Relaunch::App { hidden: by_host }
    } else {
        Relaunch::Daemon { args }
    }
}

impl Backend for System {
    async fn load(&self) -> Loaded {
        let store = self.store.clone();
        let load = move || Loaded {
            // First: it may still have to put the old version back.
            startup: install::startup(store.dir()),
            support: install::support(),
            state: store.load_state(),
            run: store.load_run(),
        };
        blocking(load).await.unwrap_or(Loaded {
            startup: Startup::Nothing,
            support: UpdateSupport::NotInstalled,
            state: State::default(),
            run: None,
        })
    }

    fn has_keys(&self) -> bool {
        !self.keys.is_empty()
    }

    fn open_feed(&self, text: &str, seen_sequence: u64) -> Option<Feed> {
        Feed::open(text, &self.keys, seen_sequence)
            .inspect_err(|e| log::warn!("stored update information is not usable: {e}"))
            .ok()
    }

    async fn fetch_feed(
        &self,
        seen_sequence: u64,
        want: Option<Version>,
    ) -> Result<(String, Feed), UpdateError> {
        Client::new()?
            .feed(&self.sources, &self.keys, seen_sequence, want)
            .await
    }

    fn package(&self, release: &Release) -> Option<Package> {
        release.packages.get(feed::platform()?).cloned()
    }

    async fn preflight(&self, package: &Package) -> Result<(), UpdateError> {
        let (package, dir) = (package.clone(), self.store.download_dir());
        blocking(move || install::preflight(&package, &dir))
            .await
            .unwrap_or(Err(UpdateError::Other))
    }

    async fn download(
        &self,
        package: &Package,
        cancel: CancellationToken,
        progress: UnboundedSender<u8>,
    ) -> Result<PathBuf, UpdateError> {
        let package = package.clone();
        let dir = self.store.download_dir();
        // On a thread of its own: decrypting and hashing 100 MB must not
        // hold up keyboard and mouse.
        let download = move || {
            let file = dir.join(&package.name);
            let runtime = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .map_err(|e| {
                    log::warn!("cannot download the update: {e}");
                    UpdateError::Other
                })?;
            runtime.block_on(async {
                let client = Client::new()?;
                tokio::select! {
                    biased;
                    () = cancel.cancelled() => Err(UpdateError::Interrupted),
                    result = client.download(&package, &file, |percent| {
                        let _ = progress.send(percent);
                    }) => result,
                }
            })?;
            Ok(file)
        };
        blocking(download).await.unwrap_or(Err(UpdateError::Other))
    }

    async fn remove_downloads(&self) {
        let dir = self.store.download_dir();
        let remove = move || match std::fs::remove_dir_all(&dir) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => {
                log::warn!("could not remove the downloaded update: {e}");
            }
            _ => {}
        };
        blocking(remove).await;
    }

    async fn stage(&self, file: PathBuf, version: Version) -> Result<Staged, UpdateError> {
        let store = self.store.clone();
        blocking(move || install::stage(&file, version, store.dir()))
            .await
            .unwrap_or(Err(UpdateError::Other))
    }

    async fn discard(&self, staged: Staged) {
        blocking(move || install::discard(&staged)).await;
    }

    async fn launch(
        &self,
        staged: Staged,
        run: u64,
        started_by: Option<String>,
    ) -> Result<(), UpdateError> {
        let store = self.store.clone();
        let launch = move || {
            let has_frontend = install::gui_pid().is_some();
            let args = env::args().skip(1).collect();
            let relaunch = relaunch(has_frontend, started_by.is_some(), args);
            install::launch_swap(&staged, run, started_by, relaunch, store.dir())
        };
        blocking(launch).await.unwrap_or(Err(UpdateError::Install))
    }

    async fn confirm(&self) -> Result<(), UpdateError> {
        let store = self.store.clone();
        blocking(move || install::confirm(store.dir()))
            .await
            .unwrap_or(Err(UpdateError::Other))
    }

    async fn save_state(&self, state: State) -> io::Result<()> {
        let store = self.store.clone();
        spawn_blocking(move || store.save_state(&state)).await?
    }

    async fn save_run(&self, run: Option<RunRecord>) -> io::Result<()> {
        let store = self.store.clone();
        spawn_blocking(move || store.save_run(run.as_ref())).await?
    }
}

#[derive(Debug, Default)]
struct Progress {
    stage: Option<ComputerStage>,
    percent: u8,
    error: Option<UpdateError>,
    /// The unpacked version. Whoever takes it out has to use or discard it.
    staged: Option<Staged>,
}

/// An update this computer takes part in.
struct Job {
    run: u64,
    attempt: u8,
    version: Version,
    /// Name of the host that started it.
    host: Option<String>,
    /// When the last order for it came.
    heard: u64,
    step: (UpdateStep, u8),
    /// Shared with the task that prepares it.
    progress: Rc<RefCell<Progress>>,
    /// Ends the preparation when dropped, also with the whole program.
    cancel: DropGuard,
    task: JoinHandle<()>,
}

impl Job {
    fn stage(&self) -> ComputerStage {
        self.progress
            .borrow()
            .stage
            .unwrap_or(ComputerStage::Downloading)
    }
}

/// What the installation before this start came to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Past {
    pub(crate) run: u64,
    pub(crate) version: Version,
    pub(crate) started_by: Option<String>,
    /// `Installing` until the new version is known to work.
    pub(crate) stage: ComputerStage,
    pub(crate) error: Option<UpdateError>,
    /// Unix seconds.
    at: u64,
    /// The host knows; only shown here from now on.
    acknowledged: bool,
}

impl Past {
    /// An installation that ended long ago is not worth telling.
    pub(crate) fn new(startup: Startup, unix: u64) -> Option<Self> {
        let (journal, waiting) = match startup {
            Startup::Nothing => return None,
            Startup::Confirm(journal) => (journal, true),
            Startup::Ended(journal) => (journal, false),
        };
        if !waiting && unix.saturating_sub(journal.updated) > RESULT_MAX_SECS {
            return None;
        }
        let (stage, error) = match journal.status {
            _ if waiting => (ComputerStage::Installing, None),
            JournalStatus::Confirmed => (ComputerStage::Done, None),
            _ => {
                let error = journal.error.unwrap_or(UpdateError::DidNotStart);
                (ComputerStage::RolledBack, Some(error))
            }
        };
        Some(Self {
            run: journal.run,
            version: journal.to_version,
            started_by: journal.started_by,
            stage,
            error,
            at: if waiting { unix } else { journal.updated },
            acknowledged: false,
        })
    }
}

/// What this computer reports about its part.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Part {
    pub(crate) run: u64,
    pub(crate) attempt: u8,
    pub(crate) stage: ComputerStage,
    pub(crate) percent: u8,
    pub(crate) error: Option<UpdateError>,
}

/// An update started by the host, as far as this computer can tell.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Led {
    pub(crate) version: Version,
    pub(crate) host: String,
    pub(crate) step: (UpdateStep, u8),
}

/// What is known about new versions right now.
#[derive(Clone, Copy)]
pub(crate) struct Known<'a> {
    pub(crate) seen_sequence: u64,
    pub(crate) feed: Option<&'a Feed>,
}

pub(crate) struct Local<B> {
    backend: B,
    current: Version,
    job: Option<Job>,
    pub(crate) past: Option<Past>,
    /// Still cleaning up; the next preparation uses the same places.
    before: Option<JoinHandle<()>>,
    retired: VecDeque<u64>,
    events: UnboundedSender<Event>,
}

impl<B: Backend> Local<B> {
    pub(crate) fn new(
        backend: B,
        current: Version,
        past: Option<Past>,
        events: UnboundedSender<Event>,
    ) -> Self {
        Self {
            backend,
            current,
            job: None,
            past,
            before: None,
            retired: VecDeque::new(),
            events,
        }
    }

    pub(crate) fn part(&self) -> Part {
        if let Some(job) = &self.job {
            let progress = job.progress.borrow();
            return Part {
                run: job.run,
                attempt: job.attempt,
                stage: job.stage(),
                percent: progress.percent,
                error: progress.error,
            };
        }
        let past = self.past.as_ref().filter(|past| !past.acknowledged);
        Part {
            run: past.map_or(0, |past| past.run),
            attempt: 0,
            stage: past.map_or(ComputerStage::Idle, |past| past.stage),
            percent: past.map_or(0, |_| 100),
            error: past.and_then(|past| past.error),
        }
    }

    /// The update the host has going on here.
    pub(crate) fn led(&self) -> Option<Led> {
        let job = self.job.as_ref()?;
        Some(Led {
            version: job.version,
            host: job.host.clone()?,
            step: job.step,
        })
    }

    pub(crate) fn installing(&self) -> bool {
        self.part().stage == ComputerStage::Installing
    }

    /// The host has seen how the last installation went.
    pub(crate) fn acknowledge(&mut self) {
        if let Some(past) = &mut self.past {
            let ended = past.stage != ComputerStage::Installing;
            past.acknowledged |= ended && past.started_by.is_some();
        }
    }

    /// Carry out `order` from the host of that name, or `None` for a run led
    /// by this computer. Returns why it cannot, unless the state tells.
    pub(crate) fn order(
        &mut self,
        order: &UpdateOrder,
        host: Option<&str>,
        known: Known<'_>,
        now: u64,
    ) -> Option<UpdateError> {
        let same_run = self.job.as_ref().is_some_and(|job| job.run == order.run);
        if let Some(job) = self.job.as_mut().filter(|job| job.run == order.run) {
            job.heard = now;
            job.step = (order.step, order.secs);
        }
        match order.step {
            UpdateStep::Prepare => self.prepare(order, host, known, now),
            UpdateStep::Install if same_run => {
                self.install(known);
                None
            }
            UpdateStep::Cancel if same_run => {
                self.cancel("the run was cancelled");
                None
            }
            _ => None,
        }
    }

    fn prepare(
        &mut self,
        order: &UpdateOrder,
        host: Option<&str>,
        known: Known<'_>,
        now: u64,
    ) -> Option<UpdateError> {
        let Ok(version) = order.version.parse::<Version>() else {
            log::warn!("ignoring an update to {:?}", order.version);
            return Some(UpdateError::NotOffered);
        };
        if order.run == 0 || self.retired.contains(&order.run) {
            // Sent before the cancellation, or before the next run.
            return None;
        }
        if self.installing() {
            let own = self.part().run == order.run;
            return (!own).then_some(UpdateError::Busy);
        }
        if let Some(job) = &mut self.job {
            let failed = job.stage() == ComputerStage::Failed;
            if job.run == order.run {
                if order.attempt <= job.attempt {
                    return None;
                }
                job.attempt = order.attempt;
                if !failed {
                    // Only the host lost sight of it.
                    return None;
                }
            } else if !failed && host.is_none() != job.host.is_none() {
                // First come, first served between this computer and its host.
                return Some(UpdateError::Busy);
            }
            // A host has one run at a time: it gave up the other one, or was
            // started again since.
            self.cancel("another one takes its place");
        }
        self.retired.retain(|run| *run != order.run);
        self.past = None;
        self.start(order, version, host, known, now);
        None
    }

    fn start(
        &mut self,
        order: &UpdateOrder,
        version: Version,
        host: Option<&str>,
        known: Known<'_>,
        now: u64,
    ) {
        log::info!(
            "preparing the update to {version} (run {:016x}, attempt {}, {})",
            order.run,
            order.attempt,
            if host.is_some() {
                "started by the host"
            } else {
                "started here"
            }
        );
        let cancel = CancellationToken::new();
        let progress = Rc::new(RefCell::new(Progress::default()));
        let preparation = Preparation {
            backend: self.backend.clone(),
            version,
            newer: version > self.current,
            seen_sequence: known.seen_sequence,
            cancel: cancel.clone(),
            progress: progress.clone(),
            events: self.events.clone(),
        };
        let task = spawn_local(preparation.run(self.before.take()));
        self.job = Some(Job {
            run: order.run,
            attempt: order.attempt,
            version,
            host: host.map(str::to_owned),
            heard: now,
            step: (order.step, order.secs),
            progress,
            cancel: cancel.drop_guard(),
            task,
        });
    }

    fn install(&mut self, known: Known<'_>) {
        let Some(job) = &mut self.job else {
            return;
        };
        if job.stage() != ComputerStage::Ready {
            return;
        }
        let Some(staged) = job.progress.borrow_mut().staged.take() else {
            return;
        };
        let offered = known.feed.is_some_and(|f| f.release(job.version).is_some());
        let refused = (!offered || job.version <= self.current).then_some(UpdateError::NotOffered);
        if refused.is_none() {
            log::info!("installing {} (run {:016x})", job.version, job.run);
        }
        job.progress.borrow_mut().stage = Some(ComputerStage::Installing);
        let (backend, events) = (self.backend.clone(), self.events.clone());
        let (progress, run, host) = (job.progress.clone(), job.run, job.host.clone());
        job.task = spawn_local(async move {
            let result = match refused {
                Some(error) => Err(error),
                None => backend.launch(staged.clone(), run, host).await,
            };
            let event = match result {
                Ok(()) => Event::Launched,
                Err(error) => {
                    log::warn!("the update was not installed: {error:?}");
                    backend.discard(staged).await;
                    let mut progress = progress.borrow_mut();
                    progress.stage = Some(ComputerStage::Failed);
                    progress.error = Some(error);
                    Event::Local
                }
            };
            let _ = events.send(event);
        });
    }

    /// Stop and clean up, unless the installation has begun.
    pub(crate) fn cancel(&mut self, why: &str) {
        let Some(run) = self.stop(why) else {
            return;
        };
        if self.retired.len() == MAX_RETIRED {
            self.retired.pop_front();
        }
        self.retired.push_back(run);
    }

    fn stop(&mut self, why: &str) -> Option<u64> {
        let job = self
            .job
            .take_if(|job| job.stage() != ComputerStage::Installing)?;
        log::info!("giving up update run {:016x}: {why}", job.run);
        drop(job.cancel);
        let staged = job.progress.borrow_mut().staged.take();
        self.before = Some(match staged {
            Some(staged) => {
                let backend = self.backend.clone();
                spawn_local(async move { backend.discard(staged).await })
            }
            // Cleans up by itself.
            None => job.task,
        });
        Some(job.run)
    }

    pub(crate) fn tick(&mut self, clock: Clock) {
        let silent = |job: &Job| clock.ms.saturating_sub(job.heard) >= ORDER_TIMEOUT_MS;
        if self.job.as_ref().is_some_and(silent) {
            // Not retired: the same run may go on if the host comes back.
            self.stop("no orders anymore");
        }
        let old = |past: &Past| clock.unix.saturating_sub(past.at) > RESULT_MAX_SECS;
        if self
            .past
            .as_ref()
            .is_some_and(|past| past.stage != ComputerStage::Installing && old(past))
        {
            self.past = None;
        }
    }
}

/// Getting one version ready, in a task of its own.
struct Preparation<B> {
    backend: B,
    version: Version,
    newer: bool,
    seen_sequence: u64,
    cancel: CancellationToken,
    progress: Rc<RefCell<Progress>>,
    events: UnboundedSender<Event>,
}

impl<B: Backend> Preparation<B> {
    async fn run(self, before: Option<JoinHandle<()>>) {
        if let Some(before) = before {
            let _ = before.await;
        }
        let result = self.steps().await;
        self.backend.remove_downloads().await;
        if self.cancel.is_cancelled() {
            if let Ok(staged) = result {
                self.backend.discard(staged).await;
            }
            return;
        }
        {
            let mut progress = self.progress.borrow_mut();
            match result {
                Ok(staged) => {
                    log::info!("{} is ready to install", self.version);
                    progress.stage = Some(ComputerStage::Ready);
                    progress.percent = 100;
                    progress.staged = Some(staged);
                }
                Err(error) => {
                    log::warn!("could not prepare {}: {error:?}", self.version);
                    progress.stage = Some(ComputerStage::Failed);
                    progress.error = Some(error);
                }
            }
        }
        let _ = self.events.send(Event::Local);
    }

    fn show(&self, stage: ComputerStage, percent: u8) {
        let mut progress = self.progress.borrow_mut();
        progress.stage = Some(stage);
        progress.percent = percent;
        let _ = self.events.send(Event::Local);
    }

    async fn steps(&self) -> Result<Staged, UpdateError> {
        // Whoever asks says which version, never where to get it: this
        // computer finds out by itself what that version is.
        let (text, feed) = tokio::select! {
            biased;
            () = self.cancel.cancelled() => return Err(UpdateError::Interrupted),
            fetched = self.backend.fetch_feed(self.seen_sequence, Some(self.version)) => fetched?,
        };
        let package = feed
            .release(self.version)
            .filter(|_| self.newer)
            .and_then(|release| self.backend.package(release));
        let _ = self.events.send(Event::Feed { text, feed });
        let package = package.ok_or(UpdateError::NotOffered)?;
        self.backend.preflight(&package).await?;
        let (tx, mut percents) = unbounded_channel();
        let download = self.backend.download(&package, self.cancel.clone(), tx);
        tokio::pin!(download);
        let file = loop {
            tokio::select! {
                file = &mut download => break file?,
                Some(percent) = percents.recv() => {
                    self.show(ComputerStage::Downloading, percent.min(100));
                }
            }
        };
        if self.cancel.is_cancelled() {
            return Err(UpdateError::Interrupted);
        }
        self.show(ComputerStage::Checking, 100);
        self.backend.stage(file, self.version).await
    }
}

/// A computer without a network or an installation, for the tests.
#[cfg(test)]
pub(super) mod fake {
    use std::collections::BTreeMap;

    use tokio::task::yield_now;

    use super::*;

    pub(crate) struct World {
        pub(crate) support: UpdateSupport,
        pub(crate) keys: bool,
        pub(crate) state: State,
        pub(crate) run: Option<RunRecord>,
        pub(crate) startup: Startup,
        /// What the network has.
        pub(crate) feed: Result<Feed, UpdateError>,
        pub(crate) fetches: usize,
        pub(crate) preflight: Result<(), UpdateError>,
        pub(crate) download: Result<(), UpdateError>,
        pub(crate) downloads: usize,
        /// A download gets stuck at 50 % while this is set.
        pub(crate) hold_download: bool,
        pub(crate) downloading: bool,
        pub(crate) stage: Result<(), UpdateError>,
        pub(crate) hold_stage: bool,
        /// Unpacked versions that nobody removed or installed yet.
        pub(crate) staged: usize,
        pub(crate) launch: Result<(), UpdateError>,
        /// Run and host of each installation.
        pub(crate) launched: Vec<(u64, Option<String>)>,
        pub(crate) confirmed: usize,
    }

    #[derive(Clone)]
    pub(crate) struct Fake(pub(crate) Rc<RefCell<World>>);

    pub(crate) fn feed(sequence: u64, versions: &[&str]) -> Feed {
        let release = |version: &&str| Release {
            version: version.parse().unwrap(),
            published: "2027-01-01".into(),
            notes: BTreeMap::from([("en".into(), "Better.".into())]),
            page: "https://example.com".into(),
            packages: BTreeMap::from([(
                "here".into(),
                Package {
                    name: "RoamKey.pkg".into(),
                    size: 1,
                    sha256: [0; 32],
                    min_os: "10.0".into(),
                    urls: vec!["https://example.com/RoamKey.pkg".into()],
                },
            )]),
        };
        Feed {
            sequence,
            releases: versions.iter().map(release).collect(),
            withdrawn: Vec::new(),
        }
    }

    impl Fake {
        /// Can be updated to 0.21.0.
        pub(crate) fn new() -> Self {
            Self(Rc::new(RefCell::new(World {
                support: UpdateSupport::Yes,
                keys: true,
                state: State::default(),
                run: None,
                startup: Startup::Nothing,
                feed: Ok(feed(1, &["0.21.0"])),
                fetches: 0,
                preflight: Ok(()),
                download: Ok(()),
                downloads: 0,
                hold_download: false,
                downloading: false,
                stage: Ok(()),
                hold_stage: false,
                staged: 0,
                launch: Ok(()),
                launched: Vec::new(),
                confirmed: 0,
            })))
        }
    }

    impl Backend for Fake {
        async fn load(&self) -> Loaded {
            let world = self.0.borrow();
            Loaded {
                support: world.support,
                state: world.state.clone(),
                run: world.run.clone(),
                startup: world.startup.clone(),
            }
        }

        fn has_keys(&self) -> bool {
            self.0.borrow().keys
        }

        fn open_feed(&self, _text: &str, seen_sequence: u64) -> Option<Feed> {
            let feed = self.0.borrow().feed.clone().ok();
            feed.filter(|feed| feed.sequence >= seen_sequence)
        }

        async fn fetch_feed(
            &self,
            seen_sequence: u64,
            _want: Option<Version>,
        ) -> Result<(String, Feed), UpdateError> {
            self.0.borrow_mut().fetches += 1;
            let feed = self.0.borrow().feed.clone()?;
            if feed.sequence < seen_sequence {
                return Err(UpdateError::BadInfo);
            }
            Ok((format!("feed {}", feed.sequence), feed))
        }

        fn package(&self, release: &Release) -> Option<Package> {
            release.packages.values().next().cloned()
        }

        async fn preflight(&self, _package: &Package) -> Result<(), UpdateError> {
            self.0.borrow().preflight
        }

        async fn download(
            &self,
            package: &Package,
            cancel: CancellationToken,
            progress: UnboundedSender<u8>,
        ) -> Result<PathBuf, UpdateError> {
            {
                let mut world = self.0.borrow_mut();
                assert!(!world.downloading, "one at a time");
                world.downloading = true;
                world.downloads += 1;
            }
            let _ = progress.send(50);
            while self.0.borrow().hold_download && !cancel.is_cancelled() {
                yield_now().await;
            }
            // Ending takes a moment, too.
            yield_now().await;
            let mut world = self.0.borrow_mut();
            world.downloading = false;
            if cancel.is_cancelled() {
                return Err(UpdateError::Interrupted);
            }
            world.download.map(|()| package.name.clone().into())
        }

        async fn remove_downloads(&self) {
            assert!(!self.0.borrow().downloading, "still in use");
        }

        async fn stage(&self, _file: PathBuf, version: Version) -> Result<Staged, UpdateError> {
            while self.0.borrow().hold_stage {
                yield_now().await;
            }
            let mut world = self.0.borrow_mut();
            world.stage?;
            assert_eq!(world.staged, 0, "the last one was removed first");
            world.staged += 1;
            Ok(Staged {
                version,
                installed: "RoamKey".into(),
                staged: "RoamKey.new".into(),
            })
        }

        async fn discard(&self, _staged: Staged) {
            self.0.borrow_mut().staged -= 1;
        }

        async fn launch(
            &self,
            _staged: Staged,
            run: u64,
            started_by: Option<String>,
        ) -> Result<(), UpdateError> {
            let mut world = self.0.borrow_mut();
            world.launch?;
            world.launched.push((run, started_by));
            Ok(())
        }

        async fn confirm(&self) -> Result<(), UpdateError> {
            self.0.borrow_mut().confirmed += 1;
            Ok(())
        }

        async fn save_state(&self, state: State) -> io::Result<()> {
            self.0.borrow_mut().state = state;
            Ok(())
        }

        async fn save_run(&self, run: Option<RunRecord>) -> io::Result<()> {
            self.0.borrow_mut().run = run;
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use tokio::{
        sync::mpsc::UnboundedReceiver,
        task::{LocalSet, yield_now},
    };

    use super::{fake::Fake, *};
    use crate::update::install::journal::Journal;

    /// What a computer does with the orders of its host and its own.
    struct Fixture {
        world: Fake,
        local: Local<Fake>,
        feed: Feed,
        now: u64,
        _events: UnboundedReceiver<Event>,
    }

    impl Fixture {
        fn new() -> Self {
            let world = Fake::new();
            let (tx, events) = unbounded_channel();
            Self {
                local: Local::new(world.clone(), "0.20.0".parse().unwrap(), None, tx),
                world,
                feed: fake::feed(1, &["0.21.0"]),
                now: 0,
                _events: events,
            }
        }

        async fn order(
            &mut self,
            (run, attempt): (u64, u8),
            step: UpdateStep,
            host: Option<&str>,
        ) -> Option<UpdateError> {
            let order = UpdateOrder {
                run,
                attempt,
                step,
                secs: 0,
                can_lead: true,
                version: "0.21.0".into(),
            };
            let known = Known {
                seen_sequence: 1,
                feed: Some(&self.feed),
            };
            let refused = self.local.order(&order, host, known, self.now);
            settle().await;
            refused
        }

        fn part(&self) -> (u64, u8, ComputerStage, Option<UpdateError>) {
            let part = self.local.part();
            (part.run, part.attempt, part.stage, part.error)
        }

        fn downloads(&self) -> usize {
            self.world.0.borrow().downloads
        }

        fn staged(&self) -> usize {
            self.world.0.borrow().staged
        }

        fn tick(&mut self, ms: u64) {
            self.now += ms;
            self.local.tick(Clock {
                ms: self.now,
                unix: self.now / 1000,
            });
        }
    }

    async fn settle() {
        for _ in 0..30 {
            yield_now().await;
        }
    }

    const HOST: Option<&str> = Some("host");

    #[tokio::test]
    async fn repeated_orders_do_nothing_and_a_new_attempt_only_after_a_failure() {
        LocalSet::new()
            .run_until(async {
                let mut f = Fixture::new();
                f.world.0.borrow_mut().download = Err(UpdateError::Download);
                for _ in 0..3 {
                    assert_eq!(f.order((7, 1), UpdateStep::Prepare, HOST).await, None);
                }
                assert_eq!(f.downloads(), 1);
                let failed = ComputerStage::Failed;
                assert_eq!(f.part(), (7, 1, failed, Some(UpdateError::Download)));
                // Not installed in that state, whatever the order.
                f.order((7, 1), UpdateStep::Install, HOST).await;
                assert_eq!(f.part().2, ComputerStage::Failed);

                f.world.0.borrow_mut().download = Ok(());
                f.order((7, 2), UpdateStep::Prepare, HOST).await;
                assert_eq!(f.part(), (7, 2, ComputerStage::Ready, None));
                assert_eq!((f.downloads(), f.staged()), (2, 1));
                // Already ready: only the number is taken over.
                f.order((7, 3), UpdateStep::Prepare, HOST).await;
                assert_eq!(f.part(), (7, 3, ComputerStage::Ready, None));
                // A late order of an earlier attempt.
                f.order((7, 1), UpdateStep::Prepare, HOST).await;
                assert_eq!(f.part(), (7, 3, ComputerStage::Ready, None));
                assert_eq!(f.downloads(), 2);
            })
            .await;
    }

    #[tokio::test]
    async fn cancelling_stops_the_download_and_removes_what_was_unpacked() {
        LocalSet::new()
            .run_until(async {
                let mut f = Fixture::new();
                f.world.0.borrow_mut().hold_download = true;
                f.order((7, 1), UpdateStep::Prepare, HOST).await;
                assert_eq!(f.part().2, ComputerStage::Downloading);
                assert_eq!(f.local.part().percent, 50);
                f.order((7, 1), UpdateStep::Cancel, HOST).await;
                assert_eq!(f.part(), (0, 0, ComputerStage::Idle, None));
                assert!(!f.world.0.borrow().downloading);
                // Orders sent before the cancellation can still arrive.
                f.order((7, 1), UpdateStep::Prepare, HOST).await;
                assert_eq!((f.part().0, f.downloads()), (0, 1));

                // Cancelled while unpacking, which cannot be interrupted, and
                // started again at once.
                f.world.0.borrow_mut().hold_download = false;
                f.world.0.borrow_mut().hold_stage = true;
                f.order((8, 1), UpdateStep::Prepare, HOST).await;
                assert_eq!(f.part().2, ComputerStage::Checking);
                f.order((8, 1), UpdateStep::Cancel, HOST).await;
                f.order((9, 1), UpdateStep::Prepare, HOST).await;
                assert_eq!(f.downloads(), 2, "the other one is not done");
                f.world.0.borrow_mut().hold_stage = false;
                settle().await;
                assert_eq!(f.part(), (9, 1, ComputerStage::Ready, None));
                assert_eq!((f.downloads(), f.staged()), (3, 1));

                // Cancelled when ready.
                f.order((9, 1), UpdateStep::Cancel, HOST).await;
                assert_eq!(f.staged(), 0);
            })
            .await;
    }

    /// The host disappears, comes back, or is started again.
    #[tokio::test]
    async fn without_orders_the_preparation_is_given_up() {
        LocalSet::new()
            .run_until(async {
                let mut f = Fixture::new();
                f.order((7, 1), UpdateStep::Prepare, HOST).await;
                f.tick(29_500);
                assert_eq!(f.part().2, ComputerStage::Ready);
                f.order((7, 1), UpdateStep::Hold, HOST).await;
                f.tick(29_500);
                assert_eq!(f.part().2, ComputerStage::Ready);
                f.tick(500);
                settle().await;
                assert_eq!(f.part().2, ComputerStage::Idle);
                assert_eq!(f.staged(), 0);
                // Back after all, with the same run.
                f.order((7, 1), UpdateStep::Prepare, HOST).await;
                assert_eq!(f.part(), (7, 1, ComputerStage::Ready, None));
                // A new run of the host takes over from the old one, whose
                // late orders do not bring it back.
                assert_eq!(f.order((8, 1), UpdateStep::Prepare, HOST).await, None);
                assert_eq!(f.part(), (8, 1, ComputerStage::Ready, None));
                f.order((7, 1), UpdateStep::Prepare, HOST).await;
                f.order((7, 1), UpdateStep::Install, HOST).await;
                assert_eq!(f.part(), (8, 1, ComputerStage::Ready, None));
                assert_eq!(f.staged(), 1);
            })
            .await;
    }

    #[tokio::test]
    async fn between_this_computer_and_its_host_the_first_one_wins() {
        LocalSet::new()
            .run_until(async {
                let busy = Some(UpdateError::Busy);
                let mut f = Fixture::new();
                f.order((7, 1), UpdateStep::Prepare, None).await;
                assert_eq!(f.order((8, 1), UpdateStep::Prepare, HOST).await, busy);
                f.order((8, 1), UpdateStep::Cancel, HOST).await;
                assert_eq!(f.part(), (7, 1, ComputerStage::Ready, None));

                let mut f = Fixture::new();
                f.order((8, 1), UpdateStep::Prepare, HOST).await;
                assert_eq!(f.order((7, 1), UpdateStep::Prepare, None).await, busy);
                assert_eq!(f.part().0, 8);
                // A failed one is not in the way.
                let mut f = Fixture::new();
                f.world.0.borrow_mut().stage = Err(UpdateError::Publisher);
                f.order((7, 1), UpdateStep::Prepare, None).await;
                assert_eq!(f.part().3, Some(UpdateError::Publisher));
                assert_eq!(f.order((8, 1), UpdateStep::Prepare, HOST).await, None);

                // Nobody interrupts an installation.
                let mut f = Fixture::new();
                f.order((8, 1), UpdateStep::Prepare, HOST).await;
                f.order((8, 1), UpdateStep::Install, HOST).await;
                assert_eq!(f.order((9, 1), UpdateStep::Prepare, HOST).await, busy);
                f.order((8, 1), UpdateStep::Cancel, HOST).await;
                f.tick(60_000);
                assert_eq!(f.part().2, ComputerStage::Installing);
                assert_eq!(f.world.0.borrow().launched.len(), 1);
            })
            .await;
    }

    #[tokio::test]
    async fn only_newer_versions_that_are_still_offered_are_installed() {
        LocalSet::new()
            .run_until(async {
                let refused = Some(UpdateError::NotOffered);
                // Older or the same: not even downloaded (US3-2).
                for current in ["0.21.0", "0.22.0"] {
                    let mut f = Fixture::new();
                    f.local.current = current.parse().unwrap();
                    f.order((7, 1), UpdateStep::Prepare, HOST).await;
                    assert_eq!((f.part().3, f.downloads()), (refused, 0));
                }
                // Not in the information this computer gets for itself.
                let mut f = Fixture::new();
                f.world.0.borrow_mut().feed = Ok(fake::feed(2, &["0.22.0"]));
                f.order((7, 1), UpdateStep::Prepare, HOST).await;
                assert_eq!((f.part().3, f.downloads()), (refused, 0));
                // Withdrawn after it was downloaded (US5-3).
                let mut f = Fixture::new();
                f.order((7, 1), UpdateStep::Prepare, HOST).await;
                f.feed = fake::feed(2, &["0.19.0"]);
                f.order((7, 1), UpdateStep::Install, HOST).await;
                assert_eq!(f.part().3, refused);
                assert_eq!(f.staged(), 0);
                assert!(f.world.0.borrow().launched.is_empty());
                // Refused before anything is downloaded.
                let mut f = Fixture::new();
                f.world.0.borrow_mut().preflight = Err(UpdateError::NoSpace);
                f.order((7, 1), UpdateStep::Prepare, HOST).await;
                assert_eq!(f.part().3, Some(UpdateError::NoSpace));
                assert_eq!(f.downloads(), 0);
            })
            .await;
    }

    fn journal(status: JournalStatus, updated: u64) -> Journal {
        Journal {
            run: 7,
            from_version: "0.20.0".parse().unwrap(),
            to_version: "0.21.0".parse().unwrap(),
            status,
            error: None,
            installed: "RoamKey".into(),
            staged: "RoamKey.new".into(),
            started_by: Some("host".into()),
            relaunch: Relaunch::App { hidden: true },
            pids: Vec::new(),
            begun: true,
            reported: false,
            updated,
        }
    }

    #[test]
    fn the_last_installation_is_told_for_an_hour() {
        let unix = 100_000;
        let past = |startup| Past::new(startup, unix).map(|p| (p.stage, p.error));
        let recent = unix - 60;
        assert_eq!(past(Startup::Nothing), None);
        let confirm = Startup::Confirm(journal(JournalStatus::Starting, recent));
        assert_eq!(past(confirm), Some((ComputerStage::Installing, None)));
        let done = Startup::Ended(journal(JournalStatus::Confirmed, recent));
        assert_eq!(past(done), Some((ComputerStage::Done, None)));
        let back = Startup::Ended(journal(JournalStatus::RolledBack, recent));
        let did_not_start = Some(UpdateError::DidNotStart);
        assert_eq!(past(back), Some((ComputerStage::RolledBack, did_not_start)));
        let old = Startup::Ended(journal(JournalStatus::RolledBack, unix - 3_601));
        assert_eq!(past(old), None);
    }

    #[test]
    fn opens_again_the_way_it_was() {
        let args = || vec!["--port".to_owned(), "48100".to_owned(), "daemon".to_owned()];
        assert_eq!(
            relaunch(true, false, args()),
            Relaunch::App { hidden: false }
        );
        assert_eq!(relaunch(true, true, args()), Relaunch::App { hidden: true });
        assert_eq!(
            relaunch(false, true, args()),
            Relaunch::Daemon { args: args() }
        );
    }
}
