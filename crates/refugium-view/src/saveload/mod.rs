//! Save/load v0 (design/SPEC_gui_save_load_v0.md): the save file's format,
//! crypto, lock and atomic write. No screen; the dialog models come in a later
//! group of the same phase.
//!
//! - [`format`](mod@format): layout constants, [`format::KdfParams`], key derivation,
//!   seals, the body and its records.
//! - [`file`](mod@file): create, open and save a file, the lock, the atomic write, and
//!   the [`file::FileOps`] seam a test injects failures through.
//! - `last` (private): the last file the Open dialog starts with (SL-8).
//! - [`texts`]: the spec's texts, as constants named `T<n>`.

mod clean;
pub mod file;
pub mod format;
pub mod items;
mod last;
pub mod model;
pub mod texts;
