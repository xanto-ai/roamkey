//! Failure classification for file transfers (contracts 4.3, kickoff T007).
//!
//! An explicit [`Reason`] travels inside an `io::Error` as a custom payload,
//! so it survives wrapping by callers and outranks the plain error kind.

use std::fmt;
use std::io;

use super::names;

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
    /// Only the Windows helper reports this and `TargetElevated`.
    #[cfg_attr(not(windows), allow(dead_code))]
    CannotDropHere,
    // Drags only exist on macOS and Windows.
    #[cfg_attr(not(any(target_os = "macos", windows)), allow(dead_code))]
    NotAccepted,
    #[cfg_attr(not(any(target_os = "macos", windows)), allow(dead_code))]
    MovedAway,
    #[cfg_attr(not(any(target_os = "macos", windows)), allow(dead_code))]
    InputChanged,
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
}

impl Reason {
    /// Whether a drop that fails for this reason leaves the files in the
    /// receive folder, unless it is reported through [`discarded`].
    fn keeps_files(self) -> bool {
        match self {
            Self::CannotDropHere
            | Self::NotAccepted
            | Self::MovedAway
            | Self::InputChanged
            | Self::TargetElevated => true,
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
            Self::MovedAway | Self::InputChanged | Self::ReturnLost | Self::NotSent => {
                io::ErrorKind::Other
            }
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
            Self::ContainsLink | Self::PeerRefused | Self::ReturnLost | Self::NotSent => {
                FailureKind::Other
            }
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
        };
        f.write_str(text)
    }
}

/// Custom `io::Error` payload carrying a [`Reason`].
#[derive(Debug)]
struct ReasonError {
    reason: Reason,
    files_kept: bool,
}

impl fmt::Display for ReasonError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.reason.fmt(f)
    }
}

impl std::error::Error for ReasonError {}

/// Wrap an explicit reason in an `io::Error`. For reasons why files could
/// not be handed over, it also states that they are in the receive folder.
pub(crate) fn error(reason: Reason) -> io::Error {
    wrap(reason, reason.keeps_files())
}

/// Like [`error`], but the files are not kept anywhere.
#[cfg(any(target_os = "macos", test))]
pub(crate) fn discarded(reason: Reason) -> io::Error {
    wrap(reason, false)
}

fn wrap(reason: Reason, files_kept: bool) -> io::Error {
    let payload = ReasonError { reason, files_kept };
    io::Error::new(reason.error_kind(), payload)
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
    payload(e).map(|p| p.reason)
}

/// Whether the user is told that the files are in the receive folder. They
/// must stay there then, and must not in any other case.
pub(crate) fn files_kept(e: &io::Error) -> bool {
    payload(e).is_some_and(|p| p.files_kept)
}

fn payload(e: &io::Error) -> Option<&ReasonError> {
    chain(e).into_iter().find_map(|c| c.downcast_ref())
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
        }
    }
}

// Notification bodies (contracts section 8). They never go through a
// shell or script parser; names are shown verbatim.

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

/// Peer name for a sentence; an unknown peer reads as "another computer".
fn peer_phrase(peer: &str) -> String {
    if peer.is_empty() {
        "another computer".to_owned()
    } else {
        format!("\u{201c}{peer}\u{201d}")
    }
}

/// Notice for the failed transfer `e`. `subject` is the quoted name or
/// "N items", `peer` the display name.
pub(crate) fn failure_text(e: &io::Error, peer: &str, subject: &str) -> String {
    let reason = reason_of(e);
    if !files_kept(e) {
        if let Some(text) = reason.and_then(|r| discarded_text(r, subject)) {
            return text;
        }
    }
    text_for(classify(e), reason, peer, subject)
}

/// Texts for drops on an app whose files are gone afterwards (macOS).
fn discarded_text(reason: Reason, subject: &str) -> Option<String> {
    let why = match reason {
        Reason::MovedAway => {
            "the app did not take it, and the cursor had left the drop position. Drag it in again"
        }
        Reason::InputChanged => {
            "a click, key press or window change happened during the transfer. Drag it in again"
        }
        Reason::NotAccepted => {
            "the app did not confirm receiving it. Check it before you try again"
        }
        _ => return None,
    };
    Some(format!("Did not put {subject} into the app: {why}"))
}

