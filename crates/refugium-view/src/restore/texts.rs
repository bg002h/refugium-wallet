//! The round's Restore texts, verbatim from UI spec §12.1 (and §4.2.1's
//! jobs table for Check's line).

/// §12.1's step table: each step's screen, in the rail's order.
pub const STEP_TITLES: [&str; 6] = [
    "Node",
    "Card",
    "Plates",
    "Seat checks",
    "Check",
    "Watch wallet",
];

/// §12.1 step 2: the card's field.
pub const CARD_LABEL: &str = "Card strings";
/// §12.1 step 2: the digest's field.
pub const DIGEST_LABEL: &str = "Card digest (from your kit notes)";
/// §12.1 step 3: one plate entry.
pub const PLATE_LABEL: &str = "Plate";
/// §12.1 step 4: one seat-check entry.
pub const SEAT_CHECK_LABEL: &str = "Seat check";
/// §12.1 steps 3 and 4: another entry.
pub const ADD_ANOTHER: &str = "Add another";

/// §12.1 step 5: the job's button.
pub const CHECK_LABEL: &str = "Check";
/// §12.1 step 5's Continue (row E5).
pub const WATCH_LABEL: &str = "Watch this setup";

/// §12.1 step 5: "The screen also shows 'Set id' and 'Card digest'".
pub const SET_ID_LABEL: &str = "Set id";
/// §12.1 step 5.
pub const CARD_DIGEST_LABEL: &str = "Card digest";

/// The verify stdout line that gives "Set id" (`crates/mr-cli/src/verify.rs:630`).
pub const SET_ID_PREFIX: &str = "set id: ";
/// The verify stdout line that gives "Card digest" (`crates/mr-cli/src/verify.rs:631`).
pub const CARD_DIGEST_PREFIX: &str = "card digest: ";

/// §12.1 "What each field accepts": a card line that does not begin `mr1`.
pub fn card_line_refusal(n: usize) -> String {
    format!("Line {n} is not a card string: a card string begins with mr1.")
}

/// §12.1 "What each field accepts": a card digest that is not 16 hex digits.
pub const DIGEST_REFUSAL: &str = "A card digest is 16 characters, 0 to 9 and a to f, as your \
kit notes print it after 'card digest'.";

/// §12.1 "What each field accepts": a key record in a plate entry.
pub fn record_refusal(n: usize) -> String {
    format!(
        "Entry {n} is a key record. Restore needs each seat's mk1 plate: mr's export and address \
         take plates only. Your kit notes print, for each seat, a `kit mk1 plate for seat @<i>` \
         line with the `mk encode` command that makes it offline."
    )
}

/// §12.1 "What each field accepts": any other plate entry.
pub fn plate_refusal(n: usize) -> String {
    format!("Entry {n} is not an mk1 plate (it begins mk1).")
}

/// §12.1 "Step 5, Check": the state Checked.
pub const CHECKED_TEXT: &str = "mr checked the card, the plates and every seat.";
/// §12.1 "Step 5, Check": the state "Checked, not every seat tied" (amber).
pub const NOT_TIED_TEXT: &str = "mr checked the card and the plates, but nothing ties every \
seat's key to this wallet: its last line above says which and why. You can watch this setup. \
Before anyone deposits, add the seat checks from your kit notes (step 4) and check again.";
/// §12.1 "Step 5, Check": the state Nothing to watch.
pub const NOTHING_TEXT: &str = "mr found nothing to watch for this card and these keys.";

/// §12.1 Journey decisions: "runs Check with the node not Synced".
pub fn check_waits(state: &str) -> String {
    format!("Check waits for a synced node (Node: {state}).")
}

/// verify's last stdout line when every check passed (`crates/mr-cli/src/verify.rs:985`).
pub const VERIFY_PASSED: &str = "verify: passed";
/// The start of verify's last stdout line when a seat is only filled
/// (`crates/mr-cli/src/verify.rs:982`, `1215`, `1219`).
pub const VERIFY_PASSED_BUT: &str = "verify: passed, but ";
