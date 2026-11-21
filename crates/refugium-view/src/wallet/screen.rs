//! The wallet screen's content (SP-8 items 1, 2, 4 and 5): what a wallet (k, e) shows from its
//! label, its counted outputs and the latest read's epoch values. Display only.

use super::label::{
    Dates, Floor, Lock, Subtitle, classes, days_to_date, read_label, wallet_open_height,
};
use super::texts;
use crate::balance::plain::plain_conditions;
use crate::balance::{FirstEpoch, sbtc};
use crate::dashboard::format::{self, Dating, Tip, epoch_title};
use crate::epoch::Kind;

/// One counted output of the wallet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Coin {
    /// Its amount in satoshis.
    pub sats: u64,
    /// Its confirmations (0 = unconfirmed).
    pub confirmations: u64,
}

/// What the wallet screen is drawn from.
#[derive(Clone, Debug)]
pub struct WalletInput<'a> {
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
#[derive(Clone, Debug, Default, PartialEq, Eq)]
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
        ..WalletScreen::default()
    };
    let mut subtitle = vec![
        format!("{e} (epoch {} in mr)", input.e),
        texts::MAIN_WALLET.to_owned(),
    ];
    let Some(r) = reading else {
        s.subtitle = subtitle.join(" · ");
        return s;
    };
    let c = classes(&r);
    let wait = r.wait_words.clone().unwrap_or_default();
    match c.subtitle {
        Subtitle::WaitDated => subtitle.push(texts::kind_wait_dated(&wait)),
        Subtitle::Wait => subtitle.push(texts::kind_wait(&wait)),
        Subtitle::Date => subtitle.push(texts::KIND_DATE.to_owned()),
        Subtitle::Floor => subtitle.push(texts::kind_floor(&wait)),
        Subtitle::Neither => {}
    }
    s.subtitle = subtitle.join(" · ");

    let blocks = input.blocks;
    let last = !matches!(input.d, FirstEpoch::None);
    // A calendar date is reached when the epoch is open while every `from height` lock is ahead.
    let height_reached = r
        .epoch_date
        .is_some_and(|h| u64::try_from(h).is_ok_and(|h| h <= blocks));
    let calendar_reached = input.kind == Some(Kind::Open)
        && !r.parts.iter().any(|p| {
            p.locks.iter().any(
            |l| matches!(l, Lock::FromHeight(h) if u64::try_from(*h).is_ok_and(|h| h <= blocks)),
        )
        });
    let floor_ahead = matches!(&r.floor, Floor::Calendar(_)) && !calendar_reached;
    let confirmed: Vec<u64> = input
        .coins
        .iter()
        .filter(|c| c.confirmations >= 1)
        .map(|c| c.confirmations)
        .collect();
    let oldest = confirmed.iter().copied().max();
    // A reached calendar date no longer holds a coin: the ordinary opening (SP-2) shows.
    let wallet_open = r.coin_open_height_reached(
        oldest.map_or(blocks.saturating_add(1), |c| {
            blocks.saturating_sub(c).saturating_add(1)
        }),
        calendar_reached,
    );

    // Item 2: one note.
    let h_block = |h: i64| format::block(h);
    s.note = if r.floor != Floor::None {
        None
    } else {
        match (input.kind, &c.dates) {
            (Some(Kind::Open), Dates::Epoch(h)) => {
                Some(open_note(texts::open_epoch(&e, &h_block(*h), last)))
            }
            (Some(Kind::Open), Dates::Calendar(d)) => {
                Some(open_note(texts::open_calendar(&e, d, last)))
            }
            (Some(Kind::Open), Dates::Both(h, d)) => Some(open_note(if height_reached {
                texts::open_both(&e, &h_block(*h), d, last)
            } else {
                texts::open_calendar(&e, d, last)
            })),
            (Some(Kind::InsideLead), Dates::Epoch(h)) => {
                let days = u64::try_from(*h)
                    .ok()
                    .and_then(|_| days_to_date(*h, blocks));
                days.map(|days| lead_note(texts::lead_epoch(&e, &when(*h as u64), &days, last)))
            }
            (Some(Kind::InsideLead), Dates::Calendar(d)) => {
                Some(lead_note(texts::lead_calendar(&e, d, last)))
            }
            (Some(Kind::InsideLead), Dates::Both(h, d)) => {
                Some(lead_note(texts::lead_both(&e, &when(*h as u64), d, last)))
            }
            (Some(Kind::TakesDeposits | Kind::Later), _) if r.is_wait => {
                let due = oldest.is_some() && wallet_open.is_some_and(|o| o <= blocks);
                due.then(|| Note {
                    heading: None,
                    body: if input.move_target {
                        texts::DUE_MOVE
                    } else {
                        texts::DUE_REFRESH
                    }
                    .to_owned(),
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
        let h = oldest.map_or(blocks + 1, |c| blocks.saturating_sub(c) + 1);
        if let (Floor::Calendar(d), true, Some(n)) = (&r.floor, floor_ahead, r.wait_blocks) {
            s.card.push(texts::card_calendar_floor(&when(h + n), d));
        } else if let Some(open) = wallet_open {
            s.card.push(texts::card_wait(&when(open)));
            if let (Some(d), false) = (&r.calendar_date, calendar_reached) {
                s.card.push(texts::card_wait_calendar(&e, d));
            }
        }
    } else {
        match &c.dates {
            Dates::Epoch(h) => s.card.push(texts::card_date(&when(*h as u64))),
            Dates::Calendar(d) => s.card.push(texts::card_date_calendar(d)),
            Dates::Both(h, d) => s.card.push(texts::card_date_both(&when(*h as u64), d)),
            Dates::None => {}
        }
    }

    // Item 5: the deposits.
    if r.is_wait {
        match (&r.floor, floor_ahead) {
            (Floor::Calendar(d), true) => s.deposits.push(texts::deposits_calendar_floor(&wait, d)),
            _ => match wallet_open_height(&r, blocks, None) {
                Some(open) if r.ordered => s.deposits.push(texts::deposits_ordered(&when(open))),
                _ => {
                    s.deposits.push(texts::lead_deposits(&wait));
                    if let Some(h) = r.epoch_date {
                        s.deposits.push(texts::deposits_epoch_date(&when(h as u64)));
                    }
                    if let Some(d) = &r.calendar_date {
                        s.deposits.push(texts::deposits_calendar_date(d));
                    }
                }
            },
        }
        let mut coins: Vec<Coin> = input.coins.to_vec();
        coins.sort_by_key(|c| c.confirmations);
        for coin in coins {
            let amount = sbtc(coin.sats);
            let row = if floor_ahead {
                amount
            } else if coin.confirmations == 0 {
                texts::row_unconfirmed(&amount)
            } else {
                let h = blocks.saturating_sub(coin.confirmations) + 1;
                match r.coin_open_height_reached(h, calendar_reached) {
                    Some(open) => texts::row_confirmed(&amount, &when(open)),
                    None => amount,
                }
            };
            s.rows.push(row);
        }
    }
    s
}

fn open_note(body: String) -> Note {
    Note {
        heading: Some(texts::OPEN_HEADING.to_owned()),
        body,
        solid: true,
    }
}

fn lead_note(body: String) -> Note {
    Note {
        heading: None,
        body,
        solid: false,
    }
}
