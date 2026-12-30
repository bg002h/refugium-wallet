//! SP-10's change fallback: the amber block Send shows when d(k) is none (T-SD-09 to T-SD-21,
//! the sentence T-AC-22 to T-AC-24, the tick boxes T-AC-28, T-AC-38 and T-AC-42). Pure.

use crate::dashboard::format::{self, Dating, Tip, epoch_title};
use crate::wallet::label::{Dates, Floor, Passed, classes, days_to_date, read_label};
use crate::wallet::{texts as wallet_texts, wallet_open_height};

/// T-SD-13: the field label.
pub const SENTENCE_LABEL: &str = refugium_words::send::TO_BUILD_WITH_THIS_CHANGE_TYPE;
/// T-AC-22: the sentence.
pub const SENTENCE: &str = refugium_words::send::I_KNOW_MY_HEIR_CAN_SPEND;
/// T-AC-23: under the field until it matches.
pub const HINT_NO_MATCH: &str = refugium_words::send::TYPE_THE_SENTENCE_ABOVE_LETTER_CASE;
/// T-AC-24: under the field once it matches.
pub const HINT_MATCH: &str = refugium_words::send::THE_SENTENCE_MATCHES;
/// T-SD-14: beside Build while off, open.
pub const REASON_SENTENCE: &str = refugium_words::send::BUILD_TURNS_ON_WHEN_THE_SENTENCE;
/// T-SD-15: beside Build while off, inside the lead.
pub const REASON_TICK: &str = refugium_words::send::BUILD_TURNS_ON_WHEN_THE_BOX;

/// Whether `text` matches the sentence T-AC-22: leading and trailing white space removed, every
/// run of white space inside made one space, equal ignoring letter case (Unicode lower case of
/// both).
pub fn sentence_matches(text: &str) -> bool {
    matches_sentence(text, SENTENCE)
}

pub(crate) fn matches_sentence(text: &str, expected: &str) -> bool {
    let words: Vec<&str> = text.split_whitespace().collect();
    words.join(" ").to_lowercase() == expected.to_lowercase()
}

/// The kind of epoch e when d(k) is none (SP-10): open, or inside the lead.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FallbackKind {
    /// o(k) is none, refused, or above e.
    Open,
    /// o(k) is at most e.
    InsideLead,
}

/// What the holder acknowledges before Build goes on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ack {
    /// Nothing (a floor wallet: T-SD-20 and T-SD-21 carry no sentence or tick).
    Nothing,
    /// The typed sentence T-AC-22.
    Sentence,
    /// One tick box with this label.
    Tick(String),
}

/// The block's texts: the heading T-SD-09, the body lines (T-SD-10, then the case's text), and
/// what is acknowledged.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FallbackText {
    /// T-SD-09.
    pub heading: String,
    /// T-SD-10, then T-SD-11, T-SD-12 or T-SD-16 to T-SD-21 (none when the label has no date).
    pub lines: Vec<String>,
    /// The acknowledgement.
    pub ack: Ack,
}

