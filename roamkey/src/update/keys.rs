//! Whose signature update information needs, and where it is published.

use std::env;

use super::feed::TrustedKey;

/// Ed25519 public keys of the RoamKey releases, as 64 hex digits: the one in
/// use, and one whose private half is kept offline in case the first is lost.
/// Empty until the first release that can update itself; a build without keys
/// never looks for new versions. `scripts/release-update.py keygen` makes them.
const RELEASE_KEYS: &[&str] = &[];

/// The same information in two places (U06).
const SOURCES: &[&str] = &[
    "https://github.com/xanto-ai/roamkey/releases/download/update-feed/roamkey-update.json",
    "https://roamkey.ai/update/roamkey-update.json",
];

pub fn trusted() -> Vec<TrustedKey> {
    match test_value("ROAMKEY_UPDATE_KEYS") {
        Some(keys) => keys
            .split_whitespace()
            .filter_map(TrustedKey::from_hex)
            .collect(),
        None => RELEASE_KEYS
            .iter()
            .map(|key| TrustedKey::from_hex(key).expect("release keys are 64 hex digits"))
            .collect(),
    }
}

pub fn sources() -> Vec<String> {
    match test_value("ROAMKEY_UPDATE_SOURCES") {
        Some(sources) => sources.split_whitespace().map(str::to_owned).collect(),
        None => SOURCES.iter().map(|&source| source.to_owned()).collect(),
    }
}

/// `name` from the environment, in test builds only.
pub(super) fn test_value(name: &str) -> Option<String> {
    if cfg!(feature = "update-test") {
        env::var(name).ok()
    } else {
        None
    }
}

/// Whether plain http is acceptable for `url`: never, except to this computer
/// in test builds.
pub(super) fn allows_plain_http(url: &str) -> bool {
    cfg!(any(test, feature = "update-test")) && url.starts_with("http://127.0.0.1:")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn release_keys_are_well_formed_and_different() {
        let keys: Vec<_> = RELEASE_KEYS
            .iter()
            .map(|key| TrustedKey::from_hex(key).expect("64 hex digits").id)
            .collect();
        assert!(
            keys.is_empty() || keys.len() == 2,
            "one in use, one in reserve"
        );
        assert!(keys.len() < 2 || keys[0] != keys[1]);
    }
}
