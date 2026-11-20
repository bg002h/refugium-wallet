//! The Receive picker (SP-9, C1): one row per refuge naming the epoch that takes deposits.
//! Pure over text and numbers.

use crate::balance::FirstEpoch;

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

/// One row of the picker for refuge `input.k`.
pub fn picker_row(input: &PickerRowInput<'_>) -> PickerRow {
    PickerRow {
        k: input.k,
        refuge: input.refuge.to_owned(),
        ..PickerRow::default()
    }
}