/// The block of refuge `refuge`'s wallet (k, `e`) with receive `label`, for `kind`, at the tip
/// (`blocks`, `mediantime`).
///
/// A label with no date to name (or an inside-the-lead date that is not above `blocks`, ruling
/// R2) has no body text beyond T-SD-10 and asks for the typed sentence, the stronger
/// acknowledgement, whichever the kind.
pub fn fallback_text(
    refuge: &str,
    e: u64,
    label: &str,
    kind: FallbackKind,
    blocks: u64,
    mediantime: u64,
) -> FallbackText {
    let e_title = epoch_title(e);
    let heading = refugium_words::send::no_epoch_of_takes_deposits_now(refuge, &e_title);
    let mut lines = vec![wallet_texts::none_receivable(refuge)];
    let sentence = |lines: Vec<String>| FallbackText {
        heading: heading.clone(),
        lines,
        ack: Ack::Sentence,
    };
    let Some(r) = read_label(label) else {
        return sentence(lines);
    };
    let tip = Tip {
        height: i64::try_from(blocks).unwrap_or(i64::MAX),
        time: i64::try_from(mediantime).unwrap_or(i64::MAX),
    };
    let when = |h: i64| format::when(h, Dating::Live(tip));
    let block = format::block;
    let open = kind == FallbackKind::Open;
    // Only a reached date says the epoch opened; its kind alone never does (an anchor-only axis
    // opens it first). A calendar date is judged by itself, its own day counted as reached: another
    // heir's block says nothing about it.
    let calendar_reached = open
        && r.calendar_date
            .as_ref()
            .is_some_and(|d| Passed::own_day(mediantime).date(d));
    let floor_ahead = matches!(&r.floor, Floor::Calendar(_)) && !calendar_reached;
    let dates = classes(&r).dates;
    // T-SD-20 and T-SD-21: a floor holds the change; nothing to acknowledge, unless another heir's
    // own date, with no wait, opens it: that date is named and acknowledged below.
    match &r.floor {
        Floor::Calendar(date) if floor_ahead && dates == Dates::None => {
            let wait = r.wait_words.clone().unwrap_or_default();
            lines.push(refugium_words::send::holds_this_payments_change_it_opens(
                &e_title, &wait, date,
            ));
            return FallbackText {
                heading,
                lines,
                ack: Ack::Nothing,
            };
        }
        // Another heir's own block, reached, opens the change at once: nothing holds it.
        Floor::Height(_) if r.ordered && !r.independent_path_open(blocks, mediantime) => {
            if let Some(h) = wallet_open_height(&r, blocks, None) {
                let h = i64::try_from(h).unwrap_or(i64::MAX);
                lines.push(
                    refugium_words::send::holds_this_payments_change_confirmed_in(
                        when(h),
                        &e_title,
                    ),
                );
                return FallbackText {
                    heading,
                    lines,
                    ack: Ack::Nothing,
                };
            }
        }
        _ => {}
    }
    // An heir's wait ends before the block or date of the others: that is not the change's first
    // opening, so every condition is given and the sentence is asked.
    if !r.independent_path_open(blocks, mediantime) && r.wait_ends_first(blocks, mediantime) {
        lines.push(r.spending_conditions());
        return sentence(lines);
    }
    let height_reached = |h: i64| u64::try_from(h).is_ok_and(|h| h <= blocks);
    // Open by an anchor-only axis, the label's date still ahead: the dated texts and tick below.
    let date_ahead = match &dates {
        Dates::Epoch(h) => !height_reached(*h),
        Dates::Calendar(_) => !calendar_reached,
        Dates::Both(h, _) => !height_reached(*h) && !calendar_reached,
        Dates::None => false,
    };
    if open && !date_ahead {
        match &dates {
            Dates::Epoch(h) if height_reached(*h) => {
                lines.push(refugium_words::send::opened_to_your_heirs_at_your(
                    block(*h),
                    &e_title,
                ));
            }
            Dates::Calendar(d) if calendar_reached => {
                lines.push(refugium_words::send::opened_to_your_heirs_on_your(
                    &e_title, d,
                ));
            }
            Dates::Both(h, d) if height_reached(*h) => {
                lines.push(refugium_words::send::opened_to_your_heirs_at_or_2(
                    block(*h),
                    &e_title,
                    d,
                ));
            }
            Dates::Both(_, d) if calendar_reached => {
                lines.push(refugium_words::send::opened_to_your_heirs_on_your_2(
                    &e_title, d,
                ));
            }
            // No date reached: no line claims one, and the typed sentence is asked.
            _ => {}
        }
        return sentence(lines);
    }
    match &dates {
        Dates::Epoch(h) => match days_to_date(*h, blocks) {
            Some(days) => {
                lines.push(refugium_words::send::opens_to_your_heirs_at_from_2(
                    when(*h),
                    block(*h),
                    &e_title,
                    &days,
                ));
                FallbackText {
                    heading,
                    lines,
                    ack: Ack::Tick(refugium_words::send::i_know_my_heir_can_spend_4(
                        block(*h),
                        &days,
                    )),
                }
            }
            None => sentence(lines),
        },
        Dates::Calendar(d) => {
            lines.push(refugium_words::send::opens_to_your_heirs_on_from(
                &e_title, d,
            ));
            FallbackText {
                heading,
                lines,
                ack: Ack::Tick(refugium_words::send::i_know_my_heir_can_spend_5(d)),
            }
        }
        Dates::Both(h, d) => {
            lines.push(refugium_words::send::opens_to_your_heirs_at_or_3(
                when(*h),
                &e_title,
                d,
            ));
            FallbackText {
                heading,
                lines,
                ack: Ack::Tick(refugium_words::send::i_know_my_heir_can_spend_6(
                    block(*h),
                    d,
                )),
            }
        }
        Dates::None => sentence(lines),
    }
}

/// Where somebody else can spend the change's wallet now, the line on the change's own wait names
/// who that wait is for ([`crate::wallet::others`]).
pub fn name_the_wait(text: &mut FallbackText, label: &str, roles_known: bool) {
    // The block asks for nothing only when a wait with a floor holds the change (T-SD-20, T-SD-21).
    if text.ack != Ack::Nothing {
        return;
    }
    if let (Some(o), Some(line)) = (
        crate::wallet::others(label, roles_known),
        text.lines.last_mut(),
    ) {
        *line = crate::wallet::who::named(line, &o.wait());
    }
}
