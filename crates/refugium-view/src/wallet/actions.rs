//! The wallet screen's actions card (SP-8 "Action lines and states", B3b): the four buttons, each
//! on or off with its line or reason; the suggested wallet shortcut. Display only.

use super::label::Reading;
use super::texts;
use crate::action::{ActionKind, target_epoch};
use crate::balance::FirstEpoch;
use crate::dashboard::format::epoch_title;
use crate::epoch::Kind;

/// What the actions card is drawn from.
#[derive(Clone, Debug)]
pub struct ActionsInput<'a> {
    /// For a locked wallet, whether a payment is available, or the reason it is off.
    pub locked_send: Option<Result<(), String>>,
    /// No deposit can ever become spendable according to this wallet's paths.
    pub never_opens: bool,
    /// `<R>`.
    pub refuge: &'a str,
    /// Epoch e of the wallet.
    pub e: u64,
    /// `None` while a read with amounts exists; else the panel's text (SP-6).
    pub no_read: Option<&'a str>,
    /// The wallet's label read, when it reads.
    pub reading: Option<&'a Reading>,
    /// The wallet's receive descriptor (`wsh(` or `tr(`).
    pub descriptor: &'a str,
    /// Whether the wallet has one or more confirmed counted outputs.
    pub confirmed_coins: bool,
    /// d(k).
    pub d: &'a FirstEpoch,
    /// True when an independent heir path is already open for new coins.
    pub independent_path_open: bool,
    /// The epoch's kind; `None` when d(k) is refused.
    pub kind: Option<Kind>,
    /// Watched deposit epoch within the recovery horizon.
    pub suggested: Option<u64>,
    /// Whether this wallet is a receive choice.
    pub receive_listed: bool,
    /// Classification specifically for Receive.
    pub receive_kind: Option<Kind>,
    /// Explicit consent for this wallet and its current kind.
    pub receive_ack: bool,
    /// The last read found a deadline requiring fresh consent.
    pub needs_tick_read: bool,
    /// Whether the kept export lists wallet (k, t), t Move forward's target (SP-11).
    pub target_listed: bool,
    /// Whether t lies within what mr hands out but the kept export does not list it yet (W-A2-3).
    pub target_pending: bool,
    /// The built no-any-time text (Q-13).
    pub no_any_time_text: &'a str,
}

/// One button of the card.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Control {
    /// The button's label.
    pub label: String,
    /// On, or off (drawn at 0.5).
    pub enabled: bool,
    /// Its line when on, its reason when off (beside it); empty for Receive and Send when on.
    pub line: String,
    /// T-WS-17 opens the suggested wallet, when watched.
    pub open_epoch: Option<(String, u64)>,
    /// T-RS-09 for a wallet later than the suggestion.
    pub note: Option<String>,
}

/// The card.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Actions {
    /// Receive, Send, Refresh the wait, Move forward, in this order; a date wallet lists Move forward
    /// before Refresh the wait (G2-W3).
    pub controls: Vec<Control>,
    /// T-WS-15.
    pub foot: String,
    /// mr's panel shows once, under the buttons, above the foot (d(k) refused).
    pub panel: bool,
}

