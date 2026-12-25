//! Best-effort desktop notifications.
//!
//! macOS posts a Notification Center banner through `osascript`. Windows and
//! Linux hand the text to the frontend through a sink (once the service
//! installs one). A message that cannot be shown leaves a fixed line in the
//! log: its text can contain file and computer names.
//!
//! [`test_log`] is the L11 milestone log used by acceptance scripts; it
//! records categories and counts only, never paths or file names.

use std::io::Write as _;
use std::sync::OnceLock;
use std::time::Instant;

use roamkey_i18n::{FluentArgs, Language, translate_in};

#[cfg(not(target_os = "macos"))]
static FRONTEND_SINK: std::sync::Mutex<Option<tokio::sync::mpsc::UnboundedSender<String>>> =
    std::sync::Mutex::new(None);

/// Windows and Linux: route notifications to the frontend (V11). A later
/// call replaces the sink, e.g. after the service restarts.
#[cfg(not(target_os = "macos"))]
pub(crate) fn set_frontend_sink(tx: tokio::sync::mpsc::UnboundedSender<String>) {
    *FRONTEND_SINK.lock().unwrap_or_else(|e| e.into_inner()) = Some(tx);
}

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
    {
        let sent = FRONTEND_SINK
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .as_ref()
            .is_some_and(|tx| tx.send(message.to_owned()).is_ok());
        if !sent {
            log::info!("desktop notice not shown: no frontend connected");
        }
    }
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

/// The first of `keys` with `$name`, or the second one if `peer` is empty.
pub(crate) fn peer_text(
    lang: Language,
    [named, no_name]: [&str; 2],
    peer: &str,
    mut args: FluentArgs,
) -> String {
    let key = if peer.is_empty() {
        no_name
    } else {
        args.set("name", peer.to_owned());
        named
    };
    translate_in(lang, key, Some(&args))
}

/// X07: files were dragged towards a peer without file transfer. Raised by
/// systems that can start a file drag. `peer` may be empty.
#[cfg(any(target_os = "macos", windows, test))]
#[cfg_attr(not(any(target_os = "macos", windows)), allow(dead_code))]
pub(crate) fn peer_unsupported_message(peer: &str) -> String {
    peer_unsupported_in(roamkey_i18n::current_language(), peer)
}

#[cfg(any(target_os = "macos", windows, test))]
fn peer_unsupported_in(lang: Language, peer: &str) -> String {
    let keys = ["notify-peer-unsupported", "notify-peer-unsupported-no-name"];
    peer_text(lang, keys, peer, FluentArgs::new())
}

/// Tell the user that `count` key presses never reached `peer`, which may be
/// empty. Says how many, never which.
pub(crate) fn keys_undelivered(count: u64, peer: &str) {
    if count == 0 {
        return;
    }
    test_log(&TestRecord::KeysUndelivered { count });
    notify(&keys_undelivered_in(
        roamkey_i18n::current_language(),
        count,
        peer,
    ));
}

fn keys_undelivered_in(lang: Language, count: u64, peer: &str) -> String {
    let keys = ["notify-keys-undelivered", "notify-keys-undelivered-no-name"];
    let mut args = FluentArgs::new();
    args.set("count", count);
    peer_text(lang, keys, peer, args)
}

/// Tell the user that `version` is available: here, or on `host`, the
/// computer to update from, whose name may be empty.
pub(crate) fn update_available(version: &str, host: Option<&str>) {
    let lang = roamkey_i18n::current_language();
    notify(&update_available_in(lang, version, host));
}

fn update_available_in(lang: Language, version: &str, host: Option<&str>) -> String {
    let keys = ["update-notify-on-host", "update-notify-available"];
    let mut args = FluentArgs::new();
    args.set("version", version.to_owned());
    peer_text(lang, keys, host.unwrap_or_default(), args)
}

/// One L11 milestone (contracts 7.3). Fields hold categories and counts
/// only: never a path, file name or peer name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum TestRecord {
    #[cfg_attr(not(any(target_os = "macos", windows)), allow(dead_code))]
    PreviewShown {
        count: u32,
    },
    #[cfg_attr(not(any(target_os = "macos", windows)), allow(dead_code))]
    PreviewHidden,
    #[cfg_attr(not(any(target_os = "macos", windows)), allow(dead_code))]
    DropTarget {
        kind: &'static str,
    },
    Delivered {
        count: usize,
        renamed: u32,
        skipped_links: u32,
    },
    Failed {
        kind: &'static str,
        reason: Option<&'static str>,
    },
    /// `count` for `links_skipped`/`links_not_sent`; `listed` and `more`
    /// for `renamed`. `lang` is the code of the language the text is in.
    Notice {
        kind: &'static str,
        count: Option<u32>,
        listed: Option<u32>,
        more: Option<u32>,
        lang: &'static str,
    },
    PasteReplayed,
    Receiving,
    /// Where macOS puts pasted files.
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    PasteTarget {
        kind: &'static str,
    },
    /// By the user, in the transfer window.
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    Cancelled,
    /// Key presses that did not reach the controlled computer.
    KeysUndelivered {
        count: u64,
    },
}

