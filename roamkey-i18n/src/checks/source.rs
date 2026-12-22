//! Reads the Rust code for the keys it uses, and `.ui` files for texts.

use std::{
    collections::BTreeSet,
    net::IpAddr,
    path::{Path, PathBuf},
};

/// All files with this extension below `dir`.
pub fn read_dir(dir: &Path, extension: &str) -> Vec<(PathBuf, String)> {
    let mut files = vec![];
    let mut dirs = vec![dir.to_owned()];
    while let Some(dir) = dirs.pop() {
        let entries = std::fs::read_dir(&dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display()));
        for path in entries.map(|e| e.unwrap().path()) {
            if path.is_dir() {
                dirs.push(path);
            } else if path.extension().is_some_and(|e| e == extension) {
                let text = std::fs::read_to_string(&path).unwrap();
                files.push((path, text));
            }
        }
    }
    files.sort();
    files
}

// ---- Rust ----

#[derive(Default)]
pub struct Uses {
    /// Keys passed directly to `tr!`, `bind` and the like, with the place.
    pub keys: Vec<(String, String)>,
    /// Keys written directly in `tr!`, with the names of the variables passed
    /// and the place.
    pub calls: Vec<(String, BTreeSet<String>, String)>,
    /// Every string outside test code, with the place.
    pub literals: Vec<(String, String)>,
}

impl Uses {
    pub fn add_files(&mut self, files: &[(PathBuf, String)]) {
        let mut test_modules = BTreeSet::new();
        let mut code = vec![];
        for (path, source) in files {
            let mut tokens = tokenize(source);
            for name in remove_tests(&mut tokens) {
                let dir = match path.file_stem().and_then(|s| s.to_str()) {
                    Some("lib" | "main" | "mod") => path.parent().unwrap().to_owned(),
                    _ => path.with_extension(""),
                };
                test_modules.insert(dir.join(format!("{name}.rs")));
                test_modules.insert(dir.join(name));
            }
            code.push((path, tokens));
        }
        for (path, tokens) in code {
            if path.ancestors().any(|p| test_modules.contains(p)) {
                continue;
            }
            let place = |line: usize| format!("{}:{line}", path.display());
            for token in &tokens {
                if let Kind::Str(text) = &token.kind {
                    self.literals.push((text.clone(), place(token.line)));
                }
            }
            for (key, line, variables) in direct_keys(&tokens) {
                if let Some(variables) = variables {
                    self.calls.push((key.clone(), variables, place(line)));
                }
                self.keys.push((key, place(line)));
            }
        }
    }
}

#[derive(Debug, PartialEq)]
enum Kind {
    Word(String),
    Str(String),
    Punct(char),
}

struct Token {
    kind: Kind,
    line: usize,
}

impl Token {
    fn is(&self, c: char) -> bool {
        self.kind == Kind::Punct(c)
    }

    fn word(&self) -> Option<&str> {
        match &self.kind {
            Kind::Word(w) => Some(w),
            _ => None,
        }
    }

    /// +1 for an opening bracket, -1 for a closing one.
    fn nesting(&self) -> isize {
        match self.kind {
            Kind::Punct('(' | '[' | '{') => 1,
            Kind::Punct(')' | ']' | '}') => -1,
            _ => 0,
        }
    }
}

/// Words, strings and punctuation; comments and character literals are
/// dropped.
fn tokenize(source: &str) -> Vec<Token> {
    let chars: Vec<char> = source.chars().collect();
    let at = |i: usize| chars.get(i).copied().unwrap_or('\0');
    let is_word = |c: char| c == '_' || c.is_alphanumeric();
    let mut tokens = vec![];
    let (mut i, mut line) = (0, 1);
    while i < chars.len() {
        let (start, start_line) = (i, line);
        let c = chars[i];
        let mut kind = None;
        if c == '/' && at(i + 1) == '/' {
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
        } else if c == '/' && at(i + 1) == '*' {
            let mut depth = 0;
            loop {
                match (at(i), at(i + 1)) {
                    ('/', '*') => (depth, i) = (depth + 1, i + 2),
                    ('*', '/') => (depth, i) = (depth - 1, i + 2),
                    _ => i += 1,
                }
                if depth == 0 || i >= chars.len() {
                    break;
                }
            }
        } else if c == '"' {
            let mut text = String::new();
            i += 1;
            while i < chars.len() && chars[i] != '"' {
                if chars[i] != '\\' {
                    text.push(chars[i]);
                    i += 1;
                } else if at(i + 1) == '\n' {
                    i += 2;
                    while at(i).is_whitespace() {
                        i += 1;
                    }
                } else {
                    // Keys have no escapes; keep the character as it is.
                    text.push(at(i + 1));
                    i += 2;
                }
            }
            i += 1;
            kind = Some(Kind::Str(text));
        } else if c == '\'' {
            if at(i + 1) == '\\' {
                i += 3;
                while i < chars.len() && chars[i] != '\'' {
                    i += 1;
                }
                i += 1;
            } else if at(i + 2) == '\'' {
                i += 3;
            } else {
                // A lifetime.
                i += 1;
            }
        } else if is_word(c) {
            while is_word(at(i)) {
                i += 1;
            }
            let word: String = chars[start..i].iter().collect();
            let hashes = chars[i..].iter().take_while(|c| **c == '#').count();
            if ["r", "br", "cr"].contains(&word.as_str()) && at(i + hashes) == '"' {
                i += hashes + 1;
                let text_start = i;
                let closes = |i: usize| at(i) == '"' && (1..=hashes).all(|h| at(i + h) == '#');
                while i < chars.len() && !closes(i) {
                    i += 1;
                }
                kind = Some(Kind::Str(
                    chars[text_start..i.min(chars.len())].iter().collect(),
                ));
                i += hashes + 1;
            } else {
                kind = Some(Kind::Word(word));
            }
        } else {
            i += 1;
            if !c.is_whitespace() {
                kind = Some(Kind::Punct(c));
            }
        }
        i = i.min(chars.len());
        line += chars[start..i].iter().filter(|c| **c == '\n').count();
        if let Some(kind) = kind {
            tokens.push(Token {
                kind,
                line: start_line,
            });
        }
    }
    tokens
}

