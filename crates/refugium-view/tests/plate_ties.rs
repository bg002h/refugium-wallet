//! What the key plates name (spec SPEC_mk1_optional_wallet_tie, section 7, the rows of step 9):
//! Restore compares it once every key is there, from the plates as they were read.
#![allow(clippy::unwrap_used, clippy::expect_used)]
mod tie_support;
mod watch_support;

use mr_codec::api::{ExportRequest, Io, Network, Outcome, VerifyRequest, WatchDescriptor};
use refugium_node::fake::ScriptedCore;
use refugium_node::node::Node;
use refugium_view::create::RailStatus;
use refugium_view::create::public_kit::PublicKit;
use refugium_view::mr_panel::CallState;
use refugium_view::restore::{HeldInputs, RealApi, RestoreApi, RestoreModel, Step5, Step5State};
use tie_support::{Made, key, make, stack, ties_on};
use watch_support::{check_at, connected, model};

/// V2.
const NOT_OF_ONE: &str =
    "These key plates are not of one Refugium. A plate of another wallet may be among them.";
/// V3.
const NO_WALLET: &str =
    "These key plates name no wallet. Compare the first two addresses with ones you know.";
const TWO_OF_THREE: &str = "wsh(sortedmulti(2,@0,@1,@2))";

/// Two Refugiums of one template at the same seat paths; their cards declare no fingerprint, so
/// that a plate of one fits the other's seats.
fn two_refugiums() -> (Made, Made) {
    stack(|| {
        let of = |who: u32| {
            let keys = (0..3).map(|i| key(who + u32::from(i), i)).collect();
            make(Ok(TWO_OF_THREE), keys, false).unwrap()
        };
        (of(0), of(10))
    })
}

fn untied(m: &Made, seat: usize) -> String {
    format!("@{seat}={}", m.keys[seat].plate(&[], m.fps))
}

/// Scans the card, then each of `records`, into a new Restore.
fn scanned(card: &Made, records: &[&str]) -> (RestoreModel, Result<String, String>) {
    let (node, _) = connected();
    let mut m = RestoreModel::new();
    let mut last = m.scan_public_records(&node, &card.card.join("\n"));
    for r in records {
        last = m.scan_public_records(&node, r);
    }
    (m, last)
}

/// Step 5 after the card, `keys` and the seat checks are typed and Check ran on the real mr.
fn checked(card: &Made, keys: &[&str], checks: bool) -> (RestoreModel, Node, ScriptedCore) {
    let (mut node, sc) = connected();
    let checks: Vec<&str> = if checks {
        card.checks.iter().map(String::as_str).collect()
    } else {
        Vec::new()
    };
    let mut m = model(&card.card.join("\n"), keys, &checks);
    stack(|| check_at(&mut m, &mut node, &sc, &RealApi, 324_700));
    (m, node, sc)
}

/// Everything step 5 says in this wallet's own words.
fn own_words(s: &Step5) -> String {
    let mut all: Vec<&str> = s.text.into_iter().collect();
    all.extend(s.lead.iter().map(String::as_str));
    all.extend(s.seats.as_deref());
    all.join("\n")
}

fn panel(s: &Step5) -> String {
    s.panels
        .iter()
        .map(|p| p.shown.panel().copy_all())
        .collect::<Vec<_>>()
        .join("\n")
}

/// A text on what the plates name, the wallet's or mr's.
fn on_ties(text: &str) -> bool {
    text.contains("These key plates") || text.contains("the key plates name")
}

