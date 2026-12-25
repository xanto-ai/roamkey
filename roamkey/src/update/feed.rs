//! The signed information about new versions (U05, data-model D01 and D02).

use std::collections::{BTreeMap, BTreeSet};

use base64::{Engine, prelude::BASE64_STANDARD};
use ring::signature::{ED25519, UnparsedPublicKey};
use serde::Deserialize;
use sha2::{Digest, Sha256};

use super::{keys, version::Version};

/// Largest feed accepted, in bytes.
pub const MAX_FEED_BYTES: usize = 256 * 1024;

/// Comes before the payload in what is signed, so that a signature made for
/// anything else is never one for a feed.
pub const SIGNED_PREFIX: &[u8] = b"roamkey-update-feed-v1\n";

const FORMAT: u64 = 1;
const MAX_SIGNATURES: usize = 4;
const MAX_RELEASES: usize = 5;
/// In characters, per language.
const MAX_NOTES: usize = 4000;
const MAX_URLS: usize = 4;
const MAX_NAME_BYTES: usize = 128;
const MAX_PACKAGE_BYTES: u64 = 1 << 30;

/// A public key whose signature is accepted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrustedKey {
    /// First 16 hex digits of the key's SHA-256.
    pub id: String,
    pub public: [u8; 32],
}

impl TrustedKey {
    /// From 64 hex digits.
    pub fn from_hex(hex: &str) -> Option<Self> {
        let public = bytes_from_hex(hex)?;
        let hash = Sha256::digest(public);
        let id = hash[..8].iter().map(|b| format!("{b:02x}")).collect();
        Some(Self { id, public })
    }
}

