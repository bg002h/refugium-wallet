//! Pack and give (plan PR4; spec 9.1 and 9.2). Signet test keys only.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support {
    #[allow(dead_code)]
    pub mod family;
    pub mod kits;
}

use refugium_view::kits::gone::page_lines;
use refugium_view::kits::moves::Move;
use refugium_view::kits::pack::{Answered, Giving, PackRefusal, Packing, Screen, Unmet};
use refugium_view::kits::people::Names;
use refugium_view::kits::record::{Form, GivenWord, GoneHow, Pack, Role, SeedEntry};
use refugium_view::kits::states::State;
use refugium_view::kits::{KitsModel, NodeView};
use refugium_view::saveload::format::Record;

use miniscript::bitcoin::bip32::{DerivationPath, Fingerprint, Xpub};
use mr_codec::Network;
use support::kits::*;

const DAY: &str = "2026-12-21";
const FAY: u8 = 1;
const BOB: u8 = 2;

fn who(m: &KitsModel, name: &str) -> usize {
    m.person(name).expect("the person is on the page")
}

fn entry(seat: u8, letter: char) -> SeedEntry {
    SeedEntry {
        letter: letter.to_string(),
        seat,
        copy: "steel".into(),
        from: "plate".into(),
        passphrase: false,
        seedhammer: "erased".into(),
        code: "D7E4-1C00".into(),
        read: DAY.into(),
        request: "r".into(),
    }
}

fn read_check(m: &mut KitsModel, person: usize, entry: SeedEntry) {
    do_move(m, Move::CheckRead { person, entry });
}

/// Every code ticked, but the last `short`.
fn tick(m: &mut KitsModel, person: usize, short: usize) {
    let n = m.person_state(person).unwrap().ticks.len();
    for code in 0..n - short {
        do_move(m, Move::Tick { person, code });
    }
}

/// The person with every code ticked, each seed checked and the page made.
fn ready(m: &mut KitsModel, name: &str, seeds: &[(u8, char)]) -> usize {
    let person = who(m, name);
    for &(seat, letter) in seeds {
        read_check(m, person, entry(seat, letter));
    }
    tick(m, person, 0);
    do_move(m, Move::PageMade { person });
    assert_eq!(m.state(person), Some(State::ReadyToPack), "{name}");
    person
}

/// A word that gives the kit at once.
fn given(m: &KitsModel, g: &Giving, typed: &str) -> Move {
    match g.answer(m, typed) {
        Ok(Answered::Give(mv)) => mv,
        other => panic!("not given: {other:?}"),
    }
}

fn title(p: &Packing) -> String {
    match p.screen() {
        Screen::Title { text, .. } => text.clone(),
        s => panic!("no title asked: {s:?}"),
    }
}

/// Type each title and say the holder's own plate is there.
fn pack_through(p: &mut Packing, letters: &[char]) {
    for l in letters {
        p.type_title(&format!("SEED {l}")).unwrap();
        p.answer(true);
    }
}

fn close(p: &Packing) -> (Vec<String>, Pack) {
    match p.screen() {
        Screen::Close { texts, how } => (texts.clone(), *how),
        s => panic!("not at the end: {s:?}"),
    }
}

fn pack(m: &mut KitsModel, person: usize, bag: &str, letters: &[char]) {
    let mut p = m.start_pack(person).unwrap();
    pack_through(&mut p, letters);
    let mv = p.finish(m, bag).unwrap();
    do_move(m, mv);
    assert_eq!(m.state(person), Some(State::Packed));
}

#[test]
fn kits_pack_needs_check_record() {
    let card = |k| Unmet::Card(k);
    // Fay's sealed bag without a seed entry.
    let mut m = family_model();
    let fay = who(&m, "fay");
    tick(&mut m, fay, 0);
    do_move(&mut m, Move::PageMade { person: fay });
    let PackRefusal::Unmet(unmet) = m.start_pack(fay).unwrap_err() else {
        panic!("not the missing things");
    };
    assert_eq!(unmet, [Unmet::SeedPlate("1".into())]);
    assert_eq!(
        unmet[0].text("fay"),
        "Plate 1 has not been checked. Everything in a kit must be right before you close it."
    );
    assert!(m.person_state(fay).unwrap().packed.is_none());

    // With one tick missing.
    let mut m = family_model();
    let fay = who(&m, "fay");
    read_check(&mut m, fay, entry(FAY, 'E'));
    tick(&mut m, fay, 1);
    do_move(&mut m, Move::PageMade { person: fay });
    let last = m.cards(fay).len();
    let PackRefusal::Unmet(unmet) = m.start_pack(fay).unwrap_err() else {
        panic!("not the missing things");
    };
    assert_eq!(unmet, [card(last)]);
    assert_eq!(
        unmet[0].text("fay"),
        format!(
            "Card {last} has not been checked. Everything in a kit must be right before you close it."
        )
    );

    // A missing page and a passphrase not arranged.
    let mut m = family_model();
    let fay = who(&m, "fay");
    read_check(
        &mut m,
        fay,
        SeedEntry {
            passphrase: true,
            ..entry(FAY, 'E')
        },
    );
    tick(&mut m, fay, 0);
    assert_eq!(
        m.start_pack(fay).unwrap_err(),
        PackRefusal::Unmet(vec![Unmet::Page, Unmet::Arranged])
    );
    assert_eq!(
        Unmet::Page.text("fay"),
        "fay's page must be made before you pack."
    );
    assert_eq!(
        Unmet::Arranged.text("fay"),
        "You have not said yet how fay will get the passphrase."
    );

    // With both: packed.
    let mut m = family_model();
    let fay = ready(&mut m, "fay", &[(FAY, 'E')]);
    pack(&mut m, fay, "A7", &['E']);
    let packed = m.person_state(fay).unwrap().packed.clone().unwrap();
    assert_eq!((packed.how, packed.bag.as_str()), (Pack::Bag, "A7"));
    assert_eq!(m.start_pack(fay).unwrap_err(), PackRefusal::NotNow);
}

