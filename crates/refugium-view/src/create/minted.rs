//! Step 4's Minted section (UI §8.3 "What step 4 shows from the
//! `Outcome`", Minted; "Minted's seat lines" [D24-E27]; PROVISIONAL P-15,
//! P-16; D24-E34 (7)).

use std::collections::BTreeSet;

use super::cards::preset_card;
use super::seats::seat_name;
use super::texts::{PLACEHOLDER_INTRO, PLACEHOLDER_LINES, TODO_SEAT};
use crate::dashboard::format::Dating;
use crate::wizard::texts::fill;

/// The seats each of a preset's spending lines covers, in the lines' order
/// (each `-tr` form as its `wsh` form).
fn coverage(preset: &str) -> Vec<Vec<usize>> {
    match preset.strip_suffix("-tr").unwrap_or(preset) {
        "owner-heir" => vec![vec![0], vec![1]],
        "2of3-heir" => vec![vec![0, 1, 2], vec![3]],
        "3of5-2heirs" => vec![vec![0, 1, 2, 3, 4], vec![5], vec![6]],
        _ => Vec::new(),
    }
}

/// "Who can spend, and when": step 1's lines for `preset`, each followed by
/// " (<the names of the seats it covers, joined by ', '>)", `<D>` dated by
/// `dating` (the Mint's tip).
pub fn who_can_spend(preset: &str, dating: Dating) -> Vec<String> {
    let Some(card) = preset_card(preset, dating) else {
        return Vec::new();
    };
    card.lines
        .iter()
        .zip(coverage(preset))
        .map(|(l, seats)| {
            let names = seats
                .iter()
                .filter_map(|s| seat_name(preset, *s))
                .collect::<Vec<_>>()
                .join(", ");
            format!("{} ({names})", l.text)
        })
        .collect()
}

/// Whether `s` is one or more of `allowed`'s characters.
fn all_of(s: &str, allowed: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| allowed.contains(c))
}

/// Whether `line` is mr's set-end warning: §8.3's pattern `^warning: (slot
/// [0-9]+ ends|slots [0-9, -]+ end) at epoch [0-9,]+ \(height [0-9,]+, estimated
/// after the year 9999\)$`, anchored at both ends.
pub fn is_set_end(line: &str) -> bool {
    const DIGITS: &str = "0123456789";
    let Some(rest) = line.strip_prefix("warning: ") else {
        return false;
    };
    let Some((head, tail)) = rest.split_once(" at epoch ") else {
        return false;
    };
    let head_ok = if let Some(n) = head.strip_prefix("slots ") {
        n.strip_suffix(" end")
            .is_some_and(|n| all_of(n, "0123456789, -"))
    } else if let Some(n) = head.strip_prefix("slot ") {
        n.strip_suffix(" ends").is_some_and(|n| all_of(n, DIGITS))
    } else {
        false
    };
    let Some((epoch, height)) = tail.split_once(" (height ") else {
        return false;
    };
    head_ok
        && all_of(epoch, "0123456789,")
        && height
            .strip_suffix(", estimated after the year 9999)")
            .is_some_and(|h| all_of(h, "0123456789,"))
}

/// The placeholder legend of a Minted panel's `text` (R-6): while the text
/// holds one of the legend's words as a whole word (not inside a longer run
/// of capitals, digits and `_`), the intro and then, in the legend's order,
/// each line one of whose words it holds; nothing otherwise.
pub fn placeholder_legend(text: &str) -> Vec<&'static str> {
    let words: BTreeSet<&str> = text
        .split(|c: char| !(c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_'))
        .filter(|w| !w.is_empty())
        .collect();
    let lines: Vec<&'static str> = PLACEHOLDER_LINES
        .iter()
        .filter(|(ws, _)| ws.iter().any(|w| words.contains(w)))
        .map(|(_, l)| *l)
        .collect();
    if lines.is_empty() {
        return lines;
    }
    std::iter::once(PLACEHOLDER_INTRO).chain(lines).collect()
}

/// The to-do of one of "Minted's seat lines": a line beginning `seat <j>:
/// letter <L> typed, not checked against a seed` becomes the seat's check,
/// naming `holders(<L>)` and seat `<j>`'s name; the line itself, verbatim,
/// when `seat_names` has no seat `<j>` or `holders(<L>)` is empty (D24-E34
/// (7)), or for any other line.
pub fn todo_line(line: &str, seat_names: &[String], holders: &dyn Fn(char) -> String) -> String {
    let parsed = (|| {
        let rest = line.strip_prefix("seat ")?;
        let end = rest.find(|c: char| !c.is_ascii_digit())?;
        let j: usize = rest[..end].parse().ok()?;
        let rest = rest[end..].strip_prefix(": letter ")?;
        let letter = rest.chars().next()?;
        rest[letter.len_utf8()..]
            .starts_with(" typed, not checked against a seed")
            .then_some((j, letter))
    })();
    let Some((j, letter)) = parsed else {
        return line.to_owned();
    };
    let held = holders(letter);
    let Some(name) = seat_names.get(j) else {
        return line.to_owned();
    };
    if held.is_empty() {
        return line.to_owned();
    }
    // The holders' titles go in last: a typed name is never read as a
    // placeholder.
    const HOLDERS: &str = "<the row titles of the kits that hold <L>, joined by ', '>";
    let l = letter.to_string();
    let t = TODO_SEAT.replacen(HOLDERS, "\u{0}", 1);
    fill(&t, &[("<seat j's name>", name), ("<L>", &l)]).replacen('\u{0}', &held, 1)
}
