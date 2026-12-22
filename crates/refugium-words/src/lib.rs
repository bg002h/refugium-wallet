//! `refugium-words`: the words of the screens, moved out of `refugium-view`'s ten `texts.rs` files
//! and `variants::BUTTON_LABEL` by the move rule (Studio P0, SP-2.2). The crate has no dependency;
//! `refugium-view` re-exports every module under its old path, so no caller changes.
//!
//! The words of the other `refugium-view` files stand here too (SP-2.7): a `pub const` for a text, a
//! `pub fn` for a format string, in the module of the file that calls it (`variants` for a file with
//! no module here). They are at the end of each file, grouped by the file they came from.
//!
//! The modules stand in the order of SP-2.2, each set apart by a blank line so that rustfmt keeps it.

/// From `refugium-view`'s `texts.rs`.
pub mod shell;

/// From `balance/texts.rs`.
pub mod balance;

/// From `create/texts.rs`.
pub mod create;

/// From `dashboard/texts.rs`.
pub mod dashboard;

/// From `dashboard/grid/texts.rs`.
pub mod grid;

/// The Kits page's covers and pages.
pub mod kits_page;

/// The Kits page: packing, giving and care.
pub mod kits_care;

/// The Kits page, spec sections 5 to 7.
pub mod kits;

/// From `restore/texts.rs`.
pub mod restore;

/// From `saveload/texts.rs`.
pub mod saveload;

/// From `send/texts.rs`.
pub mod send;

/// From `wallet/texts.rs`.
pub mod wallet;

/// From `wizard/texts.rs`.
pub mod wizard;

/// `BUTTON_LABEL` of `variants.rs`, and the words of the files with no words file of their own.
pub mod variants;