fn text_for(kind: FailureKind, reason: Option<Reason>, peer: &str, subject: &str) -> String {
    const SAVED: &str = "The files were saved to the receive folder";
    match (kind, reason) {
        (FailureKind::ConnectionLost, _) => format!(
            "Did not receive {subject}: the connection to {} was lost",
            peer_phrase(peer)
        ),
        (FailureKind::NoSpace, _) => {
            format!("Did not receive {subject}: this computer is out of space")
        }
        (FailureKind::NotWritable, _) => {
            "Can't drop into this folder: no permission to write there".to_owned()
        }
        (FailureKind::CannotDropHere, Some(Reason::MovedAway)) => {
            format!("The cursor left the drop position, so nothing was put into the app. {SAVED}")
        }
        (FailureKind::CannotDropHere, Some(Reason::InputChanged)) => format!(
            "A click, key press or window change happened during the transfer, so nothing was put into the app. {SAVED}"
        ),
        (FailureKind::CannotDropHere, _) => {
            format!("Files can't be dropped here. {SAVED}")
        }
        (FailureKind::NotAccepted, _) => format!(
            "The app did not confirm receiving the files. {SAVED}; check it and drag them in again"
        ),
        (FailureKind::TargetElevated, _) => {
            format!("This window runs as administrator and can't take a drop. {SAVED}")
        }
        (FailureKind::PathTooLong, _) => {
            format!("Did not receive {subject}: the destination path is too long")
        }
        (FailureKind::Other, Some(Reason::ContainsLink)) => format!(
            "Did not transfer {subject}: it contains symbolic links, which dragging can't carry. Use copy and paste instead"
        ),
        (FailureKind::Other, Some(Reason::ReturnLost)) => format!(
            "Did not receive {subject} dragged back to this computer. Drag again, or use copy and paste"
        ),
        (FailureKind::Other, Some(Reason::NotSent)) => format!(
            "Did not send {subject} to {}: it is not connected, or sending files to it is turned off",
            peer_phrase(peer)
        ),
        (FailureKind::Other, _) => {
            format!("Did not receive {subject}: see the RoamKey log for details")
        }
    }
}

