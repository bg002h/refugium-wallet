//! SP-10's change fallback: the amber block Send shows when d(k) is none (T-SD-09 to T-SD-21,
//! the sentence T-AC-22 to T-AC-24, the tick boxes T-AC-28, T-AC-38 and T-AC-42). Pure.

use crate::dashboard::format::{self, Dating, Tip, epoch_title};
use crate::wallet::label::{Dates, Floor, Lock, classes, days_to_date, read_label};
use crate::wallet::{texts as wallet_texts, wallet_open_height};

/// T-SD-13: the field label.
pub const SENTENCE_LABEL: &str = "To build with this change, type this sentence:";
/// T-AC-22: the sentence.
pub const SENTENCE: &str = "I know my heir can spend this immediately";
/// T-AC-23: under the field until it matches.
pub const HINT_NO_MATCH: &str =
    "Type the sentence above. Letter case and extra spaces do not matter.";
/// T-AC-24: under the field once it matches.
pub const HINT_MATCH: &str = "The sentence matches.";
/// T-SD-14: beside Build while off, open.
pub const REASON_SENTENCE: &str = "Build turns on when the sentence matches.";
/// T-SD-15: beside Build while off, inside the lead.
pub const REASON_TICK: &str = "Build turns on when the box is ticked.";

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
    let heading =
        format!("No epoch of {refuge} takes deposits now, so the change goes back to {e_title}");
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
    // A calendar date is reached when the epoch is open while every `from height` lock is ahead
    // (the wallet screen's rule).
    let calendar_reached = open
        && !r.parts.iter().any(|p| {
            p.locks.iter().any(
            |l| matches!(l, Lock::FromHeight(h) if u64::try_from(*h).is_ok_and(|h| h <= blocks)),
        )
        });
    let floor_ahead = matches!(&r.floor, Floor::Calendar(_)) && !calendar_reached;
    // T-SD-20 and T-SD-21: a floor holds the change; nothing to acknowledge.
    match &r.floor {
        Floor::Calendar(date) if floor_ahead => {
            let wait = r.wait_words.clone().unwrap_or_default();
            lines.push(format!(
                "{e_title} holds this payment's change: it opens to your heirs {wait} after it confirms or on {date}, whichever comes later."
            ));
            return FallbackText {
                heading,
                lines,
                ack: Ack::Nothing,
            };
        }
        Floor::Height(_) if r.ordered => {
            if let Some(h) = wallet_open_height(&r, blocks, None) {
                let h = i64::try_from(h).unwrap_or(i64::MAX);
                lines.push(format!(
                    "{e_title} holds this payment's change: confirmed in the next block, it opens to your heirs at {}.",
                    when(h)
                ));
                return FallbackText {
                    heading,
                    lines,
                    ack: Ack::Nothing,
                };
            }
        }
        _ => {}
    }
    let dates = classes(&r).dates;
    if open {
        match &dates {
            Dates::Epoch(h) => lines.push(format!(
                "{e_title} opened to your heirs at {}: your heirs can spend this payment's change at once.",
                block(*h)
            )),
            Dates::Calendar(d) => lines.push(format!(
                "{e_title} opened to your heirs on {d}: your heirs can spend this payment's change at once."
            )),
            Dates::Both(h, d) => {
                let height_reached = u64::try_from(*h).is_ok_and(|h| h <= blocks);
                lines.push(if height_reached {
                    format!(
                        "{e_title} opened to your heirs at {} or on {d}, whichever came first: your heirs can spend this payment's change at once.",
                        block(*h)
                    )
                } else {
                    format!(
                        "{e_title} opened to your heirs on {d}: your heirs can spend this payment's change at once."
                    )
                });
            }
            Dates::None => {}
        }
        return sentence(lines);
    }
    match &dates {
        Dates::Epoch(h) => match days_to_date(*h, blocks) {
            Some(days) => {
                lines.push(format!(
                    "{e_title} opens to your heirs at {}, {days} from now: from {} your heirs can spend this payment's change.",
                    when(*h),
                    block(*h)
                ));
                FallbackText {
                    heading,
                    lines,
                    ack: Ack::Tick(format!(
                        "I know my heir can spend this from {}, {days} from now.",
                        block(*h)
                    )),
                }
            }
            None => sentence(lines),
        },
        Dates::Calendar(d) => {
            lines.push(format!(
                "{e_title} opens to your heirs on {d}: from that date your heirs can spend this payment's change."
            ));
            FallbackText {
                heading,
                lines,
                ack: Ack::Tick(format!("I know my heir can spend this from {d}.")),
            }
        }
        Dates::Both(h, d) => {
            lines.push(format!(
                "{e_title} opens to your heirs at {} or on {d}, whichever comes first: from then your heirs can spend this payment's change.",
                when(*h)
            ));
            FallbackText {
                heading,
                lines,
                ack: Ack::Tick(format!(
                    "I know my heir can spend this from {} or {d}, whichever comes first.",
                    block(*h)
                )),
            }
        }
        Dates::None => sentence(lines),
    }
}
