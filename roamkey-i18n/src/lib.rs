//! Translatable UI text in 18 languages, backed by Fluent.
//!
//! Shared by the GTK frontend and the daemon (system notifications). The
//! language files under `locales/` are embedded in the binary.
//!
//! ```
//! use roamkey_i18n::tr;
//! tr!("home-make-host");
//! tr!("home-found-count", n = 3);
//! tr!("stranger-host-prompt", name = "Office PC");
//! ```
//!
//! The current language is process-wide and may be read and changed from any
//! thread; the next [`tr!`] on every thread uses the new one. Command line
//! output and logs do not use this crate.

#[cfg(test)]
mod checks;

use std::{
    cell::OnceCell,
    sync::{OnceLock, PoisonError, RwLock},
};

pub use fluent_bundle::FluentArgs;
use fluent_bundle::{FluentBundle, FluentError, FluentResource};
use unic_langid::LanguageIdentifier;

/// Names of the files every language has, without `.ftl`.
#[cfg(test)]
const AREAS: [&str; AREA_COUNT] = [
    "main", "settings", "peers", "dialogs", "shell", "notify", "update",
];
const AREA_COUNT: usize = 7;

struct Info {
    tag: &'static str,
    autonym: &'static str,
    english_name: &'static str,
    /// File contents, in the order of `AREAS`.
    sources: [&'static str; AREA_COUNT],
}

macro_rules! languages {
    ($($variant:ident $tag:literal $autonym:literal $english:literal;)+) => {
        /// A language the user interface is available in.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub enum Language { $($variant),+ }

        const LANGUAGES: &[Language] = &[$(Language::$variant),+];

        /// Indexed by `Language as usize`.
        static INFO: [Info; LANGUAGES.len()] = [$(Info {
            tag: $tag,
            autonym: $autonym,
            english_name: $english,
            sources: [
                include_str!(concat!("../locales/", $tag, "/main.ftl")),
                include_str!(concat!("../locales/", $tag, "/settings.ftl")),
                include_str!(concat!("../locales/", $tag, "/peers.ftl")),
                include_str!(concat!("../locales/", $tag, "/dialogs.ftl")),
                include_str!(concat!("../locales/", $tag, "/shell.ftl")),
                include_str!(concat!("../locales/", $tag, "/notify.ftl")),
                include_str!(concat!("../locales/", $tag, "/update.ftl")),
            ],
        }),+];
    };
}

// The order is the one shown in the settings.
languages! {
    En "en" "English" "English";
    ZhHans "zh-Hans" "简体中文" "Chinese (Simplified)";
    ZhHant "zh-Hant" "繁體中文" "Chinese (Traditional)";
    Es "es" "Español" "Spanish";
    Ar "ar" "العربية" "Arabic";
    Id "id" "Bahasa Indonesia" "Indonesian";
    PtBr "pt-BR" "Português (Brasil)" "Portuguese (Brazil)";
    Fr "fr" "Français" "French";
    Ja "ja" "日本語" "Japanese";
    Ru "ru" "Русский" "Russian";
    De "de" "Deutsch" "German";
    It "it" "Italiano" "Italian";
    Nl "nl" "Nederlands" "Dutch";
    Pl "pl" "Polski" "Polish";
    Tr "tr" "Türkçe" "Turkish";
    Vi "vi" "Tiếng Việt" "Vietnamese";
    Ko "ko" "한국어" "Korean";
    Hi "hi" "हिन्दी" "Hindi";
}

impl Language {
    /// Every language, in the order shown in the settings.
    pub const ALL: [Language; LANGUAGES.len()] = {
        let mut all = [Language::En; LANGUAGES.len()];
        let mut i = 0;
        while i < all.len() {
            all[i] = LANGUAGES[i];
            i += 1;
        }
        all
    };

    fn info(self) -> &'static Info {
        &INFO[self as usize]
    }

    /// Language code: folder name, config value and macOS `.lproj` name.
    pub fn tag(self) -> &'static str {
        self.info().tag
    }

    /// Exact inverse of [`tag`](Self::tag), ignoring ASCII case. System
    /// language strings go through [`match_locale`] instead.
    pub fn from_tag(tag: &str) -> Option<Language> {
        Self::ALL
            .into_iter()
            .find(|l| l.tag().eq_ignore_ascii_case(tag))
    }

    /// The language's own name; never translated.
    pub fn autonym(self) -> &'static str {
        self.info().autonym
    }

    /// English name, for when this computer cannot display the autonym.
    pub fn english_name(self) -> &'static str {
        self.info().english_name
    }

    pub fn is_rtl(self) -> bool {
        self == Language::Ar
    }

    /// Whether the script may be missing from the installed fonts.
    pub fn needs_font_check(self) -> bool {
        use Language::*;
        matches!(self, ZhHans | ZhHant | Ja | Ko | Ru | Ar | Hi)
    }
}

