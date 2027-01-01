//! Who is on the page, the kinds of path and the file names (plan PR1; spec 5.2, 5.3, 6.2, 8.2).
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support {
    #[allow(dead_code)]
    pub mod family;
    pub mod kits;
}

use std::collections::BTreeSet;

use mr_codec::paths::LockKind;
use refugium_view::kits::files::page_file_name;
use refugium_view::kits::moves::Move;
use refugium_view::kits::paths::{Kind, Spend, kinds};
use refugium_view::kits::people::{Names, NamesNeed, Person, same_form};
use refugium_view::kits::record::Role;
use refugium_view::kits::states::State;
use refugium_view::kits::{HasIt, KitsModel, OpenKits};
use refugium_view::saveload::format::Record;
use support::kits::*;

fn names_of(m: &KitsModel) -> Vec<&str> {
    m.people().iter().map(|p| p.name.as_str()).collect()
}

fn typed(by_seat: &[&str]) -> Names {
    Names {
        by_seat: by_seat
            .iter()
            .enumerate()
            .map(|(s, n)| (u8::try_from(s).unwrap(), (*n).to_owned()))
            .collect(),
        owner: 0,
        one_person: BTreeSet::new(),
    }
}

const PLAIN: [&str; 8] = ["alice", "fay", "bob", "cara", "dan", "eve", "gus", "hal"];

fn open_named(names: &Names) -> Result<KitsModel, OpenKits> {
    KitsModel::open(&setup(), seams(), Some(names), false)
}

fn need(names: &Names) -> NamesNeed {
    match open_named(names) {
        Err(OpenKits::Names { need, .. }) => need,
        Err(e) => panic!("{e:?}"),
        Ok(m) => panic!("opened with {:?}", names_of(&m)),
    }
}

#[test]
fn kits_people_rows() {
    let order = ["fay", "hal", "gus", "cara", "bob", "dan", "eve", "alice"];
    let m = family_model();
    assert_eq!(
        names_of(&m),
        order,
        "from the kit notes; no row for a helper"
    );
    let mut named = m.people()[who(&m, "bob")].clone();
    named.name = "Éva 2".to_owned();
    assert_eq!(named.file_name(), "-va-2-2");
    let roles = |m: &KitsModel| -> Vec<Role> { m.people().iter().map(|p| p.role).collect() };
    use Role::{CoSigner as C, Heir as H, Owner as O};
    assert_eq!(roles(&m), [H, H, C, C, C, C, C, O]);
    // From plates only: the names are asked first, one row per seed.
    match KitsModel::open(&setup(), seams(), None, false) {
        Err(OpenKits::Names {
            need: NamesNeed::Missing,
            seeds,
        }) => assert_eq!(seeds.len(), 8),
        Err(e) => panic!("{e:?}"),
        Ok(_) => panic!("opened without names"),
    }
    let m = open_named(&typed(&PLAIN)).unwrap();
    assert_eq!(names_of(&m), order);
    assert_eq!(roles(&m), [H, H, C, C, C, C, C, O], "KP-04 and KP-05 roles");

    // One person with two seeds: one row, ready only with both checks.
    let dir = scratch("kits_people_rows");
    let mut kits: Vec<(&str, &str, &[char])> = vec![("bob", "co-signer", &['F', 'C'])];
    let others: Vec<(&str, &str, [char; 1])> = FAMILY
        .iter()
        .filter(|(n, _, _)| *n != "bob" && *n != "cara")
        .map(|(n, l, r)| (*n, *r, [*l]))
        .collect();
    kits.extend(others.iter().map(|(n, r, l)| (*n, *r, &l[..])));
    let mut records = setup();
    records.push(record(KIT_NOTES, notes(&kits)));
    let mut m = model_of(&records);
    assert_eq!(m.people().len(), 7);
    let bob = who(&m, "bob");
    let request = save_request(&mut m, &dir);
    check_seed(&mut m, &request, 'F', 2);
    do_move(
        &mut m,
        Move::InBox {
            person: bob,
            seat: 2,
        },
    );
    do_move(
        &mut m,
        Move::InBox {
            person: bob,
            seat: 3,
        },
    );
    tick_all(&mut m, bob);
    do_move(&mut m, Move::PageMade { person: bob });
    assert_eq!(
        m.state(bob),
        Some(State::WaitingForSeedPlate),
        "one of two seeds"
    );
    check_seed(&mut m, &request, 'C', 3);
    assert_eq!(m.state(bob), Some(State::ReadyToPack));
}

