//! The Sitting's texts (S4-13): one `pub const` per `gui` and `arch` block of the
//! spec and for T11, T12 and X3 (`mr root`'s prompts, which mr-codec does not
//! export). Each equals its block, a block of several lines being one string
//! joined by line feeds. The `gui` blocks carry provisional wording. T5, T10,
//! T13, T14, T21 to T24 and R1 to R9 come from mr-codec and are not copied here.
#![deny(clippy::unwrap_used, clippy::expect_used)]

/// S4-T1 (provisional wording).
pub const T1: &str = "Make a root";

/// S4-T2 (architect text).
pub const T2: &str = "Letters this root's plate names";

/// S4-T3 (architect text).
pub const T3: &str = "the letters you plan to grow from this root";

/// S4-T4 (architect text).
pub const T4: &str = "No letter";

/// S4-T6 (architect text).
pub const T6: &str = "tick the letters you plan to grow from this root, or No letter";

/// S4-T7 (architect text).
pub const T7: &str = "No letter names no letter: tick it alone";

/// S4-T8 (provisional wording).
pub const T8: &str = "Where the draws come from";

/// S4-T9 (provisional wording).
pub const T9: &str = "Coins: 237 coin flips, H or T\nDice: at least 92 dice rolls, 1 to 6 (99 recommended)\nPills: 22 Entropia pill draws, one pill tossed per draw";

/// S4-T11 (mr root prompt).
pub const T11: &str = "type your 237 coin flips (H or T), on as many lines as you like\ntype your dice rolls (1 to 6; at least 92, 99 recommended), on as many lines as you like\ntype the 22 words that landed face up, one draw at a time, on as many lines as you like";

/// S4-T12 (mr root prompt).
pub const T12: &str =
    "this root's passphrase (empty for none; not shown)\nthis root's passphrase again";

/// S4-T15 (architect text).
pub const T15: &str = "no passphrase applied: this is the fingerprint of the 24 words alone";

/// S4-T16 (architect text).
pub const T16: &str = "a passphrase was applied: this is the fingerprint of the 24 words with it; the same words with no passphrase or another one give another fingerprint";

/// S4-T17 (provisional wording).
pub const T17: &str = "Next";

/// S4-T18 (provisional wording).
pub const T18: &str = "Show the words";

/// S4-T19 (provisional wording).
pub const T19: &str = "This root's 24 words";

/// S4-T20 (provisional wording).
pub const T20: &str = "Write these 24 words on paper, in this order.";

/// S4-T25 (provisional wording).
pub const T25: &str = "could not write <path>: <the system's reason>";

/// S4-T26 (provisional wording).
pub const T26: &str = "Back to Make a root";

/// S4-T27 (provisional wording).
pub const T27: &str = "could not read <path>: <the system's reason>";

/// S4-T28 (provisional wording).
pub const T28: &str = "Close Make a root? What you entered here, and the root's words if they were made, are removed from this computer: write the words down first.";

/// S4-T29 (provisional wording).
pub const T29: &str = "Close";

/// S4-T30 (provisional wording).
pub const T30: &str = "Cancel";

/// S4-T31 (provisional wording).
pub const T31: &str = "could not make <path>: <the system's reason>";

/// S4-T32 (provisional wording).
pub const T32: &str = "another Sitting app is using <path>: close it first";

/// S4-X3 (mr root prompt).
pub const X3: &str =
    "this root's passphrase (empty for none; not shown):\nthis root's passphrase again:";

/// S4-12's reason for a letters file that holds no list of letters.
pub const NOT_LETTERS: &str = "not a list of letters";

/// S4-10's reason for a words file that does not hold exactly 24 words.
pub const NOT_WORDS: &str = "not a list of 24 words";