/// Information that passed every check of [`Feed::open`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Feed {
    pub sequence: u64,
    /// Newest first.
    pub releases: Vec<Release>,
    pub withdrawn: Vec<Version>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Release {
    pub version: Version,
    /// `YYYY-MM-DD`
    pub published: String,
    /// Language code to text; always has `en`.
    pub notes: BTreeMap<String, String>,
    pub page: String,
    /// Keyed by [`platform`].
    pub packages: BTreeMap<String, Package>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Package {
    /// Plain file name.
    pub name: String,
    pub size: u64,
    pub sha256: [u8; 32],
    /// Oldest system version it runs on, for example `15.0`.
    pub min_os: String,
    pub urls: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum FeedError {
    #[error("unexpected content: {0}")]
    Content(String),
    #[error("not signed with a release key")]
    Signature,
    #[error("older than information seen before (sequence {got}, seen {seen})")]
    Stale { got: u64, seen: u64 },
}

impl Feed {
    /// Check `text` and read it: size, signature, content, then sequence.
    pub fn open(text: &str, keys: &[TrustedKey], seen_sequence: u64) -> Result<Self, FeedError> {
        if text.len() > MAX_FEED_BYTES {
            return Err(content("too large"));
        }
        let envelope: Envelope = serde_json::from_str(text).map_err(unreadable)?;
        if envelope.format != FORMAT {
            return Err(content(format!("format {}", envelope.format)));
        }
        if !(1..=MAX_SIGNATURES).contains(&envelope.signatures.len()) {
            return Err(content("number of signatures"));
        }
        if !envelope.is_signed_by_any(keys) {
            return Err(FeedError::Signature);
        }

        let payload: Payload = serde_json::from_str(&envelope.payload).map_err(unreadable)?;
        let published = payload.published.clone();
        let feed = Self::try_from(payload)?;
        if feed.sequence < seen_sequence {
            return Err(FeedError::Stale {
                got: feed.sequence,
                seen: seen_sequence,
            });
        }
        log::debug!("update information {} of {published}", feed.sequence);
        Ok(feed)
    }

    pub fn latest(&self) -> &Release {
        &self.releases[0]
    }

    pub fn release(&self, version: Version) -> Option<&Release> {
        self.releases.iter().find(|r| r.version == version)
    }
}

fn content(what: impl Into<String>) -> FeedError {
    FeedError::Content(what.into())
}

/// Without serde's description, which can quote all of what was received.
fn unreadable(e: serde_json::Error) -> FeedError {
    content(format!(
        "{:?} error in line {} column {}",
        e.classify(),
        e.line(),
        e.column()
    ))
}

/// The signed text travels as a string, so it is checked exactly as signed.
#[derive(Deserialize)]
struct Envelope {
    format: u64,
    payload: String,
    signatures: Vec<Signature>,
}

#[derive(Deserialize)]
struct Signature {
    /// [`TrustedKey::id`]
    key: String,
    /// Base64
    signature: String,
}

impl Envelope {
    fn is_signed_by_any(&self, keys: &[TrustedKey]) -> bool {
        let message = [SIGNED_PREFIX, self.payload.as_bytes()].concat();
        self.signatures.iter().any(|s| {
            let Ok(signature) = BASE64_STANDARD.decode(&s.signature) else {
                return false;
            };
            keys.iter().filter(|key| key.id == s.key).any(|key| {
                UnparsedPublicKey::new(&ED25519, key.public)
                    .verify(&message, &signature)
                    .is_ok()
            })
        })
    }
}

#[derive(Deserialize)]
struct Payload {
    sequence: u64,
    published: String,
    releases: Vec<RawRelease>,
    #[serde(default)]
    withdrawn: Vec<Version>,
}

#[derive(Deserialize)]
struct RawRelease {
    version: Version,
    published: String,
    notes: BTreeMap<String, String>,
    page: String,
    packages: BTreeMap<String, RawPackage>,
}

#[derive(Deserialize)]
struct RawPackage {
    name: String,
    size: u64,
    sha256: String,
    min_os: String,
    urls: Vec<String>,
}

impl TryFrom<Payload> for Feed {
    type Error = FeedError;

    fn try_from(raw: Payload) -> Result<Self, FeedError> {
        if raw.sequence == 0 {
            return Err(content("sequence 0"));
        }
        if !is_timestamp(&raw.published) {
            return Err(content("time of publication"));
        }
        if !(1..=MAX_RELEASES).contains(&raw.releases.len()) {
            return Err(content("number of releases"));
        }
        let mut seen = BTreeSet::new();
        for RawRelease { version, .. } in &raw.releases {
            if !seen.insert(*version) {
                return Err(content(format!("{version} is listed twice")));
            }
            if raw.withdrawn.contains(version) {
                return Err(content(format!("{version} is both offered and withdrawn")));
            }
        }
        let mut releases = raw
            .releases
            .into_iter()
            .map(Release::try_from)
            .collect::<Result<Vec<_>, _>>()?;
        releases.sort_by_key(|r| std::cmp::Reverse(r.version));
        Ok(Self {
            sequence: raw.sequence,
            releases,
            withdrawn: raw.withdrawn,
        })
    }
}

impl TryFrom<RawRelease> for Release {
    type Error = FeedError;

    fn try_from(raw: RawRelease) -> Result<Self, FeedError> {
        let version = raw.version;
        let bad = |what: &str| content(format!("{what} of {version}"));
        if !is_date(&raw.published) {
            return Err(bad("date"));
        }
        if !raw.notes.contains_key("en") {
            return Err(bad("missing English notes"));
        }
        if raw.notes.values().any(|t| t.chars().count() > MAX_NOTES) {
            return Err(bad("length of the notes"));
        }
        if !is_secure_url(&raw.page) {
            return Err(bad("page"));
        }
        let packages = raw
            .packages
            .into_iter()
            .map(|(platform, package)| {
                let package = Package::try_from(package)
                    .map_err(|what| bad(&format!("{what} of the {platform:?} package")))?;
                Ok((platform, package))
            })
            .collect::<Result<_, FeedError>>()?;
        Ok(Self {
            version,
            published: raw.published,
            notes: raw.notes,
            page: raw.page,
            packages,
        })
    }
}

impl TryFrom<RawPackage> for Package {
    /// What is wrong.
    type Error = &'static str;

    fn try_from(raw: RawPackage) -> Result<Self, &'static str> {
        if !is_plain_file_name(&raw.name) {
            return Err("name");
        }
        if !(1..=MAX_PACKAGE_BYTES).contains(&raw.size) {
            return Err("size");
        }
        if raw.sha256.bytes().any(|b| b.is_ascii_uppercase()) {
            return Err("sha256");
        }
        let sha256 = bytes_from_hex(&raw.sha256).ok_or("sha256")?;
        if !is_dotted_number(&raw.min_os) {
            return Err("min_os");
        }
        if !(1..=MAX_URLS).contains(&raw.urls.len()) {
            return Err("number of urls");
        }
        if !raw.urls.iter().all(|url| is_secure_url(url)) {
            return Err("url");
        }
        Ok(Self {
            name: raw.name,
            size: raw.size,
            sha256,
            min_os: raw.min_os,
            urls: raw.urls,
        })
    }
}

/// Exactly 64 hex digits.
fn bytes_from_hex(hex: &str) -> Option<[u8; 32]> {
    if hex.len() != 64 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let mut bytes = [0; 32];
    for (i, byte) in bytes.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).ok()?;
    }
    Some(bytes)
}

