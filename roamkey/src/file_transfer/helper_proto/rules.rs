//! Decisions of the Windows native-drop helper (contracts 4.7, research
//! R04–R06) without any system call. `win_helper` gathers the facts and
//! carries out the answers.

use std::io;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use super::{
    DeliverResult, HelperCommand, HelperTarget, NoDropReason, bad, encode_result, encode_revealed,
    encode_target,
};

// ---------------------------------------------------------------- arguments

/// `--session [x y]`: physical pixels, negative left of or above the
/// primary monitor.
pub(crate) fn parse_point(args: &[String]) -> io::Result<Option<(i32, i32)>> {
    let coordinate = |s: &String| -> io::Result<i32> {
        let v: f64 = s.parse().map_err(|_| bad("bad coordinate"))?;
        if !v.is_finite() || v.abs() > f64::from(i32::MAX) {
            return Err(bad("coordinate out of range"));
        }
        Ok(v.floor() as i32)
    };
    match args {
        [] => Ok(None),
        [x, y] => Ok(Some((coordinate(x)?, coordinate(y)?))),
        _ => Err(bad("expected no coordinates or two")),
    }
}

// -------------------------------------------------------------- drop target

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum WindowKind {
    Desktop,
    Explorer,
    Taskbar,
    Shell,
    Own,
    Unknown,
    App,
}

/// What a top-level window is. `own` is "belongs to a RoamKey process" and
/// beats the class.
pub(crate) fn classify_class(class: &str, own: bool) -> WindowKind {
    if own {
        return WindowKind::Own;
    }
    match class {
        "" => WindowKind::Unknown,
        "Progman" | "WorkerW" => WindowKind::Desktop,
        "CabinetWClass" | "ExploreWClass" => WindowKind::Explorer,
        "Shell_TrayWnd"
        | "Shell_SecondaryTrayWnd"
        | "NotifyIconOverflowWindow"
        | "TopLevelWindowForOverflowXamlIsland"
        | "TaskListThumbnailWnd" => WindowKind::Taskbar,
        // Store apps live in ApplicationFrameWindow; a bare top-level
        // CoreWindow is Start, Search, the notification center, ...
        "Windows.UI.Core.CoreWindow"
        | "XamlExplorerHostIslandWindow"
        | "ControlCenterWindow"
        | "MultitaskingViewFrame"
        | "ForegroundStaging"
        | "TaskSwitcherWnd"
        | "ImmersiveLauncher"
        | "DV2ControlHost"
        | "tooltips_class32"
        | "#32768" => WindowKind::Shell,
        _ => WindowKind::App,
    }
}

/// Whether drag messages to the target would be blocked. Anything that
/// could not be read counts as "higher" (research R06, item 1).
pub(crate) fn is_higher_integrity(own: Option<u32>, target: Option<u32>) -> bool {
    match (own, target) {
        (Some(own), Some(target)) => target > own,
        _ => true,
    }
}

/// Which Explorer view is under the pointer. Handles are plain numbers.
///
/// - `ancestors`: the hit window and its parents, up to `root`.
/// - `hit_tab`: the tab container among them, if any.
/// - `views`: browser window of every shell view inside `root`.
/// - `unreadable`: shell windows whose place could not be determined.
///
/// `None` when it is not certain: a file in the wrong folder is worse than
/// "can't drop here".
pub(crate) fn pick_tab(
    root: isize,
    ancestors: &[isize],
    hit_tab: Option<isize>,
    views: &[isize],
    unreadable: usize,
) -> Option<usize> {
    let mut under = views
        .iter()
        .enumerate()
        .filter(|(_, v)| **v != root && ancestors.contains(v));
    match (under.next(), under.next()) {
        (Some((i, _)), None) => return Some(i),
        (Some(_), Some(_)) => return None,
        _ => {}
    }
    if hit_tab.is_some() {
        return None; // inside a tab that no view claims
    }
    match views {
        // Without tabs the window itself is the browser.
        [only] if *only == root || unreadable == 0 => Some(0),
        _ => None,
    }
}

// -------------------------------------------------------------------- paths

/// Drive or `\\server\share`, plus the components. `None` for relative,
/// device and ambiguous paths, and for any component Win32 would rewrite
/// (`.`, `..`, trailing dots or spaces, stream names).
fn split_windows(path: &str) -> Option<(String, Vec<&str>)> {
    let strip = |p: &str| -> Option<usize> {
        let head = path.get(..p.len())?;
        head.eq_ignore_ascii_case(p).then_some(p.len())
    };
    let (rest, unc, verbatim) = if let Some(n) = strip(r"\\?\UNC\") {
        (&path[n..], true, true)
    } else if let Some(n) = strip(r"\\?\") {
        (&path[n..], false, true)
    } else if strip(r"\\.\").is_some() {
        return None;
    } else if let Some(n) = strip(r"\\") {
        (&path[n..], true, false)
    } else {
        (path, false, false)
    };
    // "/" is an ordinary (and illegal) character after `\\?\`.
    if verbatim && rest.contains('/') {
        return None;
    }
    let rest = rest.strip_suffix(['\\', '/']).unwrap_or(rest);
    let mut parts = rest.split(['\\', '/']);
    let root = if unc {
        let (server, share) = (parts.next()?, parts.next()?);
        if !plain_component(server) || !plain_component(share) {
            return None;
        }
        format!(r"\\{server}\{share}")
    } else {
        let drive = parts.next()?.as_bytes();
        if drive.len() != 2 || !drive[0].is_ascii_alphabetic() || drive[1] != b':' {
            return None;
        }
        format!("{}:", drive[0].to_ascii_uppercase() as char)
    };
    let parts: Vec<&str> = parts.collect();
    parts
        .iter()
        .all(|c| plain_component(c))
        .then_some((root, parts))
}

