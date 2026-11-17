//! The spec's texts (SL-4 to SL-7), in the spec's words, as constants named
//! `T<n>`. A text with a `<placeholder>` is filled by [`fill`]. T1 to T21, T17b,
//! T29, T30, T31, T32 to T35 and T25 to T27 are here (T3 is shown by the dialog's view).

/// T1: no open file and Create has input.
pub const T1: &str = "Not saved yet. Save once to turn on autosave.";
/// T2: autosave is on.
pub const T2: &str = "Autosave is on: <file name>.";
/// T3: under the Save dialog's password fields.
pub const T3: &str = "Forgetting this password loses the work saved in this file, never funds: your plates restore every Refugium.";
/// T4: the Save dialog's reason while "Save to" names no file.
pub const T4: &str = "Name the file.";
/// T5: the two passwords differ.
pub const T5: &str = "The two passwords differ. Type the password again in both fields.";
/// T6: a file exists at the path.
pub const T6: &str = "That file exists: open it, or choose another name";
/// T6b: the name is one Refugium uses for its own files.
pub const T6B: &str = "Refugium Wallet uses that name for its own files. Choose another name.";
/// T7: a save runs.
pub const T7: &str = "Saving\u{2026}";
/// T9: the Open dialog's reason while "Open from" names no file.
pub const T9: &str = "Name the file.";
/// T10: no file at the path.
pub const T10: &str = "There is no file at <path>.";
/// T12: an open runs.
pub const T12: &str = "Opening\u{2026}";
/// T14: the file holds nothing this version can open.
pub const T14: &str = "This file holds nothing this version of Refugium Wallet can open.";
/// T15: the close question, unsaved Create work.
pub const T15: &str = "Close Refugium Wallet? Your work in Create is not saved.";
/// T16: the close question, unsaved Create work and an unsaved card.
pub const T16: &str = "Close Refugium Wallet? Your work in Create is not saved, and the Refugium is not saved anywhere.";

/// T11: the lock is held by another window (Open, and the Save dialog).
pub const T11: &str =
    "This file is already open in another Refugium Wallet window. Close it there first.";
/// T13: the one failure of opening.
pub const T13: &str = "Wrong password, or this is not a readable Refugium Wallet save file.";
/// T17: a write failed.
pub const T17: &str = "Refugium Wallet could not write <path>: <error>.";
/// T17b: a save's `.tmp` name is taken by an entry Refugium did not leave (SL-E22).
pub const T17B: &str =
    "Not saved: something is in the way at <path>. Move or rename it, then save again.";
/// T18: a read failed.
pub const T18: &str = "Refugium Wallet could not read <path>: <error>.";
/// T19: the lock failed for a reason other than another window.
pub const T19: &str = "Refugium Wallet could not lock <path>: <error>.";
/// T20: the open file changed or moved.
pub const T20: &str = "Not saved: <file name> changed or moved since it was opened. Save again to save your work in a new file.";
/// T21: the work is too large for a save file.
pub const T21: &str = "Not saved: this work is too large for a save file.";
/// T29: an export's path is a save file a window has open (SL-E23).
pub const T29: &str = "This is the open save file. Choose another name.";
/// T25: the Save dialog's "Save to" folder looks synced (SL-12); `<component>` is
/// the piece that names the service.
pub const T25: &str =
    "This folder looks synced (<component>): a copy of the file may leave this computer.";
/// T26: a weak password on Signet (SL-13).
pub const T26: &str =
    "This password is weak. That is fine for testing on Signet; on mainnet, choose a stronger one.";
/// T27: a weak password on every other network (SL-13, SL-E26).
pub const T27: &str = "This password is weak: anyone with a copy of this file can guess passwords on their own computer, offline and without limit.";

/// `text` with each `<name>` of `pairs` replaced by its value.
pub fn fill(text: &str, pairs: &[(&str, &str)]) -> String {
    let mut out = text.to_owned();
    for (name, value) in pairs {
        out = out.replace(&format!("<{name}>"), value);
    }
    out
}