#[test]
fn wallet_check_waits_for_all_seats() {
    let (a, b) = two_refugiums();
    // The seats of A with two of A's plates and B's third one.
    let foreign = &b.plates[2];
    let (m, two) = scanned(&a, &[&a.plates[0], &a.plates[1]]);
    assert!(!on_ties(&two.unwrap()));
    assert_eq!(m.plates().len(), 2);
    let (m, third) = scanned(&a, &[&a.plates[0], &a.plates[1], foreign]);
    assert_eq!(third.unwrap_err(), NOT_OF_ONE);
    assert_eq!(m.plates().len(), 2, "the refused plate is not taken");
    // B's plate first: nothing is said of it alone, nor of the first two.
    let (_, first) = scanned(&a, &[foreign]);
    assert!(!on_ties(&first.unwrap()));
    let (_, second) = scanned(&a, &[foreign, &a.plates[1]]);
    assert!(!on_ties(&second.unwrap()));
    let (_, all) = scanned(&a, &[foreign, &a.plates[1], &a.plates[0]]);
    assert_eq!(all.unwrap_err(), NOT_OF_ONE);

    // Typed by hand, on Check: with a key missing mr asks for it, and with all of them Restore
    // stops: nothing is exported, nothing can be watched.
    let (m, node, _) = checked(&a, &[&a.plates[0], foreign], false);
    assert!(!on_ties(&own_words(&m.step5(&node))));
    for checks in [false, true] {
        let (m, node, _) = checked(&a, &[&a.plates[0], &a.plates[1], foreign], checks);
        let s = m.step5(&node);
        assert_eq!(s.state, Step5State::VerifyRefused(CallState::Refused));
        assert_eq!(s.lead[0], NOT_OF_ONE);
        assert_eq!(s.panels.len(), 1, "no export");
        assert!(!m.watch_gate(&node).enabled);
        assert_eq!(m.rail_status(&node, 3), RailStatus::None);
    }
}

#[test]
fn wallet_right_and_untied_plates() {
    let (a, _) = two_refugiums();
    let right: Vec<&str> = a.plates.iter().map(String::as_str).collect();
    let (_, said) = scanned(&a, &right);
    assert!(!on_ties(&said.unwrap()));
    let (m, node, _) = checked(&a, &right, true);
    let s = m.step5(&node);
    assert_eq!(s.state, Step5State::Checked);
    assert_eq!(
        s.text,
        Some("mr checked the Refugium plate, the key plates and every seat.")
    );
    assert!(!own_words(&s).contains("These key plates"));
    assert_eq!(m.rail_status(&node, 3), RailStatus::Done);
    // Without the seat checks: what is said of the seats is as before, and no text on the plates.
    let (m, node, _) = checked(&a, &right, false);
    let s = m.step5(&node);
    assert_eq!(s.state, Step5State::NotEveryTied);
    assert!(!on_ties(&format!(
        "{}\n{}",
        own_words(&s),
        s.lines.join("\n")
    )));
    // One tied plate vouches for the two that name no wallet.
    let (_, said) = scanned(&a, &[&a.plates[0], &untied(&a, 1), &untied(&a, 2)]);
    assert!(!on_ties(&said.unwrap()));
    let (m, node, _) = checked(&a, &[&a.plates[0], &untied(&a, 1), &untied(&a, 2)], true);
    assert_eq!(m.step5(&node).state, Step5State::Checked);

    let none: Vec<String> = (0..3).map(|i| untied(&a, i)).collect();
    let none: Vec<&str> = none.iter().map(String::as_str).collect();
    let (m, said) = scanned(&a, &none);
    assert!(said.as_ref().unwrap().ends_with(NO_WALLET), "{said:?}");
    assert_eq!(m.plates().len(), 3);
    let (m, node, _) = checked(&a, &none, true);
    let s = m.step5(&node);
    assert!(s.state.amber(), "{:?}", s.state);
    assert_eq!(s.text, Some(NO_WALLET));
    assert!(m.watch_gate(&node).enabled);
    let (m, node, _) = checked(&a, &none, false);
    let s = m.step5(&node);
    assert_eq!(s.state, Step5State::NotEveryTied);
    assert!(s.text.unwrap().starts_with(NO_WALLET));
    assert!(s.text.unwrap().contains("add the seat checks (step 4)"));
    assert!(!on_ties(&s.lines.join("\n")));
}

