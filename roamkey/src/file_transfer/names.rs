//! Local file-name rewriting for received archives (contracts 4.1).
//!
//! Names come from the other end of the network, so [`NameMapper`] is the
//! only way from a wire path to a local one: every component it returns is
//! an ordinary name under the local rules (no separator, `..`, device name
//! or `:` stream), and its parent is a directory the same archive created.

use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::io;
use std::path::{Path, PathBuf};

use icu_normalizer::ComposingNormalizerBorrowed;

pub(crate) const WINDOWS_MAX_COMPONENT_UTF16: usize = 255;
/// APFS and HFS+ count UTF-16 units, not bytes, whatever `NAME_MAX`
/// suggests: 255 CJK characters (765 bytes) are a valid name.
pub(crate) const MACOS_MAX_COMPONENT_UTF16: usize = 255;
pub(crate) const WINDOWS_MAX_PATH_UTF16: usize = 259;

/// Longest extension (with its dot, UTF-16 units) worth keeping when a name
/// is shortened. Anything longer is prose that happens to contain a dot.
const MAX_KEPT_EXTENSION_UTF16: usize = 64;

/// Which filesystem naming rules apply to received names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NameRules {
    Windows,
    MacOs,
}

impl NameRules {
    /// Rules of the system this build runs on.
    pub(crate) fn local() -> Self {
        if cfg!(windows) {
            Self::Windows
        } else {
            Self::MacOs
        }
    }

    fn max_component_utf16(self) -> usize {
        match self {
            Self::Windows => WINDOWS_MAX_COMPONENT_UTF16,
            Self::MacOs => MACOS_MAX_COMPONENT_UTF16,
        }
    }
}

/// One rewritten name: wire-relative path to local-relative path, both
/// `/`-separated.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Rename {
    pub(crate) from: String,
    pub(crate) to: String,
}

/// A name already taken in a directory.
struct Slot {
    /// The occupant's name is one we made up, not the one it was sent with.
    rewritten: bool,
    /// Next number to try, so many colliding names stay linear.
    next: u32,
}

#[derive(Default)]
struct Dir {
    /// Local path relative to the destination, `/`-separated.
    local: String,
    /// Keyed by [`fold`]ed local name.
    used: HashMap<String, Slot>,
}

/// Renaming state of one received archive (data-model E06).
pub(crate) struct NameMapper {
    rules: NameRules,
    /// Received directories by wire path; the root is `""`.
    dirs: HashMap<String, Dir>,
    /// Every wire path so far.
    seen: HashSet<String>,
    renames: Vec<Rename>,
}

impl NameMapper {
    pub(crate) fn new(rules: NameRules) -> Self {
        Self {
            rules,
            dirs: HashMap::from([(String::new(), Dir::default())]),
            seen: HashSet::new(),
            renames: Vec::new(),
        }
    }

    /// Turn the wire path of the next entry into a local relative path.
    /// Fails with `InvalidData` for malformed or repeated paths and for
    /// entries whose parent directory has not been received.
    pub(crate) fn map(&mut self, wire: &str, is_dir: bool) -> io::Result<PathBuf> {
        let (parent, name) = self.admit(wire)?;
        let rules = self.rules;
        let dir = self.dirs.get_mut(parent).expect("checked by admit");

        let (fixed, changed) = fix_component(name, rules);
        let local_name = claim(&mut dir.used, fixed, changed, rules);
        let local = if dir.local.is_empty() {
            local_name.clone()
        } else {
            format!("{}/{local_name}", dir.local)
        };
        if local_name != name && rules == NameRules::Windows && local_name == to_nfc(name) {
            // Only composed: it reads the same, so nobody needs to be told.
            log::info!("composed {wire:?} → {local:?}");
        } else if local_name != name {
            self.renames.push(Rename {
                from: wire.to_owned(),
                to: local.clone(),
            });
        }
        // Pushed one by one: components never contain a separator.
        let path = local.split('/').collect();
        if is_dir {
            self.dirs.insert(
                wire.to_owned(),
                Dir {
                    local,
                    used: HashMap::new(),
                },
            );
        }
        Ok(path)
    }

    /// Check an entry that will not be created. It takes no local name, but
    /// nothing may repeat it or live below it.
    pub(crate) fn skip(&mut self, wire: &str) -> io::Result<()> {
        self.admit(wire).map(|_| ())
    }

