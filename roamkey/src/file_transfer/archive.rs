//! Streaming archive format for clipboard file transfer.
//!
//! The sender walks the copied roots and writes a flat sequence of entries;
//! the receiver recreates them under a staging directory. File contents are
//! streamed in chunks, so memory use is independent of file size. Integrity
//! and authenticity come from the TLS channel underneath.
//!
//! ```text
//! stream := MAGIC entry* END
//! entry  := kind:u8 path_len:u32 path:utf8 mode:u32 body
//! body   := (dir)     nothing
//!         | (file)    size:u64 bytes[size]
//!         | (symlink) target_len:u32 target:utf8
//! END    := kind 0
//! ```
//!
//! Paths are relative, `/`-separated and go through [`NameMapper`] on
//! receipt: no absolute paths, `..`, or writes through a symlink received
//! earlier in the stream, and names the local system cannot hold are
//! rewritten.

use std::collections::HashSet;
use std::io;
use std::path::{Path, PathBuf};

use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};

use super::failure::{self, Reason};
use super::names::{self, NameMapper, NameRules};

const MAGIC: &[u8; 8] = b"MHFILES1";
const KIND_END: u8 = 0;
const KIND_DIR: u8 = 1;
const KIND_FILE: u8 = 2;
const KIND_SYMLINK: u8 = 3;
const MAX_PATH_LEN: u32 = 64 * 1024;
const CHUNK: usize = 256 * 1024;

/// Byte/file counters reported while a stream is written or read.
pub(crate) trait Progress: Send {
    fn advance(&mut self, bytes: u64);
}

impl Progress for () {
    fn advance(&mut self, _: u64) {}
}

/// Runs a callback once, when the total first reaches a limit.
#[cfg(any(target_os = "macos", windows, test))]
pub(crate) struct OnceAt<F> {
    remaining: u64,
    callback: Option<F>,
}

#[cfg(any(target_os = "macos", windows, test))]
impl<F: FnOnce() + Send> OnceAt<F> {
    pub(crate) fn new(limit: u64, callback: F) -> Self {
        Self {
            remaining: limit,
            callback: Some(callback),
        }
    }
}

#[cfg(any(target_os = "macos", windows, test))]
impl<F: FnOnce() + Send> Progress for OnceAt<F> {
    fn advance(&mut self, bytes: u64) {
        self.remaining = self.remaining.saturating_sub(bytes);
        if self.remaining == 0 {
            if let Some(callback) = self.callback.take() {
                callback();
            }
        }
    }
}

/// What the sender does with symlinks (and Windows directory junctions,
/// which the standard library reports as symlinks too).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LinkMode {
    /// Send a link entry with its target. The receiver decides.
    Emit,
    /// Send a link entry without its target, which may be a full path here:
    /// receivers of drags refuse any link before they read the target.
    #[cfg_attr(not(any(target_os = "macos", windows)), allow(dead_code))]
    Mark,
    /// Leave the link out and count it.
    Skip,
}

/// Mode for copy and paste. Drags always use [`LinkMode::Mark`].
pub(crate) fn paste_link_mode() -> LinkMode {
    if cfg!(windows) {
        LinkMode::Skip
    } else {
        LinkMode::Emit
    }
}

/// Result of [`write_archive`].
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Packed {
    /// Entries written.
    pub(crate) entries: u64,
    pub(crate) skipped_links: u32,
}

/// Result of reading an archive.
#[derive(Debug, Default)]
pub(crate) struct Unpacked {
    /// Top-level entries in stream order. Empty if all of them were links
    /// that got skipped.
    pub(crate) roots: Vec<PathBuf>,
    pub(crate) renames: Vec<names::Rename>,
    /// Only ever non-zero when pasting on Windows.
    pub(crate) skipped_links: u32,
}

/// Size summary of a set of roots, used for the offer metadata.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Summary {
    pub(crate) total_bytes: u64,
    pub(crate) file_count: u64,
}

