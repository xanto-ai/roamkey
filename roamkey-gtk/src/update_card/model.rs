//! What the update card shows for an [`UpdateView`], without any widgets:
//! which texts, computers and buttons, and what each button asks for.

use roamkey_ipc::{
    FrontendRequest,
    update::{
        ComputerStage, UpdateCheck, UpdateComputer, UpdateError, UpdateLead, UpdateOffer,
        UpdatePhase, UpdatePlan, UpdateRun, UpdateSupport, UpdateView,
    },
};

use crate::i18n::{Language, tr};

/// Colour of the dot next to the title or a computer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    /// Something to do or under way.
    Active,
    Good,
    Attention,
    Bad,
    Off,
}

impl Tone {
    /// One of [`crate::device_tile::STATUS_CSS_CLASSES`].
    pub fn css_class(self) -> &'static str {
        match self {
            Tone::Active => "status-wait",
            Tone::Good => "status-ok",
            Tone::Attention => "status-busy",
            Tone::Bad => "status-alert",
            Tone::Off => "status-off",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Title {
    Available(String),
    /// This computer is up to date, others are not.
    Behind,
    Preparing(String),
    WaitingForFiles,
    BlockedHere,
    BlockedOne(String),
    BlockedSome(usize),
    Countdown(u8),
    Installing(String),
    Done(String),
    OneMoreStep,
    NotAll,
    NotDone,
}

impl Title {
    pub fn text(&self) -> String {
        match self {
            Title::Available(v) => tr!("update-available", version = v.clone()),
            Title::Behind => tr!("update-behind"),
            Title::Preparing(v) => tr!("update-preparing", version = v.clone()),
            Title::WaitingForFiles => tr!("update-waiting-files"),
            Title::BlockedHere => tr!("update-blocked-here"),
            Title::BlockedOne(name) => tr!("update-blocked-one", name = name.clone()),
            Title::BlockedSome(n) => tr!("update-blocked-some", n = *n),
            Title::Countdown(n) => tr!("update-countdown", n = *n),
            Title::Installing(v) => tr!("update-installing", version = v.clone()),
            Title::Done(v) => tr!("update-done", version = v.clone()),
            Title::OneMoreStep => tr!("update-one-more-step"),
            Title::NotAll => tr!("update-not-all"),
            Title::NotDone => tr!("update-not-done"),
        }
    }
}

/// How one computer is doing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Note {
    Plan(UpdatePlan),
    /// It could be updated, but not from this computer.
    UpdateThere,
    Stage(ComputerStage, u8),
    Error(UpdateError),
    NeedsPermission {
        here: bool,
    },
}

impl Note {
    pub fn text(self) -> String {
        match self {
            Note::Plan(plan) => plan_text(plan),
            Note::UpdateThere => tr!("update-plan-there"),
            Note::Stage(stage, percent) => match stage {
                ComputerStage::Idle => tr!("update-stage-idle"),
                ComputerStage::Downloading => tr!("update-stage-downloading", n = percent),
                ComputerStage::Checking => tr!("update-stage-checking"),
                ComputerStage::Ready => tr!("update-stage-ready"),
                ComputerStage::Installing => tr!("update-stage-installing"),
                ComputerStage::Done => tr!("update-stage-done"),
                ComputerStage::Failed => error_text(UpdateError::Other),
                ComputerStage::RolledBack => tr!("update-rolled-back"),
            },
            Note::Error(error) => error_text(error),
            Note::NeedsPermission { here: true } => tr!("update-needs-permission-here"),
            Note::NeedsPermission { here: false } => tr!("update-needs-permission"),
        }
    }

    fn tone(self) -> Tone {
        match self {
            Note::Plan(UpdatePlan::Update) => Tone::Active,
            Note::Plan(UpdatePlan::Current) => Tone::Good,
            Note::Plan(UpdatePlan::Offline) => Tone::Off,
            Note::Plan(UpdatePlan::Manual(_) | UpdatePlan::TooOld) | Note::UpdateThere => {
                Tone::Attention
            }
            Note::Stage(ComputerStage::Ready | ComputerStage::Done, _) => Tone::Good,
            Note::Stage(ComputerStage::Failed | ComputerStage::RolledBack, _) => Tone::Bad,
            Note::Stage(..) => Tone::Active,
            Note::Error(_) => Tone::Bad,
            Note::NeedsPermission { .. } => Tone::Attention,
        }
    }
}

fn plan_text(plan: UpdatePlan) -> String {
    tr!(match plan {
        UpdatePlan::Update => "update-plan-update",
        UpdatePlan::Current => "update-plan-current",
        UpdatePlan::Offline => "update-plan-offline",
        UpdatePlan::TooOld => "update-plan-too-old",
        UpdatePlan::Manual(UpdateSupport::Platform) => "update-plan-platform",
        UpdatePlan::Manual(UpdateSupport::DiskImage) => "update-plan-disk-image",
        UpdatePlan::Manual(UpdateSupport::NotWritable) => "update-plan-not-writable",
        // Without release keys it was not made by us either.
        UpdatePlan::Manual(
            UpdateSupport::NotInstalled | UpdateSupport::NoKeys | UpdateSupport::Yes,
        ) => "update-plan-not-installed",
    })
}

pub fn error_text(error: UpdateError) -> String {
    tr!(match error {
        UpdateError::NoInfo => "update-error-no-info",
        UpdateError::BadInfo => "update-error-bad-info",
        UpdateError::NotOffered => "update-error-not-offered",
        UpdateError::Download => "update-error-download",
        UpdateError::Corrupt => "update-error-corrupt",
        UpdateError::Publisher => "update-error-publisher",
        UpdateError::NoSpace => "update-error-no-space",
        UpdateError::NotWritable => "update-error-not-writable",
        UpdateError::SystemTooOld => "update-error-system-too-old",
        UpdateError::Install => "update-error-install",
        UpdateError::DidNotStart => "update-error-did-not-start",
        UpdateError::Busy => "update-error-busy",
        UpdateError::Interrupted => "update-error-interrupted",
        UpdateError::Offline => "update-error-offline",
        UpdateError::Missing => "update-error-missing",
        UpdateError::Other => "update-error-other",
    })
}

/// A line below the title.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Line {
    ThisHas(String),
    ThisIsNew(String),
    /// So many of the computers will be updated.
    Count(usize, usize),
    OnHost(String),
    ByHand,
    KeepWorking,
    KeepWorkingAll,
    FilesMoving,
    NothingInstalled,
    WillReopen,
    AllDone(usize),
    StartedBy(String),
    /// About the only computer there is, which gets no list.
    Note(Note),
}

