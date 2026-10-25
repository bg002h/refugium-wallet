//! "The warning lines" of a Create result (UI §4.1.1 "Warnings above the
//! fold" [D24-E35 (a)], PROVISIONAL P-25 to P-27) and the note under mr's
//! last tip warning line ("The note under a tip warning" [D24-E35 (c)],
//! P-28).

use crate::mr_panel::Panel;

/// One warning line shown outside a "Show details": mr's whole line,
/// verbatim, and whether the tip note stands directly under it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WarningLine {
    /// mr's line, its `warning: ` included.
    pub text: String,
    /// Whether `TIP_NOTE` stands directly under this line: true on exactly
    /// the last tip warning line of its place.
    pub tip_note: bool,
}

/// The beginnings of mr's tip warning lines (mr-codec `tip.rs`, and
/// `TipBelowAnchor` in `error.rs`).
pub const TIP_PREFIXES: [&str; 3] = [
    "warning: tip height ",
    "warning: the tip's time is ",
    "warning: this release's anchor is ",
];

/// Whether `line` is one of mr's tip warning lines: it begins with one of
/// `TIP_PREFIXES`.
pub fn is_tip_warning(_line: &str) -> bool {
    false
}

/// The warning lines of `panel`: its lines that begin `warning: `, in the
/// panel's order, but mr's set-end line (`minted::is_set_end`, P-27); the
/// note on exactly the last of them that `is_tip_warning` holds for.
pub fn warning_lines(_panel: &Panel) -> Vec<WarningLine> {
    Vec::new()
}
