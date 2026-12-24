//! Failure classification for file transfers (contracts 4.3, kickoff T007).
//!
//! An explicit [`Reason`] travels inside an `io::Error` as a custom payload,
//! so it survives wrapping by callers and outranks the plain error kind.

use std::fmt;
use std::io;

use roamkey_i18n::{FluentArgs, Language, translate_in};

use super::names;
use crate::notify::peer_text;

/// Failure category shown to the user.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FailureKind {
    ConnectionLost,
    NoSpace,
    NotWritable,
    CannotDropHere,
    NotAccepted,
    TargetElevated,
    PathTooLong,
    Other,
}

/// Explicit cause, taking priority over the error itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Reason {
    #[cfg_attr(not(any(target_os = "macos", windows)), allow(dead_code))]
    CannotDropHere,
    // Drags only exist on macOS and Windows.
    #[cfg_attr(not(any(target_os = "macos", windows)), allow(dead_code))]
    NotAccepted,
    #[cfg_attr(not(any(target_os = "macos", windows)), allow(dead_code))]
    MovedAway,
    #[cfg_attr(not(any(target_os = "macos", windows)), allow(dead_code))]
    InputChanged,
    /// Only the Windows helper reports this.
    #[cfg_attr(not(windows), allow(dead_code))]
    TargetElevated,
    PathTooLong,
    /// Archive holds a link the receiver refuses; maps to `FailureKind::Other`.
    ContainsLink,
    /// Peer declined to send (file sending off, stale id); maps to
    /// `FailureKind::Other`. Not `NotWritable`, although the kind matches.
    PeerRefused,
    /// Files dragged back here could not be taken along (kickoff 5.1); maps
    /// to `FailureKind::Other`.
    #[cfg_attr(not(any(target_os = "macos", windows)), allow(dead_code))]
    ReturnLost,
    /// Files dropped on another computer that could not be told: it is gone,
    /// or sending files to it is off; maps to `FailureKind::Other`.
    #[cfg_attr(not(any(target_os = "macos", windows)), allow(dead_code))]
    NotSent,
    /// The folder the files were meant for is gone, or its disk is; maps to
    /// `FailureKind::Other`. Only macOS receives into its own folder first.
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    FolderGone,
    /// The files arrived but don't go into their folder; maps to
    /// `FailureKind::Other`.
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    NotPlaced,
    /// Like `NotPlaced`, because the disk of that folder is full.
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    NoRoom,
}

impl Reason {
    /// Whether a transfer that fails for this reason leaves the files in the
    /// receive folder.
    #[cfg(any(target_os = "macos", windows, test))]
    fn keeps_files(self) -> bool {
        match self {
            Self::CannotDropHere
            | Self::NotAccepted
            | Self::MovedAway
            | Self::InputChanged
            | Self::TargetElevated
            | Self::FolderGone
            | Self::NotPlaced
            | Self::NoRoom => true,
            Self::PathTooLong
            | Self::ContainsLink
            | Self::PeerRefused
            | Self::ReturnLost
            | Self::NotSent => false,
        }
    }

    /// `io::ErrorKind` of the error built by [`error`]. Existing callers
    /// assert `InvalidData` for links and `PermissionDenied` for refusals;
    /// the rest are chosen to match what a plain failure would look like.
    pub(crate) fn error_kind(self) -> io::ErrorKind {
        match self {
            // Target cannot take the drop: refused by the environment.
            Self::CannotDropHere | Self::NotAccepted | Self::TargetElevated => {
                io::ErrorKind::PermissionDenied
            }
            // The user moved or typed during delivery. Not `Interrupted`:
            // std and tokio read/write loops retry that kind silently, which
            // would swallow the error.
            Self::MovedAway
            | Self::InputChanged
            | Self::ReturnLost
            | Self::NotSent
            | Self::FolderGone
            | Self::NotPlaced => io::ErrorKind::Other,
            Self::NoRoom => io::ErrorKind::StorageFull,
            // Names that cannot be represented locally: bad input data.
            Self::PathTooLong => io::ErrorKind::InvalidInput,
            Self::ContainsLink => io::ErrorKind::InvalidData,
            Self::PeerRefused => io::ErrorKind::PermissionDenied,
        }
    }

    /// Category this reason belongs to.
    pub(crate) fn kind(self) -> FailureKind {
        match self {
            Self::CannotDropHere | Self::MovedAway | Self::InputChanged => {
                FailureKind::CannotDropHere
            }
            Self::NotAccepted => FailureKind::NotAccepted,
            Self::TargetElevated => FailureKind::TargetElevated,
            Self::PathTooLong => FailureKind::PathTooLong,
            Self::NoRoom => FailureKind::NoSpace,
            Self::ContainsLink
            | Self::PeerRefused
            | Self::ReturnLost
            | Self::NotSent
            | Self::FolderGone
            | Self::NotPlaced => FailureKind::Other,
        }
    }
}

