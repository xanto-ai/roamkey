//! Decisions of the Windows file-drag path that need no operating system, so
//! they are also compiled into the macOS test build.

use std::{
    collections::HashSet,
    path::PathBuf,
    sync::{
        Mutex,
        atomic::{AtomicU64, Ordering},
    },
    time::{Duration, Instant},
};

use input_event::{DragPreview, WINDOWS_EMULATION_TAG, scancode::Linux};

use crate::file_drag::{Crossing, Selection};

/// `dwExtraInfo` of the Esc that withdraws a native drag ("RKCANCEL").
pub const CANCEL_TAG: usize = 0x524B_4341_4E43_454C;
/// `dwExtraInfo` of the replayed Ctrl+V ("RKPASTE\0").
pub const PASTE_TAG: usize = 0x524B_5041_5354_4500;

/// Who produced an input event, judged by its `dwExtraInfo`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Source {
    /// Injected by this capture backend: must pass every hook untouched.
    Own,
    /// Replayed by the emulation backend for the controlling computer.
    Replay,
    Other,
}

pub(crate) fn source_of(extra_info: usize) -> Source {
    match extra_info {
        CANCEL_TAG | PASTE_TAG => Source::Own,
        WINDOWS_EMULATION_TAG => Source::Replay,
        _ => Source::Other,
    }
}

// ---- CF_HDROP ------------------------------------------------------------

/// `sizeof(DROPFILES)`: pFiles u32, pt 2 * i32, fNC BOOL, fWide BOOL.
const DROPFILES_LEN: usize = 20;
const FWIDE_OFFSET: usize = 16;
/// Longest path Windows supports, in UTF-16 units.
const MAX_PATH_UNITS: usize = 32_767;

/// The paths of a `CF_HDROP` block. The block comes from another process, so
/// nothing in it is trusted: `None` unless the whole list is well formed.
/// ANSI lists are only understood when they are plain ASCII.
pub(crate) fn parse_dropfiles(data: &[u8]) -> Option<Vec<String>> {
    let header = data.get(..DROPFILES_LEN)?;
    let offset = u32::from_le_bytes(header[..4].try_into().ok()?) as usize;
    let wide = header[FWIDE_OFFSET..].iter().any(|byte| *byte != 0);
    if offset < DROPFILES_LEN {
        return None;
    }
    let list = data.get(offset..)?;
    if wide {
        split_list(
            list.chunks_exact(2)
                .map(|pair| u16::from_le_bytes([pair[0], pair[1]])),
        )
    } else {
        split_list(
            list.iter()
                .map_while(|byte| byte.is_ascii().then_some(u16::from(*byte))),
        )
    }
}

/// Split a double-NUL-terminated list. A missing terminator means the block
/// was cut short, and the last path with it.
fn split_list(units: impl Iterator<Item = u16>) -> Option<Vec<String>> {
    let mut paths = Vec::new();
    let mut current = Vec::new();
    for unit in units {
        if unit != 0 {
            if current.len() == MAX_PATH_UNITS {
                return None;
            }
            current.push(unit);
        } else if current.is_empty() {
            return (!paths.is_empty()).then_some(paths);
        } else {
            paths.push(String::from_utf16(&current).ok()?);
            current.clear();
        }
    }
    None
}

/// A `CF_HDROP` block for `paths` (UTF-16, without terminators). `None` for
/// an empty list, an empty path or an embedded NUL.
pub(crate) fn build_dropfiles(paths: &[Vec<u16>]) -> Option<Vec<u8>> {
    if paths.is_empty() || paths.iter().any(|p| p.is_empty() || p.contains(&0)) {
        return None;
    }
    let mut data = vec![0; DROPFILES_LEN];
    data[..4].copy_from_slice(&(DROPFILES_LEN as u32).to_le_bytes());
    data[FWIDE_OFFSET..].copy_from_slice(&1u32.to_le_bytes());
    for path in paths {
        for unit in without_verbatim_prefix(path).iter().chain(&[0]) {
            data.extend_from_slice(&unit.to_le_bytes());
        }
    }
    data.extend_from_slice(&[0, 0]);
    Some(data)
}

/// Explorer does not paste `\\?\C:\…` paths, which `canonicalize` produces.
fn without_verbatim_prefix(path: &[u16]) -> &[u16] {
    let is = |index: usize, c: char| path.get(index) == Some(&(c as u16));
    let verbatim = is(0, '\\') && is(1, '\\') && is(2, '?') && is(3, '\\');
    if verbatim && is(5, ':') && is(6, '\\') {
        &path[4..]
    } else {
        path
    }
}

