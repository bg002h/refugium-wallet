//! Words moved out of `refugium-view`'s `wallet/texts.rs` (SP-2.2: the items that follow the move rule).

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

/// T-WS-26.
pub const DUE_MOVE: &str = "Your heirs can spend the oldest coins here now: their wait has ended. Move them forward to put them back under a later date.";

/// T-WS-27.
pub const DUE_REFRESH: &str = "Your heirs can spend the oldest coins here now: their wait has ended. Refresh the wait to start their wait again.";

/// T-WS-07.
pub fn card_wait(oldest_when: &str) -> String {
    format!("The oldest coins here open to your heirs at {oldest_when}.")
}

/// T-WS-07 for a wait that counts time: it ends on a date, not at a block.
pub fn card_wait_date(date: &str) -> String {
    format!("The oldest coins here open to your heirs on {date}.")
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
        "Every epoch of {refuge} has opened to your heirs or opens within 180 days, so mr names none of them for deposits."
    )
}

/// T-WS-17.
pub fn open_deposit_epoch(d: &str) -> String {
    format!("Open {d}")
}

/// "Who can spend, and from when", the owner's row (board D4; the plain line's "Owner").
pub const WHO_YOU: &str = "You, with your keys";

/// The heir's row when the roles are known (board D4; the plain line's "Heir").
pub const WHO_HEIRS: &str = "Your heirs";

/// When, for a path that several keys can each use alone ("1-of-3").
pub const WHEN_EACH_KEY_ALONE: &str = "any time, each key alone";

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

// Words of refugium-view `wallet/actions.rs` (Studio P0, B-18).
pub fn epoch_in_mr_2(p1: impl std::fmt::Display, n: impl std::fmt::Display) -> String {
    format!("{} (epoch {n} in mr)", p1)
}
pub const MOVE_FORWARD_2: &str = "Move forward";
pub const MOVE_FORWARD_3: &str = "Move forward";
pub const MOVE_FORWARD_4: &str = "Move forward";
pub const MOVE_FORWARD_5: &str = "Move forward";
pub const MOVE_FORWARD_6: &str = "Move forward";
pub fn is_within_an_heirs_default_recovery(p1: impl std::fmt::Display) -> String {
    format!(
        "{} is within an heir's default recovery scan now, but the watch list kept so far does not hold it. Run Check again, then Watch this Refugium, and Move forward turns on.",
        p1
    )
}
pub const MOVE_FORWARD_7: &str = "Move forward";
pub fn lies_beyond_what_an_heirs_default(p1: impl std::fmt::Display) -> String {
    format!(
        "{} lies beyond what an heir's default recovery scan finds today, so these coins cannot move there yet.",
        p1
    )
}
pub const MOVE_FORWARD_8: &str = "Move forward";
pub fn has_one_epoch_only_so_there(p1: impl std::fmt::Display) -> String {
    format!(
        "{} has one epoch only, so there is no later date to move to.",
        p1
    )
}
pub const MOVE_FORWARD_9: &str = "Move forward";
pub fn your_coins_go_to_the_wallet(p1: impl std::fmt::Display) -> String {
    format!(
        "Your coins go to {}, the wallet that suits a deposit today, with a later date.",
        p1
    )
}
pub const MOVE_FORWARD_10: &str = "Move forward";
pub fn your_coins_go_to_the_next(p1: impl std::fmt::Display) -> String {
    format!(
        "Your coins go to {}, the next epoch, with a later date.",
        p1
    )
}
pub fn opens_by_date_so_there_is(p1: impl std::fmt::Display) -> String {
    format!("{} opens by date, so there is no wait to start again.", p1)
}
pub const MOVE_FORWARD_MOVES_THESE_COINS_TO: &str =
    " Move forward moves these coins to a later date.";