    /// Number of rewritten names.
    #[allow(dead_code)] // 005-R3
    pub(crate) fn renamed(&self) -> u32 {
        self.renames.len() as u32
    }

    /// Rewritten names in the order they were received. Leaves out names that
    /// only changed from decomposed to composed form, which look the same.
    pub(crate) fn renames(&self) -> &[Rename] {
        &self.renames
    }

    /// Validate `wire`, record it, and split it into parent and name.
    fn admit<'a>(&mut self, wire: &'a str) -> io::Result<(&'a str, &'a str)> {
        // Mac to Mac has always refused backslashes; Windows replaces them.
        let refused = |c| c == '\0' || (c == '\\' && self.rules == NameRules::MacOs);
        if wire.is_empty() || wire.contains(refused) {
            return Err(invalid(format!("invalid path {wire:?}")));
        }
        if wire.split('/').any(|c| matches!(c, "" | "." | "..")) {
            return Err(invalid(format!("path escapes staging dir: {wire:?}")));
        }
        let (parent, name) = wire.rsplit_once('/').unwrap_or(("", wire));
        if !self.dirs.contains_key(parent) {
            return Err(invalid(format!("{wire:?} precedes its directory")));
        }
        if !self.seen.insert(wire.to_owned()) {
            return Err(invalid(format!("duplicate entry {wire:?}")));
        }
        Ok((parent, name))
    }
}

fn invalid(msg: String) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, msg)
}

/// Take `name` in a directory, numbering it if it is already in use.
fn claim(
    used: &mut HashMap<String, Slot>,
    name: String,
    rewritten: bool,
    rules: NameRules,
) -> String {
    let key = fold(&name);
    let Some(slot) = used.get(&key) else {
        used.insert(key, Slot { rewritten, next: 1 });
        return name;
    };
    // Two names sent as they are may well coexist on a case-sensitive Mac
    // volume. Leave that to the filesystem; only sort out our own rewrites.
    if rules == NameRules::MacOs && !rewritten && !slot.rewritten {
        return name;
    }
    let mut n = slot.next;
    let (candidate, candidate_key) = loop {
        let candidate = numbered_with(&name, n, rules);
        n += 1;
        let key = fold(&candidate);
        if !used.contains_key(&key) {
            break (candidate, key);
        }
    };
    used.get_mut(&key).expect("looked up above").next = n;
    used.insert(
        candidate_key,
        Slot {
            rewritten: true,
            next: 1,
        },
    );
    candidate
}

/// Comparison key for names the filesystem may treat as equal. Maps single
/// characters like NTFS does. Being too eager merely numbers a name; being
/// too lax makes the exclusive create fail, never overwrite.
fn fold(name: &str) -> String {
    fn single(mut chars: impl Iterator<Item = char>) -> Option<char> {
        let first = chars.next();
        first.filter(|_| chars.next().is_none())
    }
    to_nfc(name)
        .chars()
        .map(|c| {
            let lower = single(c.to_lowercase()).unwrap_or(c);
            single(lower.to_uppercase()).unwrap_or(lower)
        })
        .collect()
}

fn to_nfc(name: &str) -> Cow<'_, str> {
    ComposingNormalizerBorrowed::new_nfc().normalize(name)
}

/// Rewrite one component for `rules`. Returns the name and whether it
/// changed.
pub(crate) fn fix_component(name: &str, rules: NameRules) -> (String, bool) {
    let fixed = match rules {
        NameRules::MacOs => fit(name, "", rules),
        NameRules::Windows => {
            let name: String = to_nfc(name)
                .chars()
                .map(|c| match c {
                    '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' | '\0'..='\x1f' => '_',
                    c => c,
                })
                .collect();
            let name = fit(&escape_device(trim_windows(&name)), "", rules);
            // Shortening can expose a device name: "CON", many spaces, "x".
            fit(&escape_device(&name), "", rules)
        }
    };
    let changed = fixed != name;
    (fixed, changed)
}

/// Windows silently drops trailing dots and spaces, so `a.` would open `a`.
fn trim_windows(name: &str) -> &str {
    match name.trim_end_matches([' ', '.']) {
        "" => "_",
        name => name,
    }
}

