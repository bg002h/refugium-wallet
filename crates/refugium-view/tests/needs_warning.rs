//! Warning F (design/SPEC_w14s2_s4_create.md S4-6): a refuge that nobody can spend from without one
//! certain person says so, and Continue waits for a tick. Signet test wallets only.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::BTreeSet;

use refugium_view::create::menu::checks::NEEDS_TICK;
use refugium_view::create::menu::path::{Field, PathId, PathKind};
use refugium_view::create::menu::{Band, RefugeId};
use refugium_view::create::{CreateModel, Role, RowId, StartFrom};
use serde_json::{Value, json};

const NOW: u64 = 1_790_986_000;
const NAMES: [&str; 5] = ["Alice", "Bob", "Carol", "Dan", "Eve"];

const BOTH: &str = "Every way to spend from this refuge needs both Alice and Bob. If one of them dies, disappears or refuses, and nobody has a plate of that person's seed, its coins can never be moved. Decaying multisig avoids this: once the coins have waited, one of the two can spend alone, whichever it is.";
const ONLY_ALICE: &str = "Every way to spend from this refuge needs Alice. If Alice dies, disappears or refuses, and nobody has a plate of that person's seed, its coins can never be moved. Ask for fewer signatures, choose Decaying multisig, or add an heir.";
const ALL_THREE: &str = "Every way to spend from this refuge needs Alice, Bob and Carol. If one of them dies, disappears or refuses, and nobody has a plate of that person's seed, its coins can never be moved. Ask for fewer signatures, choose Decaying multisig, or add an heir.";

/// The first `n` people (Alice is the Creator, the others are Co-signers and heirs) and one refuge.
fn people(n: usize) -> (CreateModel, Vec<RowId>, RefugeId) {
    let mut m = CreateModel::new();
    m.set_now(NOW);
    m.set_person_name(m.people()[0], NAMES[0]);
    for name in &NAMES[1..n] {
        let id = m.add_person();
        m.set_person_name(id, name);
        m.tick_role(id, Role::Cosigner, true);
        m.tick_role(id, Role::Heir, true);
    }
    let r = m.add_refuge(Band::Vault).unwrap();
    m.set_refuge_name(r, "Savings");
    let ids = m.people();
    (m, ids, r)
}

/// Add a path through the picker, as the screens do.
fn add(m: &mut CreateModel, r: RefugeId, who: &[RowId], kind: PathKind) -> PathId {
    m.open_picker(r);
    for p in who {
        m.picker_tick(*p, true);
    }
    m.picker_choose(kind);
    let id = m.picker_add().expect("the path is added");
    m.close_editor();
    id
}

/// Warning F of a refuge, when it is there.
fn warned(m: &CreateModel, r: RefugeId) -> Option<String> {
    let mut all = m.refuge_warnings(r);
    all.retain(|w| w.starts_with("Every way to spend from this refuge needs "));
    assert!(all.len() <= 1, "{all:?}");
    all.pop()
}

/// The warning for one person alone who must sign with every one of `n` keys.
fn all_keys_text(name: &str, n: usize) -> String {
    format!(
        "Every way to spend from this refuge needs {n} keys that {name} holds, and none of these {n} can be missing. If the seed of one of them is lost, and nobody has a plate of it or of the root it grows from, its coins can never be moved. To be able to lose one, remove the spending path, add it again with one key more for {name}, and let {n} of them sign."
    )
}

/// No warning, no tick, and nothing of it on the way to step 4.
fn nothing_new(m: &CreateModel, r: RefugeId, what: &str) {
    assert_eq!(warned(m, r), None, "{what}");
    nothing_asked(m, r, what);
}

/// No tick, and nothing of it on the way to step 4.
fn nothing_asked(m: &CreateModel, r: RefugeId, what: &str) {
    assert_eq!(m.needs_tick(r), None, "{what}");
    assert!(
        m.refuges_gate_items().iter().all(|i| i.n != NEEDS_TICK),
        "{what}"
    );
}

