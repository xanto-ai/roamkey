//! Updating RoamKey on this computer and the ones it controls (feature 015,
//! U03 and U04): what the daemon reports to the frontends.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Defines an enum whose values are also sent between computers as one byte.
macro_rules! coded {
    ($(#[$meta:meta])* $name:ident { $($(#[$vmeta:meta])* $variant:ident = $code:literal,)+ }) => {
        $(#[$meta])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
        #[repr(u8)]
        pub enum $name { $($(#[$vmeta])* $variant = $code,)+ }

        impl $name {
            pub const ALL: &[Self] = &[$(Self::$variant),+];

            pub fn code(self) -> u8 {
                self as u8
            }

            pub fn from_code(code: u8) -> Option<Self> {
                Self::ALL.iter().copied().find(|v| v.code() == code)
            }
        }
    };
}

coded! {
    /// Whether RoamKey can replace itself on a computer.
    UpdateSupport {
        Yes = 0,
        /// There is no installer for this system (Linux).
        Platform = 1,
        /// macOS: running from a disk image or a read-only copy.
        DiskImage = 2,
        /// The folder RoamKey is in cannot be written to.
        NotWritable = 3,
        /// Not installed with the installer, for example built from source.
        NotInstalled = 4,
        /// This build has no release key to check new versions with.
        NoKeys = 5,
    }
}

coded! {
    /// What a computer is doing about the current update.
    ComputerStage {
        Idle = 0,
        Downloading = 1,
        /// Checking and unpacking what was downloaded.
        Checking = 2,
        Ready = 3,
        Installing = 4,
        Done = 5,
        Failed = 6,
        /// The new version did not work; the old one is running again.
        RolledBack = 7,
    }
}

coded! {
    /// Why something about an update did not work. Code 0 on the wire is "no error".
    UpdateError {
        /// No information about new versions could be fetched.
        NoInfo = 1,
        /// That information is not signed by us or does not make sense.
        BadInfo = 2,
        /// The version is not offered or was withdrawn.
        NotOffered = 3,
        Download = 4,
        /// The downloaded file is not the one that was published.
        Corrupt = 5,
        /// The program is not signed by the publisher of this one.
        Publisher = 6,
        NoSpace = 7,
        NotWritable = 8,
        SystemTooOld = 9,
        /// Replacing the program failed; the old version still runs.
        Install = 10,
        /// The new version did not start; the old one was put back.
        DidNotStart = 11,
        /// Busy with another update.
        Busy = 12,
        /// The computer was turned off or RoamKey was closed halfway.
        Interrupted = 13,
        Offline = 14,
        /// Did not come back after installing.
        Missing = 15,
        Other = 16,
    }
}

/// Result of looking for a new version.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum UpdateCheck {
    #[default]
    Never,
    Checking,
    UpToDate,
    /// At least one computer can be updated.
    Available,
    Failed(UpdateError),
}

/// The newest version on offer.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateOffer {
    pub version: String,
    /// `YYYY-MM-DD`
    pub published: String,
    /// Language code to text; always has `en`.
    pub notes: BTreeMap<String, String>,
    /// Web page with the installers and the full notes.
    pub page: String,
    /// The user does not want to be reminded of this version.
    pub skipped: bool,
}

/// Where the user starts an update.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum UpdateLead {
    /// On this computer.
    #[default]
    Here,
    /// On the host this computer belongs to.
    Host { name: String },
}

/// What an update started now would do with a computer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum UpdatePlan {
    Update,
    /// It already runs this version or a newer one.
    Current,
    /// Not connected, or it has not said yet what it runs.
    Offline,
    /// It has to be updated by hand.
    Manual(UpdateSupport),
    /// Its version is from before RoamKey could update itself.
    TooOld,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateComputer {
    /// Certificate fingerprint, or the tile key of a computer without one.
    pub key: String,
    pub name: String,
    pub this: bool,
    /// `None` while unknown.
    pub version: Option<String>,
    pub plan: UpdatePlan,
    /// Taking part in the current run.
    pub in_run: bool,
    pub stage: ComputerStage,
    /// Of the download, 0-100.
    pub percent: u8,
    pub error: Option<UpdateError>,
    /// The system does not let RoamKey control it, as can happen after an
    /// update: the user has to allow it again on that computer.
    pub needs_permission: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum UpdatePhase {
    Preparing,
    /// Everything is ready, but files are still being transferred.
    WaitingForFiles,
    /// A computer is not ready; the user decides.
    Blocked,
    Countdown {
        secs: u8,
    },
    Installing,
    /// Results are in; shown until dismissed.
    Finished,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateRun {
    pub version: String,
    /// Name of the host that started it; `None` when started here.
    pub started_by: Option<String>,
    pub phase: UpdatePhase,
}

/// Everything a frontend shows about updates; always sent as a whole.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateView {
    /// Version of this computer.
    pub current: String,
    pub auto_check: bool,
    pub support: UpdateSupport,
    pub check: UpdateCheck,
    pub offer: Option<UpdateOffer>,
    pub lead: UpdateLead,
    /// This computer first, then the ones it controls.
    pub computers: Vec<UpdateComputer>,
    pub run: Option<UpdateRun>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_are_the_ones_on_the_wire() {
        assert_eq!(UpdateSupport::NoKeys.code(), 5);
        assert_eq!(ComputerStage::RolledBack.code(), 7);
        assert_eq!(UpdateError::Other.code(), 16);
        assert_eq!(UpdateError::from_code(0), None);
        for error in UpdateError::ALL {
            assert_eq!(UpdateError::from_code(error.code()), Some(*error));
        }
    }
}