#[test]
fn kits_pack_titles() {
    let mut m = family_model();
    let bob = ready(&mut m, "bob", &[(BOB, 'F')]);
    let before = m.record().clone();

    // KP-58, and a title that is not this seed's.
    let mut p = m.start_pack(bob).unwrap();
    assert_eq!(
        title(&p),
        "Now fetch bob's second seed plate. Leave it put away until this moment. Read its title from the steel and type it. If you cannot find it, choose the button. [I cannot find it]"
    );
    assert_eq!(
        p.type_title("SEED C").unwrap_err(),
        "That is not bob's seed plate. It should say SEED F: DEVICE."
    );
    assert!(matches!(p.screen(), Screen::Title { .. }));
    // Nothing is answered before the title.
    p.answer(true);
    assert!(matches!(p.screen(), Screen::Title { .. }));
    // A seed phrase in the field: the seed rule's text.
    assert_eq!(
        p.type_title("abandon abandon abandon abandon abandon abandon")
            .unwrap_err(),
        refugium_view::field_guard::SEED_RULE_TEXT
    );
    p.type_title("  seed f: device ").unwrap();
    assert_eq!(
        p.screen(),
        &Screen::SecondPlate(
            "Look in your backup box. Is a SEED F plate still there too? [Yes, two plates exist] [No, this is the only one]".into()
        )
    );
    assert!(p.finish(&m, "").is_err(), "no packing at a question");
    // No: KP-61, S5, nothing marked.
    p.answer(false);
    assert_eq!(
        p.screen(),
        &Screen::PutBack("Put it back in your backup box. bob's kit needs a second plate.".into())
    );
    assert!(p.finish(&m, "").is_err());
    assert_eq!(m.record(), &before);
    assert_eq!(m.state(bob), Some(State::ReadyToPack));

    // [I cannot find it] ends it and marks nothing.
    let mut p = m.start_pack(bob).unwrap();
    p.cannot_find();
    assert_eq!(p.screen(), &Screen::CannotFind);
    assert!(p.finish(&m, "").is_err());

    // A co-signer's pouch, then KP-64.
    let mut p = m.start_pack(bob).unwrap();
    pack_through(&mut p, &['F']);
    assert_eq!(
        close(&p),
        (
            vec![
                "Put the plates, the cards and the page in a pouch. Outside, write only BOB. Pack one kit, close it, then start the next.".to_owned(),
                "Tell bob that you keep a plate of SEED F too. It is not on the page, so that a thief does not learn it.".to_owned(),
            ],
            Pack::Pouch
        )
    );
    let mv = p.finish(&m, "").unwrap();
    do_move(&mut m, mv);
    assert_eq!(m.state(bob), Some(State::Packed));
    assert_eq!(m.unpack_question(bob), None, "a pouch has no seal");
    let g = m.giving(bob).unwrap();
    assert_eq!(
        g.text(),
        "Give it to bob in person. Before bob leaves, let bob open it and read you the title of plate 1. Type it:"
    );
    assert_eq!(
        g.answer(&m, "SEED C").unwrap_err(),
        "That is not what is on this kit. Is this the right bag? Do not give it yet."
    );
    assert_eq!(
        g.answer(&m, "seed f: device").unwrap(),
        Answered::Give(Move::Given {
            person: bob,
            word: GivenWord::Title
        })
    );

    // An heir's bag with a number: KP-65, a wrong number: KP-68, S4.
    let mut m = family_model();
    let fay = ready(&mut m, "fay", &[(FAY, 'E')]);
    let mut p = m.start_pack(fay).unwrap();
    pack_through(&mut p, &['E']);
    let (texts, how) = close(&p);
    assert_eq!(how, Pack::Bag);
    assert_eq!(
        texts[0],
        "Put every plate, every card and the page in one sealed bag, with a USB stick that holds a copy of Refugium Wallet. Outside, write only: FAY. Kit of 2026-12-20. Sealed by alice. If you find it open, tell alice. Type the number printed on the bag, or none:"
    );
    assert_eq!(p.finish(&m, "  "), Err(None), "the number is not typed");
    assert_eq!(
        p.finish(&m, "ms1qpzry9x8gf2tvdw0s3jn54khce6mua7l"),
        Err(Some(refugium_view::field_guard::SEED_RULE_TEXT.to_owned()))
    );
    let mv = p.finish(&m, " 4471-09 ").unwrap();
    do_move(&mut m, mv);
    assert_eq!(
        m.unpack_question(fay),
        Some("The seal must be broken for this. The kit then needs a new bag. [Unpack] [Cancel]")
    );
    let g = m.giving(fay).unwrap();
    assert_eq!(
        g.text(),
        "Read the name and the bag number back to each other. Do not open it. Type the bag number fay reads to you:"
    );
    assert_eq!(
        g.answer(&m, "4471-08").unwrap_err(),
        "That is not what is on this kit. Is this the right bag? Do not give it yet."
    );
    assert_eq!(m.state(fay), Some(State::Packed));
    assert_eq!(m.held_since(fay), None);
    let mv = given(&m, &g, "4471-09");
    do_move(&mut m, mv);
    assert_eq!(m.state(fay), Some(State::Given));
    assert_eq!(
        m.held_since(fay).unwrap(),
        "fay holds this kit since 2026-12-20."
    );
    assert!(m.giving(fay).is_none());

    // A bag with no number: KP-65a, the name.
    let mut m = family_model();
    let fay = ready(&mut m, "fay", &[(FAY, 'E')]);
    pack(&mut m, fay, "None", &['E']);
    assert_eq!(
        m.person_state(fay).unwrap().packed.clone().unwrap().bag,
        "none"
    );
    let g = m.giving(fay).unwrap();
    assert_eq!(
        g.text(),
        "Read the name on the bag back to each other. Do not open it. Type the name:"
    );
    assert!(g.answer(&m, "none").is_err());
    assert!(g.answer(&m, " FAY ").is_ok());

    // The owner's own set is kept and never given.
    let mut m = family_model();
    let alice = ready(&mut m, "alice", &[(0, 'O')]);
    let mut p = m.start_pack(alice).unwrap();
    pack_through(&mut p, &['O']);
    let (texts, how) = close(&p);
    assert_eq!(how, Pack::Pouch);
    assert_eq!(texts[1], "Keep it in another place than your box.");
    let mv = p.finish(&m, "").unwrap();
    do_move(&mut m, mv);
    assert!(m.giving(alice).is_none());
}

/// A paper copy, a root plate, a passphrase, a date path, and two seeds with one title.
#[test]
fn kits_pack_variants() {
    let mut m = family_model();
    let bob = who(&m, "bob");
    read_check(
        &mut m,
        bob,
        SeedEntry {
            copy: "paper".into(),
            from: "root".into(),
            passphrase: true,
            ..entry(BOB, 'F')
        },
    );
    tick(&mut m, bob, 0);
    do_move(&mut m, Move::PageMade { person: bob });
    let mut p = m.start_pack(bob).unwrap();
    assert!(title(&p).contains("Read its title from the paper and type it."));
    p.type_title("SEED F").unwrap();
    assert_eq!(
        p.screen(),
        &Screen::SecondPlate(
            "SEED F grows from a root plate and may have no plate of its own in your box. Is that root plate still in your backup box? [Yes, it is there] [No]".into()
        )
    );
    p.answer(true);
    assert_eq!(
        close(&p).0[1],
        "Put the seed plate in its own envelope and keep it apart from the cards and the page: somebody who has both can try out passphrases."
    );
    assert_eq!(m.person_state(bob).unwrap().form, Form::Steel);
}