impl fmt::Display for Reason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self {
            Self::CannotDropHere => "cannot drop files here",
            Self::NotAccepted => "target did not accept the drop",
            Self::MovedAway => "pointer moved away before delivery",
            Self::InputChanged => "user input changed before delivery",
            Self::TargetElevated => "target window is elevated",
            Self::PathTooLong => "path too long",
            Self::ContainsLink => "archive contains a link",
            Self::PeerRefused => "peer does not send files to this device",
            Self::ReturnLost => "files dragged back were lost on the way",
            Self::NotSent => "target computer is not connected or not allowed to get files",
            Self::FolderGone => "the destination folder no longer exists",
            Self::NotPlaced => "cannot put the files into the destination folder",
            Self::NoRoom => "not enough space on the disk of the destination folder",
        };
        f.write_str(text)
    }
}

/// Custom `io::Error` payload carrying a [`Reason`].
#[derive(Debug)]
struct ReasonError(Reason);

impl fmt::Display for ReasonError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl std::error::Error for ReasonError {}

/// Wrap an explicit reason in an `io::Error`. For reasons why files could
/// not be handed over, it also states that they are in the receive folder.
pub(crate) fn error(reason: Reason) -> io::Error {
    io::Error::new(reason.error_kind(), ReasonError(reason))
}

/// Errors wrapped by callers (`io::Error::other(inner)`, `tempfile`'s path
/// error) stay reachable through `get_ref`/`source`; walk them outer to inner.
fn chain(e: &io::Error) -> Vec<&(dyn std::error::Error + 'static)> {
    const MAX_DEPTH: usize = 16;
    let mut out: Vec<&(dyn std::error::Error + 'static)> = vec![e];
    let mut cur = e.get_ref().map(|r| r as &(dyn std::error::Error + 'static));
    while let Some(c) = cur {
        if out.len() >= MAX_DEPTH {
            break;
        }
        out.push(c);
        // `io::Error::source` skips its own payload, so step through it.
        cur = match c.downcast_ref::<io::Error>() {
            Some(inner) => inner
                .get_ref()
                .map(|r| r as &(dyn std::error::Error + 'static)),
            None => c.source(),
        };
    }
    out
}

/// Recover the explicit reason from an error built by [`error`], also when
/// it was wrapped by another error on the way up.
pub(crate) fn reason_of(e: &io::Error) -> Option<Reason> {
    let mut chain = chain(e).into_iter();
    chain.find_map(|c| c.downcast_ref::<ReasonError>().map(|e| e.0))
}

/// Whether the user is told that the files are in the receive folder. They
/// must stay there then, and must not in any other case.
#[cfg(any(target_os = "macos", windows, test))]
pub(crate) fn files_kept(e: &io::Error) -> bool {
    reason_of(e).is_some_and(Reason::keeps_files)
}

/// Which system's numbering a raw OS error code uses. The same number means
/// different things (5 is `EIO` on Unix, access denied on Windows), so the
/// system is a parameter and both tables can be tested on any host.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum OsCodes {
    Windows,
    Unix,
}

impl OsCodes {
    pub(crate) fn local() -> Self {
        if cfg!(windows) {
            Self::Windows
        } else {
            Self::Unix
        }
    }
}

/// Category for a raw OS error code, if it has a dedicated one.
pub(crate) fn classify_raw(os: OsCodes, code: i32) -> Option<FailureKind> {
    match os {
        OsCodes::Windows => match code {
            // ERROR_DISK_FULL, ERROR_HANDLE_DISK_FULL
            112 | 39 => Some(FailureKind::NoSpace),
            // ERROR_ACCESS_DENIED
            5 => Some(FailureKind::NotWritable),
            // ERROR_FILENAME_EXCED_RANGE
            206 => Some(FailureKind::PathTooLong),
            // WSAENETRESET, WSAEHOSTDOWN: no `ErrorKind` of their own.
            10052 | 10064 => Some(FailureKind::ConnectionLost),
            _ => None,
        },
        OsCodes::Unix => match code {
            // ENOSPC (same number on Linux and macOS)
            28 => Some(FailureKind::NoSpace),
            // EHOSTDOWN on macOS, ENONET on Linux
            64 => Some(FailureKind::ConnectionLost),
            _ => None,
        },
    }
}

fn classify_kind(kind: io::ErrorKind) -> Option<FailureKind> {
    use io::ErrorKind as K;
    match kind {
        K::StorageFull => Some(FailureKind::NoSpace),
        K::PermissionDenied => Some(FailureKind::NotWritable),
        K::TimedOut
        | K::ConnectionRefused
        | K::HostUnreachable
        | K::NetworkUnreachable
        | K::NetworkDown
        | K::NotConnected
        | K::ConnectionReset
        | K::ConnectionAborted
        | K::UnexpectedEof
        | K::BrokenPipe => Some(FailureKind::ConnectionLost),
        _ => None,
    }
}

/// Category of a failure on this system.
pub(crate) fn classify(e: &io::Error) -> FailureKind {
    classify_with(e, OsCodes::local())
}

/// Order (research R09): explicit reason, then `ErrorKind`, then the raw
/// code under `os`, each looked up through wrapped errors; else `Other`.
pub(crate) fn classify_with(e: &io::Error, os: OsCodes) -> FailureKind {
    if let Some(reason) = reason_of(e) {
        return reason.kind();
    }
    for c in chain(e) {
        let Some(io) = c.downcast_ref::<io::Error>() else {
            continue;
        };
        if let Some(k) = classify_kind(io.kind()) {
            return k;
        }
        if let Some(k) = io.raw_os_error().and_then(|code| classify_raw(os, code)) {
            return k;
        }
    }
    FailureKind::Other
}

impl FailureKind {
    /// Snake-case name for the L11 log.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::ConnectionLost => "connection_lost",
            Self::NoSpace => "no_space",
            Self::NotWritable => "not_writable",
            Self::CannotDropHere => "cannot_drop_here",
            Self::NotAccepted => "not_accepted",
            Self::TargetElevated => "target_elevated",
            Self::PathTooLong => "path_too_long",
            Self::Other => "other",
        }
    }
}

impl Reason {
    /// Snake-case name for the L11 log.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::CannotDropHere => "cannot_drop_here",
            Self::NotAccepted => "not_accepted",
            Self::MovedAway => "moved_away",
            Self::InputChanged => "input_changed",
            Self::TargetElevated => "target_elevated",
            Self::PathTooLong => "path_too_long",
            Self::ContainsLink => "contains_link",
            Self::PeerRefused => "peer_refused",
            Self::ReturnLost => "return_lost",
            Self::NotSent => "not_sent",
            Self::FolderGone => "folder_gone",
            Self::NotPlaced => "not_placed",
            Self::NoRoom => "no_room",
        }
    }
}