impl Line {
    pub fn text(&self) -> String {
        match self {
            Line::ThisHas(v) => tr!("update-this-has", version = v.clone()),
            Line::ThisIsNew(v) => tr!("update-this-is-new", version = v.clone()),
            Line::Count(n, m) => tr!("update-count", n = *n, m = *m),
            Line::OnHost(name) => tr!("update-on-host", name = name.clone()),
            Line::ByHand => tr!("update-by-hand"),
            Line::KeepWorking => tr!("update-keep-working"),
            Line::KeepWorkingAll => tr!("update-keep-working-all"),
            Line::FilesMoving => tr!("update-files-moving"),
            Line::NothingInstalled => tr!("update-nothing-installed"),
            Line::WillReopen => tr!("update-will-reopen"),
            Line::AllDone(n) => tr!("update-all-done", n = *n),
            Line::StartedBy(name) => tr!("update-started-by", name = name.clone()),
            Line::Note(note) => note.text(),
        }
    }
}

/// A computer in the list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    /// `None` for this computer.
    pub name: Option<String>,
    pub version: Option<String>,
    pub notes: Vec<Note>,
}

impl Row {
    pub fn name_text(&self) -> String {
        match &self.name {
            Some(name) => name.clone(),
            None => tr!("update-this-computer"),
        }
    }

    pub fn tone(&self) -> Tone {
        self.notes.first().map_or(Tone::Off, |n| n.tone())
    }
}

/// In the order they are shown; the last one is the suggested one, if any is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Button {
    /// Open the web page with the installers.
    Page,
    Skip,
    Cancel,
    WithoutFailed,
    Dismiss,
    Retry,
    /// Start again after a run that did not work for every computer.
    StartAgain,
    Start,
    StartAll,
}

impl Button {
    pub const ALL: [Button; 9] = [
        Button::Page,
        Button::Skip,
        Button::Cancel,
        Button::WithoutFailed,
        Button::Dismiss,
        Button::Retry,
        Button::StartAgain,
        Button::Start,
        Button::StartAll,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Button::Page => "update-page",
            Button::Skip => "update-skip",
            Button::Cancel => "update-cancel",
            Button::WithoutFailed => "update-without-failed",
            Button::Dismiss => "update-dismiss",
            Button::Retry | Button::StartAgain => "update-retry",
            Button::Start => "update-start",
            Button::StartAll => "update-start-all",
        }
    }

    pub fn is_suggested(self) -> bool {
        matches!(
            self,
            Button::Retry | Button::StartAgain | Button::Start | Button::StartAll
        )
    }
}

/// Everything the card shows. The version is the one its buttons are about.
#[derive(Clone, Debug, PartialEq)]
pub struct Card {
    pub version: String,
    pub title: Title,
    pub tone: Tone,
    pub lines: Vec<Line>,
    /// Empty unless there are several computers.
    pub rows: Vec<Row>,
    /// Of all computers together, 0 to 1.
    pub progress: Option<f64>,
    pub buttons: Vec<Button>,
    /// Whether this is about a new version the user can decide on, rather
    /// than an update that was started.
    pub offer: bool,
}

impl Card {
    /// What `button` asks the daemon for; `None` for [`Button::Page`].
    pub fn request(&self, button: Button) -> Option<FrontendRequest> {
        let version = self.version.clone();
        Some(match button {
            Button::Page => return None,
            Button::Skip => FrontendRequest::SkipUpdate { version },
            Button::Cancel => FrontendRequest::CancelUpdate,
            Button::WithoutFailed => FrontendRequest::UpdateWithoutFailed,
            Button::Dismiss => FrontendRequest::DismissUpdateResult,
            Button::Retry => FrontendRequest::RetryUpdate,
            Button::StartAgain | Button::Start | Button::StartAll => {
                FrontendRequest::StartUpdate { version }
            }
        })
    }
}

