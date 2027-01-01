//! The wallet screen's content (SP-8 items 1, 2, 4 and 5): what a wallet (k, e) shows from its
//! label, its counted outputs and the latest read's epoch values. Display only.

use super::label::{
    Dates, Floor, Lock, PartKind, Passed, Subtitle, classes, days_to_date, read_label,
    wallet_open_height,
};
use super::texts;
use super::who::{Others, in_sentence, join, listed, named, others, path_rows};
use crate::balance::plain::plain_conditions;
use crate::balance::{FirstEpoch, sbtc};
use crate::dashboard::format::{self, Dating, Tip, epoch_title};
use crate::epoch::Kind;

/// One counted output of the wallet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Coin {
    /// Median time of the block before confirmation, if read.
    pub before: Option<u64>,
    /// Its amount in satoshis.
    pub sats: u64,
    /// Its confirmations (0 = unconfirmed).
    pub confirmations: u64,
    /// The `blocktime` Core gave its confirming block (G2-W7); `None` when asked and not answered, or not asked.
    pub block_time: Option<u64>,
    /// The coin sits on a change descriptor (Send's change; G2-C3).
    pub change: bool,
    /// `Some(true)` when Core's `gettransaction` for its funding transaction carried a `fee` (the wallet
    /// spent in it: a move), `Some(false)` when it answered with none (a receipt from outside); `None` when
    /// not asked or not answered (G2-C3).
    pub from_me: Option<bool>,
}

/// What the wallet screen is drawn from.
#[derive(Clone, Debug)]
pub struct WalletInput<'a> {
    /// Receive descriptor of this member.
    pub descriptor: &'a str,
    /// `<R>`: refuge k's title part, as written.
    pub refuge: &'a str,
    /// Epoch e.
    pub e: u64,
    /// The wallet's receive label.
    pub label: &'a str,
    /// Whether the card's roles are known (the plain line's words).
    pub roles_known: bool,
    /// The wallet's counted outputs.
    pub coins: &'a [Coin],
    /// The latest read's tip.
    pub blocks: u64,
    /// The latest read's median time.
    pub mediantime: u64,
    /// The epoch's kind; `None` when d(k) is refused.
    pub kind: Option<Kind>,
    /// d(k).
    pub d: &'a FirstEpoch,
    /// Whether Move forward has a target (SP-8 item 2).
    pub move_target: bool,
    /// Whether the epoch's calendar date is passed ([`crate::epoch::EpochValues::date_passed`]).
    pub date_passed: bool,
}

/// A note (SP-8 item 2).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Note {
    /// The heading, when the note has one (T-WS-04).
    pub heading: Option<String>,
    /// The body.
    pub body: String,
    /// Solid (open, due) rather than outlined (inside the lead).
    pub solid: bool,
}

/// The wallet screen's content.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WalletScreen {
    /// `<R>`.
    pub title: String,
    /// "<GLOSS e> · Main wallet · <KIND>".
    pub subtitle: String,
    /// The plain line; `None` when the rule reads none (the label then shows unfolded).
    pub plain: Option<String>,
    /// The label (under "Show details", or unfolded when `plain` is `None`).
    pub label: String,
    /// The one note by kind, or the due note.
    pub note: Option<Note>,
    /// The wait or date card's lines.
    pub card: Vec<String>,
    /// The deposits lead's lines (wait wallets only).
    pub deposits: Vec<String>,
    /// One row per counted output, newest first.
    pub rows: Vec<String>,
    /// `<CONFIRMED>` in satoshis.
    pub confirmed: u64,
    /// `<UNCONFIRMED>` in satoshis.
    pub unconfirmed: u64,
    /// "This wallet": the wallet's own coins (confirmed and unconfirmed) with the unit.
    pub total: String,
    /// The deposit lanes (wait wallets only), the oldest coins first, unconfirmed ones last.
    pub lanes: Vec<Lane>,
    /// One row per counted output, newest first, for the Activity list (every wallet).
    pub activity: Vec<ActivityRow>,
    /// The Activity card's heading (W-A2-2: it lists coins held, not a history).
    pub activity_heading: String,
    /// The line under that heading saying what the list leaves out.
    pub activity_note: String,
    /// "Who can spend, and from when": the plain line's (who, when) pairs (date wallets, and wait
    /// wallets that somebody else can spend from now).
    pub who: Vec<(String, String)>,
    /// The date card's tile caption, `block H, about <Mon YYYY>` (date wallets with a date only; G2-W8).
    pub tile_caption: String,
    /// The line under the tile caption: "opens to your heirs" or "opened to your heirs" (G2-W8).
    pub tile_state: String,
    /// The lead of "Who can spend, and from when" (date wallets only; G2-W8).
    pub who_lead: String,
    /// The deposit lanes' caption: the ring follows the oldest coins (wait wallets with coins only; G2-W10).
    pub lanes_caption: String,
    /// The picture's state, set by the balance model from the grid's cell; `None` without one.
    pub visual: Option<Visual>,
}