/// What the user picked in the settings.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Choice {
    /// Follow the system language.
    #[default]
    System,
    Fixed(Language),
}

impl Choice {
    /// From the `ui_language` config value. An unknown value counts as
    /// [`Choice::System`]; the caller is expected to log that.
    pub fn from_config(value: Option<&str>) -> Choice {
        value
            .and_then(Language::from_tag)
            .map_or(Choice::System, Choice::Fixed)
    }

    /// The `ui_language` config value; `None` means the key is removed.
    pub fn to_config(self) -> Option<&'static str> {
        match self {
            Choice::System => None,
            Choice::Fixed(lang) => Some(lang.tag()),
        }
    }
}

/// Supported language for one system language string, in BCP 47
/// (`zh-Hans-CN`) or POSIX (`zh_CN.UTF-8`) form.
pub fn match_locale(locale: &str) -> Option<Language> {
    let base = locale.split(['.', '@']).next()?.trim().replace('_', "-");
    // Drop extensions ("-u-…", "-x-…"), which the parser below rejects.
    let base = base
        .split('-')
        .enumerate()
        .take_while(|(i, part)| *i == 0 || part.len() != 1)
        .map(|(_, part)| part)
        .collect::<Vec<_>>()
        .join("-");
    let id: LanguageIdentifier = base.parse().ok()?;
    match id.language.as_str() {
        "zh" => {
            let script = id.script.as_ref().map(|s| s.as_str());
            let region = id.region.as_ref().map(|r| r.as_str());
            Some(match (script, region) {
                (Some("Hant"), _) | (None, Some("TW" | "HK" | "MO")) => Language::ZhHant,
                _ => Language::ZhHans,
            })
        }
        // Old code for Indonesian, still reported by some systems.
        "in" => Some(Language::Id),
        lang => Language::ALL
            .into_iter()
            .find(|l| l.tag().split('-').next() == Some(lang)),
    }
}

/// First supported language in a preference list, else English.
pub fn pick_language<I, S>(locales: I) -> Language
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    locales
        .into_iter()
        .find_map(|l| match_locale(l.as_ref()))
        .unwrap_or(Language::En)
}

/// Language chosen from the system settings, detected once per process.
pub fn system_language() -> Language {
    static DETECTED: OnceLock<Language> = OnceLock::new();
    *DETECTED.get_or_init(|| {
        let locales: Vec<String> = sys_locale::get_locales().collect();
        let lang = pick_language(&locales);
        log::debug!("system languages {locales:?}: using {}", lang.tag());
        lang
    })
}

struct State {
    choice: Choice,
    usable: [bool; Language::ALL.len()],
    /// `None` until [`init`] or [`set_choice`]: the system language.
    effective: Option<Language>,
    generation: u64,
}

impl State {
    const fn new() -> Self {
        State {
            choice: Choice::System,
            usable: [true; Language::ALL.len()],
            effective: None,
            generation: 0,
        }
    }

    /// Recompute the effective language; returns whether it changed.
    fn update(&mut self, system: Language) -> bool {
        let wanted = match self.choice {
            Choice::Fixed(lang) => Some(lang),
            Choice::System => None,
        };
        let new = [wanted, Some(system)]
            .into_iter()
            .flatten()
            .find(|l| self.usable[*l as usize])
            .unwrap_or(Language::En);
        let changed = self.effective.unwrap_or(system) != new;
        self.effective = Some(new);
        self.generation += u64::from(changed);
        changed
    }

    fn init(&mut self, choice: Choice, usable: Option<&[Language]>, system: Language) {
        self.choice = choice;
        self.usable = Language::ALL.map(|l| usable.is_none_or(|u| u.contains(&l)));
        self.update(system);
    }

    fn set_choice(&mut self, choice: Choice, system: Language) -> bool {
        self.choice = choice;
        self.update(system)
    }
}

static STATE: RwLock<State> = RwLock::new(State::new());

fn read_state<T>(f: impl FnOnce(&State) -> T) -> T {
    f(&STATE.read().unwrap_or_else(PoisonError::into_inner))
}