/// The card for `view`, or `None` when there is nothing to show. `asked`: the
/// user looked for a new version, so one they skipped is shown again.
pub fn card(view: &UpdateView, asked: bool) -> Option<Card> {
    match &view.run {
        Some(run) => Some(run_card(view, run)),
        None => view
            .offer
            .as_ref()
            .filter(|offer| is_offered(view) && (asked || !offer.skipped))
            .map(|offer| offer_card(view, offer)),
    }
}

/// Whether the offer is news for a computer. While looking again, or when
/// that did not work, what was found before still counts.
fn is_offered(view: &UpdateView) -> bool {
    match view.check {
        UpdateCheck::Available => true,
        UpdateCheck::Checking | UpdateCheck::Failed(_) => view.computers.iter().any(|c| {
            matches!(
                c.plan,
                UpdatePlan::Update | UpdatePlan::Manual(_) | UpdatePlan::TooOld
            )
        }),
        UpdateCheck::Never | UpdateCheck::UpToDate => false,
    }
}

/// Whether an update can be started here at all: not on Linux, and not
/// without release keys (U02, FR-033).
fn can_lead(view: &UpdateView) -> bool {
    view.lead == UpdateLead::Here
        && !matches!(
            view.support,
            UpdateSupport::Platform | UpdateSupport::NoKeys
        )
}

fn by_hand(plan: UpdatePlan) -> bool {
    matches!(plan, UpdatePlan::Manual(_) | UpdatePlan::TooOld)
}

fn offer_card(view: &UpdateView, offer: &UpdateOffer) -> Card {
    let this_plan = view.computers.iter().find(|c| c.this).map(|c| c.plan);
    let several = view.computers.len() > 1;
    let is_new = this_plan == Some(UpdatePlan::Current);
    let mut buttons = vec![Button::Skip];
    let mut lines = vec![if is_new {
        Line::ThisIsNew(view.current.clone())
    } else {
        Line::ThisHas(view.current.clone())
    }];
    let mut rows = Vec::new();
    match (&view.lead, this_plan) {
        // The host cannot update this one either.
        (_, Some(plan)) if by_hand(plan) && (!several || view.lead != UpdateLead::Here) => {
            lines.push(Line::Note(Note::Plan(plan)));
            buttons.push(Button::Page);
        }
        (UpdateLead::Host { name }, _) => lines.push(Line::OnHost(name.clone())),
        (UpdateLead::Here, _) => {
            if view.computers.iter().any(|c| by_hand(c.plan)) {
                lines.push(Line::ByHand);
                buttons.push(Button::Page);
            }
            if several {
                rows = view.computers.iter().map(|c| plan_row(view, c)).collect();
            }
            let updates = view
                .computers
                .iter()
                .filter(|c| c.plan == UpdatePlan::Update);
            let updates = updates.count();
            if several && !is_new && can_lead(view) {
                // The list has the versions, and may have to be scrolled.
                lines[0] = Line::Count(updates, view.computers.len());
            }
            match updates {
                _ if !can_lead(view) => {}
                0 => {}
                1 => buttons.push(Button::Start),
                _ => buttons.push(Button::StartAll),
            }
        }
    }
    buttons.sort();
    Card {
        version: offer.version.clone(),
        title: if is_new {
            Title::Behind
        } else {
            Title::Available(offer.version.clone())
        },
        tone: Tone::Active,
        lines,
        rows,
        progress: None,
        buttons,
        offer: true,
    }
}

fn plan_row(view: &UpdateView, computer: &UpdateComputer) -> Row {
    let there = computer.plan == UpdatePlan::Update && !can_lead(view);
    row(
        computer,
        vec![if there {
            Note::UpdateThere
        } else {
            Note::Plan(computer.plan)
        }],
    )
}

fn row(computer: &UpdateComputer, notes: Vec<Note>) -> Row {
    Row {
        name: (!computer.this).then(|| computer.name.clone()),
        version: computer.version.clone(),
        notes,
    }
}

/// How a computer is doing in the current run.
fn run_notes(computer: &UpdateComputer) -> Vec<Note> {
    let stage = Note::Stage(computer.stage, computer.percent);
    match (computer.stage, computer.error) {
        (ComputerStage::Done, _) if computer.needs_permission => {
            vec![Note::NeedsPermission {
                here: computer.this,
            }]
        }
        (ComputerStage::Done, _) => vec![stage],
        // Says already that the old version is back.
        (ComputerStage::RolledBack, Some(UpdateError::DidNotStart)) => {
            vec![Note::Error(UpdateError::DidNotStart)]
        }
        (ComputerStage::RolledBack, Some(error)) => vec![stage, Note::Error(error)],
        (_, Some(error)) => vec![Note::Error(error)],
        (_, None) => vec![stage],
    }
}

fn has_failed(computer: &UpdateComputer) -> bool {
    computer.stage != ComputerStage::Done && computer.error.is_some()
        || matches!(
            computer.stage,
            ComputerStage::Failed | ComputerStage::RolledBack
        )
}

