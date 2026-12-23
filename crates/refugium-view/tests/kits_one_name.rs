//! Several `kit` lines with one name are one person (spec 5.2, plan PR2 row P-B53).
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support {
    #[allow(dead_code)]
    pub mod family;
    pub mod kits;
}

use std::collections::BTreeSet;

use refugium_view::kits::KitsModel;
use refugium_view::kits::moves::Move;
use refugium_view::kits::record::Role;
use support::kits::*;

type Line<'a> = (&'a str, &'a str, &'a [char]);

/// The page over the setup with these kit lines.
fn page_of(lines: &[Line]) -> (Vec<refugium_view::saveload::format::Record>, KitsModel) {
    let mut records = setup();
    records.push(record(KIT_NOTES, notes(lines)));
    let m = model_of(&records);
    (records, m)
}

fn seats(m: &KitsModel, i: usize) -> Vec<u8> {
    Vec::from_iter(m.people()[i].seats())
}

/// Everybody but Bob (seed F, seat 2) and Cara (seed C, seat 3).
const OTHERS: [Line; 6] = [
    ("Alice", "creator", &['O']),
    ("Fay", "heir", &['E']),
    ("Dan", "co-signer", &['J']),
    ("Eve", "co-signer", &['L']),
    ("Gus", "co-signer", &['B']),
    ("Hal", "heir", &['H']),
];

#[test]
fn kits_one_name_two_kit_lines() {
    // Bob as co-signer and as heir: one seed in both lines (Cara stays), then one in each.
    let one_seed: [Line; 2] = [("Bob", "co-signer", &['F']), ("Bob", "heir", &['F'])];
    let two_seeds: [Line; 2] = [("Bob", "co-signer", &['F']), ("Bob", "heir", &['C'])];
    let cara: Line = ("Cara", "co-signer", &['C']);
    for (pair, with_cara, his) in [(one_seed, true, vec![2u8]), (two_seeds, false, vec![2, 3])] {
        for reversed in [false, true] {
            let mut lines: Vec<Line> = OTHERS.to_vec();
            if with_cara {
                lines.push(cara);
            }
            let mut two = pair.to_vec();
            if reversed {
                two.reverse();
            }
            lines.extend(two);
            let (records, mut m) = page_of(&lines);
            let what = format!("{lines:?}");
            let bobs: Vec<usize> = (0..m.people().len())
                .filter(|&i| m.people()[i].name == "Bob")
                .collect();
            assert_eq!(bobs.len(), 1, "{what}");
            let bob = bobs[0];
            assert_eq!(m.people()[bob].role, Role::CoSigner, "{what}");
            assert_eq!(seats(&m, bob), his, "{what}");
            assert_eq!(m.people()[bob].seeds.len(), his.len(), "{what}");
            assert!(m.person_state(bob).is_some(), "{what}");
            // Bob and Fay stay two.
            assert_ne!(who(&m, "Fay"), bob);
            // One state, one plan and one file name; the record opens again as the same person.
            for &seat in &his {
                do_move(&mut m, Move::InBox { person: bob, seat });
            }
            let planned = m.plan_people().iter().filter(|&&i| i == bob).count();
            assert_eq!(planned, 1, "{what}");
            let files: BTreeSet<String> = m
                .plans(bob, 255, 32_734)
                .unwrap()
                .into_iter()
                .map(|p| p.name)
                .collect();
            let end = format!("-bob-{}-1.txt", his[0]);
            assert_eq!(files.len(), 1, "{what}");
            assert!(files.iter().all(|f| f.ends_with(&end)), "{files:?}");
            let mut again: Vec<_> = records.into_iter().filter(|r| r.kind != KITS).collect();
            again.push(record(KITS, m.record().to_bytes()));
            let n = model_of(&again);
            assert_eq!(n.people().len(), m.people().len(), "{what}");
            let i = who(&n, "Bob");
            assert_eq!(seats(&n, i), his, "{what}");
            assert_eq!(n.person_state(i), m.person_state(bob), "{what}");
        }
    }
    // Names compare as KP-04's do, and the first line's spelling stays; creator is the owner.
    for (first, second) in [
        (("Alice", "creator"), ("alice", "heir")),
        (("alice", "heir"), ("Alice", "creator")),
    ] {
        let mut lines: Vec<Line> = OTHERS[1..].to_vec();
        lines.push(("Bob", "co-signer", &['F']));
        lines.push((first.0, first.1, &['O']));
        lines.push((second.0, second.1, &['C']));
        let (_, m) = page_of(&lines);
        let i = who(&m, first.0);
        assert_eq!(m.people()[i].role, Role::Owner);
        assert_eq!(seats(&m, i), [0, 3]);
        assert_eq!(m.people().len(), 7);
    }
}

#[test]
fn kits_executor_line_without_a_letter_gives_no_role() {
    let mut lines: Vec<Line> = OTHERS.to_vec();
    lines.push(("Bob", "co-signer", &['F']));
    lines.push(("Cara", "co-signer", &['C']));
    for at in [0, lines.len()] {
        let mut lines = lines.clone();
        lines.insert(at, ("fay", "executor", &[]));
        let (_, m) = page_of(&lines);
        assert_eq!(m.people().len(), 8);
        assert_eq!(m.people()[who(&m, "Fay")].role, Role::Heir);
    }
    // With a letter it is a co-signer's line.
    let mut lines: Vec<Line> = OTHERS.to_vec();
    lines.push(("Bob", "co-signer", &['F']));
    lines.push(("Fay", "executor", &['C']));
    let (_, m) = page_of(&lines);
    assert_eq!(m.people()[who(&m, "Fay")].role, Role::CoSigner);
}