/// `CON.txt` -> `CON_.txt`. Windows ignores the extension and any spaces
/// before it when looking for device names.
fn escape_device(name: &str) -> String {
    let base = name.split('.').next().unwrap_or(name).trim_end_matches(' ');
    let upper = base.to_ascii_uppercase();
    let reserved = matches!(
        upper.as_str(),
        "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
    ) || upper
        .strip_prefix("COM")
        .or_else(|| upper.strip_prefix("LPT"))
        .is_some_and(|port| {
            let mut port = port.chars();
            matches!(port.next(), Some('1'..='9' | '¹' | '²' | '³')) && port.next().is_none()
        });
    if reserved {
        format!("{base}_{}", &name[base.len()..])
    } else {
        name.to_owned()
    }
}

/// Name for a file whose own name is taken: `报告 (1).txt`, `资料 (2)`.
/// Same scheme as the macOS drag publisher, shortened to fit locally.
#[allow(dead_code)] // 005-R3
pub(crate) fn numbered(name: &str, n: u32) -> String {
    numbered_with(name, n, NameRules::local())
}

fn numbered_with(name: &str, n: u32, rules: NameRules) -> String {
    fit(name, &format!(" ({n})"), rules)
}

/// Insert `suffix` before the extension, shortening the stem as needed.
fn fit(name: &str, suffix: &str, rules: NameRules) -> String {
    let max = rules.max_component_utf16();
    // A leading dot marks a hidden file, not an extension.
    let (stem, ext) = match name.rfind('.') {
        Some(dot) if dot > 0 => name.split_at(dot),
        _ => (name, ""),
    };
    let suffix_len = utf16_len(suffix);
    if utf16_len(name) + suffix_len <= max {
        return format!("{stem}{suffix}{ext}");
    }
    let (stem, ext) = if utf16_len(ext) > MAX_KEPT_EXTENSION_UTF16 {
        (name, "")
    } else {
        (stem, ext)
    };
    let stem = truncate_utf16(stem, max - suffix_len - utf16_len(ext));
    let name = format!("{stem}{suffix}{ext}");
    match rules {
        NameRules::Windows => trim_windows(&name).to_owned(),
        NameRules::MacOs => name,
    }
}

fn utf16_len(s: &str) -> usize {
    s.encode_utf16().count()
}

/// Longest prefix of whole characters within `max` UTF-16 units.
fn truncate_utf16(s: &str, max: usize) -> &str {
    let mut len = 0;
    for (at, c) in s.char_indices() {
        len += c.len_utf16();
        if len > max {
            return &s[..at];
        }
    }
    s
}

/// Whether a final path is too long for ordinary Windows programs.
pub(crate) fn path_too_long(final_path: &Path, rules: NameRules) -> bool {
    match rules {
        NameRules::Windows => utf16_len(&final_path.to_string_lossy()) > WINDOWS_MAX_PATH_UTF16,
        NameRules::MacOs => false,
    }
}

#[cfg(test)]
mod tests {
    use super::NameRules::{MacOs, Windows};
    use super::*;
    use std::path::Component;

    fn win(name: &str) -> String {
        let (fixed, changed) = fix_component(name, Windows);
        assert_eq!(changed, fixed != name);
        assert_legal(&fixed);
        assert_eq!(
            fix_component(&fixed, Windows),
            (fixed.clone(), false),
            "not stable: {name:?}"
        );
        fixed
    }

    /// Independent of the code under test: what Windows would accept.
    fn assert_legal(name: &str) {
        assert!(!name.is_empty() && name != "." && name != "..", "{name:?}");
        assert!(
            !name.chars().any(|c| c < ' ' || "<>:\"/\\|?*".contains(c)),
            "{name:?}"
        );
        assert!(!name.ends_with(['.', ' ']), "{name:?}");
        assert!(name.encode_utf16().count() <= 255, "{name:?}");
        let base = name.split('.').next().unwrap().trim_end().to_uppercase();
        let mut devices: Vec<String> = ["CON", "PRN", "AUX", "NUL", "CONIN$", "CONOUT$"]
            .map(String::from)
            .to_vec();
        for port in "123456789¹²³".chars() {
            devices.push(format!("COM{port}"));
            devices.push(format!("LPT{port}"));
        }
        assert!(!devices.contains(&base), "{name:?}");
    }

