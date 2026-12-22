//! Translatable UI text, backed by Fluent.
//!
//! Both language files are embedded with `include_str!`, so nothing has to be
//! registered in the gresource manifest or shipped next to the binary.
//!
//! ```text
//! tr!("home-make-host");
//! tr!("home-found-count", n = 3);
//! tr!("stranger-host-prompt", name = "Office PC");
//! ```
//!
//! Only English and Simplified Chinese exist for now; every other system
//! language falls back to English. Command line output and logs do not use
//! this module.

use std::{
    cell::OnceCell,
    sync::{OnceLock, RwLock},
};

use fluent_bundle::{FluentArgs, FluentBundle, FluentResource};
use unic_langid::LanguageIdentifier;

const EN_FTL: &str = include_str!("../resources/i18n/en.ftl");
const ZH_CN_FTL: &str = include_str!("../resources/i18n/zh-CN.ftl");

/// Languages that have a translation file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language {
    En,
    ZhCn,
}

impl Language {
    fn ftl(self) -> &'static str {
        match self {
            Language::En => EN_FTL,
            Language::ZhCn => ZH_CN_FTL,
        }
    }

    fn tag(self) -> &'static str {
        match self {
            Language::En => "en",
            Language::ZhCn => "zh-CN",
        }
    }
}

/// Pure mapping from a system language string to the text file to use.
///
/// Accepts BCP 47 (`zh-Hans-CN`) as well as POSIX style (`zh_CN.UTF-8`).
/// Simplified Chinese in any spelling selects Chinese; Traditional Chinese
/// (script `Hant`, or region TW/HK/MO without a script), other languages,
/// empty and unparsable input select English.
pub fn pick_language(system_locale: &str) -> Language {
    // Strip POSIX encoding / modifier suffixes: "zh_CN.UTF-8", "zh_CN@foo".
    let base = system_locale
        .split(['.', '@'])
        .next()
        .unwrap_or("")
        .trim()
        .replace('_', "-");
    let Ok(id) = base.parse::<LanguageIdentifier>() else {
        return Language::En;
    };
    if id.language.as_str() != "zh" {
        return Language::En;
    }
    match (id.script.as_ref().map(|s| s.as_str()), id.region.as_ref()) {
        (Some("Hant"), _) => Language::En,
        (None, Some(region)) if matches!(region.as_str(), "TW" | "HK" | "MO") => Language::En,
        _ => Language::ZhCn,
    }
}

/// Language chosen from the system settings, detected once.
fn system_language() -> Language {
    static DETECTED: OnceLock<Language> = OnceLock::new();
    *DETECTED.get_or_init(|| {
        let lang = sys_locale::get_locales()
            .next()
            .map(|l| pick_language(&l))
            .unwrap_or(Language::En);
        log::debug!("ui language: {}", lang.tag());
        lang
    })
}

static OVERRIDE: RwLock<Option<Language>> = RwLock::new(None);

/// Language currently used by [`tr!`].
pub fn current_language() -> Language {
    let forced = OVERRIDE.read().ok().and_then(|g| *g);
    forced.unwrap_or_else(system_language)
}

/// Force the UI language, for tests and the screenshot tool only.
///
/// `tag` is interpreted like a system language (`"zh-CN"`, `"en"`, ...).
/// Process-global: unit tests that run in parallel should use
/// [`translate_in`] instead.
pub fn set_language_for_tests(tag: &str) {
    if let Ok(mut guard) = OVERRIDE.write() {
        *guard = Some(pick_language(tag));
    }
}

fn build_bundle(lang: Language) -> FluentBundle<FluentResource> {
    let id: LanguageIdentifier = lang.tag().parse().expect("static language tag");
    let mut bundle = FluentBundle::new(vec![id]);
    // No U+2068 / U+2069 around variables: the UI does not need them.
    bundle.set_use_isolating(false);
    match FluentResource::try_new(lang.ftl().to_owned()) {
        Ok(res) => {
            if let Err(errors) = bundle.add_resource(res) {
                log::warn!("i18n {}: duplicate messages: {errors:?}", lang.tag());
            }
        }
        Err((res, errors)) => {
            log::warn!("i18n {}: syntax errors: {errors:?}", lang.tag());
            let _ = bundle.add_resource(res);
        }
    }
    bundle
}

thread_local! {
    // `FluentBundle` is not `Sync`, so each thread keeps its own copy.
    static BUNDLES: [OnceCell<FluentBundle<FluentResource>>; 2] =
        const { [OnceCell::new(), OnceCell::new()] };
}

