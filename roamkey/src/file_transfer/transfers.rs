//! Files arriving on this Mac, and the window that shows them (contracts
//! 9.3 and 9.4).
//!
//! Each transfer has a [`Row`]. How the rows look right now is kept here, and
//! one task ([`Transfers::run`]) tells the window, a helper process. A window
//! that hangs holds up nothing else: meanwhile, changes add up to the latest
//! state, which is all that is ever sent.

use std::collections::BTreeMap;
use std::future::Future;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError, Weak};
use std::time::{Duration, Instant};

use roamkey_i18n::{FluentArgs, Language, current_language, translate_in};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, Lines};
use tokio::process::{Child, ChildStdin, ChildStdout, Command};
use tokio::sync::Notify;
use tokio_util::sync::CancellationToken;

use super::archive::Progress;
use super::failure::{self, Subject, size_text};
use super::{Notices, Output, drag};
use crate::notify::{TestRecord, notify};

/// Transfers that take less are not shown, unless there is something to say.
const SHOW_AFTER: Duration = Duration::from_secs(1);
const UPDATE_INTERVAL: Duration = Duration::from_millis(250);
/// Seconds until the window removes a row by itself.
const DONE_TTL: u32 = 6;
const CANCELLED_TTL: u32 = 3;
const INFO_TTL: u32 = 30;

/// A window that doesn't read for this long is replaced.
const WRITE_LIMIT: Duration = Duration::from_secs(3);
const EXIT_LIMIT: Duration = Duration::from_secs(2);
/// The last row fades out before the window goes away.
const LINGER: Duration = Duration::from_millis(500);
const RESTART_DELAY: Duration = Duration::from_millis(200);
/// This many failures within the time, and notifications have to do.
const MAX_FAILURES: usize = 3;
const FAILURE_SPAN: Duration = Duration::from_secs(10);

/// What is left for cleaning up when the program ends: the GUI kills it
/// after 3 seconds.
const WIND_DOWN: Duration = Duration::from_secs(2);

/// `open -R` selects them; more would not help and could exceed the longest
/// command line.
const MAX_REVEALED: usize = 100;

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Whether a transfer is cancelled or takes effect. Never both: whatever is
/// decided first stays.
#[derive(Debug, Default)]
pub(super) struct Control {
    state: AtomicU8,
    token: CancellationToken,
}

impl Control {
    const OPEN: u8 = 0;
    const COMMITTED: u8 = 1;
    const CANCELLED: u8 = 2;

    fn decide(&self, state: u8) -> bool {
        let was =
            self.state
                .compare_exchange(Self::OPEN, state, Ordering::SeqCst, Ordering::SeqCst);
        was.is_ok() || was == Err(state)
    }

    /// Returns whether the transfer is cancelled; not if it is too late.
    pub(super) fn cancel(&self) -> bool {
        let cancelled = self.decide(Self::CANCELLED);
        if cancelled {
            self.token.cancel();
        }
        cancelled
    }

    /// The files are about to appear somewhere: from now on, cancelling does
    /// nothing. Fails if the transfer is cancelled already.
    pub(super) fn commit(&self) -> io::Result<()> {
        if self.decide(Self::COMMITTED) {
            Ok(())
        } else {
            Err(cancelled())
        }
    }

    pub(super) fn is_cancelled(&self) -> bool {
        self.state.load(Ordering::SeqCst) == Self::CANCELLED
    }

    fn is_committed(&self) -> bool {
        self.state.load(Ordering::SeqCst) == Self::COMMITTED
    }

    /// `work`, dropped when the transfer is cancelled.
    pub(super) async fn unless_cancelled<T>(
        &self,
        work: impl Future<Output = io::Result<T>>,
    ) -> io::Result<T> {
        tokio::select! {
            biased;
            () = self.token.cancelled() => Err(cancelled()),
            result = work => result,
        }
    }
}

pub(super) fn cancelled() -> io::Error {
    io::Error::other("cancelled")
}

/// How a transfer ended.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Outcome {
    /// In the folder of this name.
    Placed(String),
    App,
    /// By pressing the paste key for the user.
    Pasted,
    Cancelled,
    /// The user has something to do.
    Info(String),
    Failed(String),
}

#[derive(Clone, Debug, Default)]
struct Ending {
    outcome: Option<Outcome>,
    /// More to tell, like names that were changed.
    notes: Vec<String>,
    /// Files to show in Finder.
    files: Vec<PathBuf>,
}

/// One transfer, as shown in the window.
struct Entry {
    since: Instant,
    peer: String,
    subject: Subject,
    /// 0 if unknown.
    total: u64,
    done: u64,
    /// Name of the folder that the files are being put into.
    placing: Option<String>,
    control: Arc<Control>,
    end: Option<Ending>,
    /// Text for the notification at the start of a large transfer.
    announcement: Option<String>,
    shown: bool,
    /// Differs from what the window knows.
    changed: bool,
    sent: Option<Instant>,
}

impl Entry {
    /// When the window has to be told, if at all.
    fn due(&self, now: Instant) -> Option<Instant> {
        if !self.changed {
            return None;
        }
        Some(match self.sent {
            _ if self.end.is_some() => now,
            _ if !self.shown => self.since + SHOW_AFTER,
            Some(sent) => sent + UPDATE_INTERVAL,
            None => now,
        })
    }