/// Trying again hardly helps with this, getting the installer may.
fn is_for_the_user(error: UpdateError) -> bool {
    matches!(
        error,
        UpdateError::NoSpace | UpdateError::NotWritable | UpdateError::Install
    )
}

/// Cannot get ready: something went wrong, or it is not there any more.
fn is_stuck(computer: &UpdateComputer) -> bool {
    has_failed(computer) || computer.plan == UpdatePlan::Offline
}

fn progress(computers: &[&UpdateComputer]) -> f64 {
    let done: u32 = computers
        .iter()
        .map(|c| match c.stage {
            ComputerStage::Idle => 0,
            ComputerStage::Downloading => u32::from(c.percent.min(100)),
            _ => 100,
        })
        .sum();
    f64::from(done) / (100 * computers.len().max(1)) as f64
}

fn run_card(view: &UpdateView, run: &UpdateRun) -> Card {
    let version = run.version.clone();
    let started_here = run.started_by.is_none();
    let finished = run.phase == UpdatePhase::Finished;
    let mut computers: Vec<&UpdateComputer> = view
        .computers
        .iter()
        // The results include those the user went on without.
        .filter(|c| c.in_run || finished && has_failed(c))
        .collect();
    let mut lines: Vec<Line> = run
        .started_by
        .iter()
        .cloned()
        .map(Line::StartedBy)
        .collect();
    let mut buttons = Vec::new();
    let mut bar = None;
    let mut show_rows = computers.len() > 1;
    // The only computer has no list; how it is doing goes below the title.
    let alone = match computers.as_slice() {
        [only] => Some(run_notes(only)),
        _ => None,
    };
    let alone_lines = || alone.iter().flatten().copied().map(Line::Note);

    let (title, tone) = match run.phase {
        UpdatePhase::Preparing => {
            bar = Some(progress(&computers));
            lines.extend(alone_lines());
            lines.push(if show_rows {
                Line::KeepWorkingAll
            } else {
                Line::KeepWorking
            });
            buttons.push(Button::Cancel);
            (Title::Preparing(version.clone()), Tone::Active)
        }
        UpdatePhase::WaitingForFiles => {
            lines.push(Line::FilesMoving);
            show_rows = false;
            buttons.push(Button::Cancel);
            (Title::WaitingForFiles, Tone::Active)
        }
        UpdatePhase::Blocked => {
            // Those that hold up the update come first.
            let any_failed = computers.iter().any(|c| is_stuck(c));
            let holds_up = |c: &UpdateComputer| {
                if any_failed {
                    is_stuck(c)
                } else {
                    c.stage != ComputerStage::Ready
                }
            };
            computers.sort_by_key(|c| !holds_up(c));
            let stuck: Vec<_> = computers.iter().filter(|c| holds_up(c)).collect();
            let title = match stuck.as_slice() {
                [c] if c.this => Title::BlockedHere,
                [c] => Title::BlockedOne(c.name.clone()),
                all => Title::BlockedSome(all.len()),
            };
            lines.extend(alone_lines());
            lines.push(Line::NothingInstalled);
            buttons.extend([Button::Cancel, Button::Retry]);
            if !stuck.is_empty() && stuck.len() < computers.len() {
                buttons.push(Button::WithoutFailed);
            }
            (title, Tone::Attention)
        }
        UpdatePhase::Countdown { secs } => {
            lines.push(Line::WillReopen);
            show_rows = false;
            buttons.push(Button::Cancel);
            (Title::Countdown(secs), Tone::Active)
        }
        UpdatePhase::Installing => {
            lines.push(Line::WillReopen);
            (Title::Installing(version.clone()), Tone::Active)
        }
        UpdatePhase::Finished => {
            let done = |c: &&UpdateComputer| c.stage == ComputerStage::Done;
            let updated = computers.iter().filter(|c| done(c)).count();
            let failed = computers.len() - updated;
            let step_left = computers.iter().any(|c| done(c) && c.needs_permission);
            // Trying again is a new update, with what is possible now.
            let again = can_lead(view)
                && view.offer.as_ref().is_some_and(|o| o.version == version)
                && computers
                    .iter()
                    .any(|c| !done(c) && c.plan == UpdatePlan::Update);
            if failed > 0 && again && started_here {
                buttons.push(Button::StartAgain);
            }
            buttons.push(Button::Dismiss);
            if failed == 0 && !step_left {
                show_rows = false;
                if updated > 1 {
                    lines.push(Line::AllDone(updated));
                }
                (Title::Done(version.clone()), Tone::Good)
            } else {
                lines.extend(alone_lines());
                match (updated, failed) {
                    (_, 0) => (Title::OneMoreStep, Tone::Attention),
                    (0, _) => (Title::NotDone, Tone::Bad),
                    _ => (Title::NotAll, Tone::Attention),
                }
            }
        }
    };
    let results = matches!(run.phase, UpdatePhase::Blocked | UpdatePhase::Finished);
    let by_hand = |c: &&UpdateComputer| has_failed(c) && c.error.is_some_and(is_for_the_user);
    if results && computers.iter().any(by_hand) {
        buttons.push(Button::Page);
    }
    if !started_here {
        // It is decided on the host; only the result can be put away.
        buttons.retain(|b| *b == Button::Dismiss);
    }
    buttons.sort();
    let notes = |c: &UpdateComputer| {
        if run.phase == UpdatePhase::Blocked && is_stuck(c) && !has_failed(c) {
            vec![Note::Error(UpdateError::Offline)]
        } else {
            run_notes(c)
        }
    };
    let rows = if show_rows {
        computers.iter().map(|c| row(c, notes(c))).collect()
    } else {
        Vec::new()
    };
    Card {
        version,
        title,
        tone,
        lines,
        rows,
        progress: bar,
        buttons,
        offer: false,
    }
}