impl TestRecord {
    fn to_json(&self, t_ms: u128) -> serde_json::Value {
        use serde_json::json;
        let mut v = match self {
            Self::PreviewShown { count } => json!({"kind": "preview_shown", "count": count}),
            Self::PreviewHidden => json!({"kind": "preview_hidden"}),
            Self::DropTarget { kind } => json!({"kind": "drop_target", "target": kind}),
            Self::Delivered {
                count,
                renamed,
                skipped_links,
            } => json!({
                "kind": "delivered",
                "count": count,
                "renamed": renamed,
                "skipped_links": skipped_links,
            }),
            Self::Failed { kind, reason } => {
                let mut v = json!({"kind": "failed", "failure": kind});
                if let Some(reason) = reason {
                    v["reason"] = json!(reason);
                }
                v
            }
            Self::Notice {
                kind,
                count,
                listed,
                more,
                lang,
            } => {
                let mut v = json!({"kind": "notice", "notice": kind, "lang": lang});
                for (key, value) in [("count", count), ("listed", listed), ("more", more)] {
                    if let Some(n) = value {
                        v[key] = json!(n);
                    }
                }
                v
            }
            Self::PasteReplayed => json!({"kind": "paste_replayed"}),
            Self::Receiving => json!({"kind": "receiving"}),
            Self::PasteTarget { kind } => json!({"kind": "paste_target", "target": kind}),
            Self::Cancelled => json!({"kind": "cancelled"}),
            Self::KeysUndelivered { count } => {
                json!({"kind": "keys_undelivered", "count": count})
            }
        };
        v["t_ms"] = serde_json::json!(t_ms);
        v
    }
}