#[test]
fn wallet_record_never_vouches() {
    let (a, b) = two_refugiums();
    let (r0, r1, r2) = (a.keys[0].record(), a.keys[1].record(), a.keys[2].record());
    // Two key records of A and B's plate: a plate made of the records by the keys at hand would
    // name the wallet of the wrong set.
    let mixed = [r0.as_str(), &r1, &b.plates[2]];
    assert_eq!(scanned(&a, &mixed).1.unwrap_err(), NOT_OF_ONE);
    let (m, node, _) = checked(&a, &mixed, false);
    let s = m.step5(&node);
    assert_eq!(s.state, Step5State::VerifyRefused(CallState::Refused));
    assert_eq!(s.lead[0], NOT_OF_ONE);
    // Two records and one plate that names no wallet.
    let none = untied(&a, 2);
    let quiet = [r0.as_str(), &r1, &none];
    assert!(scanned(&a, &quiet).1.unwrap().ends_with(NO_WALLET));
    let (m, node, _) = checked(&a, &quiet, true);
    let s = m.step5(&node);
    assert_eq!(s.text, Some(NO_WALLET));
    assert!(!panel(&s).contains("the key plates name"), "{}", panel(&s));
    // Records alone: no text on ties, neither here nor in what mr printed.
    let alone = [r0.as_str(), &r1, &r2];
    assert!(!on_ties(&scanned(&a, &alone).1.unwrap()));
    let (m, node, _) = checked(&a, &alone, true);
    let s = m.step5(&node);
    assert_eq!(s.state, Step5State::Checked);
    assert!(!on_ties(&format!("{}\n{}", own_words(&s), panel(&s))));
    // A right plate beside them: no text either, and no count that takes a record for a plate.
    let (m, node, _) = checked(&a, &[&r0, &r1, &a.plates[2]], true);
    let s = m.step5(&node);
    assert_eq!(s.state, Step5State::Checked);
    assert!(!on_ties(&format!("{}\n{}", own_words(&s), panel(&s))));
}

/// The real mr, and the plates that it was given.
#[derive(Default)]
struct Kept(std::sync::Mutex<Vec<String>>);

impl RestoreApi for Kept {
    fn verify(&self, r: VerifyRequest, n: Network, io: &mut dyn Io) -> Outcome<()> {
        self.0.lock().unwrap().extend(r.keys.keys.iter().cloned());
        RealApi.verify(r, n, io)
    }
    fn export(
        &self,
        r: ExportRequest,
        n: Network,
        io: &mut dyn Io,
    ) -> Outcome<Vec<WatchDescriptor>> {
        self.0.lock().unwrap().extend(r.keys.keys.iter().cloned());
        RealApi.export(r, n, io)
    }
}

#[test]
fn wallet_plate_made_of_a_record_is_untied() {
    let (a, _) = two_refugiums();
    let (r0, r1) = (a.keys[0].record(), a.keys[1].record());
    let (mut node, sc) = connected();
    let mut m = model(&a.card.join("\n"), &[&r0, &r1, &a.plates[2]], &[]);
    let kept = Kept::default();
    stack(|| check_at(&mut m, &mut node, &sc, &kept, 324_700));
    let given = kept.0.into_inner().unwrap();
    assert_eq!(given.len(), 6, "verify and export");
    for (i, plate) in given.iter().enumerate() {
        assert_eq!(ties_on(plate).is_empty(), i % 3 != 2, "{plate}");
    }
}

/// A plate cut for the first shape stands for a later one of the same keys: nothing is refused
/// while a seat of the first is still open.
#[test]
fn wallet_scan_judges_no_shape_before_all_seats() {
    let of = |templates: &str| {
        let file = tempfile::NamedTempFile::new().unwrap();
        std::fs::write(file.path(), templates).unwrap();
        let keys = (0..3).map(|i| key(u32::from(i), i)).collect();
        stack(|| make(Err(file.path()), keys, false).unwrap())
    };
    let first = format!("template {TWO_OF_THREE}\nslots none\n");
    let both = format!("{first}\ntemplate wsh(sortedmulti(2,@0,@1))\nslots none\n");
    let (first, both) = (of(&first), of(&both));
    assert_eq!(ties_on(&both.plates[0]).len(), 2);
    assert_eq!(ties_on(&first.plates[0]).len(), 1);
    let [p0, p1, p2] = [0, 1, 2].map(|i| first.plates[i].as_str());
    for order in [[p0, p1, p2], [p2, p1, p0], [p1, p2, p0]] {
        for n in 1..=3 {
            let said = scanned(&both, &order[..n]).1.unwrap();
            assert!(
                !on_ties(&said) && !said.contains("another wallet"),
                "{said}"
            );
        }
    }
}

/// The line on key plate `k`, which names only other wallets.
fn of_another(k: usize) -> String {
    format!(
        "Key plate {k} was made for another wallet. Its key may be in both wallets, or the plate may have been put in by mistake. Compare the first two addresses with ones you know."
    )
}