#[test]
fn kits_person_has_it() {
    // Bob has the only plate of his seed: given, and no seed step.
    let mut m = family_model();
    let bob = who(&m, "bob");
    do_move(
        &mut m,
        Move::Brought {
            person: bob,
            seat: BOB,
        },
    );
    assert_eq!(m.state(bob), Some(State::Given));
    let row = m.state(bob).unwrap().word(Role::CoSigner);
    assert_eq!(row, "given", "never handed over");
    let given = m.person_state(bob).unwrap().given.clone().unwrap();
    assert_eq!(given.word, GivenWord::Holder);
    assert!(m.kit_seeds(bob).is_empty());
    assert!(m.request().unwrap().seeds.iter().all(|s| s.letter != 'F'));
    assert_eq!(m.start_pack(bob).unwrap_err(), PackRefusal::NotNow);
    assert!(m.giving(bob).is_none());
    assert_eq!(
        m.held_since(bob).unwrap(),
        "bob holds this kit since 2026-12-20."
    );
    // PR6: the kit is gone. Bob has the only plate, so it cannot be made again (KP-73).
    let mut gone = model_of(&family_setup());
    let b = who(&gone, "bob");
    do_move(
        &mut gone,
        Move::Brought {
            person: b,
            seat: BOB,
        },
    );
    do_move(
        &mut gone,
        Move::Gone {
            person: b,
            how: GoneHow::Destroyed,
        },
    );
    let records = family_setup();
    let node = NodeView {
        state: "Not connected".to_owned(),
        tip: None,
        coins: None,
    };
    assert_eq!(
        page_lines(&records, &gone, b, &node, None),
        [
            "You have no plate of SEED F, so this kit cannot be made again. If bob's signing device still works, move the coins now to new wallets."
        ]
    );

    // Fay's bag from the first sitting: KP-14, and no card step.
    let mut m = family_model();
    let fay = who(&m, "fay");
    assert_eq!(m.old_bag_text(fay), None);
    assert_eq!(m.old_bag_cards_row(fay), None);
    do_move(
        &mut m,
        Move::InBox {
            person: fay,
            seat: FAY,
        },
    );
    do_move(
        &mut m,
        Move::OldBag {
            person: fay,
            sealed: true,
        },
    );
    assert_eq!(
        m.old_bag_text(fay).unwrap(),
        "Leave the bag sealed: do not open it. SEED E is in its own envelope outside the bag. When the second plate is checked, put it and this page in one envelope marked FAY, SECRET, and keep that envelope with the bag, never in it."
    );
    assert_eq!(
        m.old_bag_cards_row(fay),
        Some("cards: sealed in the first sitting, not looked at since")
    );
    do_move(&mut m, Move::PageMade { person: fay });
    let PackRefusal::Unmet(unmet) = m.start_pack(fay).unwrap_err() else {
        panic!("not the missing things");
    };
    assert_eq!(unmet, [Unmet::SeedPlate("1".into())], "no card is listed");
    read_check(&mut m, fay, entry(FAY, 'E'));
    let mut p = m.start_pack(fay).unwrap();
    pack_through(&mut p, &['E']);
    assert_eq!(
        close(&p).0[0],
        "Do not open the bag. Put the second seed plate, the page and a USB stick that holds a copy of Refugium Wallet in one envelope marked FAY, SECRET, and keep it with the bag. Type the number printed on the bag, or none:"
    );
}

/// Fay's and Hal's seeds as one heir: E at seat 1, H at seat 7.
fn fay_two() -> (KitsModel, usize) {
    let mut names = Names {
        by_seat: ["alice", "fay", "bob", "cara", "dan", "eve", "gus", "fay"]
            .iter()
            .enumerate()
            .map(|(s, n)| (u8::try_from(s).unwrap(), (*n).to_owned()))
            .collect(),
        owner: 0,
        one_person: Default::default(),
    };
    names.one_person.insert("fay".to_owned());
    let m = KitsModel::open(&setup(), seams(), Some(&names), false).expect("the page opens");
    let fay = who(&m, "fay");
    (m, fay)
}

const HAL: u8 = 7;

#[test]
fn kits_brought_pack() {
    for (boxed, letter, brought, never) in [(FAY, 'E', HAL, 'H'), (HAL, 'H', FAY, 'E')] {
        let (mut m, fay) = fay_two();
        do_move(
            &mut m,
            Move::InBox {
                person: fay,
                seat: boxed,
            },
        );
        do_move(
            &mut m,
            Move::Brought {
                person: fay,
                seat: brought,
            },
        );
        do_move(
            &mut m,
            Move::OldBag {
                person: fay,
                sealed: true,
            },
        );
        assert!(
            m.old_bag_text(fay)
                .unwrap()
                .contains(&format!("SEED {letter} is in its own envelope")),
            "{letter}"
        );
        read_check(&mut m, fay, entry(boxed, letter));
        do_move(&mut m, Move::PageMade { person: fay });
        let mut p = m.start_pack(fay).unwrap();
        let mut asked = vec![title(&p)];
        assert!(p.type_title(&format!("SEED {never}")).is_err());
        p.type_title(&format!("SEED {letter}")).unwrap();
        let Screen::SecondPlate(text) = p.screen() else {
            panic!("no KP-60: {:?}", p.screen());
        };
        asked.push(text.clone());
        p.answer(true);
        // One seed of the kit: the end comes now.
        let (texts, _) = close(&p);
        assert!(
            asked[1].contains(&format!("Is a SEED {letter} plate")),
            "{asked:?}"
        );
        assert_eq!(
            texts[1..],
            [format!(
                "Tell fay that you keep a plate of SEED {letter} too. It is not on the page, so that a thief does not learn it."
            )]
        );
        assert!(
            asked
                .iter()
                .chain(&texts)
                .all(|t| !t.contains(&format!("SEED {never}"))),
            "{asked:?} {texts:?}"
        );
        let mv = p.finish(&m, "none").unwrap();
        do_move(&mut m, mv);
        assert_eq!(m.yearly_look(&family_setup(), fay), None, "packed only");
        let mv = given(&m, &m.giving(fay).unwrap(), "fay");
        do_move(&mut m, mv);
        assert_eq!(m.yearly_look(&family_setup(), fay), None, "given today");
        let mut aged = family_setup();
        aged.push(record(KITS, long_ago(m.record().to_bytes())));
        assert!(
            model_of(&aged)
                .yearly_look(&family_setup(), fay)
                .unwrap()
                .starts_with("Look at fay's seal. [It is closed] [It is open or gone]")
        );
    }
}

#[test]
fn kits_brought_words() {
    // Bob's seeds at seats 2 and 3; the lowest is brought.
    let mut names = Names {
        by_seat: ["alice", "fay", "Bob", "Bob", "dan", "eve", "gus", "hal"]
            .iter()
            .enumerate()
            .map(|(s, n)| (u8::try_from(s).unwrap(), (*n).to_owned()))
            .collect(),
        owner: 0,
        one_person: Default::default(),
    };
    names.one_person.insert("bob".to_owned());
    let mut m = KitsModel::open(&setup(), seams(), Some(&names), false).expect("the page opens");
    let bob = who(&m, "Bob");
    do_move(
        &mut m,
        Move::Brought {
            person: bob,
            seat: BOB,
        },
    );
    let bob = ready(&mut m, "Bob", &[(3, 'C')]);
    pack(&mut m, bob, "", &['C']);
    assert_eq!(
        m.giving(bob).unwrap().text(),
        "Give it to Bob in person. Before Bob leaves, let Bob open it and read you the title of plate 1b. Type it:"
    );
    assert!(m.giving(bob).unwrap().answer(&m, "SEED F").is_err());
    assert!(m.giving(bob).unwrap().answer(&m, "SEED C").is_ok());

    // Both kept: plate 1, and both seeds are asked, seats rising.
    let mut m = KitsModel::open(&setup(), seams(), Some(&names), false).expect("the page opens");
    let bob = ready(&mut m, "Bob", &[(BOB, 'F'), (3, 'C')]);
    let mut p = m.start_pack(bob).unwrap();
    p.type_title("SEED F").unwrap();
    p.answer(false);
    assert!(
        title(&p).contains("Now fetch Bob's second seed plate."),
        "all are asked"
    );
    p.type_title("SEED C").unwrap();
    p.answer(true);
    assert!(matches!(p.screen(), Screen::PutBack(_)), "{:?}", p.screen());
    pack(&mut m, bob, "", &['F', 'C']);
    assert!(
        m.giving(bob)
            .unwrap()
            .text()
            .contains("the title of plate 1. ")
    );
}