fn size_text(bytes: u64) -> String {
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
pub(crate) fn receiving_text(peer: &str, subject: &str, bytes: Option<u64>) -> String {
    let from = peer_phrase(peer);
    match bytes {
        Some(b) => format!("Receiving {subject} from {from} ({})\u{2026}", size_text(b)),
        None => format!("Receiving {subject} from {from}\u{2026}"),
    }
}

pub(crate) fn paste_ready_text(subject: &str) -> String {
    format!("{subject} is ready. Press paste again to paste it")
}

/// Shown on the source computer when reading a file failed mid-send.
pub(crate) fn send_failed_text(subject: &str) -> String {
    format!("Did not send {subject}: the file could not be read or changed while sending")
}

fn links(count: u32) -> String {
    if count == 1 {
        "1 link was".to_owned()
    } else {
        format!("{count} links were")
    }
}

/// Windows receiving a paste (D15). `others`: something else was received.
pub(crate) fn links_skipped_text(count: u32, others: bool) -> String {
    let rest = if others {
        "; the other files were received"
    } else {
        ""
    };
    format!(
        "{} not transferred (symbolic links can't be sent to Windows){rest}",
        links(count)
    )
}

/// Windows as the source of a paste, shown on the source (D15).
pub(crate) fn links_not_sent_text(count: u32, others: bool) -> String {
    let rest = if others {
        "; the other files were sent"
    } else {
        ""
    };
    format!(
        "{} not sent (symbolic links and junctions can't be sent to other computers){rest}",
        links(count)
    )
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

fn more_line(more: usize) -> String {
    format!("and {more} more; see the RoamKey log for the full list")
}

/// Rename notice that fits `limit` UTF-16 units (contracts section 8).
/// Returns the text, how many renames it lists and how many it leaves out.
pub(crate) fn renamed_text(renames: &[names::Rename], limit: usize) -> (String, u32, u32) {
    let total = renames.len();
    let mut text = if total == 1 {
        "1 name can't be used on this computer and was renamed:".to_owned()
    } else {
        format!("{total} names can't be used on this computer and were renamed:")
    };
    let mut listed = 0u32;
    for (i, r) in renames.iter().enumerate() {
        let item = format!("{} \u{2192} {}", short_name(&r.from), short_name(&r.to));
        let remaining = total - i - 1;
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
    let more = total - listed as usize;
    if more > 0 {
        text.push('\n');
        text.push_str(&more_line(more));
    }
    (text, listed, more as u32)
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    const ALL: [(Reason, io::ErrorKind, FailureKind); 10] = [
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
        let mut seen = HashSet::new();
        for k in kinds {
            let t = text_for(k, None, "Mac", "\u{201c}a.txt\u{201d}");
            assert!(!t.is_empty());
            assert!(seen.insert(t), "{k:?} repeats another text");
        }
        assert_eq!(
            text_for(ConnectionLost, None, "Mac", "\u{201c}a.txt\u{201d}"),
            "Did not receive \u{201c}a.txt\u{201d}: the connection to \u{201c}Mac\u{201d} was lost"
        );
        assert!(text_for(ConnectionLost, None, "", "3 items").contains("another computer"));
        assert_ne!(
            text_for(CannotDropHere, Some(Reason::MovedAway), "", ""),
            text_for(CannotDropHere, Some(Reason::InputChanged), "", "")
        );
    }

    #[test]
    fn saved_files_are_mentioned_exactly_when_they_are_kept() {
        let text = |e: &io::Error| failure_text(e, "Mac", "3 items");
        for (reason, ..) in ALL {
            let e = error(reason);
            assert_eq!(files_kept(&e), reason.keeps_files(), "{reason:?}");
            assert_eq!(text(&e).contains("saved"), files_kept(&e), "{reason:?}");
        }
        for reason in [Reason::InputChanged, Reason::MovedAway, Reason::NotAccepted] {
            let e = discarded(reason);
            assert_eq!(reason_of(&e), Some(reason));
            assert_eq!(classify(&e), reason.kind());
            assert!(!files_kept(&e) && !files_kept(&io::Error::other(e)));
            let t = text(&discarded(reason));
            assert!(t.contains("3 items") && !t.contains("saved"), "{t}");
            assert_ne!(t, text(&io::Error::other("x")));
        }
        assert!(!files_kept(&io::Error::other("x")));
        assert!(files_kept(&io::Error::other(error(Reason::NotAccepted))));
    }

    #[test]
    fn a_refusal_by_the_peer_is_not_a_missing_permission_here() {
        let t = failure_text(&error(Reason::PeerRefused), "Mac", "3 items");
        assert!(!t.contains("permission"), "{t}");
    }

    #[test]
    fn contains_link_text_names_the_cause() {
        assert_eq!(Reason::ContainsLink.kind(), FailureKind::Other);
        let t = text_for(
            FailureKind::Other,
            Some(Reason::ContainsLink),
            "Mac",
            "3 items",
        );
        assert!(t.contains("symbolic links"), "{t}");
        assert!(t.contains("copy and paste"), "{t}");
        assert_ne!(t, text_for(FailureKind::Other, None, "Mac", "3 items"));
    }

    #[test]
    fn receiving_text_with_and_without_size() {
        assert_eq!(
            receiving_text("Mac", "3 items", None),
            "Receiving 3 items from \u{201c}Mac\u{201d}\u{2026}"
        );
        assert_eq!(
            receiving_text("Mac", "3 items", Some(50 * 1024 * 1024)),
            "Receiving 3 items from \u{201c}Mac\u{201d} (50.0 MB)\u{2026}"
        );
        assert!(receiving_text("", "x", Some(10)).contains("(10 B)"));
    }

    #[test]
    fn link_counts_use_singular_and_plural() {
        assert!(links_skipped_text(1, true).starts_with("1 link was not"));
        assert!(links_skipped_text(4, true).starts_with("4 links were not"));
        assert!(links_not_sent_text(2, true).contains("junctions"));
        assert!(links_not_sent_text(1, true).starts_with("1 link was not sent"));
        // Nothing else to mention when everything was a link.
        assert!(links_skipped_text(1, true).contains("other files"));
        assert!(!links_skipped_text(1, false).contains("other files"));
        assert!(!links_not_sent_text(1, false).contains("other files"));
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
        let (t, listed, more) = renamed_text(&renames(1, |_| "a:b".into()), 255);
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
        let (full, listed, more) = renamed_text(&list, 1000);
        assert_eq!((listed, more), (2, 0));
        assert!(!full.contains("more"));
        // Exactly the length of the full text: still no tail.
        let exact = utf16_len(&full);
        assert_eq!(renamed_text(&list, exact), (full.clone(), 2, 0));
        // One unit less: the long item drops out and the tail names it.
        let (t, listed, more) = renamed_text(&list, exact - 1);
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
                let (t, listed, more) = renamed_text(&renames(n, |_| long.clone()), limit);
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
