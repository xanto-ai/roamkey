//! Checks on the language files and on the places that use them (K01-K14;
//! K15, the fallback at run time, is tested in `lib.rs`).
//!
//! Every check is a function returning one line per problem, naming the
//! language, the file and the key. It runs on the shipped files and, in a
//! second test, on a small bad example.

use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
};

use fluent_syntax::{
    ast::{Entry, Expression, InlineExpression, Message, Pattern, PatternElement, Variant},
    parser,
};
use intl_pluralrules::{PluralCategory, PluralRuleType, PluralRules};

use crate::{AREAS, FluentArgs, Language};

mod glossary;
mod source;

use glossary::Glossary;

type Problems = Vec<String>;

// ---- The language files ----

struct File {
    lang: Language,
    area: String,
    source: String,
    messages: Vec<Message<String>>,
    /// Problems found while parsing.
    broken: Problems,
}

impl File {
    fn parse(lang: Language, area: &str, source: &str) -> File {
        let place = format!("{}/{area}.ftl", lang.tag());
        let mut broken = vec![];
        if source.contains('\u{feff}') {
            broken.push(format!("{place}: has a byte order mark"));
        }
        let resource = parser::parse(source.to_owned()).unwrap_or_else(|(resource, errors)| {
            broken.extend(errors.iter().map(|e| {
                let line = source[..e.pos.start.min(source.len())].lines().count();
                format!("{place}: line {line}: {e}")
            }));
            resource
        });
        let mut messages = vec![];
        for entry in resource.body {
            match entry {
                Entry::Message(m) => {
                    if m.value.is_none() || !m.attributes.is_empty() {
                        broken.push(format!(
                            "{place}: {}: must have a text and no attributes",
                            m.id.name
                        ));
                    }
                    messages.push(m);
                }
                Entry::Term(t) => broken.push(format!("{place}: -{}: no terms", t.id.name)),
                _ => {}
            }
        }
        File {
            lang,
            area: area.to_owned(),
            source: source.to_owned(),
            messages,
            broken,
        }
    }

    fn at(&self, key: &str) -> String {
        format!("{}/{}.ftl: {key}", self.lang.tag(), self.area)
    }
}

struct Catalog(Vec<File>);

impl Catalog {
    fn shipped() -> Catalog {
        let mut files = vec![];
        for lang in Language::ALL {
            for (area, source) in AREAS.iter().zip(lang.info().sources) {
                files.push(File::parse(lang, area, source));
            }
        }
        Catalog(files)
    }

    /// One `main.ftl` per language, for the examples.
    fn example(files: &[(Language, &str)]) -> Catalog {
        Catalog(
            files
                .iter()
                .map(|(lang, source)| File::parse(*lang, "main", source))
                .collect(),
        )
    }

    fn messages(&self) -> impl Iterator<Item = (&File, &Message<String>)> {
        self.0
            .iter()
            .flat_map(|f| f.messages.iter().map(move |m| (f, m)))
    }

    fn find(&self, lang: Language, key: &str) -> Option<&Message<String>> {
        self.messages()
            .find(|(f, m)| f.lang == lang && m.id.name == key)
            .map(|(_, m)| m)
    }

    fn english_keys(&self) -> BTreeSet<&str> {
        self.messages()
            .filter(|(f, _)| f.lang == Language::En)
            .map(|(_, m)| m.id.name.as_str())
            .collect()
    }

    /// Every message, English ones included, with its English original.
    /// Those without one are reported by K02.
    fn with_english(&self) -> Vec<(&File, &Message<String>, &Message<String>)> {
        let english: BTreeMap<&str, &Message<String>> = self
            .messages()
            .filter(|(f, _)| f.lang == Language::En)
            .map(|(_, m)| (m.id.name.as_str(), m))
            .collect();
        self.messages()
            .filter_map(|(f, m)| Some((f, m, *english.get(m.id.name.as_str())?)))
            .collect()
    }

    fn translations(&self) -> Vec<(&File, &Message<String>, &Message<String>)> {
        let mut all = self.with_english();
        all.retain(|(f, _, _)| f.lang != Language::En);
        all
    }
}

// ---- Looking into a message ----

type Select<'a> = (Option<&'a str>, &'a [Variant<String>]);

#[derive(Default)]
struct Parts<'a> {
    variables: BTreeSet<&'a str>,
    selects: Vec<Select<'a>>,
    /// Kinds of expression the texts do not use.
    unsupported: Vec<&'static str>,
}

fn parts(message: &Message<String>) -> Parts<'_> {
    let mut parts = Parts::default();
    if let Some(pattern) = &message.value {
        parts.add_pattern(pattern);
    }
    parts
}

impl<'a> Parts<'a> {
    fn add_pattern(&mut self, pattern: &'a Pattern<String>) {
        for element in &pattern.elements {
            if let PatternElement::Placeable { expression } = element {
                self.add_expression(expression);
            }
        }
    }

    fn add_expression(&mut self, expression: &'a Expression<String>) {
        match expression {
            Expression::Inline(inline) => self.add_inline(inline),
            Expression::Select { selector, variants } => {
                self.add_inline(selector);
                let variable = match selector {
                    InlineExpression::VariableReference { id } => Some(id.name.as_str()),
                    _ => {
                        self.unsupported.push("branch on something else than $x");
                        None
                    }
                };
                self.selects.push((variable, variants));
                for variant in variants {
                    self.add_pattern(&variant.value);
                }
            }
        }
    }

    fn add_inline(&mut self, inline: &'a InlineExpression<String>) {
        match inline {
            InlineExpression::VariableReference { id } => {
                self.variables.insert(&id.name);
            }
            InlineExpression::Placeable { expression } => self.add_expression(expression),
            InlineExpression::StringLiteral { .. } | InlineExpression::NumberLiteral { .. } => {}
            InlineExpression::FunctionReference { .. } => self.unsupported.push("function"),
            InlineExpression::MessageReference { .. } => {
                self.unsupported.push("reference to another message")
            }
            InlineExpression::TermReference { .. } => self.unsupported.push("term"),
        }
    }
}

/// Every text the message can turn into, with variables replaced.
fn expand(message: &Message<String>, variable: &dyn Fn(&str) -> String) -> Vec<String> {
    message
        .value
        .as_ref()
        .map_or(vec![], |p| expand_pattern(p, variable))
}

fn expand_pattern(pattern: &Pattern<String>, variable: &dyn Fn(&str) -> String) -> Vec<String> {
    let mut texts = vec![String::new()];
    for element in &pattern.elements {
        let tails = match element {
            PatternElement::TextElement { value } => vec![value.clone()],
            PatternElement::Placeable { expression } => expand_expression(expression, variable),
        };
        texts = texts
            .iter()
            .flat_map(|text| tails.iter().map(move |tail| format!("{text}{tail}")))
            .collect();
    }
    texts
}

