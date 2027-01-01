//! The states and the closed table of moves (plan PR1; spec 5.5 and 5.6).
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support {
    #[allow(dead_code)]
    pub mod family;
    pub mod kits;
}

use std::collections::BTreeSet;
use std::sync::Arc;

use mr_codec::Network;
use refugium_node::node::Tip;
use refugium_view::kits::KitsModel;
use refugium_view::kits::moves::{Move, PersonKit, Refusal, apply};
use refugium_view::kits::record::{
    Form, Given, GivenWord, Gone, GoneHow, Keep, KitsRecord, Pack, Packed, PersonState, Request,
    Role, Seal, SeedEntry, Where,
};
use refugium_view::kits::states::{KitShape, State, state};
use refugium_view::saveload::file::Clock;
use refugium_view::saveload::format::Record;
use support::kits::{
    CARD_DIGEST, CARD_TEXT, KIT_NOTES, KITS, NETWORK, PLATE, SEAT_CHECK, do_move, family_model,
    family_setup, long_ago, notes, plates, record, seams,
};

fn entry(seat: u8, passphrase: bool) -> SeedEntry {
    SeedEntry {
        letter: "F".into(),
        seat,
        copy: "steel".into(),
        from: "plate".into(),
        passphrase,
        seedhammer: "erased".into(),
        code: "D7E4-1C00".into(),
        read: "2026-12-21".into(),
        request: "r".into(),
    }
}

/// Two cards of 2 and 1 codes, one seed at seat 2.
fn kit() -> PersonKit {
    PersonKit {
        seeds: vec![2],
        cards: vec![2, 1],
    }
}

fn shape() -> KitShape {
    KitShape {
        seeds: vec![2],
        cards: vec![2, 1],
    }
}

fn fresh() -> PersonState {
    PersonState::new("bob".into(), Role::Heir, vec![2], "l".into(), 3)
}

const DAY: &str = "2026-12-22";

fn packed() -> Packed {
    Packed {
        day: DAY.into(),
        how: Pack::Bag,
        bag: "A1".into(),
    }
}

fn given() -> Given {
    Given {
        day: DAY.into(),
        word: GivenWord::Seal,
    }
}

/// One person in each state, S1 to S8, with the record's `moved` for S2. Each keeps what the
/// states below it need, so the order of 5.5 is what tells them apart.
fn one_of_each() -> Vec<(&'static str, PersonState, bool)> {
    let s8 = fresh();
    let mut s7 = s8.clone();
    s7.ticks[0] = true;
    let mut s6 = s8.clone();
    s6.ticks = vec![true; 3];
    let mut s5 = s6.clone();
    s5.seeds.push(entry(2, false));
    s5.page = Some("2026-12-20".into());
    let mut s4 = s5.clone();
    s4.packed = Some(packed());
    let mut s3 = s4.clone();
    s3.given = Some(given());
    let s2 = s3.clone();
    let mut s1 = s3.clone();
    s1.gone = Some(Gone {
        day: DAY.into(),
        how: GoneHow::Destroyed,
    });
    vec![
        ("S1", s1, true),
        ("S2", s2, true),
        ("S3", s3, false),
        ("S4", s4, false),
        ("S5", s5, false),
        ("S6", s6, false),
        ("S7", s7, false),
        ("S8", s8, false),
    ]
}

