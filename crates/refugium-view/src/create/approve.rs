//! MOH A6 (design/SPEC_minimal_owner_heir.md): the approve page's typed chain reference. With no
//! synced node the creator types today's block height and date; the lines H1 to H3 refuse what
//! cannot be read, and the checkpoint check C1 asks when the height and date do not fit a
//! release checkpoint.

use refugium_node::node::Tip;

/// H1: the height is not digits.
pub const H1: &str = "Type the height in digits, as your node or block explorer shows it.";
/// H2: the height is 0 or below the network's anchor.
pub const H2: &str =
    "That height is too low for this network. Type today's block height from a source you trust.";
/// H3: the date cannot be read.
pub const H3: &str = "Type the date as 2026-12-13, or as 13 December 2026.";
/// C1: the height and the date do not fit (`<height>` and `<date>` are filled).
pub const C1: &str = "Block <height> does not fit <date>. Retype the height or the date, or press These values are right.";

/// The line the page shows, one at a time (D7).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum A6Line {
    /// The height is not digits.
    H1,
    /// The height is 0 or below the anchor.
    H2,
    /// The date cannot be read.
    H3,
    /// The height and date do not fit the checkpoint.
    C1,
    /// W2-28 item 2's doubt question against the node's own tip.
    Doubt,
}

/// What the page shows for the typed height and date.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct A6Verdict {
    /// The one line shown, if any.
    pub line: Option<A6Line>,
    /// Its text, empty with no line.
    pub text: String,
    /// The typed chain reference (noon UTC of the date) once both fields are readable.
    pub tip: Option<Tip>,
    /// Whether Approve is enabled.
    pub approvable: bool,
}

/// The first line of the page with a synced node (`<height>` and `<date>` are filled).
pub const FIRST_LINE: &str = "Today: block <height>, <date>. From your Bitcoin node.";
/// The page's instruction with a synced node.
pub const INSTRUCTION_NODE: &str =
    "Approve to start the sitting. The heir's lock is checked against this block height.";
/// The page's instruction when the creator types the height.
pub const INSTRUCTION_TYPED: &str =
    "Type today's block height from a source you trust. The heir's lock is checked against it.";
/// The page's More.
pub const MORE: &str =
    "The sitting shows this height and date again; press Enter there if they are still right.";
/// C1's More.
pub const C1_MORE: &str =
    "The date comes from this computer's clock. If the clock is wrong, type the right date.";
/// The label of the height field.
pub const HEIGHT_LABEL: &str = "Today's block height";
/// The label of the date field.
pub const DATE_LABEL: &str = "Today's date";
/// The default button.
pub const APPROVE: &str = "Approve and start the sitting";
/// The other button.
pub const BACK: &str = "Back to seeds";
/// The button that answers C1 and the doubt question.
pub const CONFIRM: &str = "These values are right";

/// A release checkpoint: a block height and its median block time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Checkpoint {
    /// The block height.
    pub height: u64,
    /// Its median block time (Unix seconds).
    pub time: u64,
}

/// This release's checkpoint for a network; regtest has none. Testnet has none either: its two
/// chains share one codec network and no refreshed pair is held for them (FOLLOWUPS; the release
/// checklist step of spec build impact 5 adds it). Refresh each from a synced node of the
/// network.
pub fn checkpoint(network: mr_codec::Network) -> Option<Checkpoint> {
    match network {
        mr_codec::Network::Main => Some(Checkpoint {
            height: 977_410,
            time: 1_795_548_451,
        }),
        mr_codec::Network::Signet => Some(Checkpoint {
            height: 324_700,
            time: 1_790_977_060,
        }),
        mr_codec::Network::Testnet | mr_codec::Network::Regtest => None,
    }
}

/// A date the way the creator reads it: `13 December 2026`.
pub fn human_date(secs: u64) -> String {
    i64::try_from(secs)
        .ok()
        .and_then(|s| chrono::DateTime::from_timestamp(s, 0))
        .map_or_else(
            || "an invalid date".to_owned(),
            |d| d.format("%-d %B %Y").to_string(),
        )
}

