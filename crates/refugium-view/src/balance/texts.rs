//! The round's Balance and Receive texts, verbatim from UI spec §12.2.

use super::ClockTime;

/// Receive: the button on the dashboard and its screen's title.
pub const RECEIVE_LABEL: &str = "Receive";
/// Address ready's button.
pub const COPY_LABEL: &str = "Copy";
/// The sum of the counted outputs with 1 confirmation or more.
pub const CONFIRMED_LABEL: &str = "Confirmed";
/// The sum of the counted outputs with 0 confirmations.
pub const UNCONFIRMED_LABEL: &str = "Unconfirmed";

/// Item 2: the check-again text.
pub const CHECK_AGAIN_TEXT: &str = "Refugium Wallet needs this Refugium checked and watched again: press Check (Restore, step 5), then 'Watch this Refugium'.";
/// Item 4, after the run's line.
pub const AMOUNTS_SHOW_TEXT: &str = "Amounts show when it ends.";
/// Item 5, after the state's text.
pub const OPEN_STEP6_TEXT: &str = "Open step 6 to go on.";
/// Item 8.
pub const PRESS_RECHECK_TEXT: &str = "Press Recheck balance to read this Refugium's amounts.";

/// Item 6: `p` is `scanning.progress` times 100, rounded down.
pub fn read_scanning_text(p: u32) -> String {
    format!(
        "Bitcoin Core is scanning this Refugium's wallet: {p} %. Press Recheck balance when it has finished."
    )
}

/// Under the amounts: when the read ended, and its tip read's `blocks`.
pub fn read_line(at: ClockTime, blocks: u64) -> String {
    // Canvas C3d ruling 3 (G1-N12): the height is grouped like every other height on the screen.
    let block = crate::dashboard::format::block(i64::try_from(blocks).unwrap_or(i64::MAX));
    format!("Read from Bitcoin Core at {at}, {block}. Press Recheck balance to read again.")
}

/// The `getbalances` check line, `difference` with 8 decimals.
pub fn core_line(difference: &str) -> String {
    format!("Bitcoin Core counts {difference} sBTC in this wallet outside the wallets shown above.")
}

/// T-DB-08: a member with funds that the grid places in no cell (its label names no `member (e, s)` or no final
/// `shape k`), `amount` in the [`super::amount::sbtc`] form, `label` mr's verbatim.
pub fn unplaced_line(amount: &str, label: &str) -> String {
    format!("{amount} in a wallet outside the refuges above: {label}")
}

/// The fold of the rows with nothing.
pub fn fold_label(n: usize) -> String {
    format!("Show epochs with no funds ({n})")
}

/// Item 2's state No unused address.
pub const NO_UNUSED_TEXT: &str = "Every address 0 to 999 of this refuge's Origin epoch has received a \
payment. This version cannot hand out another.";

/// Item 4's state Addresses disagree.
pub fn disagree_text(i: u32) -> String {
    format!(
        "Refugium Wallet (mr) and Bitcoin Core derived different addresses for this refuge's Origin epoch, address {i}. Do not deposit to either. This is a bug in Refugium Wallet."
    )
}

/// PMD-7b: the state No member (0, 0).
pub const NO_MEMBER_TEXT: &str = "mr listed no receive descriptor for this refuge's Origin epoch. This version cannot hand out an address for this Refugium.";

/// Address ready, in amber: mr's trailer line (mr-codec `handout::CHECK_ON_SIGNER`).
pub const SIGNER_TRAILER: &str =
    "before the first deposit to this refuge, check this address on a signer's screen";
/// Address ready, in amber, after mr's trailer line (MD23-9).
pub const NO_SIGNER_TEXT: &str =
    "This version cannot show it on a signer. On signet you may use it without that check.";
/// T-RB-06: under a shown address.
pub const SHOWN_UNTIL_TEXT: &str = "Shown until a payment to it arrives. Before you give it to \
a second payer, press Recheck balance: once Bitcoin Core sees the first payment, Recheck \
balance gives a new address.";

/// T-RH-01: the Receive here section's heading.
pub const RECEIVE_HERE_HEADING: &str = "Receive here";
/// T-RH-02: the button that starts the hand-out read, now the Receive button (G2-W5, boards win:
/// the section has no "Show the next address" button); row R14 names it.
pub const SHOW_NEXT_LABEL: &str = "Receive";
/// T-RH-03: the empty address box.
pub const EMPTY_BOX_TEXT: &str = "Press Receive to get this wallet's next address.";
/// T-RH-04: No unused address, naming wallet `w` (`<W>`).
pub fn no_unused_for(w: &str) -> String {
    format!(
        "Every address 0 to 999 of {w} has received a payment. This version cannot hand out another."
    )
}
/// T-RH-05: Addresses disagree, naming wallet `w`.
pub fn disagree_for(w: &str, i: u32) -> String {
    format!(
        "Refugium Wallet (mr) and Bitcoin Core derived different addresses for {w}, address {i}. Do not deposit to either. This is a bug in Refugium Wallet."
    )
}
/// T-RH-06: No member, naming wallet `w`.
pub fn no_member_for(w: &str) -> String {
    format!(
        "mr listed no receive descriptor for {w}. This version cannot hand out an address for it."
    )
}

/// T-RB-01: the read button.
pub const RECHECK_LABEL: &str = "Recheck balance";
/// T-DB-01: the dashboard title.
pub const DASHBOARD_TITLE: &str = "Where your bitcoin rests";
/// T-DB-03: the total line with no read with amounts, as the board draws it (D2, W-D2-3): the label, then "Not read
/// yet" on a line of its own.
pub const TOTAL_NOT_READ_TEXT: &str = "Total in this Refugium\nNot read yet";
/// T-DB-04 (board D2, W-D2-2): the line under the header buttons while the header's Receive is switched off.
pub const RECEIVE_NEEDS_TEXT: &str =
    "Receive needs a synced node and this Refugium's amounts read.";
/// T-EN-01: Restore step 6's last button.
pub const ENTER_LABEL: &str = "Open your Refugium";
/// T-EN-02: the dashboard panel's button with no kept results.
pub const ENTER_RESTORE_LABEL: &str = "Open Restore, step 5";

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