fn expand_expression(
    expression: &Expression<String>,
    variable: &dyn Fn(&str) -> String,
) -> Vec<String> {
    match expression {
        Expression::Select { variants, .. } => variants
            .iter()
            .flat_map(|v| expand_pattern(&v.value, variable))
            .collect(),
        Expression::Inline(InlineExpression::VariableReference { id }) => vec![variable(&id.name)],
        Expression::Inline(InlineExpression::StringLiteral { value }) => {
            vec![fluent_syntax::unicode::unescape_unicode_to_string(value).into_owned()]
        }
        Expression::Inline(InlineExpression::NumberLiteral { value }) => vec![value.clone()],
        Expression::Inline(InlineExpression::Placeable { expression }) => {
            expand_expression(expression, variable)
        }
        // Reported by K05.
        Expression::Inline(_) => vec![String::new()],
    }
}

/// The value of a `# name: value` line in a message's comment.
fn directive<'a>(message: &'a Message<String>, name: &str) -> Option<&'a str> {
    message.comment.as_ref()?.content.iter().find_map(|line| {
        line.trim()
            .strip_prefix(name)?
            .strip_prefix(':')
            .map(str::trim)
    })
}

/// Variables listed in `# plural: n, m`.
fn annotated_plurals(english: &Message<String>) -> Vec<&str> {
    directive(english, "plural").map_or(vec![], |list| list.split(',').map(str::trim).collect())
}

// ---- Numbers ----

const CATEGORIES: [&str; 6] = ["zero", "one", "two", "few", "many", "other"];

/// Plural category of the integers 0 to 1000.
struct Plurals(Vec<&'static str>);

impl Plurals {
    fn new(lang: Language) -> Plurals {
        // The rule table only knows bare languages ("zh", "pt").
        let id: unic_langid::LanguageIdentifier =
            lang.tag().split('-').next().unwrap().parse().unwrap();
        let rules = PluralRules::create(id, PluralRuleType::CARDINAL).unwrap();
        let category = |n: usize| match rules.select(n).unwrap() {
            PluralCategory::ZERO => "zero",
            PluralCategory::ONE => "one",
            PluralCategory::TWO => "two",
            PluralCategory::FEW => "few",
            PluralCategory::MANY => "many",
            PluralCategory::OTHER => "other",
        };
        Plurals((0..=1000).map(category).collect())
    }

    fn used(&self) -> BTreeSet<&'static str> {
        self.0.iter().copied().collect()
    }

    /// Whether `n` is the only number of its category.
    fn is_alone(&self, n: usize) -> bool {
        self.0.iter().filter(|c| **c == self.0[n]).count() == 1
    }
}

fn variant_key(variant: &Variant<String>) -> &str {
    use fluent_syntax::ast::VariantKey::*;
    match &variant.key {
        Identifier { name } => name,
        NumberLiteral { value } => value,
    }
}

fn is_number(key: &str) -> bool {
    key.starts_with(|c: char| c == '-' || c.is_ascii_digit())
}

fn is_quantity_select(variants: &[Variant<String>]) -> bool {
    variants
        .iter()
        .map(variant_key)
        .all(|k| is_number(k) || CATEGORIES.contains(&k))
}

/// Variables of the English message that are numbers.
fn quantities(english: &Message<String>) -> BTreeSet<&str> {
    let parts = parts(english);
    let branched = parts
        .selects
        .iter()
        .filter(|(_, variants)| is_quantity_select(variants))
        .filter_map(|(variable, _)| *variable);
    let named = parts
        .variables
        .iter()
        .copied()
        .filter(|v| ["n", "m", "count"].contains(v));
    branched
        .chain(named)
        .chain(annotated_plurals(english))
        .collect()
}

/// Number branches (`[1]`) of a message, per variable.
fn number_branches(message: &Message<String>) -> BTreeSet<(&str, &str)> {
    let mut found = BTreeSet::new();
    for (variable, variants) in parts(message).selects {
        let keys = variants.iter().map(variant_key).filter(|k| is_number(k));
        found.extend(keys.map(|k| (variable.unwrap_or_default(), k)));
    }
    found
}

// ---- K01-K10, K12-K14 ----

fn k01_parses(catalog: &Catalog) -> Problems {
    catalog.0.iter().flat_map(|f| f.broken.clone()).collect()
}

fn k02_same_keys(catalog: &Catalog) -> Problems {
    let mut problems = vec![];
    let mut seen = BTreeSet::new();
    for (file, message) in catalog.messages() {
        if !seen.insert((file.lang, &message.id.name)) {
            problems.push(format!("{}: defined twice", file.at(&message.id.name)));
        }
    }
    let keys =
        |f: &File| -> BTreeSet<String> { f.messages.iter().map(|m| m.id.name.clone()).collect() };
    for file in &catalog.0 {
        let english = catalog
            .0
            .iter()
            .find(|f| f.lang == Language::En && f.area == file.area)
            .map(keys)
            .unwrap_or_default();
        let own = keys(file);
        for key in own.difference(&english) {
            problems.push(format!("{}: not in the English file", file.at(key)));
        }
        for key in english.difference(&own) {
            problems.push(format!("{}: missing", file.at(key)));
        }
    }
    problems
}

/// Start of a key, and the files such keys may be in.
const KEY_PREFIXES: &[(&str, &[&str])] = &[
    ("home-", &["main"]),
    ("host-", &["main"]),
    ("controlled-", &["main"]),
    ("choose-", &["main"]),
    ("stranger-", &["main"]),
    ("reconnect-", &["main"]),
    ("follow-", &["main"]),
    ("device-status-", &["main"]),
    ("device-unreachable", &["main"]),
    ("arrange-", &["main"]),
    ("tile-", &["main"]),
    ("takeover-", &["main"]),
    ("identify-", &["main"]),
    ("os-", &["main"]),
    ("app-title", &["main"]),
    // settings-open and settings-ask-before-join* are in main.ftl.
    ("settings-", &["main", "settings"]),
    ("shortcut-", &["settings"]),
    ("language-", &["settings"]),
    ("peer-", &["peers"]),
    ("perm-", &["dialogs"]),
    ("lock-", &["dialogs"]),
    ("fingerprint-", &["dialogs"]),
    ("authorize-", &["dialogs"]),
    ("privacy-", &["dialogs"]),
    ("tray-", &["shell"]),
    ("menu-", &["shell"]),
    ("toast-", &["shell"]),
    ("macos-usage-", &["shell"]),
    ("notify-", &["notify"]),
    ("update-", &["update"]),
];

/// Strings in the code that look like keys but are style classes, widget
/// names or action names.
const NOT_KEYS: &[&str] = &[
    "arrange-drop",
    "arrange-step",
    "host-choice",
    "identify-device",
    "peer-commit",
    "tile-content",
    "tile-name",
    "tile-status",
    "tile-subtitle",
    "update-card",
    "update-line",
    "update-name",
    "update-notes",
    // A Cargo feature.
    "update-test",
];

fn is_key_shaped(s: &str) -> bool {
    s.starts_with(|c: char| c.is_ascii_lowercase())
        && s.chars()
            .all(|c| c == '-' || c.is_ascii_lowercase() || c.is_ascii_digit())
}