#[test]
fn kits_states_table() {
    let want = [
        (State::Gone, "gone", None),
        (State::OldKit, "old kit", None),
        (State::Given, "given", Some("Look at it")),
        (State::Packed, "packed, not given", Some("Give it")),
        (State::ReadyToPack, "ready to pack", Some("Pack it")),
        (
            State::WaitingForSeedPlate,
            "waiting for its seed plate",
            Some("Continue"),
        ),
        (
            State::Checking {
                cards: 0,
                of: 2,
                seed_checked: false,
            },
            "0 of 2 cards checked",
            Some("Continue"),
        ),
        (State::NotStarted, "not started", Some("Start")),
    ];
    for ((n, p, moved), (s, word, button)) in one_of_each().into_iter().zip(want) {
        let got = state(&p, &shape(), moved);
        assert_eq!(got, s, "{n}");
        assert_eq!(got.word(Role::Heir), word, "{n}");
        assert_eq!(got.button(Role::Heir, moved), button, "{n}");
    }
    assert_eq!(State::Packed.word(Role::Owner), "packed");
    assert_eq!(State::Packed.button(Role::Owner, false), None);

    let ready = one_of_each().remove(4).1;
    let of = |p: &PersonState| state(p, &shape(), false);
    // S5 and its neighbours: no page, a missing tick, an heir's passphrase not arranged.
    let mut p = ready.clone();
    p.page = None;
    assert_eq!(
        of(&p),
        State::Checking {
            cards: 2,
            of: 2,
            seed_checked: true
        }
    );
    assert_eq!(
        of(&p).word(Role::Heir),
        "2 of 2 cards checked, seed plate checked"
    );
    let mut p = ready.clone();
    p.ticks[1] = false;
    assert_eq!(
        of(&p),
        State::Checking {
            cards: 1,
            of: 2,
            seed_checked: true
        }
    );
    p.oldbag = Some(true);
    assert_eq!(of(&p), State::ReadyToPack, "an old bag asks for no ticks");
    let mut p = ready.clone();
    p.seeds = vec![entry(2, true)];
    assert!(matches!(of(&p), State::Checking { .. }), "arranged owed");
    p.arranged = Some(DAY.into());
    assert_eq!(of(&p), State::ReadyToPack);
    p.arranged = None;
    p.role = Role::CoSigner;
    assert_eq!(of(&p), State::ReadyToPack, "only an heir arranges");
}

/// The fields of a person and of the record that a move changed.
fn changed(a: &KitsRecord, b: &KitsRecord) -> BTreeSet<&'static str> {
    let (p, q) = (&a.people[0], &b.people[0]);
    [
        ("requests", a.requests != b.requests),
        ("keep", a.keep != b.keep),
        ("moved", a.moved != b.moved),
        ("name", p.name != q.name),
        ("where", p.wheres != q.wheres),
        ("oldbag", p.oldbag != q.oldbag),
        ("seeds", p.seeds != q.seeds),
        ("form", p.form != q.form),
        ("list", p.list != q.list),
        ("ticks", p.ticks != q.ticks),
        ("page", p.page != q.page),
        ("arranged", p.arranged != q.arranged),
        ("packed", p.packed != q.packed),
        ("given", p.given != q.given),
        ("gone", p.gone != q.gone),
        ("seals", p.seals != q.seals),
    ]
    .into_iter()
    .filter_map(|(n, c)| c.then_some(n))
    .collect()
}

