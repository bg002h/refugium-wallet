//! mr's `verify` lines that name what it did not compare, which every screen
//! that repeats its last line shows with it: "the lines above name what was
//! not" is true only with them.
//!
//! The forms are those of a run with one card and no seed
//! (`crates/mr-codec/src/app/verify.rs`), all the wallet ever sends. A line of
//! no form known here is shown, never dropped.

use std::collections::BTreeSet;

use mr_codec::chain_text::unused_parent_seat;
use mr_codec::ties::VERDICT_LEAD;

use super::only_filled;
use crate::mr_panel::WARNING_PREFIX;

/// The lines of `lines` (verify's, in the panel's order, `last` its last
/// stdout line) that say a given value was not compared or not checked, each
/// once, then `last`. Where `last` names seats that are only filled, their
/// "filled by" lines and the warnings that name no value compared with nothing
/// are left out: a run without such a value gives `last` alone.
pub(super) fn with_last<'a>(lines: impl Iterator<Item = &'a str>, last: &str) -> Vec<String> {
    let untied = only_filled(last);
    let lines: Vec<&str> = lines.filter(|l| *l != last && !l.is_empty()).collect();
    // The seats a given plate or record sits at, and those of them that no
    // shape of the card uses: nothing there was compared.
    let given: BTreeSet<u8> = lines.iter().filter_map(|l| placed_at(l)).collect();
    let unused: BTreeSet<u8> = given
        .iter()
        .copied()
        .filter(|i| lines.contains(&unused_parent_seat(*i).as_str()))
        .collect();
    let mut shown: Vec<String> = Vec::new();
    for l in lines {
        let names_it = match placed_at(l) {
            // "plate 3 → seat @1": which plate it is.
            Some(i) => unused.contains(&i),
            None if l.starts_with(WARNING_PREFIX) => !untied || checks_nothing(l),
            None => !(only_reports(l, &given) || untied && only_filled_seat(l)),
        };
        if names_it && !shown.iter().any(|s| s == l) {
            shown.push(l.to_owned());
        }
    }
    shown.push(last.to_owned());
    shown
}

/// The seats mr's `lines` put a given plate or record at. mr refuses one whose
/// key is not the card's for its seat, so the key of each was compared.
pub(super) fn seats_with_a_key<'a>(lines: impl Iterator<Item = &'a str>) -> BTreeSet<u8> {
    lines.filter_map(placed_at).collect()
}

/// Whether `named`, the lines [`with_last`] puts before the last one, can name
/// a key plate or key record: any line but a warning about a seat check. A line
/// of no form known here counts as one, so no screen says of it that the key
/// plates were checked.
pub(super) fn names_a_key(named: &[String]) -> bool {
    named
        .iter()
        .any(|l| !(l.starts_with(WARNING_PREFIX) && l.contains("`--seat-check` value ")))
}

/// Whether mr's warning `line` names a given value it compared with nothing:
/// "…, so it checks nothing", "… value 1 checks nothing: …", or a seat check in
/// a former form that "names no card given here".
fn checks_nothing(line: &str) -> bool {
    line.contains(" checks nothing") || line.contains(" names no card given here")
}

/// Whether `line` is mr's for a seat that is only filled, which its last line
/// names again: "seat @0: filled by plate 1, sc:… (nothing on this card ties
/// this key to this wallet: …)", or "(fingerprint-disputed: …)".
fn only_filled_seat(line: &str) -> bool {
    line.strip_prefix("seat @")
        .and_then(|l| l.split_once(": filled by "))
        .is_some_and(|(i, by)| {
            i.parse::<u8>().is_ok()
                && (by.contains(" (nothing on this card ties this key to this wallet: ")
                    || by.contains(" (fingerprint-disputed: "))
        })
}

/// The seat of mr's line for a plate or record that sits at one: "plate 3 →
/// seat @1", then nothing or ", " and its seat check.
fn placed_at(line: &str) -> Option<u8> {
    let (what, seat) = line.split_once(" → seat @")?;
    let k = what
        .strip_prefix("plate ")
        .or_else(|| what.strip_prefix("record "))?;
    k.parse::<usize>().ok()?;
    let (seat, check) = seat.split_once(", ").unwrap_or((seat, "sc:"));
    seat.parse().ok().filter(|_| check.starts_with("sc:"))
}

/// Whether `line` is one of mr's that only reports the card, or a value that
/// passed; `given` the seats a given plate or record sits at.
fn only_reports(line: &str, given: &BTreeSet<u8>) -> bool {
    const CARD: [&str; 7] = [
        "set id: ",
        "card digest: ",
        "this set may have addenda: ",
        "this set may have more addenda: ",
        "(0, 0) policy id: ",
        "horizon: ",
        "own wallet: ",
    ];
    // What the key plates name is said in this wallet's own words (`super::ties`).
    if line.starts_with(VERDICT_LEAD) || CARD.iter().any(|p| line.starts_with(p)) {
        return true;
    }
    // "shape 1: own wallet: …"
    if let Some((k, rest)) = line.strip_prefix("shape ").and_then(|l| l.split_once(": ")) {
        return k.parse::<usize>().is_ok() && rest.starts_with("own wallet: ");
    }
    let Some(seat) = line.strip_prefix("seat @") else {
        return false;
    };
    let digits = seat.len() - seat.trim_start_matches(|c: char| c.is_ascii_digit()).len();
    let (i, rest) = seat.split_at(digits);
    let Ok(i) = i.parse::<u8>() else {
        return false;
    };
    // A seat no shape uses, where nothing was given: no given value is meant.
    if line == unused_parent_seat(i) {
        return !given.contains(&i);
    }
    let in_a_shape = rest
        .strip_prefix(" (letter ")
        .and_then(|r| r.split_once("): "))
        .is_some_and(|(_, r)| r.starts_with("sits in shape ") || r.starts_with("sits in shapes "));
    let tied = rest.starts_with(": filled by ") && rest.contains(", tied by `--seat-check`");
    in_a_shape
        || tied
        || rest.starts_with(": confirmed by ")
        || rest == " (keyed by the card)"
        || rest.starts_with(" (keyed by the card): sc:")
}

#[test]
fn placed_at_understands_the_record_and_plate_forms() {
    assert_eq!(placed_at("record 2 → seat @1"), Some(1));
    assert_eq!(placed_at("plate 2 → seat @1, sc:abcd"), Some(1));
    assert_eq!(placed_at("key 2 → seat @1"), None);
}
