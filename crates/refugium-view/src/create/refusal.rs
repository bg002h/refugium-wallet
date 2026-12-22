//! A refused Mint's plain lead (UI §8.3 "What step 4 shows from the
//! `Outcome`", code 1, the refusal state [D24-E26]; PROVISIONAL P-14). The lead is read from
//! the setup as it is when shown (R-4).

use super::texts::{
    CORRECT_AT_STEP, LEAD_ONE_SEED_TWO_LETTERS, LEAD_SAME_SEED, LEAD_TWO_SEEDS_ONE_LETTER,
    LEAD_UNUSED_LETTER, LEAD_WRONG_PATH, MINT_REFUSED,
};
use super::{CreateModel, Entry, menu};
use crate::mr_panel::{CallState, FAILURE_PREFIX, REFUSED_REASON, Shown};
use crate::wizard::texts::fill;

/// A refused Mint's lead and the step it names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lead {
    /// "mr refused to mint this card." and, with a matching row, a space
    /// and that row's lead.
    pub text: String,
    /// The step to correct, with a matching row.
    pub step: Option<u8>,
}

impl Lead {
    /// The reason line under the failure lines: "Correct it at step <n>,
    /// then press Mint again." with a matching row, else §4.1.1's.
    pub fn reason(&self) -> String {
        match self.step {
            Some(n) => fill(CORRECT_AT_STEP, &[("<n>", &n.to_string())]),
            None => REFUSED_REASON.to_owned(),
        }
    }
}

/// The lead of `shown`, a Mint's result on `model`: `None` unless it is a
/// refusal (the refusal state, codes 1 to 63; UI spec [EXIT-1]). The first failure line, in the panel's order, that
/// matches a row of §8.3's table gives the row's lead; a line naming a seat
/// or token this setup does not have matches no row.
pub fn lead_of(model: &CreateModel, shown: &Shown) -> Option<Lead> {
    if shown.state() != CallState::Refused {
        return None;
    }
    let row = shown.panel().top().into_iter().find_map(|line| {
        let l = line.strip_prefix(FAILURE_PREFIX)?;
        row_lead(model, l)
    });
    Some(match row {
        Some((text, step)) => Lead {
            text: format!("{MINT_REFUSED} {text}"),
            step: Some(step),
        },
        None => Lead {
            text: MINT_REFUSED.to_owned(),
            step: None,
        },
    })
}

/// The leading decimal number of `s` and the text after it.
fn number(s: &str) -> Option<(usize, &str)> {
    let end = s.find(|c: char| !c.is_ascii_digit()).unwrap_or(s.len());
    let n = s[..end].parse().ok()?;
    Some((n, &s[end..]))
}

/// The leading run of letters and digits of `s` (a seed's letter).
fn word(s: &str) -> Option<&str> {
    let end = s
        .find(|c: char| !c.is_ascii_alphanumeric())
        .unwrap_or(s.len());
    (end > 0).then(|| &s[..end])
}

/// Seat `j`'s name, when this setup has seat `j`.
fn seat(model: &CreateModel, j: usize) -> Option<String> {
    model.seat_names().get(j).cloned()
}

/// `seats @<a> and @<b>` at the start of `s`: the two seats' names and the
/// rest.
fn two_seats<'a>(model: &CreateModel, s: &'a str, and: &str) -> Option<(String, String, &'a str)> {
    let (a, rest) = number(s)?;
    let rest = rest.strip_prefix(and)?;
    let (b, rest) = number(rest)?;
    Some((seat(model, a)?, seat(model, b)?, rest))
}

/// The lead and step of the first row of §8.3's table `l` (a failure line
/// after its `mr: `) matches.
fn row_lead(model: &CreateModel, l: &str) -> Option<(String, u8)> {
    let bmo = model.entry() == Entry::BuildMyOwn;
    if !bmo && l.starts_with(mr_codec::guard::LATE_UNLOCK_HEAD) {
        return Some((
            refugium_words::create::THIS_PRESET_FIXES_THE_HEIRS_LOCK.to_owned(),
            1,
        ));
    }
    const ONE_SEED: &str = ": equal master fingerprints need one letter, not ";
    if l.starts_with("seat @") && l.contains(", not at this seat's path ") {
        let mut names = Vec::new();
        for clause in l.split("; ") {
            let Some(rest) = clause.strip_prefix("seat @") else {
                continue;
            };
            let Some((j, rest)) = number(rest) else {
                continue;
            };
            if !rest.starts_with(": ") {
                continue;
            }
            names.push(seat(model, j)?);
        }
        if names.is_empty() {
            return None;
        }
        let text = fill(
            if bmo {
                menu::mint::LEAD_WRONG_PATH
            } else {
                LEAD_WRONG_PATH
            },
            &[(
                // not words: the piece of LEAD_WRONG_PATH that `fill` replaces.
                "<the seats of every clause that begins `seat @<i>: `, in mr's order, joined by \
                 ', '>",
                &names.join(", "),
            )],
        );
        return Some((text, if bmo { 4 } else { 3 }));
    }
    if let Some(rest) = l.strip_prefix("seats @") {
        // not words: mr's refusal line.
        let (a, b, rest) = two_seats(model, rest, " and @")?;
        if let Some(letters) = rest.strip_prefix(ONE_SEED) {
            let (l1, l2) = letters.split_once(" and ")?;
            let l2 = word(l2)?;
            let text = fill(
                if bmo {
                    menu::mint::LEAD_ONE_SEED_TWO_LETTERS
                } else {
                    LEAD_ONE_SEED_TWO_LETTERS
                },
                &[
                    ("<seat a>", &a),
                    ("<seat b>", &b),
                    ("<L1>", l1),
                    ("<L2>", l2),
                ],
            );
            return Some((text, if bmo { 4 } else { 3 }));
        }
        if rest.starts_with(" hold one seed") && rest.contains("--same-seed") {
            if bmo {
                // S4-9: rows 4 and 5 match no line for this entry.
                return None;
            }
            let text = fill(LEAD_SAME_SEED, &[("<seat a>", &a), ("<seat b>", &b)]);
            return Some((text, 2));
        }
        return None;
    }
    if let Some(rest) = l.strip_prefix("seat @") {
        // not words: mr's refusal line.
        let (a, b, rest) = two_seats(model, rest, " and seat @")?;
        let letter = word(rest.strip_prefix(" are two different seeds with letter ")?)?;
        let text = fill(
            if bmo {
                menu::mint::LEAD_TWO_SEEDS_ONE_LETTER
            } else {
                LEAD_TWO_SEEDS_ONE_LETTER
            },
            &[("<seat a>", &a), ("<seat b>", &b), ("<L>", letter)],
        );
        return Some((text, if bmo { 4 } else { 2 }));
    }
    if let Some(rest) = l.strip_prefix("role ").filter(|_| !bmo) {
        let (token, rest) = rest.split_once(" lists seed ")?;
        let (letter, rest) = rest.split_once(", ")?;
        if !rest.starts_with("which no seat of this card uses") {
            return None;
        }
        let id = model
            .participants()
            .into_iter()
            .find(|id| model.token(*id).as_deref() == Some(token))?;
        let text = fill(
            LEAD_UNUSED_LETTER,
            &[
                ("<row title>", &model.row_title(id)),
                ("<token>", token),
                ("<L>", letter),
            ],
        );
        return Some((text, 2));
    }
    None
}