/// KP-58a: another seed of the Refugium has the same letter.
#[test]
fn kits_pack_same_letter() {
    let shared = records(&held(SHARED_LETTER, true), Some(SHARED_LETTER.into()));
    let mut m = model_of(&shared);
    let bob = ready(&mut m, "bob", &[(1, 'A')]);
    let mut p = m.start_pack(bob).unwrap();
    p.type_title("SEED A").unwrap();
    assert_eq!(
        p.screen(),
        &Screen::Envelope(
            "al/ice&co's seed plate has the same title. Did this one come out of the envelope marked BOB, SECRET? [Yes] [No, or not sure]".into()
        )
    );
    p.answer(false);
    assert_eq!(
        p.screen(),
        &Screen::DoNotPack(
            "Do not pack it. On the offline computer run the kit sitting for bob again, choose have, and type this plate as the second copy.".into()
        )
    );
    assert!(p.finish(&m, "").is_err());
    let mut p = m.start_pack(bob).unwrap();
    p.type_title("SEED A").unwrap();
    p.answer(true);
    assert!(matches!(p.screen(), Screen::SecondPlate(_)));
}
/// What `mr upgrade` printed for a shared path (public test seeds, signet), as kits_gaps holds it.
const SHARED_LETTER: &str = include_str!("fixtures/kits_gaps/shared_letter.txt");
const KEYS: &str = include_str!("fixtures/kits_gaps/keys.txt");

/// One wallet as Restore holds it.
struct Held {
    card: Vec<String>,
    /// Plates without a label; `with` fingerprint or as `--privacy-preserving` makes them.
    plates: Vec<String>,
    checks: Vec<String>,
}

fn held(print: &str, with: bool) -> Held {
    let mut card: Vec<String> = print
        .lines()
        .filter_map(|l| l.strip_prefix("  "))
        .filter(|l| l.starts_with("mr1"))
        .map(str::to_owned)
        .collect();
    let mut seen = Vec::new();
    card.retain(|c| {
        !seen.contains(c) && {
            seen.push(c.clone());
            true
        }
    });
    let decoded = mr_codec::chunked::decode_strings(&card, Network::Signet).unwrap();
    let (mut held, mut xs) = (vec![], vec![]);
    for line in KEYS.lines() {
        // `@0 [fp/path]xpub`
        let (origin, xpub) = line.split_once('[').unwrap().1.split_once(']').unwrap();
        let (fp, path) = origin.split_once('/').unwrap();
        let x: Xpub = xpub.parse().unwrap();
        let path: DerivationPath = path.parse().unwrap();
        let fp: Fingerprint = fp.parse().unwrap();
        held.push((with.then_some(fp), path));
        xs.push(x);
    }
    // Each plate names the wallet that all the keys make.
    let ties =
        mr_codec::ties::CardTies::of_card_with(&decoded, &|i| xs.get(usize::from(i)).copied())
            .unwrap();
    let plates: Vec<String> = (0u8..)
        .zip(held.into_iter().zip(&xs))
        .map(|(i, ((fp, path), x))| {
            let k = mk_codec::KeyCard::new(ties.for_seat(i), fp, path, *x);
            mk_codec::encode(&k).unwrap().join(" ")
        })
        .collect();
    let id = decoded.set_id();
    let checks = (0..xs.len())
        .map(|i| {
            let sc = mr_codec::render::seat_check_xpubs(id.as_bytes(), i as u8, &xs);
            format!("{}:@{i}={sc}", id.to_hex())
        })
        .collect();
    Held {
        card,
        plates,
        checks,
    }
}

fn records(h: &Held, notes: Option<String>) -> Vec<Record> {
    let digest = mr_codec::chunked::decode_strings(&h.card, Network::Signet)
        .unwrap()
        .digest()
        .to_hex();
    let mut v = vec![
        record(CARD_TEXT, h.card.join("\n")),
        record(CARD_DIGEST, digest),
        record(NETWORK, "signet"),
    ];
    v.extend(h.plates.iter().map(|p| record(PLATE, p.clone())));
    v.extend(h.checks.iter().map(|c| record(SEAT_CHECK, c.clone())));
    v.extend(notes.map(|n| record(KIT_NOTES, n)));
    v
}

const NOT_THIS: &str =
    "That is not what is on this kit. Is this the right bag? Do not give it yet.";

/// What `mr upgrade` printed for three seeds of one letter on the same keys (public, signet).
const THREE_A: &str = include_str!("fixtures/kits_care/three_a_card.txt");

/// The shared-letter card (seats 0 and 1 are SEED A, seat 2 SEED C), its seats named.
fn shared_people(by_seat: [&str; 3], owner: u8) -> KitsModel {
    people_of_print(SHARED_LETTER, by_seat, owner)
}

fn people_of_print(print: &str, by_seat: [&str; 3], owner: u8) -> KitsModel {
    let mut names = Names {
        by_seat: (0..).zip(by_seat.map(str::to_owned)).collect(),
        owner,
        one_person: Default::default(),
    };
    for (i, n) in by_seat.iter().enumerate() {
        if by_seat[..i].contains(n) {
            names.one_person.insert((*n).to_owned());
        }
    }
    let records = records(&held(print, true), None);
    KitsModel::open(&records, seams(), Some(&names), false).expect("the page opens")
}

/// Another person has the letter too: KP-58a stays, and a twin is asked KP-58c after it.
#[test]
fn kits_three_seeds_one_letter() {
    let envelope = |other: &str, name: &str| {
        format!(
            "{other}'s seed plate has the same title. Did this one come out of the envelope marked {name}, SECRET? [Yes] [No, or not sure]"
        )
    };
    let twin = "bob has two different seeds with the title SEED A. Are both plates in front of you, and are their words different? [Yes] [No, or not sure]";
    let mut m = people_of_print(THREE_A, ["bob", "cara", "bob"], 1);
    let bob = ready(&mut m, "bob", &[(0, 'A'), (2, 'A')]);
    let cara = ready(&mut m, "cara", &[(1, 'A')]);

    // Every envelope question bob is asked, answering yes but to the one at `no`.
    let asked = |no: Option<usize>| {
        let mut p = m.start_pack(bob).unwrap();
        let mut texts = Vec::new();
        loop {
            match p.screen().clone() {
                Screen::Title { .. } => p.type_title("SEED A").unwrap(),
                Screen::Envelope(t) => {
                    texts.push(t);
                    p.answer(no != Some(texts.len() - 1));
                }
                Screen::SecondPlate(_) => p.answer(true),
                _ => break,
            }
        }
        (texts, p)
    };
    let of_cara = envelope("cara", "BOB");
    assert_eq!(asked(None).0, [of_cara.as_str(), &of_cara, twin]);
    assert!(matches!(asked(None).1.screen(), Screen::Close { .. }));
    for no in 0..3 {
        let p = asked(Some(no)).1;
        assert_eq!(
            p.screen(),
            &Screen::DoNotPack(
                "Do not pack it. On the offline computer run the kit sitting for bob again, choose have, and type this plate as the second copy.".into()
            ),
            "{no}"
        );
        assert!(p.finish(&m, "").is_err());
    }
    assert_eq!(m.state(bob), Some(State::ReadyToPack));

    let mut p = m.start_pack(cara).unwrap();
    p.type_title("SEED A").unwrap();
    assert_eq!(p.screen(), &Screen::Envelope(envelope("bob", "CARA")));
}