/// Walk `roots` (blocking) and sum regular-file sizes. Symlinks are
/// counted as entries but not followed.
pub(crate) fn summarize(roots: &[PathBuf]) -> io::Result<Summary> {
    let mut summary = Summary::default();
    let mut stack: Vec<PathBuf> = roots.to_vec();
    while let Some(path) = stack.pop() {
        let meta = std::fs::symlink_metadata(&path)?;
        if meta.is_dir() {
            for entry in std::fs::read_dir(&path)? {
                stack.push(entry?.path());
            }
        } else {
            summary.file_count += 1;
            if meta.is_file() {
                summary.total_bytes += meta.len();
            }
        }
    }
    Ok(summary)
}

fn root_name(root: &Path) -> io::Result<String> {
    root.file_name()
        .and_then(|n| n.to_str())
        .map(str::to_owned)
        .ok_or_else(|| invalid(format!("unsupported root path {}", root.display())))
}

fn invalid(msg: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, msg.into())
}

#[cfg(unix)]
fn mode_of(meta: &std::fs::Metadata) -> u32 {
    use std::os::unix::fs::PermissionsExt;
    meta.permissions().mode() & 0o7777
}

#[cfg(not(unix))]
fn mode_of(_: &std::fs::Metadata) -> u32 {
    0o644
}

async fn write_header<W: AsyncWrite + Unpin>(
    w: &mut W,
    kind: u8,
    path: &str,
    mode: u32,
) -> io::Result<()> {
    w.write_u8(kind).await?;
    w.write_u32(path.len() as u32).await?;
    w.write_all(path.as_bytes()).await?;
    w.write_u32(mode).await
}

/// Make the system ask now, if it is going to, whether this program may read
/// the folders that `roots` are in. The answer can take the user a while.
async fn await_access(roots: &[PathBuf]) {
    let mut seen = HashSet::new();
    for root in roots {
        if seen.contains(&root.parent()) {
            continue;
        }
        // Whatever goes wrong here goes wrong again when sending.
        match tokio::fs::symlink_metadata(root).await {
            Ok(meta) if meta.is_dir() => drop(tokio::fs::read_dir(root).await),
            Ok(meta) if meta.is_file() => drop(tokio::fs::File::open(root).await),
            _ => continue,
        }
        seen.insert(root.parent());
    }
}

/// Write `roots` (each sent under its own file name) to `w`. Links are
/// never followed, whatever `links` says.
pub(crate) async fn write_archive<W: AsyncWrite + Unpin>(
    roots: &[PathBuf],
    w: &mut W,
    progress: &mut dyn Progress,
    links: LinkMode,
) -> io::Result<Packed> {
    let mut packed = Packed::default();
    // Before the first byte: from then on the receiver takes a long silence
    // for a lost connection.
    await_access(roots).await;
    w.write_all(MAGIC).await?;
    let mut buf = vec![0u8; CHUNK];
    for root in roots {
        // (absolute source path, relative wire path); depth-first so a
        // directory always precedes its contents.
        let mut stack = vec![(root.clone(), root_name(root)?)];
        while let Some((path, rel)) = stack.pop() {
            let meta = tokio::fs::symlink_metadata(&path).await?;
            let mode = mode_of(&meta);
            if meta.file_type().is_symlink() {
                if links == LinkMode::Skip {
                    log::debug!("leaving out link {}", path.display());
                    packed.skipped_links += 1;
                    continue;
                }
                let target = match links {
                    LinkMode::Mark => PathBuf::new(),
                    _ => tokio::fs::read_link(&path).await?,
                };
                let target = target
                    .to_str()
                    .ok_or_else(|| invalid(format!("non-UTF-8 link {}", path.display())))?;
                packed.entries += 1;
                write_header(w, KIND_SYMLINK, &rel, mode).await?;
                w.write_u32(target.len() as u32).await?;
                w.write_all(target.as_bytes()).await?;
            } else if meta.is_dir() {
                packed.entries += 1;
                write_header(w, KIND_DIR, &rel, mode).await?;
                let mut children = Vec::new();
                let mut dir = tokio::fs::read_dir(&path).await?;
                while let Some(entry) = dir.next_entry().await? {
                    let name = entry.file_name();
                    let Some(name) = name.to_str() else {
                        log::warn!("skipping non-UTF-8 name in {}", path.display());
                        continue;
                    };
                    children.push((entry.path(), format!("{rel}/{name}")));
                }
                // Reverse-sorted so they pop in name order.
                children.sort_by(|a, b| b.1.cmp(&a.1));
                stack.extend(children);
            } else if meta.is_file() {
                let size = meta.len();
                packed.entries += 1;
                write_header(w, KIND_FILE, &rel, mode).await?;
                w.write_u64(size).await?;
                let mut file = tokio::fs::File::open(&path).await?;
                let mut remaining = size;
                while remaining > 0 {
                    let want = remaining.min(CHUNK as u64) as usize;
                    let n = file.read(&mut buf[..want]).await?;
                    if n == 0 {
                        // Truncated while sending: the receiver can't be
                        // told the new size mid-entry, so abort.
                        return Err(io::Error::new(
                            io::ErrorKind::UnexpectedEof,
                            format!("{} shrank while being sent", path.display()),
                        ));
                    }
                    w.write_all(&buf[..n]).await?;
                    remaining -= n as u64;
                    progress.advance(n as u64);
                }
            } else {
                log::warn!("skipping special file {}", path.display());
            }
        }
    }
    w.write_u8(KIND_END).await?;
    w.flush().await?;
    Ok(packed)
}