    fn message(&self, id: u64, lang: Language) -> serde_json::Value {
        let state;
        let title;
        let mut detail = String::new();
        let mut fraction = None;
        let mut ttl = None;
        let mut actions = Vec::new();
        if let Some(end) = &self.end {
            let heading = || match &self.subject {
                Subject::Named(name) => name.clone(),
                _ => "RoamKey".to_owned(),
            };
            (state, title, ttl) = match &end.outcome {
                Some(Outcome::Failed(text)) => {
                    detail.clone_from(text);
                    ("failed", heading(), None)
                }
                Some(Outcome::Info(text)) => {
                    detail.clone_from(text);
                    ("info", heading(), Some(INFO_TTL))
                }
                Some(Outcome::Placed(folder)) => {
                    let mut args = self.subject.args();
                    args.set("folder", folder.as_str());
                    let title = failure::text(lang, "notify-window-done-folder", args);
                    ("done", title, Some(DONE_TTL))
                }
                Some(Outcome::App) => {
                    let args = self.subject.args();
                    let title = failure::text(lang, "notify-window-done-app", args);
                    ("done", title, Some(DONE_TTL))
                }
                Some(Outcome::Pasted) => {
                    let args = self.subject.args();
                    let title = failure::text(lang, "notify-window-pasted", args);
                    ("done", title, Some(DONE_TTL))
                }
                Some(Outcome::Cancelled) | None => {
                    let args = self.subject.args();
                    let title = failure::text(lang, "notify-window-cancelled", args);
                    ("info", title, Some(CANCELLED_TTL))
                }
            };
            for note in &end.notes {
                if !detail.is_empty() {
                    detail.push('\n');
                }
                detail.push_str(note);
            }
            if !end.files.is_empty() {
                actions.push(("reveal", "notify-window-reveal"));
            }
            actions.push(("close", "notify-window-close"));
        } else {
            state = "running";
            title = failure::receiving_text(&self.peer, &self.subject, None, lang);
            detail = self.progress_text(lang);
            // More than announced: the files have changed since.
            if self.placing.is_none() && self.done > 0 && self.done <= self.total {
                fraction = Some(self.done as f64 / self.total as f64);
            }
            if !self.control.is_committed() {
                actions.push(("cancel", "notify-window-cancel"));
            }
        }
        let actions: Vec<_> = actions
            .into_iter()
            .map(|(key, label)| {
                let label = translate_in(lang, label, None);
                serde_json::json!({"key": key, "label": label})
            })
            .collect();
        serde_json::json!({
            "op": "set",
            "id": id,
            "state": state,
            "title": title,
            "detail": detail,
            "fraction": fraction,
            "actions": actions,
            "ttl": ttl,
            "rtl": lang.is_rtl(),
        })
    }

    fn progress_text(&self, lang: Language) -> String {
        let mut args = FluentArgs::new();
        if let Some(folder) = &self.placing {
            args.set("folder", folder.as_str());
            return failure::text(lang, "notify-window-placing", args);
        }
        if self.done == 0 {
            return failure::text(lang, "notify-window-waiting", args);
        }
        args.set("done", size_text(self.done));
        if self.done > self.total {
            return failure::text(lang, "notify-window-received", args);
        }
        args.set("total", size_text(self.total));
        failure::text(lang, "notify-window-received-of", args)
    }
}

#[derive(Default)]
struct Rows {
    /// In the order in which they started.
    list: BTreeMap<u64, Entry>,
    last: u64,
    /// Shown, but gone without anything to say.
    removed: Vec<u64>,
    /// The program is ending.
    stopping: Option<Instant>,
}

impl Rows {
    fn add(&mut self, peer: String, since: Instant) -> (u64, Arc<Control>) {
        self.last += 1;
        let control = Arc::new(Control::default());
        if self.stopping.is_some() {
            control.cancel();
        }
        let entry = Entry {
            since,
            peer,
            subject: Subject::Unknown,
            total: 0,
            done: 0,
            placing: None,
            control: control.clone(),
            end: None,
            announcement: None,
            shown: false,
            changed: true,
            sent: None,
        };
        self.list.insert(self.last, entry);
        (self.last, control)
    }

    /// The transfer is over. It stays only if the user has to know, or has
    /// seen it.
    fn end(&mut self, id: u64, ending: Ending) {
        let Some(entry) = self.list.get_mut(&id) else {
            return;
        };
        let keep = match &ending.outcome {
            Some(Outcome::Failed(_) | Outcome::Info(_)) => true,
            Some(_) => entry.shown || !ending.notes.is_empty(),
            None => false,
        };
        if keep {
            entry.end = Some(ending);
            entry.changed = true;
        } else if self.list.remove(&id).is_some_and(|entry| entry.shown) {
            self.removed.push(id);
        }
    }

    /// Messages that are due, and when the next one is.
    fn poll(&mut self, now: Instant, lang: Language) -> (Vec<serde_json::Value>, Option<Instant>) {
        let mut messages: Vec<_> = std::mem::take(&mut self.removed)
            .into_iter()
            .map(|id| serde_json::json!({"op": "remove", "id": id}))
            .collect();
        let mut next: Option<Instant> = None;
        for (id, entry) in &mut self.list {
            match entry.due(now) {
                Some(at) if at <= now => {
                    messages.push(entry.message(*id, lang));
                    entry.shown = true;
                    entry.changed = false;
                    entry.sent = Some(now);
                }
                Some(at) => next = Some(next.map_or(at, |next| next.min(at))),
                None => {}
            }
        }
        (messages, next)
    }

    /// The next window has to be told everything.
    fn repeat(&mut self) {
        self.removed.clear();
        for entry in self.list.values_mut().filter(|entry| entry.shown) {
            entry.changed = true;
            entry.sent = None;
        }
    }

    fn anything_shown(&self) -> bool {
        self.list.values().any(|entry| entry.shown)
    }

    /// Nobody will close these.
    fn forget_ended(&mut self) {
        self.list.retain(|_, entry| entry.end.is_none());
    }

    /// Texts for notifications, instead of all rows.
    fn banners(&mut self) -> Vec<String> {
        self.removed.clear();
        let mut texts = Vec::new();
        for entry in self.list.values_mut() {
            match &mut entry.end {
                None => texts.extend(entry.announcement.take()),
                Some(end) => {
                    texts.append(&mut end.notes);
                    if let Some(Outcome::Failed(text) | Outcome::Info(text)) = end.outcome.take() {
                        texts.push(text);
                    }
                }
            }
        }
        self.forget_ended();
        texts
    }
}

