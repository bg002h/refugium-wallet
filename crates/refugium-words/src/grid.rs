//! Words moved out of `refugium-view`'s `dashboard/grid/texts.rs` (SP-2.2: the items that follow the move rule).

// Words of refugium-view `dashboard/grid/texts.rs` (Studio P0, B-18).
pub const YOUR_HEIRS: &str = "your heirs";
pub fn can_spend_from(p1: impl std::fmt::Display, who: impl std::fmt::Display) -> String {
    format!("{who} can spend from {}", p1)
}
/// An edge mark's words for coins one heir's wait of which could not be counted.
pub fn may_be_able_to_spend_now(who: impl std::fmt::Display) -> String {
    format!("{who} may be able to spend now")
}
pub const OPENS_ON_A_DATE: &str = "Opens on a date";
/// After T-GR-110, while the time of a coin's block is not known.
pub const OPEN_THIS_WALLET_TO_SEE: &str = "Open this wallet to see.";

/// From `dashboard/grid/texts.rs`.
pub const GRID_OPEN_NOW: &str = "Open now";