fn write_state<T>(f: impl FnOnce(&mut State) -> T) -> T {
    f(&mut STATE.write().unwrap_or_else(PoisonError::into_inner))
}

/// Set the initial choice. `usable` lists the languages this process can
/// display; `None` means all of them. Without this call the system language
/// is used.
pub fn init(choice: Choice, usable: Option<&[Language]>) {
    let system = system_language();
    write_state(|s| s.init(choice, usable, system));
}

/// Change the language. Returns whether the language actually in use changed.
pub fn set_choice(choice: Choice) -> bool {
    let system = system_language();
    write_state(|s| s.set_choice(choice, system))
}

pub fn choice() -> Choice {
    read_state(|s| s.choice)
}

/// Language used by [`tr!`]: the chosen one, else the system's, else
/// English, skipping those this process cannot display.
pub fn current_language() -> Language {
    read_state(|s| s.effective).unwrap_or_else(system_language)
}

/// Goes up by one each time [`current_language`] changes.
pub fn generation() -> u64 {
    read_state(|s| s.generation)
}

/// For tests and developer tools: `tag` is matched like a system language
/// (`"zh-CN"`, `"en-US"`, ...). Process-wide, so unit tests that run in
/// parallel should use [`translate_in`] instead.
pub fn set_language_for_tests(tag: &str) {
    set_choice(Choice::Fixed(pick_language([tag])));
}

type Bundle = FluentBundle<FluentResource>;

fn build_bundle(lang: Language, sources: &[&str]) -> Bundle {
    let id: LanguageIdentifier = lang.tag().parse().expect("static language tag");
    let mut bundle = FluentBundle::new(vec![id]);
    // U+2068 / U+2069 around variables, so that names and addresses keep
    // their own direction inside right-to-left sentences.
    bundle.set_use_isolating(lang.is_rtl());
    for source in sources {
        let resource = FluentResource::try_new((*source).to_owned()).unwrap_or_else(|(r, e)| {
            log::warn!("i18n {}: syntax errors: {e:?}", lang.tag());
            r
        });
        if let Err(errors) = bundle.add_resource(resource) {
            log::warn!("i18n {}: duplicate messages: {errors:?}", lang.tag());
        }
    }
    bundle
}

thread_local! {
    // `FluentBundle` is not `Sync`, so each thread keeps its own copies.
    static BUNDLES: [OnceCell<Bundle>; Language::ALL.len()] =
        const { [const { OnceCell::new() }; Language::ALL.len()] };
}

fn with_bundle<T>(lang: Language, f: impl FnOnce(&Bundle) -> T) -> T {
    BUNDLES.with(|cells| {
        f(cells[lang as usize].get_or_init(|| build_bundle(lang, &lang.info().sources)))
    })
}

fn format(
    bundle: &Bundle,
    key: &str,
    args: Option<&FluentArgs>,
) -> Option<(String, Vec<FluentError>)> {
    let pattern = bundle.get_message(key)?.value()?;
    let mut errors = vec![];
    let text = bundle.format_pattern(pattern, args, &mut errors);
    Some((text.into_owned(), errors))
}

/// First of `langs` that has `key`, else the key itself.
fn translate_with(
    langs: &[Language],
    key: &str,
    format: impl Fn(Language) -> Option<(String, Vec<FluentError>)>,
) -> String {
    for lang in langs {
        if let Some((text, errors)) = format(*lang) {
            if !errors.is_empty() {
                log::warn!("i18n {} '{key}': {errors:?}", lang.tag());
            }
            return text;
        }
    }
    log::warn!("i18n: missing key '{key}'");
    key.to_owned()
}

/// Look up `key` in `lang`, falling back to English, then to the key itself.
pub fn translate_in(lang: Language, key: &str, args: Option<&FluentArgs>) -> String {
    translate_with(&[lang, Language::En], key, |lang| {
        with_bundle(lang, |bundle| format(bundle, key, args))
    })
}

/// Look up `key` in the current language. Prefer the [`tr!`] macro.
pub fn translate(key: &str, args: Option<&FluentArgs>) -> String {
    translate_in(current_language(), key, args)
}

