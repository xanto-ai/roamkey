//! Default-on logging to a size-capped, rotating file.
//!
//! Under LaunchServices (and the GUI-spawned daemon) stderr goes to
//! `/dev/null`, so ordinary log output is lost exactly when a field
//! problem needs diagnosing. [`init`] installs the `env_logger` logger with
//! a writer that tees every record to stderr *and* to
//! `<log dir>/<file name>` (see [`crate::panic_log::log_dir`]).
//!
//! Each process role writes its own file so two processes never rotate the
//! same path. The file rotates at [`MAX_FILE_BYTES`], keeping
//! [`KEEP_ROTATED`] older generations (`name.1` is the newest).
//!
//! `MOUSEHOP_LOG_LEVEL` keeps selecting the filter; `MOUSEHOP_LOG_FILE=0`
//! disables the file and restores stderr-only logging.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use env_logger::{Env, Target};

/// Default filter when `MOUSEHOP_LOG_LEVEL` is unset: `info` everywhere,
/// plus `debug` for the edge-crossing / handover paths that field bugs
/// usually need. Excludes the chattier per-second debug output (GUI
/// permission polling, listener interface watching).
pub const DEFAULT_FILTER: &str =
    "info,mousehop::capture=debug,mousehop::emulation=debug,mousehop_input_capture=debug";

/// Rotate once the active file would exceed this size.
pub const MAX_FILE_BYTES: u64 = 20 * 1024 * 1024;

/// Number of rotated generations kept besides the active file.
pub const KEEP_ROTATED: usize = 3;

/// Initialize logging. `file_name` is the logfile for this process role
/// (e.g. `mousehop.log` for the daemon). Falls back to stderr-only logging
/// when the file is disabled or cannot be opened.
pub fn init(file_name: &str) {
    let env = Env::default().filter_or("MOUSEHOP_LOG_LEVEL", DEFAULT_FILTER);
    let mut builder = env_logger::Builder::from_env(env);
    let file = file_enabled()
        .then(crate::panic_log::log_dir)
        .flatten()
        .and_then(|dir| RotatingFile::open(dir.join(file_name), MAX_FILE_BYTES, KEEP_ROTATED).ok());
    if let Some(file) = file {
        builder.target(Target::Pipe(Box::new(Tee { file })));
    }
    builder.init();
}

fn file_enabled() -> bool {
    !matches!(
        std::env::var("MOUSEHOP_LOG_FILE").as_deref(),
        Ok("0" | "false" | "off")
    )
}

/// Writes every record to stderr (best-effort) and to the rotating file.
struct Tee {
    file: RotatingFile,
}

impl Write for Tee {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let _ = io::stderr().write_all(buf);
        self.file.write_all(buf)?;
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        let _ = io::stderr().flush();
        self.file.flush()
    }
}

/// Append-only file that rotates by size: `name` → `name.1` → … →
/// `name.<keep>`, dropping the oldest.
pub struct RotatingFile {
    path: PathBuf,
    file: File,
    size: u64,
    max_bytes: u64,
    keep: usize,
}

impl RotatingFile {
    pub fn open(path: PathBuf, max_bytes: u64, keep: usize) -> io::Result<Self> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let file = OpenOptions::new().create(true).append(true).open(&path)?;
        let size = file.metadata()?.len();
        Ok(Self {
            path,
            file,
            size,
            max_bytes,
            keep,
        })
    }

    fn rotated(&self, generation: usize) -> PathBuf {
        let mut name = self.path.as_os_str().to_owned();
        name.push(format!(".{generation}"));
        PathBuf::from(name)
    }

    fn rotate(&mut self) -> io::Result<()> {
        if self.keep == 0 {
            // No history: just start the file over.
            self.file = OpenOptions::new()
                .create(true)
                .write(true)
                .truncate(true)
                .open(&self.path)?;
        } else {
            for generation in (1..self.keep).rev() {
                rename_if_exists(&self.rotated(generation), &self.rotated(generation + 1))?;
            }
            rename_if_exists(&self.path, &self.rotated(1))?;
            self.file = OpenOptions::new()
                .create(true)
                .append(true)
                .open(&self.path)?;
        }
        self.size = 0;
        Ok(())
    }
}

fn rename_if_exists(from: &Path, to: &Path) -> io::Result<()> {
    match fs::rename(from, to) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        r => r,
    }
}

impl Write for RotatingFile {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        // Rotate before a record that would overflow, so records are never
        // split across files. An oversized single record still lands whole.
        if self.size > 0 && self.size + buf.len() as u64 > self.max_bytes {
            self.rotate()?;
        }
        let n = self.file.write(buf)?;
        self.size += n as u64;
        Ok(n)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.file.flush()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "mousehop-file-log-{tag}-{}-{:?}",
            std::process::id(),
            std::time::SystemTime::now()
        ));
        fs::create_dir_all(&dir).expect("temp dir");
        dir
    }

    fn read(path: &Path) -> String {
        fs::read_to_string(path).unwrap_or_default()
    }

    #[test]
    fn rotates_by_size_and_keeps_bounded_history() {
        let dir = temp_dir("rotate");
        let path = dir.join("mousehop.log");
        let mut log = RotatingFile::open(path.clone(), 10, 2).expect("open");

        for record in ["aaaaaa\n", "bbbbbb\n", "cccccc\n", "dddddd\n"] {
            log.write_all(record.as_bytes()).expect("write");
        }

        // Each 7-byte record overflows a 10-byte file holding one record.
        assert_eq!(read(&path), "dddddd\n");
        assert_eq!(read(&dir.join("mousehop.log.1")), "cccccc\n");
        assert_eq!(read(&dir.join("mousehop.log.2")), "bbbbbb\n");
        // The oldest generation beyond `keep` is dropped.
        assert!(!dir.join("mousehop.log.3").exists());
        fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn appends_to_existing_file_and_counts_its_size() {
        let dir = temp_dir("append");
        let path = dir.join("mousehop.log");
        fs::write(&path, "previous run\n").expect("seed");

        let mut log = RotatingFile::open(path.clone(), 1024, 1).expect("open");
        log.write_all(b"this run\n").expect("write");
        assert_eq!(read(&path), "previous run\nthis run\n");

        // A reopened file near the cap rotates on the next record.
        let mut log = RotatingFile::open(path.clone(), 25, 1).expect("reopen");
        log.write_all(b"overflow\n").expect("write");
        assert_eq!(read(&path), "overflow\n");
        assert_eq!(
            read(&dir.join("mousehop.log.1")),
            "previous run\nthis run\n"
        );
        fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn oversized_record_is_written_whole() {
        let dir = temp_dir("oversized");
        let path = dir.join("mousehop.log");
        let mut log = RotatingFile::open(path.clone(), 4, 1).expect("open");
        log.write_all(b"longer than the cap\n").expect("write");
        assert_eq!(read(&path), "longer than the cap\n");
        fs::remove_dir_all(dir).ok();
    }
}