#[test]
fn two_people_who_must_both_sign_are_warned_and_asked() {
    let (mut m, p, r) = people(2);
    // The default for two people stays Multisig with both keys.
    let path = add(&mut m, r, &p, PathKind::Multisig);
    assert_eq!(m.path_keys(path), 2);
    assert_eq!(warned(&m, r).as_deref(), Some(BOTH));
    let label = "I understand that these coins need Alice and Bob.";
    let tick = m.needs_tick(r).expect("a tick");
    assert_eq!((tick.label.as_str(), tick.ticked), (label, false));
    // It is not a refusal: one tick, and Continue opens step 4. The warning stays.
    assert_eq!(
        m.refuges_gate().reason.as_deref(),
        Some(
            "Read the warning of Savings and tick \"I understand that these coins need Alice and Bob.\""
        )
    );
    assert!(!m.step_open(4));
    let card = m.to_draft();
    m.set_needs_tick(r, true);
    assert!(m.needs_tick(r).unwrap().ticked);
    assert_eq!(m.refuges_gate().reason, None);
    assert!(m.step_open(4));
    assert_eq!(warned(&m, r).as_deref(), Some(BOTH));
    // The tick can be taken back, and it changes nothing else.
    m.set_needs_tick(r, false);
    assert!(!m.step_open(4));
    assert_eq!(m.to_draft(), card);
}

#[test]
fn the_people_every_path_needs_are_named() {
    // Alice is on both paths, each other person on one.
    let (mut m, p, r) = people(3);
    add(&mut m, r, &[p[0], p[1]], PathKind::Multisig);
    add(&mut m, r, &[p[0], p[2]], PathKind::Multisig);
    assert_eq!(warned(&m, r).as_deref(), Some(ONLY_ALICE));
    assert_eq!(
        m.needs_tick(r).unwrap().label,
        "I understand that these coins need Alice."
    );
    // All three keys of three people.
    let (mut m, p, r) = people(3);
    let path = add(&mut m, r, &p, PathKind::Multisig);
    m.set_path_keys(path, 3);
    assert_eq!(warned(&m, r).as_deref(), Some(ALL_THREE));
    assert_eq!(
        m.needs_tick(r).unwrap().label,
        "I understand that these coins need Alice, Bob and Carol."
    );
}

#[test]
fn two_of_three_people_is_not_warned() {
    let (mut m, p, r) = people(3);
    let path = add(&mut m, r, &p, PathKind::Multisig);
    assert_eq!(m.path_keys(path), 2);
    nothing_new(&m, r, "2 of 3 people");
    assert_eq!(m.refuges_gate().reason, None);
    assert!(m.step_open(4));
}

#[test]
fn a_waiting_path_of_somebody_else_is_a_way_to_spend() {
    // An heir who is on no other path.
    let (mut m, p, r) = people(3);
    add(&mut m, r, &p[..2], PathKind::Multisig);
    assert!(warned(&m, r).is_some());
    add(&mut m, r, &[p[2]], PathKind::PrimaryHeir);
    nothing_new(&m, r, "an heir after a wait");
    // From a date far away too.
    let (mut m, p, r) = people(3);
    add(&mut m, r, &p[..2], PathKind::Multisig);
    add(&mut m, r, &[p[2]], PathKind::SecondaryHeir);
    nothing_new(&m, r, "an heir after years");
    // The two of a decaying multisig.
    let (mut m, p, r) = people(2);
    add(&mut m, r, &p, PathKind::Decaying);
    nothing_new(&m, r, "decaying, one key after the wait");
    // Bob as the only heir of the two helps when Alice is gone, not when Bob is.
    let (mut m, p, r) = people(2);
    add(&mut m, r, &p, PathKind::Multisig);
    add(&mut m, r, &[p[1]], PathKind::PrimaryHeir);
    assert_eq!(
        warned(&m, r),
        Some(ONLY_ALICE.replace("Alice", "Bob")),
        "every path needs Bob"
    );
}

// ---- one person with several keys, and random wallets: read from a draft ------------------------

/// One path as a wallet of the rows below has it.
#[derive(Clone, Debug)]
struct Way {
    kind: &'static str,
    /// The person of each key: one person can hold several.
    seats: Vec<usize>,
    keys: u32,
    after: u32,
}

/// The first `n` people with one refuge of these paths, read from a draft.
fn wallet(n: usize, ways: &[Way]) -> (CreateModel, RefugeId) {
    let (m, ids, r) = people(n);
    let mut v: Value = serde_json::from_slice(&m.to_draft()).unwrap();
    let paths: Vec<Value> = ways
        .iter()
        .enumerate()
        .map(|(i, w)| {
            let waits = !matches!(w.kind, "multisig" | "decaying");
            json!({
                "id": i,
                "kind": w.kind,
                "people": w.seats.iter().map(|s| ids[*s].0).collect::<Vec<_>>(),
                "keys": w.keys,
                "keys_after": w.after,
                "unit": "blocks",
                "decay": if w.kind == "decaying" { "52560" } else { "" },
                "wait_on": waits,
                "wait": if waits { "26280" } else { "" },
                "nb_on": w.kind == "secondary_heir",
                "nb_mode": "blocks",
                "nb": if w.kind == "secondary_heir" { "105120" } else { "" },
            })
        })
        .collect();
    v["plane"]["refuges"][0]["paths"] = json!(paths);
    let mut m = CreateModel::new();
    m.set_now(NOW);
    assert!(m.from_draft(v.to_string().as_bytes()), "{ways:?}");
    assert_eq!(m.paths(r).len(), ways.len());
    (m, r)
}

