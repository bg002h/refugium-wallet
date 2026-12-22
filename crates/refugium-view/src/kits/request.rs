//! The kit request (spec 3.1): public keys only.

use std::io::Write as _;
use std::path::{Path, PathBuf};

/// Why a file of the page was not written.
#[derive(Debug)]
pub enum WriteError {
    /// A file is there that this one may not replace (KP-26). Nothing was written.
    Exists(PathBuf),
    /// The text holds what looks like a seed; nothing was written.
    Secret,
    /// The file system.
    Io(std::io::Error),
}

/// The request file's name.
pub fn file_name(set: &str) -> String {
    format!("refugium-kit-request-{}.txt", set.get(..8).unwrap_or(set))
}

/// Whether `text` holds `ms1` followed by 40 or more code characters: every file of the page is
/// refused then, before anything is written.
pub fn holds_seed(text: &str) -> bool {
    let low = text.to_ascii_lowercase();
    low.match_indices("ms1").any(|(i, _)| {
        low[i + 3..]
            .chars()
            .take_while(|c| "qpzry9x8gf2tvdw0s3jn54khce6mua7l".contains(*c))
            .count()
            >= 40
    })
}

/// Write `text` whole, or not at all.
pub(super) fn put(path: &Path, text: &str) -> Result<(), WriteError> {
    if holds_seed(text) {
        return Err(WriteError::Secret);
    }
    let dir = path.parent().unwrap_or(Path::new("."));
    let mut tmp = tempfile::NamedTempFile::new_in(dir).map_err(WriteError::Io)?;
    tmp.write_all(text.as_bytes()).map_err(WriteError::Io)?;
    tmp.as_file().sync_all().map_err(WriteError::Io)?;
    tmp.persist(path).map_err(|e| WriteError::Io(e.error))?;
    Ok(())
}

/// Write the request into `dir`. A file of its name is replaced only when it is a request of
/// this set.
pub fn write(dir: &Path, set: &str, text: &str) -> Result<PathBuf, WriteError> {
    let path = dir.join(file_name(set));
    match std::fs::read(&path) {
        Ok(old) => {
            let old = String::from_utf8_lossy(&old);
            let mut lines = old.split('\n');
            let ours = lines.next() == Some("refugium-kit-request 1")
                && lines.any(|l| l.strip_prefix("set ") == Some(set));
            if !ours {
                return Err(WriteError::Exists(path));
            }
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(WriteError::Io(e)),
    }
    put(&path, text)?;
    Ok(path)
}
