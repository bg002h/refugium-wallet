//! Step 4's "What Mint makes" before Mint (UI §8.3 "The summary before
//! Mint" [D24-E25]; PROVISIONAL P-22, P-18d; D24-E34 (5), (6)).

use super::cards::CardLine;
use super::texts::{KEY_ENTERED, KEY_MK1, KEY_NOT_YET, SUMMARY_KITS};
use crate::wizard::texts::fill;

/// "What Mint makes".
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MintSummary {
    /// The preset's card title (step 1's).
    pub title: String,
    /// Its spending lines, with their dots.
    pub lines: Vec<CardLine>,
    /// A Build my own card's refuges, each with its spending-path rows.
    pub refuges: Vec<RefugeSummary>,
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

/// One refuge of a Build my own summary.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RefugeSummary {
    /// The refuge's name.
    pub name: String,
    /// One row per spending path.
    pub rows: Vec<String>,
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
/// its `@<j>=`), or none: "not yet"; a record that begins `[` whose text up
/// to the first `/` or `]` is 8 hexadecimal digits, those digits in lower
/// case; one that begins `mk1` in any case, "mk1 plate"; otherwise "entered
/// (mr reads it at Mint)". It reads only the text (mr checks every record at
/// Mint).
pub fn key_record_cell(record: Option<&str>) -> (String, KeyKind) {
    let Some(r) = record else {
        return (KEY_NOT_YET.to_owned(), KeyKind::NotYet);
    };
    if let Some(rest) = r.strip_prefix('[') {
        let end = rest.find(['/', ']']).unwrap_or(rest.len());
        let fp = &rest[..end];
        if fp.len() == 8 && fp.chars().all(|c| c.is_ascii_hexdigit()) {
            return (fp.to_ascii_lowercase(), KeyKind::Fingerprint);
        }
    }
    if r.get(..3).is_some_and(|p| p.eq_ignore_ascii_case("mk1")) {
        return (KEY_MK1.to_owned(), KeyKind::Mk1Plate);
    }
    (KEY_ENTERED.to_owned(), KeyKind::Entered)
}

/// Item 4's sentence for `k` kits ("1 kit" when `k` is 1); Build my own's
/// reads "one kit per role" (S4-9).
pub fn kits_sentence(k: usize, bmo: bool) -> String {
    let n = if k == 1 {
        "1 kit".to_owned()
    } else {
        format!("{k} kits")
    };
    let text = if bmo {
        crate::create::menu::mint::SUMMARY_KITS
    } else {
        SUMMARY_KITS
    };
    fill(text, &[("<k> kits", &n)])
}
