//! MOH A6 (design/SPEC_minimal_owner_heir.md): the approve page's typed chain reference. With no
//! synced node the creator types today's block height and date; the lines H1 to H3 refuse what
//! cannot be read, and the checkpoint check C1 asks when the height and date do not fit a
//! release checkpoint. STUB: the RED commit.

use refugium_node::node::Tip;

/// H1: the height is not digits.
pub const H1: &str = "Type the height in digits, as your node or block explorer shows it.";
/// H2: the height is 0 or below the network's anchor.
pub const H2: &str =
    "That height is too low for this network. Type today's block height from a source you trust.";
/// H3: the date cannot be read.
pub const H3: &str = "Type the date as 2026-12-13, or as 13 December 2026.";
/// C1: the height and the date do not fit (`<height>` and `<date>` are filled).
pub const C1: &str = "Block <height> does not fit <date>. Retype the height or the date, or press These values are right.";

/// The line the page shows, one at a time (D7).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum A6Line {
    /// The height is not digits.
    H1,
    /// The height is 0 or below the anchor.
    H2,
    /// The date cannot be read.
    H3,
    /// The height and date do not fit the checkpoint.
    C1,
    /// W2-28 item 2's doubt question against the node's own tip.
    Doubt,
}

/// What the page shows for the typed height and date.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct A6Verdict {
    /// The one line shown, if any.
    pub line: Option<A6Line>,
    /// Its text, empty with no line.
    pub text: String,
    /// The typed chain reference (noon UTC of the date) once both fields are readable.
    pub tip: Option<Tip>,
    /// Whether Approve is enabled.
    pub approvable: bool,
}

/// Check the typed `height` and `date` for `network`. `reference` is an unsynced node's own tip,
/// when it has one; `confirmed` is "These values are right" for exactly these values.
pub fn a6_check(
    _network: mr_codec::Network,
    _height: &str,
    _date: &str,
    _reference: Option<Tip>,
    _confirmed: bool,
) -> A6Verdict {
    A6Verdict {
        line: None,
        text: String::new(),
        tip: None,
        approvable: true,
    }
}