/// The plate of `seat` of `m` that names another wallet only, or this one too.
fn stray(m: &Made, seat: usize, this_too: bool) -> String {
    let mut ties = vec![[0x5a, 1, 2, 3]];
    if this_too {
        ties.extend(ties_on(&m.plates[seat]));
    }
    format!("@{seat}={}", m.keys[seat].plate(&ties, m.fps))
}

#[test]
fn wallet_plate_of_another_wallet_beside_right_ones() {
    let (a, _) = two_refugiums();
    let other = stray(&a, 2, false);
    let r = |i: usize| a.plates[i].as_str();
    for (checks, state, text) in [
        (
            true,
            Step5State::NotEverythingCompared,
            "mr checked the Refugium plate, but not every key plate.",
        ),
        (
            false,
            Step5State::NotEveryTied,
            "mr checked the Refugium plate, but not every key plate and not every seat. ",
        ),
    ] {
        let (m, node, _) = checked(&a, &[r(0), r(1), &other], checks);
        let s = m.step5(&node);
        assert_eq!(s.state, state);
        assert!(s.text.unwrap().starts_with(text), "{:?}", s.text);
        assert_eq!(s.strays, [of_another(3)]);
        assert!(s.lead.is_empty());
        assert!(m.watch_gate(&node).enabled);
        for step in [3, 5] {
            assert_eq!(m.rail_status(&node, step), RailStatus::None);
        }
    }

    // Counted as step 3 shows the entries: an empty one has its number, a plate that is typed
    // string by string has one for each.
    let (first, second) = r(0).split_once(' ').unwrap();
    for (keys, at) in [
        (vec![r(0), "", r(1), &other], vec![4]),
        (vec!["", &other, r(1), r(0)], vec![2]),
        (vec![first, second, r(1), &other], vec![4]),
    ] {
        let (m, node, _) = checked(&a, &keys, true);
        let said: Vec<String> = at.into_iter().map(of_another).collect();
        assert_eq!(m.step5(&node).strays, said, "{keys:?}");
    }

    // Beside a key record the plates are made again for mr: the line is from the plates as read.
    let record = a.keys[0].record();
    let (m, node, _) = checked(&a, &[&record, r(1), &other], true);
    assert_eq!(m.step5(&node).strays, [of_another(3)]);

    // A plate that names this wallet and another is this wallet's.
    let both = stray(&a, 2, true);
    let (m, node, _) = checked(&a, &[r(0), r(1), &both], true);
    let s = m.step5(&node);
    assert_eq!(s.state, Step5State::Checked);
    assert!(s.strays.is_empty());

    // The scan says it once every key is there, of the plate by its place at step 3.
    let (_, said) = scanned(&a, &[r(0), &other]);
    assert!(!said.unwrap().contains("another wallet"));
    let (m, said) = scanned(&a, &[r(0), &other, r(1)]);
    let at = m
        .plates()
        .iter()
        .position(|p| other.ends_with(p.text()))
        .unwrap();
    assert!(said.unwrap().ends_with(&of_another(at + 1)));
    let (_, said) = scanned(&a, &[r(0), &both, r(1)]);
    assert!(!said.unwrap().contains("another wallet"));
}

#[test]
fn wallet_one_person_holds_every_key() {
    let one = stack(|| {
        let keys = (0..3).map(|i| key(20, i)).collect();
        make(Ok(TWO_OF_THREE), keys, false).unwrap()
    });
    let right: Vec<&str> = one.plates.iter().map(String::as_str).collect();
    let (_, said) = scanned(&one, &right);
    assert!(!said.unwrap().contains("another wallet"));
    let (m, node, _) = checked(&one, &right, true);
    let s = m.step5(&node);
    assert_eq!(s.state, Step5State::Checked);
    assert!(s.strays.is_empty());
}

/// The words that would vouch for a plate that names no wallet.
const VOUCH: [&str; 7] = [
    "checked",
    "confirmed",
    "match",
    "verified",
    "belongs to this",
    "✓",
    "✔",
];

