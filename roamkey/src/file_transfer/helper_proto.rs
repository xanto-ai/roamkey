//! Line protocol between the background process and the Windows native-drop
//! helper (contracts 4.6). Compiled on every system.
//!
//! One message per line, UTF-8, fields separated by `\t`, terminated by `\n`.
//! Path fields are escaped (`%` `\t` `\n` `\r` as `%25 %09 %0A %0D`) so any
//! path round-trips, including ones with spaces, newlines or non-ASCII text.
//! Parsers never panic: bad, over-long or unknown lines are `InvalidData`.

use std::io;
use std::path::{Path, PathBuf};

use super::failure::Reason;

/// The helper's decisions as pure functions (contracts 4.7), kept here so
/// they are tested on every system.
pub(crate) mod rules;

/// Pointer movement (physical pixels) that still counts as "same place".
pub(crate) const MOVE_TOLERANCE_PX: f64 = 8.0;
/// Longest accepted line, including the terminator.
pub(crate) const MAX_LINE_BYTES: usize = 256 * 1024;
/// Longest `--preview` standard input (same limit as the macOS helper).
pub(crate) const MAX_PREVIEW_BYTES: usize = 1050;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NoDropReason {
    Taskbar,
    Shell,
    Virtual,
    Own,
    Locked,
    Unknown,
}

impl NoDropReason {
    const ALL: [(Self, &'static str); 6] = [
        (Self::Taskbar, "taskbar"),
        (Self::Shell, "shell"),
        (Self::Virtual, "virtual"),
        (Self::Own, "own"),
        (Self::Locked, "locked"),
        (Self::Unknown, "unknown"),
    ];
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum HelperTarget {
    Folder(PathBuf),
    App {
        hwnd: isize,
        pid: u32,
        elevated: bool,
    },
    NoDrop(NoDropReason),
}

/// Background to helper.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum HelperCommand {
    Deliver(PathBuf),
    Reveal(Vec<PathBuf>),
    End,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DeliverResult {
    Accepted,
    NotAccepted,
    InputChanged,
    MovedAway,
    WindowChanged,
    Timeout,
    Elevated,
    Error,
}

impl DeliverResult {
    const ALL: [(Self, &'static str); 8] = [
        (Self::Accepted, "accepted"),
        (Self::NotAccepted, "not_accepted"),
        (Self::InputChanged, "input_changed"),
        (Self::MovedAway, "moved_away"),
        (Self::WindowChanged, "window_changed"),
        (Self::Timeout, "timeout"),
        (Self::Elevated, "elevated"),
        (Self::Error, "error"),
    ];
}

/// Helper to background.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum HelperLine {
    Target(HelperTarget),
    Result(DeliverResult),
    Revealed(bool),
}

fn bad(msg: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, msg.into())
}

fn escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '%' => out.push_str("%25"),
            '\t' => out.push_str("%09"),
            '\n' => out.push_str("%0A"),
            '\r' => out.push_str("%0D"),
            c => out.push(c),
        }
    }
    out
}

fn unescape(s: &str) -> io::Result<String> {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c != '%' {
            out.push(c);
            continue;
        }
        let hex: String = chars.by_ref().take(2).collect();
        out.push(match hex.as_str() {
            "25" => '%',
            "09" => '\t',
            "0A" => '\n',
            "0D" => '\r',
            _ => return Err(bad("bad escape in path field")),
        });
    }
    Ok(out)
}

fn encode_path(p: &Path) -> io::Result<String> {
    let s = p.to_str().ok_or_else(|| bad("path is not valid Unicode"))?;
    if s.is_empty() || s.contains('\0') {
        return Err(bad("empty path or path with NUL"));
    }
    Ok(escape(s))
}

fn decode_path(field: &str) -> io::Result<PathBuf> {
    let s = unescape(field)?;
    if s.is_empty() || s.contains('\0') {
        return Err(bad("empty path or path with NUL"));
    }
    Ok(PathBuf::from(s))
}

fn finish(fields: &[&str]) -> io::Result<String> {
    let mut line = fields.join("\t");
    line.push('\n');
    if line.len() > MAX_LINE_BYTES {
        return Err(bad("line too long"));
    }
    Ok(line)
}