#[test]
fn kits_moves_closed() {
    let person = 0;
    let open = ["S5", "S6", "S7", "S8"];
    let out = ["S3", "S4"];
    let any = ["S1", "S2", "S3", "S4", "S5", "S6", "S7", "S8"];
    // (move, the states it changes the record in, the fields it may change).
    let table: Vec<(Move, Vec<&str>, Vec<&str>)> = vec![
        (
            Move::CheckRead {
                person,
                entry: SeedEntry {
                    code: "1111-2222".into(),
                    ..entry(2, false)
                },
            },
            open.to_vec(),
            vec!["seeds", "requests"],
        ),
        (
            Move::Tick { person, code: 2 },
            vec!["S7", "S8"],
            vec!["ticks"],
        ),
        (
            Move::Untick { person, card: 0 },
            vec!["S5", "S6", "S7"],
            vec!["ticks"],
        ),
        (
            Move::ChangeForm {
                person,
                form: Form::Paper,
            },
            open.to_vec(),
            vec!["form", "ticks"],
        ),
        (
            Move::PageMade { person },
            vec!["S3", "S5", "S6", "S7", "S8"],
            vec!["page"],
        ),
        (
            Move::InBox { person, seat: 2 },
            open.to_vec(),
            vec!["where", "page"],
        ),
        (
            Move::OldBag {
                person,
                sealed: true,
            },
            open.to_vec(),
            vec!["oldbag", "page"],
        ),
        (
            Move::Brought { person, seat: 2 },
            open.to_vec(),
            vec!["where", "page", "given"],
        ),
        (Move::Arranged { person }, open.to_vec(), vec!["arranged"]),
        (Move::SealClosed { person }, out.to_vec(), vec!["seals"]),
        (Move::SealOpen { person }, out.to_vec(), vec!["seals"]),
        (Move::SomebodyElse { person }, out.to_vec(), vec!["seals"]),
        (
            Move::Packed {
                person,
                how: Pack::Pouch,
                bag: String::new(),
            },
            vec!["S5"],
            vec!["packed"],
        ),
        (
            Move::Given {
                person,
                word: GivenWord::Title,
            },
            vec!["S4"],
            vec!["given"],
        ),
        (
            Move::HandedBack { person },
            out.to_vec(),
            vec![
                "packed", "given", "seals", "ticks", "oldbag", "where", "page",
            ],
        ),
        (Move::Unpack { person }, vec!["S4"], vec!["packed"]),
        (
            Move::Gone {
                person,
                how: GoneHow::Lost,
            },
            vec!["S3", "S4", "S5", "S6", "S7", "S8"],
            vec!["gone"],
        ),
        (
            Move::NewKit { person },
            vec!["S1"],
            vec![
                "seeds", "ticks", "page", "arranged", "packed", "given", "gone", "seals", "oldbag",
                "requests",
            ],
        ),
        (Move::Moved, any.to_vec(), vec!["moved"]),
        (Move::Keep(Keep::Later), any.to_vec(), vec!["keep"]),
        (
            Move::RequestSaved {
                id: "n".into(),
                sha256: "h".into(),
            },
            any.to_vec(),
            vec!["requests"],
        ),
        (Move::NewList, vec![], vec![]),
    ];
    for (name, p, moved) in one_of_each() {
        let mut record = KitsRecord::new("s", "c");
        record.requests.push(Request {
            id: "r".into(),
            sha256: "h".into(),
            saved: DAY.into(),
            used: Vec::new(),
        });
        record.moved = (moved && name == "S2").then(|| "2026-12-01".into());
        record.people.push(p);
        for (m, states, fields) in &table {
            let after = apply(&record, &[kit()], m, DAY);
            if states.contains(&name) {
                let after = after.unwrap_or_else(|e| panic!("{name} {m:?}: {e:?}"));
                let got = changed(&record, &after);
                assert!(!got.is_empty(), "{name} {m:?} changes nothing");
                assert!(
                    got.iter().all(|f| fields.contains(f)),
                    "{name} {m:?}: {got:?}"
                );
            } else {
                assert!(after.is_err(), "{name} {m:?}: {after:?}");
            }
        }
    }

    // A new kit after `destroyed` starts with no seal, bag or old check file.
    let mut record = KitsRecord::new("s", "c");
    record.requests.push(Request {
        id: "r".into(),
        sha256: "h".into(),
        saved: DAY.into(),
        used: Vec::new(),
    });
    let mut p = one_of_each().remove(2).1;
    p.seals.push(Seal {
        day: DAY.into(),
        ok: true,
    });
    p.gone = Some(Gone {
        day: DAY.into(),
        how: GoneHow::Destroyed,
    });
    record.people.push(p);
    let after = apply(&record, &[kit()], &Move::NewKit { person }, DAY).unwrap();
    let q = &after.people[0];
    assert!(q.seals.is_empty() && q.packed.is_none() && q.seeds.is_empty());
    assert_eq!(q.oldbag, Some(false));
    assert_eq!(after.requests[0].used[0].seat, 2);

    // A seal with `ok` false: no move on the kit removes it.
    for (_, mut p, moved) in one_of_each() {
        p.seals.push(Seal {
            day: DAY.into(),
            ok: false,
        });
        p.wheres.insert(2, Where::InBox);
        let mut record = KitsRecord::new("s", "c");
        record.moved = moved.then(|| DAY.into());
        record.people.push(p);
        for (m, _, _) in &table {
            if let Ok(after) = apply(&record, &[kit()], m, DAY) {
                assert!(after.people[0].seals.iter().any(|s| !s.ok), "{m:?}");
            }
        }
    }

    // The pack leg: no packing screen before S5, no give before S4, no yearly look before S3.
    let mut m = family_model();
    let fay = m.person("fay").unwrap();
    for code in 0..m.person_state(fay).unwrap().ticks.len() {
        do_move(&mut m, Move::Tick { person: fay, code });
    }
    assert_eq!(m.state(fay), Some(State::WaitingForSeedPlate));
    assert!(m.start_pack(fay).is_err(), "pack allowed from S6");
    assert!(m.giving(fay).is_none());
    assert_eq!(m.yearly_look(&family_setup(), fay), None);
}