/// All transfers of this process.
#[derive(Clone, Default)]
pub(super) struct Transfers(Arc<Shared>);

#[derive(Default)]
struct Shared {
    rows: Mutex<Rows>,
    changed: Notify,
    active: Mutex<usize>,
    idle: Condvar,
}

/// Something the program should not end in the middle of.
pub(super) struct Active(Transfers);

impl Drop for Active {
    fn drop(&mut self) {
        *lock(&self.0.0.active) -= 1;
        self.0.0.idle.notify_all();
    }
}

/// What the window can ask for.
#[derive(Debug, PartialEq, Eq)]
struct Request {
    id: u64,
    action: Action,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Action {
    Cancel,
    Reveal,
    Close,
}

impl Request {
    fn parse(line: &str) -> Option<Self> {
        let message: serde_json::Value = serde_json::from_str(line).ok()?;
        let action = match message["action"].as_str()? {
            "cancel" => Action::Cancel,
            "reveal" => Action::Reveal,
            "close" => Action::Close,
            _ => return None,
        };
        let id = message["id"].as_u64()?;
        Some(Self { id, action })
    }
}

impl Transfers {
    /// Of the running [`super::FileTransfer`], for code that has no access.
    pub(super) fn current() -> Option<Self> {
        lock(&CURRENT).upgrade().map(Self)
    }

    fn rows(&self) -> MutexGuard<'_, Rows> {
        lock(&self.0.rows)
    }

    /// Add a transfer that the user started at `since`.
    pub(super) fn add(&self, peer: &str, since: Instant) -> Row {
        let (id, control) = self.rows().add(peer.to_owned(), since);
        self.0.changed.notify_one();
        Row {
            active: self.active(),
            id,
            control,
            ending: Mutex::default(),
        }
    }

    pub(super) fn active(&self) -> Active {
        *lock(&self.0.active) += 1;
        Active(self.clone())
    }

    /// The program is ending: cancel everything. Does not wait.
    pub(super) fn cancel_all(&self) {
        let mut rows = self.rows();
        rows.stopping
            .get_or_insert_with(|| Instant::now() + WIND_DOWN);
        for entry in rows.list.values() {
            entry.control.cancel();
        }
    }

    /// Cancel everything, and block until it is cleaned up. That takes at
    /// most [`WIND_DOWN`], counted from the first call of either function.
    pub(super) fn stop(&self) {
        self.cancel_all();
        let deadline = self.rows().stopping.expect("just set");
        let left = deadline.saturating_duration_since(Instant::now());
        let active = lock(&self.0.active);
        let (active, _) = self
            .0
            .idle
            .wait_timeout_while(active, left, |active| *active > 0)
            .unwrap_or_else(PoisonError::into_inner);
        if *active > 0 {
            log::warn!("{} file transfers did not end in time", *active);
        }
    }

    /// Keep the window up to date, for as long as the program runs.
    pub(super) async fn run(self, programs: Programs) {
        *lock(&CURRENT) = Arc::downgrade(&self.0);
        let mut window = None;
        let mut failures: Vec<Instant> = Vec::new();
        loop {
            let Err(e) = self.step(&programs, &mut window).await else {
                continue;
            };
            log::warn!("transfer window: {e}");
            // Kills it, too.
            window = None;
            self.rows().repeat();
            failures.retain(|at| at.elapsed() < FAILURE_SPAN);
            failures.push(Instant::now());
            if failures.len() >= MAX_FAILURES {
                break;
            }
            tokio::time::sleep(RESTART_DELAY).await;
        }
        log::warn!("the transfer window keeps failing; using notifications until the next start");
        loop {
            for text in self.rows().banners() {
                (programs.notify)(&text);
            }
            self.0.changed.notified().await;
        }
    }

    /// Bring the window up to date, then wait for something to happen.
    async fn step(&self, programs: &Programs, window: &mut Option<Window>) -> io::Result<()> {
        let (messages, next) = self.rows().poll(Instant::now(), current_language());
        if !messages.is_empty() {
            if window.is_none() {
                if let Some(command) = (programs.window)()? {
                    *window = Some(Window::start(command)?);
                }
            }
            match window {
                Some(window) => window.send(&messages).await?,
                None => self.rows().forget_ended(),
            }
        }
        if !self.rows().anything_shown() {
            if let Some(window) = window.take() {
                window.close();
            }
        }
        let due = async {
            match next {
                Some(at) => tokio::time::sleep_until(at.into()).await,
                None => std::future::pending().await,
            }
        };
        let request = async {
            match window {
                Some(window) => window.request().await,
                None => std::future::pending().await,
            }
        };
        tokio::select! {
            () = self.0.changed.notified() => {}
            () = due => {}
            request = request => self.handle(request?, programs),
        }
        Ok(())
    }

    fn handle(&self, request: Request, programs: &Programs) {
        let mut rows = self.rows();
        let Some(entry) = rows.list.get(&request.id) else {
            return;
        };
        match (request.action, &entry.end) {
            (Action::Cancel, None) if entry.control.cancel() => {
                log::info!("file transfer cancelled by the user");
            }
            (Action::Reveal, Some(end)) => {
                let result = Command::new(&programs.open)
                    .arg("-R")
                    .args(end.files.iter().take(MAX_REVEALED))
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .spawn();
                if let Err(e) = result {
                    log::warn!("cannot show files in Finder: {e}");
                }
            }
            (Action::Close, Some(_)) => {
                rows.list.remove(&request.id);
            }
            _ => {}
        }
    }
}

static CURRENT: Mutex<Weak<Shared>> = Mutex::new(Weak::new());

