//! Step 4's "What Mint makes" before Mint (UI §8.3 "The summary before
//! Mint" [D24-E25]; PROVISIONAL P-22, P-18d; D24-E34 (5), (6)).

use super::cards::CardLine;

/// "What Mint makes".
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MintSummary {
    /// The preset's card title (step 1's).
    pub title: String,
    /// Its spending lines, with their dots.
    pub lines: Vec<CardLine>,
    /// One row per seat.
    pub rows: Vec<SummaryRow>,
    /// One line per Heir row.
    pub heirs: Vec<String>,
    /// "Mint makes one card (mr1) and the kit notes of each person at step
    /// 2: <k> kits."
    pub kits: String,
    /// What "Copy" puts on the clipboard.
    pub copy_text: String,
}

/// One seat's row: Seat, Seed, Held by, Key record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SummaryRow {
    /// The seat's name.
    pub seat: String,
    /// Its seed's letter, or "not chosen".
    pub seed: String,
    /// The row titles of the kits that hold it, or "nobody yet".
    pub held_by: String,
    /// The Key record cell's text.
    pub key_record: String,
    /// What the Key record cell shows.
    pub key_kind: KeyKind,
}

/// What a Key record cell shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyKind {
    /// The record's master fingerprint (value role).
    Fingerprint,
    /// "mk1 plate".
    Mk1Plate,
    /// "entered (mr reads it at Mint)" (hint role).
    Entered,
    /// "not yet".
    NotYet,
}

/// The Key record cell of a seat whose field gives `record` (the text after
/// its `@<j>=`), or none.
pub fn key_record_cell(_record: Option<&str>) -> (String, KeyKind) {
    (String::new(), KeyKind::NotYet)
}

/// Item 4's sentence for `k` kits.
pub fn kits_sentence(_k: usize) -> String {
    String::new()
}
