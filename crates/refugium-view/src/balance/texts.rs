//! The round's Balance and Receive texts, verbatim from UI spec §12.2.

pub use refugium_words::balance::*;

use super::ClockTime;

/// Receive: the button on the dashboard and its screen's title.
pub const RECEIVE_LABEL: &str = "Receive";

/// Under the amounts: when the read ended, and its tip read's `blocks`.
pub fn read_line(at: ClockTime, blocks: u64) -> String {
    // Canvas C3d ruling 3 (G1-N12): the height is grouped like every other height on the screen.
    let block = crate::dashboard::format::block(i64::try_from(blocks).unwrap_or(i64::MAX));
    format!("Read from Bitcoin Core at {at}, {block}. Press Recheck balance to read again.")
}

/// The `getbalances` check line, `difference` with 8 decimals.
pub fn core_line(difference: &str) -> String {
    format!(
        "Bitcoin Core counts {difference} {} in this wallet outside the wallets shown above.",
        super::amount::unit()
    )
}

/// T-RH-02: the button that starts the hand-out read, now the Receive button (G2-W5, boards win:
/// the section has no "Show the next address" button); row R14 names it.
pub const SHOW_NEXT_LABEL: &str = "Receive";

/// T-EN-01: Restore step 6's last button.
pub const ENTER_LABEL: &str = "Open your Refugium";

/// T-DB-02: the total line; the "of which" part only when `unconfirmed` is above 0.
pub fn total_line(confirmed: u64, unconfirmed: u64) -> String {
    let total = super::amount::sbtc(confirmed.saturating_add(unconfirmed));
    if unconfirmed > 0 {
        format!(
            "Total in this Refugium: {total}, of which {} unconfirmed",
            super::amount::sbtc(unconfirmed)
        )
    } else {
        format!("Total in this Refugium: {total}")
    }
}