/// The programs [`Transfers::run`] uses, replaced in tests.
pub(super) struct Programs {
    /// `None` if nothing may be shown.
    window: Box<dyn Fn() -> io::Result<Option<Command>> + Send + Sync>,
    open: PathBuf,
    notify: Box<dyn Fn(&str) + Send + Sync>,
}

impl Programs {
    pub(super) fn system() -> Self {
        Self {
            window: Box::new(|| {
                // L13. Otherwise test instances show nothing.
                let test = std::env::var_os("ROAMKEY_TEST_TRANSFER_WINDOW");
                match test.filter(|program| !program.is_empty()) {
                    Some(program) => Ok(Some(Command::new(program))),
                    None if drag::isolated() => Ok(None),
                    None => drag::window_command().map(Some),
                }
            }),
            open: "/usr/bin/open".into(),
            notify: Box::new(notify),
        }
    }
}

/// The running window, killed with this value.
struct Window {
    child: Child,
    input: ChildStdin,
    output: Lines<BufReader<ChildStdout>>,
}

impl Window {
    fn start(mut command: Command) -> io::Result<Self> {
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .kill_on_drop(true)
            .spawn()?;
        let (Some(input), Some(output)) = (child.stdin.take(), child.stdout.take()) else {
            return Err(io::Error::other("no pipes"));
        };
        Ok(Self {
            child,
            input,
            output: BufReader::new(output).lines(),
        })
    }

    async fn send(&mut self, messages: &[serde_json::Value]) -> io::Result<()> {
        let text: String = messages.iter().map(|m| format!("{m}\n")).collect();
        let written = async {
            self.input.write_all(text.as_bytes()).await?;
            self.input.flush().await
        };
        tokio::time::timeout(WRITE_LIMIT, written)
            .await
            .map_err(|_| io::Error::other("it does not respond"))?
    }

    /// Safe to drop halfway.
    async fn request(&mut self) -> io::Result<Request> {
        loop {
            let Some(line) = self.output.next_line().await? else {
                return Err(io::Error::other("it ended unexpectedly"));
            };
            match Request::parse(&line) {
                Some(request) => return Ok(request),
                None => log::debug!("transfer window: unknown request"),
            }
        }
    }

    /// It ends when its input does.
    fn close(self) {
        let Self {
            mut child,
            input,
            output,
        } = self;
        tokio::spawn(async move {
            tokio::time::sleep(LINGER).await;
            drop(input);
            let _ = tokio::time::timeout(EXIT_LIMIT, child.wait()).await;
            drop(output);
        });
    }
}

/// A transfer. When this is dropped, the transfer is over, and the window
/// shows how it ended.
pub(super) struct Row {
    active: Active,
    id: u64,
    control: Arc<Control>,
    ending: Mutex<Ending>,
}

impl std::fmt::Debug for Row {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Row({})", self.id)
    }
}

impl Row {
    fn update(&self, change: impl FnOnce(&mut Entry)) {
        let transfers = &self.active.0;
        if let Some(entry) = transfers.rows().list.get_mut(&self.id) {
            change(entry);
            // Otherwise the task is waiting for the time to send it already.
            if !std::mem::replace(&mut entry.changed, true) {
                transfers.0.changed.notify_one();
            }
        }
    }

    pub(super) fn set_subject(&self, subject: &Subject) {
        self.update(|entry| entry.subject.clone_from(subject));
    }

    fn notice(&self, kind: &str, text: &str) {
        let mut ending = lock(&self.ending);
        match kind {
            "receiving" => {
                drop(ending);
                self.update(|entry| entry.announcement = Some(text.to_owned()));
                // In case notifications are in use.
                self.active.0.0.changed.notify_one();
            }
            "paste_ready" => ending.outcome = Some(Outcome::Info(text.to_owned())),
            "failed" => ending.outcome = Some(Outcome::Failed(text.to_owned())),
            _ => ending.notes.push(text.to_owned()),
        }
    }
}

impl Drop for Row {
    fn drop(&mut self) {
        let mut ending = std::mem::take(&mut *lock(&self.ending));
        if self.control.is_cancelled() {
            ending = Ending {
                outcome: Some(Outcome::Cancelled),
                ..Default::default()
            };
        }
        let transfers = &self.active.0;
        transfers.rows().end(self.id, ending);
        transfers.0.changed.notify_one();
    }
}

/// The parts of a transfer's notices that only exist with a window.
impl Notices {
    /// Show what these are about in the window from now on.
    pub(super) fn shown_in(self, transfers: &Transfers, since: Instant) -> Self {
        let row = Some(transfers.add(&self.peer, since));
        let out = match self.out {
            Output::Desktop => Output::Window,
            out => out,
        };
        Self { row, out, ..self }
    }

    /// `text` is what a notification of this `kind` says.
    pub(super) fn show(&self, kind: &str, text: &str) {
        if let Some(row) = &self.row {
            row.notice(kind, text);
        }
    }

    pub(super) fn control(&self) -> Arc<Control> {
        match &self.row {
            Some(row) => row.control.clone(),
            None => Default::default(),
        }
    }

    pub(super) fn active(&self) -> Option<Active> {
        self.row.as_ref().map(|row| row.active.0.active())
    }

    /// Cancelling is no longer possible. Fails if it has happened.
    pub(super) fn commit(&self) -> io::Result<()> {
        self.control().commit()?;
        self.update_row(|_| {});
        Ok(())
    }

    /// Whether the transfer ended by being cancelled, which is recorded.
    pub(super) fn end_cancelled(&self) -> bool {
        let cancelled = self.row.is_some() && self.control().commit().is_err();
        if cancelled {
            self.record(TestRecord::Cancelled);
        }
        cancelled
    }

    fn update_row(&self, change: impl FnOnce(&mut Entry)) {
        if let Some(row) = &self.row {
            row.update(change);
        }
    }