// Notification bodies (contracts section 8). They never go through a
// shell or script parser; names are shown verbatim. The language is a
// parameter so that a notice and its L11 record always agree on it.

pub(crate) const WINDOWS_NOTICE_MAX_UTF16: usize = 255;
pub(crate) const MACOS_NOTICE_MAX_UTF16: usize = 200;

/// Length limit of a local notification body, in UTF-16 units.
pub(crate) fn notice_limit() -> usize {
    if cfg!(target_os = "macos") {
        MACOS_NOTICE_MAX_UTF16
    } else {
        WINDOWS_NOTICE_MAX_UTF16
    }
}

/// What a notice is about.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) enum Subject {
    /// The contents aren't known (yet).
    #[default]
    Unknown,
    /// Name of a single entry, without quotation marks.
    Named(String),
    /// Number of entries.
    Count(u32),
}

impl Subject {
    /// The variables of a message that branches on `$count`.
    pub(super) fn args(&self) -> FluentArgs<'_> {
        let mut args = FluentArgs::new();
        let count = match self {
            Self::Unknown => 0,
            Self::Named(name) => {
                args.set("what", name.as_str());
                1
            }
            Self::Count(n) => *n,
        };
        args.set("count", count);
        args
    }
}

pub(super) fn text(lang: Language, key: &str, args: FluentArgs) -> String {
    translate_in(lang, key, Some(&args))
}

/// Notice for the failed transfer `e`. `peer` is the display name of the
/// other computer, empty if unknown.
pub(crate) fn failure_text(e: &io::Error, peer: &str, subject: &Subject, lang: Language) -> String {
    text_for(classify(e), reason_of(e), peer, subject, lang)
}

fn text_for(
    kind: FailureKind,
    reason: Option<Reason>,
    peer: &str,
    subject: &Subject,
    lang: Language,
) -> String {
    let key = match (kind, reason) {
        (FailureKind::ConnectionLost, _) => {
            let keys = [
                "notify-failed-connection-lost",
                "notify-failed-connection-lost-no-name",
            ];
            return peer_text(lang, keys, peer, subject.args());
        }
        (FailureKind::NoSpace, Some(Reason::NoRoom)) => "notify-failed-no-room",
        (FailureKind::NoSpace, _) => "notify-failed-no-space",
        (FailureKind::NotWritable, _) => "notify-failed-not-writable",
        (FailureKind::CannotDropHere, Some(Reason::MovedAway)) => "notify-failed-moved-away",
        (FailureKind::CannotDropHere, Some(Reason::InputChanged)) => "notify-failed-input-changed",
        (FailureKind::CannotDropHere, _) => "notify-failed-cannot-drop",
        (FailureKind::NotAccepted, _) => "notify-failed-not-accepted",
        (FailureKind::TargetElevated, _) => "notify-failed-elevated",
        (FailureKind::PathTooLong, _) => "notify-failed-path-too-long",
        (FailureKind::Other, Some(Reason::ContainsLink)) => "notify-failed-contains-link",
        (FailureKind::Other, Some(Reason::ReturnLost)) => "notify-failed-return-lost",
        (FailureKind::Other, Some(Reason::FolderGone)) => "notify-failed-folder-gone",
        (FailureKind::Other, Some(Reason::NotPlaced)) => "notify-failed-not-placed",
        (FailureKind::Other, Some(Reason::NotSent)) => {
            let keys = ["notify-failed-not-sent", "notify-failed-not-sent-no-name"];
            return peer_text(lang, keys, peer, subject.args());
        }
        (FailureKind::Other, _) => "notify-failed-other",
    };
    text(lang, key, subject.args())
}

