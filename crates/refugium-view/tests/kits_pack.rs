//! Pack and give (plan PR4; spec 9.1 and 9.2). Signet test keys only.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support {
    #[allow(dead_code)]
    pub mod family;
    pub mod kits;
}

use refugium_view::kits::KitsModel;
use refugium_view::kits::moves::Move;
use refugium_view::kits::pack::{Answered, Giving, PackRefusal, Packing, Screen, Unmet};
use refugium_view::kits::people::Names;
use refugium_view::kits::record::{Form, GivenWord, Pack, Role, SeedEntry};
use refugium_view::kits::states::State;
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
        code: "AF6E-5FA4".into(),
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
fn given(g: &Giving, typed: &str) -> Move {
    match g.answer(typed) {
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
    let mv = p.finish(bag).unwrap();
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
        unmet[0].text().unwrap(),
        "Plate 1 has not been checked. A bag you cannot look into later must be right today."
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
        unmet[0].text().unwrap(),
        format!(
            "Plate {last} has not been checked. A bag you cannot look into later must be right today."
        )
    );

    // A missing page and a passphrase not arranged are named; the spec gives them no line.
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
    assert_eq!(Unmet::Page.text(), None);
    assert_eq!(Unmet::Arranged.text(), None);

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
    assert!(p.finish("").is_err(), "no packing at a question");
    // No: KP-61, S5, nothing marked.
    p.answer(false);
    assert_eq!(
        p.screen(),
        &Screen::PutBack("Put it back in your backup box. bob's kit needs a second plate.".into())
    );
    assert!(p.finish("").is_err());
    assert_eq!(m.record(), &before);
    assert_eq!(m.state(bob), Some(State::ReadyToPack));

    // [I cannot find it] ends it and marks nothing.
    let mut p = m.start_pack(bob).unwrap();
    p.cannot_find();
    assert_eq!(p.screen(), &Screen::CannotFind);
    assert!(p.finish("").is_err());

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
    let mv = p.finish("").unwrap();
    do_move(&mut m, mv);
    assert_eq!(m.state(bob), Some(State::Packed));
    assert_eq!(m.unpack_question(bob), None, "a pouch has no seal");
    let g = m.giving(bob).unwrap();
    assert_eq!(
        g.text(),
        "Give it to bob in person. Before bob leaves, let bob open it and read you the title of plate 1. Type it:"
    );
    assert_eq!(
        g.answer("SEED C").unwrap_err(),
        "That is not what is on this kit. Is this the right bag? Do not give it yet."
    );
    assert_eq!(
        g.answer("seed f: device").unwrap(),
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
    assert_eq!(p.finish("  "), Err(None), "the number is not typed");
    assert_eq!(
        p.finish("ms1qpzry9x8gf2tvdw0s3jn54khce6mua7l"),
        Err(Some(refugium_view::field_guard::SEED_RULE_TEXT.to_owned()))
    );
    let mv = p.finish(" 4471-09 ").unwrap();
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
        g.answer("4471-08").unwrap_err(),
        "That is not what is on this kit. Is this the right bag? Do not give it yet."
    );
    assert_eq!(m.state(fay), Some(State::Packed));
    assert_eq!(m.held_since(fay), None);
    let mv = given(&g, "4471-09");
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
    assert!(g.answer("none").is_err());
    assert!(g.answer(" FAY ").is_ok());

    // The owner's own set is kept and never given.
    let mut m = family_model();
    let alice = ready(&mut m, "alice", &[(0, 'O')]);
    let mut p = m.start_pack(alice).unwrap();
    pack_through(&mut p, &['O']);
    let (texts, how) = close(&p);
    assert_eq!(how, Pack::Pouch);
    assert_eq!(texts[1], "Keep it in another place than your box.");
    let mv = p.finish("").unwrap();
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
        let mv = p.finish("none").unwrap();
        do_move(&mut m, mv);
        assert_eq!(m.yearly_look(&family_setup(), fay), None, "packed only");
        let mv = given(&m.giving(fay).unwrap(), "fay");
        do_move(&mut m, mv);
        assert!(
            m.yearly_look(&family_setup(), fay)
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
    assert!(m.giving(bob).unwrap().answer("SEED F").is_err());
    assert!(m.giving(bob).unwrap().answer("SEED C").is_ok());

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
    assert!(p.finish("").is_err());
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
    let stub = mr_codec::plates::card_stub(decoded.descriptor()).unwrap();
    let (mut plates, mut xs) = (vec![], vec![]);
    for line in KEYS.lines() {
        // `@0 [fp/path]xpub`
        let (origin, xpub) = line.split_once('[').unwrap().1.split_once(']').unwrap();
        let (fp, path) = origin.split_once('/').unwrap();
        let x: Xpub = xpub.parse().unwrap();
        let path: DerivationPath = path.parse().unwrap();
        let fp: Fingerprint = fp.parse().unwrap();
        let k = mk_codec::KeyCard::new(vec![stub], with.then_some(fp), path, x);
        plates.push(mk_codec::encode(&k).unwrap().join(" "));
        xs.push(x);
    }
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
    ];
    v.extend(h.plates.iter().map(|p| record(PLATE, p.clone())));
    v.extend(h.checks.iter().map(|c| record(SEAT_CHECK, c.clone())));
    v.extend(notes.map(|n| record(KIT_NOTES, n)));
    v
}