/// L11: append `record` to the file named by `ROAMKEY_TEST_FILE_LOG`, if
/// set. Failures are logged at debug level and otherwise ignored.
pub(crate) fn test_log(record: &TestRecord) {
    static START: OnceLock<Instant> = OnceLock::new();
    let Some(path) = std::env::var_os("ROAMKEY_TEST_FILE_LOG").filter(|p| !p.is_empty()) else {
        return;
    };
    let t_ms = START.get_or_init(Instant::now).elapsed().as_millis();
    let line = format!("{}\n", record.to_json(t_ms));
    let result = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .and_then(|mut f| f.write_all(line.as_bytes()));
    if let Err(e) = result {
        log::debug!("test log write failed: {e}");
    }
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
            peer_unsupported_in(Language::En, "win-pc"),
            "“win-pc” doesn't support file transfer yet. Keyboard, mouse and text clipboard keep working."
        );
        assert_eq!(
            peer_unsupported_in(Language::En, ""),
            "The other computer doesn't support file transfer yet. Keyboard, mouse and text clipboard keep working."
        );
        for lang in Language::ALL {
            assert!(peer_unsupported_in(lang, "win-pc").contains("win-pc"));
            let nameless = peer_unsupported_in(lang, "");
            assert!(!nameless.contains(['{', '\u{201c}']), "{nameless}");
        }
    }

    #[test]
    fn a_new_version_is_named_with_the_computer_to_update_from() {
        for lang in Language::ALL {
            let here = update_available_in(lang, "0.21.0", None);
            assert!(here.contains("0.21.0"), "{lang:?}: {here}");
            let there = update_available_in(lang, "0.21.0", Some("studio"));
            assert!(there.contains("0.21.0"), "{lang:?}: {there}");
            assert!(there.contains("studio"), "{lang:?}: {there}");
        }
    }

    #[test]
    fn undelivered_keys_are_counted_and_the_computer_is_named() {
        assert_eq!(
            keys_undelivered_in(Language::En, 1, "win-pc"),
            "1 key press didn't reach “win-pc”. Check what you typed there."
        );
        assert_eq!(
            keys_undelivered_in(Language::En, 12, ""),
            "12 key presses didn't reach the other computer. Check what you typed there."
        );
        for lang in Language::ALL {
            let named = keys_undelivered_in(lang, 7, "win-pc");
            assert!(named.contains("win-pc") && !named.contains('{'), "{named}");
            let nameless = keys_undelivered_in(lang, 7, "");
            assert!(!nameless.contains('{'), "{nameless}");
        }
        assert_eq!(
            shape(TestRecord::KeysUndelivered { count: 7 }),
            serde_json::json!({"kind": "keys_undelivered", "count": 7, "t_ms": 7})
        );
    }

    fn shape(r: TestRecord) -> serde_json::Value {
        r.to_json(7)
    }

    #[test]
    fn l11_records_have_the_documented_shape() {
        use serde_json::json;
        assert_eq!(
            shape(TestRecord::PreviewShown { count: 3 }),
            json!({"kind": "preview_shown", "count": 3, "t_ms": 7})
        );
        assert_eq!(
            shape(TestRecord::PreviewHidden),
            json!({"kind": "preview_hidden", "t_ms": 7})
        );
        assert_eq!(
            shape(TestRecord::DropTarget { kind: "test_dir" }),
            json!({"kind": "drop_target", "target": "test_dir", "t_ms": 7})
        );
        assert_eq!(
            shape(TestRecord::Delivered {
                count: 2,
                renamed: 1,
                skipped_links: 0
            }),
            json!({"kind": "delivered", "count": 2, "renamed": 1, "skipped_links": 0, "t_ms": 7})
        );
        assert_eq!(
            shape(TestRecord::Failed {
                kind: "other",
                reason: Some("contains_link")
            }),
            json!({"kind": "failed", "failure": "other", "reason": "contains_link", "t_ms": 7})
        );
        assert_eq!(
            shape(TestRecord::Failed {
                kind: "no_space",
                reason: None
            }),
            json!({"kind": "failed", "failure": "no_space", "t_ms": 7})
        );
        assert_eq!(
            shape(TestRecord::PasteReplayed),
            json!({"kind": "paste_replayed", "t_ms": 7})
        );
        assert_eq!(
            shape(TestRecord::Receiving),
            json!({"kind": "receiving", "t_ms": 7})
        );
        assert_eq!(
            shape(TestRecord::PasteTarget { kind: "finder" }),
            json!({"kind": "paste_target", "target": "finder", "t_ms": 7})
        );
        assert_eq!(
            shape(TestRecord::Cancelled),
            json!({"kind": "cancelled", "t_ms": 7})
        );
    }

    #[test]
    fn l11_notice_fields_depend_on_the_notice() {
        use serde_json::json;
        let plain = |kind| TestRecord::Notice {
            kind,
            count: None,
            listed: None,
            more: None,
            lang: "zh-Hans",
        };
        assert_eq!(
            shape(plain("paste_ready")),
            json!({"kind": "notice", "notice": "paste_ready", "lang": "zh-Hans", "t_ms": 7})
        );
        assert_eq!(
            shape(TestRecord::Notice {
                kind: "links_skipped",
                count: Some(4),
                listed: None,
                more: None,
                lang: "en"
            }),
            json!({"kind": "notice", "notice": "links_skipped", "count": 4, "lang": "en", "t_ms": 7})
        );
        assert_eq!(
            shape(TestRecord::Notice {
                kind: "renamed",
                count: None,
                listed: Some(5),
                more: Some(0),
                lang: "ar"
            }),
            json!({"kind": "notice", "notice": "renamed", "listed": 5, "more": 0, "lang": "ar", "t_ms": 7})
        );
    }

    #[test]
    fn l11_lines_are_single_line_json_appended_to_the_file() {
        // Only this test touches the variable, so setting it is safe.
        let dir = std::env::temp_dir().join(format!("roamkey-l11-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("l11.jsonl");
        let _ = std::fs::remove_file(&file);
        std::env::set_var("ROAMKEY_TEST_FILE_LOG", &file);
        test_log(&TestRecord::PreviewHidden);
        test_log(&TestRecord::Receiving);
        std::env::remove_var("ROAMKEY_TEST_FILE_LOG");
        test_log(&TestRecord::PasteReplayed);
        let text = std::fs::read_to_string(&file).unwrap();
        let kinds: Vec<String> = text
            .lines()
            .map(|l| {
                let v: serde_json::Value = serde_json::from_str(l).unwrap();
                assert!(v["t_ms"].is_u64());
                v["kind"].as_str().unwrap().to_owned()
            })
            .collect();
        assert_eq!(kinds, ["preview_hidden", "receiving"]);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