#[test]
fn kits_new_kit_refusals_and_seal_values() {
    let record = |p: PersonState, moved: bool| {
        let mut r = KitsRecord::new("s", "c");
        r.moved = moved.then(|| DAY.into());
        r.people.push(p);
        r
    };
    let new_kit = Move::NewKit { person: 0 };
    let refused = |p: PersonState, moved: bool| {
        apply(&record(p, moved), &[kit()], &new_kit, DAY).unwrap_err()
    };
    // S1 of the table is `destroyed`, nothing brought.
    let destroyed = one_of_each().remove(0).1;
    let mut lost = destroyed.clone();
    lost.gone = Some(Gone {
        day: DAY.into(),
        how: GoneHow::Lost,
    });
    assert_eq!(refused(lost.clone(), false), Refusal::CoinsNotMoved);
    assert_eq!(refused(lost, true), Refusal::NoMove);
    let mut brought = destroyed;
    brought.wheres.insert(2, Where::Person);
    assert_eq!(refused(brought, false), Refusal::EverySeedBrought);
    for (m, ok) in [
        (Move::SealClosed { person: 0 }, true),
        (Move::SealOpen { person: 0 }, false),
        (Move::SomebodyElse { person: 0 }, false),
    ] {
        let given = record(one_of_each().remove(2).1, false);
        let after = apply(&given, &[kit()], &m, DAY).unwrap();
        assert_eq!(
            after.people[0].seals,
            [Seal {
                day: DAY.into(),
                ok
            }],
            "{m:?}"
        );
    }
}

struct Later(u64);

impl Clock for Later {
    fn now_secs(&self) -> u64 {
        self.0
    }
}

/// The family's setup with the wallets' names in its kit notes.
fn named_setup() -> Vec<refugium_view::saveload::format::Record> {
    let mut records = family_setup();
    records.push(record(
        KIT_NOTES,
        "refuge 0 \"Solo with heir\" (shape 0, id 97ec303d): 2 spending paths\n\
         refuge 1 \"Family 2of3\" (shape 1, id 5b159caf): 2 spending paths\n\
         refuge 2 \"Estate 3of5\" (shape 2, id 62c162f9): 3 spending paths",
    ));
    records
}

/// The family's page again, `days` days later, with `m`'s record saved.
fn days_later(m: &KitsModel, days: u64) -> KitsModel {
    let mut records = family_setup();
    records.push(record(KITS, m.record().to_bytes()));
    let mut s = seams();
    s.clock = Arc::new(Later(1_797_805_524 + days * 86_400));
    KitsModel::open(&records, s, None, false).expect("the page opens")
}

/// The person's kit checked, packed in a bag and given.
fn given_to(m: &mut KitsModel, name: &str, seat: u8) -> usize {
    let person = m.person(name).unwrap();
    let entry = entry(seat, false);
    do_move(m, Move::CheckRead { person, entry });
    seal_and_give(m, person);
    a_year_on(m);
    person
}

/// The same record with its kits given more than a year ago.
fn a_year_on(m: &mut KitsModel) {
    let mut records = family_setup();
    records.push(record(KITS, long_ago(m.record().to_bytes())));
    *m = KitsModel::open(&records, seams(), None, false).expect("the page opens");
}

fn seal_and_give(m: &mut KitsModel, person: usize) {
    for code in 0..m.person_state(person).unwrap().ticks.len() {
        do_move(m, Move::Tick { person, code });
    }
    do_move(m, Move::PageMade { person });
    let (how, bag) = (Pack::Bag, "A7".to_owned());
    do_move(m, Move::Packed { person, how, bag });
    let word = GivenWord::Seal;
    do_move(m, Move::Given { person, word });
}

/// P-B173: the day a kit was given counts as a look, for 365 days.
#[test]
fn kits_yearly_given_day_is_a_look() {
    let records = named_setup();
    let mut m = family_model();
    let fay = m.person("fay").unwrap();
    let entry = entry(1, false);
    do_move(&mut m, Move::CheckRead { person: fay, entry });
    seal_and_give(&mut m, fay);
    assert_eq!(m.yearly_look(&records, fay), None, "the day it was given");
    assert_eq!(days_later(&m, 364).yearly_look(&records, fay), None);
    assert!(days_later(&m, 365).yearly_look(&records, fay).is_some());
}