/// Pack a pouch, answering yes to every question.
fn pouch(m: &mut KitsModel, person: usize) {
    let mut p = m.start_pack(person).unwrap();
    loop {
        match p.screen().clone() {
            Screen::Title { seat, .. } => {
                let letter = if seat == 2 { 'C' } else { 'A' };
                p.type_title(&format!("SEED {letter}")).unwrap();
            }
            Screen::Envelope(_) | Screen::SecondPlate(_) => p.answer(true),
            _ => break,
        }
    }
    let mv = p.finish(m, "").unwrap();
    do_move(m, mv);
}

#[test]
fn kits_give_shared_letter() {
    // Two co-signers, both SEED A.
    let mut m = shared_people(["dan", "bob", "cara"], 2);
    let bob = ready(&mut m, "bob", &[(1, 'A')]);
    pouch(&mut m, bob);
    let g = m.giving(bob).unwrap();
    assert_eq!(
        g.answer(&m, "SEED C").unwrap_err(),
        NOT_THIS,
        "before KP-64a"
    );
    let Ok(Answered::Question(next)) = g.answer(&m, "SEED A") else {
        panic!("given after the title alone: {:?}", g.answer(&m, "SEED A"));
    };
    assert_eq!(
        next.text(),
        "dan's seed plate has the same title. Let bob read you whose kit the first line of the page names. Type that name:"
    );
    assert_eq!(next.answer(&m, "dan").unwrap_err(), NOT_THIS);
    assert_eq!(m.state(bob), Some(State::Packed));
    assert_eq!(
        next.answer(&m, "abandon abandon abandon abandon abandon abandon")
            .unwrap_err(),
        refugium_view::field_guard::SEED_RULE_TEXT
    );
    let mv = given(&m, &next, " BOB ");
    assert_eq!(
        mv,
        Move::Given {
            person: bob,
            word: GivenWord::Title
        }
    );
    do_move(&mut m, mv);
    assert_eq!(m.state(bob), Some(State::Given));

    // No shared letter: the title alone.
    let mut m = family_model();
    let bob = ready(&mut m, "bob", &[(BOB, 'F')]);
    pack(&mut m, bob, "", &['F']);
    given(&m, &m.giving(bob).unwrap(), "SEED F");

    // One person with two seeds of one letter: no KP-64a.
    let mut m = shared_people(["al", "al", "cara"], 2);
    let al = ready(&mut m, "al", &[(0, 'A'), (1, 'A')]);
    pouch(&mut m, al);
    given(&m, &m.giving(al).unwrap(), "SEED A");

    // The lowest plate in the kit decides: with all seeds kept it is SEED A.
    let mut m = shared_people(["al", "bob", "al"], 1);
    let al = ready(&mut m, "al", &[(0, 'A'), (2, 'C')]);
    pouch(&mut m, al);
    let Ok(Answered::Question(next)) = m.giving(al).unwrap().answer(&m, "SEED A") else {
        panic!("no KP-64a");
    };
    assert!(
        next.text()
            .starts_with("bob's seed plate has the same title.")
    );
    // A brought seed does not: SEED C is the plate asked.
    let mut m = shared_people(["al", "bob", "al"], 1);
    let al = who(&m, "al");
    do_move(
        &mut m,
        Move::Brought {
            person: al,
            seat: 0,
        },
    );
    let al = ready(&mut m, "al", &[(2, 'C')]);
    pouch(&mut m, al);
    given(&m, &m.giving(al).unwrap(), "SEED C");
}

/// KP-66 broke the seal of an old bag: its cards are looked at again.
#[test]
fn kits_oldbag_unpack_checks_the_cards() {
    let mut m = family_model();
    let fay = who(&m, "fay");
    do_move(
        &mut m,
        Move::InBox {
            person: fay,
            seat: FAY,
        },
    );
    do_move(
        &mut m,
        Move::OldBag {
            person: fay,
            sealed: true,
        },
    );
    // Cards ticked for another bag than the old one.
    tick(&mut m, fay, 0);
    read_check(&mut m, fay, entry(FAY, 'E'));
    do_move(&mut m, Move::PageMade { person: fay });
    pack(&mut m, fay, "B9", &['E']);
    do_move(&mut m, Move::Unpack { person: fay });
    let state = m.person_state(fay).unwrap();
    assert!(state.ticks.iter().all(|t| !t), "{:?}", state.ticks);
    assert_eq!(state.page, None);
    assert_eq!(m.old_bag_cards_row(fay), None);
    let mut all: Vec<Unmet> = (1..=m.cards(fay).len()).map(Unmet::Card).collect();
    all.push(Unmet::Page);
    assert_eq!(m.start_pack(fay).unwrap_err(), PackRefusal::Unmet(all));
    tick(&mut m, fay, 0);
    do_move(&mut m, Move::PageMade { person: fay });
    let mut p = m.start_pack(fay).unwrap();
    pack_through(&mut p, &['E']);
    assert!(close(&p).0[0].starts_with("Put every plate, every card"));

    // A bag that was not an old one keeps its ticks and its page.
    let mut m = family_model();
    let fay = ready(&mut m, "fay", &[(FAY, 'E')]);
    pack(&mut m, fay, "B9", &['E']);
    do_move(&mut m, Move::Unpack { person: fay });
    assert_eq!(m.state(fay), Some(State::ReadyToPack));
}

/// The page says where a plate is: "in the box" after "has it", and the other way round, needs a
/// new page. The same answer again keeps it.
#[test]
fn kits_a_moved_plate_needs_a_new_page() {
    let in_box = |person| Move::InBox { person, seat: 0 };
    let brought = |person| Move::Brought { person, seat: 0 };
    for (first, then) in [
        (brought as fn(usize) -> Move, in_box as fn(usize) -> Move),
        (in_box, brought),
    ] {
        let mut m = shared_people(["al", "bob", "al"], 1);
        let al = who(&m, "al");
        do_move(&mut m, first(al));
        do_move(&mut m, Move::PageMade { person: al });
        do_move(&mut m, first(al));
        let made = |m: &KitsModel| m.person_state(al).unwrap().page.is_some();
        assert!(made(&m), "the same answer keeps the page");
        do_move(&mut m, then(al));
        assert!(!made(&m), "the page names the plate's old place");
    }
}