/// Name of the entry an absolute Windows path points at. `None` for relative
/// and device paths and for the root of a drive or share.
fn entry_name(path: &str) -> Option<&str> {
    let is_sep = |c| c == '\\' || c == '/';
    let (rest, verbatim) = match path.strip_prefix(r"\\?\") {
        Some(rest) => (rest, true),
        None => (path, false),
    };
    let bytes = rest.as_bytes();
    let below_root = if bytes.len() >= 3
        && bytes[0].is_ascii_alphabetic()
        && bytes[1] == b':'
        && is_sep(bytes[2] as char)
    {
        &rest[3..]
    } else {
        let share = if verbatim {
            rest.strip_prefix(r"UNC\")?
        } else {
            rest.strip_prefix(r"\\")?
        };
        let mut parts = share.splitn(3, is_sep);
        let (server, share) = (parts.next()?, parts.next()?);
        if matches!(server, "" | "." | "?") || share.is_empty() {
            return None;
        }
        parts.next()?
    };
    let name = below_root.trim_end_matches(is_sep).rsplit(is_sep).next()?;
    (!matches!(name, "" | "." | "..")).then_some(name)
}

/// The selection for a list of dragged paths, or `None` when any of them is
/// not an absolute path of a named entry.
pub(crate) fn selection_from_paths(paths: Vec<String>, first_is_dir: bool) -> Option<Selection> {
    if paths.iter().any(|path| entry_name(path).is_none()) {
        return None;
    }
    let preview = DragPreview {
        name: entry_name(paths.first()?)?.into(),
        folder: first_is_dir,
        count: u32::try_from(paths.len()).ok()?,
    };
    Some(Selection {
        paths: paths.into_iter().map(PathBuf::from).collect(),
        preview: Some(preview).filter(DragPreview::valid),
    })
}

// ---- probe result shared between the hook thread and the probe thread -----

/// How long a held button may go without a `DragEnter` before the press is
/// taken for something other than a drag.
pub(crate) const PROBE_TIMEOUT: Duration = Duration::from_millis(300);

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum ProbeResult {
    NotStarted,
    Pending { since: Instant },
    Files(Selection),
    NotFiles,
}

const NOT_STARTED: u64 = 0;
const PENDING: u64 = 1;
const FILES: u64 = 2;
const NOT_FILES: u64 = 3;

/// One result per press. The generation and the state share one atomic, so a
/// late answer to an earlier press can never be mistaken for the current one.
/// The hook side (`snapshot`, `begin`, `reject`, `reset`) never blocks.
pub(crate) struct ProbeCell {
    /// `generation << 8 | state`
    word: AtomicU64,
    /// When the current probe began, in milliseconds after `epoch`.
    since_ms: AtomicU64,
    epoch: Instant,
    /// Tagged with its generation; only meaningful in state `FILES`.
    selection: Mutex<Option<(u32, Selection)>>,
}

fn word(generation: u32, state: u64) -> u64 {
    u64::from(generation) << 8 | state
}

fn split(word: u64) -> (u32, u64) {
    ((word >> 8) as u32, word & 0xff)
}

impl ProbeCell {
    pub(crate) fn new() -> Self {
        Self {
            word: AtomicU64::new(0),
            since_ms: AtomicU64::new(0),
            epoch: Instant::now(),
            selection: Mutex::new(None),
        }
    }

    pub(crate) fn generation(&self) -> u32 {
        split(self.word.load(Ordering::SeqCst)).0
    }

    /// Whether the current press has been probed, or is being probed.
    pub(crate) fn started(&self) -> bool {
        split(self.word.load(Ordering::SeqCst)).1 != NOT_STARTED
    }

    pub(crate) fn is_pending(&self, generation: u32) -> bool {
        self.word.load(Ordering::SeqCst) == word(generation, PENDING)
    }

    /// The current result. `Pending` while the probe thread is writing it.
    pub(crate) fn snapshot(&self) -> ProbeResult {
        let (generation, state) = split(self.word.load(Ordering::SeqCst));
        let pending = || ProbeResult::Pending {
            since: self.epoch + Duration::from_millis(self.since_ms.load(Ordering::SeqCst)),
        };
        match state {
            NOT_STARTED => ProbeResult::NotStarted,
            PENDING => pending(),
            FILES => match self.selection.try_lock().as_deref() {
                Ok(Some((of, selection))) if *of == generation => {
                    ProbeResult::Files(selection.clone())
                }
                _ => pending(),
            },
            _ => ProbeResult::NotFiles,
        }
    }

    /// Start probing the current press; `None` if that already happened.
    /// Only the hook thread calls this, so `since_ms` has a single writer.
    pub(crate) fn begin(&self) -> Option<u32> {
        let (generation, state) = split(self.word.load(Ordering::SeqCst));
        if state != NOT_STARTED {
            return None;
        }
        self.since_ms
            .store(self.epoch.elapsed().as_millis() as u64, Ordering::SeqCst);
        self.word.store(word(generation, PENDING), Ordering::SeqCst);
        Some(generation)
    }

    /// Record the answer to the probe of `generation`; ignored when that
    /// press is over or already has an answer.
    pub(crate) fn finish(&self, generation: u32, selection: Option<Selection>) {
        let state = if selection.is_some() {
            // A poisoned lock only means the old value is suspect.
            *self
                .selection
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner()) =
                selection.map(|selection| (generation, selection));
            FILES
        } else {
            NOT_FILES
        };
        let _ = self.word.compare_exchange(
            word(generation, PENDING),
            word(generation, state),
            Ordering::SeqCst,
            Ordering::SeqCst,
        );
    }

    /// The press ended (or a new one began): forget its result.
    pub(crate) fn reset(&self) -> u32 {
        let generation = self.generation().wrapping_add(1);
        self.word
            .store(word(generation, NOT_STARTED), Ordering::SeqCst);
        if let Ok(mut selection) = self.selection.try_lock() {
            *selection = None;
        }
        generation
    }

    /// Rule files out for the rest of the current press.
    pub(crate) fn reject(&self) {
        let generation = self.reset();
        self.word
            .store(word(generation, NOT_FILES), Ordering::SeqCst);
    }
}

