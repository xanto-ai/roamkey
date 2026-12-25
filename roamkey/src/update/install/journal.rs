//! The record of an installation (data-model D05). The old version, the
//! swapping program and the new version write it in turns.

use std::{
    fs::{self, File},
    io::{self, Write},
    path::{Path, PathBuf},
    thread,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use roamkey_ipc::update::UpdateError;
use serde::{Deserialize, Serialize};

use crate::update::version::Version;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Journal {
    pub run: u64,
    pub from_version: Version,
    pub to_version: Version,
    pub status: Status,
    #[serde(default)]
    pub error: Option<UpdateError>,
    pub installed: PathBuf,
    /// The new version; after the swap, the old one.
    pub staged: PathBuf,
    /// Name of the host that started the update; `None` when started here.
    #[serde(default)]
    pub started_by: Option<String>,
    pub relaunch: Relaunch,
    /// Processes to wait for: the daemon and its frontend.
    #[serde(default)]
    pub pids: Vec<u32>,
    /// The swapping program has started. Seeing this when it starts means that
    /// it was cut off before and has to repair things instead.
    #[serde(default)]
    pub begun: bool,
    /// The result was handed out by [`super::startup`]; it is not news any more.
    #[serde(default)]
    pub reported: bool,
    /// Unix seconds of the last change.
    pub updated: u64,
}

/// Where the journal is kept.
pub fn path(work_dir: &Path) -> PathBuf {
    work_dir.join("install.json")
}

impl Journal {
    /// `None` when there is none, or none that makes sense.
    pub fn load(path: &Path) -> Option<Self> {
        let text = match fs::read(path) {
            Ok(text) => text,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return None,
            Err(e) => {
                log::warn!("cannot read {}: {e}", path.display());
                return None;
            }
        };
        serde_json::from_slice(&text)
            .inspect_err(|e| log::warn!("ignoring {}: {e}", path.display()))
            .ok()
    }

    /// Replace the journal at `path` in one step, so that it is never seen, or
    /// left by a power cut, half written.
    pub fn save(&mut self, path: &Path) -> io::Result<()> {
        self.updated = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |now| now.as_secs());
        write_atomically(path, &serde_json::to_vec_pretty(self)?)
    }
}

pub(super) fn write_atomically(path: &Path, content: &[u8]) -> io::Result<()> {
    let temporary = path.with_extension("tmp");
    let mut file = File::create(&temporary)?;
    file.write_all(content)?;
    file.sync_all()?;
    drop(file);
    // Windows refuses while another process is just reading the old one.
    let mut attempt = 1;
    while let Err(e) = fs::rename(&temporary, path) {
        if attempt == 20 {
            let _ = fs::remove_file(&temporary);
            return Err(e);
        }
        attempt += 1;
        thread::sleep(Duration::from_millis(50));
    }
    // The new name has to reach the disk as well.
    #[cfg(unix)]
    if let Some(dir) = path.parent() {
        File::open(dir)?.sync_all()?;
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Swapping,
    /// Swapped; waiting for the new version to say it works.
    Starting,
    Confirmed,
    RolledBack,
}

impl Status {
    pub fn is_final(self) -> bool {
        matches!(self, Self::Confirmed | Self::RolledBack)
    }
}

/// How to open RoamKey again.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Relaunch {
    /// The application; `hidden` without showing its window.
    App { hidden: bool },
    /// Only the daemon, which was running without a frontend, with the same
    /// arguments.
    Daemon { args: Vec<String> },
}

#[cfg(test)]
mod tests {
    use super::{super::tests::Scratch, *};

    fn journal() -> Journal {
        Journal {
            run: 7,
            from_version: "0.20.0".parse().unwrap(),
            to_version: "0.21.0".parse().unwrap(),
            status: Status::Swapping,
            error: None,
            installed: "/a/RoamKey.app".into(),
            staged: "/a/new/RoamKey.app".into(),
            started_by: None,
            relaunch: Relaunch::App { hidden: true },
            pids: vec![1, 2],
            begun: false,
            reported: false,
            updated: 0,
        }
    }

    #[test]
    fn a_saved_journal_reads_back_and_replaces_the_previous_one() {
        let dir = Scratch::new();
        let path = path(&dir.0);
        assert_eq!(Journal::load(&path), None);

        let mut journal = journal();
        journal.save(&path).unwrap();
        assert!(journal.updated > 0);
        assert_eq!(Journal::load(&path).as_ref(), Some(&journal));

        journal.status = Status::RolledBack;
        journal.error = Some(UpdateError::DidNotStart);
        journal.save(&path).unwrap();
        assert_eq!(Journal::load(&path), Some(journal));
        assert_eq!(fs::read_dir(&dir.0).unwrap().count(), 1);
    }

    #[test]
    fn a_damaged_journal_counts_as_none() {
        let dir = Scratch::new();
        let path = path(&dir.0);
        let mut journal = journal();
        journal.save(&path).unwrap();
        let text = fs::read(&path).unwrap();
        for damaged in [&text[..text.len() / 2], b"", b"{}", b"\0\0\0"] {
            fs::write(&path, damaged).unwrap();
            assert_eq!(Journal::load(&path), None);
        }
    }

    #[test]
    fn unknown_and_missing_optional_fields_are_fine() {
        let text = r#"{
            "run": 1, "from_version": "0.20.0", "to_version": "0.21.0",
            "status": "rolled_back", "installed": "/a", "staged": "/b",
            "relaunch": { "Daemon": { "args": ["daemon"] } },
            "updated": 5, "from_the_future": true
        }"#;
        let journal: Journal = serde_json::from_str(text).unwrap();
        assert_eq!(journal.status, Status::RolledBack);
        assert!(!journal.begun && !journal.reported && journal.pids.is_empty());
    }
}