async fn read_string<R: AsyncRead + Unpin>(r: &mut R) -> io::Result<String> {
    let len = r.read_u32().await?;
    if len > MAX_PATH_LEN {
        return Err(invalid(format!("path too long ({len} bytes)")));
    }
    let mut bytes = vec![0u8; len as usize];
    r.read_exact(&mut bytes).await?;
    String::from_utf8(bytes).map_err(|_| invalid("non-UTF-8 path"))
}

#[cfg(unix)]
async fn set_mode(path: &Path, mode: u32) {
    use std::os::unix::fs::PermissionsExt;
    // Keep the owner able to read/write so staging cleanup always works.
    let mode = (mode & 0o777) | 0o600;
    if let Err(e) = tokio::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).await {
        log::debug!("failed to set mode on {}: {e}", path.display());
    }
}

#[cfg(not(unix))]
async fn set_mode(_: &Path, _: u32) {}

/// What the receiver does with a link entry.
#[derive(Clone, Copy, PartialEq, Eq)]
enum LinkPolicy {
    /// Recreate it (where the system has POSIX symlinks).
    Create,
    /// Leave it out and count it.
    Skip,
    /// Fail the whole transfer with [`Reason::ContainsLink`].
    Refuse,
}

/// Read a stream written by [`write_archive`] into `dest` (which must
/// exist and be empty). On failure everything created is removed again;
/// `dest` itself is left to the caller.
pub(crate) async fn read_archive<R: AsyncRead + Unpin>(
    r: &mut R,
    dest: &Path,
    progress: &mut dyn Progress,
) -> io::Result<Unpacked> {
    read_paste(r, dest, progress, NameRules::local()).await
}

async fn read_paste<R: AsyncRead + Unpin>(
    r: &mut R,
    dest: &Path,
    progress: &mut dyn Progress,
    rules: NameRules,
) -> io::Result<Unpacked> {
    let links = match rules {
        NameRules::Windows => LinkPolicy::Skip,
        NameRules::MacOs => LinkPolicy::Create,
    };
    unpack(r, dest, None, progress, links, rules).await
}

/// 应用可能自动打开或上传接收的文件，禁止拖放包引用接收机上的其他路径。
///
/// `final_dir` is where the entries will be moved afterwards, if known; its
/// path length counts towards the local limit.
#[cfg(any(target_os = "macos", windows))]
pub(crate) async fn read_drag_archive<R: AsyncRead + Unpin>(
    r: &mut R,
    dest: &Path,
    final_dir: Option<&Path>,
    progress: &mut dyn Progress,
) -> io::Result<Unpacked> {
    let rules = NameRules::local();
    unpack(r, dest, final_dir, progress, LinkPolicy::Refuse, rules).await
}