#[test]
fn kits_paths_kinds() {
    let m = family_model();
    let kinds_of = |name: &str| m.kinds(who(&m, name));
    use Kind::{Date, Open, Rest};
    // Wallet by wallet: (path, kind). alice owns the first wallet; fay has a date in each; hal's
    // path opens after a waiting time; bob's open quorum leaves him no line for a locked path.
    assert_eq!(kinds_of("alice"), [vec![(0, Open)], vec![], vec![]]);
    assert_eq!(
        kinds_of("fay"),
        [vec![(1, Date)], vec![(1, Date)], vec![(2, Date)]]
    );
    assert_eq!(kinds_of("hal"), [vec![], vec![], vec![(1, Rest)]]);
    assert_eq!(kinds_of("bob"), [vec![], vec![(0, Open)], vec![(0, Open)]]);

    // Odd paths, as shapes of their own (seats 1 and 2 the person's).
    let seats = |s: &[u8]| s.iter().copied().collect::<BTreeSet<u8>>();
    let spend = |keys: &[u8], locks: &[(LockKind, i64)], sets: &[&[u8]]| Spend {
        seats: seats(keys),
        locks: locks.to_vec(),
        sets: sets.iter().map(|s| seats(s)).collect(),
        groups: None,
        known: Vec::new(),
    };
    let own = seats(&[1]);
    let open = spend(&[0], &[], &[&[0]]);
    let height = (LockKind::Height, 1_260_000);
    // The heir's key alone on the wallet's one height: a date, whatever the tip.
    let wallet = [open.clone(), spend(&[1], &[height], &[&[1]])];
    assert_eq!(kinds(&wallet, &own), [(1, Kind::Date)]);
    for (locks, kind) in [
        (vec![height, (LockKind::Blocks, 52560)], Rest),
        (vec![(LockKind::Seconds, 60_000)], Rest),
        (vec![(LockKind::Time, 2000000000)], Date),
        (vec![(LockKind::Seconds, 5184000)], Kind::Unwritten),
    ] {
        assert_eq!(
            kinds(&[open.clone(), spend(&[1], &locks, &[&[1]])], &own),
            [(1, kind)]
        );
    }
    // A waiting time in blocks alone: rest.
    let wallet = [
        open.clone(),
        spend(&[1], &[(LockKind::Blocks, 65_535)], &[&[1]]),
    ];
    assert_eq!(kinds(&wallet, &own), [(1, Kind::Rest)]);
    let wallet = [open, spend(&[1, 2], &[height], &[&[1, 2]])];
    assert_eq!(kinds(&wallet, &own), [(1, Kind::DateTogether)]);
}

