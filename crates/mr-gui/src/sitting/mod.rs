//! The Sitting build (W-14 stage 4): the offline Make a root screen. Compiled
//! only with the `sitting` feature, which the online build never enables.
#![cfg(feature = "sitting")]
#![deny(clippy::unwrap_used, clippy::expect_used)]

pub mod dir;
pub mod files;
pub mod root;
pub mod texts;

use std::path::PathBuf;
use std::process::ExitCode;

/// The Sitting UI child's body: the directory step of S4-12 over the default
/// places, then the window.
pub fn run() -> ExitCode {
    unimplemented!("w14s4 B3")
}

/// The directory step, `body`, then the removal: `body` gets the start's
/// result; after it returns, an `Ok` sitting's directory goes through
/// `dir::remove_when_idle` and then the lock drops.
pub fn run_with(
    places: &[PathBuf],
    body: impl FnOnce(&Result<dir::Sitting, dir::StartError>) -> ExitCode,
) -> ExitCode {
    unimplemented!("w14s4 B3")
}