fn plain_component(c: &str) -> bool {
    !c.is_empty()
        && !c.ends_with(['.', ' '])
        && !c.contains(['<', '>', ':', '"', '|', '?', '*'])
        && !c.contains(char::is_control)
}

/// Usable as given: absolute, without anything that is resolved later.
pub(crate) fn is_plain_windows_path(path: &str) -> bool {
    split_windows(path).is_some()
}

/// How many levels `path` is strictly below `root`; `None` if it is not.
///
/// Compares whole components, so `drops2` is not below `drops`. Short
/// (8.3) names, links and on-disk spelling cannot be judged from the text:
/// callers pass both sides through `canonicalize` first.
pub(crate) fn depth_below(root: &str, path: &str) -> Option<usize> {
    let (root_drive, root_parts) = split_windows(root)?;
    let (drive, parts) = split_windows(path)?;
    let depth = parts.len().checked_sub(root_parts.len())?;
    (depth > 0
        && root_drive.eq_ignore_ascii_case(&drive)
        && root_parts
            .iter()
            .zip(&parts)
            .all(|(a, b)| a.eq_ignore_ascii_case(b)))
    .then_some(depth)
}

/// Without the `\\?\` prefix, which shell name parsing rejects.
pub(crate) fn shell_path(path: &str) -> Option<String> {
    let (root, parts) = split_windows(path)?;
    Some(format!(r"{root}\{}", parts.join(r"\")))
}

/// `dir` is one of our staging directories directly inside `drops`.
pub(crate) fn may_deliver(drops: &str, dir: &str) -> bool {
    depth_below(drops, dir) == Some(1)
        && split_windows(dir)
            .and_then(|(_, parts)| parts.last().copied())
            .is_some_and(|name| name.starts_with(".roamkey-"))
}

/// Below `drops`, or an entry of the folder this session resolved.
pub(crate) fn may_reveal(drops: Option<&str>, folder: Option<&str>, path: &str) -> bool {
    drops.is_some_and(|root| depth_below(root, path).is_some())
        || folder.is_some_and(|root| depth_below(root, path) == Some(1))
}

// ----------------------------------------------------------------- delivery

/// From `deliver` to the forced cancel (research R06, item 4).
pub(crate) const DROP_TIMEOUT: Duration = Duration::from_secs(4);
/// `S_OK` answers before the drop, so the target sees enter and over.
pub(crate) const DROP_MIN_CALLS: u32 = 3;
/// Browsers answer the first drag-over asynchronously.
pub(crate) const DROP_MIN_HOVER: Duration = Duration::from_millis(200);
/// How long to hover over a target that still says "no" before dropping
/// anyway (OLE then reports "not accepted" without calling `Drop`).
pub(crate) const DROP_MAX_HOVER: Duration = Duration::from_millis(1500);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DragStep {
    Continue,
    Drop,
    Cancel(DeliverResult),
}

/// Answer to one `QueryContinueDrag`. `changed` is a fresh
/// [`super::decide_delivery`]; `abandoned` means a result was already sent.
pub(crate) fn drag_step(
    abandoned: bool,
    escape: bool,
    elapsed: Duration,
    calls: u32,
    target_agrees: bool,
    changed: Option<DeliverResult>,
) -> DragStep {
    if abandoned || elapsed >= DROP_TIMEOUT {
        DragStep::Cancel(DeliverResult::Timeout)
    } else if let Some(why) = changed {
        DragStep::Cancel(why)
    } else if escape {
        DragStep::Cancel(DeliverResult::InputChanged)
    } else if calls <= DROP_MIN_CALLS
        || elapsed < DROP_MIN_HOVER
        || (!target_agrees && elapsed < DROP_MAX_HOVER)
    {
        DragStep::Continue
    } else {
        DragStep::Drop
    }
}

/// How `DoDragDrop` returned.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DragReturn {
    Dropped,
    Cancelled,
    Failed,
}

/// `cancelled_for` is the reason our own drop source gave, if it cancelled.
pub(crate) fn drop_outcome(
    returned: DragReturn,
    has_effect: bool,
    cancelled_for: Option<DeliverResult>,
) -> DeliverResult {
    match (returned, cancelled_for) {
        (DragReturn::Failed, _) => DeliverResult::Error,
        (_, Some(why)) => why,
        (DragReturn::Dropped, None) if has_effect => DeliverResult::Accepted,
        _ => DeliverResult::NotAccepted,
    }
}

// ------------------------------------------------------------------ session

/// 3600 s transfer + 150 s offer lifetime (data-model E05).
pub(crate) const SESSION_LIFETIME: Duration = Duration::from_secs(3750);
/// Explorer may hang while it is asked for its folder.
pub(crate) const RESOLVE_TIMEOUT: Duration = Duration::from_secs(5);
/// [`DROP_TIMEOUT`] works only while the drag loop still asks us. This one
/// is kept by another thread and holds even when the target hangs.
pub(crate) const DELIVER_TIMEOUT: Duration = Duration::from_millis(4500);
pub(crate) const REVEAL_TIMEOUT: Duration = Duration::from_secs(10);

pub(crate) const EXIT_OK: i32 = 0;
pub(crate) const EXIT_BAD_INPUT: i32 = 2;
pub(crate) const EXIT_EXPIRED: i32 = 3;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum SessionEvent {
    Resolved(HelperTarget),
    /// The input counter could not be installed.
    HooksFailed,
    Command(HelperCommand),
    /// Unreadable or malformed line.
    BadInput,
    /// Standard input closed or the parent process is gone.
    Closed,
    Delivered {
        serial: u64,
        result: DeliverResult,
    },
    Revealed {
        serial: u64,
        ok: bool,
    },
    /// [`Session::deadline`] passed.
    Tick,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum SessionAction {
    Send(String),
    ArmHooks,
    DisarmHooks,
    Deliver {
        serial: u64,
        dir: PathBuf,
    },
    Reveal {
        serial: u64,
        paths: Vec<PathBuf>,
    },
    /// Whatever the running delivery does next must not drop anything.
    AbandonDelivery,
    Exit(i32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Resolving,
    Idle,
    Delivering,
    Revealing,
    Ended,
}

/// One conversation with the background process (contracts 4.6). Owns the
/// rule that the input hooks never outlive their purpose (data-model I12a):
/// every way out of "waiting for the delivery" yields `DisarmHooks`.
#[derive(Debug)]
pub(crate) struct Session {
    started: Instant,
    phase: Phase,
    phase_ends: Option<Instant>,
    serial: u64,
    /// Set when the target is an app: whether it runs at higher integrity.
    app: Option<bool>,
    armed: bool,
}

impl Session {
    /// `resolving` is false for `--reveal`, which has no drop target.
    pub(crate) fn new(now: Instant, resolving: bool) -> Self {
        Self {
            started: now,
            phase: if resolving {
                Phase::Resolving
            } else {
                Phase::Idle
            },
            phase_ends: resolving.then(|| now + RESOLVE_TIMEOUT),
            serial: 0,
            app: None,
            armed: false,
        }
    }

    /// When to call [`Self::on`] with [`SessionEvent::Tick`] at the latest.
    pub(crate) fn deadline(&self) -> Instant {
        let end = self.started + SESSION_LIFETIME;
        self.phase_ends.map_or(end, |t| t.min(end))
    }

    pub(crate) fn on(&mut self, event: SessionEvent, now: Instant) -> Vec<SessionAction> {
        let mut out = Vec::new();
        if self.phase == Phase::Ended {
            return out;
        }
        if now >= self.started + SESSION_LIFETIME {
            self.exit(EXIT_EXPIRED, &mut out);
            return out;
        }
        match event {
            SessionEvent::Closed | SessionEvent::Command(HelperCommand::End) => {
                self.exit(EXIT_OK, &mut out)
            }
            SessionEvent::BadInput => self.exit(EXIT_BAD_INPUT, &mut out),
            SessionEvent::HooksFailed => self.armed = false,
            SessionEvent::Resolved(target) if self.phase == Phase::Resolving => {
                self.resolved(target, &mut out)
            }
            SessionEvent::Command(HelperCommand::Deliver(dir)) => self.deliver(dir, now, &mut out),
            SessionEvent::Command(HelperCommand::Reveal(paths)) => {
                self.reveal(paths, now, &mut out)
            }
            SessionEvent::Delivered { serial, result }
                if self.phase == Phase::Delivering && serial == self.serial =>
            {
                self.delivered(result, &mut out)
            }
            SessionEvent::Revealed { serial, ok }
                if self.phase == Phase::Revealing && serial == self.serial =>
            {
                self.enter(Phase::Idle, None);
                out.push(SessionAction::Send(encode_revealed(ok)));
            }
            SessionEvent::Tick if self.phase_ends.is_some_and(|t| now >= t) => match self.phase {
                Phase::Resolving => {
                    self.resolved(HelperTarget::NoDrop(NoDropReason::Unknown), &mut out)
                }
                Phase::Delivering => {
                    out.push(SessionAction::AbandonDelivery);
                    self.delivered(DeliverResult::Timeout, &mut out);
                }
                Phase::Revealing => {
                    self.enter(Phase::Idle, None);
                    out.push(SessionAction::Send(encode_revealed(false)));
                }
                Phase::Idle | Phase::Ended => {}
            },
            // Late answers of something that already timed out, early ticks.
            _ => {}
        }
        out
    }

    fn enter(&mut self, phase: Phase, ends: Option<Instant>) {
        self.phase = phase;
        self.phase_ends = ends;
    }

    fn disarm(&mut self, out: &mut Vec<SessionAction>) {
        if std::mem::take(&mut self.armed) {
            out.push(SessionAction::DisarmHooks);
        }
    }

    fn exit(&mut self, code: i32, out: &mut Vec<SessionAction>) {
        if self.phase == Phase::Delivering {
            out.push(SessionAction::AbandonDelivery);
        }
        self.disarm(out);
        self.enter(Phase::Ended, None);
        out.push(SessionAction::Exit(code));
    }

    fn resolved(&mut self, target: HelperTarget, out: &mut Vec<SessionAction>) {
        self.enter(Phase::Idle, None);
        let line = encode_target(&target).ok();
        // A path that cannot be sent (unpaired surrogates) is no target.
        let target = match line {
            Some(_) => target,
            None => HelperTarget::NoDrop(NoDropReason::Unknown),
        };
        out.push(SessionAction::Send(
            line.unwrap_or_else(|| encode_target(&target).unwrap_or_default()),
        ));
        if let HelperTarget::App { elevated, .. } = target {
            self.app = Some(elevated);
            // Nothing is ever delivered to an elevated app, so there is
            // nothing to watch for.
            if !elevated {
                self.armed = true;
                out.push(SessionAction::ArmHooks);
            }
        }
    }

    fn deliver(&mut self, dir: PathBuf, now: Instant, out: &mut Vec<SessionAction>) {
        // Taken: one delivery per session.
        let refusal = match (self.phase, self.app.take()) {
            (Phase::Idle, Some(true)) => DeliverResult::Elevated,
            (Phase::Idle, Some(false)) if self.armed => {
                self.serial += 1;
                self.enter(Phase::Delivering, Some(now + DELIVER_TIMEOUT));
                out.push(SessionAction::Deliver {
                    serial: self.serial,
                    dir,
                });
                return;
            }
            // Includes "hooks missing": without them new input would go
            // unnoticed, so do not deliver.
            _ => DeliverResult::Error,
        };
        out.push(SessionAction::Send(encode_result(refusal)));
    }

    fn delivered(&mut self, result: DeliverResult, out: &mut Vec<SessionAction>) {
        self.enter(Phase::Idle, None);
        self.disarm(out);
        out.push(SessionAction::Send(encode_result(result)));
    }

    fn reveal(&mut self, paths: Vec<PathBuf>, now: Instant, out: &mut Vec<SessionAction>) {
        if self.phase != Phase::Idle {
            out.push(SessionAction::Send(encode_revealed(false)));
            return;
        }
        // Showing the file replaces delivering it.
        self.app = None;
        self.disarm(out);
        self.serial += 1;
        self.enter(Phase::Revealing, Some(now + REVEAL_TIMEOUT));
        out.push(SessionAction::Reveal {
            serial: self.serial,
            paths,
        });
    }
}

// ------------------------------------------------------------------ overlay

/// Logical (96 dpi) to physical pixels, rounded.
pub(crate) fn scaled(logical: i32, dpi: u32) -> i32 {
    ((i64::from(logical) * i64::from(dpi) + 48) / 96) as i32
}

/// A name with the right extension and nothing else: the icon lookup must
/// not see a path, a device name or anything the peer made up.
pub(crate) fn icon_probe_name(name: &str, folder: bool) -> String {
    let extension = name
        .rsplit_once('.')
        .map(|(_, e)| e)
        .filter(|e| !e.is_empty() && e.len() <= 16 && e.chars().all(|c| c.is_ascii_alphanumeric()));
    match extension {
        Some(e) if !folder => format!("file.{e}"),
        _ => "file".to_owned(),
    }
}

pub(crate) fn badge_text(count: u32) -> Option<String> {
    match count {
        0 | 1 => None,
        2..=999 => Some(count.to_string()),
        _ => Some("999+".to_owned()),
    }
}

/// Longest `head…tail` of `name` that fits `max`, so the extension stays
/// visible. `width` must not shrink when text is added.
pub(crate) fn middle_ellipsis(name: &str, max: i32, mut width: impl FnMut(&str) -> i32) -> String {
    if width(name) <= max {
        return name.to_owned();
    }
    let chars: Vec<char> = name.chars().collect();
    let cut = |keep: usize| -> String {
        let head = keep.div_ceil(2);
        let tail = chars.len() - (keep - head);
        chars[..head]
            .iter()
            .chain(std::iter::once(&'\u{2026}'))
            .chain(&chars[tail..])
            .collect()
    };
    let (mut lo, mut hi) = (0, chars.len().saturating_sub(1));
    while lo < hi {
        let mid = (lo + hi).div_ceil(2);
        if width(&cut(mid)) <= max {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    cut(lo)
}

/// Sizes of the drag image in physical pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct OverlayLayout {
    pub(crate) width: i32,
    pub(crate) height: i32,
    pub(crate) inset: i32,
    pub(crate) icon: i32,
    /// Offset between stacked icons.
    pub(crate) step: i32,
    pub(crate) layers: i32,
    pub(crate) label_x: i32,
    pub(crate) label_width: i32,
    pub(crate) radius: i32,
}

pub(crate) const OVERLAY_MAX_LABEL: i32 = 300;

/// `label` and `badge` are measured text widths in physical pixels.
pub(crate) fn overlay_layout(count: u32, label: i32, badge: i32, dpi: u32) -> OverlayLayout {
    let px = |v| scaled(v, dpi);
    let layers = count.clamp(1, 3) as i32;
    let (inset, icon, step) = (px(6), px(16), px(2));
    let stack = icon + step * (layers - 1);
    let label_x = (inset + stack + px(6)).max(if badge > 0 { badge + px(4) } else { 0 });
    let label_width = label.clamp(0, px(OVERLAY_MAX_LABEL));
    let height = stack.max(px(18)) + 2 * inset;
    OverlayLayout {
        width: label_x + label_width + px(10),
        height,
        inset,
        icon,
        step,
        layers,
        label_x,
        label_width,
        radius: px(12).min(height),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ScreenRect {
    pub(crate) left: i32,
    pub(crate) top: i32,
    pub(crate) right: i32,
    pub(crate) bottom: i32,
}

/// Top-left corner of the drag image. Same rule as `dragOrigin` on macOS:
/// next to the pointer, sliding along the edges instead of jumping.
pub(crate) fn overlay_origin(
    pointer: (i32, i32),
    size: (i32, i32),
    monitor: ScreenRect,
    dpi: u32,
) -> (i32, i32) {
    let x = pointer.0 - scaled(2, dpi);
    let y = pointer.1 + scaled(8, dpi) - size.1 / 2;
    (
        x.min(monitor.right - size.0).max(monitor.left),
        y.min(monitor.bottom - size.1).max(monitor.top),
    )
}

#[cfg(test)]
mod tests {
    use super::super::{decide_delivery, encode_command, parse_command};
    use super::*;

    fn strings(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| (*s).to_owned()).collect()
    }

    #[test]
    fn session_point_is_optional_and_checked() {
        assert_eq!(parse_point(&[]).unwrap(), None);
        assert_eq!(
            parse_point(&strings(&["-1920", "35.9"])).unwrap(),
            Some((-1920, 35))
        );
        assert_eq!(
            parse_point(&strings(&["-0.5", "0"])).unwrap(),
            Some((-1, 0))
        );
        for bad in [
            &["1"][..],
            &["1", "2", "3"],
            &["x", "2"],
            &["NaN", "2"],
            &["1", "inf"],
            &["1e300", "0"],
        ] {
            assert!(parse_point(&strings(bad)).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn window_classes() {
        for (class, kind) in [
            ("Progman", WindowKind::Desktop),
            ("WorkerW", WindowKind::Desktop),
            ("CabinetWClass", WindowKind::Explorer),
            ("ExploreWClass", WindowKind::Explorer),
            ("Shell_TrayWnd", WindowKind::Taskbar),
            ("Shell_SecondaryTrayWnd", WindowKind::Taskbar),
            ("NotifyIconOverflowWindow", WindowKind::Taskbar),
            ("Windows.UI.Core.CoreWindow", WindowKind::Shell),
            ("XamlExplorerHostIslandWindow", WindowKind::Shell),
            ("#32768", WindowKind::Shell),
            ("", WindowKind::Unknown),
            ("Notepad", WindowKind::App),
            ("Chrome_WidgetWin_1", WindowKind::App),
            ("ApplicationFrameWindow", WindowKind::App),
            ("#32770", WindowKind::App),
            ("progman", WindowKind::App),
        ] {
            assert_eq!(classify_class(class, false), kind, "{class}");
            assert_eq!(classify_class(class, true), WindowKind::Own, "{class}");
        }
    }

    #[test]
    fn unknown_integrity_counts_as_higher() {
        assert!(!is_higher_integrity(Some(0x2000), Some(0x2000)));
        assert!(!is_higher_integrity(Some(0x2000), Some(0x1000)));
        assert!(is_higher_integrity(Some(0x2000), Some(0x3000)));
        assert!(!is_higher_integrity(Some(0x3000), Some(0x3000)));
        assert!(is_higher_integrity(Some(0x2000), None));
        assert!(is_higher_integrity(None, Some(0x2000)));
        assert!(is_higher_integrity(None, None));
    }

    #[test]
    fn explorer_tab_is_picked_only_when_certain() {
        const ROOT: isize = 1;
        const TAB_A: isize = 10;
        const TAB_B: isize = 20;
        // Windows without tabs: the window is its own browser.
        assert_eq!(pick_tab(ROOT, &[5, ROOT], None, &[ROOT], 0), Some(0));
        assert_eq!(pick_tab(ROOT, &[5, ROOT], None, &[ROOT], 3), Some(0));
        // Tabs: the one that contains the hit window.
        let views = [TAB_A, TAB_B];
        assert_eq!(
            pick_tab(ROOT, &[21, TAB_B, ROOT], Some(TAB_B), &views, 1),
            Some(1)
        );
        // Title bar with several tabs; hidden order is not something to
        // guess from.
        assert_eq!(pick_tab(ROOT, &[2, ROOT], None, &views, 0), None);
        // Title bar with one tab.
        assert_eq!(pick_tab(ROOT, &[2, ROOT], None, &[TAB_A], 0), Some(0));
        // ... unless another view could not be read.
        assert_eq!(pick_tab(ROOT, &[2, ROOT], None, &[TAB_A], 1), None);
        // Over a tab that is not registered (yet).
        assert_eq!(pick_tab(ROOT, &[31, 30, ROOT], Some(30), &[TAB_A], 0), None);
        assert_eq!(pick_tab(ROOT, &[31, 30, ROOT], Some(30), &[ROOT], 0), None);
        assert_eq!(pick_tab(ROOT, &[5, ROOT], None, &[], 0), None);
        assert_eq!(pick_tab(ROOT, &[5, ROOT], None, &[ROOT, ROOT], 0), None);
        assert_eq!(
            pick_tab(ROOT, &[TAB_A, ROOT], Some(TAB_A), &[TAB_A, TAB_A], 0),
            None
        );
    }

    const DROPS: &str = r"C:\Users\u\AppData\Local\RoamKey\Cache\drops";

    #[test]
    fn depth_counts_whole_components() {
        let at = |s: &str| depth_below(DROPS, &format!("{DROPS}{s}"));
        assert_eq!(at(r"\a"), Some(1));
        assert_eq!(at(r"\a\b.txt"), Some(2));
        assert_eq!(at(r"\a\"), Some(1));
        assert_eq!(at(""), None);
        assert_eq!(at(r"\"), None);
        assert_eq!(at(r"2\a"), None);
        assert_eq!(at(r"2"), None);
        assert_eq!(at(r"\..\secret"), None);
        assert_eq!(at(r"\a\..\..\secret"), None);
        assert_eq!(at(r"\.\a"), None);
        assert_eq!(at(r"\\a"), None);
        assert_eq!(at(r"\a:stream"), None);
        assert_eq!(at(r"\..."), None);
        assert_eq!(at(r"\.. \x"), None);
        assert_eq!(at(r"\a "), None);
        assert_eq!(at("/a"), Some(1));
        assert_eq!(at(r"/../x"), None);
        assert_eq!(at("\\a\u{0}"), None);
    }

    #[test]
    fn path_spellings_of_the_same_place_compare_equal() {
        let p = |s: &str| depth_below(DROPS, s);
        assert_eq!(p(&format!(r"\\?\{DROPS}\a")), Some(1));
        assert_eq!(p(&format!(r"{}\a", DROPS.to_uppercase())), Some(1));
        assert_eq!(p(&format!(r"{}\a", DROPS.to_lowercase())), Some(1));
        assert_eq!(depth_below(&format!(r"\\?\{DROPS}"), DROPS), None);
        assert_eq!(
            depth_below(&format!(r"\\?\{DROPS}"), &format!(r"{DROPS}\a")),
            Some(1)
        );
        assert_eq!(depth_below(r"\\?\UNC\srv\s\d", r"\\SRV\S\D\x"), Some(1));
        assert_eq!(depth_below(r"D:\", r"D:\x"), Some(1));
        // Other volumes, devices, relative and drive-relative paths.
        for other in [
            r"D:\Users\u\AppData\Local\RoamKey\Cache\drops\a",
            r"\\.\C:\Users\u\AppData\Local\RoamKey\Cache\drops\a",
            r"\\?\GLOBALROOT\Device\HarddiskVolume1\a",
            r"\\?\Volume{00000000-0000-0000-0000-000000000000}\a",
            r"C:Users\u\AppData\Local\RoamKey\Cache\drops\a",
            r"Users\a",
            r"\Users\a",
            r"\\?\C:/Users/a",
            r"\\srv",
            r"\\srv\..\x",
            "C",
            "",
            "\u{4e2d}\u{6587}",
        ] {
            assert_eq!(p(other), None, "{other}");
        }
    }

    #[test]
    fn deliver_takes_only_a_staging_directory() {
        let ok = |s: &str| may_deliver(DROPS, &format!("{DROPS}{s}"));
        assert!(ok(r"\.roamkey-Ab12"));
        assert!(!ok(r"\.roamkey-Ab12\inner"));
        assert!(!ok(r"\inner\.roamkey-Ab12"));
        assert!(!ok(r"\other"));
        assert!(!ok(r"2\.roamkey-Ab12"));
        assert!(!ok(r"\..\drops\.roamkey-Ab12"));
        assert!(!ok(""));
    }

    #[test]
    fn reveal_takes_drops_and_the_resolved_folder() {
        let folder = r"D:\Work";
        let in_drops = format!(r"{DROPS}\.roamkey-x\a.txt");
        assert!(may_reveal(Some(DROPS), None, &in_drops));
        assert!(may_reveal(Some(DROPS), Some(folder), r"D:\Work\a.txt"));
        assert!(!may_reveal(Some(DROPS), None, r"D:\Work\a.txt"));
        assert!(!may_reveal(None, None, &in_drops));
        assert!(!may_reveal(Some(DROPS), Some(folder), r"D:\Work\sub\a.txt"));
        assert!(!may_reveal(Some(DROPS), Some(folder), r"D:\Work2\a.txt"));
        assert!(!may_reveal(Some(DROPS), Some(folder), r"D:\Work\..\a.txt"));
        assert!(!may_reveal(Some(DROPS), Some(folder), folder));
    }

    #[test]
    fn shell_path_drops_the_verbatim_prefix() {
        assert_eq!(shell_path(r"\\?\C:\a b\c").unwrap(), r"C:\a b\c");
        assert_eq!(shell_path(r"\\?\UNC\srv\s\c").unwrap(), r"\\srv\s\c");
        assert_eq!(shell_path(r"C:\").unwrap(), r"C:\");
        assert!(shell_path(r"C:\a\..\b").is_none());
        assert!(is_plain_windows_path(r"C:\a"));
        assert!(!is_plain_windows_path(r"C:\a\.."));
    }

    #[test]
    fn drag_steps() {
        let ms = Duration::from_millis;
        let step = |calls, at, agrees| drag_step(false, false, ms(at), calls, agrees, None);
        // At least three S_OK, however slow the calls come.
        for calls in 1..=3 {
            assert_eq!(step(calls, 1000, true), DragStep::Continue);
        }
        assert_eq!(step(4, 1000, true), DragStep::Drop);
        assert_eq!(step(50, 199, true), DragStep::Continue);
        assert_eq!(step(50, 200, true), DragStep::Drop);
        assert_eq!(step(50, 1499, false), DragStep::Continue);
        assert_eq!(step(50, 1500, false), DragStep::Drop);
        let timeout = DragStep::Cancel(DeliverResult::Timeout);
        assert_eq!(step(1, 4000, true), timeout);
        assert_eq!(drag_step(true, false, ms(0), 9, true, None), timeout);
        assert_eq!(
            drag_step(false, true, ms(500), 9, true, None),
            DragStep::Cancel(DeliverResult::InputChanged)
        );
        // Whatever would forbid starting also forbids finishing.
        for why in [
            decide_delivery(true, false, 0.0, true),
            decide_delivery(false, false, 9.0, true),
            decide_delivery(false, true, 0.0, true),
        ] {
            assert_eq!(
                drag_step(false, false, ms(500), 9, true, why),
                DragStep::Cancel(why.unwrap())
            );
        }
    }

    #[test]
    fn drop_outcomes() {
        use DeliverResult as R;
        use DragReturn as D;
        assert_eq!(drop_outcome(D::Dropped, true, None), R::Accepted);
        assert_eq!(drop_outcome(D::Dropped, false, None), R::NotAccepted);
        assert_eq!(drop_outcome(D::Cancelled, true, None), R::NotAccepted);
        assert_eq!(
            drop_outcome(D::Cancelled, false, Some(R::MovedAway)),
            R::MovedAway
        );
        assert_eq!(drop_outcome(D::Failed, true, None), R::Error);
        assert_eq!(drop_outcome(D::Failed, false, Some(R::Timeout)), R::Error);
    }

    // ------------------------------------------------------------ session

    fn app(elevated: bool) -> HelperTarget {
        HelperTarget::App {
            hwnd: 7,
            pid: 8,
            elevated,
        }
    }

    fn deliver() -> SessionEvent {
        SessionEvent::Command(HelperCommand::Deliver("d".into()))
    }

    fn reveal() -> SessionEvent {
        SessionEvent::Command(HelperCommand::Reveal(vec!["r".into()]))
    }

    fn send(s: &str) -> SessionAction {
        SessionAction::Send(format!("{s}\n"))
    }

    /// A session waiting for `deliver`, hooks installed.
    fn armed(now: Instant) -> Session {
        let mut s = Session::new(now, true);
        assert_eq!(
            s.on(SessionEvent::Resolved(app(false)), now),
            [send("target\tapp\t7\t8\t0"), SessionAction::ArmHooks]
        );
        s
    }

    #[test]
    fn hooks_are_installed_for_ordinary_apps_only() {
        let now = Instant::now();
        for target in [
            app(true),
            HelperTarget::Folder("f".into()),
            HelperTarget::NoDrop(NoDropReason::Taskbar),
        ] {
            let mut s = Session::new(now, true);
            let line = encode_target(&target).unwrap();
            assert_eq!(
                s.on(SessionEvent::Resolved(target), now),
                [SessionAction::Send(line)]
            );
            assert_eq!(
                s.on(SessionEvent::Closed, now),
                [SessionAction::Exit(EXIT_OK)]
            );
        }
        // `--reveal` never reaches the point either.
        let mut s = Session::new(now, false);
        assert_eq!(s.on(SessionEvent::Resolved(app(false)), now), []);
        assert_eq!(s.on(deliver(), now), [send("result\terror")]);
    }

    #[test]
    fn hooks_go_away_on_every_way_out() {
        use SessionAction::{AbandonDelivery, DisarmHooks, Exit};
        let now = Instant::now();
        let end = SessionEvent::Command(HelperCommand::End);
        for (event, code) in [
            (end, EXIT_OK),
            (SessionEvent::Closed, EXIT_OK),
            (SessionEvent::BadInput, EXIT_BAD_INPUT),
        ] {
            assert_eq!(armed(now).on(event.clone(), now), [DisarmHooks, Exit(code)]);
            let mut s = armed(now);
            s.on(deliver(), now);
            assert_eq!(s.on(event, now), [AbandonDelivery, DisarmHooks, Exit(code)]);
        }
        let late = now + SESSION_LIFETIME;
        assert_eq!(armed(now).deadline(), late);
        for event in [SessionEvent::Tick, deliver(), reveal()] {
            assert_eq!(
                armed(now).on(event, late),
                [DisarmHooks, Exit(EXIT_EXPIRED)]
            );
        }
        let mut s = armed(now);
        assert_eq!(s.on(reveal(), now)[0], DisarmHooks);
        assert_eq!(s.on(SessionEvent::Tick, now), []);
    }

    #[test]
    fn a_delivery_ends_with_its_result() {
        use SessionAction::DisarmHooks;
        let now = Instant::now();
        let mut s = armed(now);
        assert_eq!(
            s.on(deliver(), now),
            [SessionAction::Deliver {
                serial: 1,
                dir: "d".into()
            }]
        );
        let result = |serial, result| SessionEvent::Delivered { serial, result };
        assert_eq!(s.on(result(9, DeliverResult::Accepted), now), []);
        assert_eq!(
            s.on(result(1, DeliverResult::NotAccepted), now),
            [DisarmHooks, send("result\tnot_accepted")]
        );
        // Shown afterwards in the same session, but not delivered twice.
        assert_eq!(s.on(deliver(), now), [send("result\terror")]);
        assert_eq!(
            s.on(reveal(), now),
            [SessionAction::Reveal {
                serial: 2,
                paths: vec!["r".into()]
            }]
        );
        assert_eq!(s.on(reveal(), now), [send("revealed\terror")]);
        assert_eq!(
            s.on(
                SessionEvent::Revealed {
                    serial: 2,
                    ok: true
                },
                now
            ),
            [send("revealed\tok")]
        );
    }

    #[test]
    fn a_hanging_target_times_out_and_the_session_goes_on() {
        let now = Instant::now();
        let mut s = armed(now);
        s.on(deliver(), now);
        assert_eq!(s.deadline(), now + DELIVER_TIMEOUT);
        assert_eq!(s.on(SessionEvent::Tick, now), []);
        let late = now + DELIVER_TIMEOUT;
        assert_eq!(
            s.on(SessionEvent::Tick, late),
            [
                SessionAction::AbandonDelivery,
                SessionAction::DisarmHooks,
                send("result\ttimeout")
            ]
        );
        // The stuck call returns after all: too late to change the answer.
        let accepted = SessionEvent::Delivered {
            serial: 1,
            result: DeliverResult::Accepted,
        };
        assert_eq!(s.on(accepted, late), []);
        assert!(matches!(
            s.on(reveal(), late)[..],
            [SessionAction::Reveal { .. }]
        ));
        assert_eq!(
            s.on(SessionEvent::Tick, late + REVEAL_TIMEOUT),
            [send("revealed\terror")]
        );
    }

    #[test]
    fn a_hanging_explorer_means_no_target() {
        let now = Instant::now();
        let mut s = Session::new(now, true);
        // Nothing can be delivered or shown before the answer.
        assert_eq!(s.on(deliver(), now), [send("result\terror")]);
        assert_eq!(s.on(reveal(), now), [send("revealed\terror")]);
        assert_eq!(s.deadline(), now + RESOLVE_TIMEOUT);
        let late = now + RESOLVE_TIMEOUT;
        assert_eq!(
            s.on(SessionEvent::Tick, late),
            [send("target\tnone\tunknown")]
        );
        assert_eq!(s.on(SessionEvent::Resolved(app(false)), late), []);
    }

    #[test]
    fn no_delivery_without_hooks_or_into_elevated_apps() {
        let now = Instant::now();
        let mut s = armed(now);
        assert_eq!(s.on(SessionEvent::HooksFailed, now), []);
        assert_eq!(s.on(deliver(), now), [send("result\terror")]);
        let mut s = Session::new(now, true);
        s.on(SessionEvent::Resolved(app(true)), now);
        assert_eq!(s.on(deliver(), now), [send("result\televated")]);
    }

    #[test]
    fn hooks_never_outlive_their_purpose_in_any_order() {
        let mut state = 0x2545_f491_4f6c_dd1d_u64;
        let mut next = |n: u64| {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1);
            (state >> 33) % n
        };
        for _ in 0..4000 {
            let mut now = Instant::now();
            let mut s = Session::new(now, true);
            let mut hooks = false;
            let mut ended = false;
            for _ in 0..12 {
                now += Duration::from_millis([0, 100, 4600, 11_000, 3_000_000][next(5) as usize]);
                let event = match next(9) {
                    0 | 1 => SessionEvent::Resolved(app(next(4) == 0)),
                    2 => deliver(),
                    3 => reveal(),
                    4 => SessionEvent::Delivered {
                        serial: next(3),
                        result: DeliverResult::Accepted,
                    },
                    5 => SessionEvent::Revealed {
                        serial: next(3),
                        ok: true,
                    },
                    6 if next(4) == 0 => SessionEvent::Closed,
                    7 if next(4) == 0 => SessionEvent::Command(HelperCommand::End),
                    _ => SessionEvent::Tick,
                };
                for action in s.on(event, now) {
                    assert!(!ended, "nothing follows the exit");
                    match action {
                        SessionAction::ArmHooks => {
                            assert!(!hooks);
                            hooks = true;
                        }
                        SessionAction::DisarmHooks => {
                            assert!(hooks);
                            hooks = false;
                        }
                        SessionAction::Deliver { .. } => assert!(hooks),
                        SessionAction::Reveal { .. } => assert!(!hooks),
                        SessionAction::Send(line) => {
                            assert!(
                                !hooks || line.starts_with("target\tapp") || {
                                    line.starts_with("revealed\terror")
                                        || line.starts_with("result\terror")
                                }
                            );
                        }
                        SessionAction::AbandonDelivery => {}
                        SessionAction::Exit(_) => {
                            assert!(!hooks);
                            ended = true;
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn unsendable_folder_is_reported_as_unknown() {
        let mut s = Session::new(Instant::now(), true);
        assert_eq!(
            s.on(
                SessionEvent::Resolved(HelperTarget::Folder(PathBuf::new())),
                Instant::now()
            ),
            [send("target\tnone\tunknown")]
        );
        // The commands used above are ones the parser really produces.
        let line = encode_command(&HelperCommand::Reveal(vec!["r".into()])).unwrap();
        assert_eq!(
            SessionEvent::Command(parse_command(&line).unwrap()),
            reveal()
        );
    }

    // ------------------------------------------------------------ overlay

    #[test]
    fn icon_lookup_sees_only_an_extension() {
        for (name, folder, probe) in [
            ("a.txt", false, "file.txt"),
            ("archive.tar.gz", false, "file.gz"),
            ("noext", false, "file"),
            ("dir.app", true, "file"),
            ("x.", false, "file"),
            (r"..\..\evil.exe\x", false, "file"),
            (r"C:\dev\a.txt", false, "file.txt"),
            ("a.t t", false, "file"),
            ("a.\u{4e2d}", false, "file"),
        ] {
            assert_eq!(icon_probe_name(name, folder), probe, "{name}");
        }
    }

    #[test]
    fn long_names_lose_their_middle() {
        let width = |s: &str| s.chars().count() as i32 * 10;
        assert_eq!(middle_ellipsis("abc.txt", 70, width), "abc.txt");
        assert_eq!(
            middle_ellipsis("abcdefghij.txt", 90, width),
            "abcd\u{2026}.txt"
        );
        assert_eq!(middle_ellipsis("abcdef", 0, width), "\u{2026}");
        assert_eq!(middle_ellipsis("ab", 10, width), "\u{2026}");
        let long = "\u{4e2d}\u{1F600}".repeat(300);
        let cut = middle_ellipsis(&long, 300, width);
        assert_eq!(cut.chars().count(), 30);
        assert!(long.starts_with(cut.split('\u{2026}').next().unwrap()));
    }

    #[test]
    fn overlay_scales_and_grows_with_the_count() {
        assert_eq!(scaled(16, 96), 16);
        assert_eq!(scaled(16, 144), 24);
        assert_eq!(scaled(2, 120), 3);
        let one = overlay_layout(1, 100, 0, 96);
        assert_eq!((one.layers, one.label_width), (1, 100));
        assert!(one.label_x >= one.inset + one.icon);
        let many = overlay_layout(40, 100, 18, 96);
        assert_eq!(many.layers, 3);
        assert!(many.label_x > one.label_x);
        assert!(overlay_layout(2, 0, 80, 96).label_x > 80);
        assert_eq!(overlay_layout(1, 9999, 0, 192).label_width, 600);
        assert_eq!(badge_text(1), None);
        assert_eq!(badge_text(2).as_deref(), Some("2"));
        assert_eq!(badge_text(5000).as_deref(), Some("999+"));
    }

    #[test]
    fn overlay_follows_the_pointer_and_stays_on_its_monitor() {
        let left = ScreenRect {
            left: -1920,
            top: -100,
            right: 0,
            bottom: 980,
        };
        let size = (200, 30);
        assert_eq!(overlay_origin((-1000, 400), size, left, 96), (-1002, 393));
        assert_eq!(overlay_origin((-1000, 400), size, left, 192), (-1004, 401));
        assert_eq!(overlay_origin((-10, 400), size, left, 96), (-200, 393));
        assert_eq!(overlay_origin((-1920, -100), size, left, 96), (-1920, -100));
        assert_eq!(overlay_origin((-1000, 979), size, left, 96), (-1002, 950));
        // Wider than the monitor: keep the icon visible.
        assert_eq!(overlay_origin((-10, 0), (5000, 30), left, 96).0, -1920);
    }
}