    fn strs(m: &NameMapper) -> Vec<(&str, &str)> {
        m.renames()
            .iter()
            .map(|r| (r.from.as_str(), r.to.as_str()))
            .collect()
    }

    #[test]
    fn windows_replaces_every_illegal_character() {
        for c in "<>:\"/\\|?*".chars().chain('\0'..='\x1f') {
            assert_eq!(win(&format!("a{c}b.txt")), "a_b.txt", "{c:?}");
        }
        assert_eq!(win("文件~#%&{}.txt"), "文件~#%&{}.txt");
        // Neither an alternate data stream nor a drive prefix.
        assert_eq!(win("note.txt:evil:$DATA"), "note.txt_evil_$DATA");
        assert_eq!(win("C:"), "C_");
        assert_eq!(win(r"..\..\x"), ".._.._x");
        assert_eq!(win(r"\\?\C:\x"), "____C__x");
    }

    #[test]
    fn windows_escapes_device_names() {
        for (name, want) in [
            ("CON", "CON_"),
            ("con", "con_"),
            ("com1.txt", "com1_.txt"),
            ("LPT9", "LPT9_"),
            ("COM¹", "COM¹_"),
            ("lpt³.log", "lpt³_.log"),
            ("NUL.tar.gz", "NUL_.tar.gz"),
            ("NUL .txt", "NUL_ .txt"),
            ("AUX. ", "AUX_"),
            ("CONIN$", "CONIN$_"),
            ("nul:", "nul_"),
            ("PRN..", "PRN_"),
        ] {
            assert_eq!(win(name), want, "{name:?}");
        }
        for ok in ["CONSOLE", "COM", "COM0", "COM10", "xCON", "a.CON", ".nul"] {
            assert_eq!(win(ok), ok);
        }
    }

    #[test]
    fn windows_strips_trailing_dots_and_spaces() {
        assert_eq!(win("a. . "), "a");
        assert_eq!(win("a.txt."), "a.txt");
        assert_eq!(win(" a"), " a");
        for empty in ["...", " ", ". ", ".. "] {
            assert_eq!(win(empty), "_", "{empty:?}");
        }
    }

    #[test]
    fn windows_composes_decomposed_names() {
        assert_eq!(win("e\u{301}.txt"), "\u{e9}.txt");
        assert_eq!(win("\u{1112}\u{1161}\u{11ab}"), "\u{d55c}");
        assert!(!fix_component("\u{e9}", Windows).1);
    }

    #[test]
    fn windows_shortens_long_names_and_keeps_the_extension() {
        let exact = format!("{}.txt", "a".repeat(251));
        assert_eq!(win(&exact), exact);
        assert_eq!(win(&format!("a{exact}")), exact);
        let cjk = win(&format!("{}.docx", "汉".repeat(300)));
        assert_eq!(cjk, format!("{}.docx", "汉".repeat(250)));
        // 250 units left for the stem: 125 whole pairs; 251 would split one.
        let emoji = win(&format!("{}.jpg", "😀".repeat(200)));
        assert_eq!(emoji, format!("{}.jpg", "😀".repeat(125)));
        // An overlong "extension" is cut with everything else.
        assert_eq!(win(&format!("a.{}", "b".repeat(300))).len(), 255);
        assert_eq!(win(&"x".repeat(300)), "x".repeat(255));
    }

    #[test]
    fn shortening_cannot_expose_a_bad_name() {
        let pad = " ".repeat(300);
        assert_eq!(win(&format!("CON{pad}x")), "CON_");
        assert!(win(&format!("NUL{pad}x.txt")).starts_with("NUL_ "));
        assert_eq!(win(&format!("{pad}x")), "_");
        assert_eq!(win(&format!("a{}x", ".".repeat(300))), {
            // The last dot starts a short extension, so the dots stay inside.
            format!("a{}.x", ".".repeat(252))
        });
        win(&format!("CON{}.{}", "y".repeat(5), "z".repeat(251)));
    }