/// Physical screen coordinates packed into an `LPARAM`.
pub(crate) fn pack_point((x, y): (i32, i32)) -> isize {
    (u64::from(x as u32) | u64::from(y as u32) << 32) as isize
}

pub(crate) fn unpack_point(packed: isize) -> (i32, i32) {
    (packed as u64 as u32 as i32, (packed as u64 >> 32) as i32)
}

// ---- crossing with a held button -----------------------------------------

pub(crate) const VK_LBUTTON: u16 = 0x01;
pub(crate) const VK_RBUTTON: u16 = 0x02;

/// Key whose `GetAsyncKeyState` tells whether the primary button is down.
/// Hook messages name the *logical* button (after `SwapMouseButton`), but
/// the asynchronous state is kept per *physical* one.
pub(crate) fn primary_button_key(swapped: bool) -> u16 {
    if swapped { VK_RBUTTON } else { VK_LBUTTON }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum EdgeAction {
    /// Cross as without a button.
    Cross,
    /// Cross and pass the crossing to `file_drag::crossed`.
    CrossWithFiles,
    /// Keep the cursor on this computer.
    Stay,
}

/// What to do when the cursor is about to leave through a grabbing edge.
///
/// * `tracked`: the hook saw the primary button go down and not up again.
/// * `down`: the system says the button is down. It can disagree: a release
///   is missed while the hook is gone or on the secure desktop, and a press
///   that began on the peer was never seen by the local system.
pub(crate) fn edge_action(tracked: bool, down: bool, crossing: Option<&Crossing>) -> EdgeAction {
    match crossing {
        _ if !tracked => EdgeAction::Cross,
        // Files that already left their source; only we know about them.
        Some(Crossing::Continue) => EdgeAction::CrossWithFiles,
        _ if !down => EdgeAction::Cross,
        Some(_) => EdgeAction::CrossWithFiles,
        None => EdgeAction::Stay,
    }
}

// ---- what the system believes about the primary button --------------------

/// How long the source of a native drag gets to act on the injected Esc. A
/// release it sees any earlier could still drop the files on this computer.
pub(crate) const CANCEL_GRACE: Duration = Duration::from_millis(200);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum DragCancel {
    #[default]
    None,
    /// Requested, but the Esc is not sent yet.
    Posted,
    Sent(Instant),
    /// The native drag may still be alive: never release the button for the
    /// user, that would drop the files here.
    Failed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Settle {
    Nothing,
    /// Ask again after this long.
    Wait(Duration),
    /// Release the button on behalf of the user.
    Release,
}

/// Compares the primary button as the system knows it with what the user did.
/// They differ when the press reached the system but its release was
/// swallowed; the release is then owed to the system.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct PrimaryButton {
    /// The last press let through was not followed by a release let through.
    system: bool,
    /// The button of the tracked press is held.
    user: bool,
    /// The tracked press was replayed for the controlling computer.
    replay: bool,
    cancel: DragCancel,
}

impl PrimaryButton {
    pub(crate) fn down(&mut self, replay: bool, captured: bool) {
        self.system |= !captured;
        self.user = true;
        self.replay = replay;
        if self.cancel == DragCancel::Failed {
            self.cancel = DragCancel::None;
        }
    }

    /// Whether a release ends the tracked press. A replayed one says nothing
    /// about a button held on this computer.
    pub(crate) fn owns_release(&self, replay: bool) -> bool {
        !(replay && self.user && !self.replay)
    }

    /// Account for a release and tell whether the system may see it.
    /// `consumed`: it dropped or gave up carried files.
    pub(crate) fn up(
        &mut self,
        replay: bool,
        captured: bool,
        consumed: bool,
        now: Instant,
    ) -> bool {
        let held_back = match self.cancel {
            DragCancel::None => false,
            DragCancel::Posted | DragCancel::Failed => true,
            DragCancel::Sent(at) => now.saturating_duration_since(at) < CANCEL_GRACE,
        };
        let pass = !held_back && (replay || !(captured || consumed));
        if self.owns_release(replay) {
            self.user = false;
        }
        if pass {
            self.system = false;
        }
        pass
    }

    pub(crate) fn cancel_posted(&mut self) {
        self.cancel = DragCancel::Posted;
    }

    /// `sent`: when the Esc went out, `None` if it did not.
    pub(crate) fn cancel_done(&mut self, sent: Option<Instant>) {
        self.cancel = sent.map_or(DragCancel::Failed, DragCancel::Sent);
    }

    /// What to do about an owed release once nothing is captured any more.
    pub(crate) fn settle(&self, now: Instant) -> Settle {
        if !self.system || self.user {
            return Settle::Nothing;
        }
        match self.cancel {
            DragCancel::Posted | DragCancel::Failed => Settle::Nothing,
            DragCancel::None => Settle::Release,
            DragCancel::Sent(at) => {
                match CANCEL_GRACE.saturating_sub(now.saturating_duration_since(at)) {
                    Duration::ZERO => Settle::Release,
                    left => Settle::Wait(left),
                }
            }
        }
    }

    /// The system no longer considers the button down.
    pub(crate) fn settled(&mut self) {
        self.system = false;
    }

    /// The session is locked: a button still held may be released unseen, but
    /// a release swallowed before stays owed.
    pub(crate) fn locked(&mut self) {
        if self.user {
            self.user = false;
            self.system = false;
        }
    }
}

// ---- local Ctrl+V --------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LocalPaste {
    /// Not ours; leave the key alone.
    Pass,
    /// Ask for the files; swallow the key only if somebody is listening.
    Trigger,
    /// Repeat or release of a swallowed V.
    Swallow,
}