/// What is new in `offer`, in `lang` or else in English.
pub fn notes(offer: &UpdateOffer, lang: Language) -> Option<&str> {
    let of = |tag: &str| {
        let found = offer
            .notes
            .iter()
            .find(|(l, _)| l.eq_ignore_ascii_case(tag));
        found.map(|(_, text)| text.trim()).filter(|t| !t.is_empty())
    };
    of(lang.tag()).or_else(|| of(Language::En.tag()))
}

/// The page of `offer`, unless it is not a plain web address.
pub fn page(offer: &UpdateOffer) -> Option<&str> {
    let is_web = offer.page.starts_with("https://");
    is_web.then_some(offer.page.as_str())
}

/// The row with the result of the last check in the settings.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckRow {
    pub result: CheckResult,
    /// Looking again is possible.
    pub can_check: bool,
    /// The main window has a card to look at.
    pub can_view: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CheckResult {
    Never,
    Checking,
    UpToDate,
    Found(Title),
    Failed(UpdateError),
}

impl CheckResult {
    /// One message, or one per line.
    pub fn text(&self) -> String {
        match self {
            CheckResult::Never => tr!("update-check-never"),
            CheckResult::Checking => tr!("update-checking"),
            CheckResult::UpToDate => tr!("update-up-to-date"),
            CheckResult::Found(title) => title.text(),
            CheckResult::Failed(error) => {
                format!("{}\n{}", tr!("update-check-failed"), error_text(*error))
            }
        }
    }
}

pub fn check_row(view: &UpdateView) -> CheckRow {
    let card = card(view, true);
    let result = match (&card, view.check) {
        (Some(card), _) if view.run.is_some() => CheckResult::Found(card.title.clone()),
        (_, UpdateCheck::Never) => CheckResult::Never,
        (_, UpdateCheck::Checking) => CheckResult::Checking,
        (_, UpdateCheck::Failed(error)) => CheckResult::Failed(error),
        (Some(card), UpdateCheck::Available) => CheckResult::Found(card.title.clone()),
        (_, UpdateCheck::UpToDate | UpdateCheck::Available) => CheckResult::UpToDate,
    };
    CheckRow {
        can_check: view.run.is_none() && view.check != UpdateCheck::Checking,
        can_view: matches!(result, CheckResult::Found(_)),
        result,
    }
}

/// Whether this copy can look for new versions at all.
pub fn can_check(view: &UpdateView) -> bool {
    view.support != UpdateSupport::NoKeys
}

/// Decides when to tell the daemon that the user has the new version in
/// front of them: once per version each time the card comes into view.
#[derive(Debug, Default)]
pub struct Seen(Option<String>);

