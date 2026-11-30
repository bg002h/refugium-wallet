//! The wallet screen's texts (SP-14, T-WS-01 to T-WS-34), verbatim, with their placeholders
//! filled by the caller.

/// T-WS-01.
pub fn kind_wait_dated(wait: &str) -> String {
    format!("opens {wait} after each deposit or on its date")
}
/// T-WS-02.
pub fn kind_wait(wait: &str) -> String {
    format!("opens {wait} after each deposit")
}
/// T-WS-03.
pub const KIND_DATE: &str = "opens on a date";
/// T-WS-31.
pub fn kind_floor(wait: &str) -> String {
    format!("opens {wait} after each deposit, not before its date")
}
/// The subtitle's fixed middle.
pub const MAIN_WALLET: &str = "Main wallet";
/// T-WS-04.
pub const OPEN_HEADING: &str = "Your heirs can spend these coins now";
/// The sentence T-WS-05, T-WS-21 and T-WS-28 end with.
pub const MOVE_THEM_FORWARD: &str = "Move them forward to put them back under a later date.";
/// The sentence T-WS-06, T-WS-22 and T-WS-29 end with.
pub const MOVE_BEFORE_THEN: &str = "Move these coins forward before then.";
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
/// The wait picture's state word for a funded wallet far from opening (board DarkWait).
pub const STATE_PLENTY: &str = "Plenty of time";
/// The Activity list's Opens, date wallet with both dates (T-WS-30's form): `<WHEN> or on <DATE>,
/// whichever comes first`.
pub fn opens_both(when: &str, date: &str) -> String {
    format!("{when} or on {date}, whichever comes first")
}
/// The Activity list's Opens, wait wallet with a calendar date not reached (T-WS-24's form):
/// `<OPEN WHEN> or on <DATE>, if that comes first`.
pub fn opens_wait_calendar(when: &str, date: &str) -> String {
    format!("{when} or on {date}, if that comes first")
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
/// The wait card of an open epoch, the first sentence (G3-N18, board R5): what is left of the oldest coin's own
/// wait, `wait` in mr's form ("4,380 blocks (27 to 34 days)").
pub fn card_open_wait_left(wait: &str) -> String {
    format!("The oldest coins here still have {wait} left on their own wait.")
}
/// The wait card of an open epoch, the second sentence (G3-N18): the epoch's own opening, `about` in the short
/// form ("block 1,260,000, about Nov 2034").
pub fn card_open_epoch(epoch: &str, about: &str) -> String {
    format!(
        "{epoch} itself opened to your heirs at {about}, so the wait no longer holds them back."
    )
}
/// The same sentence for an epoch opened by its calendar date (C3f G3-N18; the board draws the height form).
pub fn card_open_calendar(epoch: &str, date: &str) -> String {
    format!("{epoch} itself opened to your heirs on {date}, so the wait no longer holds them back.")
}
/// `card_open_epoch` when only some heirs' paths have opened (Brian 2026-11-25, "Name the heirs"): `who` is
/// "Heir 2", "Heir 1 and Heir 2" or "Heir 1, Heir 2 and Heir 3", the labels the who-rows use.
pub fn card_open_epoch_named(epoch: &str, who: &str, about: &str) -> String {
    format!("{epoch} itself opened to {who} at {about}, so the wait no longer holds {who} back.")
}
/// `card_open_calendar` when only some heirs' paths have opened (Brian 2026-11-25, "Name the heirs").
pub fn card_open_calendar_named(epoch: &str, who: &str, date: &str) -> String {
    format!("{epoch} itself opened to {who} on {date}, so the wait no longer holds {who} back.")
}
/// The Activity card's heading (W-A2-2): the list is the coins held, not a transaction history.
pub const ACTIVITY_HEADING: &str = "Activity";
/// The line under that heading (W-A2-2).
pub const ACTIVITY_NOTE: &str =
    "Each row is a coin you hold now. Payments and moves out of this wallet are not listed.";
/// A coin row's WHAT when its origin is not known (W-A2-2; C3f G2-C3 tells the other kinds apart).
pub const ACTIVITY_COIN: &str = "Coin";
/// A coin the app knows came from outside this Refugium (board D3, D4).
pub const ACTIVITY_RECEIVED: &str = "Received";
/// A coin on a change descriptor (Send's change).
pub const ACTIVITY_CHANGE: &str = "Change";
/// An unconfirmed change coin.
pub const ACTIVITY_CHANGE_UNCONFIRMED: &str = "Change, unconfirmed";
/// A coin the wallet itself moved here (Move forward, Refresh the wait): Core's `fee` is on its transaction.
pub const ACTIVITY_MOVED: &str = "Moved";
/// An unconfirmed coin row's WHAT.
pub const ACTIVITY_COIN_UNCONFIRMED: &str = "Coin, unconfirmed";
/// The Activity list's Opens column once the coin is open (board D4).
pub const ACTIVITY_OPEN: &str = "open";
/// T-WS-26.
pub const DUE_MOVE: &str = "Your heirs can spend the oldest coins here now: their wait has ended. Move them forward to put them back under a later date.";
/// T-WS-27.
pub const DUE_REFRESH: &str = "Your heirs can spend the oldest coins here now: their wait has ended. Refresh the wait to start their wait again.";
/// T-WS-07.
pub fn card_wait(oldest_when: &str) -> String {
    format!("The oldest coins here open to your heirs at {oldest_when}.")
}
/// T-WS-35: the oldest coins are all unconfirmed, so the height is not yet known.
pub fn card_wait_unconfirmed(wait: &str) -> String {
    format!("The oldest coins here open to your heirs {wait} after they confirm.")
}
/// T-WS-24.
pub fn card_wait_calendar(e: &str, date: &str) -> String {
    format!("{e} itself opens to your heirs on {date}, if that comes first.")
}
/// T-WS-32.
pub fn card_calendar_floor(oldest_when: &str, floor: &str) -> String {
    format!(
        "The oldest coins here open to your heirs at {oldest_when} or on {floor}, whichever comes later."
    )
}
/// T-WS-09.
pub fn card_date(when: &str) -> String {
    format!("Every coin in this wallet opens to your heirs at {when}.")
}
/// T-WS-23.
pub fn card_date_calendar(date: &str) -> String {
    format!("Every coin in this wallet opens to your heirs on {date}.")
}
/// T-WS-09 in board D4's form (Epoch I and II): `At <EPOCH AT>, your heirs can spend every coin in this wallet.`
pub fn card_at(at: &str) -> String {
    format!("At {at}, your heirs can spend every coin in this wallet.")
}
/// T-WS-23 in board D4's form: `On <DATE>, your heirs can spend every coin in this wallet.`
pub fn card_on(date: &str) -> String {
    format!("On {date}, your heirs can spend every coin in this wallet.")
}
/// T-WS-30 in board D4's form: `At <EPOCH AT>, or on <DATE>, whichever comes first, your heirs can spend every coin in
/// this wallet.`
pub fn card_at_both(at: &str, date: &str) -> String {
    format!(
        "At {at}, or on {date}, whichever comes first, your heirs can spend every coin in this wallet."
    )
}
/// T-WS-36 and T-WS-37 (board D4, Origin): `Since <EPOCH AT>` or `Since <DATE>`, the date reached.
pub fn card_since(at: &str) -> String {
    format!("Since {at}, your heirs can spend every coin in this wallet.")
}
/// T-WS-38: both dates, the height reached (rw cannot tell which came first, as T-WS-28).
pub fn card_since_both(at: &str, date: &str) -> String {
    format!(
        "Since {at}, or since {date}, whichever came first, your heirs can spend every coin in this wallet."
    )
}
/// T-WS-39, after T-WS-09, T-WS-23 or T-WS-30 inside the lead (board D4, Epoch I).
pub const CARD_INSIDE_LEAD: &str = "That date is inside your lead time.";
/// T-WS-30.
pub fn card_date_both(when: &str, date: &str) -> String {
    format!(
        "Every coin in this wallet opens to your heirs at {when} or on {date}, whichever comes first."
    )
}
/// T-WS-10.
pub const NO_COINS: &str = "This wallet holds no coins.";
/// T-WS-11.
pub fn lead_deposits(wait: &str) -> String {
    format!("Every deposit into this wallet opens to your heirs {wait} after it confirms.")
}
/// T-WS-12.
pub fn deposits_epoch_date(when: &str) -> String {
    format!("Every deposit in this epoch is also open to your heirs from {when}.")
}
/// T-WS-25.
pub fn deposits_calendar_date(date: &str) -> String {
    format!("Every deposit in this epoch is also open to your heirs from {date}.")
}
/// T-WS-33.
pub fn deposits_calendar_floor(wait: &str, floor: &str) -> String {
    format!(
        "Every deposit into this wallet opens to your heirs {wait} after it confirms or on {floor}, whichever comes later."
    )
}
/// T-WS-34.
pub fn deposits_ordered(new_when: &str) -> String {
    format!("A deposit confirmed in the next block opens to your heirs at {new_when}.")
}
/// T-WS-13.
pub fn row_confirmed(amount: &str, open_when: &str) -> String {
    format!("{amount} · opens to your heirs at {open_when}")
}
/// T-WS-14.
pub fn row_unconfirmed(amount: &str) -> String {
    format!("{amount} · not confirmed yet: its wait starts when it confirms")
}
/// T-WS-15.
pub const ACTIONS_FOOT: &str = "Each shows you what changes and the fee, then saves the transaction for signing. Nothing moves until it is signed and sent.";
/// T-WS-20.
pub const NO_CONFIRMED_COINS: &str = "This wallet has no confirmed coins yet.";
/// T-WS-19.
pub fn d_unknown(refuge: &str) -> String {
    format!(
        "Refugium Wallet cannot tell which epoch of {refuge} takes deposits: mr refused, as shown below."
    )
}
/// T-SD-10.
pub fn none_receivable(refuge: &str) -> String {
    format!(
        "Every epoch of {refuge} has opened to your heirs or opens within 180 days, so none of them takes deposits."
    )
}
/// T-WS-16.
pub fn not_deposit_epoch(refuge: &str, d: &str) -> String {
    format!("{refuge} takes deposits in {d} now, not here.")
}
/// T-WS-17.
pub fn open_deposit_epoch(d: &str) -> String {
    format!("Open {d}")
}
/// T-WS-18.
pub const ONE_EPOCH_AT_A_TIME: &str =
    "Refugium hands out each refuge's addresses in one epoch at a time.";

/// "Who can spend, and from when", the owner's row (board D4; the plain line's "Owner").
pub const WHO_YOU: &str = "You, with your keys";
/// The heir's row when the roles are known (board D4; the plain line's "Heir").
pub const WHO_HEIRS: &str = "Your heirs";
/// The lead of that card (board D4).
pub const WHO_LEAD: &str = "Every coin in this wallet shares one date.";
/// The lead on the epoch that takes deposits (board D4, Epoch II).
pub const WHO_LEAD_DEPOSITS: &str =
    "Every coin in this wallet shares one date, and so does every coin you send here.";
/// The lead of that card when the epoch has a height and a calendar date (two dates on the tile).
pub const WHO_LEAD_BOTH: &str = "Every coin in this wallet shares these two dates.";
/// Its form on the epoch that takes deposits.
pub const WHO_LEAD_BOTH_DEPOSITS: &str =
    "Every coin in this wallet shares these two dates, and so does every coin you send here.";
/// The third row of an open epoch (board D4, Origin; T-WS-05: coins sent here later are open at once).
pub const WHO_LATER: &str = "Coins sent here later";
/// Its value.
pub const WHO_LATER_OPEN: &str = "open to your heirs at once";
/// Under the date tile's caption, the date ahead (board D4).
pub const TILE_OPENS: &str = "opens to your heirs";
/// Under the date tile's caption, the date reached (board D4, Origin).
pub const TILE_OPENED: &str = "opened to your heirs";
/// The tile caption when the epoch has a height and a calendar date.
pub fn caption_both(about: &str, date: &str) -> String {
    format!("{about} or on {date}")
}
/// The deposit lanes' caption (board D3; the first lane is the oldest coins, which the ring follows).
pub const LANES_CAPTION: &str = "The ring follows the oldest coins here.";