/// `held` are the modifiers down before this event, `swallowing` whether the
/// press of the V now held was swallowed.
pub(crate) fn classify_local_paste(
    held: &HashSet<Linux>,
    key: Linux,
    down: bool,
    armed: bool,
    swallowing: bool,
) -> LocalPaste {
    if key != Linux::KeyV {
        return LocalPaste::Pass;
    }
    if swallowing {
        return LocalPaste::Swallow;
    }
    let ctrl = held.contains(&Linux::KeyLeftCtrl) || held.contains(&Linux::KeyRightCtrl);
    let other = [
        Linux::KeyLeftShift,
        Linux::KeyRightShift,
        Linux::KeyLeftAlt,
        Linux::KeyRightalt,
        Linux::KeyLeftMeta,
        Linux::KeyRightmeta,
    ]
    .iter()
    .any(|key| held.contains(key));
    if down && armed && ctrl && !other {
        LocalPaste::Trigger
    } else {
        LocalPaste::Pass
    }
}

/// Longest gap between two presses of a repeating key; the slowest initial
/// repeat delay Windows offers is one second.
const REPEAT_GAP: Duration = Duration::from_secs(2);

/// Whether a V event still belongs to the press swallowed at `last`. The hook
/// gets no repeat flag and can miss a release; a press after a pause is a new
/// one and must not be lost.
pub(crate) fn still_swallowing(last: Option<Instant>, now: Instant, down: bool) -> bool {
    last.is_some_and(|last| !down || now.saturating_duration_since(last) < REPEAT_GAP)
}

// ---- injected key sequences ----------------------------------------------

pub(crate) const VK_CONTROL: u16 = 0x11;
pub(crate) const VK_ESCAPE: u16 = 0x1B;
pub(crate) const VK_V: u16 = 0x56;
const VK_SHIFT: u16 = 0x10;
const VK_MENU: u16 = 0x12;
const VK_LWIN: u16 = 0x5B;
const VK_RWIN: u16 = 0x5C;
const VK_LSHIFT: u16 = 0xA0;
const VK_RSHIFT: u16 = 0xA1;
const VK_LCONTROL: u16 = 0xA2;
const VK_RCONTROL: u16 = 0xA3;
const VK_LMENU: u16 = 0xA4;
const VK_RMENU: u16 = 0xA5;
/// Unassigned: tapping it keeps a following Alt or Win release from opening
/// a menu.
const VK_MASK: u16 = 0xE8;

pub(crate) const MODIFIER_KEYS: [u16; 8] = [
    VK_LSHIFT,
    VK_RSHIFT,
    VK_LCONTROL,
    VK_RCONTROL,
    VK_LMENU,
    VK_RMENU,
    VK_LWIN,
    VK_RWIN,
];

/// Every modifier but Ctrl.
pub(crate) const OTHER_MODIFIERS: [u16; 4] = [VK_SHIFT, VK_MENU, VK_LWIN, VK_RWIN];

/// Whether `vk` needs `KEYEVENTF_EXTENDEDKEY`.
pub(crate) fn is_extended_key(vk: u16) -> bool {
    matches!(vk, VK_RCONTROL | VK_RMENU | VK_LWIN | VK_RWIN)
}