/// Part of K02: the names of the English keys.
fn key_names(catalog: &Catalog) -> Problems {
    let mut problems = vec![];
    for (file, message) in catalog.messages().filter(|(f, _)| f.lang == Language::En) {
        let key = message.id.name.as_str();
        let known = KEY_PREFIXES
            .iter()
            .any(|(p, areas)| key.starts_with(p) && areas.contains(&file.area.as_str()));
        if !is_key_shaped(key) || !known {
            problems.push(format!("{}: unknown key prefix", file.at(key)));
        }
        if NOT_KEYS.contains(&key) {
            problems.push(format!("{}: remove it from NOT_KEYS", file.at(key)));
        }
    }
    problems
}

/// Keys used by the code exist.
fn k03_used_keys_exist(catalog: &Catalog, uses: &source::Uses) -> Problems {
    let english = catalog.english_keys();
    let mut problems = vec![];
    for (key, place) in &uses.keys {
        if !english.contains(key.as_str()) {
            problems.push(format!(
                "{place}: key \"{key}\" is not in the English files"
            ));
        }
    }
    for (text, place) in &uses.literals {
        let looks_like_key =
            is_key_shaped(text) && KEY_PREFIXES.iter().any(|(p, _)| text.starts_with(p));
        if looks_like_key
            && !english.contains(text.as_str())
            && !NOT_KEYS.contains(&text.as_str())
            && !uses.keys.contains(&(text.clone(), place.clone()))
        {
            problems.push(format!(
                "{place}: \"{text}\" looks like a key but is not in the English files \
                 (if it is something else, add it to NOT_KEYS)"
            ));
        }
    }
    problems
}

/// Every English key appears in the code as a complete string.
fn k04_keys_are_used(catalog: &Catalog, uses: &source::Uses) -> Problems {
    let used: BTreeSet<&str> = uses
        .literals
        .iter()
        .map(|(text, _)| text.as_str())
        .collect();
    catalog
        .messages()
        .filter(|(f, m)| {
            let key = m.id.name.as_str();
            // macos-usage-* are used by the app bundle, see K13.
            f.lang == Language::En && !key.starts_with("macos-usage-") && !used.contains(key)
        })
        .map(|(f, m)| format!("{}: not used by the code", f.at(&m.id.name)))
        .collect()
}

fn k05_same_variables(catalog: &Catalog) -> Problems {
    let mut problems = vec![];
    for (file, message, english) in catalog.with_english() {
        let (own, wanted) = (parts(message), parts(english));
        let at = file.at(&message.id.name);
        if own.variables != wanted.variables {
            problems.push(format!(
                "{at}: uses variables {:?}, English {:?}",
                own.variables, wanted.variables
            ));
        }
        for kind in own.unsupported {
            problems.push(format!("{at}: not allowed here: {kind}"));
        }
        // What every English branch shows, every branch shows. Numbers may be
        // spelled out, see `numbers_appear`.
        let mark = |v: &str| format!("{{{v}}}");
        let shown_in_all = |texts: &[String], v: &str| texts.iter().all(|t| t.contains(&mark(v)));
        let (texts, originals) = (expand(message, &mark), expand(english, &mark));
        let quantities = quantities(english);
        for variable in wanted.variables.intersection(&own.variables) {
            if !quantities.contains(variable)
                && shown_in_all(&originals, variable)
                && !shown_in_all(&texts, variable)
            {
                problems.push(format!("{at}: ${variable} is missing in a branch"));
            }
        }
    }
    problems
}

/// Part of K05: `tr!` passes the variables the English message uses.
fn passed_variables(catalog: &Catalog, uses: &source::Uses) -> Problems {
    let mut problems = vec![];
    for (key, passed, place) in &uses.calls {
        // An unknown key is reported by K03.
        let Some(english) = catalog.find(Language::En, key) else {
            continue;
        };
        let wanted = parts(english).variables;
        if !passed.iter().map(String::as_str).eq(wanted.iter().copied()) {
            problems.push(format!(
                "{place}: \"{key}\" gets variables {passed:?}, the message uses {wanted:?}"
            ));
        }
    }
    problems
}

fn k06_plurals(catalog: &Catalog) -> Problems {
    let plurals: BTreeMap<Language, Plurals> = Language::ALL.map(|l| (l, Plurals::new(l))).into();
    let mut problems = vec![];
    for (file, message, english) in catalog.with_english() {
        let at = file.at(&message.id.name);
        let plurals = &plurals[&file.lang];
        let quantities = quantities(english);
        let own = parts(message);
        let wanted = parts(english);
        for (variable, variants) in &own.selects {
            let Some(variable) = variable else { continue };
            if quantities.contains(variable) {
                for problem in quantity_branches(variants, plurals) {
                    problems.push(format!("{at}: branches on ${variable}: {problem}"));
                }
            } else {
                // A choice between fixed values: same ones as in English.
                let keys = |v: &[Variant<String>]| -> BTreeSet<String> {
                    v.iter().map(|v| variant_key(v).to_owned()).collect()
                };
                let same = wanted
                    .selects
                    .iter()
                    .any(|(v, vs)| v.as_ref() == Some(variable) && keys(vs) == keys(variants));
                if !same {
                    problems.push(format!(
                        "{at}: branches on ${variable} differ from the English ones"
                    ));
                }
            }
        }

        // Number branches carry meaning ("[0]" can stand for "unknown").
        for (variable, number) in number_branches(english).difference(&number_branches(message)) {
            problems.push(format!("{at}: branch [{number}] on ${variable} is missing"));
        }

        let annotated = annotated_plurals(english);
        if file.lang == Language::En {
            for variable in annotated {
                if !own.variables.contains(variable) {
                    problems.push(format!("{at}: \"plural: {variable}\" is not a variable"));
                }
            }
            continue;
        }
        if plurals.used().len() == 1 {
            continue;
        }
        let branched: BTreeSet<&str> = own.selects.iter().filter_map(|(v, _)| *v).collect();
        for variable in annotated {
            if !branched.contains(variable) {
                problems.push(format!("{at}: must branch on ${variable}"));
            }
        }
        let english_branches = wanted
            .selects
            .iter()
            .any(|(v, _)| v.is_some_and(|v| quantities.contains(v)));
        if english_branches && branched.is_disjoint(&quantities) {
            problems.push(format!("{at}: must branch on one of {quantities:?}"));
        }
    }
    problems
}

