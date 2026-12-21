//! The wallet screen's texts (SP-14, T-WS-01 to T-WS-34), verbatim, with their placeholders
//! filled by the caller.

pub use refugium_words::wallet::*;

/// T-WS-05 (`last` keeps the last sentence).
pub fn open_epoch(e: &str, height: &str, last: bool) -> String {
    let base = format!(
        "{e} opened to your heirs at {height}, and it stays open: coins sent here later are open to your heirs at once."
    );
    with_last(base, MOVE_THEM_FORWARD, last)
}
/// T-WS-21.
pub fn open_calendar(e: &str, date: &str, last: bool) -> String {
    let base = format!(
        "{e} opened to your heirs on {date}, and it stays open: coins sent here later are open to your heirs at once."
    );
    with_last(base, MOVE_THEM_FORWARD, last)
}
/// T-WS-28.
pub fn open_both(e: &str, height: &str, date: &str, last: bool) -> String {
    let base = format!(
        "{e} opened to your heirs at {height} or on {date}, whichever came first, and it stays open: coins sent here later are open to your heirs at once."
    );
    with_last(base, MOVE_THEM_FORWARD, last)
}
/// T-WS-06.
pub fn lead_epoch(e: &str, when: &str, days: &str, last: bool) -> String {
    let base =
        format!("{e} opens to your heirs at {when}, {days} from now, inside your lead time.");
    with_last(base, MOVE_BEFORE_THEN, last)
}
/// T-WS-22.
pub fn lead_calendar(e: &str, date: &str, last: bool) -> String {
    let base = format!("{e} opens to your heirs on {date}, inside your lead time.");
    with_last(base, MOVE_BEFORE_THEN, last)
}
/// T-WS-29.
pub fn lead_both(e: &str, when: &str, date: &str, last: bool) -> String {
    let base = format!(
        "{e} opens to your heirs at {when} or on {date}, whichever comes first, inside your lead time."
    );
    with_last(base, MOVE_BEFORE_THEN, last)
}
fn with_last(base: String, last: &str, keep: bool) -> String {
    if keep { format!("{base} {last}") } else { base }
}
/// The Activity list's WHEN column: a coin's confirmations.
pub fn confirmations(n: u64) -> String {
    if n == 1 {
        "1 confirmation".to_owned()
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