#[test]
fn kits_paths_more_kinds() {
    use Kind::*;
    let path = |keys: &[u8], locks: Vec<_>| Spend {
        seats: keys.iter().copied().collect(),
        locks,
        sets: vec![keys.iter().copied().collect()],
        groups: None,
        known: vec![],
    };
    assert_eq!(
        kinds(
            &[path(&[1], vec![(LockKind::Height, 490000000)])],
            &BTreeSet::from([1])
        ),
        [(0, Unwritten)]
    );
    let a = path(&[1], vec![(LockKind::Blocks, 6), (LockKind::Height, 101)]);
    let b = path(
        &[2],
        vec![(LockKind::Blocks, 6), (LockKind::Time, 1900000000)],
    );
    assert_eq!(kinds(&[a, b], &BTreeSet::from([1])), [(0, Unwritten)]);
    let own = BTreeSet::from([1, 2]);
    let w = (LockKind::Blocks, 52560);
    let h = (LockKind::Height, 1260000);
    let t = (LockKind::Time, 2000000000);
    let group = path(&[1, 3], vec![w]);
    let open = path(&[0], vec![]);
    assert_eq!(
        kinds(&[open.clone(), group.clone()], &own),
        [(1, RestTogether)]
    );
    assert_eq!(
        kinds(&[path(&[1, 4], vec![]), group], &own),
        [(0, Open), (1, RestTogether)]
    );
    let mixed = [
        open.clone(),
        path(&[1], vec![h]),
        path(&[3], vec![t]),
        path(&[2], vec![w]),
    ];
    assert_eq!(kinds(&mixed, &own), [(1, Unwritten), (3, Rest)]);
    for p in [
        path(&[1], vec![w, (LockKind::Seconds, 1)]),
        path(&[1, 2], vec![h]),
    ] {
        assert_eq!(kinds(&[open.clone(), p], &own), [(1, Unwritten)]);
    }
    // Two day waits that read the same have no answer in Send, so no steps; two that differ do.
    let days = |units: i64| (LockKind::Seconds, units);
    for (other, kind) in [(59907, Unwritten), (59400, Rest)] {
        let wallet = [
            open.clone(),
            path(&[1], vec![days(59906)]),
            path(&[3], vec![days(other)]),
        ];
        assert_eq!(kinds(&wallet, &own), [(1, kind)], "{other}");
    }
    // Blocks and days are two clocks: neither line of one key hides the other.
    let wallet = [
        open.clone(),
        path(&[1], vec![w]),
        path(&[1], vec![days(60000)]),
    ];
    assert_eq!(kinds(&wallet, &own), [(1, Rest), (2, Rest)]);
    // Two of three, and the person holds two of them: she needs nobody, so steps that speak of
    // "the others that your line names" are not hers. With one of the three she needs them.
    let seats = |s: &[u8]| s.iter().copied().collect::<BTreeSet<u8>>();
    for (lock, kind) in [(w, RestTogether), (h, DateTogether), (t, DateTogether)] {
        let two_of_three = Spend {
            seats: seats(&[1, 2, 3]),
            locks: vec![lock],
            sets: vec![seats(&[1, 2]), seats(&[1, 3]), seats(&[2, 3])],
            groups: None,
            known: vec![],
        };
        let wallet = [open.clone(), two_of_three];
        assert_eq!(kinds(&wallet, &own), [(1, Unwritten)]);
        assert_eq!(kinds(&wallet, &seats(&[3])), [(1, kind)]);
    }
}

/// The page promises only what Send does (`SPEC_heir_send_restore` K6): a rest path is one key
/// of the person alone, in a wallet with an open path.
#[test]
fn kits_rest_needs_open_path_and_one_key() {
    let seats = |s: &[u8]| s.iter().copied().collect::<BTreeSet<u8>>();
    let spend = |keys: &[u8], locks: &[(LockKind, i64)], sets: &[&[u8]]| Spend {
        seats: seats(keys),
        locks: locks.to_vec(),
        sets: sets.iter().map(|s| seats(s)).collect(),
        groups: None,
        known: Vec::new(),
    };
    let own = seats(&[1, 2]);
    let open = spend(&[0], &[], &[&[0]]);
    let height = (LockKind::Height, 1_260_000);
    let rest = |w: i64| (LockKind::Blocks, w);
    let hers = spend(&[1], &[rest(9)], &[&[1]]);
    let unwritten = vec![(1, Kind::Unwritten)];

    let wallet = [open.clone(), hers.clone()];
    assert_eq!(kinds(&wallet, &own), [(1, Kind::Rest)]);
    // No path spends at any time.
    let dated = spend(&[0], &[height], &[&[0]]);
    assert_eq!(kinds(&[dated, hers.clone()], &own), [(1, Kind::Rest)]);
    // Both of the person's keys are needed.
    let both = spend(&[1, 2], &[rest(9)], &[&[1, 2]]);
    assert_eq!(kinds(&[open.clone(), both], &own), unwritten);
    // More blocks than a payment can count.
    let long = spend(&[1], &[rest(65_536)], &[&[1]]);
    assert_eq!(kinds(&[open.clone(), long], &own), unwritten);
    // A date.
    let date = [open.clone(), spend(&[1], &[height], &[&[1]])];
    assert_eq!(kinds(&date, &own), [(1, Kind::Date)]);
    // Two waits of one key: Send has an answer for the first alone. Of two keys: both.
    let later = |seat: u8| spend(&[seat], &[rest(20)], &[&[seat]]);
    let wallet = [open.clone(), later(1), hers.clone()];
    assert_eq!(kinds(&wallet, &own), [(2, Kind::Rest)]);
    let wallet = [open, later(2), hers];
    assert_eq!(kinds(&wallet, &own), [(1, Kind::Rest), (2, Kind::Rest)]);
}