/// An heir's kit that only counts as given (KP-12) has no seal: KP-69a.
#[test]
fn kits_yearly_holder_kit_has_no_seal() {
    const ASK: &str =
        "Does fay still have the kit? [Yes, it is there] [No, it is gone] Family 2of3 needs";
    let records = named_setup();
    let mut m = family_model();
    let fay = m.person("fay").unwrap();
    do_move(
        &mut m,
        Move::Brought {
            person: fay,
            seat: 1,
        },
    );
    a_year_on(&mut m);
    let text = m.yearly_look(&records, fay).unwrap();
    assert!(text.starts_with(ASK), "{text}");
    do_move(&mut m, Move::SealClosed { person: fay });
    assert_eq!(m.yearly_look(&records, fay), None);
    let later = days_later(&m, 366);
    let text = later.yearly_look(&records, fay).unwrap();
    assert!(text.starts_with(ASK), "{text}");
    assert!(!text.contains("seal"), "{text}");
}

/// A card with the waits the family's has not (public signet cards: `mr create` on the family's
/// plates of seats 0 to 2). Its wallets, seats al @0, fay @1 and @2:
/// W0 al, or fay @1 after 60000 blocks, or fay @2 after 10000; W1 al, or fay @1 after block
/// 1260000 and 20000 blocks; W2 fay @1 at once, or @2 after 30000; W3 al and fay; W4 al, or
/// fay @1 after 100 blocks; W5 al, or fay @1 after 10000, or fay @2 after 60000 (the short wait
/// first); W6 al, or fay @1 after the date 1900000000 (2030) and 20000 blocks.
const WAITS_CARD: &str = include_str!("fixtures/kits_care/waits_card.txt");

fn waits_records() -> Vec<Record> {
    let card: Vec<String> = WAITS_CARD.lines().map(str::to_owned).collect();
    let decoded = mr_codec::chunked::decode_strings(&card, Network::Signet).unwrap();
    let id = decoded.set_id();
    let keys: Vec<mk_codec::KeyCard> = plates()
        .into_iter()
        .take(3)
        .map(|plate| {
            let strings: Vec<&str> = plate.split_whitespace().collect();
            mk_codec::decode(&strings).unwrap()
        })
        .collect();
    let xpubs: Vec<_> = keys.iter().map(|k| k.xpub).collect();
    // Each plate names the wallets of this card that use its key.
    let ties =
        mr_codec::ties::CardTies::of_card_with(&decoded, &|i| xpubs.get(usize::from(i)).copied())
            .unwrap();
    let kept: Vec<String> = (0u8..)
        .zip(keys)
        .map(|(i, k)| {
            let again = mk_codec::KeyCard::new(
                ties.for_seat(i),
                k.origin_fingerprint,
                k.origin_path,
                k.xpub,
            );
            mk_codec::encode(&again).unwrap().join(" ")
        })
        .collect();
    let mut out = vec![
        record(CARD_TEXT, card.join("\n")),
        record(CARD_DIGEST, decoded.digest().to_hex()),
        record(NETWORK, "signet"),
    ];
    out.extend(kept.into_iter().map(|p| record(PLATE, p)));
    out.extend((0..3).map(|i| {
        let sc = mr_codec::render::seat_check_xpubs(id.as_bytes(), i, &xpubs);
        record(SEAT_CHECK, format!("{}:@{i}={sc}", id.to_hex()))
    }));
    out.push(record(
        KIT_NOTES,
        format!(
            "{}{}",
            notes(&[("al", "creator", &['A']), ("fay", "heir", &['B', 'C'])]),
            (0..7)
                .map(|k| format!(
                    "\nrefuge {k} \"W{k}\" (shape {k}, id 00000000): 2 spending paths"
                ))
                .collect::<String>()
        ),
    ));
    out
}

/// Fay's yearly look on that card, her kit given, with the node's tip at `blocks`.
fn waits_look(blocks: Option<u64>) -> String {
    let mut records = waits_records();
    let mut m = KitsModel::open(&records, seams(), None, false).expect("the page opens");
    let fay = m.person("fay").unwrap();
    for (seat, letter) in [(1, "B"), (2, "C")] {
        let entry = SeedEntry {
            letter: letter.into(),
            ..entry(seat, false)
        };
        do_move(&mut m, Move::CheckRead { person: fay, entry });
    }
    seal_and_give(&mut m, fay);
    records.push(record(KITS, long_ago(m.record().to_bytes())));
    let mut s = seams();
    s.node.tip = blocks.map(|blocks| Tip {
        blocks,
        mediantime: 1_797_805_524,
    });
    let m = KitsModel::open(&records, s, None, false).expect("the page opens");
    m.yearly_look(&records, fay).unwrap()
}

