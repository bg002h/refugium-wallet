//! The Receive picker (SP-9, C1): one row per refuge naming the epoch that takes deposits.
//! Pure over text and numbers.

use super::label::{Dates, Floor, Passed, classes, read_label, wallet_open_height};
use super::texts;
use super::who::{Others, named, others};
use crate::balance::FirstEpoch;
use crate::dashboard::format::{self, Dating, Tip, epoch_title};

/// What one picker row is drawn from.
#[derive(Clone, Debug)]
pub struct PickerRowInput<'a> {
    /// Refuge k.
    pub k: usize,
    /// `<R>`.
    pub refuge: &'a str,
    /// d(k) of the latest read.
    pub d: &'a FirstEpoch,
    /// The receive label of wallet (k, d(k)); `None` when the kept export lacks it.
    pub label: Option<&'a str>,
    /// Whether the card's roles are known (the plain line's words).
    pub roles_known: bool,
    /// The latest read's tip.
    pub blocks: u64,
    /// The latest read's median time.
    pub mediantime: u64,
}

/// One row of the picker.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PickerRow {
    /// Refuge k.
    pub k: usize,
    /// `<R>`.
    pub refuge: String,
    /// d(k) (0 on a greyed row).
    pub e: u64,
    /// The row's visible sentence, below the refuge's name (C3b, boards win): `Deposits go to <E>, ...`, its
    /// dates in the short form of a small cell (H1: `block H, about Mon YYYY`). A greyed row's text is its
    /// whole sentence (T-SD-10, T-WS-19) and has no heading.
    pub text: String,
    /// The row's accessible label: the whole sentence with the refuge's name, `<R>: deposits go to <E>, ...`,
    /// in mr's full date form.
    pub label: String,
    /// The hover text: the sentence with mr's full date form; empty when it reads as `text` does.
    pub hover: String,
    /// The refuge's kind for the glyph beside its name: `Some(true)` a wait refuge (the stopwatch),
    /// `Some(false)` a date refuge (the calendar), `None` when the label was not read.
    pub wait: Option<bool>,
    /// Whether choosing it opens wallet (k, d(k)).
    pub enabled: bool,
}

/// The picker.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Picker {
    /// T-RC-01.
    pub title: String,
    /// T-RC-02.
    pub lead: String,
    /// One row per refuge in the grid's row order.
    pub rows: Vec<PickerRow>,
    /// The Cancel button's label.
    pub cancel: String,
}

/// What the header's Receive does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReceiveEntry {
    /// Disabled, with the panel's text.
    Off(String),
    /// Opens the picker.
    Pick(Picker),
    /// Opens wallet (k, e) of `refuge` with Receive pressed.
    Open {
        /// Refuge k.
        k: usize,
        /// d(k).
        e: u64,
        /// `<R>`.
        refuge: String,
    },
}

/// T-RC-01.
pub const TITLE: &str = refugium_words::wallet::RECEIVE_INTO_WHICH_REFUGE;
/// T-RC-02.
pub const LEAD: &str = refugium_words::wallet::REFUGIUM_GIVES_YOU_THE_NEXT_ADDRESS;
/// The picker's Cancel button.
pub const CANCEL: &str = refugium_words::wallet::CANCEL_3;

