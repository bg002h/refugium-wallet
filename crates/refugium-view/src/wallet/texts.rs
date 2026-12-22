//! The wallet screen's texts (SP-14, T-WS-01 to T-WS-34), verbatim, with their placeholders
//! filled by the caller.

pub use refugium_words::wallet::*;

/// T-WS-05 (`last` keeps the last sentence).
pub fn open_epoch(e: &str, height: &str, last: bool) -> String {
    let base = refugium_words::wallet::opened_to_your_heirs_at_and(e, height);
    with_last(base, MOVE_THEM_FORWARD, last)
}
/// T-WS-21.
pub fn open_calendar(e: &str, date: &str, last: bool) -> String {
    let base = refugium_words::wallet::opened_to_your_heirs_on_and(e, date);
    with_last(base, MOVE_THEM_FORWARD, last)
}
/// T-WS-28.
pub fn open_both(e: &str, height: &str, date: &str, last: bool) -> String {
    let base = refugium_words::wallet::opened_to_your_heirs_at_or_3(e, height, date);
    with_last(base, MOVE_THEM_FORWARD, last)
}
/// T-WS-06.
pub fn lead_epoch(e: &str, when: &str, days: &str, last: bool) -> String {
    let base = refugium_words::wallet::opens_to_your_heirs_at_from_4(e, when, days);
    with_last(base, MOVE_BEFORE_THEN, last)
}
/// T-WS-22.
pub fn lead_calendar(e: &str, date: &str, last: bool) -> String {
    let base = refugium_words::wallet::opens_to_your_heirs_on_inside(e, date);
    with_last(base, MOVE_BEFORE_THEN, last)
}
/// T-WS-29.
pub fn lead_both(e: &str, when: &str, date: &str, last: bool) -> String {
    let base = refugium_words::wallet::opens_to_your_heirs_at_or_5(e, when, date);
    with_last(base, MOVE_BEFORE_THEN, last)
}
fn with_last(base: String, last: &str, keep: bool) -> String {
    if keep { format!("{base} {last}") } else { base }
}
/// The Activity list's WHEN column: a coin's confirmations.
pub fn confirmations(n: u64) -> String {
    if n == 1 {
        refugium_words::wallet::W_1_CONFIRMATION.to_owned()
    } else {
        format!("{n} confirmations")
    }
}
/// The Activity list's WHEN column once Core has given the confirming block's `blocktime`: its UTC date,
/// `YYYY-MM-DD` (G2-W7, a recorded fact, not an estimate).
pub fn block_date(blocktime: u64) -> String {
    crate::create::menu::path::date_text(i64::try_from(blocktime / 86_400).unwrap_or(0))
}
/// The Activity list's Opens column once the coin is open (board D4).
pub const ACTIVITY_OPEN: &str = "open";