/// `tr!("key")` or `tr!("key", name = value, n = 3)`: text in the current
/// language.
#[macro_export]
macro_rules! tr {
    ($key:expr) => {
        $crate::translate($key, None)
    };
    ($key:expr, $($name:ident = $value:expr),+ $(,)?) => {{
        let mut args = $crate::FluentArgs::new();
        $( args.set(stringify!($name), $value); )+
        $crate::translate($key, Some(&args))
    }};
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    #[test]
    fn language_list_is_consistent() {
        assert_eq!(Language::ALL.len(), 18);
        for (i, lang) in Language::ALL.into_iter().enumerate() {
            assert_eq!(lang as usize, i);
            assert_eq!(Language::from_tag(lang.tag()), Some(lang));
            assert_eq!(
                Language::from_tag(&lang.tag().to_uppercase()),
                Some(lang),
                "{lang:?}"
            );
            assert_eq!(match_locale(lang.tag()), Some(lang));
        }
        let tags: std::collections::BTreeSet<_> = Language::ALL.map(Language::tag).into();
        assert_eq!(tags.len(), 18);
        assert_eq!(Language::from_tag("zh-CN"), None);
        assert_eq!(Language::from_tag(""), None);
        assert_eq!(Language::PtBr.autonym(), "Português (Brasil)");
        assert_eq!(Language::Hi.english_name(), "Hindi");
        let rtl: Vec<_> = Language::ALL.into_iter().filter(|l| l.is_rtl()).collect();
        assert_eq!(rtl, [Language::Ar]);
    }

    #[test]
    fn system_languages_are_matched() {
        use Language::*;
        let cases: &[(&[&str], Language)] = &[
            (&["ja-JP"], Ja),
            (&["sv-SE"], En),
            (&["sv-SE", "de-DE"], De),
            (&["zh-TW"], ZhHant),
            (&["zh-Hant"], ZhHant),
            (&["zh-Hant-HK"], ZhHant),
            (&["zh_HK.UTF-8"], ZhHant),
            (&["zh-MO"], ZhHant),
            (&["zh-CN"], ZhHans),
            (&["zh-Hans"], ZhHans),
            (&["zh-Hans-CN"], ZhHans),
            (&["zh_CN.UTF-8"], ZhHans),
            (&["zh_CN@foo"], ZhHans),
            (&["zh"], ZhHans),
            (&["zh-SG"], ZhHans),
            (&["zh-hans-hk"], ZhHans),
            (&["pt-PT"], PtBr),
            (&["pt"], PtBr),
            (&["pt_BR.UTF-8"], PtBr),
            (&["es-MX"], Es),
            (&["es-419"], Es),
            (&["in-ID"], Id),
            (&["id"], Id),
            (&["de-CH"], De),
            (&["ar-EG"], Ar),
            (&["de-DE-u-co-phonebk"], De),
            (&["C", "fr_FR.UTF-8"], Fr),
            (&["POSIX", "", "!!!garbage!!!", "ko"], Ko),
            (&[], En),
            (&[""], En),
            (&["   "], En),
            (&["!!!"], En),
            (&["en-GB", "ja"], En),
        ];
        for (locales, expected) in cases {
            assert_eq!(pick_language(*locales), *expected, "{locales:?}");
        }
        for none in ["C", "C.UTF-8", "POSIX", "", "!!!", "sv", "x-foo"] {
            assert_eq!(match_locale(none), None, "{none:?}");
        }
    }

    #[test]
    fn choice_round_trips_through_the_config_value() {
        assert_eq!(Choice::from_config(None), Choice::System);
        assert_eq!(Choice::from_config(Some("klingon")), Choice::System);
        assert_eq!(Choice::System.to_config(), None);
        for lang in Language::ALL {
            let choice = Choice::Fixed(lang);
            assert_eq!(choice.to_config(), Some(lang.tag()));
            assert_eq!(Choice::from_config(choice.to_config()), choice);
        }
    }

    #[test]
    fn unusable_languages_fall_back_to_the_system_then_english() {
        use Language::*;
        let effective = |choice, usable: &[Language], system| {
            let mut state = State::new();
            state.init(choice, Some(usable), system);
            state.effective.unwrap()
        };
        assert_eq!(effective(Choice::Fixed(Hi), &[En, De, Hi], De), Hi);
        assert_eq!(effective(Choice::Fixed(Hi), &[En, De], De), De);
        assert_eq!(effective(Choice::Fixed(Hi), &[En, De], Ja), En);
        assert_eq!(effective(Choice::System, &[En, De], Ja), En);
        // The choice is kept, so that it is not lost from the config.
        let mut state = State::new();
        state.init(Choice::Fixed(Hi), Some(&[En]), De);
        assert_eq!(state.choice, Choice::Fixed(Hi));
        // `usable` still applies to later changes.
        assert!(!state.set_choice(Choice::Fixed(Ja), De));
    }

    #[test]
    fn generation_counts_actual_language_changes() {
        use Language::*;
        let mut state = State::new();
        state.init(Choice::System, None, De);
        assert_eq!(state.generation, 0);
        assert!(!state.set_choice(Choice::Fixed(De), De));
        assert_eq!(state.generation, 0);
        assert!(state.set_choice(Choice::Fixed(Ja), De));
        assert!(!state.set_choice(Choice::Fixed(Ja), De));
        assert_eq!(state.generation, 1);
        assert!(state.set_choice(Choice::System, De));
        assert_eq!(state.generation, 2);
    }

    /// The only test that touches the process-wide state.
    #[test]
    fn a_change_reaches_threads_that_already_translated() {
        let (ask, asked) = mpsc::channel::<()>();
        let (answer, answers) = mpsc::channel();
        let worker = std::thread::spawn(move || {
            for () in asked {
                answer.send(tr!("home-make-host")).unwrap();
            }
        });
        let on_worker = || {
            ask.send(()).unwrap();
            answers.recv().unwrap()
        };
        init(Choice::Fixed(Language::En), None);
        assert_eq!(on_worker(), "Make This the Host");
        let before = generation();
        assert!(set_choice(Choice::Fixed(Language::ZhHans)));
        assert_eq!(on_worker(), "设为主控端");
        assert_eq!(generation(), before + 1);
        assert_eq!(choice(), Choice::Fixed(Language::ZhHans));
        set_language_for_tests("en-US");
        assert_eq!(current_language(), Language::En);
        assert_eq!(on_worker(), "Make This the Host");
        assert_eq!(tr!("home-found-count", n = 3), "Found 3 computers");
        assert_eq!(
            tr!("reconnect-host", name = String::from("Mac"),),
            "Reconnect to “Mac”"
        );
        drop(ask);
        worker.join().unwrap();
    }

    #[test]
    fn plurals_are_selected_by_language() {
        let found = |lang, n: i32| {
            let mut args = FluentArgs::new();
            args.set("n", n);
            translate_in(lang, "home-found-count", Some(&args))
        };
        assert_eq!(found(Language::En, 1), "Found 1 computer");
        assert_eq!(found(Language::En, 0), "Found 0 computers");
        assert_eq!(found(Language::ZhHans, 3), "找到 3 台电脑");
        // Tags with a script or region still find the rules of the language.
        let bundle = build_bundle(
            Language::PtBr,
            &["k = { $n ->\n    [one] one\n   *[other] other\n }\n"],
        );
        let mut args = FluentArgs::new();
        args.set("n", 0);
        assert_eq!(format(&bundle, "k", Some(&args)).unwrap().0, "one");
    }

    #[test]
    fn only_right_to_left_text_isolates_variables() {
        for lang in Language::ALL {
            let bundle = build_bundle(lang, &["k = a { $name } b { $n }\n"]);
            let mut args = FluentArgs::new();
            args.set("name", "x");
            args.set("n", 5);
            let (text, errors) = format(&bundle, "k", Some(&args)).unwrap();
            assert!(errors.is_empty());
            let expected = if lang == Language::Ar {
                "a \u{2068}x\u{2069} b \u{2068}5\u{2069}"
            } else {
                "a x b 5"
            };
            assert_eq!(text, expected, "{lang:?}");
        }
    }

    /// K15.
    #[test]
    fn missing_text_falls_back_to_english_then_to_the_key() {
        let de = build_bundle(Language::De, &["there = da\n"]);
        let en = build_bundle(Language::En, &["there = there\ngone = English\n"]);
        let lookup = |key: &str| {
            translate_with(&[Language::De, Language::En], key, |lang| {
                let bundle = if lang == Language::De { &de } else { &en };
                format(bundle, key, None)
            })
        };
        assert_eq!(lookup("there"), "da");
        assert_eq!(lookup("gone"), "English");
        assert_eq!(lookup("nowhere"), "nowhere");
        for lang in Language::ALL {
            assert_eq!(translate_in(lang, "no-such-key", None), "no-such-key");
        }
    }

    fn t(lang: Language, key: &str) -> String {
        translate_in(lang, key, None)
    }

    fn t_with(lang: Language, key: &str, set: impl FnOnce(&mut FluentArgs)) -> String {
        let mut args = FluentArgs::new();
        set(&mut args);
        translate_in(lang, key, Some(&args))
    }

    /// (key, English, Chinese) for every line without variables in section 7
    /// of specs/002-host-home-discovery/contracts/interfaces.md.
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
            "It goes back to its home screen. After you click Discover, it shows up again and you can drag it back into the arrangement.",
            "它会回到首屏。下次点“发现”后它会再次出现，把它拖进排列里就能加回来。",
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
            "Waiting to be added",
            "待接入",
        ),
        (
            "host-pending-title",
            "Computers waiting to be added",
            "待接入的电脑",
        ),
        ("host-pending-admit", "Add", "接入"),
        ("host-pending-dismiss", "Don’t Add", "不接入"),
        (
            "host-pending-drag-hint",
            "Drop it on the arrangement above to add it; drop it anywhere else to cancel",
            "拖到上面的排列里松手即可接入；在别处松手就取消",
        ),
        (
            "host-pending-drop-hint",
            "Release to add it where the dashed outline is",
            "松手，就接入并放在虚线框的位置",
        ),
        ("os-macos", "macOS", "macOS"),
        ("os-windows", "Windows", "Windows"),
        ("os-linux", "Linux", "Linux"),
    ];

    #[test]
    fn plain_texts_match_the_contract() {
        for (key, en, zh) in PLAIN {
            assert_eq!(&t(Language::En, key), en, "en {key}");
            assert_eq!(&t(Language::ZhHans, key), zh, "zh-Hans {key}");
        }
    }

    #[test]
    fn awaiting_messages_pluralize_and_substitute() {
        let one = |n: i32| t_with(Language::En, "home-found-awaiting", |a| a.set("n", n));
        assert_eq!(
            one(1),
            "Found 1 new computer; drag it into the arrangement to add it"
        );
        assert_eq!(
            one(2),
            "Found 2 new computers; drag them into the arrangement to add them"
        );
        let some = |m: i32| {
            t_with(Language::En, "home-found-some-awaiting", |a| {
                a.set("n", 2);
                a.set("m", m)
            })
        };
        assert_eq!(some(1), "Found 2 new computers, 1 waiting to be added");
        assert_eq!(some(2), "Found 2 new computers, 2 waiting to be added");
        assert_eq!(
            t_with(Language::ZhHans, "home-found-awaiting", |a| a.set("n", 2)),
            "找到 2 台新电脑，拖到排列里即可接入"
        );
        assert_eq!(
            t_with(Language::ZhHans, "home-found-some-awaiting", |a| {
                a.set("n", 2);
                a.set("m", 1)
            }),
            "找到 2 台新电脑，其中 1 台待接入"
        );
        assert_eq!(
            t_with(Language::ZhHans, "controlled-approve-hint", |a| a
                .set("name", "sample-host")),
            "请在“sample-host”上把这台电脑拖进排列里"
        );
    }

    #[test]
    fn connected_count_and_names_are_substituted() {
        assert_eq!(
            t_with(Language::En, "host-connected-count", |a| a.set("n", 2)),
            "2 connected"
        );
        assert_eq!(
            t_with(Language::ZhHans, "host-connected-count", |a| a.set("n", 2)),
            "已连接 2 台"
        );
        assert_eq!(
            t_with(Language::En, "stranger-host-prompt", |a| a
                .set("name", "Mac mini")),
            "“Mac mini” wants to control this computer. Join it instead?"
        );
        assert_eq!(
            t_with(Language::ZhHans, "stranger-host-prompt", |a| a
                .set("name", "Mac mini")),
            "“Mac mini”想控制这台电脑。要改为加入它吗？"
        );
        assert_eq!(
            t_with(Language::En, "reconnect-host", |a| a
                .set("name", "Mac mini")),
            "Reconnect to “Mac mini”"
        );
        assert_eq!(
            t_with(Language::ZhHans, "reconnect-host", |a| a
                .set("name", "Mac mini")),
            "重新连接到“Mac mini”"
        );
        let dis = |lang| {
            t_with(lang, "host-name-disambiguated", |a| {
                a.set("name", "办公室的电脑");
                a.set("suffix", ".23");
            })
        };
        assert_eq!(dis(Language::ZhHans), "办公室的电脑（.23）");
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
            assert_eq!(named(Language::ZhHans, key), zh);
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
            assert_eq!(text(Language::ZhHans), zh);
        }
        for dir in ["right", "left", "below", "above"] {
            let key = format!("tile-position-{dir}");
            for lang in [Language::En, Language::ZhHans] {
                let one = t_with(lang, &key, |a| a.set("n", 1));
                let two = t_with(lang, &key, |a| a.set("n", 2));
                assert!(
                    two.contains('2') && one != two && one != key,
                    "{one} / {two}"
                );
            }
        }
    }
}