fn multisig(seats: &[usize], keys: u32) -> Way {
    Way {
        kind: "multisig",
        seats: seats.to_vec(),
        keys,
        after: 1,
    }
}

/// Whoever holds both keys of a 2-of-2 is told that neither can be missing, and is asked nothing.
#[test]
fn one_person_with_both_keys_is_asked_nothing() {
    let (m, r) = wallet(1, &[multisig(&[0, 0], 2)]);
    assert_eq!(m.refuge_warnings(r), [all_keys_text("Alice", 2)]);
    nothing_asked(&m, r, "Alice holds both keys");
    // Nor does the Creator with an emergency key, as the screens make it.
    let (mut m, p, r) = people(1);
    add(&mut m, r, &p, PathKind::Multisig);
    add(&mut m, r, &p, PathKind::Emergency);
    nothing_new(&m, r, "Alice and her emergency key");
    assert_eq!(m.refuges_gate().reason, None);
}

/// Alice has two of the three keys of a 2-of-3, Bob one: Alice can spend alone, Bob never can.
#[test]
fn one_person_with_two_of_three_keys_is_the_one_who_is_needed() {
    let (m, r) = wallet(2, &[multisig(&[0, 0, 1], 2)]);
    assert_eq!(warned(&m, r).as_deref(), Some(ONLY_ALICE));
}

/// No preset of Start is warned: its step 3 is passed by, so nobody would see the tick.
#[test]
fn no_preset_is_asked() {
    let presets = CreateModel::new().offered_presets();
    assert!(presets.contains(&"owner-heir"));
    for preset in presets {
        let mut m = CreateModel::new();
        m.set_now(NOW);
        m.start_toggle_preset(preset).unwrap();
        for r in m.refuges() {
            nothing_new(&m, r, preset);
        }
    }
}

// ---- the tick --------------------------------------------------------------------------------

/// The tick was set for these people, keys and paths: any change takes it back, and changing back
/// does not set it again.
#[test]
fn a_change_of_people_keys_or_paths_takes_the_tick_back() {
    type Change = fn(&mut CreateModel, &[RowId], RefugeId, PathId);
    let changes: [(&str, Change, Change); 4] = [
        (
            "a name",
            |m, p, _, _| m.set_person_name(p[1], "Rob"),
            |m, p, _, _| m.set_person_name(p[1], "Bob"),
        ),
        (
            "the keys",
            |m, _, _, a| m.set_path_keys(a, 1),
            |m, _, _, a| m.set_path_keys(a, 2),
        ),
        (
            "a wait",
            |m, _, _, a| {
                m.set_wait_on(a, true);
                m.set_field(a, Field::Wait, "100");
            },
            |m, _, _, a| {
                m.set_field(a, Field::Wait, "");
                m.set_wait_on(a, false);
            },
        ),
        (
            "a path",
            |m, p, r, _| {
                add(m, r, &p[..1], PathKind::Emergency);
            },
            |m, _, r, _| {
                let last = *m.paths(r).last().unwrap();
                m.remove_path(last);
            },
        ),
    ];
    for (what, there, back) in changes {
        let (mut m, p, r) = people(2);
        let a = add(&mut m, r, &p, PathKind::Multisig);
        m.set_needs_tick(r, true);
        assert!(m.needs_tick(r).unwrap().ticked, "{what}");
        there(&mut m, &p, r, a);
        assert!(m.needs_tick(r).is_none_or(|t| !t.ticked), "{what}");
        back(&mut m, &p, r, a);
        assert_eq!(warned(&m, r).as_deref(), Some(BOTH), "{what}");
        assert!(!m.needs_tick(r).unwrap().ticked, "{what}, changed back");
        assert!(!m.step_open(4), "{what}");
    }
    // A change of another refuge leaves it; the other refuge asks for its own.
    let (mut m, p, r) = people(2);
    add(&mut m, r, &p, PathKind::Multisig);
    m.set_needs_tick(r, true);
    let other = m.add_refuge(Band::Middle).unwrap();
    m.set_refuge_name(other, "Spare");
    let q = add(&mut m, other, &p, PathKind::Multisig);
    m.set_wait_on(q, true);
    m.set_field(q, Field::Wait, "13140");
    assert!(m.needs_tick(r).unwrap().ticked);
    assert!(!m.needs_tick(other).unwrap().ticked);
    assert!(
        m.refuges_gate()
            .reason
            .unwrap()
            .starts_with("Read the warning of Spare and tick ")
    );
    m.set_needs_tick(other, true);
    m.set_locked_tick(other, true);
    assert!(m.step_open(4));
    // So does a copy of a refuge.
    let copy = m
        .add_refuge_as("Copy", StartFrom::Copy(r), Band::Everyday)
        .unwrap();
    assert!(m.needs_tick(r).unwrap().ticked);
    assert!(!m.needs_tick(copy).unwrap().ticked);
}

