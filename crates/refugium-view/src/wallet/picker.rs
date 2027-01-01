//! The Receive picker (SP-9, C1): watched wallets grouped by refuge.
//! Pure over text and numbers.

use super::label::{Dates, Floor, Passed, classes, read_label, wallet_open_height};
use super::texts;
use super::who::{Others, named, others};
use super::{WalletInput, wallet_descriptor, wallet_screen};
use crate::balance::{
    FirstEpoch,
    choice::{choosable, needs_tick, receive_kind, suggested},
};
use crate::dashboard::format::{self, Dating, Tip, epoch_title};
use crate::epoch::{EpochValues, Kind};
use mr_codec::api::WatchDescriptor;
use refugium_words::wallet as words;

/// One watched wallet and the tip used to explain its deadlines.
#[derive(Clone, Debug)]
pub struct ChoiceInput<'a> {
    /// Receive descriptor belonging to this epoch and label.
    pub descriptor: &'a str,
    /// Refuge index.
    pub k: usize,
    /// Display name without an epoch.
    pub refuge: &'a str,
    /// Chosen epoch.
    pub e: u64,
    /// Receive classification at this tip.
    pub kind: Kind,
    /// Whether this is the watched deposit epoch.
    pub suggested: bool,
    /// Slot-zero receive descriptor label.
    pub label: &'a str,
    /// Whether the label identifies the roles.
    pub roles_known: bool,
    /// Tip height.
    pub blocks: u64,
    /// Median block time of the same read.
    pub mediantime: u64,
    /// Whether the calendar deadline has passed.
    pub date_passed: bool,
}

/// Toggle and explanation rows never identify an address.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PickerRowKind {
    #[default]
    /// The watched deposit wallet.
    Suggested,
    /// No watched suggestion.
    NoneSuggested,
    /// The deposit query was refused.
    Unknown,
    /// Expand or collapse one refuge.
    Toggle,
    /// Another eligible wallet.
    Other,
}

/// One row of the picker.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PickerRow {
    /// Meaning of a press.
    pub kind: PickerRowKind,
    /// Wallet name and epoch for a wallet row.
    pub heading: String,
    /// Suggested marker, otherwise empty.
    pub tag: String,
    /// Refuge k.
    pub k: usize,
    /// `<R>`.
    pub refuge: String,
    /// Wallet epoch, meaningful for Suggested and Other only.
    pub e: u64,
    /// Visible sentence with short dates.
    pub text: String,
    /// Accessible heading and sentence with full dates.
    pub label: String,
    /// The hover text: the sentence with mr's full date form; empty when it reads as `text` does.
    pub hover: String,
    /// The refuge's kind for the glyph beside its name: `Some(true)` a wait refuge (the stopwatch),
    /// `Some(false)` a date refuge (the calendar), `None` when the label was not read.
    pub wait: Option<bool>,
    /// Whether this row can be pressed.
    pub enabled: bool,
}

/// The picker.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Picker {
    /// T-RS-01.
    pub title: String,
    /// T-RS-02.
    pub lead: String,
    /// Groups in the grid's row order.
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
        /// The chosen epoch.
        e: u64,
        /// `<R>`.
        refuge: String,
    },
}

/// T-RS-01.
pub const TITLE: &str = refugium_words::wallet::RECEIVE_INTO_WHICH_WALLET;
/// T-RS-02.
pub const LEAD: &str = refugium_words::wallet::RECEIVE_CHOICE_LEAD;
/// The picker's Cancel button.
pub const CANCEL: &str = refugium_words::wallet::CANCEL_3;