#[test]
fn kits_owner_is_not_told() {
    let mut m = family_model();
    let alice = ready(&mut m, "alice", &[(0, 'O')]);
    let mut p = m.start_pack(alice).unwrap();
    pack_through(&mut p, &['O']);
    assert!(close(&p).0.iter().all(|t| !t.starts_with("Tell ")));
}

/// Bag numbers are compared without case, spaces and hyphens, and stored as typed.
#[test]
fn kits_give_bag_number_form() {
    let mut m = family_model();
    let fay = ready(&mut m, "fay", &[(FAY, 'E')]);
    pack(&mut m, fay, " ab 12-c ", &['E']);
    assert_eq!(
        m.person_state(fay).unwrap().packed.clone().unwrap().bag,
        "ab 12-c"
    );
    let g = m.giving(fay).unwrap();
    assert!(g.answer(&m, "AB12D").is_err());
    assert!(g.answer(&m, " - ").is_err());
    given(&m, &g, "AB12C");
    given(&m, &g, "a b-1 2c");
}

/// KP-59 for the person's own other seed plate.
#[test]
fn kits_pack_other_seed_title() {
    let (mut m, _) = fay_two();
    let fay = ready(&mut m, "fay", &[(FAY, 'E'), (HAL, 'H')]);
    let mut p = m.start_pack(fay).unwrap();
    assert_eq!(
        p.type_title("seed h").unwrap_err(),
        "That is fay's plate of SEED H. The plate of SEED E is needed now."
    );
    assert_eq!(
        p.type_title("SEED B").unwrap_err(),
        "That is not fay's seed plate. It should say SEED E: DEVICE."
    );
}

/// KP-61 names the seeds whose second plate is missing, for a kit of several seeds.
#[test]
fn kits_pack_one_plate_named() {
    let put_back = |answers: [bool; 2]| {
        let (mut m, _) = fay_two();
        let fay = ready(&mut m, "fay", &[(FAY, 'E'), (HAL, 'H')]);
        let mut p = m.start_pack(fay).unwrap();
        for (letter, yes) in ['E', 'H'].into_iter().zip(answers) {
            p.type_title(&format!("SEED {letter}")).unwrap();
            p.answer(yes);
        }
        match p.screen() {
            Screen::PutBack(t) => t.clone(),
            s => panic!("{s:?}"),
        }
    };
    assert_eq!(
        put_back([true, false]),
        "Put them back in your backup box. fay's kit needs a second plate of SEED H."
    );
    assert_eq!(
        put_back([false, false]),
        "Put them back in your backup box. fay's kit needs a second plate of SEED E and SEED H."
    );

    // A kit of one seed (the other brought): one plate was fetched.
    let (mut m, fay) = fay_two();
    do_move(
        &mut m,
        Move::Brought {
            person: fay,
            seat: HAL,
        },
    );
    let fay = ready(&mut m, "fay", &[(FAY, 'E')]);
    let mut p = m.start_pack(fay).unwrap();
    p.type_title("SEED E").unwrap();
    p.answer(false);
    assert_eq!(
        p.screen(),
        &Screen::PutBack("Put it back in your backup box. fay's kit needs a second plate.".into())
    );
}

/// A record that changed while the questions were open makes no move.
#[test]
fn kits_pack_changed_kit_starts_again() {
    const CHANGED: &str = "This kit has changed since you started. Start again.";
    let paper = SeedEntry {
        copy: "paper".into(),
        ..entry(BOB, 'F')
    };

    // While packing: another check file of the seed.
    let mut m = family_model();
    let bob = ready(&mut m, "bob", &[(BOB, 'F')]);
    let mut p = m.start_pack(bob).unwrap();
    pack_through(&mut p, &['F']);
    read_check(&mut m, bob, paper);
    assert_eq!(p.finish(&m, ""), Err(Some(CHANGED.to_owned())));

    // While giving: the bag unpacked and packed with another number.
    let mut m = family_model();
    let fay = ready(&mut m, "fay", &[(FAY, 'E')]);
    pack(&mut m, fay, "A7", &['E']);
    let g = m.giving(fay).unwrap();
    do_move(&mut m, Move::Unpack { person: fay });
    pack(&mut m, fay, "B8", &['E']);
    assert_eq!(g.answer(&m, "A7").unwrap_err(), CHANGED);

    // While giving: the kit is said to be destroyed, the bag as it was.
    let mut m = family_model();
    let fay = ready(&mut m, "fay", &[(FAY, 'E')]);
    pack(&mut m, fay, "A7", &['E']);
    let g = m.giving(fay).unwrap();
    let packed = m.person_state(fay).unwrap().packed.clone();
    do_move(
        &mut m,
        Move::Gone {
            person: fay,
            how: GoneHow::Destroyed,
        },
    );
    assert_eq!(m.person_state(fay).unwrap().packed, packed);
    assert_eq!(g.answer(&m, "A7").unwrap_err(), CHANGED);

    // Between the two questions of a pouch.
    let mut m = shared_people(["dan", "bob", "cara"], 2);
    let bob = ready(&mut m, "bob", &[(1, 'A')]);
    pouch(&mut m, bob);
    let Ok(Answered::Question(next)) = m.giving(bob).unwrap().answer(&m, "SEED A") else {
        panic!("no KP-64a");
    };
    do_move(&mut m, Move::Unpack { person: bob });
    assert_eq!(next.answer(&m, "bob").unwrap_err(), CHANGED);
}

/// KP-58c: one person with two seeds of one letter.
#[test]
fn kits_pack_two_seeds_one_letter() {
    let mut m = shared_people(["al", "al", "cara"], 2);
    let al = ready(&mut m, "al", &[(0, 'A'), (1, 'A')]);
    let at_second = |m: &KitsModel| {
        let mut p = m.start_pack(al).unwrap();
        // No other person has SEED A: no KP-58a, at either seed.
        p.type_title("SEED A").unwrap();
        assert!(
            matches!(p.screen(), Screen::SecondPlate(_)),
            "{:?}",
            p.screen()
        );
        p.answer(true);
        p.type_title("SEED A").unwrap();
        p
    };
    let mut p = at_second(&m);
    assert_eq!(
        p.screen(),
        &Screen::Envelope(
            "al has two different seeds with the title SEED A. Are both plates in front of you, and are their words different? [Yes] [No, or not sure]".into()
        )
    );
    p.answer(false);
    assert_eq!(
        p.screen(),
        &Screen::DoNotPack(
            "Do not pack it. On the offline computer run the kit sitting for al again, choose have, and type this plate as the second copy.".into()
        )
    );
    let mut p = at_second(&m);
    p.answer(true);
    assert!(matches!(p.screen(), Screen::SecondPlate(_)));
}