const NOT_THIS: &str =
    "That is not what is on this kit. Is this the right bag? Do not give it yet.";

/// The shared-letter card (seats 0 and 1 are SEED A, seat 2 SEED C), its seats named.
fn shared_people(by_seat: [&str; 3], owner: u8) -> KitsModel {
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
    let records = records(&held(SHARED_LETTER, true), None);
    KitsModel::open(&records, seams(), Some(&names), false).expect("the page opens")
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
    let mv = p.finish("").unwrap();
    do_move(m, mv);
}

#[test]
fn kits_give_shared_letter() {
    // Two co-signers, both SEED A.
    let mut m = shared_people(["dan", "bob", "cara"], 2);
    let bob = ready(&mut m, "bob", &[(1, 'A')]);
    pouch(&mut m, bob);
    let g = m.giving(bob).unwrap();
    assert_eq!(g.answer("SEED C").unwrap_err(), NOT_THIS, "before KP-64a");
    let Ok(Answered::Question(next)) = g.answer("SEED A") else {
        panic!("given after the title alone: {:?}", g.answer("SEED A"));
    };
    assert_eq!(
        next.text(),
        "dan's seed plate has the same title. Let bob read you whose kit the first line of the page names. Type that name:"
    );
    assert_eq!(next.answer("dan").unwrap_err(), NOT_THIS);
    assert_eq!(m.state(bob), Some(State::Packed));
    assert_eq!(
        next.answer("abandon abandon abandon abandon abandon abandon")
            .unwrap_err(),
        refugium_view::field_guard::SEED_RULE_TEXT
    );
    let mv = given(&next, " BOB ");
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
    given(&m.giving(bob).unwrap(), "SEED F");

    // One person with two seeds of one letter: no KP-64a.
    let mut m = shared_people(["al", "al", "cara"], 2);
    let al = ready(&mut m, "al", &[(0, 'A'), (1, 'A')]);
    pouch(&mut m, al);
    given(&m.giving(al).unwrap(), "SEED A");

    // The lowest plate in the kit decides: with all seeds kept it is SEED A.
    let mut m = shared_people(["al", "bob", "al"], 1);
    let al = ready(&mut m, "al", &[(0, 'A'), (2, 'C')]);
    pouch(&mut m, al);
    let Ok(Answered::Question(next)) = m.giving(al).unwrap().answer("SEED A") else {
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
    given(&m.giving(al).unwrap(), "SEED C");
}