    #[test]
    fn macos_only_shortens() {
        for same in [
            "CON",
            "a:b?*|<>\".txt",
            "tail. ",
            "e\u{301}",
            "...",
            "\u{1}",
        ] {
            assert_eq!(fix_component(same, MacOs), (same.to_owned(), false));
        }
        // Valid on APFS although far more than 255 bytes.
        let cjk = "汉".repeat(255);
        assert_eq!(fix_component(&cjk, MacOs), (cjk.clone(), false));
        assert_eq!(
            fix_component(&format!("{}.txt", "汉".repeat(255)), MacOs),
            (format!("{}.txt", "汉".repeat(251)), true)
        );
        assert_eq!(
            fix_component(&"😀".repeat(128), MacOs),
            ("😀".repeat(127), true)
        );
    }

    #[test]
    fn numbers_go_before_the_extension_and_fit() {
        assert_eq!(numbered("报告.txt", 1), "报告 (1).txt");
        assert_eq!(numbered("资料", 2), "资料 (2)");
        assert_eq!(numbered(".bashrc", 1), ".bashrc (1)");
        assert_eq!(numbered("a.tar.gz", 3), "a.tar (3).gz");
        for rules in [Windows, MacOs] {
            let long = format!("{}.txt", "汉".repeat(251));
            assert_eq!(
                numbered_with(&long, 1000, rules),
                format!("{} (1000).txt", "汉".repeat(244))
            );
            let emoji = numbered_with(&"😀".repeat(127), 1, rules);
            assert_eq!(emoji, format!("{} (1)", "😀".repeat(125)));
        }
    }

    #[test]
    fn collisions_are_numbered_in_arrival_order() {
        let mut m = NameMapper::new(Windows);
        for (wire, want) in [
            ("a?.txt", "a_.txt"),
            ("a*.txt", "a_ (1).txt"),
            ("A_.TXT", "A_ (2).TXT"),
            ("a_ (1).txt", "a_ (1) (1).txt"),
            ("É", "É"),
            ("e\u{301}", "\u{e9} (1)"),
        ] {
            assert_eq!(m.map(wire, false).unwrap(), PathBuf::from(want), "{wire:?}");
        }
        assert_eq!(m.renamed(), 5);
        assert_eq!(
            strs(&m),
            [
                ("a?.txt", "a_.txt"),
                ("a*.txt", "a_ (1).txt"),
                ("A_.TXT", "A_ (2).TXT"),
                ("a_ (1).txt", "a_ (1) (1).txt"),
                ("e\u{301}", "\u{e9} (1)"),
            ]
        );
    }

    #[test]
    fn composing_alone_is_not_reported_as_a_rename() {
        let mut m = NameMapper::new(Windows);
        for (wire, dir, want) in [
            ("re\u{301}sume\u{301}", true, "r\u{e9}sum\u{e9}"),
            // Below a composed directory: only its own name counts.
            (
                "re\u{301}sume\u{301}/a.txt",
                false,
                "r\u{e9}sum\u{e9}/a.txt",
            ),
            (
                "re\u{301}sume\u{301}/e\u{301}",
                false,
                "r\u{e9}sum\u{e9}/\u{e9}",
            ),
        ] {
            assert_eq!(m.map(wire, dir).unwrap(), PathBuf::from(want));
        }
        assert_eq!(m.renamed(), 0);
        // Composed and changed otherwise, or numbered: reported in full.
        m.map("e\u{301}?", false).unwrap();
        m.map("re\u{301}sume\u{301}/\u{e9}", false).unwrap();
        assert_eq!(
            strs(&m),
            [
                ("e\u{301}?", "\u{e9}_"),
                ("re\u{301}sume\u{301}/\u{e9}", "r\u{e9}sum\u{e9}/\u{e9} (1)")
            ]
        );
    }

    #[test]
    fn colliding_long_names_stay_within_the_limit() {
        for rules in [Windows, MacOs] {
            let mut m = NameMapper::new(rules);
            let mut got = HashSet::new();
            for i in 0..12 {
                let wire = format!("{}{i}.txt", "😀".repeat(200));
                let path = m.map(&wire, false).unwrap();
                let name = path.to_str().unwrap().to_owned();
                assert!(utf16_len(&name) <= 255 && name.ends_with(".txt"));
                assert!(got.insert(name));
            }
        }
    }