impl Seen {
    /// `shown`: the offered version, while its card is on screen.
    pub fn report(&mut self, shown: Option<&str>) -> Option<FrontendRequest> {
        if self.0.as_deref() == shown {
            return None;
        }
        self.0 = shown.map(str::to_owned);
        shown.map(|version| FrontendRequest::UpdateSeen {
            version: version.to_owned(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn computer(name: &str, plan: UpdatePlan) -> UpdateComputer {
        UpdateComputer {
            key: name.into(),
            name: name.into(),
            this: name == "this",
            version: Some("0.20.0".into()),
            plan,
            in_run: false,
            stage: ComputerStage::Idle,
            percent: 0,
            error: None,
            needs_permission: false,
        }
    }

    fn offered(computers: Vec<UpdateComputer>) -> UpdateView {
        UpdateView {
            current: "0.20.0".into(),
            auto_check: true,
            support: UpdateSupport::Yes,
            check: UpdateCheck::Available,
            offer: Some(UpdateOffer {
                version: "0.21.0".into(),
                published: "2026-12-25".into(),
                notes: [("en".to_owned(), "new".to_owned())].into(),
                page: "https://example.invalid/".into(),
                skipped: false,
            }),
            lead: UpdateLead::Here,
            computers,
            run: None,
        }
    }

    fn alone() -> UpdateView {
        offered(vec![computer("this", UpdatePlan::Update)])
    }

    /// `this`, `a`, `b`, … at these stages, all taking part.
    fn running(phase: UpdatePhase, stages: &[(ComputerStage, Option<UpdateError>)]) -> UpdateView {
        let names = ["this", "a", "b", "c"];
        let computers = names.iter().zip(stages).map(|(name, (stage, error))| {
            let plan = match stage {
                ComputerStage::Done => UpdatePlan::Current,
                _ => UpdatePlan::Update,
            };
            UpdateComputer {
                in_run: true,
                stage: *stage,
                error: *error,
                ..computer(name, plan)
            }
        });
        UpdateView {
            run: Some(UpdateRun {
                version: "0.21.0".into(),
                started_by: None,
                phase,
            }),
            ..offered(computers.collect())
        }
    }

    fn shown(view: &UpdateView) -> Card {
        card(view, false).expect("a card")
    }

    const READY: (ComputerStage, Option<UpdateError>) = (ComputerStage::Ready, None);
    const DONE: (ComputerStage, Option<UpdateError>) = (ComputerStage::Done, None);
    const NO_SPACE: (ComputerStage, Option<UpdateError>) =
        (ComputerStage::Failed, Some(UpdateError::NoSpace));

    #[test]
    fn nothing_is_shown_without_a_new_version() {
        let mut view = alone();
        view.offer = None;
        assert_eq!(card(&view, true), None);
        for check in [UpdateCheck::Never, UpdateCheck::UpToDate] {
            let view = UpdateView { check, ..alone() };
            assert_eq!(card(&view, true), None, "{check:?}");
        }
    }

    #[test]
    fn looking_again_keeps_what_was_found() {
        for check in [
            UpdateCheck::Checking,
            UpdateCheck::Failed(UpdateError::NoInfo),
        ] {
            assert!(card(&UpdateView { check, ..alone() }, false).is_some());
            let current = offered(vec![computer("this", UpdatePlan::Current)]);
            let view = UpdateView { check, ..current };
            assert_eq!(card(&view, false), None, "{check:?}");
        }
    }

    #[test]
    fn a_skipped_version_shows_only_when_asked_for() {
        let mut view = alone();
        view.offer.as_mut().unwrap().skipped = true;
        assert_eq!(card(&view, false), None);
        assert!(card(&view, true).unwrap().buttons.contains(&Button::Start));
        // An update that runs shows in any case.
        view.run = running(UpdatePhase::Preparing, &[READY]).run;
        assert!(card(&view, false).is_some());
    }

    #[test]
    fn one_computer_gets_update_and_several_get_update_all() {
        let card = shown(&alone());
        assert_eq!(card.title, Title::Available("0.21.0".into()));
        assert_eq!(card.lines, [Line::ThisHas("0.20.0".into())]);
        assert_eq!(card.buttons, [Button::Skip, Button::Start]);
        assert!(card.rows.is_empty() && card.offer);

        let mut view = offered(vec![
            computer("this", UpdatePlan::Update),
            computer("a", UpdatePlan::Update),
            computer("b", UpdatePlan::Offline),
        ]);
        let card = shown(&view);
        assert_eq!(card.buttons, [Button::Skip, Button::StartAll]);
        assert_eq!(card.lines, [Line::Count(2, 3)]);
        assert_eq!(card.rows.len(), 3);
        assert_eq!(card.rows[0].name, None);
        assert_eq!(card.rows[2].notes, [Note::Plan(UpdatePlan::Offline)]);

        view.computers[1].plan = UpdatePlan::TooOld;
        let card = shown(&view);
        assert_eq!(card.buttons, [Button::Page, Button::Skip, Button::Start]);
        assert_eq!(card.lines.last(), Some(&Line::ByHand));
    }

    #[test]
    fn only_the_others_are_behind() {
        let mut view = offered(vec![
            computer("this", UpdatePlan::Current),
            computer("a", UpdatePlan::Update),
        ]);
        view.current = "0.21.0".into();
        let card = shown(&view);
        assert_eq!(card.title, Title::Behind);
        assert_eq!(card.lines, [Line::ThisIsNew("0.21.0".into())]);
        assert_eq!(card.buttons, [Button::Skip, Button::Start]);
    }

    #[test]
    fn a_member_is_led_to_its_host() {
        let mut view = alone();
        view.lead = UpdateLead::Host { name: "a".into() };
        let card = shown(&view);
        assert_eq!(card.lines.last(), Some(&Line::OnHost("a".into())));
        assert_eq!(card.buttons, [Button::Skip]);
        // The host cannot help with a copy that has to be replaced by hand.
        let plan = UpdatePlan::Manual(UpdateSupport::DiskImage);
        view.computers[0].plan = plan;
        let card = shown(&view);
        assert_eq!(card.lines.last(), Some(&Line::Note(Note::Plan(plan))));
        assert_eq!(card.buttons, [Button::Page, Button::Skip]);
    }

    #[test]
    fn linux_never_offers_to_update() {
        let plan = UpdatePlan::Manual(UpdateSupport::Platform);
        let mut view = offered(vec![computer("this", plan)]);
        view.support = UpdateSupport::Platform;
        let card = shown(&view);
        assert_eq!(card.lines.last(), Some(&Line::Note(Note::Plan(plan))));
        assert_eq!(card.buttons, [Button::Page, Button::Skip]);

        view.computers.push(computer("a", UpdatePlan::Update));
        let card = shown(&view);
        assert_eq!(card.rows[1].notes, [Note::UpdateThere]);
        assert_eq!(card.buttons, [Button::Page, Button::Skip]);
    }

    #[test]
    fn preparing_and_waiting_can_be_cancelled_but_not_installing() {
        for (phase, title) in [
            (UpdatePhase::Preparing, Title::Preparing("0.21.0".into())),
            (UpdatePhase::WaitingForFiles, Title::WaitingForFiles),
            (UpdatePhase::Countdown { secs: 3 }, Title::Countdown(3)),
        ] {
            let card = shown(&running(phase, &[READY, READY]));
            assert_eq!((card.title, card.offer), (title, false));
            assert_eq!(card.buttons, [Button::Cancel]);
        }
        let card = shown(&running(UpdatePhase::Installing, &[READY, READY]));
        assert!(card.buttons.is_empty());
        assert_eq!(card.lines, [Line::WillReopen]);
    }

    #[test]
    fn progress_is_that_of_all_computers() {
        let downloading = (ComputerStage::Downloading, None);
        let mut view = running(UpdatePhase::Preparing, &[READY, downloading]);
        view.computers[1].percent = 50;
        // Not taking part.
        view.computers.push(computer("c", UpdatePlan::Offline));
        let card = shown(&view);
        assert_eq!(card.progress, Some(0.75));
        assert_eq!(card.rows.len(), 2);
        assert_eq!(
            card.rows[1].notes,
            [Note::Stage(ComputerStage::Downloading, 50)]
        );
    }

    #[test]
    fn blocked_names_the_computer_and_offers_the_others() {
        let card = shown(&running(UpdatePhase::Blocked, &[READY, NO_SPACE, READY]));
        assert_eq!(card.title, Title::BlockedOne("a".into()));
        assert_eq!(card.rows[0].name.as_deref(), Some("a"));
        assert_eq!(card.rows[0].notes, [Note::Error(UpdateError::NoSpace)]);
        assert_eq!(
            card.buttons,
            [
                Button::Page,
                Button::Cancel,
                Button::WithoutFailed,
                Button::Retry
            ]
        );

        let card = shown(&running(UpdatePhase::Blocked, &[NO_SPACE, NO_SPACE]));
        assert_eq!(card.title, Title::BlockedSome(2));
        assert_eq!(card.buttons, [Button::Page, Button::Cancel, Button::Retry]);

        // Not when the network is the problem.
        let download = (ComputerStage::Failed, Some(UpdateError::Download));
        let card = shown(&running(UpdatePhase::Blocked, &[download]));
        assert_eq!(card.buttons, [Button::Cancel, Button::Retry]);

        let card = shown(&running(UpdatePhase::Blocked, &[NO_SPACE]));
        assert_eq!(card.title, Title::BlockedHere);
        assert!(card.rows.is_empty());
        assert_eq!(
            card.lines,
            [
                Line::Note(Note::Error(UpdateError::NoSpace)),
                Line::NothingInstalled
            ]
        );
    }

    #[test]
    fn a_computer_that_went_offline_is_not_ready() {
        let mut view = running(UpdatePhase::Blocked, &[READY, READY]);
        view.computers[1].plan = UpdatePlan::Offline;
        let card = shown(&view);
        assert_eq!(card.title, Title::BlockedOne("a".into()));
        assert_eq!(card.rows[0].notes, [Note::Error(UpdateError::Offline)]);
    }

    #[test]
    fn success_is_brief_and_failure_is_explained() {
        let card = shown(&running(UpdatePhase::Finished, &[DONE, DONE]));
        assert_eq!(card.title, Title::Done("0.21.0".into()));
        assert_eq!(card.lines, [Line::AllDone(2)]);
        assert!(card.rows.is_empty());
        assert_eq!(card.buttons, [Button::Dismiss]);

        let back = (ComputerStage::RolledBack, Some(UpdateError::Install));
        let mut view = running(UpdatePhase::Finished, &[DONE, back]);
        let card = shown(&view);
        assert_eq!(card.title, Title::NotAll);
        assert_eq!(
            card.rows[1].notes,
            [
                Note::Stage(ComputerStage::RolledBack, 0),
                Note::Error(UpdateError::Install)
            ]
        );
        assert_eq!(
            card.buttons,
            [Button::Page, Button::Dismiss, Button::StartAgain]
        );
        // It is not there to try again with, or something newer came out.
        view.computers[1].plan = UpdatePlan::Offline;
        assert_eq!(shown(&view).buttons, [Button::Page, Button::Dismiss]);
        view.computers[1].plan = UpdatePlan::Update;
        view.offer.as_mut().unwrap().version = "0.22.0".into();
        assert_eq!(shown(&view).buttons, [Button::Page, Button::Dismiss]);
    }

    #[test]
    fn a_missing_permission_is_not_a_success() {
        let mut view = running(UpdatePhase::Finished, &[DONE, DONE]);
        view.computers[1].needs_permission = true;
        let card = shown(&view);
        assert_eq!(card.title, Title::OneMoreStep);
        assert_eq!(card.tone, Tone::Attention);
        assert_eq!(card.rows[1].notes, [Note::NeedsPermission { here: false }]);

        let mut view = running(UpdatePhase::Finished, &[DONE]);
        view.computers[0].needs_permission = true;
        let here = Line::Note(Note::NeedsPermission { here: true });
        assert_eq!(shown(&view).lines, [here]);
    }

    #[test]
    fn those_left_behind_are_in_the_results_only() {
        let mut view = running(UpdatePhase::Finished, &[DONE, DONE, NO_SPACE]);
        view.computers[2].in_run = false;
        assert_eq!(shown(&view).title, Title::NotAll);
        view.run.as_mut().unwrap().phase = UpdatePhase::Preparing;
        assert_eq!(shown(&view).rows.len(), 2);
    }

    #[test]
    fn an_update_started_elsewhere_has_no_buttons() {
        for phase in [
            UpdatePhase::Preparing,
            UpdatePhase::WaitingForFiles,
            UpdatePhase::Blocked,
            UpdatePhase::Countdown { secs: 9 },
            UpdatePhase::Installing,
        ] {
            let mut view = running(phase, &[NO_SPACE]);
            view.run.as_mut().unwrap().started_by = Some("a".into());
            let card = shown(&view);
            assert!(card.buttons.is_empty(), "{phase:?}");
            assert_eq!(card.lines[0], Line::StartedBy("a".into()));
        }
        let mut view = running(UpdatePhase::Finished, &[NO_SPACE]);
        view.run.as_mut().unwrap().started_by = Some("a".into());
        assert_eq!(shown(&view).buttons, [Button::Dismiss]);
    }

    #[test]
    fn buttons_are_about_the_version_shown() {
        let card = shown(&alone());
        assert!(card.request(Button::Page).is_none());
        for button in [Button::Start, Button::StartAll, Button::StartAgain] {
            assert!(matches!(
                card.request(button),
                Some(FrontendRequest::StartUpdate { version }) if version == "0.21.0"
            ));
        }
        assert!(matches!(
            card.request(Button::Skip),
            Some(FrontendRequest::SkipUpdate { version }) if version == "0.21.0"
        ));
    }

    #[test]
    fn notes_are_in_the_language_or_in_english() {
        let mut offer = alone().offer.unwrap();
        offer.notes.insert("zh-Hans".into(), "新".into());
        offer.notes.insert("de".into(), "  ".into());
        assert_eq!(notes(&offer, Language::ZhHans), Some("新"));
        assert_eq!(notes(&offer, Language::De), Some("new"));
        assert_eq!(notes(&offer, Language::Fr), Some("new"));
        offer.notes.clear();
        assert_eq!(notes(&offer, Language::En), None);
    }

    #[test]
    fn only_web_pages_are_opened() {
        let mut offer = alone().offer.unwrap();
        assert!(page(&offer).is_some());
        for other in ["", "http://example.invalid/", "file:///tmp/x"] {
            offer.page = other.into();
            assert_eq!(page(&offer), None, "{other}");
        }
    }

    #[test]
    fn the_settings_tell_the_result_of_a_check() {
        let row = |check| check_row(&UpdateView { check, ..alone() });
        let found = CheckResult::Found(Title::Available("0.21.0".into()));
        assert_eq!(row(UpdateCheck::Available).result, found);
        assert!(row(UpdateCheck::Available).can_view);
        assert_eq!(row(UpdateCheck::Never).result, CheckResult::Never);
        assert_eq!(row(UpdateCheck::UpToDate).result, CheckResult::UpToDate);
        let checking = row(UpdateCheck::Checking);
        assert_eq!(checking.result, CheckResult::Checking);
        assert!(!checking.can_check && !checking.can_view);
        let error = UpdateError::NoInfo;
        let failed = row(UpdateCheck::Failed(error));
        assert_eq!(failed.result, CheckResult::Failed(error));
        assert!(failed.can_check);
        // Also a version the user does not want to be reminded of.
        let mut view = alone();
        view.offer.as_mut().unwrap().skipped = true;
        assert!(check_row(&view).can_view);
        let view = running(UpdatePhase::Installing, &[READY]);
        assert!(!check_row(&view).can_check && check_row(&view).can_view);
    }

    #[test]
    fn a_version_is_seen_once_each_time_it_comes_into_view() {
        let mut seen = Seen::default();
        let mut sent = |shown| match seen.report(shown) {
            Some(FrontendRequest::UpdateSeen { version }) => Some(version),
            _ => None,
        };
        assert_eq!(sent(None), None);
        assert_eq!(sent(Some("0.21.0")).as_deref(), Some("0.21.0"));
        assert_eq!(sent(Some("0.21.0")), None);
        assert_eq!(sent(Some("0.22.0")).as_deref(), Some("0.22.0"));
        assert_eq!(sent(None), None);
        assert_eq!(sent(Some("0.22.0")).as_deref(), Some("0.22.0"));
    }

    #[test]
    fn every_error_has_a_text_of_its_own() {
        crate::i18n::set_language_for_tests("en");
        let texts: std::collections::BTreeSet<String> =
            UpdateError::ALL.iter().map(|e| error_text(*e)).collect();
        assert_eq!(texts.len(), UpdateError::ALL.len());
    }
}
