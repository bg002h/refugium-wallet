//! The spec's texts (SL-4 to SL-7), in the spec's words, as constants named
//! `T<n>`. A text with a `<placeholder>` is filled by [`fill`]. Only the texts
//! the file layer's errors map to are here; the dialog models add the rest.

/// T11: the lock is held by another window (Open, and the Save dialog).
pub const T11: &str = "This file is already open in another mr-gui window. Close it there first.";
/// T13: the one failure of opening.
pub const T13: &str = "Wrong password, or this is not a readable mr-gui save file.";
/// T17: a write failed.
pub const T17: &str = "Refugium could not write <path>: <error>.";
/// T18: a read failed.
pub const T18: &str = "Refugium could not read <path>: <error>.";
/// T19: the lock failed for a reason other than another window.
pub const T19: &str = "Refugium could not lock <path>: <error>.";
/// T20: the open file changed or moved.
pub const T20: &str = "Not saved: <file name> changed or moved since it was opened. Save again to save your work in a new file.";
/// T21: the work is too large for a save file.
pub const T21: &str = "Not saved: this work is too large for a save file.";

/// `text` with each `<name>` of `pairs` replaced by its value.
pub fn fill(text: &str, pairs: &[(&str, &str)]) -> String {
    let mut out = text.to_owned();
    for (name, value) in pairs {
        out = out.replace(&format!("<{name}>"), value);
    }
    out
}
