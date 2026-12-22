//! Paths longer than Windows' usual limit. Final paths are held to that
//! limit, but the staging directory adds a component of its own, so files
//! on their way to a legal path may exceed it.

use std::io;
use std::path::{Path, PathBuf};

/// The `\\?\` form of a path, which has no length limit. Windows takes that
/// form literally, so `path` must be absolute and normalized already.
/// Device paths and anything not absolute come back unchanged.
pub(super) fn verbatim(path: &[u16]) -> Vec<u16> {
    let wide = |s: &str| s.encode_utf16().collect::<Vec<u16>>();
    let (slash, colon) = (u16::from(b'\\'), u16::from(b':'));
    let path: Vec<u16> = path
        .iter()
        .map(|&c| if c == u16::from(b'/') { slash } else { c })
        .collect();
    if path.starts_with(&wide(r"\\?\")) || path.starts_with(&wide(r"\\.\")) {
        path
    } else if path.starts_with(&wide(r"\\")) {
        [wide(r"\\?\UNC\"), path[2..].to_vec()].concat()
    } else if path.len() >= 3 && path[1] == colon && path[2] == slash {
        [wide(r"\\?\"), path].concat()
    } else {
        path
    }
}

/// `base.join(rel)`, but without a trailing separator if `rel` is empty.
pub(super) fn join(base: &Path, rel: &Path) -> PathBuf {
    if rel.as_os_str().is_empty() {
        base.to_owned()
    } else {
        base.join(rel)
    }
}

/// Longest path of anything below `root`, relative to it; empty for a file.
pub(super) fn longest_below(root: &Path) -> io::Result<PathBuf> {
    let units = |p: &Path| p.to_string_lossy().encode_utf16().count();
    let mut longest = PathBuf::new();
    let mut stack = vec![PathBuf::new()];
    while let Some(rel) = stack.pop() {
        let path = join(root, &rel);
        if std::fs::symlink_metadata(&path)?.is_dir() {
            for entry in std::fs::read_dir(&path)? {
                stack.push(rel.join(entry?.file_name()));
            }
        }
        if units(&rel) > units(&longest) {
            longest = rel;
        }
    }
    Ok(longest)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verbatim_forms() {
        for (path, want) in [
            (r"C:\a\b.txt", r"\\?\C:\a\b.txt"),
            ("C:/a/b", r"\\?\C:\a\b"),
            (r"C:\", r"\\?\C:\"),
            (r"\\server\share\a", r"\\?\UNC\server\share\a"),
            (r"\\?\C:\a", r"\\?\C:\a"),
            (r"\\?\UNC\server\share", r"\\?\UNC\server\share"),
            (r"\\.\pipe\x", r"\\.\pipe\x"),
            // Not absolute: a prefix would change what they mean.
            (r"a\b", r"a\b"),
            ("C:a", "C:a"),
            (r"\a", r"\a"),
            ("", ""),
        ] {
            let wide: Vec<u16> = path.encode_utf16().collect();
            assert_eq!(String::from_utf16(&verbatim(&wide)).unwrap(), want);
        }
    }

    #[test]
    fn longest_path_below_a_root() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(longest_below(dir.path()).unwrap(), Path::new(""));
        std::fs::create_dir_all(dir.path().join("a/bb")).unwrap();
        std::fs::write(dir.path().join("a/bb/ccc"), b"").unwrap();
        std::fs::write(dir.path().join("dddd"), b"").unwrap();
        let below = Path::new("a").join("bb").join("ccc");
        assert_eq!(longest_below(dir.path()).unwrap(), below);
        let file = dir.path().join("dddd");
        assert_eq!(longest_below(&file).unwrap(), Path::new(""));
        assert!(longest_below(&dir.path().join("gone")).is_err());
    }
}