    #[test]
    fn children_follow_their_renamed_directory() {
        let mut m = NameMapper::new(Windows);
        assert_eq!(m.map("Dir", true).unwrap(), Path::new("Dir"));
        assert_eq!(m.map("dir", true).unwrap(), Path::new("dir (1)"));
        // A file after a directory of the same name, ignoring case.
        assert_eq!(m.map("DIR", false).unwrap(), Path::new("DIR (2)"));
        assert_eq!(m.map("dir/x:y", true).unwrap(), Path::new("dir (1)/x_y"));
        assert_eq!(
            m.map("dir/x:y/f", false).unwrap(),
            Path::new("dir (1)/x_y/f")
        );
        assert_eq!(m.map("Dir/f", false).unwrap(), Path::new("Dir/f"));
        // The wire name decides, not the local one.
        assert!(m.map("dir (1)/z", false).is_err());
        assert!(m.map("DIR/z", false).is_err());
        assert_eq!(
            strs(&m),
            [
                ("dir", "dir (1)"),
                ("DIR", "DIR (2)"),
                ("dir/x:y", "dir (1)/x_y")
            ]
        );
    }

    #[test]
    fn macos_leaves_plain_collisions_to_the_filesystem() {
        let mut m = NameMapper::new(MacOs);
        for wire in ["a", "A", "\u{e9}", "e\u{301}"] {
            assert_eq!(m.map(wire, false).unwrap(), PathBuf::from(wire));
        }
        assert_eq!(m.renamed(), 0);
        // A name that only collides because of our own shortening.
        m.map(&"b".repeat(256), false).unwrap();
        let next = m.map(&"b".repeat(255), false).unwrap();
        assert_eq!(next, PathBuf::from(format!("{} (1)", "b".repeat(251))));
    }

    #[test]
    fn malformed_wire_paths_are_refused() {
        for rules in [Windows, MacOs] {
            for bad in [
                "",
                "/",
                "/a",
                "a/",
                "a//b",
                ".",
                "..",
                "./a",
                "a/..",
                "a/../b",
                "a/./b",
                "a\0",
                "missing/x",
                "file/x",
                "a",
                "file",
            ] {
                let mut m = NameMapper::new(rules);
                m.map("a", true).unwrap();
                m.map("file", false).unwrap();
                for result in [m.map(bad, true).map(|_| ()), m.skip(bad)] {
                    let err = result.unwrap_err();
                    assert_eq!(err.kind(), io::ErrorKind::InvalidData, "{bad:?}");
                }
                assert_eq!(m.renamed(), 0);
            }
        }
        let mut m = NameMapper::new(MacOs);
        assert!(m.map(r"a\b", false).is_err());
    }

    #[test]
    fn hostile_names_never_leave_the_destination() {
        let hostile = [
            r"..\..\evil",
            r"C:\evil",
            r"\\server\share",
            "C:evil",
            "..:x",
            ".. ",
            ".. .",
            "nul",
            "aux.h",
            "com1:",
            "x::$INDEX_ALLOCATION",
            "\u{202e}txt.exe",
            "<\u{338}",
            "\r\n",
        ];
        let mut m = NameMapper::new(Windows);
        m.map("d ", true).unwrap();
        for name in hostile {
            for wire in [name.to_owned(), format!("d /{name}")] {
                let path = m.map(&wire, true).unwrap();
                for part in path.components() {
                    let Component::Normal(part) = part else {
                        panic!("{wire:?} became {path:?}");
                    };
                    assert_legal(part.to_str().unwrap());
                }
            }
        }
    }

    #[test]
    fn skipped_entries_take_no_name_but_block_their_path() {
        let mut m = NameMapper::new(Windows);
        m.skip("Link").unwrap();
        assert!(m.map("Link", false).is_err());
        assert!(m.map("Link/x", false).is_err());
        assert_eq!(m.map("link", false).unwrap(), Path::new("link"));
        assert_eq!(m.renamed(), 0);
    }

    #[test]
    fn path_limit_counts_utf16_units_on_windows_only() {
        let at = "😀".repeat(129) + "a";
        assert!(!path_too_long(Path::new(&at), Windows));
        assert!(path_too_long(Path::new(&format!("{at}a")), Windows));
        assert!(!path_too_long(Path::new(&"a".repeat(5000)), MacOs));
    }
}