async fn unpack<R: AsyncRead + Unpin>(
    r: &mut R,
    dest: &Path,
    final_dir: Option<&Path>,
    progress: &mut dyn Progress,
    links: LinkPolicy,
    rules: NameRules,
) -> io::Result<Unpacked> {
    let mut out = Unpacked::default();
    let mut mapper = NameMapper::new(rules);
    let result = unpack_entries(
        r,
        dest,
        final_dir,
        progress,
        links,
        rules,
        &mut mapper,
        &mut out,
    );
    if let Err(e) = result.await {
        for root in &out.roots {
            remove_partial(root).await;
        }
        return Err(e);
    }
    for rename in mapper.renames() {
        // Debug-quoted: the names are remote input and must stay on one line.
        log::info!("renamed {:?} → {:?}", rename.from, rename.to);
    }
    if out.skipped_links > 0 {
        log::info!("left out {} link(s)", out.skipped_links);
    }
    out.renames = mapper.renames().to_vec();
    Ok(out)
}

/// Remove a top-level entry this module created, without following links.
async fn remove_partial(path: &Path) {
    let result = match tokio::fs::symlink_metadata(path).await {
        Ok(meta) if meta.is_dir() => tokio::fs::remove_dir_all(path).await,
        Ok(_) => tokio::fs::remove_file(path).await,
        Err(e) => Err(e),
    };
    if let Err(e) = result {
        log::warn!("failed to remove partial {}: {e}", path.display());
    }
}