/// Problems of one `{ $n -> … }`.
fn quantity_branches(variants: &[Variant<String>], plurals: &Plurals) -> Problems {
    let mut problems = vec![];
    let used = plurals.used();
    let mut categories = BTreeSet::new();
    let mut numbers = BTreeSet::new();
    for variant in variants {
        let key = variant_key(variant);
        if is_number(key) {
            let Ok(number) = key.parse::<usize>() else {
                problems.push(format!("[{key}] is not a whole number"));
                continue;
            };
            if !numbers.insert(number) {
                problems.push(format!("[{key}] twice"));
            }
            // The first match wins.
            if plurals
                .0
                .get(number)
                .is_some_and(|c| categories.contains(c))
            {
                problems.push(format!("[{key}] must come before [{}]", plurals.0[number]));
            }
            if variant.default {
                problems.push("the default must be a plural category".into());
            }
        } else {
            let unused_default = key == "other" && variant.default;
            if !used.contains(key) && !unused_default {
                problems.push(format!("[{key}] is never used, only {used:?}"));
            }
            if !categories.insert(key) {
                problems.push(format!("[{key}] twice"));
            }
        }
    }
    // Numbers with their own branch need no category.
    let needed: BTreeSet<&str> = plurals
        .0
        .iter()
        .enumerate()
        .filter(|(n, _)| !numbers.contains(n))
        .map(|(_, c)| *c)
        .collect();
    for category in needed.difference(&categories) {
        problems.push(format!("[{category}] is missing"));
    }
    problems
}

/// Names and technical words that stay as they are in every language.
const TECHNICAL: &[&str] = &[
    "_roamkey._udp.local.",
    "macOS",
    "Windows",
    "Linux",
    "mDNS",
    "Bonjour",
    "SHA-256",
    "IP",
    "DNS",
    "TLS",
    "Wi-Fi",
    "GitHub",
    "Gitee",
    "roamkey.ai",
    "ms",
    "px",
    "KB",
    "MB",
    "GB",
];

/// `text` without the given words; parts of longer words are kept.
fn without_words<'a>(text: &str, words: impl IntoIterator<Item = &'a str>) -> String {
    let mut text = text.to_owned();
    for word in words {
        let mut from = 0;
        while let Some(at) = text[from..].find(word).map(|i| from + i) {
            let end = at + word.len();
            let joined = |c: Option<char>| c.is_some_and(|c| c.is_ascii_alphanumeric());
            if joined(text[..at].chars().next_back()) || joined(text[end..].chars().next()) {
                from = end;
            } else {
                text.replace_range(at..end, " ");
                from = at + 1;
            }
        }
    }
    text
}

fn k07_translated(catalog: &Catalog, glossary: &Glossary) -> Problems {
    use Language::*;
    let mut problems = vec![];
    for (file, message, english) in catalog.translations() {
        let key = message.id.name.as_str();
        let brand = (!matches!(file.lang, ZhHans | ZhHant)).then_some("RoamKey");
        let fixed = || TECHNICAL.iter().copied().chain(brand);
        let blank = |_: &str| " ".to_owned();
        let texts = expand(message, &blank);

        let originals = expand(english, &blank);
        let same = texts.iter().any(|t| {
            originals.contains(t) && without_words(t, fixed()).contains(char::is_alphabetic)
        });
        if same && !glossary.may_equal_english(key, file.lang) {
            problems.push(format!("{}: same as in English", file.at(key)));
        }

        if matches!(file.lang, ZhHans | ZhHant | Ja | Ko | Ru | Ar | Hi) {
            let known = glossary.ascii_words(file.lang);
            for text in texts {
                let text = without_words(&text, fixed());
                let word = text
                    .split(|c: char| !c.is_ascii_alphabetic())
                    .find(|w| w.len() >= 4 && !known.contains(&w.to_lowercase()));
                if let Some(word) = word {
                    problems.push(format!("{}: untranslated word \"{word}\"", file.at(key)));
                    break;
                }
            }
        }
    }
    problems
}

fn k08_terms(catalog: &Catalog, glossary: &Glossary) -> Problems {
    let mut problems = vec![];
    for (file, message, english) in catalog.translations() {
        let key = message.id.name.as_str();
        let blank = |_: &str| " ".to_owned();
        let originals = expand(english, &blank);
        let texts = expand(message, &blank);
        for term in glossary.terms_in(key, &originals) {
            if !term.is_in(file.lang, &texts) {
                problems.push(format!(
                    "{}: \"{}\" must be one of {:?}: {texts:?}",
                    file.at(key),
                    term.id,
                    term.forms(file.lang)
                ));
            }
        }
    }
    problems
}

fn k09_brand(catalog: &Catalog) -> Problems {
    let mut problems = vec![];
    for (file, message, english) in catalog.translations() {
        let any = |m: &Message<String>, word: &str| {
            expand(m, &|_| " ".to_owned())
                .iter()
                .any(|t| t.contains(word))
        };
        let brand = match file.lang {
            Language::ZhHans => "漫键",
            Language::ZhHant => "漫鍵",
            _ => "RoamKey",
        };
        if any(english, "RoamKey") && !any(message, brand) {
            problems.push(format!(
                "{}: must contain {brand}",
                file.at(&message.id.name)
            ));
        }
        for other in ["漫键", "漫鍵"] {
            if other != brand && any(message, other) {
                problems.push(format!(
                    "{}: must not contain {other}",
                    file.at(&message.id.name)
                ));
            }
        }
    }
    problems
}

/// Text length with typical values: three digits for a number, six
/// characters for anything else, plus the isolation marks in Arabic.
fn longest(file: &File, message: &Message<String>, english: &Message<String>) -> usize {
    let quantities = quantities(english);
    let marks = if file.lang.is_rtl() { 2 } else { 0 };
    let fill = |v: &str| "0".repeat(marks + if quantities.contains(v) { 3 } else { 6 });
    expand(message, &fill)
        .iter()
        .map(|t| t.chars().count())
        .max()
        .unwrap_or(0)
}

fn k10_length(catalog: &Catalog) -> Problems {
    let mut problems = vec![];
    for (file, message, english) in catalog.with_english() {
        let Some(budget) = directive(english, "max-chars") else {
            continue;
        };
        let at = file.at(&message.id.name);
        let Ok(budget) = budget.parse::<usize>() else {
            problems.push(format!("{at}: \"max-chars: {budget}\" is not a number"));
            continue;
        };
        let length = longest(file, message, english);
        if length > budget {
            problems.push(format!("{at}: {length} characters, at most {budget}"));
        }
    }
    problems
}

fn k12_no_markup(catalog: &Catalog) -> Problems {
    let mut problems = vec![];
    for (file, message, english) in catalog.with_english() {
        let has = |m: &Message<String>, c: char| {
            expand(m, &|_| String::new()).iter().any(|t| t.contains(c))
        };
        for c in ['<', '>', '&'] {
            let allowed = c == '&' && has(english, c);
            if has(message, c) && !allowed {
                problems.push(format!("{}: contains {c}", file.at(&message.id.name)));
            }
        }
    }
    problems
}

const USAGE_TEXTS: [(&str, &str); 3] = [
    (
        "NSInputMonitoringUsageDescription",
        "macos-usage-input-monitoring",
    ),
    ("NSAppleEventsUsageDescription", "macos-usage-apple-events"),
    (
        "NSLocalNetworkUsageDescription",
        "macos-usage-local-network",
    ),
];