pub(super) fn size_text(bytes: u64) -> String {
    const UNITS: [&str; 4] = ["KB", "MB", "GB", "TB"];
    if bytes < 1024 {
        return format!("{bytes} B");
    }
    let mut value = bytes as f64 / 1024.0;
    let mut unit = 0;
    while value >= 1024.0 && unit + 1 < UNITS.len() {
        value /= 1024.0;
        unit += 1;
    }
    format!("{value:.1} {}", UNITS[unit])
}

/// Large transfer started. Pastes know the size; drags do not.
pub(crate) fn receiving_text(
    peer: &str,
    subject: &Subject,
    bytes: Option<u64>,
    lang: Language,
) -> String {
    let mut args = subject.args();
    let keys = match bytes {
        Some(b) => {
            args.set("size", size_text(b));
            ["notify-receiving-sized", "notify-receiving-sized-no-name"]
        }
        None => ["notify-receiving", "notify-receiving-no-name"],
    };
    peer_text(lang, keys, peer, args)
}

pub(crate) fn paste_ready_text(subject: &Subject, lang: Language) -> String {
    text(lang, "notify-paste-ready", subject.args())
}

/// Shown on the source computer when reading a file failed mid-send.
pub(crate) fn send_failed_text(subject: &Subject, lang: Language) -> String {
    text(lang, "notify-send-failed", subject.args())
}

fn count_text(lang: Language, key: &str, count: usize) -> String {
    let mut args = FluentArgs::new();
    args.set("count", count);
    text(lang, key, args)
}

/// Windows receiving a paste (D15). `others`: something else was received.
pub(crate) fn links_skipped_text(count: u32, others: bool, lang: Language) -> String {
    let key = if others {
        "notify-links-skipped-rest"
    } else {
        "notify-links-skipped"
    };
    count_text(lang, key, count as usize)
}

/// Windows as the source of a paste, shown on the source (D15).
pub(crate) fn links_not_sent_text(count: u32, others: bool, lang: Language) -> String {
    let key = if others {
        "notify-links-not-sent-rest"
    } else {
        "notify-links-not-sent"
    };
    count_text(lang, key, count as usize)
}

fn utf16_len(s: &str) -> usize {
    s.encode_utf16().count()
}

/// Last path component, at most 40 UTF-16 units: longer names keep the
/// first 19 and last 20 units around an ellipsis, never splitting a pair.
fn short_name(path: &str) -> String {
    const MAX: usize = 40;
    let name = path.rsplit('/').next().unwrap_or(path);
    if utf16_len(name) <= MAX {
        return name.to_owned();
    }
    let mut head = String::new();
    let mut used = 0;
    for c in name.chars() {
        if used + c.len_utf16() > 19 {
            break;
        }
        used += c.len_utf16();
        head.push(c);
    }
    let mut tail: Vec<char> = Vec::new();
    used = 0;
    for c in name.chars().rev() {
        if used + c.len_utf16() > 20 {
            break;
        }
        used += c.len_utf16();
        tail.push(c);
    }
    tail.reverse();
    format!("{head}\u{2026}{}", tail.into_iter().collect::<String>())
}

/// Rename notice that fits `limit` UTF-16 units (contracts section 8).
/// Returns the text, how many renames it lists and how many it leaves out.
pub(crate) fn renamed_text(
    renames: &[names::Rename],
    limit: usize,
    lang: Language,
) -> (String, u32, u32) {
    let total = renames.len();
    let head = count_text(lang, "notify-renamed-head", total);
    let item = |i: usize| {
        let mut args = FluentArgs::new();
        args.set("from", short_name(&renames[i].from));
        args.set("to", short_name(&renames[i].to));
        text(lang, "notify-renamed-item", args)
    };
    let more = |more| count_text(lang, "notify-renamed-more", more);
    let more_short = |more| count_text(lang, "notify-renamed-more-short", more);
    let (text, listed) = match fit_lines(&head, total, item, more, limit) {
        // Rather a short last line than no name at all.
        (_, 0) => fit_lines(&head, total, item, more_short, limit),
        fitted => fitted,
    };
    (text, listed as u32, (total - listed) as u32)
}