/// A plate's title does not say which of two seeds with one letter it is, so the box is asked for
/// a plate with the same words: for each seed of one person, and beside another person's.
#[test]
fn kits_pack_asks_for_the_own_plate_of_each_seed() {
    const FIRST: &str = "Look in your backup box. More than one seed has the title SEED A, so compare the words. Is a plate with the same words as the plate you just read still there too? [Yes, two plates exist] [No, this is the only one]";
    const NEXT: &str = "Take the next SEED A plate of al, one whose words you have not looked for yet, and look in your backup box. Is a plate with the same words as that plate still there too? [Yes, two plates exist] [No, this is the only one]";
    let ask = |p: &mut Packing| {
        p.type_title("SEED A").unwrap();
        if matches!(p.screen(), Screen::Envelope(_)) {
            p.answer(true);
        }
        match p.screen() {
            Screen::SecondPlate(text) => text.clone(),
            other => panic!("no question for the box: {other:?}"),
        }
    };
    // One person, two seeds: yes for one of them and no for the other packs nothing.
    let mut m = shared_people(["al", "al", "cara"], 2);
    let al = ready(&mut m, "al", &[(0, 'A'), (1, 'A')]);
    for (first, next) in [(true, false), (false, true)] {
        let mut p = m.start_pack(al).unwrap();
        assert_eq!(ask(&mut p), FIRST);
        p.answer(first);
        assert_eq!(ask(&mut p), NEXT);
        p.answer(next);
        assert!(matches!(p.screen(), Screen::PutBack(_)), "{:?}", p.screen());
        assert!(p.finish(&m, "").is_err());
    }
    // Two people, a seed each: the other's plate in the box is not this one's.
    let mut m = shared_people(["dan", "bob", "cara"], 2);
    let bob = ready(&mut m, "bob", &[(1, 'A')]);
    let mut p = m.start_pack(bob).unwrap();
    assert_eq!(ask(&mut p), FIRST);
}

/// Two seeds of one letter: the plates lacking are named by their seats.
#[test]
fn kits_pack_two_of_a_letter_show_seats() {
    let mut m = shared_people(["al", "al", "al"], 2);
    let al = ready(&mut m, "al", &[(0, 'A'), (1, 'A'), (2, 'C')]);
    let mut p = m.start_pack(al).unwrap();
    assert_eq!(
        p.type_title("SEED C").unwrap_err(),
        "SEED C is the title of another plate of al. The plate of SEED A is needed now."
    );
    let mut asked = Vec::new();
    for letter in ['A', 'A', 'C'] {
        p.type_title(&format!("SEED {letter}")).unwrap();
        // KP-58c, at a twin.
        if matches!(p.screen(), Screen::Envelope(_)) {
            p.answer(true);
        }
        let Screen::SecondPlate(text) = p.screen() else {
            panic!("no KP-60: {:?}", p.screen());
        };
        asked.push(text.clone());
        p.answer(false);
    }
    // No seat is on a plate: the twins are asked for by their words.
    assert!(!asked.concat().contains("seat @"), "{asked:?}");
    assert!(asked[0].contains("compare the words"), "{asked:?}");
    assert!(asked[1].contains("the next SEED A plate"), "{asked:?}");
    assert!(asked[2].contains("Is a SEED C plate still"), "{asked:?}");
    assert_eq!(
        p.screen(),
        &Screen::PutBack(
            "Put them back in your backup box. al's kit needs a second plate of SEED A, seat @0, SEED A, seat @1 and SEED C."
                .into()
        )
    );
}