/// `12,345` for 12345.
pub fn group_digits(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// The first line for a node's tip.
pub fn first_line(tip: Tip) -> String {
    FIRST_LINE
        .replace("<height>", &group_digits(tip.blocks))
        .replace("<date>", &human_date(tip.mediantime))
}

/// The date as `YYYY-MM-DD`, for the field's prefill (UTC).
pub fn iso_date(secs: u64) -> String {
    i64::try_from(secs)
        .ok()
        .and_then(|s| chrono::DateTime::from_timestamp(s, 0))
        .map_or_else(String::new, |d| d.format("%Y-%m-%d").to_string())
}

/// The height: digits, with or without thousands commas or spaces. `Err` is H1.
fn read_height(text: &str) -> Result<u64, ()> {
    let digits: String = text
        .chars()
        .filter(|c| !matches!(c, ',' | ' ' | '\u{a0}' | '\u{202f}'))
        .collect();
    if digits.is_empty() || !digits.chars().all(|c| c.is_ascii_digit()) {
        return Err(());
    }
    digits.parse().map_err(|_| ())
}

/// The date as noon UTC (Unix seconds): `YYYY-MM-DD` or `D Month YYYY`. `None` is H3.
fn read_date(text: &str) -> Option<u64> {
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let day = chrono::NaiveDate::parse_from_str(&text, "%Y-%m-%d")
        .or_else(|_| chrono::NaiveDate::parse_from_str(&text, "%d %B %Y"))
        .ok()?;
    let secs = day.and_hms_opt(12, 0, 0)?.and_utc().timestamp();
    let secs = u64::try_from(secs).ok()?;
    u32::try_from(secs).ok().map(u64::from)
}

/// tipcheck's height-and-date rule against a reference: 600 seconds a block, the tolerance the
/// larger of 144 blocks and a fifth of the expected count.
fn disagrees(typed: Tip, reference: Tip) -> bool {
    let expected = i128::from(typed.mediantime) / 600 - i128::from(reference.mediantime) / 600;
    let off = (i128::from(typed.blocks) - i128::from(reference.blocks) - expected).abs();
    off > 144.max(expected.abs() / 5)
}

/// C1: whether the typed pair is a misfit against the checkpoint.
fn misfit(typed: Tip, cp: Checkpoint) -> bool {
    typed.blocks < cp.height
        || typed.mediantime / 86_400 < cp.time / 86_400
        || disagrees(
            typed,
            Tip {
                blocks: cp.height,
                mediantime: cp.time,
            },
        )
}

fn verdict(line: A6Line, text: String, tip: Option<Tip>) -> A6Verdict {
    A6Verdict {
        line: Some(line),
        text,
        tip,
        approvable: false,
    }
}

/// Check the typed `height` and `date` for `network`. `reference` is an unsynced node's own tip,
/// when it has one; `confirmed` is "These values are right" for exactly these values.
pub fn a6_check(
    network: mr_codec::Network,
    height: &str,
    date: &str,
    reference: Option<Tip>,
    confirmed: bool,
) -> A6Verdict {
    let none = A6Verdict {
        line: None,
        text: String::new(),
        tip: None,
        approvable: false,
    };
    // H1, H2 (the height), H3 (the date): in this order, each until its fault is fixed.
    let blocks = if height.trim().is_empty() {
        None
    } else {
        match read_height(height) {
            Err(()) => return verdict(A6Line::H1, H1.to_owned(), None),
            Ok(0) => return verdict(A6Line::H2, H2.to_owned(), None),
            Ok(h) => {
                let anchor = mr_codec::tip::anchor(network)
                    .map_or(0, |a| u64::try_from(a.height).unwrap_or(0));
                if h < anchor {
                    return verdict(A6Line::H2, H2.to_owned(), None);
                }
                Some(h)
            }
        }
    };
    let time = if date.trim().is_empty() {
        None
    } else {
        match read_date(date) {
            None => return verdict(A6Line::H3, H3.to_owned(), None),
            Some(t) => Some(t),
        }
    };
    let (Some(blocks), Some(mediantime)) = (blocks, time) else {
        return none;
    };
    let tip = Tip { blocks, mediantime };
    let ok = A6Verdict {
        line: None,
        text: String::new(),
        tip: Some(tip),
        approvable: true,
    };
    if confirmed {
        return ok;
    }
    // C1 first; then the doubt question, when no C1 misfit applies.
    if checkpoint(network).is_some_and(|cp| misfit(tip, cp)) {
        let text = C1
            .replace("<height>", &group_digits(blocks))
            .replace("<date>", &human_date(mediantime));
        return verdict(A6Line::C1, text, Some(tip));
    }
    if let Some(q) = reference.and_then(|n| crate::create::CreateModel::typing_doubt(tip, n)) {
        return verdict(A6Line::Doubt, q, Some(tip));
    }
    ok
}