fn format_in(lang: Language, key: &str, args: Option<&FluentArgs>) -> Option<String> {
    BUNDLES.with(|cells| {
        let idx = match lang {
            Language::En => 0,
            Language::ZhCn => 1,
        };
        let bundle = cells[idx].get_or_init(|| build_bundle(lang));
        let pattern = bundle.get_message(key)?.value()?;
        let mut errors = vec![];
        let text = bundle.format_pattern(pattern, args, &mut errors);
        if !errors.is_empty() {
            log::warn!("i18n {} '{key}': {errors:?}", lang.tag());
        }
        Some(text.into_owned())
    })
}

/// Look up `key` in `lang`, falling back to English, then to the key itself.
pub fn translate_in(lang: Language, key: &str, args: Option<&FluentArgs>) -> String {
    if let Some(text) = format_in(lang, key, args) {
        return text;
    }
    if lang != Language::En {
        if let Some(text) = format_in(Language::En, key, args) {
            return text;
        }
    }
    log::warn!("i18n: missing key '{key}'");
    key.to_owned()
}

/// Look up `key` in the current language. Prefer the [`tr!`] macro.
pub fn translate(key: &str, args: Option<&FluentArgs>) -> String {
    translate_in(current_language(), key, args)
}

/// `tr!("key")` or `tr!("key", name = value, n = 3)`: localized text.
macro_rules! tr {
    ($key:expr) => {
        $crate::i18n::translate($key, None)
    };
    ($key:expr, $($name:ident = $value:expr),+ $(,)?) => {{
        let mut args = ::fluent_bundle::FluentArgs::new();
        $( args.set(stringify!($name), $value); )+
        $crate::i18n::translate($key, Some(&args))
    }};
}
pub(crate) use tr;

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    fn keys_of(ftl: &str) -> BTreeSet<String> {
        ftl.lines()
            .filter(|l| l.starts_with(|c: char| c.is_ascii_lowercase()))
            .filter_map(|l| l.split_once('=').map(|(k, _)| k.trim().to_owned()))
            .collect()
    }

    fn t(lang: Language, key: &str) -> String {
        translate_in(lang, key, None)
    }

    fn t_with(lang: Language, key: &str, set: impl FnOnce(&mut FluentArgs)) -> String {
        let mut args = FluentArgs::new();
        set(&mut args);
        translate_in(lang, key, Some(&args))
    }

    #[test]
    fn both_files_have_identical_key_sets() {
        let en = keys_of(EN_FTL);
        let zh = keys_of(ZH_CN_FTL);
        let only_en: Vec<_> = en.difference(&zh).collect();
        let only_zh: Vec<_> = zh.difference(&en).collect();
        assert!(
            only_en.is_empty() && only_zh.is_empty(),
            "keys only in en.ftl: {only_en:?}; keys only in zh-CN.ftl: {only_zh:?}"
        );
        assert!(!en.is_empty());
    }

    #[test]
    fn files_parse_without_errors() {
        for lang in [Language::En, Language::ZhCn] {
            assert!(
                FluentResource::try_new(lang.ftl().to_owned()).is_ok(),
                "{} has syntax errors",
                lang.tag()
            );
        }
    }

    /// (key, English, Chinese) for every line of contracts/interfaces.md section 7
    /// that has no variables.
    const PLAIN: &[(&str, &str, &str)] = &[
        ("home-make-host", "Make This the Host", "设为主控端"),
        (
            "home-hint",
            "The host is the computer with the keyboard and mouse",
            "主控端连接键盘和鼠标",
        ),
        (
            "home-status-waiting",
            "Waiting for a host…",
            "正在等待主控端…",
        ),
        (
            "home-no-network",
            "Not connected to a network",
            "未连接网络",
        ),
        (
            "home-discovering",
            "Looking for nearby computers…",
            "正在寻找附近的电脑…",
        ),
        (
            "home-none-new",
            "No new computers nearby",
            "附近没有新的电脑了",
        ),
        (
            "home-troubleshoot-title",
            "No other computers found",
            "没有找到其他电脑",
        ),
        (
            "home-troubleshoot-1",
            "Make sure they are on the same network as this computer",
            "确认它们和这台电脑在同一个网络",
        ),
        (
            "home-troubleshoot-2",
            "Make sure RoamKey is open on them",
            "确认它们已经打开漫键",
        ),
        (
            "home-troubleshoot-3",
            "You can also add one by IP address",
            "也可以按 IP 手动添加",
        ),
        ("home-discover-button", "Discover", "发现"),
        ("host-stop", "Stop Being the Host", "退出主控端"),
        ("host-badge", "Host", "主控端"),
        ("host-details", "Details…", "详情…"),
        (
            "controlled-status",
            "Connected to the host",
            "已连接到主控端",
        ),
        (
            "controlled-hint",
            "Keyboard, mouse, clipboard and files are shared",
            "可共享键鼠、剪贴板和文件",
        ),
        (
            "controlled-host-offline",
            "The host is offline",
            "主控端已离线",
        ),
        ("controlled-disconnect", "Disconnect", "断开"),
        (
            "choose-host-prompt",
            "There are several hosts nearby. Choose one",
            "附近有多台主控端，请选择一台",
        ),
        ("choose-join", "Join", "加入"),
        ("stranger-host-decline", "Don't Join", "不加入"),
        ("settings-open", "Settings", "设置"),
        (
            "settings-ask-before-join",
            "Ask before joining a host",
            "加入前需要我确认",
        ),
        (
            "settings-ask-before-join-hint",
            "When on, this computer asks you before a host can control it",
            "开启后，主控端要控制这台电脑时会先在这里询问",
        ),
        // specs/003-screen-arrangement/contracts/interfaces.md section 10.
        (
            "arrange-hint",
            "Drag the computers to match how they sit on your desk",
            "拖动电脑，摆成和桌面上一样的位置",
        ),
        ("arrange-step-left", "Move Left", "左移一格"),
        ("arrange-step-right", "Move Right", "右移一格"),
        ("arrange-step-up", "Move Up", "上移一格"),
        ("arrange-step-down", "Move Down", "下移一格"),
        ("arrange-identify", "Identify", "识别"),
        ("arrange-remove", "Remove", "移除"),
        (
            "arrange-no-room",
            "There's no room on that side",
            "这边没有可以放的位置",
        ),
        ("arrange-fit", "Fit to Window", "适合窗口"),
        (
            "arrange-remove-explain",
            "It goes back to its home screen. After you click Discover, it shows up again and you can click Allow to add it back.",
            "它会回到首屏。下次点“发现”后它会再次出现，点“允许”就能加回来。",
        ),
        ("arrange-remove-cancel", "Cancel", "取消"),
        (
            "device-unreachable",
            "A computer on the way is offline, so this one can't be reached right now",
            "要经过的电脑离线，暂时到不了",
        ),
        (
            "takeover-button",
            "Make This the Host Instead",
            "改由这台电脑做主控端",
        ),
        ("takeover-in-progress", "Taking over…", "正在接管…"),
        (
            "takeover-failed-no-answer",
            "Couldn't take over: the host didn't answer",
            "接管失败：主控端没有回应",
        ),
        (
            "takeover-failed-denied",
            "Couldn't take over: the host declined",
            "接管失败：主控端拒绝了",
        ),
        (
            "takeover-host-offline",
            "The host is offline. Disconnect first, then make this the host",
            "主控端不在线。可以先断开，再设为主控端",
        ),
        (
            "takeover-host-too-old",
            "The host runs an older version of RoamKey that can't hand over",
            "主控端的漫键版本较旧，不支持接管",
        ),
        (
            "takeover-busy",
            "The host is handing over to another computer",
            "主控端正在移交给另一台电脑",
        ),
        // Added with the main window.
        ("app-title", "RoamKey", "漫键"),
        ("device-status-connected", "Connected", "已连接"),
        ("device-status-connecting", "Connecting…", "连接中…"),
        ("device-status-offline", "Offline", "离线"),
        ("device-status-disconnected", "Disconnected", "已断开"),
        (
            "device-status-waiting-confirm",
            "Waiting for them to accept",
            "等待对方确认",
        ),
        (
            "controlled-connecting",
            "Waiting for the host to connect",
            "等待主控端连接",
        ),
        (
            "device-status-waiting-approval",
            "Waiting for you to allow it",
            "等待你允许",
        ),
        ("host-approval-title", "New computers found", "发现了新电脑"),
        (
            "host-approval-explain",
            "Once allowed, it receives your keyboard and mouse input and shares the clipboard and files with this computer. Only allow computers you recognize.",
            "允许后，它可以接收你的键盘和鼠标操作，并与这台电脑互通剪贴板和文件。只允许你认得的电脑。",
        ),
        ("host-approval-allow", "Allow", "允许"),
        ("host-approval-ignore", "Ignore", "忽略"),
        ("os-macos", "macOS", "macOS"),
        ("os-windows", "Windows", "Windows"),
        ("os-linux", "Linux", "Linux"),
    ];

    #[test]
    fn plain_texts_match_the_contract() {
        for (key, en, zh) in PLAIN {
            assert_eq!(&t(Language::En, key), en, "en {key}");
            assert_eq!(&t(Language::ZhCn, key), zh, "zh-CN {key}");
        }
    }

    #[test]
    fn every_key_is_covered_by_the_tests() {
        let covered: BTreeSet<String> = PLAIN
            .iter()
            .map(|(k, _, _)| (*k).to_owned())
            .chain(
                [
                    "home-found-count",
                    "home-found-awaiting",
                    "home-found-some-awaiting",
                    "controlled-approve-hint",
                    "host-connected-count",
                    "host-name-disambiguated",
                    "stranger-host-prompt",
                    "reconnect-host",
                    "arrange-remove-title",
                    "follow-host-prompt",
                    "tile-label",
                    "tile-label-host",
                    "tile-position-right",
                    "tile-position-left",
                    "tile-position-below",
                    "tile-position-above",
                    "tile-position-right-below",
                    "tile-position-right-above",
                    "tile-position-left-below",
                    "tile-position-left-above",
                ]
                .map(String::from),
            )
            .collect();
        assert_eq!(keys_of(EN_FTL), covered);
    }

    #[test]
    fn found_count_pluralizes_in_english() {
        let f = |n: i32| t_with(Language::En, "home-found-count", |a| a.set("n", n));
        assert_eq!(f(1), "Found 1 computer");
        assert_eq!(f(2), "Found 2 computers");
        assert_eq!(f(0), "Found 0 computers");
        let zh = t_with(Language::ZhCn, "home-found-count", |a| a.set("n", 3));
        assert_eq!(zh, "找到 3 台电脑");
    }

    #[test]
    fn awaiting_messages_pluralize_and_substitute() {
        let one = |n: i32| t_with(Language::En, "home-found-awaiting", |a| a.set("n", n));
        assert_eq!(one(1), "Found 1 new computer waiting for you to allow it");
        assert_eq!(
            one(2),
            "Found 2 new computers waiting for you to allow them"
        );
        let some = |m: i32| {
            t_with(Language::En, "home-found-some-awaiting", |a| {
                a.set("n", 2);
                a.set("m", m)
            })
        };
        assert_eq!(
            some(1),
            "Found 2 new computers, 1 waiting for you to allow it"
        );
        assert_eq!(
            some(2),
            "Found 2 new computers, 2 waiting for you to allow them"
        );
        assert_eq!(
            t_with(Language::ZhCn, "home-found-awaiting", |a| a.set("n", 2)),
            "找到 2 台新电脑，等待你允许"
        );
        assert_eq!(
            t_with(Language::ZhCn, "home-found-some-awaiting", |a| {
                a.set("n", 2);
                a.set("m", 1)
            }),
            "找到 2 台新电脑，其中 1 台等待你允许"
        );
        assert_eq!(
            t_with(Language::ZhCn, "controlled-approve-hint", |a| a
                .set("name", "sample-host")),
            "如果“sample-host”上出现了提示，请点“允许”"
        );
    }

    #[test]
    fn connected_count_and_names_are_substituted() {
        assert_eq!(
            t_with(Language::En, "host-connected-count", |a| a.set("n", 2)),
            "2 connected"
        );
        assert_eq!(
            t_with(Language::ZhCn, "host-connected-count", |a| a.set("n", 2)),
            "已连接 2 台"
        );
        assert_eq!(
            t_with(Language::En, "stranger-host-prompt", |a| a
                .set("name", "Mac mini")),
            "“Mac mini” wants to control this computer. Join it instead?"
        );
        assert_eq!(
            t_with(Language::ZhCn, "stranger-host-prompt", |a| a
                .set("name", "Mac mini")),
            "“Mac mini”想控制这台电脑。要改为加入它吗？"
        );
        assert_eq!(
            t_with(Language::En, "reconnect-host", |a| a
                .set("name", "Mac mini")),
            "Reconnect to “Mac mini”"
        );
        assert_eq!(
            t_with(Language::ZhCn, "reconnect-host", |a| a
                .set("name", "Mac mini")),
            "重新连接到“Mac mini”"
        );
        let dis = |lang| {
            t_with(lang, "host-name-disambiguated", |a| {
                a.set("name", "办公室的电脑");
                a.set("suffix", ".23");
            })
        };
        assert_eq!(dis(Language::ZhCn), "办公室的电脑（.23）");
        assert_eq!(dis(Language::En), "办公室的电脑 (.23)");
    }

    #[test]
    fn arrangement_texts_substitute() {
        let named = |lang, key| {
            t_with(lang, key, |a| {
                a.set("name", "right");
                a.set("position", "POS");
                a.set("status", "S");
            })
        };
        for (key, en, zh) in [
            ("arrange-remove-title", "Remove “right”?", "移除“right”？"),
            (
                "follow-host-prompt",
                "The host has handed over to “right”. Join it?",
                "原主控端已交给“right”。要加入它吗？",
            ),
            ("tile-label", "right, POS, S", "right，在主控端POS，S"),
            ("tile-label-host", "right, Host", "right，主控端"),
        ] {
            assert_eq!(named(Language::En, key), en);
            assert_eq!(named(Language::ZhCn, key), zh);
        }
        for (key, en, zh) in [
            ("right-below", "2 right and 1 down", "右侧 2 格、下方 1 格"),
            ("right-above", "2 right and 1 up", "右侧 2 格、上方 1 格"),
            ("left-below", "2 left and 1 down", "左侧 2 格、下方 1 格"),
            ("left-above", "2 left and 1 up", "左侧 2 格、上方 1 格"),
        ] {
            let text = |lang| {
                t_with(lang, &format!("tile-position-{key}"), |a| {
                    a.set("n", 2);
                    a.set("m", 1);
                })
            };
            assert_eq!(text(Language::En), format!("{en} from the host"));
            assert_eq!(text(Language::ZhCn), zh);
        }
        for dir in ["right", "left", "below", "above"] {
            let key = format!("tile-position-{dir}");
            for lang in [Language::En, Language::ZhCn] {
                let one = t_with(lang, &key, |a| a.set("n", 1));
                let two = t_with(lang, &key, |a| a.set("n", 2));
                assert!(
                    two.contains('2') && one != two && one != key,
                    "{one} / {two}"
                );
            }
        }
    }

    #[test]
    fn no_isolation_marks_in_output() {
        for lang in [Language::En, Language::ZhCn] {
            for (key, name) in [
                ("stranger-host-prompt", "x"),
                ("reconnect-host", "x"),
                ("host-name-disambiguated", "x"),
            ] {
                let s = t_with(lang, key, |a| {
                    a.set("name", name);
                    a.set("suffix", ".1");
                });
                assert!(
                    !s.contains('\u{2068}') && !s.contains('\u{2069}'),
                    "{key}: {s:?}"
                );
            }
            let s = t_with(lang, "home-found-count", |a| a.set("n", 5));
            assert!(!s.contains('\u{2068}') && !s.contains('\u{2069}'));
        }
    }

    #[test]
    fn simplified_chinese_spellings_pick_chinese() {
        for s in [
            "zh-CN",
            "zh-Hans",
            "zh-Hans-CN",
            "zh_CN.UTF-8",
            "zh_CN",
            "zh",
            "zh-SG",
            "zh-hans-hk",
            "zh_CN@foo",
        ] {
            assert_eq!(pick_language(s), Language::ZhCn, "{s}");
        }
    }

    #[test]
    fn other_languages_pick_english() {
        for s in [
            "en-US",
            "en",
            "fr-FR",
            "ja_JP.UTF-8",
            "",
            "   ",
            "C",
            "POSIX",
            "!!!garbage!!!",
            "zh-TW",
            "zh-Hant",
            "zh-Hant-HK",
            "zh_HK.UTF-8",
        ] {
            assert_eq!(pick_language(s), Language::En, "{s:?}");
        }
    }

    #[test]
    fn missing_key_returns_the_key() {
        assert_eq!(t(Language::En, "no-such-key"), "no-such-key");
        assert_eq!(t(Language::ZhCn, "no-such-key"), "no-such-key");
        assert_eq!(tr!("no-such-key"), "no-such-key");
    }

    #[test]
    fn tr_macro_accepts_named_variables() {
        // Language-neutral check: the macro compiles with several forms and
        // substitutes the values whichever language is active.
        let s = tr!("host-connected-count", n = 3);
        assert!(s.contains('3'), "{s}");
        let s = tr!("reconnect-host", name = String::from("Mac"),);
        assert!(s.contains("Mac"), "{s}");
    }
}