    pub(super) fn expect_bytes(&self, total: u64) {
        self.update_row(|entry| entry.total = total);
    }

    pub(super) fn placing(&self, folder: &str) {
        self.update_row(|entry| entry.placing = Some(folder.to_owned()));
    }

    fn set_ending(&self, change: impl FnOnce(&mut Ending)) {
        if let Some(row) = &self.row {
            change(&mut lock(&row.ending));
        }
    }

    pub(super) fn placed(&self, folder: String, files: Vec<PathBuf>) {
        self.set_ending(|ending| {
            ending.outcome = Some(Outcome::Placed(folder));
            ending.files = files;
        });
    }

    pub(super) fn put_into_app(&self) {
        self.set_ending(|ending| {
            ending.outcome = Some(Outcome::App);
            ending.files.clear();
        });
    }

    /// The paste key was pressed for the user. `files` stay for a while.
    pub(super) fn pasted(&self, files: &[PathBuf]) {
        self.set_ending(|ending| {
            ending.outcome = Some(Outcome::Pasted);
            ending.files = files.to_vec();
        });
    }

    /// Should it fail, `files` are in the receive folder.
    pub(super) fn kept(&self, files: &[PathBuf]) {
        self.set_ending(|ending| ending.files = files.to_vec());
    }

    /// `inner`, with the row showing how much has arrived in `dir`.
    pub(super) fn counting<'a, P>(&'a self, inner: P, dir: &'a Path) -> Counting<'a, P> {
        Counting {
            inner,
            notices: self,
            dir,
            looked: None,
        }
    }
}

pub(super) struct Counting<'a, P> {
    inner: P,
    notices: &'a Notices,
    dir: &'a Path,
    looked: Option<Instant>,
}

impl<P: Progress> Progress for Counting<'_, P> {
    fn advance(&mut self, bytes: u64) {
        self.inner.advance(bytes);
        self.notices.update_row(|entry| entry.done += bytes);
        let look = self
            .looked
            .is_none_or(|looked| looked.elapsed() >= UPDATE_INTERVAL);
        if look && self.notices.subject() == Subject::Unknown {
            self.looked = Some(Instant::now());
            let arriving = drag::arriving(self.dir).unwrap_or_default();
            self.notices.update_row(|entry| entry.subject = arriving);
        }
    }
}

/// The user's clicks and the window, for tests of other modules.
#[cfg(test)]
impl Transfers {
    pub(super) fn cancel_all_rows(&self) {
        for entry in self.rows().list.values() {
            entry.control.cancel();
        }
    }