/// Whether RoamKey may open or follow `url`: https, see also
/// [`keys::allows_plain_http`].
pub(super) fn is_secure_url(url: &str) -> bool {
    // Parsing alone would drop some control characters without complaint.
    let plain = !url.chars().any(|c| c.is_control() || c.is_whitespace());
    plain
        && (url.starts_with("https://") || keys::allows_plain_http(url))
        && reqwest::Url::parse(url).is_ok()
}

/// A name that stays in the folder it is put in, on every system: besides
/// path separators, `:` is special on Windows (`C:name`, `file:stream`).
fn is_plain_file_name(name: &str) -> bool {
    !matches!(name, "" | "." | "..")
        && name.len() <= MAX_NAME_BYTES
        && !name
            .chars()
            .any(|c| c.is_control() || matches!(c, '/' | '\\' | ':'))
}

/// One to four numbers, such as `15.0`.
fn is_dotted_number(text: &str) -> bool {
    text.split('.').count() <= 4
        && text
            .split('.')
            .all(|part| part.bytes().all(|b| b.is_ascii_digit()) && part.parse::<u32>().is_ok())
}

/// Whether `text` looks like `pattern`, where `0` stands for any digit.
fn matches_pattern(text: &str, pattern: &str) -> bool {
    text.len() == pattern.len()
        && text.bytes().zip(pattern.bytes()).all(|(t, p)| match p {
            b'0' => t.is_ascii_digit(),
            _ => t == p,
        })
}

/// `YYYY-MM-DD`, and a day that exists.
fn is_date(text: &str) -> bool {
    if !matches_pattern(text, "0000-00-00") {
        return false;
    }
    let number = |range: std::ops::Range<usize>| text[range].parse::<u32>().unwrap_or(0);
    let (year, month, day) = (number(0..4), number(5..7), number(8..10));
    let leap = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
    let days = match month {
        2 if leap => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        1..=12 => 31,
        _ => 0,
    };
    (1..=days).contains(&day)
}

/// RFC 3339, such as `2026-12-25T08:00:00Z`.
fn is_timestamp(text: &str) -> bool {
    let Some((date, time)) = text.split_once('T') else {
        return false;
    };
    // Two digits at `at`, or a value above every maximum.
    let number = |text: &str, at: usize| -> u32 {
        text.get(at..at + 2)
            .and_then(|n| n.parse().ok())
            .unwrap_or(u32::MAX)
    };
    let (clock, zone) = match time.find(['Z', '+', '-']) {
        Some(at) => time.split_at(at),
        None => return false,
    };
    let (clock, fraction) = match clock.split_once('.') {
        Some((clock, fraction)) => (clock, Some(fraction)),
        None => (clock, None),
    };
    is_date(date)
        && matches_pattern(clock, "00:00:00")
        && number(clock, 0) < 24
        && number(clock, 3) < 60
        && number(clock, 6) <= 60 // leap second
        && fraction.is_none_or(|f| !f.is_empty() && f.bytes().all(|b| b.is_ascii_digit()))
        && (zone == "Z"
            || (matches_pattern(&zone[1..], "00:00")
                && number(zone, 1) < 24
                && number(zone, 4) < 60))
}

