//! The six-character check (plan PR1; spec 6.3).
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support {
    #[allow(dead_code)]
    pub mod family;
    pub mod kits;
}

use std::collections::BTreeSet;

use refugium_view::kits::endings::{Ending, find};
use refugium_view::kits::moves::Move;
use refugium_view::kits::people::{KitCard, codes};
use refugium_view::kits::record::KitsRecord;
use refugium_view::kits::states::State;
use support::kits::*;

fn end(code: &str, n: usize) -> &str {
    &code[code.len() - n..]
}

fn cards_checked(state: Option<State>) -> (usize, usize) {
    match state {
        Some(State::Checking { cards, of, .. }) => (cards, of),
        other => panic!("{other:?}"),
    }
}

#[test]
fn kits_ticks_and_card_count() {
    let mut m = family_model();
    let bob = who(&m, "bob");
    let cards = m.cards(bob);
    let all: Vec<String> = cards.iter().flat_map(|c| c.strings.clone()).collect();
    assert_eq!((cards.len(), all.len()), (8, 21));

    // One code of the four of the wallet card: no card is checked.
    let Ending::Found(at) = m.ending(bob, end(&all[0], 6)) else {
        panic!("not found")
    };
    do_move(
        &mut m,
        Move::Tick {
            person: bob,
            code: at,
        },
    );
    assert_eq!(cards_checked(m.state(bob)), (0, 8));

    for code in &all[1..] {
        let typed = end(code, 6).to_uppercase();
        let Ending::Found(at) = m.ending(bob, &typed) else {
            panic!("{code}")
        };
        do_move(
            &mut m,
            Move::Tick {
                person: bob,
                code: at,
            },
        );
    }
    assert!(m.person_state(bob).unwrap().ticks.iter().all(|t| *t));
    assert_eq!(m.state(bob), Some(State::WaitingForSeedPlate));
    do_move(
        &mut m,
        Move::Untick {
            person: bob,
            card: 1,
        },
    );
    assert_eq!(cards_checked(m.state(bob)), (7, 8));

    // The list of the record no longer fits: every tick is 0.
    let mut record = m.record().clone();
    record.people[bob].list = "0000000000000000".into();
    let mut records = family_setup();
    records.push(support::kits::record(KITS, record.to_bytes()));
    let changed = model_of(&records);
    let ticks = &changed.person_state(bob).unwrap().ticks;
    assert!(ticks.iter().all(|t| !*t), "{ticks:?}");
    assert_eq!(ticks.len(), 21);
    assert!(KitsRecord::read(&record.to_bytes()).is_some());
}

#[test]
fn kits_endings() {
    let mut m = family_model();
    let bob = who(&m, "bob");
    // Every code of the setup: the card's four and eight keys'.
    let mut every: Vec<String> = Vec::new();
    for i in 0..m.people().len() {
        for c in m.cards(i).iter().flat_map(|c| c.strings.clone()) {
            if !every.contains(&c) {
                every.push(c);
            }
        }
    }
    assert_eq!(every.len(), 24);
    let own: BTreeSet<&String> = {
        let kit: BTreeSet<String> = m.cards(bob).into_iter().flat_map(|c| c.strings).collect();
        every.iter().filter(|c| !kit.contains(*c)).collect()
    };
    assert_eq!(own.len(), 3, "bob's own key");
    let mut found = BTreeSet::new();
    for code in &every {
        match m.ending(bob, &format!(" {} ", end(code, 6))) {
            Ending::Found(at) => assert!(found.insert(at), "{code} found twice"),
            Ending::OwnKey => assert!(own.contains(code), "{code}"),
            other => panic!("{other:?} for {code}"),
        }
    }
    assert_eq!(found.len(), 21);
    assert_eq!(m.ending(bob, "qqqqqq"), Ending::None);
    assert_eq!(m.ending(bob, "o"), Ending::Short(1));
    assert_eq!(m.ending(bob, "oqqqqq"), Ending::Never('o'));
    assert_eq!(m.ending(bob, "qqqqq"), Ending::Short(5));
    let whole = m.cards(bob)[0].strings[0].clone();
    assert_eq!(m.ending(bob, &whole), Ending::Found(0), "a whole code");
    do_move(
        &mut m,
        Move::Tick {
            person: bob,
            code: 0,
        },
    );
    assert_eq!(m.ending(bob, end(&whole, 6)), Ending::Ticked(0));

    // Two different codes of one kit with one ending.
    let kit = |strings: &[&str]| KitCard {
        seat: None,
        strings: strings.iter().map(|s| (*s).to_owned()).collect(),
    };
    let kits = vec![vec![kit(&["mk1aaaqqqqxzzzzzz", "mk1cccppppxzzzzzz"])]];
    assert_eq!(codes(&kits[0]).len(), 2);
    let ticks = [false, false];
    assert_eq!(
        find(&kits, 0, &ticks, "zzzzzz"),
        Ending::Two { whole: false }
    );
    assert_eq!(find(&kits, 0, &ticks, "qxzzzzzz"), Ending::Found(0));
    assert_eq!(
        find(&kits, 0, &ticks, "ppppxzzzzzz"),
        Ending::Found(1),
        "10 characters and more tell them apart"
    );
    let kits = vec![vec![kit(&[
        "mk1aaaqqqqqzzzzzzzzzz",
        "mk1cccpppppzzzzzzzzzz",
    ])]];
    assert_eq!(
        find(&kits, 0, &ticks, "zzzzzzzzzz"),
        Ending::Two { whole: true }
    );
}