/// The four buttons of wallet (k, e).
pub fn actions(input: &ActionsInput<'_>) -> Actions {
    let e = epoch_title(input.e);
    let gloss = |n: u64| refugium_words::wallet::epoch_in_mr_2(epoch_title(n), n);
    let refused = matches!(input.d, FirstEpoch::Refused(_));
    let wait = input.reading.is_some_and(|r| r.is_wait);
    let dated = input
        .reading
        .is_some_and(|r| r.epoch_date.is_some() || r.calendar_date.is_some());
    // Send's own conditions: coins, `wsh(`, an any-time part.
    let any_time = input
        .reading
        .is_some_and(|r| r.parts.iter().any(|p| p.text.ends_with(" any time")));
    let send_off: Option<String> = if !input.confirmed_coins {
        Some(texts::NO_CONFIRMED_COINS.to_owned())
    } else if let Some(status) = &input.locked_send {
        status.as_ref().err().cloned()
    } else if !any_time {
        Some(input.no_any_time_text.to_owned())
    } else {
        None
    };
    let d_epoch = match input.d {
        FirstEpoch::Epoch(d) => Some(*d),
        _ => None,
    };
    let none_text = texts::none_receivable(input.refuge);
    let off = |label: &str, reason: String| Control {
        label: label.to_owned(),
        enabled: false,
        line: reason,
        ..Control::default()
    };
    let on = |label: &str, line: String| Control {
        label: label.to_owned(),
        enabled: true,
        line,
        ..Control::default()
    };
    let panel_text = input.no_read.map(str::to_owned);
    let unknown = texts::d_unknown(input.refuge);

    // Receive.
    let mut receive = if let Some(t) = &panel_text {
        off("Receive", t.clone())
    } else if refused {
        off("Receive", unknown.clone())
    } else if input.never_opens {
        off("Receive", texts::LW_11.into())
    } else if !input.receive_listed {
        off("Receive", refugium_words::wallet::too_far_ahead(&e))
    } else if input.receive_kind.is_none() {
        off("Receive", unknown.clone())
    } else if input
        .receive_kind
        .is_some_and(crate::balance::choice::needs_tick)
        && !input.receive_ack
    {
        off(
            "Receive",
            if input.needs_tick_read {
                refugium_words::wallet::receive_kind_changed(&e)
            } else {
                refugium_words::wallet::RECEIVE_NEEDS_TICK.into()
            },
        )
    } else {
        on("Receive", String::new())
    };
    if let Some(d) = input.suggested.filter(|d| *d != input.e) {
        let title = epoch_title(d);
        receive.open_epoch = Some((texts::open_deposit_epoch(&title), d));
        if input.receive_kind == Some(Kind::Later) {
            receive.note = Some(refugium_words::wallet::later_than_suggested(&e, title));
        }
    }

    // Send.
    let send = match (&panel_text, &send_off) {
        (Some(t), _) => off("Send", t.clone()),
        (None, Some(r)) => off("Send", r.clone()),
        (None, None) => on("Send", String::new()),
    };

    // Move forward.
    let move_forward = if let Some(t) = &panel_text {
        off(refugium_words::wallet::MOVE_FORWARD_2, t.clone())
    } else if refused {
        off(refugium_words::wallet::MOVE_FORWARD_3, unknown.clone())
    } else if input.locked_send.is_some() {
        off(
            refugium_words::wallet::MOVE_FORWARD_3,
            if input.confirmed_coins {
                texts::LW_03
            } else {
                texts::NO_CONFIRMED_COINS
            }
            .into(),
        )
    } else if d_epoch.is_none() {
        off(refugium_words::wallet::MOVE_FORWARD_4, none_text.clone())
    } else if let Some(r) = &send_off {
        off(refugium_words::wallet::MOVE_FORWARD_5, r.clone())
    } else if !input.target_listed {
        // No target: T-AC-43 when the label has a `from ` lock (an epoch axis), else T-AC-08.
        let from_lock = input.reading.is_some_and(|r| {
            r.parts.iter().any(|p| {
                p.locks.iter().any(|l| {
                    matches!(
                        l,
                        super::label::Lock::FromHeight(_)
                            | super::label::Lock::FromDate(_)
                            | super::label::Lock::FromNever
                    )
                })
            })
        });
        if from_lock {
            let t = target_epoch(ActionKind::Move, input.e, input.d).unwrap_or(input.e + 1);
            if input.target_pending {
                // T-AC-44 (W-A2-3): mr hands the epoch out now; the kept watch list predates it.
                off(
                    refugium_words::wallet::MOVE_FORWARD_6,
                    refugium_words::wallet::is_within_an_heirs_default_recovery(gloss(t)),
                )
            } else {
                off(
                    refugium_words::wallet::MOVE_FORWARD_7,
                    refugium_words::wallet::lies_beyond_what_an_heirs_default(gloss(t)),
                )
            }
        } else {
            off(
                refugium_words::wallet::MOVE_FORWARD_8,
                refugium_words::wallet::has_one_epoch_only_so_there(input.refuge),
            )
        }
    } else {
        let d = d_epoch.unwrap_or(0);
        if input.e < d {
            on(
                refugium_words::wallet::MOVE_FORWARD_9,
                refugium_words::wallet::your_coins_go_to_the_wallet(gloss(d)),
            )
        } else {
            on(
                refugium_words::wallet::MOVE_FORWARD_10,
                refugium_words::wallet::your_coins_go_to_the_next(gloss(input.e + 1)),
            )
        }
    };
    // Refresh the wait.
    let refresh = if let Some(t) = &panel_text {
        off("Refresh the wait", t.clone())
    } else if refused {
        off("Refresh the wait", unknown.clone())
    } else if input.locked_send.is_some() {
        off(
            "Refresh the wait",
            if input.confirmed_coins {
                texts::LW_03
            } else {
                texts::NO_CONFIRMED_COINS
            }
            .into(),
        )
    } else if let Some(r) = &send_off {
        off("Refresh the wait", r.clone())
    } else if !wait {
        let r = if dated {
            let mut r = refugium_words::wallet::opens_by_date_so_there_is(input.refuge);
            if move_forward.enabled {
                r.push_str(refugium_words::wallet::MOVE_FORWARD_MOVES_THESE_COINS_TO);
            }
            r
        } else {
            refugium_words::wallet::has_no_wait_to_start_again(input.refuge)
        };
        off("Refresh the wait", r)
    } else {
        let mut line = refugium_words::wallet::your_coins_stay_in_and_each(&e);
        if input.kind == Some(Kind::Open) && input.independent_path_open {
            line.push_str(&refugium_words::wallet::stays_open_to_your_heirs(&e));
        }
        on("Refresh the wait", line)
    };

    // G2-W3 (canvas C3b, board D4): a date wallet lists Move forward first; the wait wallet keeps
    // Refresh the wait first (board D3). The card's own order is the Vec's.
    let date_wallet = input.reading.is_some_and(|r| !r.is_wait);
    let controls = if date_wallet {
        vec![receive, send, move_forward, refresh]
    } else {
        vec![receive, send, refresh, move_forward]
    };
    Actions {
        controls,
        foot: texts::ACTIONS_FOOT.to_owned(),
        panel: refused,
    }
}