/// One row of the picker for refuge `input.k` (SP-9): the row's text by the wallet's kind.
/// Decisions the spec leaves open: a refuge whose wallet (k, d(k)) the kept export lacks reads
/// T-RC-06; a wait wallet whose wait has no words (none read) reads T-RC-06; a wait wallet with a
/// date but no open height (a seconds wait) reads T-RC-05.
pub fn picker_row(input: &PickerRowInput<'_>) -> PickerRow {
    let mut row = PickerRow {
        k: input.k,
        refuge: input.refuge.to_owned(),
        ..PickerRow::default()
    };
    let e = match input.d {
        FirstEpoch::None => {
            row.text = texts::none_receivable(input.refuge);
            row.label = row.text.clone();
            return row;
        }
        FirstEpoch::Refused(_) => {
            row.text = texts::d_unknown(input.refuge);
            row.label = row.text.clone();
            return row;
        }
        FirstEpoch::Epoch(e) => *e,
    };
    row.e = e;
    row.enabled = true;
    let tip = Tip {
        height: i64::try_from(input.blocks).unwrap_or(i64::MAX),
        time: i64::try_from(input.mediantime).unwrap_or(i64::MAX),
    };
    let full = |h: i64| format::when(h, Dating::Live(tip));
    let about = |h: i64| format::when_about(h, Dating::Live(tip));
    row.text = sentence(input, e, &about);
    let whole = sentence(input, e, &full);
    row.label = format!(
        "{}: {}",
        input.refuge,
        whole.replacen("Deposits", "deposits", 1)
    );
    if whole != row.text {
        row.hover = whole;
    }
    row.wait = input.label.and_then(read_label).map(|r| r.is_wait);
    row
}

/// The row's sentence, `Deposits go to <E>...`, with block heights written by `when`.
fn sentence(input: &PickerRowInput<'_>, e: u64, when: &dyn Fn(i64) -> String) -> String {
    let head = refugium_words::wallet::deposits_go_to(epoch_title(e));
    let Some(r) = input.label.and_then(read_label) else {
        return format!("{head}.");
    };
    let c = classes(&r);
    if !r.is_wait {
        match &c.dates {
            Dates::Epoch(h) => {
                refugium_words::wallet::which_opens_to_your_heirs_at(when(*h), &head)
            }
            Dates::Calendar(d) => refugium_words::wallet::which_opens_to_your_heirs_on(&head, d),
            Dates::Both(h, d) => {
                refugium_words::wallet::which_opens_to_your_heirs_at_2(when(*h), &head, d)
            }
            Dates::None => format!("{head}."),
        }
    } else if let Some(wait) = r.wait_words.as_deref() {
        let new_when = wallet_open_height(&r, input.blocks, None)
            .and_then(|h| i64::try_from(h).ok())
            .map(when);
        let combined = match (&r.floor, &c.dates) {
            (Floor::Calendar(d), dates) => {
                let mut text =
                    refugium_words::wallet::each_deposit_opens_to_your_heirs(&head, wait, d);
                // Another heir's own height or date, with no wait, can come before the floor.
                if let Dates::Epoch(h) | Dates::Both(h, _) = dates {
                    text.push(' ');
                    text.push_str(&texts::deposits_epoch_date(&when(*h)));
                }
                if let Dates::Calendar(d) | Dates::Both(_, d) = dates {
                    text.push(' ');
                    text.push_str(&texts::deposits_calendar_date(d));
                }
                text
            }
            (_, Dates::Both(h, d)) => {
                refugium_words::wallet::each_deposit_opens_to_your_heirs_2(when(*h), &head, wait, d)
            }
            _ if r.ordered && new_when.is_some() => {
                refugium_words::wallet::a_deposit_confirmed_in_the_next(
                    new_when.unwrap_or_default(),
                    &head,
                )
            }
            (_, Dates::Calendar(d)) => {
                refugium_words::wallet::each_deposit_opens_to_your_heirs_3(&head, wait, d)
            }
            _ => refugium_words::wallet::each_deposit_opens_to_your_heirs_4(&head, wait),
        };
        // Somebody else can spend now: the sentence names who has to wait.
        match others(input.label.unwrap_or_default(), input.roles_known) {
            Some(o) => named(&combined, &who_waits(&o, &r.floor, &c.dates, input.blocks)),
            None => combined,
        }
    } else {
        format!("{head}.")
    }
}

/// Whose wait a row's sentence is on: the floored wait's, or everyone's who has to wait when the
/// sentence gives a date too.
fn who_waits(o: &Others, floor: &Floor, dates: &Dates, blocks: u64) -> String {
    match floor {
        Floor::Calendar(_) if *dates == Dates::None => o.wait(),
        Floor::Height(_) => o.first(blocks + 1, Passed::default()),
        Floor::Calendar(_) | Floor::None => o.later(),
    }
}
