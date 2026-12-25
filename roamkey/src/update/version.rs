//! Version numbers: exactly `major.minor.patch`.

use std::{fmt, str::FromStr};

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Version {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("not a version number")]
pub struct InvalidVersion;

impl Version {
    /// The version of this program.
    pub fn current() -> Self {
        // Test builds of two versions come from the same source.
        #[cfg(feature = "update-test")]
        if let Some(version) = option_env!("ROAMKEY_TEST_VERSION") {
            return version
                .parse()
                .expect("ROAMKEY_TEST_VERSION is major.minor.patch");
        }
        env!("CARGO_PKG_VERSION")
            .parse()
            .expect("the package version is major.minor.patch")
    }
}

impl FromStr for Version {
    type Err = InvalidVersion;

    fn from_str(text: &str) -> Result<Self, InvalidVersion> {
        let mut parts = text.split('.').map(|part| {
            let plain = !part.is_empty()
                && part.bytes().all(|b| b.is_ascii_digit())
                && (part == "0" || !part.starts_with('0'));
            plain
                .then(|| part.parse().ok())
                .flatten()
                .ok_or(InvalidVersion)
        });
        let mut next = || parts.next().unwrap_or(Err(InvalidVersion));
        let version = Self {
            major: next()?,
            minor: next()?,
            patch: next()?,
        };
        if parts.next().is_some() {
            return Err(InvalidVersion);
        }
        Ok(version)
    }
}

impl TryFrom<String> for Version {
    type Error = InvalidVersion;

    fn try_from(text: String) -> Result<Self, InvalidVersion> {
        text.parse()
    }
}

impl From<Version> for String {
    fn from(version: Version) -> Self {
        version.to_string()
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_compare_by_number() {
        let v = |s: &str| s.parse::<Version>().unwrap();
        assert!(v("0.10.0") > v("0.9.9"));
        assert!(v("1.0.0") > v("0.99.99"));
        assert_eq!(v("0.20.1").to_string(), "0.20.1");
    }

    #[test]
    fn anything_but_three_plain_numbers_is_refused() {
        for bad in [
            "",
            "1",
            "1.2",
            "1.2.3.4",
            "1.2.",
            ".1.2",
            "1.2.x",
            "v1.2.3",
            "1.2.3-rc.1",
            "01.2.3",
            "+1.2.3",
            " 1.2.3",
            "1.2.99999999999",
        ] {
            assert_eq!(bad.parse::<Version>(), Err(InvalidVersion), "{bad:?}");
        }
    }

    #[test]
    fn this_program_has_a_version() {
        assert!(Version::current() > "0.0.0".parse().unwrap());
    }
}