/// The half-width of a lane's time axis in blocks: a year of blocks, 52,560.
pub const LANE_SPAN: i64 = 52_560;

impl Visual {
    /// Canvas Q14: an open wallet's picture is an amber ring with a solid centre dot, no arc and
    /// no figure.
    pub fn dot(&self) -> bool {
        self.is_wait && self.tag == Some(crate::dashboard::grid::Tag::OpenToHeir)
    }

    /// The picture's state word: a wait wallet's are Plenty of time, Refresh soon and Open to
    /// heir; a date wallet's are the grid's tag words (Funded, Move soon, Open to heir).
    pub fn state(&self) -> &'static str {
        use crate::dashboard::grid::{Tag, texts::tag_word};
        match self.tag {
            None | Some(Tag::Empty) => "",
            Some(Tag::Funded) if self.is_wait && self.plenty => texts::STATE_PLENTY,
            Some(t) => tag_word(t),
        }
    }
}

/// One deposit lane (D3): a coin's bar between its arrival and its opening on a time axis that
/// runs LANE_SPAN blocks back and forward from today (at 0.5).
#[derive(Clone, Debug, PartialEq)]
pub struct Lane {
    /// The coin's amount with the unit.
    pub amount: String,
    /// The coin's own row text (the same line `rows` holds).
    pub note: String,
    /// The oldest coins (the ring follows them).
    pub oldest: bool,
    /// Whether a bar is drawn (a coin with an opening).
    pub bar: bool,
    /// The bar's start and end on the axis, 0 to 1.
    pub x0: f64,
    /// The bar's end.
    pub x1: f64,
    /// The opening is still ahead and within the lead (`lead_blocks`): the rest of the bar warns
    /// (board D3, B6).
    pub near: bool,
}

/// One row of the Activity list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActivityRow {
    /// What the row is (G2-C3, by the coin's origin): "Received" (known to come from outside), "Change", "Moved",
    /// or "Coin" when the origin is not known; the unconfirmed ones are "Coin, unconfirmed" and "Change, unconfirmed".
    pub what: String,
    /// The row is a receipt from outside: the Receive arrow before WHAT and a "+" before the amount.
    pub received: bool,
    /// Its confirmations (mr dates no past block); empty while unconfirmed.
    pub when: String,
    /// The arrival block, `block 999,996`; empty while unconfirmed.
    pub block: String,
    /// The amount with the unit.
    pub amount: String,
    /// When it opens, in the short form of a small cell (H1): `block H, about <Mon YYYY>`, or "open" once open;
    /// empty when it has no opening.
    pub opens: String,
    /// The cell's hover text: `opens` with mr's full `block H, estimated between A and B` form; empty when it
    /// reads the same as `opens`.
    pub opens_hover: String,
}

/// The wallet picture's state, from the grid's cell of the wallet.
#[derive(Clone, Debug, PartialEq)]
pub struct Visual {
    /// A wait wallet (a stopwatch ring); otherwise a calendar tile.
    pub is_wait: bool,
    /// The ring's filled fraction of a turn; `None` draws no arc.
    pub arc: Option<f64>,
    /// The warning colour: the state tag warns (the ring, the state word and the date page).
    pub amber: bool,
    /// The state tag (the grid's).
    pub tag: Option<crate::dashboard::grid::Tag>,
    /// The first coins' blocks left, with thousands separators; empty when none.
    pub left: String,
    /// Canvas Q12: the ring centre's big figure, the months left rounded up; empty with no arc.
    pub ring_n: String,
    /// "of <M> months left", under the figure; empty with no arc.
    pub ring_of: String,
    /// Funded with nothing opening the coins inside the lead: the only case a wait picture
    /// says Plenty of time (architect rw169 Q1).
    pub plenty: bool,
}