/// Every plan and page file name of the Refugium.
fn file_names(m: &KitsModel) -> Vec<String> {
    let set = m.record().set.clone();
    (0..m.people().len())
        .flat_map(|i| {
            let name = m.people()[i].file_name();
            let mut out: Vec<String> = m
                .plans(i, 255, 32_734)
                .unwrap()
                .into_iter()
                .map(|p| p.name)
                .collect();
            out.push(page_file_name(&set, &name));
            out
        })
        .collect()
}

#[test]
fn kits_equal_names() {
    let shared = |m: &KitsModel| {
        let names = file_names(m);
        let mut unique = names.clone();
        unique.sort();
        unique.dedup();
        assert_eq!(unique.len(), names.len(), "{names:?}");
        for p in m.people() {
            let tail = format!("-{}", p.lowest_seat());
            assert!(p.file_name().ends_with(&tail), "{}", p.file_name());
            let own = format!("-{}-", p.file_name());
            assert!(
                names
                    .iter()
                    .any(|n| n.contains(&own) && n.ends_with("-1.txt")),
                "{own} in {names:?}"
            );
        }
    };
    let m = open_named(&typed(&[
        "alice", "fay", "Bo B", "Bob", "Анна", "Bob 3", "Олег", "Bo-B",
    ]))
    .unwrap();
    shared(&m);
    assert_eq!(m.people()[who(&m, "Bob")].lowest_seat(), 3);
    assert_eq!(m.people()[who(&m, "Bob 3")].lowest_seat(), 5);
}

#[test]
fn kits_same_name_yes() {
    // bob (@2, co-signer) and fay (@1, heir) under one name.
    let mut names = typed(&["alice", "Bob", "Bob", "cara", "dan", "eve", "gus", "hal"]);
    let NamesNeed::Same(same) = need(&names) else {
        panic!("no question")
    };
    assert_eq!(same.seats, [1, 2]);
    assert!(same.text().contains("Bob to two seeds"), "{}", same.text());
    names.one_person.insert(same.form());
    let m = open_named(&names).unwrap();
    let bob = &m.people()[who(&m, "Bob")];
    assert_eq!(m.people().len(), 7, "one row");
    assert_eq!(bob.seats(), BTreeSet::from([1, 2]));
    assert_eq!(bob.role, Role::CoSigner);

    let yes = |by_seat: &[&str]| -> (String, Person) {
        let mut names = typed(by_seat);
        let NamesNeed::Same(same) = need(&names) else {
            panic!("no question")
        };
        names.one_person.insert(same.form());
        let m = open_named(&names).unwrap();
        (same.text(), m.people()[who(&m, "Bob")].clone())
    };
    // The owner's seed among three: owner.
    let (text, bob) = yes(&["Bob", "Bob", "Bob", "cara", "dan", "eve", "gus", "hal"]);
    assert!(text.contains("3 seeds"), "{text}");
    assert_eq!(bob.role, Role::Owner);
    // Two heirs' seeds: heir.
    let (_, bob) = yes(&["alice", "Bob", "bob2", "cara", "dan", "eve", "gus", "Bob"]);
    assert_eq!(bob.seats(), BTreeSet::from([1, 7]));
    assert_eq!(bob.role, Role::Heir);
}

