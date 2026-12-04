//! The wallet screen's actions card (SP-8 "Action lines and states", B3b): the four buttons, each
//! on or off with its line or reason; the extra button of Receive's T-WS-16. Display only.

use super::label::Reading;
use super::texts;
use crate::action::{ActionKind, target_epoch};
use crate::balance::FirstEpoch;
use crate::dashboard::format::epoch_title;
use crate::epoch::Kind;

/// What the actions card is drawn from.
#[derive(Clone, Debug)]
pub struct ActionsInput<'a> {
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
    /// Whether the kept export lists wallet (k, t), t Move forward's target (SP-11).
    pub target_listed: bool,
    /// Whether t lies within what mr hands out but the kept export does not list it yet (W-A2-3).
    pub target_pending: bool,
    /// The built taproot text (Q-12).
    pub taproot_text: &'a str,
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
    /// Receive's T-WS-16 button T-WS-17: the deposit epoch it opens.
    pub open_epoch: Option<(String, u64)>,
    /// T-WS-18, under T-WS-16.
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
    let gloss = |n: u64| format!("{} (epoch {n} in mr)", epoch_title(n));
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
    } else if input.descriptor.starts_with("tr(") {
        Some(input.taproot_text.to_owned())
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
    } else if d_epoch.is_none() {
        off("Receive", none_text.clone())
    } else if d_epoch != Some(input.e) {
        let d = d_epoch.unwrap_or(0);
        let mut c = off(
            "Receive",
            texts::not_deposit_epoch(input.refuge, &epoch_title(d)),
        );
        c.open_epoch = Some((texts::open_deposit_epoch(&epoch_title(d)), d));
        c.note = Some(texts::ONE_EPOCH_AT_A_TIME.to_owned());
        c
    } else {
        on("Receive", String::new())
    };
    receive.label = "Receive".to_owned();

    // Send.
    let send = match (&panel_text, &send_off) {
        (Some(t), _) => off("Send", t.clone()),
        (None, Some(r)) => off("Send", r.clone()),
        (None, None) => on("Send", String::new()),
    };

    // Move forward.
    let move_forward = if let Some(t) = &panel_text {
        off("Move forward", t.clone())
    } else if refused {
        off("Move forward", unknown.clone())
    } else if d_epoch.is_none() {
        off("Move forward", none_text.clone())
    } else if let Some(r) = &send_off {
        off("Move forward", r.clone())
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
                    "Move forward",
                    format!(
                        "{} is within an heir's default recovery scan now, but the watch list kept so far does not hold it. Run Check again, then Watch this Refugium, and Move forward turns on.",
                        gloss(t)
                    ),
                )
            } else {
                off(
                    "Move forward",
                    format!(
                        "{} lies beyond what an heir's default recovery scan finds today, so these coins cannot move there yet.",
                        gloss(t)
                    ),
                )
            }
        } else {
            off(
                "Move forward",
                format!(
                    "{} has one epoch only, so there is no later date to move to.",
                    input.refuge
                ),
            )
        }
    } else {
        let d = d_epoch.unwrap_or(0);
        if input.e < d {
            on(
                "Move forward",
                format!(
                    "Your coins go to {}, the wallet that takes deposits now, with a later date.",
                    gloss(d)
                ),
            )
        } else {
            on(
                "Move forward",
                format!(
                    "Your coins go to {}, the next epoch, with a later date.",
                    gloss(input.e + 1)
                ),
            )
        }
    };
    // Refresh the wait.
    let refresh = if let Some(t) = &panel_text {
        off("Refresh the wait", t.clone())
    } else if refused {
        off("Refresh the wait", unknown.clone())
    } else if let Some(r) = &send_off {
        off("Refresh the wait", r.clone())
    } else if !wait {
        let r = if dated {
            let mut r = format!(
                "{} opens by date, so there is no wait to start again.",
                input.refuge
            );
            if move_forward.enabled {
                r.push_str(" Move forward moves these coins to a later date.");
            }
            r
        } else {
            format!("{} has no wait to start again.", input.refuge)
        };
        off("Refresh the wait", r)
    } else {
        let mut line = format!(
            "Your coins stay in {e}, and each coin's wait starts again when the refresh confirms."
        );
        if input.kind == Some(Kind::Open) && input.independent_path_open {
            line.push_str(&format!(" {e} stays open to your heirs."));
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