pub fn has_no_wait_to_start_again(p1: impl std::fmt::Display) -> String {
    format!("{} has no wait to start again.", p1)
}
pub fn your_coins_stay_in_and_each(e: impl std::fmt::Display) -> String {
    format!("Your coins stay in {e}, and each coin's wait starts again when the refresh confirms.")
}
pub fn stays_open_to_your_heirs(e: impl std::fmt::Display) -> String {
    format!(" {e} stays open to your heirs.")
}

// Words of refugium-view `wallet/label.rs` (Studio P0, B-18).
pub const OPENING_TIME_UNAVAILABLE: &str = "Opening time unavailable";
pub fn heir_spending_conditions(p1: impl std::fmt::Display) -> String {
    format!("Heir spending conditions: {}", p1)
}

// Words of refugium-view `wallet/picker.rs` (Studio P0, B-18).
pub const CANCEL_3: &str = "Cancel";
pub fn deposits_go_to(p1: impl std::fmt::Display) -> String {
    format!("Deposits go to {}", p1)
}
pub fn which_opens_to_your_heirs_at(
    p1: impl std::fmt::Display,
    head: impl std::fmt::Display,
) -> String {
    format!("{head}, which opens to your heirs at {}.", p1)
}
pub fn which_opens_to_your_heirs_on(
    head: impl std::fmt::Display,
    d: impl std::fmt::Display,
) -> String {
    format!("{head}, which opens to your heirs on {d}.")
}
pub fn which_opens_to_your_heirs_at_2(
    p1: impl std::fmt::Display,
    head: impl std::fmt::Display,
    d: impl std::fmt::Display,
) -> String {
    format!(
        "{head}, which opens to your heirs at {} or on {d}, whichever comes first.",
        p1
    )
}
pub fn each_deposit_opens_to_your_heirs(
    head: impl std::fmt::Display,
    wait: impl std::fmt::Display,
    d: impl std::fmt::Display,
) -> String {
    format!(
        "{head}. Each deposit opens to your heirs {wait} after it arrives or on {d}, whichever comes later."
    )
}
pub fn each_deposit_opens_to_your_heirs_2(
    p1: impl std::fmt::Display,
    head: impl std::fmt::Display,
    wait: impl std::fmt::Display,
    d: impl std::fmt::Display,
) -> String {
    format!(
        "{head}. Each deposit opens to your heirs {wait} after it arrives, at {} or on {d}, whichever comes first.",
        p1
    )
}
pub fn a_deposit_confirmed_in_the_next(
    p1: impl std::fmt::Display,
    head: impl std::fmt::Display,
) -> String {
    format!(
        "{head}. A deposit confirmed in the next block opens to your heirs at {}.",
        p1
    )
}
pub fn each_deposit_opens_to_your_heirs_3(
    head: impl std::fmt::Display,
    wait: impl std::fmt::Display,
    d: impl std::fmt::Display,
) -> String {
    format!(
        "{head}. Each deposit opens to your heirs {wait} after it arrives, or on {d} if that comes first."
    )
}
pub fn each_deposit_opens_to_your_heirs_4(
    head: impl std::fmt::Display,
    wait: impl std::fmt::Display,
) -> String {
    format!("{head}. Each deposit opens to your heirs {wait} after it arrives.")
}

// Words of refugium-view `wallet/screen.rs` (Studio P0, B-18).
pub fn epoch_in_mr_3(p1: impl std::fmt::Display, e: impl std::fmt::Display) -> String {
    format!("{e} (epoch {} in mr)", p1)
}