/// Index after the bracket that closes the one at `open`.
fn after_group(tokens: &[Token], open: usize) -> usize {
    let mut depth = 0;
    for (i, token) in tokens.iter().enumerate().skip(open) {
        depth += token.nesting();
        if depth == 0 {
            return i + 1;
        }
    }
    tokens.len()
}

/// Removes everything behind `#[cfg(test)]`, and returns the names of test
/// modules that are in files of their own.
fn remove_tests(tokens: &mut Vec<Token>) -> Vec<String> {
    let mut modules = vec![];
    let mut i = 0;
    while i < tokens.len() {
        let inner = tokens.get(i + 1).is_some_and(|t| t.is('!'));
        let open = i + 1 + usize::from(inner);
        if !tokens[i].is('#') || !tokens.get(open).is_some_and(|t| t.is('[')) {
            i += 1;
            continue;
        }
        let end = after_group(tokens, open);
        let words: Vec<&str> = tokens[open..end].iter().filter_map(Token::word).collect();
        let test_only = words.first() == Some(&"cfg")
            && words.contains(&"test")
            && !words.contains(&"not")
            && !words.contains(&"any");
        if !test_only {
            i = end;
            continue;
        }
        if inner {
            tokens.truncate(i);
            break;
        }
        // Other attributes of the same item.
        let mut item = end;
        while tokens.get(item).is_some_and(|t| t.is('#')) {
            item = after_group(tokens, item + 1);
        }
        let end = item_end(tokens, item);
        if let [.., m, name, semicolon] = &tokens[item..end] {
            if m.word() == Some("mod") && semicolon.is(';') {
                modules.extend(name.word().map(str::to_owned));
            }
        }
        tokens.drain(i..end);
    }
    modules
}

/// Index after the item, statement, field or match arm at `start`.
fn item_end(tokens: &[Token], start: usize) -> usize {
    const ITEMS: &[&str] = &[
        "pub", "fn", "mod", "struct", "enum", "union", "impl", "trait", "use", "const", "static",
        "type", "let", "unsafe", "async", "extern",
    ];
    // `pub` is also in front of fields, which end at a comma.
    let first = tokens[start.min(tokens.len())..]
        .iter()
        .take(6)
        .filter_map(Token::word)
        .find(|w| !["pub", "crate", "super", "self"].contains(w));
    let is_item = first.is_some_and(|w| ITEMS.contains(&w));
    let mut i = start;
    while i < tokens.len() {
        let token = &tokens[i];
        if token.is(';') || (token.is(',') && !is_item) {
            return i + 1;
        }
        match token.nesting() {
            1 => {
                let end = after_group(tokens, i);
                if token.is('{') {
                    return end;
                }
                i = end;
            }
            // End of the surrounding block.
            -1 => return i,
            _ => i += 1,
        }
    }
    i
}