/// `read` returns the contents of `<tag>.lproj/InfoPlist.strings`.
fn k13_usage_texts(catalog: &Catalog, read: impl Fn(Language) -> Option<String>) -> Problems {
    let mut problems = vec![];
    for lang in Language::ALL {
        let place = format!("{}.lproj/InfoPlist.strings", lang.tag());
        let Some(strings) = read(lang) else {
            problems.push(format!("{place}: missing"));
            continue;
        };
        let lines: Vec<_> = strings.lines().map(parse_strings_line).collect();
        if lines.len() != USAGE_TEXTS.len() || lines.contains(&None) {
            problems.push(format!(
                "{place}: must be three lines of \"name\" = \"text\";"
            ));
        }
        for (name, key) in USAGE_TEXTS {
            let text = catalog
                .find(lang, key)
                .and_then(|m| expand(m, &|_| String::new()).pop());
            let own = lines.iter().flatten().find(|(n, _)| n == name);
            if text.is_none() || own.map(|(_, v)| v) != text.as_ref() {
                problems.push(format!("{place}: {name} differs from {key} in shell.ftl"));
            }
        }
    }
    problems
}

/// Part of K13: `CFBundleLocalizations` in the property list has exactly the
/// languages there are.
fn bundle_languages(plist: &str) -> Problems {
    let array = plist
        .split_once("<key>CFBundleLocalizations</key>")
        .and_then(|(_, rest)| rest.trim_start().strip_prefix("<array>"))
        .and_then(|rest| rest.split_once("</array>"));
    let Some((array, _)) = array else {
        return vec!["CFBundleLocalizations: missing".into()];
    };
    let mut listed: Vec<&str> = array
        .split("<string>")
        .skip(1)
        .filter_map(|s| s.split_once("</string>"))
        .map(|(tag, _)| tag.trim())
        .collect();
    let mut wanted = Language::ALL.map(Language::tag);
    listed.sort_unstable();
    wanted.sort_unstable();
    if listed == wanted {
        return vec![];
    }
    vec![format!(
        "CFBundleLocalizations: has {listed:?}, the languages are {wanted:?}"
    )]
}

/// `"name" = "text";`
fn parse_strings_line(line: &str) -> Option<(String, String)> {
    fn quoted(s: &str) -> Option<(String, &str)> {
        let s = s.trim_start().strip_prefix('"')?;
        let mut text = String::new();
        let mut chars = s.char_indices();
        while let Some((i, c)) = chars.next() {
            match c {
                '"' => return Some((text, &s[i + 1..])),
                '\\' => match chars.next()?.1 {
                    'n' => text.push('\n'),
                    c @ ('"' | '\\') => text.push(c),
                    _ => return None,
                },
                c => text.push(c),
            }
        }
        None
    }
    let (name, rest) = quoted(line)?;
    let (text, rest) = quoted(rest.trim_start().strip_prefix('=')?)?;
    (rest.trim() == ";").then_some((name, text))
}

/// English messages are explained; other languages have no such comments.
fn k14_comments(catalog: &Catalog) -> Problems {
    let mut problems = vec![];
    for (file, message) in catalog.messages() {
        let at = file.at(&message.id.name);
        let lines = message.comment.iter().flat_map(|c| &c.content);
        if file.lang != Language::En {
            if message.comment.is_some() {
                problems.push(format!("{at}: comments belong in the English file"));
            }
            continue;
        }
        let mut explained = false;
        for line in lines.map(|l| l.trim()) {
            if line.starts_with("max-chars:") || line.starts_with("plural:") {
                continue;
            }
            // A misspelled instruction would silently do nothing.
            let word = line.split([':', ' ', '=']).next().unwrap_or_default();
            if ["max-char", "max-chars", "maxchars", "plural", "plurals"]
                .contains(&word.to_lowercase().as_str())
            {
                problems.push(format!("{at}: cannot read \"{line}\""));
            }
            explained |= !line.is_empty();
        }
        if !explained {
            problems.push(format!("{at}: no comment for translators"));
        }
    }
    problems
}

/// Format every message with a number for several values, with the engine.
fn numbers_appear(catalog: &Catalog) -> Problems {
    const VALUES: [usize; 9] = [0, 1, 2, 3, 5, 11, 21, 22, 101];
    let mut problems = vec![];
    for lang in Language::ALL {
        let plurals = Plurals::new(lang);
        let bundle = |lang: Language| {
            let own = catalog.0.iter().filter(|f| f.lang == lang);
            crate::build_bundle(lang, &own.map(|f| f.source.as_str()).collect::<Vec<_>>())
        };
        let (own_bundle, en_bundle) = (bundle(lang), bundle(Language::En));
        for (file, message, english) in catalog.with_english() {
            if file.lang != lang {
                continue;
            }
            let key = message.id.name.as_str();
            let at = file.at(key);
            let variables = parts(english).variables;
            let quantities = quantities(english);
            for variable in &quantities {
                // Other variables get values without the digits looked for.
                let args = |value: usize| {
                    let mut args = FluentArgs::new();
                    for v in &variables {
                        if v == variable {
                            args.set(*v, value);
                        } else if quantities.contains(v) {
                            args.set(*v, 777);
                        } else {
                            args.set(*v, "x");
                        }
                    }
                    args
                };
                let shown = |bundle, value: usize| {
                    crate::format(bundle, key, Some(&args(value))).map(|(text, errors)| {
                        let found = text.contains(&value.to_string());
                        (found, text, errors)
                    })
                };
                let english_shows = shown(&en_bundle, 5).is_some_and(|(found, _, _)| found);
                let own_branches = number_branches(message);
                for value in VALUES {
                    let Some((found, text, errors)) = shown(&own_bundle, value) else {
                        continue;
                    };
                    if !errors.is_empty() {
                        problems.push(format!("{at}: ${variable} = {value}: {errors:?}"));
                    }
                    // "one computer" may be spelled out where the branch
                    // stands for that number only.
                    let exact = plurals.is_alone(value)
                        || own_branches.contains(&(*variable, value.to_string().as_str()));
                    if english_shows && !found && !exact {
                        problems.push(format!("{at}: ${variable} = {value} gives \"{text}\""));
                    }
                }
            }
        }
    }
    problems
}

// ---- K11 ----

/// Texts left in a `.ui` file.
fn k11_ui_file(name: &str, source: &str) -> Problems {
    source::ui_texts(source)
        .into_iter()
        .map(|problem| format!("{name}: {problem}"))
        .collect()
}

// ---- Tests on the shipped files ----

fn assert_none(problems: Problems) {
    assert!(
        problems.is_empty(),
        "{} problem(s):\n{}",
        problems.len(),
        problems.join("\n")
    );
}

/// The workspace, or `None` when the test program runs on another computer
/// than the one it was built on, or from the published package alone.
fn workspace() -> Option<PathBuf> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent()?;
    if !root.join("roamkey-gtk").is_dir() {
        eprintln!("skipped: no source code here");
        return None;
    }
    Some(root.to_owned())
}

