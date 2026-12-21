//! The spec's texts (SL-4 to SL-7), in the spec's words, as constants named
//! `T<n>`. A text with a `<placeholder>` is filled by [`fill`]. T1 to T21, T17b,
//! T29, T49, T50, T30, T31, T32 to T35 and T25 to T27 are here (T3 is shown by the dialog's view).

pub use refugium_words::saveload::*;

/// T7: a save runs.
pub const T7: &str = "Saving\u{2026}";
/// T12: an open runs.
pub const T12: &str = "Opening\u{2026}";
/// T15: the close question, unsaved Create work.
pub const T15: &str = "Close Refugium Wallet? Your work in Create is not saved.";
/// T16: the close question, unsaved Create work and an unsaved card.
pub const T16: &str = "Close Refugium Wallet? Your work in Create is not saved, and the Refugium is not saved anywhere.";

/// `text` with each `<name>` of `pairs` replaced by its value.
pub fn fill(text: &str, pairs: &[(&str, &str)]) -> String {
    let mut out = text.to_owned();
    for (name, value) in pairs {
        out = out.replace(&format!("<{name}>"), value);
    }
    out
}

/// T15's Restore form: unsaved Restore work (SL-10).
pub const T15_RESTORE: &str = "Close Refugium Wallet? Your work in Restore is not saved.";
/// T16's Restore form: unsaved Restore work and an unsaved card (SL-10).
pub const T16_RESTORE: &str = "Close Refugium Wallet? Your work in Restore is not saved, and the Refugium is not saved anywhere.";

// ---- one Refugium per file (the file-workflow FIX, section 2; spec SL-E38) --------------------

// ---- the overview, per-refuge editing and the minted placeholder (architect-mrgui-file-handling
// section 11, WORDING rows FH-01 to FH-29; PROPOSED, settled on Brian's second walk) -------------

/// FH-07: the Check button.
pub const FH_07: &str = "Check";
/// FH-08: the Mint button of the overview.
pub const FH_08: &str = "Mint\u{2026}";
/// FH-10: the header's Done.
pub const FH_10: &str = "Done";
