//! W2 phase A (spec §W2-6, §W2-7): the OS folder and file pickers behind a small trait,
//! so rows give a stub. The production picker is the `rfd` crate (xdg-portal on Linux).
#![deny(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};

/// What the sitting section needs of the OS pickers.
pub trait Picker {
    /// "Choose the sitting folder…": the OS folder picker, opened at `start` (the last
    /// folder chosen, if any). `None`: cancelled.
    fn pick_folder(&self, start: Option<&Path>) -> Option<PathBuf>;
    /// "Read a hand-back from another file…": the OS file picker. `None`: cancelled.
    fn pick_file(&self) -> Option<PathBuf>;
}

/// The OS pickers (`rfd`).
#[derive(Clone, Copy, Debug, Default)]
pub struct SystemPicker;

impl Picker for SystemPicker {
    fn pick_folder(&self, start: Option<&Path>) -> Option<PathBuf> {
        let mut d = rfd::FileDialog::new().set_title("Choose the sitting folder");
        if let Some(s) = start {
            d = d.set_directory(s);
        }
        d.pick_folder()
    }

    fn pick_file(&self) -> Option<PathBuf> {
        rfd::FileDialog::new()
            .set_title("Read a hand-back from another file")
            .pick_file()
    }
}