/// `head` and as many of the `total` items as fit into `limit`, followed by
/// a line about the rest. Returns the text and the number of items in it.
fn fit_lines(
    head: &str,
    total: usize,
    item: impl Fn(usize) -> String,
    more_line: impl Fn(usize) -> String,
    limit: usize,
) -> (String, usize) {
    let mut text = head.to_owned();
    let mut listed = 0;
    while listed < total {
        let item = item(listed);
        let remaining = total - listed - 1;
        let tail = if remaining > 0 {
            1 + utf16_len(&more_line(remaining))
        } else {
            0
        };
        if utf16_len(&text) + 1 + utf16_len(&item) + tail > limit {
            break;
        }
        text.push('\n');
        text.push_str(&item);
        listed += 1;
    }
    if listed < total {
        text.push('\n');
        text.push_str(&more_line(total - listed));
    }
    (text, listed)
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;
    use roamkey_i18n::Language::En;

    const ALL: [(Reason, io::ErrorKind, FailureKind); 13] = [
        (
            Reason::CannotDropHere,
            io::ErrorKind::PermissionDenied,
            FailureKind::CannotDropHere,
        ),
        (
            Reason::NotAccepted,
            io::ErrorKind::PermissionDenied,
            FailureKind::NotAccepted,
        ),
        (
            Reason::MovedAway,
            io::ErrorKind::Other,
            FailureKind::CannotDropHere,
        ),
        (
            Reason::InputChanged,
            io::ErrorKind::Other,
            FailureKind::CannotDropHere,
        ),
        (
            Reason::TargetElevated,
            io::ErrorKind::PermissionDenied,
            FailureKind::TargetElevated,
        ),
        (
            Reason::PathTooLong,
            io::ErrorKind::InvalidInput,
            FailureKind::PathTooLong,
        ),
        (
            Reason::ContainsLink,
            io::ErrorKind::InvalidData,
            FailureKind::Other,
        ),
        (
            Reason::PeerRefused,
            io::ErrorKind::PermissionDenied,
            FailureKind::Other,
        ),
        (Reason::ReturnLost, io::ErrorKind::Other, FailureKind::Other),
        (Reason::NotSent, io::ErrorKind::Other, FailureKind::Other),
        (Reason::FolderGone, io::ErrorKind::Other, FailureKind::Other),
        (Reason::NotPlaced, io::ErrorKind::Other, FailureKind::Other),
        (
            Reason::NoRoom,
            io::ErrorKind::StorageFull,
            FailureKind::NoSpace,
        ),
    ];

    #[test]
    fn every_reason_round_trips_with_its_kind() {
        for (reason, kind, failure) in ALL {
            let e = error(reason);
            assert_eq!(e.kind(), kind, "{reason:?}");
            assert_eq!(reason_of(&e), Some(reason), "{reason:?}");
            assert_eq!(reason.kind(), failure, "{reason:?}");
            assert_eq!(e.to_string(), reason.to_string());
        }
    }

    #[test]
    fn plain_errors_carry_no_reason() {
        assert_eq!(reason_of(&io::Error::other("x")), None);
        assert_eq!(reason_of(&io::Error::from(io::ErrorKind::NotFound)), None);
    }

    #[test]
    fn contract_kinds_are_fixed() {
        assert_eq!(
            error(Reason::ContainsLink).kind(),
            io::ErrorKind::InvalidData
        );
        assert_eq!(
            error(Reason::PeerRefused).kind(),
            io::ErrorKind::PermissionDenied
        );
    }

    fn kind_of(code: i32, os: OsCodes) -> FailureKind {
        classify_with(&io::Error::from_raw_os_error(code), os)
    }

    #[test]
    fn interrupted_is_never_used_for_reasons() {
        // std and tokio retry `Interrupted` in their loops and would drop
        // the error.
        for (reason, ..) in ALL {
            assert_ne!(error(reason).kind(), io::ErrorKind::Interrupted);
        }
    }

    #[test]
    fn explicit_reason_outranks_kind_and_raw_code() {
        // A PermissionDenied payload would be NotWritable by kind alone.
        let e = error(Reason::NotAccepted);
        assert_eq!(e.kind(), io::ErrorKind::PermissionDenied);
        assert_eq!(classify(&e), FailureKind::NotAccepted);
        let refused = error(Reason::PeerRefused);
        assert_eq!(classify(&refused), FailureKind::Other);
        assert_eq!(classify(&error(Reason::ContainsLink)), FailureKind::Other);
        assert_eq!(
            classify(&error(Reason::MovedAway)),
            FailureKind::CannotDropHere
        );
    }

    #[test]
    fn reason_survives_wrapping() {
        let wrapped = io::Error::other(error(Reason::PathTooLong));
        assert_eq!(reason_of(&wrapped), Some(Reason::PathTooLong));
        assert_eq!(classify(&wrapped), FailureKind::PathTooLong);
        let twice = io::Error::new(io::ErrorKind::InvalidData, wrapped);
        assert_eq!(classify(&twice), FailureKind::PathTooLong);
    }

    #[test]
    fn error_kinds_map_to_categories() {
        use io::ErrorKind as K;
        for k in [
            K::ConnectionRefused,
            K::HostUnreachable,
            K::NetworkUnreachable,
            K::NetworkDown,
            K::NotConnected,
            K::TimedOut,
            K::ConnectionReset,
            K::ConnectionAborted,
            K::UnexpectedEof,
            K::BrokenPipe,
        ] {
            assert_eq!(classify(&io::Error::from(k)), FailureKind::ConnectionLost);
        }
        assert_eq!(
            classify(&io::Error::from(K::StorageFull)),
            FailureKind::NoSpace
        );
        assert_eq!(
            classify(&io::Error::from(K::PermissionDenied)),
            FailureKind::NotWritable
        );
        assert_eq!(classify(&io::Error::from(K::NotFound)), FailureKind::Other);
        assert_eq!(classify(&io::Error::other("x")), FailureKind::Other);
    }

    #[test]
    fn raw_codes_depend_on_the_system() {
        assert_eq!(
            classify_raw(OsCodes::Windows, 112),
            Some(FailureKind::NoSpace)
        );
        assert_eq!(
            classify_raw(OsCodes::Windows, 39),
            Some(FailureKind::NoSpace)
        );
        assert_eq!(
            classify_raw(OsCodes::Windows, 5),
            Some(FailureKind::NotWritable)
        );
        assert_eq!(
            classify_raw(OsCodes::Windows, 206),
            Some(FailureKind::PathTooLong)
        );
        assert_eq!(classify_raw(OsCodes::Windows, 28), None);
        assert_eq!(classify_raw(OsCodes::Unix, 28), Some(FailureKind::NoSpace));
        // 5 is EIO on Unix: not "no write permission".
        assert_eq!(classify_raw(OsCodes::Unix, 5), None);
        assert_eq!(classify_raw(OsCodes::Unix, 112), None);
        assert_eq!(classify_raw(OsCodes::Unix, 206), None);
        let lost = Some(FailureKind::ConnectionLost);
        assert_eq!(classify_raw(OsCodes::Unix, 64), lost);
        assert_eq!(classify_raw(OsCodes::Windows, 64), None);
        assert_eq!(classify_raw(OsCodes::Windows, 10064), lost);
    }

    #[test]
    fn windows_codes_classify_through_io_errors() {
        // Host kind tables differ; none of these numbers is a connection
        // or permission kind on macOS, Linux or Windows except 5.
        assert_eq!(kind_of(112, OsCodes::Windows), FailureKind::NoSpace);
        assert_eq!(kind_of(39, OsCodes::Windows), FailureKind::NoSpace);
        assert_eq!(kind_of(206, OsCodes::Windows), FailureKind::PathTooLong);
        assert_eq!(kind_of(5, OsCodes::Windows), FailureKind::NotWritable);
        assert_eq!(kind_of(28, OsCodes::Unix), FailureKind::NoSpace);
    }

    #[cfg(unix)]
    #[test]
    fn eio_on_unix_is_other() {
        assert_eq!(kind_of(5, OsCodes::Unix), FailureKind::Other);
    }

    #[test]
    fn raw_code_is_found_inside_a_wrapper() {
        let inner = io::Error::from_raw_os_error(112);
        let wrapped = io::Error::other(inner);
        assert_eq!(
            classify_with(&wrapped, OsCodes::Windows),
            FailureKind::NoSpace
        );
    }

    fn named() -> Subject {
        Subject::Named("a.txt".into())
    }

    /// Every notice about `subject` and `peer`.
    fn notices(peer: &str, subject: &Subject, lang: Language) -> Vec<String> {
        let kinds = [
            io::ErrorKind::BrokenPipe,
            io::ErrorKind::StorageFull,
            io::ErrorKind::PermissionDenied,
            io::ErrorKind::Other,
        ];
        let errors = (ALL.iter().map(|(r, ..)| error(*r))).chain(kinds.map(io::Error::from));
        let mut texts: Vec<String> = errors
            .map(|e| failure_text(&e, peer, subject, lang))
            .collect();
        for bytes in [None, Some(10), Some(3 << 29)] {
            texts.push(receiving_text(peer, subject, bytes, lang));
        }
        texts.push(paste_ready_text(subject, lang));
        texts.push(send_failed_text(subject, lang));
        texts
    }

    /// The current English texts, so that none changes by accident. Some were
    /// reworded when they moved to `notify.ftl`.
    const ENGLISH: &[&str] = &[
        "Files can't be dropped here. The files were saved to the receive folder",
        "The app did not confirm receiving the files. They were saved to the receive folder. Check the app, then drag them in again if needed",
        "The cursor left the drop position, so nothing was put into the app. The files were saved to the receive folder",
        "A click, key press or window change happened during the transfer, so nothing was put into the app. The files were saved to the receive folder",
        "This window runs as administrator and can't take a drop. The files were saved to the receive folder",
        "Can't drop into this folder: no permission to write there",
        "The original folder no longer exists, so nothing was put into it. The files were saved to the receive folder",
        "The files could not be put into the original folder. They were saved to the receive folder",
        "There is not enough space on the disk of that folder, so the files could not be put into it. They were saved to the receive folder",
        "Did not receive WHAT: the destination path is too long",
        "Did not transfer WHAT: THEY symbolic links, which dragging can't carry. Use copy and paste instead",
        "Did not receive WHAT: see the RoamKey log for details",
        "Did not receive WHAT dragged back to this computer. Drag again, or use copy and paste",
        "Did not send WHAT to PEER: that computer is not connected, or sending files to it is turned off",
        "Did not receive WHAT: the connection to PEER was lost",
        "Did not receive WHAT: this computer is out of space",
        "Receiving WHAT from PEER\u{2026}",
        "Receiving WHAT from PEER (10 B)\u{2026}",
        "Receiving WHAT from PEER (1.5 GB)\u{2026}",
        "READY",
        "Did not send WHAT: a file could not be read, or it changed while being sent",
    ];

    #[test]
    fn english_notices_match_the_expected_texts() {
        // Wording that follows the number: what, they + verb, paste-ready.
        for (subject, what, they, ready) in [
            (
                Subject::Unknown,
                "the files",
                "they contain",
                "The files are ready. Press paste again to paste them",
            ),
            (
                named(),
                "\u{201c}a.txt\u{201d}",
                "it contains",
                "\u{201c}a.txt\u{201d} is ready. Press paste again to paste it",
            ),
            (
                Subject::Count(2),
                "2 items",
                "they contain",
                "2 items are ready. Press paste again to paste them",
            ),
            (
                Subject::Count(21),
                "21 items",
                "they contain",
                "21 items are ready. Press paste again to paste them",
            ),
        ] {
            for (peer, phrase) in [("Mac", "\u{201c}Mac\u{201d}"), ("", "another computer")] {
                let expected: HashSet<String> = ENGLISH
                    .iter()
                    .map(|t| {
                        t.replace("READY", ready)
                            .replace("WHAT", what)
                            .replace("THEY", they)
                            .replace("PEER", phrase)
                    })
                    .collect();
                let texts: HashSet<String> = notices(peer, &subject, En).into_iter().collect();
                assert_eq!(texts, expected);
            }
        }
    }

    #[test]
    fn notices_name_the_files_and_the_computer_in_every_language() {
        // The longest that can be shown; host names have up to 63 characters.
        let (name, peer) = ("n".repeat(40), "p".repeat(63));
        let subjects = [
            Subject::Unknown,
            Subject::Named(name.clone()),
            Subject::Count(2),
            Subject::Count(5),
            Subject::Count(21),
            Subject::Count(100),
        ];
        for lang in Language::ALL {
            for subject in &subjects {
                let what = match subject {
                    Subject::Unknown => String::new(),
                    Subject::Named(name) => name.clone(),
                    Subject::Count(n) => n.to_string(),
                };
                for peer in [peer.as_str(), ""] {
                    let texts = notices(peer, subject, lang);
                    for (text, english) in texts.iter().zip(notices("PEER", subject, En)) {
                        let place = format!("{} {subject:?} {text}", lang.tag());
                        assert!(!text.contains(['{', '}', '$']), "{place}");
                        assert!(utf16_len(text) <= WINDOWS_NOTICE_MAX_UTF16, "{place}");
                        // Arabic may express 2 by the form of the noun.
                        if english.contains(&what) && *subject != Subject::Count(2) {
                            assert!(text.contains(&what), "{place}");
                        }
                        assert_eq!(
                            text.contains("ppp"),
                            !peer.is_empty() && english.contains("PEER"),
                            "{place}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn every_kind_has_its_own_text() {
        use FailureKind::*;
        let kinds = [
            ConnectionLost,
            NoSpace,
            NotWritable,
            CannotDropHere,
            NotAccepted,
            TargetElevated,
            PathTooLong,
            Other,
        ];
        for lang in Language::ALL {
            let mut seen = HashSet::new();
            for k in kinds {
                let t = text_for(k, None, "Mac", &named(), lang);
                assert!(!t.is_empty());
                assert!(seen.insert(t), "{lang:?} {k:?} repeats another text");
            }
        }
    }

    #[test]
    fn saved_files_are_mentioned_exactly_when_they_are_kept() {
        let text = |e: &io::Error| failure_text(e, "Mac", &Subject::Count(3), En);
        for (reason, ..) in ALL {
            let e = error(reason);
            assert_eq!(files_kept(&e), reason.keeps_files(), "{reason:?}");
            assert_eq!(text(&e).contains("saved"), files_kept(&e), "{reason:?}");
        }
        assert!(!files_kept(&io::Error::other("x")));
        assert!(files_kept(&io::Error::other(error(Reason::NotAccepted))));
    }

    #[test]
    fn a_refusal_by_the_peer_is_not_a_missing_permission_here() {
        let t = failure_text(&error(Reason::PeerRefused), "Mac", &named(), En);
        assert!(!t.contains("permission"), "{t}");
    }

    #[test]
    fn link_counts_use_singular_and_plural() {
        let skipped = "not transferred (symbolic links can't be sent to Windows)";
        let not_sent = "not sent (symbolic links and junctions can't be sent to other computers)";
        for (n, links) in [
            (1, "1 link was"),
            (2, "2 links were"),
            (21, "21 links were"),
        ] {
            assert_eq!(
                links_skipped_text(n, false, En),
                format!("{links} {skipped}")
            );
            assert_eq!(
                links_skipped_text(n, true, En),
                format!("{links} {skipped}; the other files were received")
            );
            assert_eq!(
                links_not_sent_text(n, false, En),
                format!("{links} {not_sent}")
            );
            assert_eq!(
                links_not_sent_text(n, true, En),
                format!("{links} {not_sent}; the other files were sent")
            );
        }
    }

    fn renames(n: usize, name: impl Fn(usize) -> String) -> Vec<names::Rename> {
        (0..n)
            .map(|i| names::Rename {
                from: format!("dir/{}", name(i)),
                to: format!("dir/{}_", name(i)),
            })
            .collect()
    }

    #[test]
    fn renamed_one_item_lists_it_without_a_tail() {
        let (t, listed, more) = renamed_text(&renames(1, |_| "a:b".into()), 255, En);
        assert_eq!(
            t,
            "1 name can't be used on this computer and was renamed:\na:b \u{2192} a:b_"
        );
        assert_eq!((listed, more), (1, 0));
    }

    #[test]
    fn renamed_exactly_full_has_no_tail_and_one_more_gets_one() {
        let list = vec![
            names::Rename {
                from: "a".into(),
                to: "b".into(),
            },
            names::Rename {
                from: "c".repeat(60),
                to: "d".repeat(60),
            },
        ];
        let (full, listed, more) = renamed_text(&list, 1000, En);
        assert_eq!((listed, more), (2, 0));
        assert!(!full.contains("more"));
        // Exactly the length of the full text: still no tail.
        let exact = utf16_len(&full);
        assert_eq!(renamed_text(&list, exact, En), (full.clone(), 2, 0));
        // One unit less: the long item drops out and the tail names it.
        let (t, listed, more) = renamed_text(&list, exact - 1, En);
        assert_eq!((listed, more), (1, 1));
        assert_eq!(
            t,
            "2 names can't be used on this computer and were renamed:\na \u{2192} b\nand 1 more; see the RoamKey log for the full list"
        );
        assert!(utf16_len(&t) < exact);
    }

    #[test]
    fn renamed_text_respects_both_platform_limits() {
        for limit in [WINDOWS_NOTICE_MAX_UTF16, MACOS_NOTICE_MAX_UTF16] {
            for n in [1, 2, 5, 40, 1000] {
                let long = "x".repeat(300);
                let (t, listed, more) = renamed_text(&renames(n, |_| long.clone()), limit, En);
                assert!(
                    utf16_len(&t) <= limit,
                    "n={n} limit={limit}: {}",
                    utf16_len(&t)
                );
                assert_eq!(listed as usize + more as usize, n);
                assert!(listed >= 1, "first item must fit (n={n}, limit={limit})");
                assert_eq!(more > 0, t.contains(" more; see"));
            }
        }
        assert!([200, 255].contains(&notice_limit()));
    }

    #[test]
    fn a_rename_is_listed_in_every_language() {
        for lang in Language::ALL {
            for limit in [WINDOWS_NOTICE_MAX_UTF16, MACOS_NOTICE_MAX_UTF16] {
                for n in [1, 2, 100, 1000] {
                    let list = renames(n, |i| format!("{i:04}{}", "x".repeat(300)));
                    let (t, listed, more) = renamed_text(&list, limit, lang);
                    let place = format!("{} n={n} limit={limit}: {t}", lang.tag());
                    assert!(utf16_len(&t) <= limit, "{place}");
                    assert!(listed >= 1, "{place}");
                    assert_eq!((listed + more) as usize, n, "{place}");
                    for name in [&list[0].from, &list[0].to] {
                        assert!(t.contains(&short_name(name)), "{place}");
                    }
                    assert_eq!(more > 0, t.lines().count() as u32 > 1 + listed, "{place}");
                }
            }
        }
    }

    #[test]
    fn a_rename_is_listed_with_the_longest_lines_the_checks_allow() {
        // The max-chars of notify.ftl, one digit more than those assume, and
        // two isolation marks around each variable, as in Arabic.
        let head = "h".repeat(59 + 1 + 2);
        let item = |_| "i".repeat(2 * 40 + 3 + 4);
        let long = |_| "l".repeat(51 + 1 + 2);
        let short = |_| "s".repeat(20 + 1 + 2);
        let limit = MACOS_NOTICE_MAX_UTF16;
        assert_eq!(fit_lines(&head, 1000, item, long, limit).1, 0);
        let (text, listed) = fit_lines(&head, 1000, item, short, limit);
        assert_eq!(listed, 1);
        assert!(utf16_len(&text) <= limit && text.ends_with("sss"));
    }

    #[test]
    fn long_names_are_cut_in_the_middle_without_splitting_pairs() {
        let n = short_name(&format!("{}END", "a".repeat(60)));
        assert_eq!(
            n,
            format!("{}\u{2026}{}END", "a".repeat(19), "a".repeat(17))
        );
        assert_eq!(utf16_len(&n), 19 + 1 + 20);
        // Astral characters take two units; the cut must stay on a boundary.
        let emoji = "\u{1F600}".repeat(30);
        let n = short_name(&emoji);
        assert!(utf16_len(&n) <= 40);
        assert_eq!(n.chars().filter(|&c| c == '\u{1F600}').count(), 9 + 10);
        // Short names and directory prefixes.
        assert_eq!(short_name("a/b/c.txt"), "c.txt");
        assert_eq!(short_name(&"b".repeat(40)), "b".repeat(40));
    }

    #[test]
    fn log_names_are_snake_case_and_distinct() {
        assert_eq!(FailureKind::ConnectionLost.name(), "connection_lost");
        assert_eq!(Reason::ContainsLink.name(), "contains_link");
        let names: HashSet<_> = ALL.iter().map(|(r, ..)| r.name()).collect();
        assert_eq!(names.len(), ALL.len());
    }
}