// Words of refugium-view `wallet/texts.rs` (Studio P0, B-18).
pub fn opened_to_your_heirs_at_and(
    e: impl std::fmt::Display,
    height: impl std::fmt::Display,
) -> String {
    format!(
        "{e} opened to your heirs at {height}, and it stays open: coins sent here later are open to your heirs at once."
    )
}
pub fn opened_to_your_heirs_on_and(
    e: impl std::fmt::Display,
    date: impl std::fmt::Display,
) -> String {
    format!(
        "{e} opened to your heirs on {date}, and it stays open: coins sent here later are open to your heirs at once."
    )
}
pub fn opened_to_your_heirs_at_or_3(
    e: impl std::fmt::Display,
    height: impl std::fmt::Display,
    date: impl std::fmt::Display,
) -> String {
    format!(
        "{e} opened to your heirs at {height} or on {date}, whichever came first, and it stays open: coins sent here later are open to your heirs at once."
    )
}
pub fn opens_to_your_heirs_at_from_4(
    e: impl std::fmt::Display,
    when: impl std::fmt::Display,
    days: impl std::fmt::Display,
) -> String {
    format!("{e} opens to your heirs at {when}, {days} from now, inside your lead time.")
}
pub fn opens_to_your_heirs_on_inside(
    e: impl std::fmt::Display,
    date: impl std::fmt::Display,
) -> String {
    format!("{e} opens to your heirs on {date}, inside your lead time.")
}
pub fn opens_to_your_heirs_at_or_5(
    e: impl std::fmt::Display,
    when: impl std::fmt::Display,
    date: impl std::fmt::Display,
) -> String {
    format!(
        "{e} opens to your heirs at {when} or on {date}, whichever comes first, inside your lead time."
    )
}
pub const W_1_CONFIRMATION: &str = "1 confirmation";

/// T-RS-01.
pub const RECEIVE_INTO_WHICH_WALLET: &str = "Receive into which wallet?";

/// T-RS-02.
pub const RECEIVE_CHOICE_LEAD: &str = "If a wallet is marked Suggested, it suits a deposit today. You can pick any wallet in the list that is not grey. The next address is shown on the screen of the wallet you pick.";

/// T-RS-03.
pub const SUGGESTED: &str = "Suggested";

/// T-RS-04.
pub fn suggested_not_watched(d: impl std::fmt::Display) -> String {
    format!(
        "{d} suits a deposit today, but the watch list kept so far does not hold it. Run Check again, then Watch this Refugium."
    )
}

/// T-RS-05.
pub fn none_suggested(refuge: impl std::fmt::Display) -> String {
    format!("No wallet is suggested: mr names no epoch of {refuge} for deposits today.")
}

/// T-RS-06.
pub fn other_wallets(refuge: impl std::fmt::Display) -> String {
    format!("Other wallets of {refuge}")
}

/// T-RS-07.
pub fn hide_other_wallets(refuge: impl std::fmt::Display) -> String {
    format!("Hide the other wallets of {refuge}")
}

/// T-RS-08.
pub fn too_far_ahead(e: impl std::fmt::Display) -> String {
    format!(
        "{e} is too far ahead to receive into yet: Refugium gives out its addresses only when an heir's default recovery has reached it for 180 days."
    )
}

/// T-RS-09.
pub fn later_than_suggested(e: impl std::fmt::Display, d: impl std::fmt::Display) -> String {
    format!("{e} is a later epoch than {d}, the wallet suggested for deposits now.")
}

/// T-RS-10.
pub fn receive_anyway(e: impl std::fmt::Display) -> String {
    format!("I have read the lines above. I still want to receive into {e}.")
}

/// T-RS-11.
pub const RECEIVE_NEEDS_TICK: &str = "Receive turns on when the box under Receive here is ticked.";

/// T-RS-12.
pub const REMAKE_PAGES_AFTER_MONEY: &str = "Once money has arrived here, make each person's page again on the Kits page: a page made before that can name a later date than this wallet's.";

/// T-RS-13.
pub fn receive_kind_changed(e: impl std::fmt::Display) -> String {
    format!(
        "No address was given: {e} is no longer as it was at the last check. Read the lines above, tick the box and press Receive again."
    )
}

/// T-RS-17.
pub fn opens_to_your_heirs_at_plain(
    e: impl std::fmt::Display,
    when: impl std::fmt::Display,
) -> String {
    format!("{e} opens to your heirs at {when}.")
}

/// T-RS-18.
pub fn opens_to_your_heirs_on_plain(
    e: impl std::fmt::Display,
    date: impl std::fmt::Display,
) -> String {
    format!("{e} opens to your heirs on {date}.")
}

