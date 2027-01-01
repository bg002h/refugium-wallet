//! Words moved out of `refugium-view`'s `balance/texts.rs` (SP-2.2: the items that follow the move rule).

/// Address ready's button.
pub const COPY_LABEL: &str = "Copy";

/// The sum of the counted outputs with 1 confirmation or more.
pub const CONFIRMED_LABEL: &str = "Confirmed";

/// The sum of the counted outputs with 0 confirmations.
pub const UNCONFIRMED_LABEL: &str = "Unconfirmed";

/// Item 2: the check-again text.
pub const CHECK_AGAIN_TEXT: &str =
    "Press Check and open wallet to check this wallet again and read its balance.";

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

/// T-DB-08: a member with funds that the grid places in no cell (its label names no `member (e, s)` or no final
/// `shape k`), `amount` in the [`super::amount::sbtc`] form, `label` mr's verbatim.
pub fn unplaced_line(amount: &str, label: &str) -> String {
    format!("{amount} in a wallet outside the refuges above: {label}")
}

/// The fold of the rows with nothing.
pub fn fold_label(n: usize) -> String {
    format!("Show epochs with no funds ({n})")
}

/// Address ready, in amber: mr's trailer line (mr-codec `handout::CHECK_ON_SIGNER`).
pub const SIGNER_TRAILER: &str =
    "before the first deposit to this refuge, check this address on a signer's screen";

/// Address ready, in amber, after mr's trailer line (MD23-9).
pub const NO_SIGNER_TEXT: &str =
    "This version cannot show it on a signer. On signet you may use it without that check.";

/// The same on Bitcoin's main network, for the address at index `i`.
pub fn no_signer_main_text(i: impl std::fmt::Display) -> String {
    format!(
        "This version cannot show it on a signer. This is real money: before anyone sends to it, open this wallet on a signer it is registered on and check that its receive address at index {i} is this one."
    )
}

/// T-RB-06: under a shown address.
pub const SHOWN_UNTIL_TEXT: &str = "Shown until a payment to it arrives. Before you give it to \
a second payer, press Recheck balance: once Bitcoin Core sees the first payment, Recheck \
balance gives a new address.";

/// T-RH-01: the Receive here section's heading.
pub const RECEIVE_HERE_HEADING: &str = "Receive here";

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

/// Above a Receive address: a saved setup of the open file holds this card, and its draft does not
/// read here (W2-10 "Receive").
pub const RECEIVE_SETUP_UNREAD_TEXT: &str = "This version of Refugium Wallet cannot read the saved setup of this card, so it cannot say whether its plates were checked. A newer version may have made it.";

/// T-EN-02: the dashboard panel's button with no kept results.
pub const ENTER_RESTORE_LABEL: &str = "Check and open wallet";

// Words of refugium-view `balance/plain.rs` (Studio P0, B-18).
pub fn after_each_deposit_2(p1: impl std::fmt::Display) -> String {
    format!("{} after each deposit", p1)
}
pub fn about_after_each_deposit(p1: impl std::fmt::Display) -> String {
    format!("about {} after each deposit", p1)
}
pub fn after_each_deposit_3(
    p1: impl std::fmt::Display,
    p2: impl std::fmt::Display,
    unit: impl std::fmt::Display,
) -> String {
    format!("{} {unit}{} after each deposit", p1, p2)
}
pub fn from_block(h: impl std::fmt::Display) -> String {
    format!("from block {h}")
}

// Words of refugium-view `balance/read.rs` (Studio P0, B-18).
pub fn bitcoin_core_answered_with_an_error(
    p1: impl std::fmt::Display,
    p2: impl std::fmt::Display,
) -> String {
    format!("Bitcoin Core answered {} with an error: {}.", p1, p2)
}
pub const THE_TIP_IS_OUT_OF_RANGE: &str = "the tip is out of range";

// Words of refugium-view `balance/texts.rs` (Studio P0, B-18).
pub fn read_from_bitcoin_core_at_press(
    at: impl std::fmt::Display,
    block: impl std::fmt::Display,
) -> String {
    format!("Read from Bitcoin Core at {at}, {block}. Press Recheck balance to read again.")
}
pub fn bitcoin_core_counts_in_this_wallet(
    p1: impl std::fmt::Display,
    difference: impl std::fmt::Display,
) -> String {
    format!(
        "Bitcoin Core counts {difference} {} in this wallet outside the wallets shown above.",
        p1
    )
}
pub fn total_in_this_refugium_of_which(
    p1: impl std::fmt::Display,
    total: impl std::fmt::Display,
) -> String {
    format!(
        "Total in this Refugium: {total}, of which {} unconfirmed",
        p1
    )
}
pub fn total_in_this_refugium(total: impl std::fmt::Display) -> String {
    format!("Total in this Refugium: {total}")
}

// Words of refugium-view `balance/title.rs` (Studio P0, B-18).
pub const NO_KEY_2: &str = "No key";
pub const HEIR_OR_EMERGENCY_KEY: &str = "heir or emergency key";
pub const NO_KEY_PATH: &str = "a path with no key";
pub fn wait_2(wait: impl std::fmt::Display) -> String {
    format!(", wait {wait}")
}
pub const OR_EMERGENCY_KEYS: &str = " or emergency keys";
/// A path whose number of keys needed is not known (RW362-W1).
pub fn keys_2(n: impl std::fmt::Display) -> String {
    format!("{n} keys")
}
