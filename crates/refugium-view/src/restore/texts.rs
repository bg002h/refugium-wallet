//! The round's Restore texts, verbatim from UI spec §12.1 (and §4.2.1's
//! jobs table for Check's line).

pub use refugium_words::restore::*;

use mr_codec::tip::fmt_int;

/// §12.1's step table: each step's screen, in the rail's order.
pub const STEP_TITLES: [&str; 6] = [
    "Node",
    "Refugium plate",
    "Key plates",
    "Seat checks",
    "Check",
    "Watch",
];

/// §12.1 step 5: the job's button.
pub const CHECK_LABEL: &str = "Check";

/// The verify stdout line that gives "Set id" (`crates/mr-cli/src/verify.rs:630`).
pub const SET_ID_PREFIX: &str = "set id: ";

/// verify's last stdout line when every check passed (`crates/mr-cli/src/verify.rs:985`).
pub const VERIFY_PASSED: &str = "verify: passed";
/// The start of verify's last stdout line when a seat is only filled, or when
/// not everything was compared (`crates/mr-codec/src/app/verify.rs`).
pub const VERIFY_PASSED_BUT: &str = "verify: passed, but ";

/// Whether `line`, verify's last, is mr's ending for a run in which every value
/// given was compared, but no plate, record or seed at some seat: the ending mr
/// gives where it gave the bare [`VERIFY_PASSED`] before 0.1.0-alpha.7.
pub fn no_plate_at_some_seat(line: &str) -> bool {
    line.strip_prefix(VERIFY_PASSED_BUT)
        .is_some_and(|l| l.starts_with("no plate, record or seed was compared at "))
}

/// Whether `line`, verify's last, is mr's ending for seats that are only
/// filled: [`VERIFY_PASSED_BUT`], then "seat @1 is only filled: …" or "seats
/// @0, @1 are only filled: …". mr exports no constant or type for its endings;
/// the test `verify_endings_are_the_pinned_mr_sources` pins its list.
pub fn only_filled(line: &str) -> bool {
    let Some((seats, _)) = line
        .strip_prefix(VERIFY_PASSED_BUT)
        .and_then(|l| l.split_once(" only filled: "))
    else {
        return false;
    };
    let one = seats.strip_prefix("seat @").zip(seats.strip_suffix(" is"));
    let several = seats
        .strip_prefix("seats @")
        .zip(seats.strip_suffix(" are"));
    one.or(several).is_some()
}

// ---- step 6 (§12.1 "Step 6, Watch", the elapsed-time display) ----------

/// §12.1 item 8 [W3d]: how many transactions the Refugium has.
pub fn holds_text(n: u64) -> String {
    match n {
        0 => refugium_words::restore::THIS_REFUGIUM_HAS_NO_TRANSACTIONS.to_owned(),
        1 => refugium_words::restore::THIS_REFUGIUM_HAS_1_TRANSACTION.to_owned(),
        _ => refugium_words::restore::this_refugium_has_transactions(fmt_int(i128::from(n))),
    }
}

/// While blocks are read: how far.
pub fn reading_line(height: u64, tip: u64) -> String {
    refugium_words::restore::reading_line(fmt_int(i128::from(height)), fmt_int(i128::from(tip)))
}

/// After Cancel: how far the reading came; `height` 0 for no block.
pub fn stopped_text(height: u64) -> String {
    if height == 0 {
        refugium_words::restore::STOPPED_BEFORE_THE_FIRST_BLOCK.to_owned()
    } else {
        refugium_words::restore::stopped_text_at(fmt_int(i128::from(height)))
    }
}
/// §12.1 rows E2 and E3: the flow's own Back.
pub const BACK_LABEL: &str = "Back";

/// The kicker of Restore's step `n`: "STEP 2 OF 6".
pub fn kicker(n: u8) -> String {
    crate::wizard::texts::fill(KICKER, &[("<n>", &n.to_string())])
}

/// The kicker of Restore's step `n`, spoken: "Step 2 of 6".
pub fn kicker_spoken(n: u8) -> String {
    crate::wizard::texts::fill(KICKER_SPOKEN, &[("<n>", &n.to_string())])
}

/// The verify stdout line that gives "Card digest" (`crates/mr-cli/src/verify.rs:631`).
pub const CARD_DIGEST_PREFIX: &str = "card digest: ";
