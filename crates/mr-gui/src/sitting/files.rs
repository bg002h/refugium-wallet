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
        unimplemented!("w14s4 B2")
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
        unimplemented!("w14s4 B2")
    }
}

/// Write `text` to the part's file: mode 0600, truncated first, whole.
pub fn write_part(dir: &Path, part: Part, text: &str) -> Result<(), FileError> {
    unimplemented!("w14s4 B2")
}

/// Read the part's file.
pub fn read_part(dir: &Path, part: Part) -> Result<Zeroizing<String>, FileError> {
    unimplemented!("w14s4 B2")
}

/// Delete the part's file and every later one; a missing file is no error.
pub fn delete_from(dir: &Path, part: Part) {
    unimplemented!("w14s4 B2")
}

/// The letters file's text for `mask`.
pub fn letters_text(mask: u16) -> String {
    unimplemented!("w14s4 B2")
}

/// The mask a letters file holds, or `NotLetters`.
pub fn letters_mask(text: &str) -> Result<u16, NotLetters> {
    unimplemented!("w14s4 B2")
}