/// Entries are added to `out.roots` only once created, so that a failed
/// transfer never removes something that was there before.
#[allow(clippy::too_many_arguments)]
async fn unpack_entries<R: AsyncRead + Unpin>(
    r: &mut R,
    dest: &Path,
    final_dir: Option<&Path>,
    progress: &mut dyn Progress,
    links: LinkPolicy,
    rules: NameRules,
    mapper: &mut NameMapper,
    out: &mut Unpacked,
) -> io::Result<()> {
    let mut magic = [0u8; 8];
    r.read_exact(&mut magic).await?;
    if &magic != MAGIC {
        return Err(invalid("not a roamkey file stream"));
    }
    // Wire paths of all links, created or not.
    let mut symlinks: HashSet<String> = HashSet::new();
    let mut buf = vec![0u8; CHUNK];
    loop {
        let kind = r.read_u8().await?;
        if kind == KIND_END {
            return Ok(());
        }
        let wire = read_string(r).await?;
        let mode = r.read_u32().await?;
        // Never write through a symlink that the stream itself created.
        if wire
            .match_indices('/')
            .any(|(at, _)| symlinks.contains(&wire[..at]))
        {
            return Err(invalid(format!("{wire:?} is inside a symlink")));
        }
        if kind == KIND_SYMLINK && links != LinkPolicy::Create {
            mapper.skip(&wire)?;
            if links == LinkPolicy::Refuse {
                return Err(failure::error(Reason::ContainsLink));
            }
            read_string(r).await?;
            out.skipped_links += 1;
            symlinks.insert(wire);
            continue;
        }
        let rel = mapper.map(&wire, kind == KIND_DIR)?;
        if final_dir.is_some_and(|dir| names::path_too_long(&dir.join(&rel), rules)) {
            return Err(failure::error(Reason::PathTooLong));
        }
        let target = dest.join(&rel);
        let is_root = !wire.contains('/');
        match kind {
            KIND_DIR => {
                tokio::fs::create_dir(&target).await?;
                if is_root {
                    out.roots.push(target.clone());
                }
                set_mode(&target, mode | 0o700).await;
            }
            KIND_FILE => {
                let size = r.read_u64().await?;
                let mut file = tokio::fs::OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(&target)
                    .await?;
                if is_root {
                    out.roots.push(target.clone());
                }
                let mut remaining = size;
                while remaining > 0 {
                    let want = remaining.min(CHUNK as u64) as usize;
                    let n = r.read(&mut buf[..want]).await?;
                    if n == 0 {
                        return Err(io::Error::new(
                            io::ErrorKind::UnexpectedEof,
                            "file stream ended early",
                        ));
                    }
                    file.write_all(&buf[..n]).await?;
                    remaining -= n as u64;
                    progress.advance(n as u64);
                }
                file.flush().await?;
                drop(file);
                set_mode(&target, mode).await;
            }
            KIND_SYMLINK => {
                let link = read_string(r).await?;
                #[cfg(unix)]
                {
                    tokio::fs::symlink(&link, &target).await?;
                    if is_root {
                        out.roots.push(target);
                    }
                }
                #[cfg(not(unix))]
                log::warn!("skipping symlink {wire:?} -> {link:?}");
                symlinks.insert(wire);
            }
            other => return Err(invalid(format!("unknown entry kind {other}"))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "roamkey-archive-{name}-{:016x}",
            crate::file_transfer::tls::random_u64()
        ));
        std::fs::create_dir(&dir).unwrap();
        dir
    }

    fn rt() -> tokio::runtime::Runtime {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
    }

    #[test]
    fn round_trips_files_dirs_and_symlinks() {
        let src = scratch("src");
        let dest = scratch("dest");
        std::fs::write(src.join("a.txt"), b"hello").unwrap();
        std::fs::create_dir_all(src.join("dir/sub")).unwrap();
        std::fs::write(src.join("dir/sub/big.bin"), vec![7u8; 3 * CHUNK + 5]).unwrap();
        std::fs::write(src.join("dir/empty"), b"").unwrap();
        #[cfg(unix)]
        std::os::unix::fs::symlink("sub/big.bin", src.join("dir/link")).unwrap();

        let roots = vec![src.join("a.txt"), src.join("dir")];
        let summary = summarize(&roots).unwrap();
        assert_eq!(summary.total_bytes, 5 + 3 * CHUNK as u64 + 5);

        let rt = rt();
        let mut wire = Vec::new();
        rt.block_on(write_archive(&roots, &mut wire, &mut (), LinkMode::Emit))
            .unwrap();
        let got = rt
            .block_on(read_archive(&mut wire.as_slice(), &dest, &mut ()))
            .unwrap()
            .roots;

        assert_eq!(got, vec![dest.join("a.txt"), dest.join("dir")]);
        assert_eq!(std::fs::read(dest.join("a.txt")).unwrap(), b"hello");
        assert_eq!(
            std::fs::read(dest.join("dir/sub/big.bin")).unwrap(),
            vec![7u8; 3 * CHUNK + 5]
        );
        assert!(std::fs::read(dest.join("dir/empty")).unwrap().is_empty());
        #[cfg(unix)]
        assert_eq!(
            std::fs::read_link(dest.join("dir/link")).unwrap(),
            PathBuf::from("sub/big.bin")
        );
        let _ = std::fs::remove_dir_all(src);
        let _ = std::fs::remove_dir_all(dest);
    }

    fn entry(kind: u8, path: &str) -> Vec<u8> {
        let mut v = vec![kind];
        v.extend_from_slice(&(path.len() as u32).to_be_bytes());
        v.extend_from_slice(path.as_bytes());
        v.extend_from_slice(&0o644u32.to_be_bytes());
        v
    }

    fn dir(path: &str) -> Vec<u8> {
        entry(KIND_DIR, path)
    }

    fn file(path: &str, body: &[u8]) -> Vec<u8> {
        let mut v = entry(KIND_FILE, path);
        v.extend_from_slice(&(body.len() as u64).to_be_bytes());
        v.extend_from_slice(body);
        v
    }

    fn link(path: &str, target: &str) -> Vec<u8> {
        let mut v = entry(KIND_SYMLINK, path);
        v.extend_from_slice(&(target.len() as u32).to_be_bytes());
        v.extend_from_slice(target.as_bytes());
        v
    }

    fn stream(entries: impl IntoIterator<Item = Vec<u8>>) -> Vec<u8> {
        let mut v = MAGIC.to_vec();
        v.extend(entries.into_iter().flatten());
        v.push(KIND_END);
        v
    }

    fn paste(stream: &[u8], dest: &Path, rules: NameRules) -> io::Result<Unpacked> {
        rt().block_on(read_paste(&mut &stream[..], dest, &mut (), rules))
    }

    fn drag(
        stream: &[u8],
        dest: &Path,
        final_dir: Option<&Path>,
        rules: NameRules,
    ) -> io::Result<Unpacked> {
        rt().block_on(unpack(
            &mut &stream[..],
            dest,
            final_dir,
            &mut (),
            LinkPolicy::Refuse,
            rules,
        ))
    }

    /// Everything below `dir`, `/`-separated and sorted.
    fn tree(dir: &Path) -> Vec<String> {
        let mut found = Vec::new();
        let mut stack = vec![dir.to_path_buf()];
        while let Some(at) = stack.pop() {
            for entry in std::fs::read_dir(at).unwrap() {
                let entry = entry.unwrap();
                let rel = entry.path().strip_prefix(dir).unwrap().to_owned();
                let parts: Vec<_> = rel.iter().map(|p| p.to_str().unwrap()).collect();
                found.push(parts.join("/"));
                if entry.file_type().unwrap().is_dir() {
                    stack.push(entry.path());
                }
            }
        }
        found.sort();
        found
    }

    fn reject(stream: Vec<u8>) {
        for rules in [NameRules::local(), NameRules::Windows] {
            let dest = scratch("reject");
            let res = paste(&stream, &dest, rules);
            assert!(res.is_err(), "stream should be rejected");
            assert!(tree(&dest).is_empty(), "partial files left behind");
            let _ = std::fs::remove_dir_all(dest);
        }
    }

    #[test]
    fn rejects_escaping_paths() {
        for bad in ["../x", "/etc/passwd", "a/../../x", "./a", ""] {
            let mut s = MAGIC.to_vec();
            s.extend(entry(KIND_DIR, bad));
            s.push(KIND_END);
            reject(s);
        }
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn drag_rejects_top_level_and_nested_symlinks_before_creation() {
        for link in ["link", "dir/link"] {
            let dest = tempfile::tempdir().unwrap();
            let mut stream = MAGIC.to_vec();
            if link.contains('/') {
                stream.extend(entry(KIND_DIR, "dir"));
            }
            stream.extend(entry(KIND_SYMLINK, link));
            stream.extend_from_slice(&4u32.to_be_bytes());
            stream.extend_from_slice(b"/tmp");
            stream.push(KIND_END);
            let err = rt()
                .block_on(read_drag_archive(
                    &mut stream.as_slice(),
                    dest.path(),
                    None,
                    &mut (),
                ))
                .unwrap_err();
            assert_eq!(failure::reason_of(&err), Some(Reason::ContainsLink));
            assert!(!dest.path().join(link).is_symlink());
        }
    }

    #[test]
    fn rejects_writes_through_received_symlink() {
        let mut s = MAGIC.to_vec();
        s.extend(entry(KIND_SYMLINK, "evil"));
        s.extend_from_slice(&4u32.to_be_bytes());
        s.extend_from_slice(b"/tmp");
        s.extend(entry(KIND_FILE, "evil/x"));
        s.extend_from_slice(&0u64.to_be_bytes());
        s.push(KIND_END);
        reject(s);
    }

    #[test]
    fn rejects_orphan_and_truncated_entries() {
        let mut orphan = MAGIC.to_vec();
        orphan.extend(entry(KIND_FILE, "missing/x"));
        orphan.extend_from_slice(&0u64.to_be_bytes());
        orphan.push(KIND_END);
        reject(orphan);

        let mut short = MAGIC.to_vec();
        short.extend(entry(KIND_FILE, "x"));
        short.extend_from_slice(&10u64.to_be_bytes());
        short.extend_from_slice(b"abc");
        reject(short);
    }

    #[test]
    fn windows_rules_rename_and_keep_the_structure() {
        let dest = scratch("win-names");
        let wire = stream([
            dir("a:b"),
            file("a:b/CON", b"1"),
            dir("a:b/sub."),
            file("a:b/sub./x", b"2"),
            dir("a?b"),
            file("a?b/x", b"3"),
            file("A_B", b"4"),
            file(r"..\..\evil", b"5"),
        ]);
        let got = paste(&wire, &dest, NameRules::Windows).unwrap();
        assert_eq!(
            got.roots,
            ["a_b", "a_b (1)", "A_B (2)", ".._.._evil"].map(|n| dest.join(n))
        );
        assert_eq!(
            tree(&dest),
            [
                ".._.._evil",
                "A_B (2)",
                "a_b",
                "a_b (1)",
                "a_b (1)/x",
                "a_b/CON_",
                "a_b/sub",
                "a_b/sub/x",
            ]
        );
        assert_eq!(std::fs::read(dest.join("a_b/sub/x")).unwrap(), b"2");
        assert_eq!(std::fs::read(dest.join("a_b (1)/x")).unwrap(), b"3");
        let renames: Vec<_> = got
            .renames
            .iter()
            .map(|r| (r.from.as_str(), r.to.as_str()))
            .collect();
        assert_eq!(
            renames,
            [
                ("a:b", "a_b"),
                ("a:b/CON", "a_b/CON_"),
                ("a:b/sub.", "a_b/sub"),
                ("a?b", "a_b (1)"),
                ("A_B", "A_B (2)"),
                (r"..\..\evil", ".._.._evil"),
            ]
        );
        let _ = std::fs::remove_dir_all(dest);
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn macos_accepts_every_name_the_volume_can_hold() {
        let dest = scratch("mac-names");
        let names = ["汉".repeat(255), "CON".into(), "a:b?".into(), "x. ".into()];
        let wire = stream(names.iter().map(|n| file(n, b"")));
        let got = rt()
            .block_on(read_archive(&mut wire.as_slice(), &dest, &mut ()))
            .unwrap();
        assert_eq!(got.roots, names.map(|n| dest.join(n)));
        assert!(got.renames.is_empty());
        let _ = std::fs::remove_dir_all(dest);
    }

    #[test]
    fn drag_refuses_links_wherever_they_come() {
        for rules in [NameRules::Windows, NameRules::MacOs] {
            for entries in [
                vec![link("l", "/tmp")],
                vec![dir("d"), link("d/l", "/tmp")],
                vec![file("f", b"x"), dir("d"), file("d/g", b"y"), link("l", "f")],
            ] {
                let dest = scratch("drag-link");
                let err = drag(&stream(entries), &dest, None, rules).unwrap_err();
                assert_eq!(failure::reason_of(&err), Some(Reason::ContainsLink));
                assert!(tree(&dest).is_empty());
                let _ = std::fs::remove_dir_all(dest);
            }
        }
    }

    #[cfg(unix)]
    #[test]
    fn dragged_links_are_refused_without_revealing_their_target() {
        let src = scratch("mark-src");
        let secret = src.join("secret-target");
        std::fs::write(&secret, b"x").unwrap();
        std::fs::create_dir(src.join("d")).unwrap();
        std::fs::write(src.join("d/a"), b"x").unwrap();
        std::os::unix::fs::symlink(&secret, src.join("d/link")).unwrap();
        std::os::unix::fs::symlink(&secret, src.join("top")).unwrap();
        for root in ["d", "top"] {
            let pack = |mode| {
                let mut wire = Vec::new();
                let roots = [src.join(root)];
                rt().block_on(write_archive(&roots, &mut wire, &mut (), mode))
                    .unwrap();
                wire
            };
            let contains = |wire: &[u8], text: &str| {
                wire.windows(text.len()).any(|part| part == text.as_bytes())
            };
            let wire = pack(LinkMode::Mark);
            assert!(!contains(&wire, "secret-target"));
            assert!(!contains(&wire, src.to_str().unwrap()));
            // Pasting still carries the target.
            assert!(contains(&pack(LinkMode::Emit), secret.to_str().unwrap()));
            for rules in [NameRules::Windows, NameRules::MacOs] {
                let dest = scratch("mark-dest");
                let err = drag(&wire, &dest, None, rules).unwrap_err();
                assert_eq!(failure::reason_of(&err), Some(Reason::ContainsLink));
                assert!(tree(&dest).is_empty());
                let _ = std::fs::remove_dir_all(dest);
            }
        }
        let _ = std::fs::remove_dir_all(src);
    }

    #[test]
    fn windows_paste_skips_and_counts_links() {
        let dest = scratch("win-link");
        let wire = stream([
            link("top", "/tmp"),
            dir("d"),
            link("d/l:", "x"),
            file("d/l_", b"x"),
            file("TOP", b"y"),
        ]);
        let got = paste(&wire, &dest, NameRules::Windows).unwrap();
        assert_eq!(got.skipped_links, 2);
        assert!(got.renames.is_empty(), "skipped links take no name");
        assert_eq!(got.roots, ["d", "TOP"].map(|n| dest.join(n)));
        assert_eq!(tree(&dest), ["TOP", "d", "d/l_"]);
        let _ = std::fs::remove_dir_all(dest);

        // Both forms of writing below a skipped link.
        reject(stream([
            file("ok", b"x"),
            link("l", "/tmp"),
            file("l/x", b""),
        ]));
        reject(stream([link("l", "/tmp"), dir("l"), file("l/x", b"")]));
    }

    #[cfg(unix)]
    #[test]
    fn sender_emits_or_skips_links_without_following() {
        let src = scratch("links-src");
        std::fs::create_dir_all(src.join("d/real")).unwrap();
        std::fs::write(src.join("d/real/f"), b"x").unwrap();
        std::os::unix::fs::symlink("real", src.join("d/to_dir")).unwrap();
        std::os::unix::fs::symlink("d", src.join("top")).unwrap();
        let roots = [src.join("d"), src.join("top")];

        for (mode, skipped, want) in [
            (
                LinkMode::Emit,
                0,
                &["d", "d/real", "d/real/f", "d/to_dir", "top"][..],
            ),
            (LinkMode::Skip, 2, &["d", "d/real", "d/real/f"][..]),
        ] {
            let mut wire = Vec::new();
            let packed = rt()
                .block_on(write_archive(&roots, &mut wire, &mut (), mode))
                .unwrap();
            assert_eq!(packed.skipped_links, skipped);
            let dest = scratch("links-dest");
            paste(&wire, &dest, NameRules::MacOs).unwrap();
            assert_eq!(tree(&dest), want);
            let _ = std::fs::remove_dir_all(dest);
        }
        let _ = std::fs::remove_dir_all(src);
    }

    #[test]
    fn final_path_length_is_limited_on_windows() {
        // "/" + 154 + "/" + 103 = 259 units.
        let final_dir = PathBuf::from(format!("/{}", "汉".repeat(154)));
        let fits = stream([file(&"a".repeat(103), b"")]);
        let long = stream([file("first", b"x"), file(&"a".repeat(104), b"")]);
        let dest = scratch("long");
        drag(&fits, &dest, Some(&final_dir), NameRules::Windows).unwrap();
        let _ = std::fs::remove_dir_all(&dest);

        let dest = scratch("too-long");
        let err = drag(&long, &dest, Some(&final_dir), NameRules::Windows).unwrap_err();
        assert_eq!(failure::reason_of(&err), Some(Reason::PathTooLong));
        assert!(tree(&dest).is_empty());
        drag(&long, &dest, Some(&final_dir), NameRules::MacOs).unwrap();
        let _ = std::fs::remove_dir_all(dest);
    }

    #[test]
    fn progress_callback_fires_once_at_fifty_megabytes() {
        const LIMIT: u64 = 50 * 1024 * 1024;
        let run = |size: u64| {
            let mut head = MAGIC.to_vec();
            head.extend(entry(KIND_FILE, "big"));
            head.extend_from_slice(&size.to_be_bytes());
            let mut wire = head
                .as_slice()
                .chain(tokio::io::repeat(7).take(size))
                .chain(&[KIND_END][..]);
            let dest = scratch("progress");
            let mut fired = 0;
            rt().block_on(read_archive(
                &mut wire,
                &dest,
                &mut OnceAt::new(LIMIT, || fired += 1),
            ))
            .unwrap();
            let _ = std::fs::remove_dir_all(dest);
            fired
        };
        assert_eq!(run(LIMIT - 1), 0);
        assert_eq!(run(LIMIT), 1);
        assert_eq!(run(LIMIT + 3 * CHUNK as u64), 1);
    }

    #[test]
    fn failure_removes_only_what_the_transfer_created() {
        let dest = scratch("cleanup");
        std::fs::write(dest.join("mine"), b"keep").unwrap();
        let mut wire = stream([dir("d"), file("d/f", b"x"), file("mine", b"evil")]);
        let err = paste(&wire, &dest, NameRules::local()).unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::AlreadyExists);
        assert_eq!(tree(&dest), ["mine"]);
        assert_eq!(std::fs::read(dest.join("mine")).unwrap(), b"keep");

        // Cut off in the middle of a file.
        wire = stream([dir("d"), file("d/f", b"x"), file("g", b"0123456789")]);
        wire.truncate(wire.len() - 5);
        let err = paste(&wire, &dest, NameRules::local()).unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::UnexpectedEof);
        assert_eq!(tree(&dest), ["mine"]);
        let _ = std::fs::remove_dir_all(dest);
    }
}
