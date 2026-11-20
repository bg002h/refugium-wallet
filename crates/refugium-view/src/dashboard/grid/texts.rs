//! The grid's texts (GR-18): every holder-visible T-GR text lives here once, with its
//! placeholders, and the cell's reading lines, hover card, label rule lines and accessible names
//! are built from them. Plain text only.

use super::{Grid, Row};
use crate::dashboard::format::Dating;

/// The texts of GR-18 (and the parent's T-DB-04 to T-DB-06 the grid places), with their
/// placeholders: `(id, text)`.
pub const TABLE: &[(&str, &str)] = &[];

/// The text of `id`, or empty when there is none.
pub fn t(id: &str) -> &'static str {
    TABLE
        .iter()
        .find(|(i, _)| *i == id)
        .map_or("", |(_, text)| text)
}

/// What a cell shows in words.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CellText {
    /// The reading line, then the second reading line(s) when there are any.
    pub reading: Vec<String>,
    /// The hover card's lines, top to bottom (GR-8.4).
    pub hover: Vec<String>,
    /// The accessible name, T-GR-56.
    pub name: String,
}

/// The right-edge marker's four looks (GR-3.7).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarkerLook {
    NotFunded,
    Funded,
    Approaching,
    Past,
}

impl Grid {
    /// The words of cell (k, e); `move_target` and the tip come from the row and `dating`.
    pub fn cell_text(&self, _k: usize, _e: u64, _dating: Dating) -> Option<CellText> {
        None
    }

    /// The label card's rule line of refuge k (GR-4.3).
    pub fn rule_line(&self, _k: usize) -> String {
        String::new()
    }
}

/// T-GR-14.
pub fn label_name(_row: &Row, _n: usize, _of: usize) -> String {
    String::new()
}

/// T-GR-52.
pub fn move_up_name(_refuge: &str) -> String {
    String::new()
}

/// T-GR-53.
pub fn move_down_name(_refuge: &str) -> String {
    String::new()
}

/// T-GR-54.
pub fn top_row_reason(_refuge: &str) -> String {
    String::new()
}

/// T-GR-55.
pub fn bottom_row_reason(_refuge: &str) -> String {
    String::new()
}

/// T-GR-57.
pub fn moved_text(_refuge: &str, _n: usize, _of: usize) -> String {
    String::new()
}

/// T-GR-58.
pub fn order_chosen(_order: &str) -> String {
    String::new()
}

/// T-GR-90 to T-GR-93.
pub fn marker_name(_look: MarkerLook, _refuge: &str) -> String {
    String::new()
}