/// Key of this computer's installer in [`Release::packages`]; `None` where
/// there is none.
pub fn platform() -> Option<&'static str> {
    if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
        Some("macos-arm64")
    } else if cfg!(all(windows, target_arch = "x86_64")) {
        Some("windows-x64")
    } else {
        None
    }
}

/// Signed information made up for tests.
#[cfg(test)]
pub(crate) mod testing {
    use ring::signature::{Ed25519KeyPair, KeyPair};
    use serde_json::{Value, json};

    use super::*;

    /// A signing key; the same `seed` always gives the same one.
    pub(crate) fn signing_key(seed: u8) -> (Ed25519KeyPair, TrustedKey) {
        let pair = Ed25519KeyPair::from_seed_unchecked(&[seed; 32]).unwrap();
        let hex: String = pair
            .public_key()
            .as_ref()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        (pair, TrustedKey::from_hex(&hex).unwrap())
    }

    pub(crate) fn signature(payload: &str, seed: u8) -> Value {
        let (pair, key) = signing_key(seed);
        let signature = pair.sign(&[SIGNED_PREFIX, payload.as_bytes()].concat());
        json!({ "key": key.id, "signature": BASE64_STANDARD.encode(signature) })
    }

    /// `payload` as published, signed with the key of `seed`.
    pub(crate) fn sealed(payload: &str, seed: u8) -> String {
        json!({
            "format": 1,
            "payload": payload,
            "signatures": [signature(payload, seed)],
        })
        .to_string()
    }

    pub(crate) fn release(version: &str) -> Value {
        json!({
            "version": version,
            "published": "2026-12-25",
            "notes": { "en": "Better.", "zh-CN": "更好。" },
            "page": "https://roamkey.ai/download",
            "packages": {
                "macos-arm64": {
                    "name": format!("RoamKey-{version}-macos-arm64.dmg"),
                    "size": 1000,
                    "sha256": "0a".repeat(32),
                    "min_os": "15.0",
                    "urls": [format!("https://example.com/{version}.dmg")],
                },
            },
        })
    }