fn code_uses() -> Option<source::Uses> {
    let root = workspace()?;
    let mut uses = source::Uses::default();
    for dir in ["roamkey-gtk/src", "roamkey/src"] {
        let files = source::read_dir(&root.join(dir), "rs");
        assert!(!files.is_empty(), "no code in {dir}");
        uses.add_files(&files);
    }
    assert!(!uses.keys.is_empty(), "no tr! calls found");
    Some(uses)
}

#[test]
fn k01_files_parse() {
    let catalog = Catalog::shipped();
    assert_eq!(catalog.0.len(), 18 * 7);
    assert_none(k01_parses(&catalog));
}

#[test]
fn k02_languages_have_the_same_keys() {
    let catalog = Catalog::shipped();
    assert!(!catalog.english_keys().is_empty());
    assert_none(k02_same_keys(&catalog));
    assert_none(key_names(&catalog));
}

#[test]
fn k03_keys_in_the_code_exist() {
    if let Some(uses) = code_uses() {
        assert_none(k03_used_keys_exist(&Catalog::shipped(), &uses));
    }
}

#[test]
fn k04_every_key_is_used() {
    if let Some(uses) = code_uses() {
        assert_none(k04_keys_are_used(&Catalog::shipped(), &uses));
    }
}

#[test]
fn k05_variables_match() {
    assert_none(k05_same_variables(&Catalog::shipped()));
}

#[test]
fn k05_code_passes_the_variables() {
    if let Some(uses) = code_uses() {
        assert!(uses.calls.iter().any(|(_, passed, _)| !passed.is_empty()));
        assert_none(passed_variables(&Catalog::shipped(), &uses));
    }
}

#[test]
fn k06_plural_forms_are_complete() {
    assert_none(k06_plurals(&Catalog::shipped()));
}

#[test]
fn k06_numbers_appear_in_the_text() {
    assert_none(numbers_appear(&Catalog::shipped()));
}

#[test]
fn k07_nothing_is_left_in_english() {
    assert_none(k07_translated(&Catalog::shipped(), &Glossary::shipped()));
}

#[test]
fn k08_terms_are_consistent() {
    let (catalog, glossary) = (Catalog::shipped(), Glossary::shipped());
    assert_none(glossary.problems(&catalog.english_keys()));
    assert_none(k08_terms(&catalog, &glossary));
}

#[test]
fn k09_brand_name_is_right() {
    assert_none(k09_brand(&Catalog::shipped()));
}

#[test]
fn k10_texts_fit() {
    assert_none(k10_length(&Catalog::shipped()));
}

#[test]
fn k11_ui_files_have_no_text() {
    let Some(root) = workspace() else { return };
    let files = source::read_dir(&root.join("roamkey-gtk/resources"), "ui");
    assert!(!files.is_empty());
    let problems = files
        .iter()
        .flat_map(|(path, text)| k11_ui_file(&path.display().to_string(), text));
    assert_none(problems.collect());
}

#[test]
fn k12_texts_have_no_markup() {
    assert_none(k12_no_markup(&Catalog::shipped()));
}

#[test]
fn k13_macos_usage_texts_match() {
    let Some(root) = workspace() else { return };
    assert_none(k13_usage_texts(&Catalog::shipped(), |lang| {
        let dir = root.join(format!("build-aux/macos/{}.lproj", lang.tag()));
        std::fs::read_to_string(dir.join("InfoPlist.strings")).ok()
    }));
}

#[test]
fn k13_bundle_lists_the_languages() {
    let Some(root) = workspace() else { return };
    let plist = std::fs::read_to_string(root.join("build-aux/macos-lsui-element.plist")).unwrap();
    assert_none(bundle_languages(&plist));
}

#[test]
fn k14_english_is_explained() {
    assert_none(k14_comments(&Catalog::shipped()));
}

// ---- Tests that the checks find what they should ----

mod examples {
    use super::*;
    use Language::*;

    /// Each expected text must be part of its own problem line, in order.
    #[track_caller]
    fn assert_finds(problems: Problems, expected: &[&str]) {
        let matches = problems.len() == expected.len()
            && problems.iter().zip(expected).all(|(p, e)| p.contains(e));
        assert!(matches, "expected {expected:#?}, found {problems:#?}");
    }

    fn uses(code: &str) -> source::Uses {
        let mut uses = source::Uses::default();
        uses.add_files(&[(PathBuf::from("src/a.rs"), code.to_owned())]);
        uses
    }

    #[test]
    fn k01() {
        let bad = Catalog::example(&[(En, "ok = x\nbroken\n"), (De, "\u{feff}a = b\n")]);
        let found = k01_parses(&bad);
        assert!(found.iter().any(|p| p.starts_with("en/main.ftl: line 2")));
        assert!(found.iter().any(|p| p.contains("de/main.ftl: has a byte")));
        assert_finds(
            k01_parses(&Catalog::example(&[(En, "-t = x\na = b\n    .c = d\n")])),
            &["-t: no terms", "a: must have a text"],
        );
    }

    #[test]
    fn k02() {
        let en = "a = A\nb = B\n";
        assert_finds(
            k02_same_keys(&Catalog::example(&[
                (En, en),
                (De, "a = x\na = y\nc = z\n"),
            ])),
            &[
                "de/main.ftl: a: defined twice",
                "de/main.ftl: c: not in the English file",
                "de/main.ftl: b: missing",
            ],
        );
        assert_finds(
            key_names(&Catalog::example(&[(
                En,
                "home-x = x\nfoo = x\ntray-x = x\n",
            )])),
            &["foo: unknown", "tray-x: unknown"],
        );
    }

    #[test]
    fn k03() {
        let catalog = Catalog::example(&[(En, "home-a = A\n")]);
        let code = r#"
            fn f() {
                tr!("home-a");
                tr!(
                    "other-key",
                    name = "x"
                );
                roamkey_i18n::tr!(if x { "home-a" } else { "third" });
                bind(&label, "label", "fourth");
                bind_string_list(&list, &["home-a", "fifth"]);
                socket.bind("0.0.0.0:0");
                item("home-gone", "tile-name");
                // tr!("comment")
            }
            #[cfg(test)]
            mod tests { fn t() { tr!("home-test"); } }
        "#;
        assert_finds(
            k03_used_keys_exist(&catalog, &uses(code)),
            &[
                "a.rs:5: key \"other-key\"",
                "\"third\"",
                "\"fourth\"",
                "\"fifth\"",
                "a.rs:12: \"home-gone\" looks like",
            ],
        );
    }

    #[test]
    fn k04() {
        let en = "home-a = A\nhome-b = B\nhome-c = C\nmacos-usage-x = X\n";
        let code = r#"
            const K: &str = "home-a";
            fn f() { log("home-b is part of a longer text"); }
            #[cfg(test)]
            fn t() { tr!("home-c"); }
        "#;
        assert_finds(
            k04_keys_are_used(&Catalog::example(&[(En, en)]), &uses(code)),
            &["en/main.ftl: home-b", "en/main.ftl: home-c"],
        );
    }