    pub(super) fn files_of_last_row(&self) -> Vec<PathBuf> {
        let rows = self.rows();
        let entry = rows.list.values().next_back();
        let end = entry.and_then(|entry| entry.end.as_ref());
        end.map(|end| end.files.clone()).unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use roamkey_i18n::Language::{Ar, En};

    const MB: u64 = 1 << 20;

    fn seconds(at: f64) -> Duration {
        Duration::from_secs_f64(at)
    }

    /// An ending as [`Row`] would record it.
    fn ending(outcome: Outcome) -> Ending {
        Ending {
            outcome: Some(outcome),
            ..Default::default()
        }
    }

    fn placed() -> Ending {
        ending(Outcome::Placed("Work".into()))
    }

    #[test]
    fn a_transfer_is_either_cancelled_or_takes_effect() {
        let control = Control::default();
        assert!(control.cancel() && control.cancel());
        assert!(control.commit().is_err() && control.is_cancelled());
        let control = Control::default();
        control.commit().unwrap();
        assert!(!control.cancel() && !control.is_cancelled());
        control.commit().unwrap();
        for _ in 0..200 {
            let control = Control::default();
            let (cancelled, committed) = std::thread::scope(|s| {
                let cancelled = s.spawn(|| control.cancel());
                let committed = control.commit().is_ok();
                (cancelled.join().unwrap(), committed)
            });
            assert_ne!(cancelled, committed);
        }
    }

    #[tokio::test]
    async fn cancelling_drops_the_work() {
        let control = Control::default();
        let (alive, gone) = tokio::sync::oneshot::channel::<()>();
        let work = async move {
            let _alive = alive;
            std::future::pending::<io::Result<()>>().await
        };
        let cancel = async {
            tokio::task::yield_now().await;
            control.cancel();
        };
        let (result, ()) = tokio::join!(control.unless_cancelled(work), cancel);
        assert_eq!(result.unwrap_err().to_string(), "cancelled");
        assert!(gone.await.is_err());
        let done = Control::default().unless_cancelled(async { Ok(1) }).await;
        assert_eq!(done.unwrap(), 1);
    }

    #[test]
    fn only_transfers_longer_than_a_second_are_shown() {
        let start = Instant::now();
        let mut rows = Rows::default();
        let (id, _) = rows.add("mac".into(), start);
        let (messages, next) = rows.poll(start + seconds(0.99), En);
        assert!(messages.is_empty());
        assert_eq!(next, Some(start + SHOW_AFTER));
        assert!(!rows.anything_shown());
        // Finished in time.
        rows.end(id, placed());
        let (messages, next) = rows.poll(start + seconds(1.5), En);
        assert!(messages.is_empty() && next.is_none() && rows.list.is_empty());

        let (id, _) = rows.add("mac".into(), start);
        let (messages, _) = rows.poll(start + SHOW_AFTER, En);
        assert_eq!(messages.len(), 1);
        assert_eq!(messages[0]["state"], "running");
        rows.end(id, placed());
        let (messages, _) = rows.poll(start + SHOW_AFTER, En);
        assert_eq!(messages[0]["state"], "done");
        assert_eq!(messages[0]["ttl"], 6);
        // Without a result it just goes away.
        let (id, _) = rows.add("mac".into(), start);
        rows.poll(start + SHOW_AFTER, En);
        rows.end(id, Ending::default());
        let (messages, _) = rows.poll(start + SHOW_AFTER, En);
        assert_eq!(messages, [serde_json::json!({"op": "remove", "id": id})]);
    }

    #[test]
    fn progress_is_sent_four_times_a_second_and_the_end_at_once() {
        let start = Instant::now();
        let mut rows = Rows::default();
        let (id, _) = rows.add("mac".into(), start);
        let mut sent = 0;
        for ms in 0..3000 {
            let entry = rows.list.get_mut(&id).unwrap();
            entry.done += 1;
            entry.changed = true;
            let now = start + Duration::from_millis(ms);
            let (messages, next) = rows.poll(now, En);
            sent += messages.len();
            assert!(!messages.is_empty() || next.is_some_and(|next| next > now));
        }
        assert_eq!(sent, 8);
        rows.end(id, placed());
        let (messages, _) = rows.poll(start + Duration::from_millis(3000), En);
        assert_eq!(messages.len(), 1);
        // Nothing new, nothing sent.
        assert_eq!(rows.poll(start + seconds(9.0), En), (vec![], None));
    }

    #[test]
    fn failures_are_always_shown_and_successes_with_something_to_tell() {
        let start = Instant::now();
        let mut rows = Rows::default();
        let mut end = |ending: Ending| {
            let (id, _) = rows.add("mac".into(), start);
            rows.list.get_mut(&id).unwrap().subject = Subject::Named("a.txt".into());
            rows.end(id, ending);
            let (mut messages, _) = rows.poll(start, En);
            assert!(messages.len() <= 1);
            messages.pop()
        };
        let keys = |message: &serde_json::Value| -> Vec<String> {
            let actions = message["actions"].as_array().unwrap();
            let key = |a: &serde_json::Value| a["key"].as_str().unwrap().to_owned();
            actions.iter().map(key).collect()
        };
        let failed = ending(Outcome::Failed("Broken".into()));
        let message = end(failed.clone()).unwrap();
        assert_eq!(message["state"], "failed");
        assert_eq!(message["title"], "a.txt");
        assert_eq!(message["detail"], "Broken");
        assert!(message["ttl"].is_null());
        assert_eq!(keys(&message), ["close"]);
        let message = end(Ending {
            files: vec!["/drops/a.txt".into()],
            ..failed
        });
        assert_eq!(keys(&message.unwrap()), ["reveal", "close"]);
        let message = end(ending(Outcome::Info("Paste again".into()))).unwrap();
        assert_eq!(
            (&message["state"], &message["ttl"]),
            (&"info".into(), &30.into())
        );

        assert_eq!(end(placed()), None);
        assert_eq!(end(ending(Outcome::App)), None);
        assert_eq!(end(ending(Outcome::Pasted)), None);
        assert_eq!(end(ending(Outcome::Cancelled)), None);
        let message = end(Ending {
            notes: vec!["renamed".into(), "links".into()],
            ..placed()
        });
        let message = message.unwrap();
        assert_eq!(message["state"], "done");
        assert_eq!(message["detail"], "renamed\nlinks");
        // Below what is said anyway.
        for (outcome, detail) in [
            (Outcome::Failed("Broken".into()), "Broken\nrenamed"),
            (Outcome::Info("Paste again".into()), "Paste again\nrenamed"),
            (Outcome::Pasted, "renamed"),
        ] {
            let message = end(Ending {
                notes: vec!["renamed".into()],
                ..ending(outcome)
            });
            assert_eq!(message.unwrap()["detail"], detail);
        }
    }

    #[test]
    fn a_paste_that_was_shown_says_that_it_worked() {
        let start = Instant::now();
        let mut rows = Rows::default();
        let (id, _) = rows.add("mac".into(), start);
        rows.list.get_mut(&id).unwrap().subject = Subject::Named("a.txt".into());
        rows.poll(start + SHOW_AFTER, En);
        let files = vec!["/received/a.txt".into()];
        rows.end(
            id,
            Ending {
                files,
                ..ending(Outcome::Pasted)
            },
        );
        let (messages, _) = rows.poll(start + SHOW_AFTER, En);
        let message = &messages[0];
        assert_eq!(
            message["title"],
            "\u{201c}a.txt\u{201d} was received and pasted"
        );
        assert_eq!(
            (&message["state"], &message["ttl"]),
            (&"done".into(), &6.into())
        );
        assert_eq!(message["actions"][0]["key"], "reveal");
        assert_eq!(message["actions"][1]["key"], "close");
    }

    #[test]
    fn a_running_row_says_how_much_has_arrived() {
        let mut rows = Rows::default();
        let (id, control) = rows.add("mac".into(), Instant::now());
        let entry = rows.list.get_mut(&id).unwrap();
        entry.subject = Subject::Named("a.txt".into());
        let message = entry.message(id, En);
        assert_eq!(
            message["title"],
            "Receiving \u{201c}a.txt\u{201d} from \u{201c}mac\u{201d}\u{2026}"
        );
        assert_eq!(
            message["detail"],
            "Waiting for the other computer to send\u{2026}"
        );
        assert!(message["fraction"].is_null() && message["ttl"].is_null());
        assert_eq!(
            message["actions"],
            serde_json::json!([{"key": "cancel", "label": "Cancel"}])
        );
        // Drags don't tell the total.
        entry.done = 3 * MB;
        let message = entry.message(id, En);
        assert_eq!(message["detail"], "Received 3.0 MB");
        assert!(message["fraction"].is_null());
        entry.total = 4 * MB;
        let message = entry.message(id, En);
        assert_eq!(message["detail"], "Received 3.0 MB of 4.0 MB");
        assert_eq!(message["fraction"], 0.75);
        // The files grew after they were copied.
        entry.done = 5 * MB;
        let message = entry.message(id, En);
        assert_eq!(message["detail"], "Received 5.0 MB");
        assert!(message["fraction"].is_null());
        entry.placing = Some("Work".into());
        control.commit().unwrap();
        let message = entry.message(id, En);
        assert_eq!(
            message["detail"],
            "Putting into \u{201c}Work\u{201d}\u{2026}"
        );
        assert_eq!(message["actions"], serde_json::json!([]));
    }

    #[test]
    fn rows_have_complete_texts_in_every_language() {
        for lang in Language::ALL {
            for subject in [
                Subject::Unknown,
                Subject::Named("a.txt".into()),
                Subject::Count(3),
            ] {
                let mut rows = Rows::default();
                let (id, _) = rows.add("mac".into(), Instant::now());
                let entry = rows.list.get_mut(&id).unwrap();
                entry.subject = subject;
                let mut messages = vec![entry.message(id, lang)];
                for outcome in [
                    Outcome::Placed("Work".into()),
                    Outcome::App,
                    Outcome::Pasted,
                    Outcome::Cancelled,
                ] {
                    entry.end = Some(ending(outcome));
                    messages.push(entry.message(id, lang));
                }
                assert!(messages[1]["title"].as_str().unwrap().contains("Work"));
                for message in messages {
                    let title = message["title"].as_str().unwrap();
                    assert!(!title.is_empty() && !title.contains(['{', '}', '$']));
                    assert_eq!(message["rtl"], lang == Ar);
                }
            }
        }
    }

    #[test]
    fn requests_are_only_what_the_window_may_ask() {
        let action = |line| Request::parse(line).map(|request| (request.id, request.action));
        assert_eq!(
            action(r#"{"id":1,"action":"cancel"}"#),
            Some((1, Action::Cancel))
        );
        assert_eq!(
            action(r#"{"action":"close","id":7}"#),
            Some((7, Action::Close))
        );
        for bad in [
            "",
            "x",
            "[]",
            r#"{"id":1}"#,
            r#"{"id":-1,"action":"close"}"#,
            r#"{"id":1,"action":"delete"}"#,
        ] {
            assert_eq!(action(bad), None, "{bad}");
        }
    }

    /// Everything around the task that shows the window.
    struct Desktop {
        dir: tempfile::TempDir,
        transfers: Transfers,
        notified: Arc<Mutex<Vec<String>>>,
        task: tokio::task::JoinHandle<()>,
    }

    impl Drop for Desktop {
        fn drop(&mut self) {
            self.task.abort();
        }
    }

    /// `script` stands in for the window. `$1` is a directory, where `log`
    /// is what this returns with [`Desktop::log`].
    fn desktop(script: &str) -> Desktop {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("window.sh");
        std::fs::write(&path, script).unwrap();
        let open = dir.path().join("open.sh");
        std::fs::write(
            &open,
            format!(
                "#!/bin/sh\necho \"$@\" >> {}/opened\n",
                dir.path().display()
            ),
        )
        .unwrap();
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&open, std::fs::Permissions::from_mode(0o700)).unwrap();
        let transfers = Transfers::default();
        let notified = Arc::new(Mutex::new(Vec::new()));
        let (root, texts) = (dir.path().to_owned(), notified.clone());
        let programs = Programs {
            window: Box::new(move || {
                let mut command = Command::new("/bin/sh");
                command.arg(&path).arg(&root);
                Ok(Some(command))
            }),
            open,
            notify: Box::new(move |text| lock(&texts).push(text.to_owned())),
        };
        let task = tokio::spawn(transfers.clone().run(programs));
        Desktop {
            dir,
            transfers,
            notified,
            task,
        }
    }

    impl Desktop {
        /// Notices of a transfer that has been going on for a while.
        fn notices(&self) -> Notices {
            let (notices, _) = Notices::captured("mac");
            notices.shown_in(&self.transfers, Instant::now() - SHOW_AFTER)
        }

        fn log(&self, name: &str) -> String {
            std::fs::read_to_string(self.dir.path().join(name)).unwrap_or_default()
        }

        async fn until(&self, what: &str, ready: impl Fn(&Self) -> bool) {
            let start = Instant::now();
            while !ready(self) {
                assert!(
                    start.elapsed() < seconds(20.0),
                    "{what}: {}",
                    self.log("log")
                );
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        }
    }

    const KEEP_LOG: &str = "cat >> $1/log; echo end >> $1/log";

    #[tokio::test]
    async fn the_window_gets_every_state_and_ends_with_the_last_row() {
        let desktop = desktop(&format!("echo start >> $1/log; {KEEP_LOG}"));
        let notices = desktop.notices();
        desktop
            .until("running", |d| d.log("log").contains("running"))
            .await;
        notices.placed("Work".into(), vec!["/w/a".into()]);
        drop(notices);
        desktop
            .until("done", |d| d.log("log").contains("\"done\""))
            .await;
        assert!(!desktop.log("log").contains("end\n"));
        // As the window does after a while.
        let id = *desktop.transfers.rows().list.keys().next().unwrap();
        let programs = Programs::system();
        let request = Request {
            id,
            action: Action::Close,
        };
        desktop.transfers.handle(request, &programs);
        desktop.transfers.0.changed.notify_one();
        desktop
            .until("end", |d| d.log("log").contains("end\n"))
            .await;
        // The next transfer gets a new one.
        let _notices = desktop.notices();
        desktop
            .until("again", |d| d.log("log").matches("start\n").count() == 2)
            .await;
        assert!(lock(&desktop.notified).is_empty());
    }

    #[tokio::test]
    async fn clicks_cancel_show_files_and_close() {
        let desktop = desktop(
            "while read -r line; do case $line in \
             *running*) echo junk; echo '{\"id\":1,\"action\":\"reveal\"}'; echo '{\"id\":9,\"action\":\"cancel\"}'; echo '{\"id\":1,\"action\":\"cancel\"}';; \
             *failed*) echo '{\"id\":2,\"action\":\"reveal\"}'; echo '{\"id\":2,\"action\":\"close\"}';; \
             esac; done",
        );
        let notices = desktop.notices();
        let control = notices.control();
        desktop.until("cancelled", |_| control.is_cancelled()).await;
        assert!(notices.end_cancelled());
        // A failure at the same time is no second result.
        notices.failed(&io::ErrorKind::StorageFull.into());
        drop(notices);
        let (_, end) = {
            let rows = desktop.transfers.rows();
            let entry = rows.list.get(&1).unwrap();
            (entry.shown, entry.end.clone().unwrap())
        };
        assert_eq!(end.outcome, Some(Outcome::Cancelled));
        assert_eq!(desktop.log("opened"), "");

        let notices = desktop.notices();
        notices.kept(&["/drops/a b".into(), "/drops/c".into()]);
        notices.failed(&failure::error(failure::Reason::NotPlaced));
        drop(notices);
        desktop
            .until("closed", |d| !d.transfers.rows().list.contains_key(&2))
            .await;
        desktop
            .until("opened", |d| !d.log("opened").is_empty())
            .await;
        assert_eq!(desktop.log("opened"), "-R /drops/a b /drops/c\n");
    }

    #[tokio::test]
    async fn a_window_that_ends_is_replaced_and_told_everything() {
        let desktop = desktop(&format!(
            "if [ ! -e $1/first ]; then touch $1/first; head -n 2 > $1/before; exit 1; fi; {KEEP_LOG}"
        ));
        let first = desktop.notices();
        first.failed(&io::ErrorKind::StorageFull.into());
        drop(first);
        let _second = desktop.notices();
        desktop
            .until("both rows", |d| {
                let log = d.log("log");
                log.contains("\"id\":1") && log.contains("\"id\":2")
            })
            .await;
        assert!(desktop.log("log").contains("out of space"));
        assert!(lock(&desktop.notified).is_empty());
    }

    #[tokio::test]
    async fn notifications_replace_a_window_that_never_works() {
        let desktop = desktop("echo start >> $1/log; exit 1");
        let running = desktop.notices();
        let start = Instant::now();
        let failed = desktop.notices();
        failed.failed(&io::ErrorKind::StorageFull.into());
        drop(failed);
        desktop
            .until("notified", |d| !lock(&d.notified).is_empty())
            .await;
        assert!(start.elapsed() < FAILURE_SPAN);
        assert_eq!(desktop.log("log").lines().count(), MAX_FAILURES);
        // From now on as on Windows: the start if it is large, and what the
        // user has to know.
        running.receiving(None, None);
        desktop
            .until("start", |d| lock(&d.notified).len() == 2)
            .await;
        running.placed("Work".into(), vec![]);
        drop(running);
        let ready = desktop.notices();
        ready.paste_ready();
        drop(ready);
        desktop
            .until("ready", |d| lock(&d.notified).len() == 3)
            .await;
        let texts = lock(&desktop.notified).clone();
        assert!(texts[0].contains("out of space"), "{texts:?}");
        assert!(texts[1].contains("Receiving"), "{texts:?}");
        assert!(texts[2].contains("Press paste again"), "{texts:?}");
        assert!(desktop.transfers.rows().list.is_empty());
        assert_eq!(desktop.log("log").lines().count(), MAX_FAILURES);
    }

    #[tokio::test]
    async fn a_window_that_hangs_does_not_hold_up_transfers() {
        let desktop = desktop("echo start >> $1/log; sleep 60");
        let notices = desktop.notices();
        // More than fits into the pipe.
        let long = "x".repeat(300_000);
        notices.set_subject(Subject::Named(long));
        desktop.until("start", |d| !d.log("log").is_empty()).await;
        let start = Instant::now();
        for _ in 0..1000 {
            notices.update_row(|entry| entry.done += 1);
        }
        assert!(start.elapsed() < seconds(1.0));
        desktop
            .until("replaced", |d| d.log("log").lines().count() >= 2)
            .await;
    }

    #[tokio::test]
    async fn test_instances_show_nothing() {
        let transfers = Transfers::default();
        let programs = Programs {
            window: Box::new(|| Ok(None)),
            open: "/usr/bin/false".into(),
            notify: Box::new(|text| panic!("{text}")),
        };
        let task = tokio::spawn(transfers.clone().run(programs));
        let (notices, _) = Notices::captured("mac");
        let notices = notices.shown_in(&transfers, Instant::now());
        notices.failed(&io::ErrorKind::StorageFull.into());
        drop(notices);
        while !transfers.rows().list.is_empty() {
            assert!(!task.is_finished());
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        task.abort();
    }

    #[test]
    fn stopping_waits_for_transfers_to_clean_up_but_not_forever() {
        let transfers = Transfers::default();
        let (notices, _) = Notices::captured("mac");
        let notices = notices.shown_in(&transfers, Instant::now());
        let cleaning = std::thread::spawn(move || {
            while !notices.control().is_cancelled() {
                std::thread::sleep(Duration::from_millis(1));
            }
            std::thread::sleep(Duration::from_millis(100));
            // Read first: `stop` may return before `drop` does.
            let cleaned = Instant::now();
            drop(notices);
            cleaned
        });
        transfers.stop();
        assert!(Instant::now() >= cleaning.join().unwrap());

        let transfers = Transfers::default();
        let _stuck = transfers.active();
        let start = Instant::now();
        transfers.cancel_all();
        std::thread::sleep(Duration::from_millis(500));
        transfers.stop();
        let elapsed = start.elapsed();
        assert!(elapsed >= WIND_DOWN && elapsed < WIND_DOWN + seconds(0.5));
        // Too late to start something.
        let (notices, _) = Notices::captured("mac");
        let late = notices.shown_in(&transfers, Instant::now());
        assert!(late.commit().is_err());
    }
}
