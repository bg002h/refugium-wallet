//! The Sitting's root cores (S4-6 to S4-9): each takes the sitting directory
//! as `dir: &Path`, reads and writes only the four files of `files.rs`, and
//! hands mr-codec the contents in memory.
#![deny(clippy::unwrap_used, clippy::expect_used)]

use std::path::Path;

use mr_codec::root::Source;
use zeroize::Zeroizing;

/// The letters part's ticks: `letters[0]` is B ... `letters[14]` is P.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LetterTicks {
    /// B to P.
    pub letters: [bool; 15],
    /// The box S4-T4.
    pub none: bool,
}

/// A part's refusal line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    /// The line shown under the part.
    pub line: String,
    /// The screen clears the part's field(s).
    pub clear: bool,
}

/// The passphrase part's accepted result.
pub struct Asked {
    /// The passphrase.
    pub passphrase: Zeroizing<String>,
    /// S4-T13's line, given when the passphrase is not empty.
    pub t13: Option<String>,
}

/// What the root core returned.
pub enum RootOutcome {
    /// The root was made and its words written.
    Made(RootMade),
    /// A refusal under the passphrase part.
    Refused(Refusal),
    /// The core's inputs were edited meanwhile; nothing was written.
    Dropped,
}

/// The root core's result.
pub struct RootMade {
    /// The screen-only fingerprint line.
    pub fingerprint: String,
}

/// The letters part's Next.
pub fn letters_next(dir: &Path, ticks: &LetterTicks) -> Result<u16, Refusal> {
    unimplemented!("w14s4 B2")
}

/// The draws part's Next (the screen's write).
pub fn draws_next(dir: &Path, draws: &str) -> Result<(), Refusal> {
    unimplemented!("w14s4 B2")
}

/// The draws part's core (worker).
pub fn draws_core(dir: &Path, source: Source) -> Result<(), Refusal> {
    unimplemented!("w14s4 B2")
}

/// The passphrase part's Next (UI thread).
pub fn passphrase_next(dir: &Path, first: &str, again: &str) -> Result<Asked, Refusal> {
    unimplemented!("w14s4 B2")
}

/// The root core (worker).
pub fn root_core(dir: &Path, source: Source, still_current: &dyn Fn() -> bool) -> RootOutcome {
    unimplemented!("w14s4 B2")
}