    #[test]
    fn k05() {
        let en = "a = { $name } and { $n }\nb = { $n ->\n [one] x\n *[other] { $n } y\n }\n";
        let de = "a = { $name }\nb = { app } { $n }\n";
        assert_finds(
            k05_same_variables(&Catalog::example(&[(En, en), (De, de)])),
            &["de/main.ftl: a: uses", "de/main.ftl: b: not allowed"],
        );
    }

    #[test]
    fn k05_branches() {
        // English shows $name in every branch of `a`, in one of `b`.
        let en = "a = { $n ->\n [0] { $name }\n *[other] { $n } { $name }\n }\n\
                  b = { $n ->\n [0] { $name }\n *[other] { $n }\n }\n";
        let check = |text: &str| k05_same_variables(&Catalog::example(&[(En, en), (De, text)]));
        assert_finds(check(en), &[]);
        // Numbers may be missing in a branch.
        assert_finds(
            check(
                "a = { $n ->\n [0] { $name }\n [one] { $name }\n *[other] { $n } { $name }\n }\n",
            ),
            &[],
        );
        assert_finds(
            check("a = { $n ->\n [0] { $name }\n [one] x\n *[other] { $n } { $name }\n }\n"),
            &["de/main.ftl: a: $name is missing in a branch"],
        );
    }

    #[test]
    fn k05_passed() {
        let en = "a = A\nb = { $n } { $name }\n";
        let code = r#"
            fn f() {
                tr!("a");
                tr!("b", n = g(1, 2), name = "x",);
                tr!(if x { "b" } else { "a" }, n = 1, name = x == y);
                tr!("b", count = 3, name = "x");
                tr!("b", n = 3);
                tr!("b");
                tr!(key, n = 3);
                translate("b", Some(&args));
                tr!("gone", n = 3);
            }
        "#;
        assert_finds(
            passed_variables(&Catalog::example(&[(En, en)]), &uses(code)),
            &[
                "a.rs:5: \"a\" gets variables {\"n\", \"name\"}, the message uses {}",
                "a.rs:6: \"b\" gets variables {\"count\", \"name\"}",
                "a.rs:7: \"b\" gets variables {\"n\"}",
                "a.rs:8: \"b\" gets variables {}",
            ],
        );
    }

    #[test]
    fn k06() {
        let check =
            |lang, en: &str, text: &str| k06_plurals(&Catalog::example(&[(En, en), (lang, text)]));
        let en = "a = { $n ->\n [one] { $n } x\n *[other] { $n } y\n }\n";
        assert_finds(check(En, "b = b\n", en), &[]);
        let full =
            "a = { $n ->\n [one] { $n }\n [few] { $n }\n [many] { $n }\n *[other] { $n }\n }\n";
        assert_finds(check(Ru, en, full), &[]);
        assert_finds(
            check(Ru, en, &full.replace(" [few] { $n }\n", "")),
            &["[few] is missing"],
        );
        let default_many = "a = { $n ->\n [one] { $n }\n [few] { $n }\n *[many] { $n }\n }\n";
        assert_finds(check(Ru, en, default_many), &[]);
        assert_finds(
            check(De, en, default_many),
            &["[few] is never", "[many] is never", "[other] is missing"],
        );
        // One form is enough for Chinese, and branching is allowed.
        assert_finds(check(ZhHans, en, "a = { $n }\n"), &[]);
        assert_finds(
            check(ZhHant, en, "a = { $n ->\n *[other] { $n }\n }\n"),
            &[],
        );
        assert_finds(check(PtBr, en, "a = { $n }\n"), &["must branch on one of"]);
        // Either of two numbers may be branched on.
        let two = "a = { $m ->\n [one] { $n } { $m }\n *[other] { $n } { $m }\n }\n";
        assert_finds(check(De, two, &two.replace("$m ->", "$n ->")), &[]);

        // Number branches are kept, and do not stand for a category.
        let en = "a = { $n ->\n [1] next\n *[other] { $n } y\n }\n";
        assert_finds(check(De, en, en), &[]);
        assert_finds(check(Ru, en, en), &["[few] is", "[many] is", "[one] is"]);
        let without = "a = { $n ->\n [one] { $n }\n *[other] { $n }\n }\n";
        assert_finds(check(De, en, without), &["branch [1] on $n is missing"]);
        let shadowed = "a = { $n ->\n [one] { $n }\n [1] x\n *[other] { $n }\n }\n";
        assert_finds(check(De, en, shadowed), &["[1] must come before [one]"]);

        // The annotation covers what English does not show.
        let en = "# plural: n\na = { $n } connected\n";
        assert_finds(
            check(De, en, "a = { $n } verbunden\n"),
            &["must branch on $n"],
        );
        assert_finds(check(Ja, en, "a = { $n }\n"), &[]);
        assert_finds(
            check(De, "# plural: x\na = b\n", ""),
            &["\"plural: x\" is not"],
        );

        // Other choices need the same branches as in English.
        let en = "a = { $os ->\n [mac] x\n *[any] y\n }\n";
        assert_finds(
            check(De, en, &en.replace("mac", "win")),
            &["branches on $os differ"],
        );
    }

    #[test]
    fn k06_numbers() {
        let en = "a = { $n ->\n [one] { $n } x\n *[other] { $n } y\n }\n";
        let check = |lang, text: &str| numbers_appear(&Catalog::example(&[(En, en), (lang, text)]));
        // German "one" is 1 only; Russian "one" is also 21.
        let words =
            "a = { $n ->\n [one] one\n [few] { $n }\n [many] { $n }\n *[other] { $n }\n }\n";
        assert_finds(check(De, words), &[]);
        let found = check(Ru, words);
        assert!(
            found.iter().any(|p| p.contains("$n = 21 gives \"one\"")),
            "{found:?}"
        );
        assert!(!check(Fr, words).is_empty());
        assert!(check(De, "a = { $n } { $gone }\n")[0].contains("gone"));
    }

    #[test]
    fn k07() {
        let glossary = Glossary::parse(
            "[same_as_english]\na = [\"nl\"]\n[[term]]\nid = \"t\"\nnote = \"n\"\nen = []\n\
             [term.forms]\nru = [\"Control\"]\n",
        );
        let en = "a = Details\nos = macOS, Windows\nc = { $name } ({ $n })\nd = Press\n";
        let ru = "a = Details\nos = macOS, Windows\nc = { $name } ({ $n })\nd = Нажмите Control, RoamKey Settings\n";
        assert_finds(
            k07_translated(
                &Catalog::example(&[
                    (En, en),
                    (De, "a = Details\n"),
                    (Nl, "a = Details\n"),
                    (Ru, ru),
                ]),
                &glossary,
            ),
            &[
                "de/main.ftl: a: same",
                "ru/main.ftl: a: same",
                "ru/main.ftl: a: untranslated word \"Details\"",
                "ru/main.ftl: d: untranslated word \"Settings\"",
            ],
        );
        assert_finds(
            k07_translated(
                &Catalog::example(&[
                    (En, "a = RoamKey\n"),
                    (Fr, "a = RoamKey\n"),
                    (ZhHans, "a = RoamKey\n"),
                ]),
                &glossary,
            ),
            &[
                "zh-Hans/main.ftl: a: same",
                "zh-Hans/main.ftl: a: untranslated",
            ],
        );
    }