/// T-RS-19.
pub fn opens_to_your_heirs_at_or_on_plain(
    e: impl std::fmt::Display,
    when: impl std::fmt::Display,
    date: impl std::fmt::Display,
) -> String {
    format!("{e} opens to your heirs at {when} or on {date}, whichever comes first.")
}

/// T-RS-20.
pub fn not_named_for_deposits(e: impl std::fmt::Display) -> String {
    format!("mr does not name {e} for deposits today.")
}

/// T-LW-01.
pub const LW_01: &str =
    "Nobody can spend these coins yet, not even you. The earliest that anybody can is {when}.";

/// T-LW-02.
pub const LW_02: &str = "Nobody can ever spend these coins: no way to spend from this wallet opens before the year 10000.";

/// T-LW-03.
pub const LW_03: &str = "Not for this wallet: its coins can move only once a date or a wait has opened them. Use Send then.";

/// T-LW-04.
pub const LW_04: &str = "Coins here can be spent now. The list below says when each way to spend opens, and how many keys it needs.";

/// T-LW-05.
pub const LW_05: &str = "{amount} · nobody can spend it before {when}";

/// T-LW-06.
pub const LW_06: &str = "{amount} · can be spent now";

/// T-LW-07.
pub const LW_07: &str = "nobody can spend before this";

/// T-LW-08.
pub const LW_08: &str = "this date has come";

/// T-LW-09.
pub const LW_09: &str = "nobody can spend before the first of these";

/// T-LW-10.
pub const LW_10: &str = "Nobody can spend what you send here at first, not even you. The earliest that anybody can is {when}.";

/// T-LW-11.
pub const LW_11: &str = "Nobody could ever spend money sent here: no way to spend from this wallet opens before the year 10000.";

/// T-LW-12.
pub const LW_12: &str =
    "Nobody can spend a deposit at first. The earliest that anybody can is {when}.";

/// T-LW-14.
pub const LW_14: &str = "one of these has come";

/// T-LW-15.
pub const LW_15: &str = "both of these have come";

/// T-LW-16.
pub const LW_16: &str = "Money sent here can be spent as soon as it confirms, by those whose lock has come and who need no rest: {locks}.";

/// T-LW-57.
pub const LW_57: &str = "This version does not move coins into a wallet that starts locked.";

/// T-LW-58.
pub const LW_58: &str = "somebody can spend now";

/// T-LW-59.
pub const LW_59: &str = "Those coins open first, so the ring, the mark and the tag follow them.";

/// T-LW-67.
pub const LW_67: &str = "This version does not move coins out of a variant that starts locked.";

/// T-LW-71.
pub const LW_71: &str = "Opens on a date at the earliest";

/// T-LW-70. When no kit names the refuge and the roles are unknown.
pub fn locked_title(ways: &str) -> String {
    if ways == "one" {
        "Locked at first, one way to spend".to_owned()
    } else {
        format!("Locked at first, {ways} ways to spend")
    }
}

/// From `wallet/locked.rs`.
pub const LOCK_AND_AT_LEAST: &str = ", and at least ";

/// From `wallet/locked.rs`.
pub const LOCK_NOT_BEFORE: &str = ", and not before ";

/// From `wallet/locked.rs`.
pub const LOCK_FIRST_SUFFIX: &str = ", whichever comes first";

/// From `wallet/locked/display.rs`.
pub const DISPLAY_AND_AT_LEAST: &str = ", and at least ";

/// From `wallet/locked/display.rs`.
pub const ONE_KEY_ALONE: &str = "One key alone";

/// From `wallet/locked/display.rs`.
pub fn threshold_keys(m: impl std::fmt::Display, n: impl std::fmt::Display) -> String {
    format!("{m} of {n} keys")
}

/// From `wallet/locked/display.rs`.
pub fn keys_together(n: impl std::fmt::Display) -> String {
    format!("{n} keys together")
}