/// The page's other answers are kept in the file, and so is this one.
#[test]
fn the_tick_is_kept_in_the_file() {
    let (mut m, p, r) = people(2);
    add(&mut m, r, &p, PathKind::Multisig);
    let open = |draft: &[u8]| {
        let mut n = CreateModel::new();
        n.set_now(NOW);
        assert!(n.from_draft(draft));
        n
    };
    assert!(!open(&m.to_draft()).needs_tick(r).unwrap().ticked);
    m.set_needs_tick(r, true);
    let n = open(&m.to_draft());
    assert!(n.needs_tick(r).unwrap().ticked);
    assert!(n.step_open(4));
    assert_eq!(n.to_draft(), m.to_draft());
    // A tick for a refuge that has no such warning is none.
    let mut v: Value = serde_json::from_slice(&m.to_draft()).unwrap();
    v["plane"]["refuges"][0]["paths"][0]["keys"] = json!(1);
    let n = open(v.to_string().as_bytes());
    assert_eq!(n.needs_tick(r), None);
    assert!(
        serde_json::from_slice::<Value>(&n.to_draft())
            .unwrap()
            .get("needs_ticked")
            .is_none()
    );
}

// ---- 500 random wallets against a second calculation -------------------------------------------

/// A small repeatable source of numbers.
struct Dice(u64);

impl Dice {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        usize::try_from(self.0 % u64::try_from(n).unwrap()).unwrap()
    }
}

fn random_way(d: &mut Dice, n: usize) -> Way {
    let kind = [
        "multisig",
        "multisig",
        "multisig",
        "decaying",
        "primary_heir",
        "secondary_heir",
    ][d.below(6)];
    match kind {
        "multisig" => {
            let mut seats: Vec<usize> = (0..1 + d.below(5)).map(|_| d.below(n)).collect();
            seats.sort_unstable();
            // A third is everybody with every key, a third some seats with every key.
            let every: Vec<usize> = (0..n).collect();
            let (seats, keys) = match d.below(3) {
                0 => (every, n),
                1 => (seats.clone(), seats.len()),
                _ => (seats.clone(), 1 + d.below(seats.len())),
            };
            multisig(&seats, u32::try_from(keys).unwrap())
        }
        "decaying" => {
            let mut seats: Vec<usize> = (0..2 + d.below(4)).map(|_| d.below(n)).collect();
            seats.sort_unstable();
            let keys = 2 + d.below(seats.len() - 1);
            Way {
                kind,
                seats,
                keys: u32::try_from(keys).unwrap(),
                after: u32::try_from(1 + d.below(keys - 1)).unwrap(),
            }
        }
        _ => Way {
            kind,
            seats: vec![d.below(n)],
            keys: 1,
            after: 1,
        },
    }
}

/// "Every way to spend from this refuge needs ...": write out every way to spend, that is, every
/// choice of just enough keys of one path, at first or after its wait, and keep the people who are
/// in all of them.
fn in_every_way(ways: &[Way]) -> BTreeSet<usize> {
    let mut every: Option<BTreeSet<usize>> = None;
    for w in ways {
        let mut enough = vec![w.keys];
        if w.kind == "decaying" {
            enough.push(w.after);
        }
        for choice in 0u32..1 << w.seats.len() {
            if !enough.contains(&choice.count_ones()) {
                continue;
            }
            let signers: BTreeSet<usize> = (0..w.seats.len())
                .filter(|i| choice & (1 << i) != 0)
                .map(|i| w.seats[i])
                .collect();
            every = Some(match every {
                None => signers,
                Some(e) => e.intersection(&signers).copied().collect(),
            });
        }
    }
    every.unwrap_or_default()
}

/// For one person alone: when every way to spend takes every key of its path, two or more, the
/// fewest keys such a path has.
fn every_key_of_each_path(ways: &[Way]) -> Option<usize> {
    let mut least: Option<usize> = None;
    for w in ways {
        let all = (1u32 << w.seats.len()) - 1;
        let mut in_all = all;
        for choice in 0..=all {
            let n = choice.count_ones();
            if n == w.keys || (w.kind == "decaying" && n == w.after) {
                in_all &= choice;
            }
        }
        if in_all != all || w.seats.len() < 2 {
            return None;
        }
        least = Some(least.map_or(w.seats.len(), |l| l.min(w.seats.len())));
    }
    least
}