/// What wallet (k, e) shows.
pub fn wallet_screen(input: &WalletInput<'_>) -> WalletScreen {
    let reading = read_label(input.label);
    let e = epoch_title(input.e);
    let tip = Tip {
        height: i64::try_from(input.blocks).unwrap_or(i64::MAX),
        time: i64::try_from(input.mediantime).unwrap_or(i64::MAX),
    };
    let when = |h: u64| format::when(i64::try_from(h).unwrap_or(i64::MAX), Dating::Live(tip));
    let mut s = WalletScreen {
        title: input.refuge.to_owned(),
        plain: plain_conditions(input.label, input.roles_known),
        label: input.label.to_owned(),
        confirmed: input
            .coins
            .iter()
            .filter(|c| c.confirmations >= 1)
            .map(|c| c.sats)
            .sum(),
        unconfirmed: input
            .coins
            .iter()
            .filter(|c| c.confirmations == 0)
            .map(|c| c.sats)
            .sum(),
        activity_heading: texts::ACTIVITY_HEADING.to_owned(),
        activity_note: texts::ACTIVITY_NOTE.to_owned(),
        ..WalletScreen::default()
    };
    s.total = sbtc(s.confirmed.saturating_add(s.unconfirmed));
    let mut subtitle = vec![
        refugium_words::wallet::epoch_in_mr_3(input.e, &e),
        texts::MAIN_WALLET.to_owned(),
    ];
    let Some(mut r) = reading else {
        s.subtitle = subtitle.join(" · ");
        return s;
    };
    let wait = r.wait_words.clone().unwrap_or_default();
    // Somebody else can spend now: the sentences on the wait and its dates name whose they are.
    let others = others(input.label, input.roles_known);
    let rows = path_rows(input.label, &r, input.roles_known);
    let of = |t: String, who: &dyn Fn(&Others) -> String| match &others {
        Some(o) => named(&t, &who(o)),
        None => t,
    };
    match classes(&r).subtitle {
        Subtitle::WaitDated => subtitle.push(texts::kind_wait_dated(&wait)),
        Subtitle::Wait => subtitle.push(texts::kind_wait(&wait)),
        Subtitle::Date => subtitle.push(texts::KIND_DATE.to_owned()),
        Subtitle::Floor => subtitle.push(texts::kind_floor(&wait)),
        Subtitle::Neither => {}
    }
    s.subtitle = subtitle.join(" · ");

    let blocks = input.blocks;
    let confirmed: Vec<u64> = input
        .coins
        .iter()
        .filter(|c| c.confirmations >= 1)
        .map(|c| c.confirmations)
        .collect();
    let oldest = confirmed.iter().copied().max();
    let has_confirmed = oldest.is_some();
    let oldest_at = oldest.map_or(blocks + 1, |c| blocks.saturating_sub(c) + 1);
    let epoch_passed = input.kind == Some(Kind::Open) && input.date_passed;
    // The date a deposit made now is open from: the epoch's own.
    let deposits_date = r.calendar_date.clone();
    // An heir whose wait ends before the opening a coin is given here can spend it from a date of his
    // own: it stands on the page as the epoch's date does.
    let sooner = confirmed
        .iter()
        .filter_map(|c| {
            let at = blocks.saturating_sub(*c).saturating_add(1);
            r.date_before_height(
                at,
                (blocks, input.mediantime),
                r.passed(epoch_passed, input.mediantime)
                    .at_tip(blocks, input.mediantime),
            )
        })
        .min()
        .filter(|d| r.calendar_date.as_ref().is_none_or(|own| d < own));
    let has_sooner = sooner.is_some();
    let undated = matches!(classes(&r).dates, Dates::None);
    if has_sooner {
        r.calendar_date = sooner;
    }
    let c = classes(&r);
    // A calendar date is passed when the epoch is open and the date itself is below the median time
    // past (SP-2): an anchor-only axis can open the epoch first, and each heir can have a date of
    // their own, so the date named and the floor are judged one by one.
    let height_reached = r
        .epoch_date
        .is_some_and(|h| u64::try_from(h).is_ok_and(|h| h <= blocks));
    let passed = r
        .passed(epoch_passed, input.mediantime)
        .at_tip(blocks, input.mediantime);
    let calendar_reached = r.calendar_date.as_deref().is_some_and(|d| passed.date(d));
    // Only a reached date says the wallet opened; the epoch's kind alone never does
    // (rw-open-kind-claims-anchor-only).
    let opened = height_reached || calendar_reached;
    // A floor holds the coins only while no path without a wait has opened.
    let floor_unpassed = !opened && matches!(&r.floor, Floor::Calendar(d) if !passed.date(d));
    let has_coins = !input.coins.is_empty();
    let advise_move = has_confirmed && input.move_target && matches!(input.d, FirstEpoch::Epoch(_));
    let open_note = |body| Note {
        heading: has_confirmed.then(|| texts::OPEN_HEADING.to_owned()),
        body,
        solid: has_coins,
    };
    // A reached calendar date no longer holds a coin: the ordinary opening (SP-2) shows.
    let wallet_open = r.coin_open_height_reached(
        oldest.map_or(blocks.saturating_add(1), |c| {
            blocks.saturating_sub(c).saturating_add(1)
        }),
        passed,
    );
    // Beside a block of another heir's own, the floor is not when the coins open.
    let floor_ahead = floor_unpassed && wallet_open.is_none();
    let opens_later = |open: Option<u64>| open.is_none_or(|open| open > blocks);

    let due_text = |t: &str| of(t.to_owned(), &|o: &Others| o.first(oldest_at, passed));

    // Item 2: one note.
    let h_block = |h: i64| format::block(h);
    s.note = if r.floor != Floor::None {
        None
    } else {
        // Open by an anchor-only axis, the label's date still ahead: the date and the move advice stay, without
        // "opened" and without "inside your lead time" (the date can be further off).
        let ahead = |t: String| {
            Some(lead_note(if advise_move {
                format!("{t} {}", texts::MOVE_BEFORE_THEN)
            } else {
                t
            }))
        };
        match (input.kind, &c.dates) {
            // The epoch's kind is not counted from this heir's date, so the lead is counted here.
            (Some(Kind::Open | Kind::InsideLead), Dates::Calendar(d)) if has_sooner => {
                let lead = i64::from(crate::epoch::LEAD_DAYS) * 86_400;
                crate::dashboard::grid::date_unix(d)
                    .is_some_and(|at| at - tip.time <= lead)
                    .then(|| {
                        lead_note(of(texts::lead_calendar(&e, d, advise_move), &|o| {
                            o.calendar(d)
                        }))
                    })
            }
            (Some(Kind::Open), Dates::Epoch(h)) if !opened => {
                ahead(texts::card_at(&when(*h as u64)))
            }
            (Some(Kind::Open), Dates::Calendar(d)) if !opened => ahead(texts::card_on(d)),
            (Some(Kind::Open), Dates::Both(h, d)) if !opened => {
                ahead(texts::card_at_both(&when(*h as u64), d))
            }
            (Some(Kind::Open), Dates::Epoch(h)) => {
                height_reached.then(|| open_note(texts::open_epoch(&e, &h_block(*h), advise_move)))
            }
            (Some(Kind::Open), Dates::Calendar(d)) => {
                calendar_reached.then(|| open_note(texts::open_calendar(&e, d, advise_move)))
            }
            (Some(Kind::Open), Dates::Both(h, d)) => opened.then(|| {
                open_note(if height_reached {
                    texts::open_both(&e, &h_block(*h), d, advise_move)
                } else {
                    texts::open_calendar(&e, d, advise_move)
                })
            }),
            (Some(Kind::InsideLead), Dates::Epoch(h)) => {
                let days = u64::try_from(*h)
                    .ok()
                    .and_then(|_| days_to_date(*h, blocks));
                days.map(|days| {
                    lead_note(of(
                        texts::lead_epoch(&e, &when(*h as u64), &days, advise_move),
                        &Others::height,
                    ))
                })
            }
            (Some(Kind::InsideLead), Dates::Calendar(d)) => Some(lead_note(of(
                texts::lead_calendar(&e, d, advise_move),
                &|o| o.calendar(d),
            ))),
            (Some(Kind::InsideLead), Dates::Both(h, d)) => Some(lead_note(texts::lead_both(
                &e,
                &when(*h as u64),
                d,
                advise_move,
            ))),
            (Some(Kind::TakesDeposits | Kind::Later), _) if r.is_wait => {
                let due = oldest.is_some() && wallet_open.is_some_and(|o| o <= blocks);
                due.then(|| Note {
                    heading: None,
                    body: due_text(if input.move_target {
                        texts::DUE_MOVE
                    } else {
                        texts::DUE_REFRESH
                    }),
                    solid: true,
                })
            }
            _ => None,
        }
    };

    // Item 4: the card.
    if input.coins.is_empty() {
        s.card.push(texts::NO_COINS.to_owned());
    } else if r.is_wait {
        let h = oldest_at;
        if let (Floor::Calendar(d), true, Some(n)) = (&r.floor, floor_ahead, r.wait_blocks) {
            s.card.push(of(
                texts::card_calendar_floor(&when(h + n), d),
                &Others::wait,
            ));
            // Another heir's own date can come before the floor.
            if let Some(d) = &r.calendar_date {
                s.card
                    .push(of(texts::card_wait_calendar(&e, d), &|o| o.calendar(d)));
            }
        } else if input.kind == Some(Kind::Open) && (opened || undated) {
            // S-9: the epoch is open ("Your heirs can spend these coins now"): no future heir block under it.
            // G3-N18 (board R5): what is left of the oldest coin's own wait (its confirming block plus the
            // wait, less the tip; none once it has ended), and the epoch's own opening in the short form.
            let own_open = {
                let mut w = r.clone();
                w.parts
                    .retain(|p| matches!(p.kind, PartKind::Wait | PartKind::Floored));
                w.coin_open_height_reached(h, passed)
            };
            let left = oldest
                .and(own_open)
                .map(|o| o.saturating_sub(blocks))
                .filter(|left| *left > 0);
            // Brian 2026-11-25 ("Name the heirs"): when only some heirs' paths have opened, the second sentence
            // names whose path opened, by the plain line's "Heir N" (the who-rows' labels). A wait path has
            // opened once the oldest coin's own wait has ended; a date path once its own heights are reached and
            // its date is the label's reached calendar date. One heir is named alone, two as "A and B", three or
            // more as a list "A, B and C" (fold 8); no opened heir, or every heir open, keeps "your heirs".
            let named = {
                let (mut opened_who, mut waiting) = (Vec::new(), false);
                for (part, (who, _)) in r.parts.iter().zip(&rows) {
                    let open = part.kind != PartKind::Open
                        && part.locks.iter().all(|l| match l {
                            Lock::AnyTime => true,
                            Lock::Wait { n, seconds } => {
                                !seconds && oldest.is_some() && h.saturating_add(*n) <= blocks
                            }
                            Lock::FromHeight(x) => u64::try_from(*x).is_ok_and(|x| x <= blocks),
                            Lock::FromDate(d) => passed.date(d),
                            Lock::FromNever => false,
                        });
                    if part.kind == PartKind::Open {
                        continue;
                    }
                    if open {
                        opened_who.push(in_sentence(who));
                    } else {
                        waiting = true;
                    }
                }
                match (waiting, opened_who.as_slice()) {
                    (true, []) => Some(None),
                    (true, who) => Some(Some(join(who))),
                    _ => None,
                }
            };
            // (An epoch already open is in the past: mr's date for it, `about`, is the board's, where `when`
            // would only say "reached".)
            let opened = r.epoch_date.filter(|_| height_reached).map(|d| {
                let at = match format::about_when(d, Dating::Live(tip)) {
                    Some(a) => format!("{}, {a}", format::block(d)),
                    None => format::block(d),
                };
                match &named {
                    Some(Some(who)) => Some(texts::card_open_epoch_named(&e, who, &at)),
                    Some(None) => None,
                    None => Some(texts::card_open_epoch(&e, &at)),
                }
            });
            let opened = opened.flatten();
            // C3f G3-N18: an epoch opened by its calendar date says so in the date's own form.
            let opened = opened.or_else(|| {
                r.calendar_date
                    .as_ref()
                    .filter(|_| calendar_reached)
                    .and_then(|d| match &named {
                        Some(Some(who)) => Some(texts::card_open_calendar_named(&e, who, d)),
                        Some(None) => None,
                        None => Some(texts::card_open_calendar(&e, d)),
                    })
            });
            let own = left.map(|n| {
                texts::card_open_wait_left(&format::wait_text(u32::try_from(n).unwrap_or(u32::MAX)))
            });
            let line = match (own, opened) {
                (Some(a), Some(b)) => Some(format!("{a} {b}")),
                (Some(a), None) => Some(a),
                (None, b) => b,
            };
            s.card.extend(line);
            if let (Some(d), true) = (&r.calendar_date, has_sooner) {
                s.card
                    .push(of(texts::card_wait_calendar(&e, d), &|o| o.calendar(d)));
            }
        } else if let Some(open) = wallet_open {
            // No confirmed coin and the wait path opens it: its height is not known yet, so the
            // card names the wait counted from confirmation (W-E5, T-WS-35).
            let unknown = oldest.is_none()
                && r.wait_blocks
                    .is_some_and(|n| open == blocks.saturating_add(1).saturating_add(n));
            if unknown {
                s.card
                    .push(of(texts::card_wait_unconfirmed(&wait), &Others::wait));
            } else {
                s.card
                    .push(of(texts::card_wait(&when(open)), &|o| o.first(h, passed)));
            }
            if let (Some(d), false) = (&r.calendar_date, calendar_reached)
                && opens_later(wallet_open)
            {
                s.card
                    .push(of(texts::card_wait_calendar(&e, d), &|o| o.calendar(d)));
            }
        }
    } else {
        // Board D4: "Since <AT>" once the date is reached, "At <AT>" / "On <DATE>" ahead, and inside the lead
        // T-WS-39 after it. A calendar claim reads calendar_reached (date_passed), a height claim its height.
        let at = |h: i64| match format::about_when(h, Dating::Live(tip)) {
            Some(a) => format!("{}, {a}", format::block(h)),
            None => format::block(h),
        };
        let lead = |t: String| {
            if input.kind == Some(Kind::InsideLead) {
                format!("{t} {}", texts::CARD_INSIDE_LEAD)
            } else {
                t
            }
        };
        match &c.dates {
            Dates::Epoch(h) => s.card.push(if height_reached {
                texts::card_since(&at(*h))
            } else {
                lead(texts::card_at(&at(*h)))
            }),
            Dates::Calendar(d) => s.card.push(if calendar_reached {
                texts::card_since(d)
            } else {
                lead(texts::card_on(d))
            }),
            Dates::Both(h, d) => s.card.push(if height_reached {
                texts::card_since_both(&at(*h), d)
            } else if calendar_reached {
                texts::card_since(d)
            } else {
                lead(texts::card_at_both(&at(*h), d))
            }),
            Dates::None => {}
        }
    }

    // Item 5: the deposits.
    if r.is_wait {
        match wallet_open_height(&r, blocks, None) {
            Some(open) if r.ordered => s
                .deposits
                .push(of(texts::deposits_ordered(&when(open)), &|o| {
                    o.first(blocks + 1, Passed::default())
                })),
            _ => {
                let lead = match &r.floor {
                    Floor::Calendar(d) if floor_unpassed => {
                        texts::deposits_calendar_floor(&wait, d)
                    }
                    _ => texts::lead_deposits(&wait),
                };
                s.deposits.push(of(lead, &Others::wait));
                if let Some(h) = r.epoch_date {
                    s.deposits.push(of(
                        texts::deposits_epoch_date(&when(h as u64)),
                        &Others::height,
                    ));
                }
                if let Some(d) = &deposits_date {
                    s.deposits
                        .push(of(texts::deposits_calendar_date(d), &|o| o.calendar(d)));
                }
            }
        }
        let mut coins: Vec<Coin> = input.coins.to_vec();
        coins.sort_by_key(|c| c.confirmations);
        for coin in coins {
            let amount = sbtc(coin.sats);
            let row = if floor_ahead {
                amount
            } else if coin.confirmations == 0 && !r.date_part_open(passed) {
                texts::row_unconfirmed(&amount)
            } else {
                let h = blocks.saturating_sub(coin.confirmations) + 1;
                match r.coin_open_height_reached(h, passed) {
                    Some(open) => of(texts::row_confirmed(&amount, &when(open)), &|o| {
                        o.first(h, passed)
                    }),
                    None => amount,
                }
            };
            s.rows.push(row);
        }
        // The deposit lanes (D3): the oldest coins first, unconfirmed ones last.
        let span = LANE_SPAN as f64;
        let axis = |ahead: i64| ((ahead as f64 + span) / (2.0 * span)).clamp(0.0, 1.0);
        let mut by_age: Vec<Coin> = input.coins.to_vec();
        by_age.sort_by_key(|c| std::cmp::Reverse(c.confirmations));
        let first_confirmed = by_age.first().is_some_and(|c| c.confirmations >= 1);
        for (i, coin) in by_age.iter().enumerate() {
            let amount = sbtc(coin.sats);
            let mut lane = Lane {
                amount: amount.clone(),
                note: amount,
                oldest: i == 0 && first_confirmed,
                bar: false,
                x0: 0.5,
                x1: 0.5,
                near: false,
            };
            if coin.confirmations == 0 && !r.date_part_open(passed) {
                lane.note = texts::row_unconfirmed(&lane.amount);
            } else if !floor_ahead {
                let h = blocks.saturating_sub(coin.confirmations) + 1;
                if let Some(open) = r.coin_open_height_reached(h, passed) {
                    lane.note = of(texts::row_confirmed(&lane.amount, &when(open)), &|o| {
                        o.first(h, passed)
                    });
                    lane.bar = true;
                    lane.x0 = axis(-(coin.confirmations as i64 - 1));
                    lane.x1 = axis(open as i64 - blocks as i64);
                    let ahead = open as i64 - blocks as i64;
                    lane.near = ahead > 0 && ahead < crate::dashboard::grid::lead_blocks();
                }
            }
            s.lanes.push(lane);
        }
        if !s.lanes.is_empty() {
            s.lanes_caption = texts::LANES_CAPTION.to_owned();
        }
    }
    if !r.is_wait || others.is_some() {
        // The table: every path's who and when, in the board's words (G2-W8).
        let about_text = |h: i64| match format::about_when(h, Dating::Live(tip)) {
            Some(a) => format!("{}, {a}", format::block(h)),
            None => format::block(h),
        };
        for (i, (who, when)) in rows.iter().enumerate() {
            // M-3: this row's own label part (one row per part, in label order).
            let own = r.parts.get(i).filter(|p| p.kind == PartKind::Date);
            let own_height = own.and_then(|p| {
                p.locks
                    .iter()
                    .filter_map(|l| match l {
                        Lock::FromHeight(h) => Some(*h),
                        _ => None,
                    })
                    .max()
            });
            let own_date = own.and_then(|p| {
                p.locks
                    .iter()
                    .filter_map(|l| match l {
                        Lock::FromDate(d) => Some(d.as_str()),
                        _ => None,
                    })
                    .max()
            });
            let (who, when) = (listed(who), when.as_str());
            // The heir's "from about A-B" becomes the board's "from block H, about <Mon YYYY>" when the
            // epoch's own height is the only date; "since" once it is past.
            let when = match (&c.dates, when.starts_with("from about ")) {
                // A wait with a floor: the epoch's date is not its own.
                _ if r.is_wait && own.is_none() => when.to_owned(),
                (Dates::Epoch(h), true) => {
                    // This part's own height (a second heir part may open later than the epoch date).
                    let own = own_height.unwrap_or(*h);
                    let lead =
                        if (own == *h && opened) || u64::try_from(own).is_ok_and(|o| o <= blocks) {
                            "since"
                        } else {
                            "from"
                        };
                    format!("{lead} {}", about_text(own))
                }
                (Dates::Both(..), true) if own_height.is_some() => {
                    let h = own_height.unwrap_or_default();
                    let lead = if u64::try_from(h).is_ok_and(|h| h <= blocks) {
                        "since"
                    } else {
                        "from"
                    };
                    format!("{lead} {}", about_text(h))
                }
                (Dates::Calendar(_) | Dates::Both(..), false)
                    if own_date.is_some_and(|d| when == format!("from {d}")) =>
                {
                    let d = own_date.unwrap_or_default();
                    if passed.date(d) {
                        format!("since {d}")
                    } else {
                        when.to_owned()
                    }
                }
                _ => when.to_owned(),
            };
            s.who.push((who.to_owned(), when));
        }
        match &c.dates {
            _ if r.is_wait => {}
            Dates::Epoch(h) => s.tile_caption = about_text(*h),
            Dates::Calendar(d) => s.tile_caption = d.clone(),
            Dates::Both(h, d) => s.tile_caption = texts::caption_both(&about_text(*h), d),
            Dates::None => {}
        }
        if !s.tile_caption.is_empty() {
            s.tile_state = if opened {
                texts::TILE_OPENED
            } else {
                texts::TILE_OPENS
            }
            .to_owned();
            let both = matches!(c.dates, Dates::Both(..));
            s.who_lead = match (input.kind == Some(Kind::TakesDeposits), both) {
                (true, false) => texts::WHO_LEAD_DEPOSITS,
                (false, false) => texts::WHO_LEAD,
                (true, true) => texts::WHO_LEAD_BOTH_DEPOSITS,
                (false, true) => texts::WHO_LEAD_BOTH,
            }
            .to_owned();
            if input.kind == Some(Kind::Open) && opened {
                s.who.push((
                    texts::WHO_LATER.to_owned(),
                    texts::WHO_LATER_OPEN.to_owned(),
                ));
            }
        }
    }

    // The Activity list: newest first, with its Opens column.
    let mut coins: Vec<Coin> = input.coins.to_vec();
    coins.sort_by_key(|c| c.confirmations);
    let about =
        |h: u64| format::when_about(i64::try_from(h).unwrap_or(i64::MAX), Dating::Live(tip));
    let date_opens = |w: &dyn Fn(u64) -> String| match &c.dates {
        Dates::Epoch(h) => Some(w(*h as u64)),
        Dates::Both(h, d) => Some(texts::opens_both(&w(*h as u64), d)),
        Dates::Calendar(d) => Some(d.clone()),
        Dates::None => None,
    };
    for coin in coins {
        let amount = sbtc(coin.sats);
        if coin.confirmations == 0 {
            s.activity.push(ActivityRow {
                what: if coin.change {
                    texts::ACTIVITY_CHANGE_UNCONFIRMED
                } else {
                    texts::ACTIVITY_COIN_UNCONFIRMED
                }
                .to_owned(),
                received: false,
                when: String::new(),
                block: String::new(),
                amount,
                opens: String::new(),
                opens_hover: String::new(),
            });
            continue;
        }
        let h = blocks.saturating_sub(coin.confirmations) + 1;
        let opens_with = |w: &dyn Fn(u64) -> String| -> String {
            if r.is_wait {
                if floor_ahead {
                    String::new()
                } else if r.date_part_open(passed) {
                    // SP-2 Unordered locks: the reached date opened the coin (board D4's "open").
                    texts::ACTIVITY_OPEN.to_owned()
                } else {
                    let open = r.coin_open_height_reached(h, passed);
                    let at = open.map(w).unwrap_or_default();
                    match (&r.calendar_date, calendar_reached) {
                        (Some(d), false) if !at.is_empty() && opens_later(open) => {
                            texts::opens_wait_calendar(&at, d)
                        }
                        _ => at,
                    }
                }
            } else if input.kind == Some(Kind::Open) && opened && !floor_ahead {
                texts::ACTIVITY_OPEN.to_owned()
            } else {
                date_opens(w).unwrap_or_default()
            }
        };
        let opens = opens_with(&about);
        let full = opens_with(&when);
        let opens_hover = if full == opens { String::new() } else { full };
        let (what, received) = match (coin.change, coin.from_me) {
            (true, _) => (texts::ACTIVITY_CHANGE, false),
            (false, Some(false)) => (texts::ACTIVITY_RECEIVED, true),
            (false, Some(true)) => (texts::ACTIVITY_MOVED, false),
            (false, None) => (texts::ACTIVITY_COIN, false),
        };
        let amount = if received {
            format!("+{amount}")
        } else {
            amount
        };
        s.activity.push(ActivityRow {
            what: what.to_owned(),
            received,
            when: coin.block_time.map_or_else(
                || texts::confirmations(coin.confirmations),
                texts::block_date,
            ),
            block: format::block(h as i64),
            amount,
            opens,
            opens_hover,
        });
    }
    if let Some(locked) = super::locked::Locked::read(input.descriptor, input.label) {
        locked.apply(&mut s, input, tip, r.is_wait);
    }
    s
}

fn lead_note(body: String) -> Note {
    Note {
        heading: None,
        body,
        solid: false,
    }
}