/// Build rows from the same export used to resolve the selected wallet.
pub fn entry(
    names: &[(usize, &str)],
    descs: &[WatchDescriptor],
    v: &EpochValues,
    roles_known: bool,
    expanded: &[usize],
) -> ReceiveEntry {
    use PickerRowKind as Row;
    let mut rows = Vec::new();
    for &(k, refuge) in names {
        let line = |kind, text: String| PickerRow {
            k,
            refuge: refuge.to_owned(),
            kind,
            enabled: kind == Row::Toggle,
            label: text.clone(),
            text,
            ..Default::default()
        };
        let Some(d) = v.d.get(k) else { continue };
        if matches!(d, FirstEpoch::Refused(_)) {
            rows.push(line(Row::Unknown, texts::d_unknown(refuge)));
            continue;
        }
        let listed = choosable(descs, v, k);
        let best = suggested(&listed, d);
        let wallet = |e| {
            let desc = wallet_descriptor(descs, k, e)?;
            let kind = receive_kind(e, d, v.o.get(k)?)?;
            Some(picker_row(&ChoiceInput {
                descriptor: &desc.descriptor,
                k,
                refuge,
                e,
                kind,
                suggested: best == Some(e),
                label: &desc.label,
                roles_known,
                blocks: v.blocks,
                mediantime: v.mediantime,
                date_passed: v.date_passed(k, e),
            }))
        };
        if let Some(row) = best.and_then(wallet) {
            if row.enabled && names.len() == 1 && listed.len() == 1 {
                return ReceiveEntry::Open {
                    k,
                    e: row.e,
                    refuge: row.refuge,
                };
            }
            rows.push(row);
        } else {
            rows.push(match d {
                FirstEpoch::Epoch(e) => line(
                    Row::NoneSuggested,
                    words::suggested_not_watched(epoch_title(*e)),
                ),
                _ => line(Row::NoneSuggested, words::none_suggested(refuge)),
            });
        }
        if names.len() > 1 && listed.iter().any(|e| Some(*e) != best) {
            let show = expanded.contains(&k);
            rows.push(line(
                Row::Toggle,
                if show {
                    words::hide_other_wallets(refuge)
                } else {
                    words::other_wallets(refuge)
                },
            ));
            if !show {
                continue;
            }
        }
        rows.extend(
            listed
                .into_iter()
                .filter(|e| Some(*e) != best)
                .filter_map(wallet),
        );
    }
    ReceiveEntry::Pick(Picker {
        title: TITLE.into(),
        lead: LEAD.into(),
        rows,
        cancel: CANCEL.into(),
    })
}

/// A visible heading never replaces the bare refuge name used for navigation.
pub fn picker_row(i: &ChoiceInput<'_>) -> PickerRow {
    let tip = Tip {
        height: i64::try_from(i.blocks).unwrap_or(i64::MAX),
        time: i64::try_from(i.mediantime).unwrap_or(i64::MAX),
    };
    let (text, full, enabled) =
        if let Some(locked) = super::locked::Locked::read(i.descriptor, i.label) {
            let t = locked.deposit(tip, true);
            let on = locked.opens(super::locked::CoinAt::New, tip) != super::locked::Opens::Never;
            (t.clone(), t, on)
        } else {
            (
                choice_text(i, &|h| format::when_about(h, Dating::Live(tip))),
                choice_text(i, &|h| format::when(h, Dating::Live(tip))),
                true,
            )
        };
    let suggested = i.suggested && enabled;
    let heading = crate::balance::wallet_name(i.refuge, i.e);
    let tag = if suggested { words::SUGGESTED } else { "" };
    let mut label = heading.clone();
    if suggested {
        label.push_str(", ");
        label.push_str(&tag.to_lowercase());
    }
    if !full.is_empty() {
        label.push_str(": ");
        label.push_str(&full);
    }
    PickerRow {
        k: i.k,
        refuge: i.refuge.to_owned(),
        e: i.e,
        kind: if suggested {
            PickerRowKind::Suggested
        } else {
            PickerRowKind::Other
        },
        tag: tag.into(),
        heading,
        label,
        hover: if full != text { full } else { String::new() },
        text,
        wait: read_label(i.label).map(|r| r.is_wait),
        enabled,
    }
}