/// Keys written directly in calls that take one, with the line and, for
/// `tr!`, the names of the variables passed.
fn direct_keys(tokens: &[Token]) -> Vec<(String, usize, Option<BTreeSet<String>>)> {
    let mut keys = vec![];
    for (i, token) in tokens.iter().enumerate() {
        let Some(name) = token.word() else { continue };
        let is_macro = tokens.get(i + 1).is_some_and(|t| t.is('!'));
        let open = i + 1 + usize::from(is_macro);
        let is_method = i > 0 && tokens[i - 1].is('.');
        if is_method || !tokens.get(open).is_some_and(|t| t.is('(')) {
            continue;
        }
        let args = arguments(&tokens[open + 1..after_group(tokens, open).max(open + 2) - 1]);
        let key = match (name, is_macro) {
            ("tr", true) | ("translate", false) => args.first(),
            ("translate_in" | "bind_string_list", false) => args.get(1),
            // Other functions called `bind` take a single address.
            ("bind", false) => args.get(2),
            _ => None,
        };
        let Some(key) = key else { continue };
        let variables = is_macro.then(|| {
            args[1..]
                .iter()
                .filter_map(|arg| match arg {
                    [name, equals, ..] if equals.is('=') => name.word().map(str::to_owned),
                    _ => None,
                })
                .collect::<BTreeSet<_>>()
        });
        let mut calls = 0;
        for (j, token) in key.iter().enumerate() {
            match &token.kind {
                Kind::Punct('(') => calls += 1,
                Kind::Punct(')') => calls -= 1,
                Kind::Str(text) if calls == 0 => {
                    // `match x { "pattern" => …`
                    let is_pattern = key.get(j + 1).is_some_and(|t| t.is('=') || t.is('|'));
                    if !is_pattern {
                        keys.push((text.clone(), token.line, variables.clone()));
                    }
                }
                _ => {}
            }
        }
    }
    keys
}

/// Splits at the commas outside any brackets.
fn arguments(tokens: &[Token]) -> Vec<&[Token]> {
    let mut depth = 0;
    tokens
        .split(|t| {
            depth += t.nesting();
            depth == 0 && t.is(',')
        })
        .collect()
}

// ---- .ui files ----

/// Texts that should come from the language files instead.
pub fn ui_texts(source: &str) -> Vec<String> {
    const PROPERTIES: &[&str] = &[
        "label",
        "title",
        "subtitle",
        "tooltip-text",
        "tooltip-markup",
        "placeholder-text",
        "description",
        "text",
    ];
    // Blank out comments, keeping the line numbers.
    let mut xml = source.to_owned();
    while let Some(start) = xml.find("<!--") {
        let end = xml[start..]
            .find("-->")
            .map_or(xml.len(), |e| start + e + 3);
        let lines = "\n".repeat(xml[start..end].matches('\n').count());
        xml.replace_range(start..end, &lines);
    }

    let mut problems = vec![];
    for (start, _) in xml.match_indices('<') {
        let line = xml[..start].matches('\n').count() + 1;
        let Some(end) = xml[start..].find('>').map(|e| start + e) else {
            break;
        };
        let tag = &xml[start + 1..end];
        if attribute(tag, "translatable").is_some() {
            problems.push(format!("line {line}: translatable attribute"));
        }
        let element = tag.split_whitespace().next().unwrap_or_default();
        let has_text = match element {
            "item" => true,
            "property" | "attribute" => attribute(tag, "name")
                .is_some_and(|name| PROPERTIES.contains(&name.replace('_', "-").as_str())),
            _ => false,
        };
        if !has_text || tag.ends_with('/') {
            continue;
        }
        let text = xml[end + 1..].split('<').next().unwrap_or_default().trim();
        let allowed = text.chars().all(|c| c.is_ascii_digit())
            || ["…", "—"].contains(&text)
            || text.parse::<IpAddr>().is_ok();
        if !allowed {
            problems.push(format!("line {line}: \"{text}\""));
        }
    }
    problems
}

fn attribute<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let rest = tag.split_once(&format!(" {name}=\""))?.1;
    rest.split_once('"').map(|(value, _)| value)
}

#[test]
fn test_code_is_removed() {
    let source = r##"
        struct S { #[cfg(test)] a: Map<A, B>, b: X<"kept1"> }
        #[cfg(all(test, unix))]
        #[allow(unused)]
        fn t<A, B>(x: [u8; 2]) { "gone" }
        #[cfg(not(test))] const K: &str = r#"kept2"#;
        #[cfg(test)] mod other;
        fn f<'a>(c: char) { let q = '"'; let e = '\''; /* "gone" /* */ */ g("kept\
            3"); }
        #[cfg(test)] const L: [&str; 1] = ["gone"];
        #[cfg(test)] pub(crate) mod t { const X: &str = "gone"; }
        const Z: &str = "kept4";
    "##;
    let mut tokens = tokenize(source);
    assert_eq!(remove_tests(&mut tokens), ["other"]);
    let strings: Vec<&str> = tokens
        .iter()
        .filter_map(|t| match &t.kind {
            Kind::Str(s) => Some(s.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(strings, ["kept1", "kept2", "kept3", "kept4"]);

    let mut uses = Uses::default();
    uses.add_files(&[
        ("src/a.rs".into(), "#[cfg(test)] mod t;".into()),
        ("src/a/t.rs".into(), "const X: &str = \"gone\";".into()),
        ("src/t.rs".into(), "const X: &str = \"kept\";".into()),
    ]);
    assert_eq!(uses.literals, [("kept".into(), "src/t.rs:1".into())]);
}