#[test]
fn kits_same_name_other_case() {
    let mut names = typed(&[
        "alice",
        "fay",
        "Bob Ray",
        " bob  ray ",
        "dan",
        "eve",
        "gus",
        "hal",
    ]);
    let NamesNeed::Same(same) = need(&names) else {
        panic!("no question")
    };
    assert_eq!(same.name, "Bob Ray");
    names.one_person.insert(same.form());
    let m = open_named(&names).unwrap();
    assert_eq!(m.people()[who(&m, "bob ray")].name, "Bob Ray");
    assert_eq!(m.people().len(), 7);
    assert_eq!(same_form(" bob  ray "), "bob ray");
}

// ----- one person with two seeds: who has a seed -----

/// Bob holds SEED F (seat 2) and SEED C (seat 3); from plates only.
fn bob_two() -> (KitsModel, usize) {
    let mut names = typed(&["alice", "fay", "Bob", "Bob", "dan", "eve", "gus", "hal"]);
    names.one_person.insert("bob".to_owned());
    let m = open_named(&names).unwrap();
    let bob = who(&m, "Bob");
    (m, bob)
}

fn wheres(m: &KitsModel, i: usize) -> String {
    let w = &m.person_state(i).unwrap().wheres;
    w.iter()
        .map(|(s, w)| format!("{s}:{}", w.word()))
        .collect::<Vec<_>>()
        .join(" ")
}

fn requested(m: &KitsModel) -> Vec<char> {
    let r = m.request().unwrap();
    r.seeds
        .iter()
        .filter(|s| s.name == "Bob")
        .map(|s| s.letter)
        .collect()
}

fn brought(m: &mut KitsModel, person: usize, seat: u8) {
    do_move(m, Move::Brought { person, seat });
}

fn in_box(m: &mut KitsModel, person: usize, seat: u8) {
    do_move(m, Move::InBox { person, seat });
}

fn has_kp95(m: &KitsModel, i: usize, seat: u8, seed: &str, other: &str) {
    match m.has_it(i, seat) {
        Some(HasIt::Kp95(text)) => {
            assert!(text.contains(seed), "{text}");
            assert!(text.contains(other), "{text}");
        }
        other => panic!("{other:?}"),
    }
}

/// Everything but the seed checks, then the state with the checks of `seats`.
fn ready_after(mut m: KitsModel, bob: usize, dir: &str, checks: &[(char, u8)]) -> State {
    let dir = scratch(dir);
    let request = save_request(&mut m, &dir);
    if m.asks_oldbag(bob) {
        do_move(
            &mut m,
            Move::OldBag {
                person: bob,
                sealed: false,
            },
        );
    }
    tick_all(&mut m, bob);
    do_move(&mut m, Move::PageMade { person: bob });
    for &(letter, seat) in checks {
        check_seed(&mut m, &request, letter, seat);
    }
    m.state(bob).unwrap()
}

fn kit_seats(m: &KitsModel, i: usize) -> Vec<Option<u8>> {
    m.cards(i).iter().map(|c| c.seat).collect()
}

#[test]
fn kits_brought_first_seat() {
    let (mut m, bob) = bob_two();
    let before = m.record().to_bytes();
    has_kp95(&m, bob, 2, "SEED F", "plate of SEED C");
    assert_eq!(
        m.record().to_bytes(),
        before,
        "nothing stored before the answer"
    );
    brought(&mut m, bob, 2);
    assert_eq!(wheres(&m, bob), "2:person");
    assert!(m.person_state(bob).unwrap().given.is_none(), "not given");
    in_box(&mut m, bob, 3);
    assert_eq!(requested(&m), ['C']);
    assert_eq!(
        kit_seats(&m, bob),
        [None, Some(0), Some(1), Some(4), Some(5), Some(6), Some(7)],
        "the cards still leave out both seats"
    );
    assert_eq!(
        ready_after(m, bob, "kits_brought_first_seat", &[('C', 3)]),
        State::ReadyToPack
    );
}