/// Key events (`true` = down) for a bare Esc while the modifiers `held` are
/// down: with them Windows would open the Start menu or switch windows
/// instead. They are not pressed again, because by now the capture swallows
/// their real release and they would stay down.
pub(crate) fn escape_sequence(held: &[u16]) -> Vec<(u16, bool)> {
    let mut keys = Vec::new();
    if held
        .iter()
        .any(|vk| matches!(*vk, VK_LMENU | VK_RMENU | VK_LWIN | VK_RWIN))
    {
        keys.extend([(VK_MASK, true), (VK_MASK, false)]);
    }
    keys.extend(held.iter().map(|vk| (*vk, false)));
    keys.extend([(VK_ESCAPE, true), (VK_ESCAPE, false)]);
    keys
}

/// Key events for Ctrl+V; Ctrl is left alone when the user holds it.
pub(crate) fn paste_sequence(ctrl_held: bool) -> Vec<(u16, bool)> {
    let v = [(VK_V, true), (VK_V, false)];
    if ctrl_held {
        v.to_vec()
    } else {
        let mut keys = vec![(VK_LCONTROL, true)];
        keys.extend(v);
        keys.push((VK_LCONTROL, false));
        keys
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wide(paths: &[&str]) -> Vec<Vec<u16>> {
        paths.iter().map(|p| p.encode_utf16().collect()).collect()
    }

    fn files(paths: &[&str]) -> Selection {
        selection_from_paths(paths.iter().map(|p| p.to_string()).collect(), false).unwrap()
    }

    #[test]
    fn own_and_replayed_events_are_told_apart() {
        assert_eq!(source_of(CANCEL_TAG), Source::Own);
        assert_eq!(source_of(PASTE_TAG), Source::Own);
        assert_eq!(source_of(WINDOWS_EMULATION_TAG), Source::Replay);
        assert_eq!(source_of(0), Source::Other);
    }

    #[test]
    fn dropfiles_round_trip() {
        let paths = [r"C:\资料\报告 1.txt", r"\\server\share\😀", r"D:\a"];
        let data = build_dropfiles(&wide(&paths)).unwrap();
        assert_eq!(parse_dropfiles(&data).unwrap(), paths);
        // The allocation may be larger than what was asked for.
        let padded = [data, vec![0xAA; 13]].concat();
        assert_eq!(parse_dropfiles(&padded).unwrap(), paths);
    }

    #[test]
    fn dropfiles_builder_refuses_ambiguous_lists_and_strips_verbatim_drives() {
        assert_eq!(build_dropfiles(&[]), None);
        assert_eq!(build_dropfiles(&wide(&[r"C:\a", ""])), None);
        assert_eq!(build_dropfiles(&wide(&["C:\\a\0b"])), None);
        let data = build_dropfiles(&wide(&[r"\\?\C:\a", r"\\?\Volume{1}\a"])).unwrap();
        assert_eq!(
            parse_dropfiles(&data).unwrap(),
            [r"C:\a", r"\\?\Volume{1}\a"]
        );
    }

    #[test]
    fn every_truncation_of_dropfiles_is_refused() {
        let data = build_dropfiles(&wide(&[r"C:\a", r"C:\bc"])).unwrap();
        for len in 0..data.len() {
            // Never a partial list, which would drop files silently.
            assert_eq!(parse_dropfiles(&data[..len]), None, "{len} bytes");
        }
    }

    #[test]
    fn hostile_dropfiles_are_refused() {
        let good = build_dropfiles(&wide(&[r"C:\a"])).unwrap();
        for offset in [0u32, 19, good.len() as u32, i32::MAX as u32, u32::MAX] {
            let mut data = good.clone();
            data[..4].copy_from_slice(&offset.to_le_bytes());
            assert_eq!(parse_dropfiles(&data), None, "offset {offset}");
        }
        let long = "a".repeat(MAX_PATH_UNITS + 1);
        assert_eq!(
            parse_dropfiles(&build_dropfiles(&wide(&[&long])).unwrap()),
            None
        );
        let lone_surrogate = build_dropfiles(&[vec![0x43, 0xD800]]).unwrap();
        assert_eq!(parse_dropfiles(&lone_surrogate), None);
        let mut empty = good[..DROPFILES_LEN].to_vec();
        empty.extend([0; 4]);
        assert_eq!(parse_dropfiles(&empty), None);
    }

    #[test]
    fn ansi_dropfiles_are_understood_only_as_ascii() {
        let block = |list: &[u8]| {
            let mut data = vec![0; DROPFILES_LEN];
            data[0] = DROPFILES_LEN as u8;
            data.extend_from_slice(list);
            data
        };
        assert_eq!(
            parse_dropfiles(&block(b"C:\\a\0C:\\b\0\0")).unwrap(),
            [r"C:\a", r"C:\b"]
        );
        assert_eq!(parse_dropfiles(&block(b"C:\\\xB1\xA8\0\0")), None);
    }

    #[test]
    fn selection_needs_absolute_paths_with_a_name() {
        for good in [
            r"C:\a.txt",
            r"c:\dir\",
            r"\\server\share\x",
            r"\\?\C:\x",
            r"\\?\UNC\server\share\x",
        ] {
            assert!(
                selection_from_paths(vec![good.into()], false).is_some(),
                "{good}"
            );
        }
        for bad in [
            "",
            "a.txt",
            r"C:a.txt",
            r"\a.txt",
            r"C:\",
            r"C:\a\..",
            r"\\server\share",
            r"\\server\share\",
            r"\\.\pipe\x",
            r"\\?\GLOBALROOT\x",
        ] {
            assert_eq!(selection_from_paths(vec![bad.into()], false), None, "{bad}");
            // One bad entry spoils the whole list.
            assert_eq!(
                selection_from_paths(vec![r"C:\a".into(), bad.into()], false),
                None
            );
        }
        assert_eq!(selection_from_paths(vec![], false), None);
    }

    #[test]
    fn selection_previews_the_first_entry() {
        let selection =
            selection_from_paths(vec![r"C:\x\项目".into(), r"C:\x\b".into()], true).unwrap();
        assert_eq!(
            selection.preview,
            Some(DragPreview {
                name: "项目".into(),
                folder: true,
                count: 2
            })
        );
        assert_eq!(selection.paths[1], PathBuf::from(r"C:\x\b"));
    }

    #[test]
    fn a_probe_answers_its_own_press_once() {
        let cell = ProbeCell::new();
        assert_eq!(cell.snapshot(), ProbeResult::NotStarted);
        let generation = cell.begin().unwrap();
        assert_eq!(cell.begin(), None, "one probe per press");
        assert!(matches!(cell.snapshot(), ProbeResult::Pending { since }
            if since.elapsed() < PROBE_TIMEOUT));
        cell.finish(generation, Some(files(&[r"C:\a"])));
        cell.finish(generation, None);
        assert_eq!(cell.snapshot(), ProbeResult::Files(files(&[r"C:\a"])));
        cell.reset();
        assert_eq!(cell.snapshot(), ProbeResult::NotStarted);
        assert!(!cell.started());
    }

    #[test]
    fn a_late_answer_never_reaches_the_next_press() {
        let cell = ProbeCell::new();
        let old = cell.begin().unwrap();
        cell.reset();
        cell.finish(old, Some(files(&[r"C:\old"])));
        assert_eq!(cell.snapshot(), ProbeResult::NotStarted);
        let new = cell.begin().unwrap();
        cell.finish(old, Some(files(&[r"C:\old"])));
        assert!(cell.is_pending(new) && !cell.is_pending(old));
        // After a timeout the press stays "not files".
        cell.finish(new, None);
        cell.finish(new, Some(files(&[r"C:\late"])));
        assert_eq!(cell.snapshot(), ProbeResult::NotFiles);
    }

    #[test]
    fn a_rejected_press_is_not_probed_again() {
        let cell = ProbeCell::new();
        let generation = cell.begin().unwrap();
        cell.reject();
        cell.finish(generation, Some(files(&[r"C:\a"])));
        assert_eq!(cell.snapshot(), ProbeResult::NotFiles);
        assert_eq!(cell.begin(), None);
        cell.reset();
        assert!(cell.begin().is_some());
    }

    #[test]
    fn a_locked_selection_reads_as_pending() {
        let cell = ProbeCell::new();
        let generation = cell.begin().unwrap();
        cell.finish(generation, Some(files(&[r"C:\a"])));
        let guard = cell.selection.lock().unwrap();
        assert!(matches!(cell.snapshot(), ProbeResult::Pending { .. }));
        drop(guard);
        assert!(matches!(cell.snapshot(), ProbeResult::Files(_)));
    }

    #[test]
    fn points_survive_packing() {
        for point in [(0, 0), (-1, 5), (1919, -1080), (i32::MIN, i32::MAX)] {
            assert_eq!(unpack_point(pack_point(point)), point);
        }
    }

    #[test]
    fn only_a_held_button_changes_how_an_edge_behaves() {
        let new = Crossing::New {
            selection: files(&[r"C:\a"]),
            replay: false,
        };
        for down in [false, true] {
            assert_eq!(edge_action(false, down, None), EdgeAction::Cross);
            assert_eq!(edge_action(false, down, Some(&new)), EdgeAction::Cross);
            // Carried files follow the cursor whatever the system believes.
            assert_eq!(
                edge_action(true, down, Some(&Crossing::Continue)),
                EdgeAction::CrossWithFiles
            );
        }
        assert_eq!(edge_action(true, true, None), EdgeAction::Stay);
        assert_eq!(
            edge_action(true, true, Some(&new)),
            EdgeAction::CrossWithFiles
        );
        // A missed release neither blocks the edge nor revives old files.
        assert_eq!(edge_action(true, false, None), EdgeAction::Cross);
        assert_eq!(edge_action(true, false, Some(&new)), EdgeAction::Cross);
    }

    #[test]
    fn swapped_buttons_check_the_other_physical_key() {
        assert_eq!(primary_button_key(false), VK_LBUTTON);
        assert_eq!(primary_button_key(true), VK_RBUTTON);
    }

    fn after(ms: u64, t0: Instant) -> Instant {
        t0 + Duration::from_millis(ms)
    }

    /// Files dragged across an edge by a local press, Esc sent at `t0`.
    fn dragged_out(t0: Instant, replay: bool) -> PrimaryButton {
        let mut button = PrimaryButton::default();
        button.down(replay, false);
        button.cancel_posted();
        button.cancel_done(Some(t0));
        button
    }

    #[test]
    fn a_swallowed_release_is_made_up_for_once() {
        let t0 = Instant::now();
        let mut button = dragged_out(t0, false);
        assert!(!button.up(false, true, true, after(1000, t0)));
        assert_eq!(button.settle(after(1001, t0)), Settle::Release);
        button.settled();
        assert_eq!(button.settle(after(1002, t0)), Settle::Nothing);
        // The same without files, and on this computer after the grab ended.
        for (captured, consumed) in [(true, false), (false, true)] {
            let mut button = PrimaryButton::default();
            button.down(false, false);
            assert!(!button.up(false, captured, consumed, t0));
            assert_eq!(button.settle(t0), Settle::Release);
        }
    }

    #[test]
    fn a_release_waits_until_the_drag_was_withdrawn() {
        let t0 = Instant::now();
        let mut button = PrimaryButton::default();
        button.down(false, false);
        button.cancel_posted();
        assert!(!button.up(false, true, true, t0));
        assert_eq!(button.settle(after(5000, t0)), Settle::Nothing);
        button.cancel_done(Some(t0));
        assert_eq!(
            button.settle(after(50, t0)),
            Settle::Wait(CANCEL_GRACE - Duration::from_millis(50))
        );
        assert_eq!(button.settle(t0 + CANCEL_GRACE), Settle::Release);
    }

    #[test]
    fn a_drag_that_was_not_withdrawn_is_never_released() {
        let t0 = Instant::now();
        for replay in [false, true] {
            let mut button = PrimaryButton::default();
            button.down(replay, false);
            button.cancel_posted();
            button.cancel_done(None);
            assert!(!button.up(replay, true, !replay, after(5000, t0)));
            assert_eq!(button.settle(after(9000, t0)), Settle::Nothing);
            // The next click is the user's own and works normally.
            button.down(false, false);
            assert!(button.up(false, false, false, after(9001, t0)));
        }
    }

    #[test]
    fn a_button_still_held_is_left_to_its_real_release() {
        let t0 = Instant::now();
        let mut button = dragged_out(t0, false);
        assert_eq!(button.settle(after(1000, t0)), Settle::Nothing);
        assert!(button.up(false, false, false, after(1001, t0)));
        assert_eq!(button.settle(after(1002, t0)), Settle::Nothing);
        // Pressed again on the peer, and held while the grab ends.
        let mut button = dragged_out(t0, false);
        button.up(false, true, true, after(1000, t0));
        button.down(false, true);
        assert_eq!(button.settle(after(1100, t0)), Settle::Nothing);
        button.up(false, true, false, after(1200, t0));
        assert_eq!(button.settle(after(1201, t0)), Settle::Release);
    }

    #[test]
    fn clicks_on_the_peer_owe_nothing() {
        let t0 = Instant::now();
        let mut button = PrimaryButton::default();
        button.down(false, true);
        assert!(!button.up(false, true, false, t0));
        assert_eq!(button.settle(t0), Settle::Nothing);
        // Files that came back, dropped here.
        button.down(false, true);
        assert!(!button.up(false, false, true, t0));
        assert_eq!(button.settle(t0), Settle::Nothing);
    }

    #[test]
    fn a_replayed_release_passes_a_grab_but_not_an_unfinished_cancel() {
        let t0 = Instant::now();
        let mut button = dragged_out(t0, true);
        assert!(button.up(true, true, false, t0 + CANCEL_GRACE));
        assert_eq!(button.settle(after(1000, t0)), Settle::Nothing);
        // Too early: swallowed, and made up for later.
        let mut button = dragged_out(t0, true);
        assert!(!button.up(true, true, false, after(10, t0)));
        assert!(matches!(button.settle(after(10, t0)), Settle::Wait(_)));
        assert_eq!(button.settle(after(1000, t0)), Settle::Release);
    }

    #[test]
    fn a_replayed_release_does_not_end_a_local_press() {
        let t0 = Instant::now();
        let mut button = PrimaryButton::default();
        button.down(false, true);
        assert!(!button.owns_release(true) && button.owns_release(false));
        assert!(button.up(true, true, false, t0));
        assert!(!button.owns_release(true), "still held");
        assert!(!button.up(false, true, false, t0));
        assert_eq!(button.settle(t0), Settle::Nothing);
        button.down(true, false);
        assert!(button.owns_release(true));
    }

    #[test]
    fn locking_forgets_a_held_button_but_not_an_owed_release() {
        let t0 = Instant::now();
        let mut held = dragged_out(t0, false);
        held.locked();
        assert_eq!(held.settle(after(1000, t0)), Settle::Nothing);
        let mut owed = dragged_out(t0, false);
        owed.up(false, true, true, after(500, t0));
        owed.locked();
        assert_eq!(owed.settle(after(1000, t0)), Settle::Release);
    }

    #[test]
    fn only_plain_ctrl_v_is_taken_and_only_while_armed() {
        use LocalPaste::*;
        let paste = |held: &[Linux], key, down, armed| {
            classify_local_paste(&held.iter().copied().collect(), key, down, armed, false)
        };
        let (ctrl, v) = (Linux::KeyLeftCtrl, Linux::KeyV);
        assert_eq!(paste(&[ctrl], v, true, true), Trigger);
        assert_eq!(paste(&[Linux::KeyRightCtrl], v, true, true), Trigger);
        assert_eq!(paste(&[ctrl], v, true, false), Pass, "not armed");
        assert_eq!(paste(&[ctrl], v, false, true), Pass, "release");
        assert_eq!(paste(&[], v, true, true), Pass, "typing v");
        assert_eq!(paste(&[ctrl], Linux::KeyC, true, true), Pass);
        for other in [
            Linux::KeyLeftShift,
            Linux::KeyRightShift,
            Linux::KeyLeftAlt,
            Linux::KeyRightalt,
            Linux::KeyLeftMeta,
            Linux::KeyRightmeta,
        ] {
            assert_eq!(paste(&[ctrl, other], v, true, true), Pass, "{other:?}");
        }
    }

    #[test]
    fn repeats_and_the_release_follow_a_swallowed_v() {
        // Whatever happened to Ctrl and to the offer meanwhile.
        for held in [HashSet::new(), HashSet::from([Linux::KeyLeftCtrl])] {
            for (down, armed) in [(true, true), (true, false), (false, false)] {
                assert_eq!(
                    classify_local_paste(&held, Linux::KeyV, down, armed, true),
                    LocalPaste::Swallow
                );
            }
            assert_eq!(
                classify_local_paste(&held, Linux::KeyA, true, true, true),
                LocalPaste::Pass
            );
        }
    }

    #[test]
    fn a_missed_release_does_not_cost_a_later_v() {
        let t0 = Instant::now();
        assert!(!still_swallowing(None, t0, true));
        assert!(still_swallowing(
            Some(t0),
            t0 + Duration::from_secs(1),
            true
        ));
        assert!(!still_swallowing(
            Some(t0),
            t0 + Duration::from_secs(2),
            true
        ));
        assert!(still_swallowing(
            Some(t0),
            t0 + Duration::from_secs(60),
            false
        ));
    }

    #[test]
    fn escape_is_sent_without_modifiers() {
        let esc = [(VK_ESCAPE, true), (VK_ESCAPE, false)];
        assert_eq!(escape_sequence(&[]), esc);
        assert_eq!(
            escape_sequence(&[VK_LCONTROL]),
            [(VK_LCONTROL, false), esc[0], esc[1]]
        );
        assert_eq!(
            escape_sequence(&[VK_LSHIFT, VK_RMENU]),
            [
                (VK_MASK, true),
                (VK_MASK, false),
                (VK_LSHIFT, false),
                (VK_RMENU, false),
                esc[0],
                esc[1]
            ]
        );
    }

    #[test]
    fn every_modifier_is_known_to_both_key_paths() {
        let keys = escape_sequence(&MODIFIER_KEYS);
        for vk in MODIFIER_KEYS {
            assert!(keys.contains(&(vk, false)) && !keys.contains(&(vk, true)));
        }
        let extended = MODIFIER_KEYS.map(is_extended_key);
        assert_eq!(
            extended,
            [false, false, false, true, false, true, true, true]
        );
        assert!(!is_extended_key(VK_V) && !is_extended_key(VK_ESCAPE));
        // Ctrl itself must not count as a reason to leave Ctrl+V alone.
        for ctrl in [VK_CONTROL, VK_LCONTROL, VK_RCONTROL] {
            assert!(!OTHER_MODIFIERS.contains(&ctrl));
        }
    }

    #[test]
    fn paste_presses_ctrl_only_when_nobody_holds_it() {
        assert_eq!(paste_sequence(true), [(VK_V, true), (VK_V, false)]);
        let full = paste_sequence(false);
        assert_eq!(full.first(), Some(&(VK_LCONTROL, true)));
        assert_eq!(full.last(), Some(&(VK_LCONTROL, false)));
        assert_eq!(full.len(), 4);
    }
}