fn wait_of(wallet: &str, time: &str) -> String {
    format!("fay can spend from {wallet} alone when money has rested there for {time}.")
}

const BELOW: u64 = 1_259_999;
const ABOVE: u64 = 1_260_000;

#[test]
fn kits_yearly_shortest_wait() {
    let text = waits_look(Some(BELOW));
    assert!(text.contains(&wait_of("W0", "62 days")), "{text}");
    // The same two waits, the short one written first.
    assert!(text.contains(&wait_of("W5", "62 days")), "{text}");
    assert!(!text.contains("375 days"), "{text}");
}

#[test]
fn kits_yearly_date_ahead() {
    let text = waits_look(Some(BELOW));
    assert!(!text.contains("spend from W1 "), "{text}");
    // A calendar date the node's time has not reached.
    assert!(!text.contains("spend from W6 "), "{text}");
}

#[test]
fn kits_yearly_date_come() {
    let text = waits_look(Some(ABOVE));
    assert!(text.contains(&wait_of("W1", "125 days")), "{text}");
}

#[test]
fn kits_yearly_open_today() {
    let text = waits_look(Some(BELOW));
    assert!(text.contains("spend from W0 "), "{text}");
    assert!(!text.contains("spend from W2 "), "{text}");
}

/// Without a synced node no block or date is known to have come.
#[test]
fn kits_yearly_no_node_dates() {
    let text = waits_look(None);
    assert!(text.contains(&wait_of("W0", "62 days")), "{text}");
    assert!(!text.contains("spend from W1 "), "{text}");
}

#[test]
fn kits_yearly_owner_not_asked() {
    let text = waits_look(Some(BELOW));
    assert!(
        text.contains("W3 needs more than one person to sign: ask fay whether they still can."),
        "{text}"
    );
}

#[test]
fn kits_yearly_less_than_a_day() {
    let text = waits_look(Some(BELOW));
    assert!(text.contains(&wait_of("W4", "less than a day")), "{text}");
}

const LOOK_FAY: &str = "Look at fay's seal. [It is closed] [It is open or gone] Family 2of3 needs more than one person to sign: ask each of cara, bob and dan whether they still can. Estate 3of5 needs more than one person to sign: ask each of gus, cara, bob, dan and eve whether they still can.";

#[test]
fn kits_yearly_people_sentence() {
    let records = named_setup();
    let mut m = family_model();
    let fay = m.person("fay").unwrap();
    assert_eq!(m.yearly_look(&records, fay), None, "not given");
    let fay = given_to(&mut m, "fay", 1);
    assert_eq!(m.yearly_look(&records, fay).as_deref(), Some(LOOK_FAY));

    // Only an heir's kit.
    let bob = given_to(&mut m, "bob", 2);
    assert_eq!(m.yearly_look(&records, bob), None);

    // A look of the last 365 days: nothing to ask; one older: asked again.
    do_move(&mut m, Move::SealClosed { person: fay });
    assert_eq!(m.yearly_look(&records, fay), None);
    assert_eq!(days_later(&m, 364).yearly_look(&records, fay), None);
    assert_eq!(
        days_later(&m, 365).yearly_look(&records, fay).as_deref(),
        Some(LOOK_FAY)
    );

    // After the coins moved the kit is old (KP-83): no look.
    let mut old = days_later(&m, 365);
    do_move(&mut old, Move::Moved);
    assert_eq!(old.yearly_look(&records, fay), None);
}

/// The sentence for a person who can spend alone after a waiting time: Hal, Estate 3of5.
#[test]
fn kits_yearly_rest_sentence() {
    let mut m = family_model();
    let hal = given_to(&mut m, "hal", 7);
    let text = m.yearly_look(&named_setup(), hal).unwrap();
    assert!(
        text.starts_with(
            "Look at hal's seal. [It is closed] [It is open or gone] hal can spend from Estate 3of5 alone when money has rested there for 409 days. If you do not want that yet, open Estate 3of5 and choose Refresh the wait before then. Family 2of3 needs"
        ),
        "{text}"
    );
}