/// Two or three seeds of one letter of one person, each grown from a root or from its own plate, in
/// every order: each question's exact text, no two questions can be answered with one plate, and
/// the plate that lacks is named by its seat only where the question and the answer say which it is.
#[test]
fn rw388_kits_kp60_root_and_plate_twins() {
    // None grows from a root: the question for the first plate, and for a later one.
    const FIRST: &str = "Look in your backup box. More than one seed has the title SEED A, so compare the words. Is a plate with the same words as the plate you just read still there too? [Yes, two plates exist] [No, this is the only one]";
    const NEXT: &str = "Take the next SEED A plate of al, one whose words you have not looked for yet, and look in your backup box. Is a plate with the same words as that plate still there too? [Yes, two plates exist] [No, this is the only one]";
    // Several grow from a root: nothing says which of them is at which seat.
    const ROOTS: &str = "In the kit sittings of al you typed a root plate for more than one SEED A, and each may have no plate of its own in your box. Choose one of those whose root plate you have not looked for yet. Is that root plate still in your backup box? [Yes, it is there] [No]";
    // One does, or several do, and several have a plate of their own.
    const OWN_NEXT: &str = "Take a SEED A plate of al for which you typed a SEED A plate in the kit sitting, not a root plate, one whose words you have not looked for yet. A SEED A plate for which you typed a root plate does not count here. If you cannot tell which plates those are, choose No. Look in your backup box. Is a plate with the same words as the plate you took still there too? [Yes, two plates exist] [No, or not sure]";
    let (first, next) = (|| FIRST.to_owned(), || NEXT.to_owned());
    let (roots, more) = (|| ROOTS.to_owned(), || OWN_NEXT.to_owned());
    // The only one that grows from a root.
    let root = |s: u8| {
        format!(
            "SEED A, seat @{s} grows from a root plate and may have no plate of its own in your box. Is that root plate still in your backup box? [Yes, it is there] [No]"
        )
    };
    // The only one with a plate of its own, beside one that grows from a root.
    let own = |s: u8| {
        format!(
            "Take al's plate of SEED A, seat @{s}: the one for which you typed a SEED A plate in the kit sitting, not a root plate. A SEED A plate for which you typed a root plate does not count here. If you cannot tell which plate that is, choose No. Look in your backup box. Is a plate with the same words as the plate you took still there too? [Yes, two plates exist] [No, or not sure]"
        )
    };
    // `R`: grown from a root; `P`: its own plate. The letter in place `n` is the seed at seat @n.
    let table: [(&str, Vec<String>); 12] = [
        ("PP", vec![first(), next()]),
        ("RP", vec![root(0), own(1)]),
        ("PR", vec![own(0), root(1)]),
        ("RR", vec![roots(), roots()]),
        ("PPP", vec![first(), next(), next()]),
        ("RPP", vec![root(0), more(), more()]),
        ("PRP", vec![more(), root(1), more()]),
        ("PPR", vec![more(), more(), root(2)]),
        ("RRP", vec![roots(), roots(), own(2)]),
        ("RPR", vec![roots(), own(1), roots()]),
        ("PRR", vec![own(0), roots(), roots()]),
        ("RRR", vec![roots(), roots(), roots()]),
    ];

    /// The seats whose plate, or root plate, a truthful holder may take for `question`, after
    /// `taken`.
    fn fits(question: &str, origins: &str, taken: &[u8]) -> Vec<u8> {
        let named = |rest: &str| -> u8 {
            let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
            digits.parse().unwrap()
        };
        let free = (0u8..)
            .zip(origins.chars())
            .filter(|(s, _)| !taken.contains(s));
        let of = |kind: char| -> Vec<u8> {
            free.clone()
                .filter(|(_, o)| *o == kind)
                .map(|(s, _)| s)
                .collect()
        };
        if let Some(rest) = question.strip_prefix("SEED A, seat @") {
            assert!(question.contains("grows from a root plate and may have"));
            of('R').into_iter().filter(|s| *s == named(rest)).collect()
        } else if question.contains("whose root plate you have not looked for yet") {
            of('R')
        } else if let Some(rest) = question.strip_prefix("Take al's plate of SEED A, seat @") {
            // Told by what it is not, so the seat must be the only one that is so.
            let may = of('P');
            assert_eq!(may, [named(rest)], "{origins}: {question}");
            may
        } else if question
            .starts_with("Take a SEED A plate of al for which you typed a SEED A plate")
        {
            of('P')
        } else {
            assert!(
                question.contains("the plate you just read")
                    || question.contains("one whose words you have not looked for yet"),
                "{question}"
            );
            assert!(!origins.contains('R'), "{origins}: {question}");
            of('P')
        }
    }

    /// Every way a truthful holder can choose plates: the seed taken for each question.
    fn choices(questions: &[String], origins: &str, taken: &mut Vec<u8>, out: &mut Vec<Vec<u8>>) {
        let Some(question) = questions.get(taken.len()) else {
            out.push(taken.clone());
            return;
        };
        let may = fits(question, origins, taken);
        assert!(!may.is_empty(), "{origins}: nothing left for {question}");
        for seat in may {
            taken.push(seat);
            choices(questions, origins, taken, out);
            taken.pop();
        }
    }

    fn opened(seats: &[(u8, char)], origins: &str) -> (KitsModel, usize) {
        let mut m = if seats.len() == 2 {
            shared_people(["al", "al", "cara"], 2)
        } else if seats.iter().any(|(_, l)| *l == 'C') {
            shared_people(["al", "al", "al"], 2)
        } else {
            people_of_print(THREE_A, ["al", "al", "al"], 0)
        };
        let al = who(&m, "al");
        for (&(seat, letter), origin) in seats.iter().zip(origins.chars()) {
            let from = if origin == 'R' { "root" } else { "plate" };
            read_check(
                &mut m,
                al,
                SeedEntry {
                    from: from.into(),
                    ..entry(seat, letter)
                },
            );
        }
        tick(&mut m, al, 0);
        do_move(&mut m, Move::PageMade { person: al });
        (m, al)
    }

    /// Pack, answering the second-plate questions with `yes` in turn: the questions, and the end.
    fn run(m: &KitsModel, al: usize, seats: &[(u8, char)], yes: &[bool]) -> (Vec<String>, Screen) {
        let mut p = m.start_pack(al).unwrap();
        let mut asked = Vec::new();
        let mut at = 0;
        loop {
            match p.screen().clone() {
                Screen::Title { .. } => {
                    let letter = seats[at].1;
                    p.type_title(&format!("SEED {letter}")).unwrap();
                }
                Screen::Envelope(_) => p.answer(true),
                Screen::SecondPlate(text) => {
                    asked.push(text);
                    p.answer(yes[at]);
                    at += 1;
                }
                end => return (asked, end),
            }
        }
    }

    for (origins, want) in &table {
        // The record knows what was typed in the sitting, not whether a seed grows from a root.
        for q in want
            .iter()
            .filter(|q| q.starts_with("Take") && origins.contains('R'))
        {
            assert!(!q.contains("grow"), "{origins}: {q}");
            assert!(
                q.contains("choose No.") && q.ends_with("[No, or not sure]"),
                "{q}"
            );
        }
        let n = origins.len();
        let seats: Vec<(u8, char)> = (0..n as u8).map(|s| (s, 'A')).collect();
        let (m, al) = opened(&seats, origins);
        let (asked, end) = run(&m, al, &seats, &vec![true; n]);
        assert_eq!(&asked, want, "{origins}");
        assert!(matches!(end, Screen::Close { .. }), "{origins}: {end:?}");
        let mut paths = Vec::new();
        choices(&asked, origins, &mut Vec::new(), &mut paths);
        assert!(!paths.is_empty(), "{origins}");
        // Every box (bit `s`: the second plate, or the root, of the seed at seat @s is there) and
        // every choice: a seat that is named as lacking does lack.
        for held in 0u8..1 << n {
            for path in &paths {
                let yes: Vec<bool> = path.iter().map(|s| held & (1 << s) != 0).collect();
                let (_, end) = run(&m, al, &seats, &yes);
                match end {
                    Screen::Close { .. } => assert!(yes.iter().all(|y| *y), "{origins}"),
                    Screen::PutBack(text) => {
                        assert!(yes.iter().any(|y| !*y), "{origins}");
                        for s in 0..n as u8 {
                            if text.contains(&format!("seat @{s}")) {
                                assert_eq!(held & (1 << s), 0, "{origins} {path:?}: {text}");
                            }
                        }
                    }
                    end => panic!("{origins}: {end:?}"),
                }
            }
        }
    }

    // What is said when something lacks: the answers in the order of the questions.
    const WHICH: &str = " Compare the words to find which your box has none for.";
    let lacks = |seeds: &str| {
        format!("Put them back in your backup box. al's kit needs a second plate of {seeds}.")
    };
    let unsure = |seeds: &str| lacks(seeds) + WHICH;
    let two = [(0, 'A'), (1, 'A')];
    let three = [(0, 'A'), (1, 'A'), (2, 'A')];
    let with_c = [(0, 'A'), (1, 'A'), (2, 'C')];
    let (y, n) = (true, false);
    type Case<'a> = (&'a str, &'a [(u8, char)], &'a [bool], String);
    let cases: [Case; 11] = [
        ("PP", &two, &[y, n], unsure("one of the SEED A plates")),
        (
            "PP",
            &two,
            &[n, n],
            lacks("SEED A, seat @0 and SEED A, seat @1"),
        ),
        ("RP", &two, &[n, y], lacks("SEED A, seat @0")),
        ("RP", &two, &[y, n], lacks("SEED A, seat @1")),
        ("PR", &two, &[n, y], lacks("SEED A, seat @0")),
        ("RR", &two, &[y, n], unsure("one of the SEED A plates")),
        (
            "PPP",
            &three,
            &[n, y, n],
            unsure("two of the SEED A plates"),
        ),
        (
            "RPP",
            &three,
            &[n, y, n],
            unsure(
                "SEED A, seat @0 and one of the SEED A plates for which you typed no root plate",
            ),
        ),
        (
            "RRP",
            &three,
            &[y, n, n],
            unsure("one of the SEED A plates for which you typed a root plate and SEED A, seat @2"),
        ),
        (
            "RRR",
            &three,
            &[n, y, n],
            unsure("two of the SEED A plates"),
        ),
        (
            "PPP",
            &with_c,
            &[y, n, n],
            unsure("one of the SEED A plates and SEED C"),
        ),
    ];
    for (origins, seats, yes, want) in cases {
        let (m, al) = opened(seats, origins);
        let (_, end) = run(&m, al, seats, yes);
        assert_eq!(end, Screen::PutBack(want), "{origins} {yes:?}");
    }

    // Seeds of two letters grow from a root: a question counts only those of its plate's letter.
    let root_c = || {
        "SEED C grows from a root plate and may have no plate of its own in your box. Is that root plate still in your backup box? [Yes, it is there] [No]"
            .to_owned()
    };
    for (origins, want) in [
        ("RPR", [root(0), own(1), root_c()]),
        ("PRR", [own(0), root(1), root_c()]),
        ("RRR", [roots(), roots(), root_c()]),
    ] {
        let (m, al) = opened(&with_c, origins);
        let (asked, end) = run(&m, al, &with_c, &[y, y, y]);
        assert_eq!(asked, want, "{origins} with SEED C");
        assert!(matches!(end, Screen::Close { .. }), "{origins}: {end:?}");
    }
}