/// T22: Delete's question (SL-9); `<name>` is the row's name.
pub const T22: &str = "Delete draft '<name>'? This cannot be undone.";
/// T23: the warning above Mint while no file is open (SL-11).
pub const T23: &str = "Not saved yet: after Mint, Refugium Wallet offers to save this Refugium.";
/// T24: the question after a Mint with no file open (SL-11).
pub const T24: &str = "Save this Refugium? It records your plates. Losing it never loses funds.";
/// T28: Close with a Minted card not saved (SL-9, phases 3 and 4).
pub const T28: &str = "Close this work? The Refugium is not saved anywhere.";
/// T17c: T17b's Delete form, a Delete's `.tmp` name taken (SL-9, SL-E28).
pub const T17C: &str =
    "Not deleted: something is in the way at <path>. Move or rename it, then delete again.";
/// T20b: T20's Delete form, the open file changed or moved (SL-9, SL-E28).
pub const T20B: &str =
    "Not deleted: <file name> changed or moved since it was opened. Open it again, then delete.";

/// T8b: Save on a screen while the open item is the other screen's (SL-10).
pub const T8B: &str = "Close the work open in this window first (Close, beside Save).";
/// T15's Restore form: unsaved Restore work (SL-10).
pub const T15_RESTORE: &str = "Close Refugium Wallet? Your work in Restore is not saved.";
/// T16's Restore form: unsaved Restore work and an unsaved card (SL-10).
pub const T16_RESTORE: &str = "Close Refugium Wallet? Your work in Restore is not saved, and the Refugium is not saved anywhere.";

/// T30: the question on opening a minted setup with no engraving recorded (SL-11); `<name>` is
/// the item's name.
pub const T30: &str = "<name> is minted, and no engraving is recorded. Continue at <step>, or open it in Restore to watch its wallet?";
/// T31: the replay did not give the card the file holds (SL-11).
pub const T31: &str = "This version of Refugium Wallet cannot rebuild this Refugium from the inputs saved in this file, so it cannot be continued in Create. Nothing in the file has changed: open it in Restore to watch its wallet.";
/// The list's kind word of a finished setup that can continue (SL-9).
pub const KIND_MINTED_UNENGRAVED: &str = "Minted Refugium, engraving not recorded";

/// T32: Open saved work while saved work is open (SL-5, SL-E35); `<file name>` is the open file.
pub const T32: &str = "Close <file name> and open another file? All your work is saved in it: there is no unsaved work.";
/// T33: Open saved work while Create's work is not saved (SL-5, SL-E35).
pub const T33: &str = "Close your work and open another file? Your work in Create is not saved.";
/// T33's Restore form: Restore's work is not saved.
pub const T33_RESTORE: &str =
    "Close your work and open another file? Your work in Restore is not saved.";
/// T34: T33 with a minted Refugium not saved anywhere (SL-5, SL-E35).
pub const T34: &str = "Close your work and open another file? Your work in Create is not saved, and the Refugium you minted is not saved anywhere: Close without saving loses both.";
/// T34's Restore form.
pub const T34_RESTORE: &str = "Close your work and open another file? Your work in Restore is not saved, and the Refugium you minted in Create is not saved anywhere: Close without saving loses both.";
/// T35: only a minted Refugium is not saved (SL-5, SL-E35).
pub const T35: &str = "Close your work and open another file? The Refugium you minted is not saved anywhere: Close without saving loses it.";
/// T36: T15 asked by a failed header Close, which ends the work, never the window (SL-9).
pub const T36: &str = "Close this work? Your work in Create is not saved.";
/// T36's Restore form.
pub const T36_RESTORE: &str = "Close this work? Your work in Restore is not saved.";
/// T37: T16 asked by a failed header Close (SL-9).
pub const T37: &str =
    "Close this work? Your work in Create is not saved, and the Refugium is not saved anywhere.";
/// T37's Restore form.
pub const T37_RESTORE: &str =
    "Close this work? Your work in Restore is not saved, and the Refugium is not saved anywhere.";
