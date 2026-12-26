//! Words moved out of `refugium-view`'s `dashboard/grid/texts.rs` (SP-2.2: the items that follow the move rule).

// Words of refugium-view `dashboard/grid/texts.rs` (Studio P0, B-18).
pub const YOUR_HEIRS: &str = "your heirs";
pub fn can_spend_from(p1: impl std::fmt::Display, who: impl std::fmt::Display) -> String {
    format!("{who} can spend from {}", p1)
}
pub const OPENS_ON_A_DATE: &str = "Opens on a date";
/// After T-GR-110, while the time of a coin's block is not known.
pub const OPEN_THIS_WALLET_TO_SEE: &str = "Open this wallet to see.";