#[test]
fn random_wallets_agree_with_a_second_calculation() {
    let mut d = Dice(0x5EED_1226);
    let (mut silent, mut both, mut one, mut more, mut alone, mut all_keys) = (0, 0, 0, 0, 0, 0);
    for i in 0..500 {
        // Few people and few paths come up more often: they are the ones that are warned.
        let n = 1 + d.below(5).min(d.below(5));
        let count = 1 + d.below(4).min(d.below(4));
        let ways: Vec<Way> = (0..count).map(|_| random_way(&mut d, n)).collect();
        let (m, r) = wallet(n, &ways);
        let named: BTreeSet<usize> = ways.iter().flat_map(|w| w.seats.clone()).collect();
        let needed = in_every_way(&ways);
        let what = format!("wallet {i}: {ways:?}, needed {needed:?}");
        if named.len() < 2 {
            let n = every_key_of_each_path(&ways);
            let name = NAMES[*named.first().unwrap()];
            assert_eq!(warned(&m, r), n.map(|n| all_keys_text(name, n)), "{what}");
            nothing_asked(&m, r, &what);
            if n.is_some() {
                all_keys += 1;
            } else {
                alone += 1;
            }
            continue;
        }
        if needed.is_empty() {
            nothing_new(&m, r, &what);
            silent += 1;
            continue;
        }
        let who: Vec<&str> = needed.iter().map(|x| NAMES[*x]).collect();
        let names = match who.as_slice() {
            [a] => (*a).to_owned(),
            [first @ .., last] => format!("{} and {last}", first.join(", ")),
            [] => unreachable!(),
        };
        let text = warned(&m, r).unwrap_or_else(|| panic!("no warning: {what}"));
        let start = if who.len() == 2 && named.len() == 2 {
            both += 1;
            format!("Every way to spend from this refuge needs both {names}. If one of them dies, ")
        } else if who.len() == 1 {
            one += 1;
            format!("Every way to spend from this refuge needs {names}. If {names} dies, ")
        } else {
            more += 1;
            format!("Every way to spend from this refuge needs {names}. If one of them dies, ")
        };
        assert!(text.starts_with(&start), "{what}: {text}");
        let tick = m.needs_tick(r).unwrap();
        assert_eq!(
            tick.label,
            format!("I understand that these coins need {names}."),
            "{what}"
        );
        assert!(
            m.refuges_gate_items().iter().any(|x| x.n == NEEDS_TICK),
            "{what}"
        );
    }
    // Every case came up, more than once.
    for (what, count) in [
        ("no warning", silent),
        ("one person alone", alone),
        ("one person, every key", all_keys),
        ("both of two", both),
        ("one name", one),
        ("several names", more),
    ] {
        assert!(count >= 10, "{what}: {count} of 500");
    }
}

#[test]
fn lw_create_tick_gates() {
    let (mut m, people, r) = people(2);
    let p = add(&mut m, r, &people, PathKind::Multisig);
    m.set_nb_on(p, true);
    m.set_field(p, Field::NotBefore, "5000");
    let gates = |m: &CreateModel| {
        m.refuges_gate_items()
            .into_iter()
            .map(|i| i.n)
            .collect::<Vec<_>>()
    };
    assert_eq!(gates(&m), [16, 17]);
    let warnings = m.refuge_warnings(r);
    assert_eq!(warnings[0], BOTH);
    assert!(warnings[1].starts_with("Nobody can spend from this refuge at first"));
    m.set_locked_tick(r, true);
    assert_eq!(gates(&m), [16]);
    m.set_needs_tick(r, true);
    assert!(m.step_open(4));
    m.set_locked_tick(r, false);
    assert_eq!(gates(&m), [17]);
    assert_eq!(
        m.refuges_gate().reason.as_deref(),
        Some("Tick on Savings's card that at first nobody can spend from it.")
    );
    let draft = m.to_draft();
    m.set_locked_tick(r, true);
    assert_eq!(m.to_draft(), draft);
    let mut n = CreateModel::new();
    n.set_now(NOW);
    assert!(n.from_draft(&m.to_draft()));
    assert_eq!(gates(&n), [17]);
    m.set_field(p, Field::NotBefore, "5500");
    assert!(!m.locked_ticked(r));
    m.set_field(p, Field::NotBefore, "5000");
    assert!(!m.locked_ticked(r));
}
