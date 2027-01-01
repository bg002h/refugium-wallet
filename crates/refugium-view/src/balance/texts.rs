//! The round's Balance and Receive texts, verbatim from UI spec §12.2.

pub use refugium_words::balance::*;

use super::ClockTime;

/// Receive: the button on the dashboard and its screen's title.
pub const RECEIVE_LABEL: &str = "Receive";

/// Under the amounts: when the read ended, and its tip read's `blocks`.
pub fn read_line(at: ClockTime, blocks: u64) -> String {
    // Canvas C3d ruling 3 (G1-N12): the height is grouped like every other height on the screen.
    let block = crate::dashboard::format::block(i64::try_from(blocks).unwrap_or(i64::MAX));
    refugium_words::balance::read_from_bitcoin_core_at_press(at, &block)
}

/// The `getbalances` check line, `difference` with 8 decimals.
pub fn core_line(difference: &str) -> String {
    refugium_words::balance::bitcoin_core_counts_in_this_wallet(super::amount::unit(), difference)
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
        refugium_words::balance::total_in_this_refugium_of_which(
            super::amount::sbtc(unconfirmed),
            &total,
        )
    } else {
        refugium_words::balance::total_in_this_refugium(&total)
    }
}

/// The line under the shown address of index `i`: no signer has shown it, for this window's
/// network.
pub fn no_signer_text(network: refugium_node::node::Network, i: u32) -> String {
    use refugium_node::node::Kind;
    match network.kind() {
        Kind::Main => refugium_words::balance::no_signer_main_text(i),
        Kind::Signet | Kind::Testnet4 | Kind::Regtest => {
            NO_SIGNER_TEXT.replace("signet", network.text_name())
        }
    }
}
