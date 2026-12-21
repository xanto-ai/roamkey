//! Best-effort desktop notifications.
//!
//! macOS posts a Notification Center banner through `osascript`; other
//! systems only log the message for now.

/// Show `message` as a desktop notification titled "RoamKey". Never
/// blocks and never fails: problems are logged at debug level.
pub(crate) fn notify(message: &str) {
    #[cfg(target_os = "macos")]
    {
        if let Err(e) = std::process::Command::new("osascript")
            .args(osascript_args(message))
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
        {
            log::debug!("notification failed: {e}");
        }
    }
    #[cfg(not(target_os = "macos"))]
    log::info!("{message}");
}

/// Arguments for `osascript`. The script text is constant; the message
/// (which may contain peer names or file names) is handed over as a
/// run-handler argument after `--`, so it is never parsed as AppleScript
/// and needs no escaping.
#[cfg(any(target_os = "macos", test))]
fn osascript_args(message: &str) -> [&str; 8] {
    [
        "-e",
        "on run argv",
        "-e",
        "display notification (item 1 of argv) with title \"RoamKey\"",
        "-e",
        "end run",
        "--",
        message,
    ]
}

/// X07: files were dragged towards a peer without file transfer. Only
/// macOS can start a file drag, so only it raises this notice.
#[cfg(any(target_os = "macos", test))]
pub(crate) fn peer_unsupported_message(peer: &str) -> String {
    format!(
        "\u{201c}{peer}\u{201d} doesn't support file transfer yet. Keyboard, mouse and text clipboard keep working."
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn message_is_passed_as_data_not_script() {
        let hostile = "x\" with title \"y\"\n(do shell script \"touch /tmp/pwned\") -e \\";
        let args = osascript_args(hostile);
        // The script lines never contain the message ...
        let script: Vec<&str> = args[..6].to_vec();
        assert_eq!(
            script,
            [
                "-e",
                "on run argv",
                "-e",
                "display notification (item 1 of argv) with title \"RoamKey\"",
                "-e",
                "end run",
            ]
        );
        // ... which is the single argument after the option terminator,
        // byte for byte, so osascript can't read it as an option either.
        assert_eq!(args[6], "--");
        assert_eq!(args[7], hostile);
    }

    #[test]
    fn peer_unsupported_message_matches_x07() {
        assert_eq!(
            peer_unsupported_message("win-pc"),
            "“win-pc” doesn't support file transfer yet. Keyboard, mouse and text clipboard keep working."
        );
    }
}