#[test]
fn kits_brought_second_seat() {
    let (mut m, bob) = bob_two();
    in_box(&mut m, bob, 2);
    has_kp95(&m, bob, 3, "SEED C", "plate of SEED F");
    brought(&mut m, bob, 3);
    assert_eq!(wheres(&m, bob), "2:box 3:person");
    assert_eq!(requested(&m), ['F']);
    assert_eq!(
        ready_after(m, bob, "kits_brought_second_seat", &[('F', 2)]),
        State::ReadyToPack
    );
}

#[test]
fn kits_brought_all() {
    let (mut m, bob) = bob_two();
    has_kp95(&m, bob, 2, "SEED F", "plate of SEED C");
    brought(&mut m, bob, 2);
    match m.has_it(bob, 3) {
        Some(HasIt::Kp12(text)) => assert!(text.contains("SEED F and SEED C"), "{text}"),
        other => panic!("{other:?}"),
    }
    brought(&mut m, bob, 3);
    let state = m.person_state(bob).unwrap();
    let given = state.given.as_ref().expect("given in the same write");
    assert_eq!(given.word.word(), "holder");
    assert_eq!(requested(&m), [] as [char; 0]);
}

#[test]
fn kits_brought_cancel() {
    // Cancel is no move: the question is asked without storing anything.
    let (mut m, bob) = bob_two();
    let before = m.record().to_bytes();
    let (seat, question) = m.next_question(bob).unwrap();
    assert_eq!((seat, question.contains("SEED F")), (2, true), "{question}");
    let _ = m.has_it(bob, 2);
    assert_eq!(m.record().to_bytes(), before, "Cancel at KP-95");
    assert_eq!(m.next_question(bob).unwrap(), (2, question));
    brought(&mut m, bob, 2);
    let before = m.record().to_bytes();
    let (seat, question) = m.next_question(bob).unwrap();
    assert_eq!(seat, 3);
    assert!(matches!(m.has_it(bob, 3), Some(HasIt::Kp12(_))));
    assert_eq!(m.record().to_bytes(), before, "Cancel at KP-12");
    assert_eq!(m.next_question(bob).unwrap(), (3, question));
    assert_eq!(wheres(&m, bob), "2:person", "the earlier answer stays");
}

#[test]
fn kits_brought_after_check() {
    let dir = scratch("kits_brought_after_check");
    let (mut m, bob) = bob_two();
    in_box(&mut m, bob, 2);
    in_box(&mut m, bob, 3);
    let request = save_request(&mut m, &dir);
    check_seed(&mut m, &request, 'F', 2);
    tick_all(&mut m, bob);
    do_move(&mut m, Move::PageMade { person: bob });
    let ticks = m.person_state(bob).unwrap().ticks.clone();
    has_kp95(&m, bob, 2, "SEED F", "plate of SEED C");
    brought(&mut m, bob, 2);
    let state = m.person_state(bob).unwrap();
    assert!(state.seeds.iter().any(|s| s.seat == 2), "F's entry stays");
    assert_eq!(state.ticks, ticks);
    assert!(state.page.is_none(), "the page is made again");
    assert_eq!(requested(&m), ['C']);
    do_move(&mut m, Move::PageMade { person: bob });
    assert!(
        !matches!(m.state(bob), Some(State::ReadyToPack)),
        "C is unchecked"
    );
    in_box(&mut m, bob, 2);
    do_move(&mut m, Move::PageMade { person: bob });
    let request = save_request(&mut m, &dir);
    check_seed(&mut m, &request, 'C', 3);
    assert_eq!(
        m.state(bob),
        Some(State::ReadyToPack),
        "F counts with no new run"
    );
    do_move(
        &mut m,
        Move::Packed {
            person: bob,
            how: refugium_view::kits::record::Pack::Bag,
            bag: "A1".into(),
        },
    );
    for mv in [
        Move::InBox {
            person: bob,
            seat: 2,
        },
        Move::Brought {
            person: bob,
            seat: 2,
        },
    ] {
        assert!(try_move(&mut m, &mv).is_err(), "{mv:?} after S4");
    }
}