/// Strip the terminator and split into fields.
fn fields(line: &str) -> io::Result<Vec<&str>> {
    if line.len() > MAX_LINE_BYTES {
        return Err(bad("line too long"));
    }
    let body = line.strip_suffix('\n').unwrap_or(line);
    let body = body.strip_suffix('\r').unwrap_or(body);
    if body.contains(['\n', '\r']) {
        return Err(bad("more than one line"));
    }
    Ok(body.split('\t').collect())
}

fn flag(s: &str) -> io::Result<bool> {
    match s {
        "0" => Ok(false),
        "1" => Ok(true),
        _ => Err(bad("flag must be 0 or 1")),
    }
}

fn name_of<T: Copy>(table: &[(T, &'static str)], word: &str) -> io::Result<T> {
    table
        .iter()
        .find(|(_, n)| *n == word)
        .map(|(v, _)| *v)
        .ok_or_else(|| bad("unknown value"))
}

fn word_of<T: Copy + PartialEq>(table: &[(T, &'static str)], v: T) -> &'static str {
    table.iter().find(|(x, _)| *x == v).map_or("", |(_, n)| n)
}

pub(crate) fn encode_target(t: &HelperTarget) -> io::Result<String> {
    match t {
        HelperTarget::Folder(p) => finish(&["target", "folder", &encode_path(p)?]),
        HelperTarget::App {
            hwnd,
            pid,
            elevated,
        } => finish(&[
            "target",
            "app",
            &hwnd.to_string(),
            &pid.to_string(),
            if *elevated { "1" } else { "0" },
        ]),
        HelperTarget::NoDrop(r) => finish(&["target", "none", word_of(&NoDropReason::ALL, *r)]),
    }
}

pub(crate) fn encode_command(c: &HelperCommand) -> io::Result<String> {
    match c {
        HelperCommand::Deliver(p) => finish(&["deliver", &encode_path(p)?]),
        HelperCommand::Reveal(paths) => {
            if paths.is_empty() {
                return Err(bad("reveal needs at least one path"));
            }
            let mut f = vec!["reveal".to_owned()];
            for p in paths {
                f.push(encode_path(p)?);
            }
            finish(&f.iter().map(String::as_str).collect::<Vec<_>>())
        }
        HelperCommand::End => finish(&["end"]),
    }
}

pub(crate) fn encode_result(r: DeliverResult) -> String {
    format!("result\t{}\n", word_of(&DeliverResult::ALL, r))
}

pub(crate) fn encode_revealed(ok: bool) -> String {
    format!("revealed\t{}\n", if ok { "ok" } else { "error" })
}

pub(crate) fn parse_helper_line(line: &str) -> io::Result<HelperLine> {
    let f = fields(line)?;
    match f.as_slice() {
        ["target", "folder", path] => {
            Ok(HelperLine::Target(HelperTarget::Folder(decode_path(path)?)))
        }
        ["target", "app", hwnd, pid, elevated] => Ok(HelperLine::Target(HelperTarget::App {
            hwnd: hwnd.parse().map_err(|_| bad("bad window handle"))?,
            pid: pid.parse().map_err(|_| bad("bad process id"))?,
            elevated: flag(elevated)?,
        })),
        ["target", "none", why] => Ok(HelperLine::Target(HelperTarget::NoDrop(name_of(
            &NoDropReason::ALL,
            why,
        )?))),
        ["result", r] => Ok(HelperLine::Result(name_of(&DeliverResult::ALL, r)?)),
        ["revealed", "ok"] => Ok(HelperLine::Revealed(true)),
        ["revealed", "error"] => Ok(HelperLine::Revealed(false)),
        _ => Err(bad("unknown or malformed helper line")),
    }
}

pub(crate) fn parse_command(line: &str) -> io::Result<HelperCommand> {
    let f = fields(line)?;
    match f.as_slice() {
        ["deliver", path] => Ok(HelperCommand::Deliver(decode_path(path)?)),
        ["reveal", paths @ ..] if !paths.is_empty() => Ok(HelperCommand::Reveal(
            paths
                .iter()
                .map(|p| decode_path(p))
                .collect::<io::Result<_>>()?,
        )),
        ["end"] => Ok(HelperCommand::End),
        _ => Err(bad("unknown or malformed command")),
    }
}

/// `--preview` standard input: count, folder flag, then the name (which may
/// itself contain newlines).
#[cfg(test)]
pub(crate) fn encode_preview(count: u32, folder: bool, name: &str) -> io::Result<String> {
    let text = format!("{count}\n{}\n{name}", u8::from(folder));
    if text.len() > MAX_PREVIEW_BYTES {
        return Err(bad("preview input too long"));
    }
    Ok(text)
}

pub(crate) fn parse_preview(input: &str) -> io::Result<(u32, bool, String)> {
    if input.len() > MAX_PREVIEW_BYTES {
        return Err(bad("preview input too long"));
    }
    let mut parts = input.splitn(3, '\n');
    let count = parts
        .next()
        .and_then(|s| s.parse().ok())
        .ok_or_else(|| bad("bad preview count"))?;
    let folder = flag(parts.next().ok_or_else(|| bad("missing folder flag"))?)?;
    let name = parts.next().ok_or_else(|| bad("missing preview name"))?;
    Ok((count, folder, name.to_owned()))
}

/// Delivery result to the failure reason shown to the user (`None` when
/// delivered). A closed or replaced window counts as a new user action;
/// a timeout or helper error as "the app did not confirm".
pub(crate) fn reason_of(r: DeliverResult) -> Option<Reason> {
    match r {
        DeliverResult::Accepted => None,
        DeliverResult::NotAccepted | DeliverResult::Timeout | DeliverResult::Error => {
            Some(Reason::NotAccepted)
        }
        DeliverResult::InputChanged | DeliverResult::WindowChanged => Some(Reason::InputChanged),
        DeliverResult::MovedAway => Some(Reason::MovedAway),
        DeliverResult::Elevated => Some(Reason::TargetElevated),
    }
}

/// Whether the drop may still go into the app. `None` means deliver.
/// A new click or key beats everything (it also moves the pointer); a
/// changed or closed window beats movement.
pub(crate) fn decide_delivery(
    epoch_changed: bool,
    foreground_changed: bool,
    moved_px: f64,
    same_window: bool,
) -> Option<DeliverResult> {
    if epoch_changed {
        Some(DeliverResult::InputChanged)
    } else if foreground_changed || !same_window {
        Some(DeliverResult::WindowChanged)
    } else if moved_px.is_nan() || moved_px > MOVE_TOLERANCE_PX {
        Some(DeliverResult::MovedAway)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(s: &str) -> PathBuf {
        PathBuf::from(s)
    }

    fn awkward() -> Vec<&'static str> {
        vec![
            r"C:\Users\x\Cache\drops\a",
            "C:\\dir with spaces\\file name.txt",
            "C:\\100% real\\%25 %0A literal.txt",
            "/tmp/line\nbreak/file",
            "/tmp/tab\there/cr\rfile",
            "C:\\\u{4e2d}\u{6587}\\\u{1F600}.txt",
            "C:\\trailing space \\",
            "/p/\u{e9}",
            "/p/e\u{301}",
        ]
    }

    #[test]
    fn targets_round_trip() {
        let mut all = vec![
            HelperTarget::App {
                hwnd: 0x1234_5678,
                pid: 4242,
                elevated: true,
            },
            HelperTarget::App {
                hwnd: -5,
                pid: u32::MAX,
                elevated: false,
            },
        ];
        all.extend(NoDropReason::ALL.map(|(r, _)| HelperTarget::NoDrop(r)));
        all.extend(awkward().into_iter().map(|s| HelperTarget::Folder(p(s))));
        for t in all {
            let line = encode_target(&t).unwrap();
            assert!(line.ends_with('\n'));
            assert_eq!(line.matches('\n').count(), 1, "{line:?}");
            assert_eq!(parse_helper_line(&line).unwrap(), HelperLine::Target(t));
        }
    }

    #[test]
    fn commands_round_trip() {
        let mut all = vec![HelperCommand::End];
        all.extend(awkward().into_iter().map(|s| HelperCommand::Deliver(p(s))));
        all.push(HelperCommand::Reveal(
            awkward().into_iter().map(p).collect(),
        ));
        all.push(HelperCommand::Reveal(vec![p("only")]));
        for c in all {
            let line = encode_command(&c).unwrap();
            assert_eq!(line.matches('\n').count(), 1, "{line:?}");
            assert_eq!(parse_command(&line).unwrap(), c);
        }
    }

    #[test]
    fn results_and_revealed_round_trip() {
        for (r, word) in DeliverResult::ALL {
            let line = encode_result(r);
            assert_eq!(line, format!("result\t{word}\n"));
            assert_eq!(parse_helper_line(&line).unwrap(), HelperLine::Result(r));
        }
        for ok in [true, false] {
            let line = encode_revealed(ok);
            assert_eq!(parse_helper_line(&line).unwrap(), HelperLine::Revealed(ok));
        }
    }

    #[test]
    fn wire_format_matches_the_contract() {
        assert_eq!(
            encode_target(&HelperTarget::Folder(p("C:\\a b"))).unwrap(),
            "target\tfolder\tC:\\a b\n"
        );
        assert_eq!(
            encode_target(&HelperTarget::App {
                hwnd: 10,
                pid: 20,
                elevated: true
            })
            .unwrap(),
            "target\tapp\t10\t20\t1\n"
        );
        assert_eq!(
            encode_target(&HelperTarget::NoDrop(NoDropReason::Taskbar)).unwrap(),
            "target\tnone\ttaskbar\n"
        );
        assert_eq!(
            encode_command(&HelperCommand::Reveal(vec![p("a"), p("b")])).unwrap(),
            "reveal\ta\tb\n"
        );
        assert_eq!(encode_command(&HelperCommand::End).unwrap(), "end\n");
        // Terminator is optional on input; CRLF is tolerated.
        assert_eq!(parse_command("end").unwrap(), HelperCommand::End);
        assert_eq!(parse_command("end\r\n").unwrap(), HelperCommand::End);
    }

    #[test]
    fn unrepresentable_paths_are_errors() {
        assert!(encode_target(&HelperTarget::Folder(p(""))).is_err());
        assert!(encode_target(&HelperTarget::Folder(p("a\0b"))).is_err());
        assert!(encode_command(&HelperCommand::Deliver(p(""))).is_err());
        assert!(encode_command(&HelperCommand::Reveal(vec![])).is_err());
        let huge = "x".repeat(MAX_LINE_BYTES);
        assert!(encode_command(&HelperCommand::Deliver(p(&huge))).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn non_unicode_paths_are_errors() {
        use std::ffi::OsString;
        use std::os::unix::ffi::OsStringExt;
        let path = PathBuf::from(OsString::from_vec(vec![b'a', 0xff, b'b']));
        assert!(encode_command(&HelperCommand::Deliver(path)).is_err());
    }

    #[test]
    fn bad_helper_lines_are_errors() {
        let overlong = format!("target\tfolder\t{}\n", "x".repeat(MAX_LINE_BYTES));
        for line in [
            "",
            "\n",
            "\t",
            "target",
            "target\n",
            "target\tfolder",
            "target\tfolder\t",
            "target\tfolder\ta\textra",
            "target\tapp\t1\t2",
            "target\tapp\t1\t2\t3",
            "target\tapp\t1\t2\ttrue",
            "target\tapp\tx\t2\t0",
            "target\tapp\t1\t-2\t0",
            "target\tapp\t1\t99999999999\t0",
            "target\tapp\t99999999999999999999\t2\t0",
            "target\tnone",
            "target\tnone\tmoon",
            "target\tnone\tTaskbar",
            "target\tmystery\tx",
            "result",
            "result\t",
            "result\tmaybe",
            "result\taccepted\textra",
            "revealed\tyes",
            "revealed\t1",
            "hello world",
            "target\tfolder\ta\nresult\taccepted\n",
            "target\tfolder\ta%zz\n",
            "target\tfolder\ta%\n",
            "target\tfolder\ta%4\n",
            "target\tfolder\ta%41\n",
            "target\tfolder\t\u{0}\n",
            overlong.as_str(),
        ] {
            assert!(parse_helper_line(line).is_err(), "{line:?}");
        }
    }

    #[test]
    fn bad_commands_are_errors() {
        let overlong = format!("deliver\t{}\n", "x".repeat(MAX_LINE_BYTES));
        for line in [
            "",
            "deliver",
            "deliver\t",
            "deliver\ta\tb",
            "reveal",
            "reveal\t",
            "reveal\ta\t",
            "end\textra",
            "END",
            "deliver\ta\nend\n",
            "deliver\ta%\n",
            "result\taccepted",
            overlong.as_str(),
        ] {
            assert!(parse_command(line).is_err(), "{line:?}");
        }
        // A helper line is not a command and vice versa.
        assert!(parse_command(&encode_result(DeliverResult::Accepted)).is_err());
        assert!(parse_helper_line("end\n").is_err());
    }

    #[test]
    fn arbitrary_garbage_never_panics() {
        let mut state = 0x9e37_79b9_7f4a_7c15_u64;
        let alphabet: Vec<char> =
            "target\tfolder app none result reveal deliver end%0A25\n\r\u{4e2d}\u{1F600}\0"
                .chars()
                .collect();
        for _ in 0..3000 {
            let mut s = String::new();
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
            for _ in 0..(state >> 58) {
                state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
                s.push(alphabet[(state >> 33) as usize % alphabet.len()]);
            }
            let _ = parse_helper_line(&s);
            let _ = parse_command(&s);
            let _ = parse_preview(&s);
        }
    }

    #[test]
    fn preview_input_round_trips() {
        for (count, folder, name) in [
            (1, false, "a.txt"),
            (12, true, "my folder"),
            (3, false, "two\nlines"),
            (0, false, ""),
            (5, false, "\u{4e2d}\u{6587} \u{1F600}"),
        ] {
            let text = encode_preview(count, folder, name).unwrap();
            assert_eq!(
                parse_preview(&text).unwrap(),
                (count, folder, name.to_owned())
            );
        }
        assert!(encode_preview(1, false, &"x".repeat(MAX_PREVIEW_BYTES)).is_err());
        for bad in ["", "1", "1\n", "x\n0\nn", "1\n2\nn", "-1\n0\nn", "1\n0"] {
            assert!(parse_preview(bad).is_err(), "{bad:?}");
        }
        assert!(parse_preview(&"1\n0\n".to_owned().repeat(400)).is_err());
    }

    #[test]
    fn delivery_results_map_to_reasons() {
        assert_eq!(reason_of(DeliverResult::Accepted), None);
        assert_eq!(
            reason_of(DeliverResult::NotAccepted),
            Some(Reason::NotAccepted)
        );
        assert_eq!(reason_of(DeliverResult::Timeout), Some(Reason::NotAccepted));
        assert_eq!(reason_of(DeliverResult::Error), Some(Reason::NotAccepted));
        assert_eq!(
            reason_of(DeliverResult::InputChanged),
            Some(Reason::InputChanged)
        );
        assert_eq!(
            reason_of(DeliverResult::WindowChanged),
            Some(Reason::InputChanged)
        );
        assert_eq!(reason_of(DeliverResult::MovedAway), Some(Reason::MovedAway));
        assert_eq!(
            reason_of(DeliverResult::Elevated),
            Some(Reason::TargetElevated)
        );
    }

    #[test]
    fn decide_delivery_covers_every_branch() {
        assert_eq!(MOVE_TOLERANCE_PX, 8.0);
        assert_eq!(decide_delivery(false, false, 0.0, true), None);
        assert_eq!(decide_delivery(false, false, 8.0, true), None);
        assert_eq!(
            decide_delivery(false, false, 8.1, true),
            Some(DeliverResult::MovedAway)
        );
        assert_eq!(
            decide_delivery(false, false, f64::NAN, true),
            Some(DeliverResult::MovedAway)
        );
        assert_eq!(
            decide_delivery(false, false, f64::INFINITY, true),
            Some(DeliverResult::MovedAway)
        );
        assert_eq!(
            decide_delivery(true, false, 0.0, true),
            Some(DeliverResult::InputChanged)
        );
        assert_eq!(
            decide_delivery(false, true, 0.0, true),
            Some(DeliverResult::WindowChanged)
        );
        assert_eq!(
            decide_delivery(false, false, 0.0, false),
            Some(DeliverResult::WindowChanged)
        );
        // Precedence: input beats window beats movement.
        assert_eq!(
            decide_delivery(true, true, 100.0, false),
            Some(DeliverResult::InputChanged)
        );
        assert_eq!(
            decide_delivery(false, true, 100.0, false),
            Some(DeliverResult::WindowChanged)
        );
    }
}
