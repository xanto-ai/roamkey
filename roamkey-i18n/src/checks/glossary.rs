//! `glossary.toml`: the fixed translations of the main terms.

use std::collections::{BTreeMap, BTreeSet};

use serde::Deserialize;

use super::Problems;
use crate::Language;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Glossary {
    /// Key to the languages where the text may be the same as in English.
    #[serde(default)]
    same_as_english: BTreeMap<String, Vec<String>>,
    term: Vec<Term>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Term {
    pub id: String,
    note: String,
    en: Vec<String>,
    #[serde(default)]
    skip: Vec<String>,
    forms: BTreeMap<String, Vec<String>>,
}

impl Glossary {
    pub fn shipped() -> Glossary {
        Glossary::parse(include_str!("../../glossary.toml"))
    }

    pub fn parse(source: &str) -> Glossary {
        toml::from_str(source).unwrap_or_else(|e| panic!("glossary.toml: {e}"))
    }

    /// Incomplete entries, and keys that no longer exist.
    pub fn problems(&self, english_keys: &BTreeSet<&str>) -> Problems {
        let mut problems = vec![];
        for (key, langs) in &self.same_as_english {
            if !english_keys.contains(key.as_str())
                || langs.iter().any(|l| Language::from_tag(l).is_none())
            {
                problems.push(format!("same_as_english: {key}: unknown key or language"));
            }
        }
        for term in &self.term {
            if term.note.is_empty() || term.en.is_empty() {
                problems.push(format!("{}: note or en is empty", term.id));
            }
            for key in &term.skip {
                if !english_keys.contains(key.as_str()) {
                    problems.push(format!("{}: skip: unknown key {key}", term.id));
                }
            }
            for lang in Language::ALL {
                if term.forms(lang).iter().all(|f| f.trim().is_empty()) {
                    problems.push(format!("{}: no forms for {}", term.id, lang.tag()));
                }
            }
            for tag in term.forms.keys() {
                if Language::ALL.iter().all(|l| l.tag() != tag) {
                    problems.push(format!("{}: unknown language {tag}", term.id));
                }
            }
        }
        problems
    }

    pub fn may_equal_english(&self, key: &str, lang: Language) -> bool {
        self.same_as_english
            .get(key)
            .is_some_and(|langs| langs.iter().any(|l| l == lang.tag()))
    }

    /// Words in Latin letters that are correct in `lang`, in lower case.
    pub fn ascii_words(&self, lang: Language) -> BTreeSet<String> {
        self.term
            .iter()
            .flat_map(|t| t.forms(lang))
            .flat_map(|form| form.split(|c: char| !c.is_ascii_alphabetic()))
            .map(str::to_lowercase)
            .collect()
    }

    /// Terms that appear in any of the English `texts` of `key`.
    pub fn terms_in(&self, key: &str, texts: &[String]) -> Vec<&Term> {
        self.term
            .iter()
            .filter(|t| !t.skip.iter().any(|k| k == key))
            .filter(|t| {
                t.en.iter()
                    .any(|en| texts.iter().any(|text| has_phrase(text, en)))
            })
            .collect()
    }
}

impl Term {
    pub fn forms(&self, lang: Language) -> &[String] {
        self.forms.get(lang.tag()).map_or(&[], Vec::as_slice)
    }

    pub fn is_in(&self, lang: Language, texts: &[String]) -> bool {
        use Language::*;
        let by_word = !matches!(lang, ZhHans | ZhHant | Ja | Ko);
        self.forms(lang)
            .iter()
            .any(|form| texts.iter().any(|text| has_form(text, form, by_word)))
    }
}

/// Lower case, without Arabic vowel signs and the dot that lower-casing
/// adds to a Turkish capital "İ".
fn fold(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .filter(|c| !matches!(c, '\u{64b}'..='\u{652}' | '\u{307}'))
        .collect()
}

fn words(s: &str) -> Vec<String> {
    // Devanagari nukta and virama, and combining accents, are inside words.
    let inside =
        |c: char| c.is_alphanumeric() || matches!(c, '\u{93c}' | '\u{94d}' | '\u{300}'..='\u{36f}');
    fold(s)
        .split(|c| !inside(c))
        .filter(|w| !w.is_empty())
        .map(str::to_owned)
        .collect()
}

/// The words of `phrase`, next to each other. A phrase without any word
/// (quotation marks) is looked up as it is.
fn has_phrase(text: &str, phrase: &str) -> bool {
    let phrase_words = words(phrase);
    if phrase_words.is_empty() {
        return text.contains(phrase);
    }
    words(text)
        .windows(phrase_words.len())
        .any(|w| w == phrase_words)
}

/// The parts of `form` in order, anything in between. `*` at either end of
/// a part accepts more letters there.
fn has_form(text: &str, form: &str, by_word: bool) -> bool {
    if !by_word || words(form).is_empty() {
        let text = fold(text);
        let mut rest = text.as_str();
        return form.split_whitespace().all(|part| {
            let part = fold(part.trim_matches('*'));
            match rest.find(&part) {
                Some(at) => {
                    rest = &rest[at + part.len()..];
                    true
                }
                None => false,
            }
        });
    }
    let text = words(text);
    let mut rest = text.iter();
    form.split_whitespace().all(|part| {
        let (open_start, open_end) = (part.starts_with('*'), part.ends_with('*'));
        // Hyphens and the like split a part into several words.
        let part_words = words(part);
        let last = part_words.len().saturating_sub(1);
        part_words.iter().enumerate().all(|(i, word)| {
            let (start, end) = (open_start && i == 0, open_end && i == last);
            rest.any(|w| match (start, end) {
                (false, false) => w == word,
                (false, true) => w.starts_with(word.as_str()),
                (true, false) => w.ends_with(word.as_str()),
                (true, true) => w.contains(word.as_str()),
            })
        })
    })
}

#[test]
fn forms_match_inflected_words() {
    assert!(has_form("İzin Ver", "izin ver", true));
    assert!(has_form("الجهاز المتحكم به", "الجهاز المتحكَّم به", true));
    assert!(has_form("मुख्य कंप्यूटर से", "मुख्य कंप्यूटर", true));
    assert!(has_form("للجهاز الرئيسي", "*جهاز *رئيسي", true));
    assert!(has_form("„Büro“", "„ “", true));
    assert!(!has_form("„Büro”", "„ “", true));
    assert!(!has_form("Pano", "pan", true));
    assert!(has_phrase("Controlled computer.", "controlled computer"));
    assert!(!has_phrase(
        "Controlled by a computer",
        "controlled computer"
    ));
}