    pub(crate) fn payload(sequence: u64, versions: &[&str]) -> Value {
        json!({
            "sequence": sequence,
            "published": "2026-12-25T08:00:00Z",
            "releases": versions.iter().map(|v| release(v)).collect::<Vec<_>>(),
            "withdrawn": ["0.0.1"],
        })
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::{testing::*, *};

    fn keys() -> Vec<TrustedKey> {
        vec![signing_key(1).1, signing_key(2).1]
    }

    fn open(payload: &Value) -> Result<Feed, FeedError> {
        Feed::open(&sealed(&payload.to_string(), 1), &keys(), 0)
    }

    /// Opens a good payload after `change`.
    fn changed(change: impl FnOnce(&mut Value)) -> Result<Feed, FeedError> {
        let mut payload = payload(7, &["0.20.0", "0.21.0"]);
        change(&mut payload);
        open(&payload)
    }

    #[track_caller]
    fn refused(what: &str, change: impl FnOnce(&mut Value)) {
        let result = changed(change);
        assert!(
            matches!(result, Err(FeedError::Content(_))),
            "{what}: {result:?}"
        );
    }

    fn package(payload: &mut Value) -> &mut Value {
        &mut payload["releases"][0]["packages"]["macos-arm64"]
    }

    #[test]
    fn keys_come_from_64_hex_digits() {
        let key = TrustedKey::from_hex(&"00".repeat(32)).unwrap();
        // SHA-256 of 32 zero bytes.
        assert_eq!(key.id, "66687aadf862bd77");
        assert_eq!(key.public, [0; 32]);
        for bad in [
            "",
            &"00".repeat(31),
            &"00".repeat(33),
            &"0g".repeat(32),
            &"+1".repeat(32),
            &"é".repeat(32),
        ] {
            assert_eq!(TrustedKey::from_hex(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn a_good_feed_is_read() {
        let feed = changed(|_| ()).unwrap();
        assert_eq!(feed.sequence, 7);
        assert_eq!(feed.withdrawn, ["0.0.1".parse().unwrap()]);
        let versions: Vec<_> = feed
            .releases
            .iter()
            .map(|r| r.version.to_string())
            .collect();
        assert_eq!(versions, ["0.21.0", "0.20.0"], "newest first");
        assert_eq!(feed.latest().version, "0.21.0".parse().unwrap());
        assert!(feed.release("0.19.0".parse().unwrap()).is_none());

        let release = feed.release("0.20.0".parse().unwrap()).unwrap();
        assert_eq!(release.published, "2026-12-25");
        assert_eq!(release.notes["zh-CN"], "更好。");
        let package = &release.packages["macos-arm64"];
        assert_eq!(package.name, "RoamKey-0.20.0-macos-arm64.dmg");
        assert_eq!((package.size, package.sha256), (1000, [10; 32]));
        assert_eq!(package.urls, ["https://example.com/0.20.0.dmg"]);
    }

    #[test]
    fn versions_are_sorted_by_number() {
        let feed = open(&payload(1, &["0.9.0", "0.10.0", "0.2.0"])).unwrap();
        let versions: Vec<_> = feed
            .releases
            .iter()
            .map(|r| r.version.to_string())
            .collect();
        assert_eq!(versions, ["0.10.0", "0.9.0", "0.2.0"]);
    }

    #[test]
    fn unknown_fields_are_ignored_and_withdrawn_is_optional() {
        let feed = changed(|p| {
            p["later"] = json!({ "x": 1 });
            p["releases"][0]["later"] = json!([1]);
            package(p)["later"] = json!(null);
            p.as_object_mut().unwrap().remove("withdrawn");
        })
        .unwrap();
        assert_eq!(feed.withdrawn, []);

        let text = payload(7, &["0.20.0"]).to_string();
        let mut envelope: Value = serde_json::from_str(&sealed(&text, 1)).unwrap();
        envelope["later"] = json!(true);
        envelope["signatures"][0]["later"] = json!(true);
        assert!(Feed::open(&envelope.to_string(), &keys(), 0).is_ok());
    }

    #[test]
    fn a_missing_field_refuses_everything() {
        for field in ["sequence", "published", "releases"] {
            refused(field, |p| {
                p.as_object_mut().unwrap().remove(field).unwrap();
            });
        }
        for field in ["version", "published", "notes", "page", "packages"] {
            refused(field, |p| {
                let release = p["releases"][1].as_object_mut().unwrap();
                release.remove(field).unwrap();
            });
        }
        for field in ["name", "size", "sha256", "min_os", "urls"] {
            refused(field, |p| {
                package(p).as_object_mut().unwrap().remove(field).unwrap();
            });
        }
        let text = payload(7, &["0.20.0"]).to_string();
        for field in ["format", "payload", "signatures"] {
            let mut envelope: Value = serde_json::from_str(&sealed(&text, 1)).unwrap();
            envelope.as_object_mut().unwrap().remove(field).unwrap();
            let result = Feed::open(&envelope.to_string(), &keys(), 0);
            assert!(matches!(result, Err(FeedError::Content(_))), "{field}");
        }
    }

    #[test]
    fn either_trusted_key_is_enough() {
        let text = payload(7, &["0.20.0"]).to_string();
        assert!(Feed::open(&sealed(&text, 1), &keys(), 0).is_ok());
        assert!(Feed::open(&sealed(&text, 2), &keys(), 0).is_ok());

        // Next to signatures that say nothing to this version.
        let envelope = json!({
            "format": 1,
            "payload": text,
            "signatures": [
                { "key": "0123456789abcdef", "signature": "?" },
                signature(&text, 9),
                signature(&text, 2),
            ],
        });
        assert!(Feed::open(&envelope.to_string(), &keys(), 0).is_ok());
    }

    #[test]
    fn anything_not_signed_with_a_trusted_key_is_refused() {
        let text = payload(7, &["0.20.0"]).to_string();
        let good = sealed(&text, 1);
        let refused = |envelope: &str, keys: &[TrustedKey]| {
            assert_eq!(Feed::open(envelope, keys, 0), Err(FeedError::Signature));
        };
        refused(&good, &[]);
        refused(&sealed(&text, 9), &keys());

        // One byte of the payload.
        let mut envelope: Value = serde_json::from_str(&good).unwrap();
        envelope["payload"] = json!(text.replacen("Better", "Bettes", 1));
        refused(&envelope.to_string(), &keys());

        // Another key's signature under a trusted name.
        let mut envelope: Value = serde_json::from_str(&good).unwrap();
        envelope["signatures"][0]["signature"] = signature(&text, 9)["signature"].clone();
        refused(&envelope.to_string(), &keys());

        // Signed without the prefix.
        let plain = signing_key(1).0.sign(text.as_bytes());
        envelope["signatures"][0]["signature"] = json!(BASE64_STANDARD.encode(plain));
        refused(&envelope.to_string(), &keys());
    }

    #[test]
    fn the_signature_is_checked_before_the_content() {
        let refused = Feed::open(&sealed("not JSON", 9), &keys(), 0);
        assert_eq!(refused, Err(FeedError::Signature));
        let refused = Feed::open(&sealed("not JSON", 1), &keys(), 0);
        assert!(matches!(refused, Err(FeedError::Content(_))));
    }

    #[test]
    fn envelopes_of_another_shape_are_refused() {
        let text = payload(7, &["0.20.0"]).to_string();
        let with = |field: &str, value: Value| {
            let mut envelope: Value = serde_json::from_str(&sealed(&text, 1)).unwrap();
            envelope[field] = value;
            envelope.to_string()
        };
        let one = signature(&text, 1);
        let large = with("later", json!("x".repeat(MAX_FEED_BYTES)));
        for (what, envelope) in [
            ("nothing", String::new()),
            ("a web page", "<html></html>".to_owned()),
            ("format", with("format", json!(2))),
            ("no signature", with("signatures", json!([]))),
            ("5 signatures", with("signatures", json!(vec![one; 5]))),
            ("size", large),
        ] {
            let result = Feed::open(&envelope, &keys(), 0);
            assert!(matches!(result, Err(FeedError::Content(_))), "{what}");
        }
    }

    #[test]
    fn older_information_is_refused() {
        let text = sealed(&payload(7, &["0.20.0"]).to_string(), 1);
        assert!(Feed::open(&text, &keys(), 6).is_ok());
        assert!(Feed::open(&text, &keys(), 7).is_ok(), "the same one again");
        assert_eq!(
            Feed::open(&text, &keys(), 8),
            Err(FeedError::Stale { got: 7, seen: 8 })
        );
    }

    #[test]
    fn versions_must_make_sense() {
        refused("sequence", |p| p["sequence"] = json!(0));
        refused("negative sequence", |p| p["sequence"] = json!(-1));
        refused("no release", |p| p["releases"] = json!([]));
        refused("6 releases", |p| {
            let six = ["1.0.0", "1.0.1", "1.0.2", "1.0.3", "1.0.4", "1.0.5"];
            p["releases"] = payload(1, &six)["releases"].take();
        });
        refused("twice", |p| p["releases"][0]["version"] = json!("0.21.0"));
        refused("withdrawn", |p| p["withdrawn"] = json!(["0.21.0"]));
        refused("version", |p| p["releases"][0]["version"] = json!("0.20"));
        refused("withdrawn version", |p| p["withdrawn"] = json!(["x"]));
    }

    #[test]
    fn releases_must_make_sense() {
        refused("notes without English", |p| {
            p["releases"][0]["notes"] = json!({ "de": "Besser." });
        });
        let notes =
            |length| changed(|p| p["releases"][0]["notes"]["zh-CN"] = json!("好".repeat(length)));
        assert!(notes(4000).is_ok(), "counts characters, not bytes");
        assert!(matches!(notes(4001), Err(FeedError::Content(_))));
        for page in [
            "http://roamkey.ai/",
            "roamkey.ai",
            "file:///etc/passwd",
            "https://",
            "https://roamkey.ai/\nx",
            "",
        ] {
            refused(page, |p| p["releases"][0]["page"] = json!(page));
        }
        for date in [
            "2026-13-01",
            "2026-02-29",
            "2026-12-00",
            "26-12-25",
            "2026-12-25T08:00:00Z",
            "2026/12/25",
            "2026-1२-1",
            "",
        ] {
            refused(date, |p| p["releases"][0]["published"] = json!(date));
        }
        assert!(changed(|p| p["releases"][0]["published"] = json!("2028-02-29")).is_ok());
    }

    #[test]
    fn the_time_of_publication_is_rfc_3339() {
        for good in [
            "2026-12-25T08:00:00Z",
            "2026-12-25T08:00:00.123456Z",
            "2026-12-25T08:00:00+08:00",
            "2026-12-25T23:59:60-00:30",
        ] {
            assert!(changed(|p| p["published"] = json!(good)).is_ok(), "{good}");
        }
        for bad in [
            "",
            "2026-12-25",
            "2026-12-25 08:00:00Z",
            "2026-12-25T08:00:00",
            "2026-12-25T24:00:00Z",
            "2026-12-25T08:60:00Z",
            "2026-12-25T08:00:00.Z",
            "2026-12-25T08:00:00+0800",
            "2026-12-25T08:00:00+",
            "2026-12-25T08:00:00Zx",
            "2026-02-30T08:00:00Z",
        ] {
            refused(bad, |p| p["published"] = json!(bad));
        }
    }

    #[test]
    fn packages_must_make_sense() {
        let long = "x".repeat(129);
        for name in [
            "", ".", "..", "a/b", "a\\b", "C:a", "a\nb", "a\0b", "a\u{85}", &long,
        ] {
            refused(name, |p| package(p)["name"] = json!(name));
        }
        assert!(changed(|p| package(p)["name"] = json!("x".repeat(128))).is_ok());

        for size in [json!(0), json!((1u64 << 30) + 1), json!(-1), json!("1")] {
            refused("size", |p| package(p)["size"] = size);
        }
        assert!(changed(|p| package(p)["size"] = json!(1u64 << 30)).is_ok());

        for sha256 in ["0A".repeat(32), "0a".repeat(31), "0x".repeat(32)] {
            refused("sha256", |p| package(p)["sha256"] = json!(sha256));
        }
        for min_os in [
            "",
            "15.",
            ".0",
            "15.x",
            "v15",
            "+15",
            "1.2.3.4.5",
            "99999999999",
        ] {
            refused(min_os, |p| package(p)["min_os"] = json!(min_os));
        }
        for min_os in ["15", "15.0", "10.0.17763"] {
            assert!(changed(|p| package(p)["min_os"] = json!(min_os)).is_ok());
        }
    }

    #[test]
    fn packages_come_from_one_to_four_https_addresses() {
        let good = "https://example.com/a.dmg";
        let urls = |urls: Value| changed(|p| package(p)["urls"] = urls);
        assert!(urls(json!([good, good, good, good])).is_ok());
        // Only in test builds.
        assert!(urls(json!(["http://127.0.0.1:8000/a.dmg"])).is_ok());
        for bad in [
            json!([]),
            json!([good, good, good, good, good]),
            json!([good, "http://example.com/a.dmg"]),
            json!(["ftp://example.com/a.dmg"]),
            json!(["https://exa mple.com/a.dmg"]),
        ] {
            refused(&bad.to_string(), |p| package(p)["urls"] = bad.clone());
        }
    }
}
