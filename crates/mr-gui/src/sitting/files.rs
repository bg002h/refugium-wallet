//! The Sitting's file layer (S4-12): the four files of a sitting directory,
//! each written whole at mode 0600, read back, and deleted from a part on.
#![deny(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};

use zeroize::Zeroizing;

use super::texts;

/// One of the four files, in the order they are made (a later part is
/// computed from the earlier ones).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Part {
    /// `in/root-1.letters`.
    Letters,
    /// `in/root-1.draws`.
    Draws,
    /// `in/root-1.passphrase`.
    Passphrase,
    /// `out/root-1.words`.
    Words,
}

impl Part {
    /// The part's file in the sitting directory `dir`.
    pub fn path(self, dir: &Path) -> PathBuf {
        match self {
            Part::Letters => dir.join("in").join("root-1.letters"),
            Part::Draws => dir.join("in").join("root-1.draws"),
            Part::Passphrase => dir.join("in").join("root-1.passphrase"),
            Part::Words => dir.join("out").join("root-1.words"),
        }
    }
}

/// A letters file that holds no list of letters (S4-12).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotLetters;

impl std::fmt::Display for NotLetters {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(texts::NOT_LETTERS)
    }
}

/// A file the layer could not write or read (S4-T25's and S4-T27's forms).
#[derive(Debug)]
pub enum FileError {
    /// A write failed.
    Write {
        /// The file's full path.
        path: PathBuf,
        /// The system's reason.
        reason: String,
    },
    /// A read failed, or the file is damaged.
    Read {
        /// The file's full path.
        path: PathBuf,
        /// The system's reason, or the letters file's `NOT_LETTERS`.
        reason: String,
    },
}

impl std::fmt::Display for FileError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FileError::Write { path, reason } => {
                write!(f, "could not write {}: {reason}", path.display())
            }
            FileError::Read { path, reason } => {
                write!(f, "could not read {}: {reason}", path.display())
            }
        }
    }
}

/// Write `text` to the part's file: mode 0600, truncated first, whole.
pub fn write_part(dir: &Path, part: Part, text: &str) -> Result<(), FileError> {
    let path = part.path(dir);
    write_file(&path, text).map_err(|e| FileError::Write {
        path,
        reason: e.to_string(),
    })
}

fn write_file(path: &Path, text: &str) -> std::io::Result<()> {
    use std::io::Write;
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(path)?;
    // A file an earlier run left laxer than 0600 is tightened before it
    // holds anything.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        file.set_permissions(std::fs::Permissions::from_mode(0o600))?;
    }
    file.write_all(text.as_bytes())?;
    file.flush()
}

/// Read the part's file.
pub fn read_part(dir: &Path, part: Part) -> Result<Zeroizing<String>, FileError> {
    let path = part.path(dir);
    match std::fs::read_to_string(&path) {
        Ok(text) => Ok(Zeroizing::new(text)),
        Err(e) => Err(FileError::Read {
            path,
            reason: e.to_string(),
        }),
    }
}

/// Delete the part's file and every later one; a missing file is no error.
pub fn delete_from(dir: &Path, part: Part) {
    for later in [Part::Letters, Part::Draws, Part::Passphrase, Part::Words] {
        if later >= part {
            // Best effort: a missing file is no error, and a path that is
            // not a file (a directory in its place) is left, since nothing
            // can read it as a file either.
            let _ = std::fs::remove_file(later.path(dir));
        }
    }
}

/// The letters file's text for `mask`.
pub fn letters_text(mask: u16) -> String {
    if mask == 0 {
        return "none\n".to_string();
    }
    let letters: Vec<String> = (0..15u8)
        .filter(|i| mask & (1 << (14 - i)) != 0)
        .map(|i| char::from(b'B' + i).to_string())
        .collect();
    format!("{}\n", letters.join(","))
}

/// The mask a letters file holds, or `NotLetters`.
///
/// The text must be one line of exactly one final LF: `none` (mask 0), or a
/// comma-list whose every item is one byte `B` to `P`. Order and repeats are
/// accepted (the same letters, the same mask). Anything else, an empty file
/// and a file without its final LF included, is `NotLetters`: mr-codec's
/// `mask_of_letters` does not check its items, so nothing unchecked reaches it.
pub fn letters_mask(text: &str) -> Result<u16, NotLetters> {
    let body = text.strip_suffix('\n').ok_or(NotLetters)?;
    if body.contains('\n') {
        return Err(NotLetters);
    }
    if body == "none" {
        return Ok(0);
    }
    let items: Vec<String> = body.split(',').map(str::to_owned).collect();
    if items.iter().any(|i| !matches!(i.as_bytes(), [b'B'..=b'P'])) {
        return Err(NotLetters);
    }
    Ok(mr_codec::app::root::mask_of_letters(&items))
}
