//! What is remembered between starts (data-model D03 and D04). All files are
//! in the `update` folder next to `config.toml`.

use std::{
    fs::{self, File},
    io::{self, Write},
    path::{Path, PathBuf},
};

use roamkey_ipc::update::UpdateError;
use serde::{Deserialize, Serialize, de::DeserializeOwned};

use super::version::Version;

const STATE: &str = "state.json";
const RUN: &str = "run.json";

/// Everything about updates that is not a user setting.
#[derive(Clone, Debug)]
pub struct Store {
    dir: PathBuf,
}

/// D03
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct State {
    /// The last genuine information, as received; check it again before use.
    pub feed: Option<String>,
    pub seen_sequence: u64,
    /// Unix seconds of the last successful check.
    pub last_check: Option<u64>,
    /// The version a system notification was shown for.
    pub notified: Option<Version>,
}

/// D04: the update this computer started, from the moment it installs.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunRecord {
    #[serde(with = "hex_id")]
    pub id: u64,
    pub version: Version,
    pub phase: RunPhase,
    /// Unix seconds.
    pub started: u64,
    pub computers: Vec<RunComputer>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RunPhase {
    Installing,
    Finished,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunComputer {
    pub fingerprint: String,
    pub name: String,
    pub outcome: Outcome,
    pub error: Option<UpdateError>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    Waiting,
    Done,
    Failed,
    Missing,
}

impl Store {
    /// `config_dir` is the folder `config.toml` is in.
    pub fn new(config_dir: &Path) -> Self {
        Self {
            dir: config_dir.join("update"),
        }
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// Where installers are downloaded to.
    pub fn download_dir(&self) -> PathBuf {
        self.dir.join("download")
    }

    /// The default when missing or unreadable.
    pub fn load_state(&self) -> State {
        self.load(STATE).unwrap_or_default()
    }

    pub fn save_state(&self, state: &State) -> io::Result<()> {
        self.save(STATE, state)
    }

    pub fn load_run(&self) -> Option<RunRecord> {
        self.load(RUN)
    }

    /// `None` removes the record.
    pub fn save_run(&self, run: Option<&RunRecord>) -> io::Result<()> {
        match run {
            Some(run) => self.save(RUN, run),
            None => match fs::remove_file(self.dir.join(RUN)) {
                Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
                _ => Ok(()),
            },
        }
    }

    fn load<T: DeserializeOwned>(&self, name: &str) -> Option<T> {
        let content = match fs::read(self.dir.join(name)) {
            Ok(content) => content,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return None,
            Err(e) => {
                log::warn!("cannot read update/{name}, going on without it: {e}");
                return None;
            }
        };
        serde_json::from_slice(&content)
            .inspect_err(|e| {
                // Not all of the error: it can quote names of computers.
                log::warn!(
                    "update/{name} is damaged, going on without it: {:?} error in line {} column {}",
                    e.classify(),
                    e.line(),
                    e.column()
                );
            })
            .ok()
    }

    /// A crash leaves either the old or the new content.
    fn save(&self, name: &str, value: &impl Serialize) -> io::Result<()> {
        let content = serde_json::to_vec_pretty(value)?;
        fs::create_dir_all(&self.dir)?;
        let temp = self.dir.join(format!("{name}.tmp"));
        let result = File::create(&temp)
            .and_then(|mut file| {
                file.write_all(&content)?;
                file.sync_all()
            })
            .and_then(|()| fs::rename(&temp, self.dir.join(name)));
        if result.is_err() {
            let _ = fs::remove_file(&temp);
        }
        result
    }
}

/// An update's number as 16 hex digits: JSON readers elsewhere do not keep all
/// digits of large numbers.
pub(super) mod hex_id {
    use serde::{Deserialize, Deserializer, Serializer, de::Error};

    pub fn serialize<S: Serializer>(id: &u64, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(&format_args!("{id:016x}"))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<u64, D::Error> {
        let text = String::deserialize(deserializer)?;
        let digits = text.len() == 16 && text.bytes().all(|b| b.is_ascii_hexdigit());
        digits
            .then(|| u64::from_str_radix(&text, 16).ok())
            .flatten()
            .ok_or_else(|| D::Error::custom("not 16 hex digits"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A store in a new folder, removed again at the end.
    struct Folder(PathBuf, Store);

    impl Folder {
        fn new(name: &str) -> Self {
            let dir = std::env::temp_dir().join(format!(
                "roamkey-update-store-{name}-{}",
                std::process::id()
            ));
            let _ = fs::remove_dir_all(&dir);
            // Not created: the first save has to.
            let store = Store::new(&dir);
            Self(dir, store)
        }

        fn names(&self) -> Vec<String> {
            let mut names: Vec<_> = fs::read_dir(self.1.dir())
                .unwrap()
                .map(|e| e.unwrap().file_name().into_string().unwrap())
                .collect();
            names.sort();
            names
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn state() -> State {
        State {
            feed: Some("{\"format\": 1}\n".to_owned()),
            seen_sequence: u64::MAX,
            last_check: Some(1_766_620_800),
            notified: Some("0.20.0".parse().unwrap()),
        }
    }

    fn run() -> RunRecord {
        RunRecord {
            id: 0xab,
            version: "0.20.0".parse().unwrap(),
            phase: RunPhase::Installing,
            started: 1_766_620_800,
            computers: vec![
                RunComputer {
                    fingerprint: "aa:bb".to_owned(),
                    name: "书房".to_owned(),
                    outcome: Outcome::Waiting,
                    error: None,
                },
                RunComputer {
                    fingerprint: "cc:dd".to_owned(),
                    name: "Laptop".to_owned(),
                    outcome: Outcome::Failed,
                    error: Some(UpdateError::NoSpace),
                },
            ],
        }
    }

    #[test]
    fn nothing_is_there_at_first() {
        let folder = Folder::new("empty");
        assert_eq!(folder.1.load_state(), State::default());
        assert_eq!(folder.1.load_run(), None);
        folder.1.save_run(None).unwrap();
        assert!(!folder.0.exists(), "reading leaves nothing behind");
    }

    #[test]
    fn what_was_saved_comes_back() {
        let folder = Folder::new("round-trip");
        let store = &folder.1;
        store.save_state(&State::default()).unwrap();
        store.save_state(&state()).unwrap();
        store.save_run(Some(&run())).unwrap();
        assert_eq!(folder.names(), ["run.json", "state.json"]);
        assert_eq!(store.load_state(), state());
        assert_eq!(store.load_run(), Some(run()));

        store.save_run(None).unwrap();
        assert_eq!(store.load_run(), None);
        assert_eq!(folder.names(), ["state.json"]);
    }

    #[test]
    fn the_run_is_written_as_documented() {
        let value = serde_json::to_value(run()).unwrap();
        assert_eq!(value["id"], "00000000000000ab");
        assert_eq!(value["version"], "0.20.0");
        assert_eq!(value["phase"], "installing");
        assert_eq!(value["computers"][1]["outcome"], "failed");
    }

    #[test]
    fn a_damaged_file_counts_as_missing() {
        let folder = Folder::new("damaged");
        let store = &folder.1;
        store.save_state(&state()).unwrap();
        store.save_run(Some(&run())).unwrap();
        let path = store.dir().join("run.json");
        let good = fs::read_to_string(&path).unwrap();
        for bad in [
            String::new(),
            good[..good.len() / 2].to_owned(),
            good.replace("00000000000000ab", "ab"),
            good.replace("\"00000000000000ab\"", "171"),
            good.replace("00000000000000ab", "+0000000000000ab"),
            good.replace("0.20.0", "new"),
        ] {
            assert_ne!(bad, good);
            fs::write(&path, &bad).unwrap();
            assert_eq!(store.load_run(), None, "{bad}");
        }

        fs::write(store.dir().join("state.json"), b"\xff{").unwrap();
        assert_eq!(store.load_state(), State::default());
        store.save_state(&state()).unwrap();
        assert_eq!(store.load_state(), state());
    }

    #[test]
    fn unknown_and_missing_fields_of_the_state_do_no_harm() {
        let folder = Folder::new("fields");
        let store = &folder.1;
        fs::create_dir_all(store.dir()).unwrap();
        let text = r#"{ "seen_sequence": 5, "later": [1] }"#;
        fs::write(store.dir().join("state.json"), text).unwrap();
        let state = store.load_state();
        assert_eq!((state.seen_sequence, state.feed), (5, None));
    }
}
