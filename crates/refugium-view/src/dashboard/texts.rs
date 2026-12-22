//! The dashboard's user-facing texts (UI §7, §8.1, §8.2, §10.3).
//!
//! Two kinds, kept apart so the UI owner (plan U0) can see which is which:
//! - **Verbatim**: quoted from the UI spec, word for word. A test in
//!   `tests/dashboard_format.rs` pins each.
//! - **Pending U0**: the spec fixes what is said but not the words; these words
//!   are the dashboard milestone's, to be confirmed or replaced by the UI owner.
//!   Each says so in its doc comment.

pub use refugium_words::dashboard::*;

// ---------------------------------------------------------------- verbatim --

/// What an edge indicator says of a warned epoch's earliest heir path: who, and how long is
/// left in mr's own wait words (no conversion of ours), or "now" once it is open.
pub fn warned_deadline(who: &str, left: i64) -> String {
    match u32::try_from(left) {
        Ok(n) if n > 0 => refugium_words::dashboard::can_spend_in(super::format::wait_text(n), who),
        _ => refugium_words::dashboard::can_spend_now(who),
    }
}

/// An edge indicator's words (Brian 2026-12-04): the soonest hidden warned epoch, an arrow
/// toward it, what its coins' earliest heir path says, and how many more are hidden.
/// "Epoch XII \u{2192} Heir 1 alone can spend in ..." on the right, "\u{2190} Epoch II: Heir 1
/// alone can spend ..." on the left; " (and 2 more)" when others are hidden on that side.
pub fn edge_text(side: super::edge::Side, title: &str, warn: &str, more: usize) -> String {
    let tail = match more {
        0 => String::new(),
        n => refugium_words::dashboard::and_more(n),
    };
    match side {
        super::edge::Side::Right => format!("{title} \u{2192} {warn}{tail}"),
        super::edge::Side::Left => {
            refugium_words::dashboard::left_arrow_title_line(title, warn, &tail)
        }
    }
}

/// UI §7 D-4: a plate the user holds, its record date in words ("verified 20
/// Aug 2025": owner question 9 default, UTC calendar date).
pub fn verified(date: &str) -> String {
    format!("verified {}", super::format::record_date(date))
}

// -------------------------------------------------------------- pending U0 --

/// Pending U0: the spending wallet card's caption.
pub const SPENDING_WALLET: &str = "Spending wallet";

/// Pending U0: D-1's note under a setup: its shape (mr's words) and funded
/// members.
pub fn setup_note(shape: &str, funded_members: u32) -> String {
    let members = if funded_members == 1 {
        refugium_words::dashboard::W_1_FUNDED_MEMBER.to_owned()
    } else {
        refugium_words::dashboard::funded_members_2(funded_members)
    };
    format!("{shape} · {members}")
}

/// Pending U0: the total card's note.
pub fn total_note(setups: usize) -> String {
    let s = if setups == 1 { "setup" } else { "setups" };
    refugium_words::dashboard::across_and_the_spending_wallet(setups, s)
}

/// Pending U0: an mr1 card or mk1 plate re-check, typed here (UI §7 D-4).
pub fn recheck_here(plate: &str) -> String {
    format!("Re-check {plate}")
}

/// Pending U0: its three answers (UI §7: the user "confirms the creator kit
/// notes' consent lines … or answers 'lines lost' or 'none'").
pub const CONSENT_LINES_ACTIONS: [&str; 3] = [
    "Enter the consent lines",
    "The lines are lost",
    "There are none",
];

/// Pending U0: a retired setup's tag in its note.
pub const RETIRED_TAG: &str = "retired";

/// Pending U0: a compromised setup's tag in its note.
pub const COMPROMISED_TAG: &str = "COMPROMISED";
