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
//! Paths are relative, `/`-separated and validated on receipt: no absolute
//! paths, `..`, or writes through a symlink received earlier in the stream.

use std::collections::HashSet;
use std::io;
use std::path::{Component, Path, PathBuf};

use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};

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

/// Write `roots` (each sent under its own file name) to `w`.
pub(crate) async fn write_archive<W: AsyncWrite + Unpin>(
    roots: &[PathBuf],
    w: &mut W,
    progress: &mut dyn Progress,
) -> io::Result<()> {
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
                let target = tokio::fs::read_link(&path).await?;
                let target = target
                    .to_str()
                    .ok_or_else(|| invalid(format!("non-UTF-8 link {}", path.display())))?;
                write_header(w, KIND_SYMLINK, &rel, mode).await?;
                w.write_u32(target.len() as u32).await?;
                w.write_all(target.as_bytes()).await?;
            } else if meta.is_dir() {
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
    w.flush().await
}

/// Validate a wire path and turn it into a relative `PathBuf`.
fn sanitize(rel: &str) -> io::Result<PathBuf> {
    if rel.is_empty() || rel.contains('\0') || rel.contains('\\') {
        return Err(invalid(format!("invalid path {rel:?}")));
    }
    let path = PathBuf::from(rel);
    if !path.components().all(|c| matches!(c, Component::Normal(_))) {
        return Err(invalid(format!("path escapes staging dir: {rel:?}")));
    }
    Ok(path)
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

/// Read a stream written by [`write_archive`] into `dest` (which must
/// exist and be empty). Returns the top-level entries, in stream order.
pub(crate) async fn read_archive<R: AsyncRead + Unpin>(
    r: &mut R,
    dest: &Path,
    progress: &mut dyn Progress,
) -> io::Result<Vec<PathBuf>> {
    unpack(r, dest, progress, true).await
}

/// 应用可能自动打开或上传接收的文件，禁止拖放包引用接收机上的其他路径。
#[cfg(target_os = "macos")]
pub(crate) async fn read_drag_archive<R: AsyncRead + Unpin>(
    r: &mut R,
    dest: &Path,
) -> io::Result<Vec<PathBuf>> {
    unpack(r, dest, &mut (), false).await
}

async fn unpack<R: AsyncRead + Unpin>(
    r: &mut R,
    dest: &Path,
    progress: &mut dyn Progress,
    allow_links: bool,
) -> io::Result<Vec<PathBuf>> {
    let mut magic = [0u8; 8];
    r.read_exact(&mut magic).await?;
    if &magic != MAGIC {
        return Err(invalid("not a mousehop file stream"));
    }
    let mut roots = Vec::new();
    let mut seen: HashSet<PathBuf> = HashSet::new();
    let mut symlinks: HashSet<PathBuf> = HashSet::new();
    let mut buf = vec![0u8; CHUNK];
    loop {
        let kind = r.read_u8().await?;
        if kind == KIND_END {
            return Ok(roots);
        }
        let rel = sanitize(&read_string(r).await?)?;
        let mode = r.read_u32().await?;
        // Never write through a symlink that the stream itself created.
        if rel.ancestors().skip(1).any(|a| symlinks.contains(a)) {
            return Err(invalid(format!("{} is inside a symlink", rel.display())));
        }
        if !seen.insert(rel.clone()) {
            return Err(invalid(format!("duplicate entry {}", rel.display())));
        }
        if let Some(parent) = rel.parent().filter(|p| !p.as_os_str().is_empty()) {
            if !seen.contains(parent) {
                return Err(invalid(format!("{} precedes its directory", rel.display())));
            }
        } else {
            roots.push(dest.join(&rel));
        }
        let target = dest.join(&rel);
        match kind {
            KIND_DIR => {
                tokio::fs::create_dir(&target).await?;
                set_mode(&target, mode | 0o700).await;
            }
            KIND_FILE => {
                let size = r.read_u64().await?;
                let mut file = tokio::fs::OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(&target)
                    .await?;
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
            KIND_SYMLINK if !allow_links => return Err(invalid("跨机拖放不支持符号链接")),
            KIND_SYMLINK => {
                let link = read_string(r).await?;
                #[cfg(unix)]
                tokio::fs::symlink(&link, &target).await?;
                #[cfg(not(unix))]
                log::warn!("skipping symlink {} -> {link}", rel.display());
                symlinks.insert(rel);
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
            "mousehop-archive-{name}-{}-{:?}",
            std::process::id(),
            std::time::SystemTime::now()
        ));
        std::fs::create_dir_all(&dir).unwrap();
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
        rt.block_on(write_archive(&roots, &mut wire, &mut ()))
            .unwrap();
        let got = rt
            .block_on(read_archive(&mut wire.as_slice(), &dest, &mut ()))
            .unwrap();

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

    fn reject(stream: Vec<u8>) {
        let dest = scratch("reject");
        let res = rt().block_on(read_archive(&mut stream.as_slice(), &dest, &mut ()));
        assert!(res.is_err(), "stream should be rejected");
        let _ = std::fs::remove_dir_all(dest);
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
                .block_on(read_drag_archive(&mut stream.as_slice(), dest.path()))
                .unwrap_err();
            assert_eq!(err.kind(), io::ErrorKind::InvalidData);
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
}