/// Use the wallet's own deadline note, including its distinction between a passed
/// anchor and a calendar date that has yet to come.
pub fn choice_text(i: &ChoiceInput<'_>, when: &dyn Fn(i64) -> String) -> String {
    if let Some(locked) = super::locked::Locked::read(i.descriptor, i.label) {
        return locked.deposit(
            Tip {
                height: i.blocks as i64,
                time: i.mediantime as i64,
            },
            false,
        );
    }
    let e = epoch_title(i.e);
    let head = words::deposits_go_to(&e);
    let plain = || {
        if i.suggested {
            format!("{head}.")
        } else if needs_tick(i.kind) {
            words::not_named_for_deposits(&e)
        } else {
            String::new()
        }
    };
    let Some(r) = read_label(i.label) else {
        return plain();
    };
    let dates = classes(&r).dates;
    let mut prefix = String::new();
    if needs_tick(i.kind) {
        let screen = wallet_screen(&WalletInput {
            descriptor: i.descriptor,
            refuge: i.refuge,
            e: i.e,
            label: i.label,
            roles_known: i.roles_known,
            coins: &[],
            blocks: i.blocks,
            mediantime: i.mediantime,
            kind: Some(i.kind),
            d: &FirstEpoch::None,
            move_target: false,
            date_passed: i.date_passed,
        });
        if let Some(note) = screen.note {
            let reached = r
                .epoch_date
                .is_some_and(|h| i128::from(h) <= i128::from(i.blocks));
            // The label's own date decides, as in `wallet_screen`: the deadline that opened the epoch
            // can be the floor of another heir's wait.
            let passed = r
                .passed(i.kind == Kind::Open && i.date_passed, i.mediantime)
                .at_tip(i.blocks, i.mediantime);
            let opened = reached || r.calendar_date.as_deref().is_some_and(|d| passed.date(d));
            if !r.is_wait || (i.kind == Kind::Open && opened) {
                return note.body;
            }
            prefix = note.body;
        }
    }
    if !r.one_deposit_sentence(i.blocks) {
        let paths = r.spending_conditions();
        return if !prefix.is_empty() {
            format!("{prefix} {paths}")
        } else if i.suggested {
            format!("{head}. {paths}")
        } else {
            paths
        };
    }
    if !r.is_wait {
        return match (&dates, i.suggested) {
            (Dates::Epoch(h), true) => words::which_opens_to_your_heirs_at(when(*h), &head),
            (Dates::Calendar(d), true) => words::which_opens_to_your_heirs_on(&head, d),
            (Dates::Both(h, d), true) => words::which_opens_to_your_heirs_at_2(when(*h), &head, d),
            (Dates::Epoch(h), false) => words::opens_to_your_heirs_at_plain(&e, when(*h)),
            (Dates::Calendar(d), false) => words::opens_to_your_heirs_on_plain(&e, d),
            (Dates::Both(h, d), false) => {
                words::opens_to_your_heirs_at_or_on_plain(&e, when(*h), d)
            }
            (Dates::None, _) => plain(),
        };
    }
    let Some(wait) = r.wait_words.as_deref() else {
        return if prefix.is_empty() { plain() } else { prefix };
    };
    let extra =
        matches!(r.floor, Floor::Calendar(_)) || (!r.ordered && matches!(dates, Dates::Epoch(_)));
    let at = wallet_open_height(&r, i.blocks, None)
        .and_then(|h| i64::try_from(h).ok())
        .map(when);
    let combined = match (&r.floor, &dates, at) {
        (Floor::Calendar(d), _, _) => words::each_deposit_opens_to_your_heirs(&head, wait, d),
        (_, Dates::Both(h, d), _) => {
            words::each_deposit_opens_to_your_heirs_2(when(*h), &head, wait, d)
        }
        (_, _, Some(t)) if r.ordered => words::a_deposit_confirmed_in_the_next(t, &head),
        (_, Dates::Calendar(d), _) => words::each_deposit_opens_to_your_heirs_3(&head, wait, d),
        _ => words::each_deposit_opens_to_your_heirs_4(&head, wait),
    };
    let who = others(i.label, i.roles_known);
    let name = |s: String, f: &dyn Fn(&Others) -> String| match &who {
        Some(o) => named(&s, &f(o)),
        None => s,
    };
    let wait_text = if i.suggested {
        combined
    } else {
        combined
            .strip_prefix(&format!("{head}. "))
            .unwrap_or(&combined)
            .to_owned()
    };
    let mut text = name(wait_text, &|o| match r.floor {
        _ if extra => o.wait(),
        Floor::Height(_) => o.first(i.blocks.saturating_add(1), Passed::default()),
        _ => o.later(),
    });
    if !prefix.is_empty() {
        return format!("{prefix} {text}");
    }
    if extra {
        if let Dates::Epoch(h) | Dates::Both(h, _) = &dates {
            text.push(' ');
            text.push_str(&name(
                texts::deposits_epoch_date(&when(*h)),
                &Others::height,
            ));
        }
        if let Dates::Calendar(d) | Dates::Both(_, d) = &dates {
            text.push(' ');
            text.push_str(&name(texts::deposits_calendar_date(d), &|o| o.calendar(d)));
        }
    }
    text
}
