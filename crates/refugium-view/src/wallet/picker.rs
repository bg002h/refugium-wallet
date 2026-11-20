//! The Receive picker (SP-9, C1): one row per refuge naming the epoch that takes deposits.
//! Pure over text and numbers.

use super::label::{Dates, Floor, classes, read_label, wallet_open_height};
use super::texts;
use crate::balance::FirstEpoch;
use crate::dashboard::format::{self, Dating, Tip, epoch_title};

/// What one picker row is drawn from.
#[derive(Clone, Debug)]
pub struct PickerRowInput<'a> {
    /// Refuge k.
    pub k: usize,
    /// `<R>`.
    pub refuge: &'a str,
    /// d(k) of the latest read.
    pub d: &'a FirstEpoch,
    /// The receive label of wallet (k, d(k)); `None` when the kept export lacks it.
    pub label: Option<&'a str>,
    /// The latest read's tip.
    pub blocks: u64,
    /// The latest read's median time.
    pub mediantime: u64,
}

/// One row of the picker.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PickerRow {
    /// Refuge k.
    pub k: usize,
    /// `<R>`.
    pub refuge: String,
    /// d(k) (0 on a greyed row).
    pub e: u64,
    /// The row's text.
    pub text: String,
    /// Whether choosing it opens wallet (k, d(k)).
    pub enabled: bool,
}

/// The picker.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Picker {
    /// T-RC-01.
    pub title: String,
    /// T-RC-02.
    pub lead: String,
    /// One row per refuge in the grid's row order.
    pub rows: Vec<PickerRow>,
    /// The Cancel button's label.
    pub cancel: String,
}

/// What the header's Receive does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReceiveEntry {
    /// Disabled, with the panel's text.
    Off(String),
    /// Opens the picker.
    Pick(Picker),
    /// Opens wallet (k, e) of `refuge` with Receive pressed.
    Open {
        /// Refuge k.
        k: usize,
        /// d(k).
        e: u64,
        /// `<R>`.
        refuge: String,
    },
}

/// T-RC-01.
pub const TITLE: &str = "Receive into which refuge?";
/// T-RC-02.
pub const LEAD: &str = "Refugium gives you the next address of the epoch that takes deposits now, on that epoch's screen.";
/// The picker's Cancel button.
pub const CANCEL: &str = "Cancel";

/// T-RC-06, and the head every other row starts with (`<R>: deposits go to <E>`).
fn head(refuge: &str, e: &str) -> String {
    format!("{refuge}: deposits go to {e}")
}

/// One row of the picker for refuge `input.k` (SP-9): the row's text by the wallet's kind.
/// Decisions the spec leaves open: a refuge whose wallet (k, d(k)) the kept export lacks reads
/// T-RC-06; a wait wallet whose wait has no words (none read) reads T-RC-06; a wait wallet with a
/// date but no open height (a seconds wait) reads T-RC-05.
pub fn picker_row(input: &PickerRowInput<'_>) -> PickerRow {
    let mut row = PickerRow {
        k: input.k,
        refuge: input.refuge.to_owned(),
        ..PickerRow::default()
    };
    let e = match input.d {
        FirstEpoch::None => {
            row.text = texts::none_receivable(input.refuge);
            return row;
        }
        FirstEpoch::Refused(_) => {
            row.text = texts::d_unknown(input.refuge);
            return row;
        }
        FirstEpoch::Epoch(e) => *e,
    };
    row.e = e;
    row.enabled = true;
    let head = head(input.refuge, &epoch_title(e));
    let tip = Tip {
        height: i64::try_from(input.blocks).unwrap_or(i64::MAX),
        time: i64::try_from(input.mediantime).unwrap_or(i64::MAX),
    };
    let when = |h: i64| format::when(h, Dating::Live(tip));
    let Some(r) = input.label.and_then(read_label) else {
        row.text = format!("{head}.");
        return row;
    };
    let c = classes(&r);
    row.text = if !r.is_wait {
        match &c.dates {
            Dates::Epoch(h) => format!("{head}, which opens to your heirs at {}.", when(*h)),
            Dates::Calendar(d) => format!("{head}, which opens to your heirs on {d}."),
            Dates::Both(h, d) => format!(
                "{head}, which opens to your heirs at {} or on {d}, whichever comes first.",
                when(*h)
            ),
            Dates::None => format!("{head}."),
        }
    } else if let Some(wait) = r.wait_words.as_deref() {
        let new_when = wallet_open_height(&r, input.blocks, None)
            .and_then(|h| i64::try_from(h).ok())
            .map(when);
        match (&r.floor, &c.dates) {
            (Floor::Calendar(d), _) => format!(
                "{head}. Each deposit opens to your heirs {wait} after it arrives or on {d}, whichever comes later."
            ),
            (_, Dates::Both(h, d)) => format!(
                "{head}. Each deposit opens to your heirs {wait} after it arrives, at {} or on {d}, whichever comes first.",
                when(*h)
            ),
            _ if r.ordered && new_when.is_some() => format!(
                "{head}. A deposit confirmed in the next block opens to your heirs at {}.",
                new_when.unwrap_or_default()
            ),
            (_, Dates::Calendar(d)) => format!(
                "{head}. Each deposit opens to your heirs {wait} after it arrives, or on {d} if that comes first."
            ),
            _ => format!("{head}. Each deposit opens to your heirs {wait} after it arrives."),
        }
    } else {
        format!("{head}.")
    };
    row
}