#[test]
fn no_checked_word_for_untied() {
    let (a, _) = two_refugiums();
    let none: Vec<String> = (0..3).map(|i| untied(&a, i)).collect();
    let none: Vec<&str> = none.iter().map(String::as_str).collect();
    let clean = |text: &str, what: &str| {
        for w in VOUCH {
            assert!(!text.to_lowercase().contains(w), "{what}: {w}: {text}");
        }
    };
    clean(&scanned(&a, &none).1.unwrap(), "scan");
    let other = "0123456789abcdef:@0=sc:c0f3-5a95-fdc4-ec4b-442a-5ae6-1848-91e8";
    for (what, checks) in [
        ("every check", a.checks.clone()),
        ("no check", vec![]),
        ("one check", a.checks[..1].to_vec()),
        (
            "another set's too",
            [&a.checks[..], &[other.to_owned()]].concat(),
        ),
    ] {
        let (mut node, sc) = connected();
        let checks: Vec<&str> = checks.iter().map(String::as_str).collect();
        let mut m = model(&a.card.join("\n"), &none, &checks);
        stack(|| check_at(&mut m, &mut node, &sc, &RealApi, 324_700));
        let s = m.step5(&node);
        assert!(s.state.amber(), "{what}: {:?}", s.state);
        assert!(own_words(&s).contains(NO_WALLET), "{what}");
        clean(&own_words(&s), what);
        // No mark at the key plates' step nor at Check's.
        assert_eq!(m.rail_status(&node, 3), RailStatus::None, "{what}");
        assert_eq!(m.rail_status(&node, 5), RailStatus::None, "{what}");
    }
}

/// The kits of a saved setup from its kit notes alone, or with `line` in place of the seat's own
/// `mk encode` line.
fn from_notes(m: &Made, change: impl Fn(&str) -> String) -> Vec<PublicKit> {
    let notes: Vec<String> = m
        .print
        .lines()
        .map(|l| {
            if l.trim_start().starts_with("kit mk1 plate for seat @0") {
                change(l)
            } else {
                l.to_owned()
            }
        })
        .collect();
    let held = HeldInputs {
        card: m.card.clone(),
        digest: m.digest.clone(),
        plates: Vec::new(),
        seat_checks: Vec::new(),
        born: None,
    };
    PublicKit::from_saved(&notes.join("\n"), &held)
}

/// The plate of seat @0 in `kits`: its strings, joined; one form in every kit.
fn plate0(kits: &[PublicKit]) -> String {
    let mut all: Vec<String> = kits
        .iter()
        .map(|k| {
            k.records
                .iter()
                .filter(|r| r.seat == Some(0) && r.value.starts_with("mk1"))
                .map(|r| r.value.clone())
                .collect::<Vec<_>>()
                .join(" ")
        })
        .filter(|p| !p.is_empty())
        .collect();
    all.dedup();
    assert_eq!(all.len(), 1, "one plate of seat @0: {all:?}");
    all.remove(0)
}

#[test]
fn wallet_saved_line_untied() {
    let print = include_str!("goldens/kits/family_create.txt");
    let card = tie_support::printed(print);
    let tie = |l: &str| {
        let (head, rest) = l.split_once(" --tie ").unwrap();
        let (_, tail) = rest.split_once('`').unwrap();
        (head.to_owned(), format!("`{tail}"))
    };
    // As printed: the plate names what the line says.
    let kits = from_notes(&card, str::to_owned);
    assert_eq!(kits.len(), 8);
    assert_eq!(ties_on(&plate0(&kits)), [[0x9d, 0x1b, 0xe3, 0x37]]);
    // With --untied: read, and the plate names none.
    let kits = from_notes(&card, |l| {
        let (head, tail) = tie(l);
        format!("{head} --untied{tail}")
    });
    assert_eq!(kits.len(), 8);
    assert_eq!(ties_on(&plate0(&kits)), Vec::<[u8; 4]>::new());
    // Refused: both, the old flag, no flag, --untied twice, a tie that is no 8 hex, and a tie
    // that these keys do not make.
    for flags in [
        " --tie 9d1be337 --untied",
        " --untied --tie 9d1be337",
        " --policy-id-stub 9d1be337",
        "",
        " --untied --untied",
        " --tie 9d1be33",
        " --tie 9d1be33g",
        " --tie",
        " --tie 4bb3aabd",
        " --tie 9d1be337 --tie 4bb3aabd",
    ] {
        let kits = from_notes(&card, |l| {
            let (head, tail) = tie(l);
            format!("{head}{flags}{tail}")
        });
        assert!(kits.is_empty(), "{flags:?} was read");
    }
}