/// Seat 0's plate with another master fingerprint, or (`other_key`) another seat's key under
/// seat 0's path and fingerprint.
fn forged_plate(other_key: bool) -> String {
    let card = |seat: usize| {
        let strings = plates()[seat].clone();
        let parts: Vec<&str> = strings.split_whitespace().collect();
        mk_codec::decode(&parts).unwrap()
    };
    let mut forged = card(0);
    if other_key {
        let other = card(1).xpub;
        forged.xpub.public_key = other.public_key;
        forged.xpub.chain_code = other.chain_code;
    } else {
        forged.origin_fingerprint = Some([0xde, 0xad, 0xbe, 0xef].into());
    }
    mk_codec::encode(&forged).unwrap().join(" ")
}

/// The finished setup with seat 0's plate replaced by `plates_of_seat_0`.
fn with_seat_0_plates(plates_of_seat_0: &[String]) -> Vec<Record> {
    let first = plates()[0].clone();
    let mut records = family_setup();
    records.retain(|r| !(r.kind == PLATE && r.data == first.as_bytes()));
    records.extend(plates_of_seat_0.iter().map(|p| record(PLATE, p.as_str())));
    records
}

/// Each seat KP-03 names, with what it lacks: (seat, key, check).
fn missing(records: &[Record]) -> Vec<(u8, bool, bool)> {
    match KitsModel::open(records, seams(), None, false) {
        Err(OpenKits::Missing(m)) => m.iter().map(|m| (m.seat, m.key, m.check)).collect(),
        Err(e) => panic!("{e:?}"),
        Ok(_) => Vec::new(),
    }
}

#[test]
fn kits_foreign_key_is_not_a_seats_key() {
    let forged = forged_plate(false);
    for plate in [forged.clone(), format!("@0={forged}")] {
        let got = missing(&with_seat_0_plates(std::slice::from_ref(&plate)));
        assert_eq!(got, [(0, true, false)], "{plate}");
    }
    let labelled = format!("@0={}", plates()[0]);
    assert_eq!(missing(&with_seat_0_plates(&[labelled])), []);
}

/// The same plate with its path in the short form.
fn short_form(plate: &str) -> String {
    let parts: Vec<&str> = plate.split_whitespace().collect();
    let mut card = mk_codec::decode(&parts).unwrap();
    card.short_path = true;
    mk_codec::encode(&card).unwrap().join(" ")
}

#[test]
fn kits_short_path_plate_is_the_seats_key() {
    let long = plates()[0].clone();
    let short = short_form(&long);
    assert!(short.len() < long.len(), "{short}");
    for held in [
        vec![short.clone()],
        vec![format!("@0={short}")],
        // One key held in both forms is one key.
        vec![long, short],
    ] {
        assert_eq!(missing(&with_seat_0_plates(&held)), [], "{held:?}");
    }
}

#[test]
fn kits_two_keys_for_one_seat_take_none() {
    let good = plates()[0].clone();
    let other = forged_plate(true);
    for two in [
        [good.clone(), other.clone()],
        [other.clone(), good.clone()],
        [format!("@0={good}"), format!("@0={other}")],
    ] {
        assert_eq!(missing(&with_seat_0_plates(&two)), [(0, true, false)]);
    }
    // One key held twice is one key.
    let twice = [good.clone(), format!("@0={good}")];
    assert_eq!(missing(&with_seat_0_plates(&twice)), []);
}