    #[test]
    fn k08() {
        let glossary = Glossary::parse(
            "[[term]]\nid = \"host\"\nnote = \"n\"\nen = [\"host\"]\nskip = [\"d\"]\n\
             [term.forms]\nde = [\"Haupt*\"]\nru = [\"основн* компьютер*\"]\nja = [\"ホスト\"]\n",
        );
        let en = "a = The Host.\nb = No hostname\nd = host\n";
        let check =
            |lang, text: &str| k08_terms(&Catalog::example(&[(En, en), (lang, text)]), &glossary);
        assert_finds(check(De, "a = Der Hauptcomputer\nb = x\nd = x\n"), &[]);
        assert_finds(
            check(De, "a = Der Überhaupt\n"),
            &["de/main.ftl: a: \"host\" must be"],
        );
        assert_finds(check(Ru, "a = с основным (моим) компьютером\n"), &[]);
        assert_finds(check(Ru, "a = компьютер основной\n"), &["ru/main.ftl: a"]);
        assert_finds(check(Ja, "a = このホストです\n"), &[]);
    }

    #[test]
    fn k08_glossary() {
        let shipped = Glossary::shipped();
        let problems = shipped.problems(&BTreeSet::new());
        assert!(problems.iter().any(|p| p.contains("skip: unknown key")));
        let glossary = Glossary::parse(
            "[same_as_english]\na = [\"xx\"]\n[[term]]\nid = \"t\"\nnote = \"\"\nen = [\"t\"]\n[term.forms]\n",
        );
        let problems = glossary.problems(&BTreeSet::from(["a"]));
        assert_eq!(problems.len(), 1 + 1 + 18, "{problems:?}");
    }

    #[test]
    fn k09() {
        let files = [
            (En, "a = Open RoamKey\nb = x\n"),
            (ZhHans, "a = 打开漫鍵\n"),
            (ZhHant, "a = 開啟漫鍵\n"),
            (De, "a = Öffnen\nb = 漫键\n"),
        ];
        assert_finds(
            k09_brand(&Catalog::example(&files)),
            &[
                "zh-Hans/main.ftl: a: must contain 漫键",
                "zh-Hans/main.ftl: a: must not contain 漫鍵",
                "de/main.ftl: a: must contain RoamKey",
                "de/main.ftl: b: must not contain 漫键",
            ],
        );
    }

    #[test]
    fn k10() {
        // A number counts 3, a name 6; every branch counts.
        let en = "# max-chars: 10\na = { $n }x\n# max-chars: 6\nb = { $name }\n# max-chars: ten\nc = x\n";
        let de = "a = { $n ->\n [one] x\n *[other] { $n } 5678901\n }\nb = { $name }x\n";
        assert_finds(
            k10_length(&Catalog::example(&[
                (En, en),
                (De, de),
                (Ar, "b = { $name }\n"),
            ])),
            &[
                "en/main.ftl: c: \"max-chars: ten\"",
                "de/main.ftl: a: 11 characters, at most 10",
                "de/main.ftl: b: 7",
                "ar/main.ftl: b: 8",
            ],
        );
    }

    #[test]
    fn k11() {
        let ui = r#"<interface>
            <property name="label">4252</property>
            <property name="label">…</property>
            <property name="placeholder-text">192.0.2.1</property>
            <property name="icon-name">go-next</property>
            <property name="tooltip_text">Enable</property>
            <property name="title" translatable="yes"></property>
            <items><item>Left</item><item>—</item></items>
            <!-- <property name="label">Old</property> -->
            <property name="label">
              Two lines
            </property>
        </interface>"#;
        assert_finds(
            k11_ui_file("a.ui", ui),
            &[
                "a.ui: line 6: \"Enable\"",
                "line 7: translatable",
                "line 8: \"Left\"",
                "line 10: \"Two lines\"",
            ],
        );
    }

    #[test]
    fn k12() {
        let files = [
            (En, "a = R & D\nb = x\nc = <b>\n"),
            (De, "a = F & E\nb = x & y\n"),
        ];
        assert_finds(
            k12_no_markup(&Catalog::example(&files)),
            &[
                "en/main.ftl: c: contains <",
                "en/main.ftl: c: contains >",
                "de/main.ftl: b: contains &",
            ],
        );
    }

    #[test]
    fn k13() {
        let en = "macos-usage-input-monitoring = Say \"hi\"\nmacos-usage-apple-events = B\n\
                  macos-usage-local-network = N\n";
        let files = Language::ALL.map(|lang| File::parse(lang, "shell", en));
        let catalog = Catalog(files.into());
        let good = "\"NSInputMonitoringUsageDescription\" = \"Say \\\"hi\\\"\";\n\
                    \"NSAppleEventsUsageDescription\" = \"B\";\n\
                    \"NSLocalNetworkUsageDescription\" = \"N\";\n";
        assert_finds(k13_usage_texts(&catalog, |_| Some(good.into())), &[]);
        assert_finds(
            k13_usage_texts(&catalog, |lang| (lang != En).then(|| good.into())),
            &["en.lproj/InfoPlist.strings: missing"],
        );
        assert_finds(
            k13_usage_texts(&catalog, |lang| {
                Some(if lang == En {
                    good.replace("\"B\"", "\"C\"") + "junk\n"
                } else {
                    good.into()
                })
            }),
            &[
                "must be three lines",
                "NSAppleEventsUsageDescription differs",
            ],
        );
    }

    #[test]
    fn k13_languages() {
        let plist = |tags: &[&str]| {
            let tags: String = tags
                .iter()
                .map(|t| format!("<string>{t}</string>\n"))
                .collect();
            format!(
                "<key>A</key><true/>\n<key>CFBundleLocalizations</key>\n<array>\n{tags}</array>\n"
            )
        };
        let mut tags = Language::ALL.map(Language::tag).to_vec();
        assert_finds(bundle_languages(&plist(&tags)), &[]);
        tags.push("xx");
        assert_finds(bundle_languages(&plist(&tags)), &["\"xx\""]);
        assert_finds(
            bundle_languages(&plist(&tags[1..18])),
            &["CFBundleLocalizations: has"],
        );
        assert_finds(
            bundle_languages("<dict/>"),
            &["CFBundleLocalizations: missing"],
        );
    }

    #[test]
    fn k14() {
        let en = "# Said here.\n# max-chars: 9\na = x\n# max-chars: 9\nb = x\nc = x\n# Said.\n# plurals: n\nd = x\n";
        assert_finds(
            k14_comments(&Catalog::example(&[(En, en), (De, "# Nein\na = x\n")])),
            &[
                "b: no comment",
                "c: no comment",
                "d: cannot read",
                "de/main.ftl: a: comments belong",
            ],
        );
    }
}