#[test]
fn kits_check_number_of_another_set_or_value_is_missing() {
    let records = family_setup();
    let first = records.iter().position(|r| r.kind == SEAT_CHECK).unwrap();
    let value = String::from_utf8(records[first].data.clone()).unwrap();
    let (set, rest) = value.split_once(':').unwrap();
    assert!(rest.starts_with("@0=sc:"), "{value}");
    // One hex digit changed at `at` of the value.
    let flipped = |at: usize| {
        let mut v = value.clone();
        let new = if &v[at..=at] == "0" { "1" } else { "0" };
        v.replace_range(at..=at, new);
        v
    };
    let other_set = format!(
        "{}:{rest}",
        if set.starts_with('0') { "1" } else { "0" }.repeat(8)
    );
    let no_set = rest.to_owned();
    let key_half = flipped(value.find("sc:").unwrap() + 3);
    let wallet_half = flipped(value.len() - 1);
    // The value holds the set id in its hash: Restore's Check takes it without the prefix.
    let mut bare = records.clone();
    bare[first] = record(SEAT_CHECK, no_set.as_str());
    assert_eq!(missing(&bare), []);
    for bad in [other_set, key_half, wallet_half] {
        let mut records = records.clone();
        records[first] = record(SEAT_CHECK, bad.as_str());
        assert_eq!(missing(&records), [(0, false, true)], "{bad}");
        // The right value beside it is enough.
        records.push(record(SEAT_CHECK, value.as_str()));
        assert_eq!(missing(&records), [], "{bad}");
    }
}

/// Every form Restore's Check takes opens the page, on the same codes: the endings read from
/// good steel are found.
#[test]
fn kits_restore_forms_hold_the_same_codes() {
    let fours = |s: &str, sep: &str| {
        let parts: Vec<&str> = (0..s.len())
            .step_by(4)
            .map(|i| &s[i..(i + 4).min(s.len())])
            .collect();
        parts.join(sep)
    };
    let plain = family_model();
    let bob = who(&plain, "bob");
    let cards = plain.cards(bob);
    type Form<'a> = &'a dyn Fn(&str) -> String;
    let forms: [(&str, Form); 4] = [
        ("capitals", &|s| s.to_uppercase()),
        ("groups", &|s| fours(s, " ")),
        ("capitals in groups", &|s| fours(&s.to_uppercase(), " ")),
        ("hyphens", &|s| fours(s, "-")),
    ];
    for (name, form) in forms {
        let mut records = family_setup();
        for r in &mut records {
            let text = String::from_utf8(r.data.clone()).unwrap();
            let codes: Vec<String> = text.split([' ', '\n']).map(form).collect();
            if r.kind == CARD_TEXT || r.kind == PLATE {
                r.data = codes.join("\n").into_bytes();
            } else if r.kind == SEAT_CHECK {
                r.data = format!("`--seat-check {text}`").into_bytes();
            }
        }
        assert_eq!(missing(&records), [], "{name}");
        assert_eq!(model_of(&records).cards(bob), cards, "{name}");
    }
    // One code of a plate in each entry.
    let mut records = family_setup();
    let codes: Vec<Record> = plates()
        .iter()
        .flat_map(|p| p.split(' ').map(|c| record(PLATE, c)).collect::<Vec<_>>())
        .collect();
    records.retain(|r| r.kind != PLATE);
    records.extend(codes);
    assert_eq!(missing(&records), []);
    assert_eq!(model_of(&records).cards(bob), cards);
}

#[test]
fn kits_key_of_another_path_or_label_is_not_a_seats_key() {
    let card = |seat: usize| {
        let strings = plates()[seat].clone();
        let parts: Vec<&str> = strings.split_whitespace().collect();
        mk_codec::decode(&parts).unwrap()
    };
    // Seat 0's key and fingerprint at seat 1's path, labelled for seat 0.
    let mut forged = card(0);
    forged.origin_path = card(1).origin_path;
    forged.xpub.child_number = *forged.origin_path.into_iter().last().unwrap();
    let forged = format!("@0={}", mk_codec::encode(&forged).unwrap().join(" "));
    assert_eq!(missing(&with_seat_0_plates(&[forged])), [(0, true, false)]);
    // Seat 0's own plate under another seat's label.
    let labelled = format!("@1={}", plates()[0]);
    assert_eq!(
        missing(&with_seat_0_plates(&[labelled])),
        [(0, true, false)]
    );
}
