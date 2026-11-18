//! W2 (design/SPEC_w2_mr_gui_sitting.md §W2-21), `w2_sitting.rs`: one test per
//! TRACE row of mr-gui's side of the sitting that runs in the model suite
//! (the TRACE file of W2 indexes them). Phase D adds the first row.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::PathBuf;
use std::process::Command;

use refugium_node::node::{Network, Node};
use refugium_view::create::menu::path::PathKind;
use refugium_view::create::menu::seeds::{Make, SeedId, SeedKind};
use refugium_view::create::menu::{Band, RefugeId};
use refugium_view::create::{CreateModel, Role, RowId};

/// The workspace root (this crate's manifest is two levels below it).
fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Row `w2_sitting_deleted` (§W2-14): the Sitting build is gone: no `sitting`
/// feature on mr-gui, no file of it tracked, no check script.
#[test]
fn w2_sitting_deleted() {
    let root = workspace_root();
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
    let meta = Command::new(&cargo)
        .args(["metadata", "--locked", "--format-version", "1", "--no-deps"])
        .current_dir(&root)
        .output()
        .unwrap();
    assert!(meta.status.success(), "cargo metadata failed");
    let meta: serde_json::Value = serde_json::from_slice(&meta.stdout).unwrap();
    let pkg = meta["packages"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["name"] == "mr-gui")
        .expect("mr-gui is a workspace package");
    let features = pkg["features"].as_object().unwrap();
    assert!(
        !features.contains_key("sitting"),
        "mr-gui still has the feature `sitting`"
    );

    let ls = Command::new("git")
        .args(["ls-files", "crates/mr-gui"])
        .current_dir(&root)
        .output()
        .unwrap();
    assert!(ls.status.success(), "git ls-files failed");
    let ls = String::from_utf8(ls.stdout).unwrap();
    let left: Vec<&str> = ls
        .lines()
        .filter(|p| {
            p.starts_with("crates/mr-gui/src/sitting/")
                || *p == "crates/mr-gui/ui/sitting.slint"
                || (p.starts_with("crates/mr-gui/tests/sitting_") && p.ends_with(".rs"))
        })
        .collect();
    assert!(left.is_empty(), "Sitting files still tracked: {left:?}");

    assert!(
        !root.join("scripts/sitting-feature-check.sh").exists(),
        "scripts/sitting-feature-check.sh still exists"
    );
}

// ---- step 4's page (phase A, step A1) ----------------------------------------

/// This computer's clock in these rows.
const NOW: u64 = 1_790_986_000;

/// The spec's text of §W2-17, verbatim, by id (the oracle of the rows).
const P_01: &str = "Here you plan every seed this Refugium needs. Seeds made in the sitting are made with mr-sitting, a program that runs in a terminal on the offline computer; it hands each seat's public key back to this page. Refugium Wallet never sees a seed's words.";
const P_02: &str = "A seed can be drawn in the sitting from dice, coins or pills, brought by its holder, or grown from root 1, the Creator's root: root 1's plate and passphrase can make every seed grown from it again, as a second backup of an heir's seed.";
const S_05: &str = "A is a root's letter: a grown seed takes a letter from B to P.";
const S_06: &str = "Letter: read from the seed in the sitting.";
const R_02: &str = "Root 1 is a seed of its own, made in the sitting and engraved on a plate titled KEEP; DO NOT LOAD. Keep it with the Creator's kit; never load it on a signer.";
const PC_02_ROOT: &str = "After Mint, step 6 lists the public plates of each kit; one more, optional, for root 1's label plate, engraved last.";
const PC_02_NO_ROOT: &str = "After Mint, step 6 lists the public plates of each kit.";
const K_02: &str = "Filled in when the sitting's hand-back is read.";

/// S4's Example: Alice Creator, Bob Co-signer, Carol Heir; one refuge with
/// Alice and Bob's Multisig path and Carol's Primary heir path.
struct Ex {
    m: CreateModel,
    a: RowId,
    b: RowId,
    c: RowId,
    vault: RefugeId,
}

fn person(m: &mut CreateModel, name: &str, roles: &[Role]) -> RowId {
    let id = m.add_person();
    m.set_person_name(id, name);
    for r in roles {
        m.tick_role(id, *r, true);
    }
    id
}

fn add_path(m: &mut CreateModel, r: RefugeId, ticked: &[RowId], kind: PathKind) {
    m.open_picker(r);
    for t in ticked {
        m.picker_tick(*t, true);
    }
    m.picker_choose(kind);
    m.picker_add().expect("the path is added");
}

fn example() -> Ex {
    let mut m = CreateModel::new();
    assert!(m.choose_build_my_own());
    m.set_now(NOW);
    let a = m.people()[0];
    m.set_person_name(a, "Alice");
    let b = person(&mut m, "Bob", &[Role::Cosigner]);
    let c = person(&mut m, "Carol", &[Role::Heir]);
    let vault = m.add_refuge(Band::Vault).unwrap();
    add_path(&mut m, vault, &[a, b], PathKind::Multisig);
    add_path(&mut m, vault, &[c], PathKind::PrimaryHeir);
    Ex { m, a, b, c, vault }
}

fn seed(person: RowId, kind: SeedKind) -> SeedId {
    SeedId { person, kind }
}

fn headings(m: &CreateModel) -> Vec<&'static str> {
    m.step4_page().unwrap().headings
}

fn all_to(m: &mut CreateModel, make: Make) {
    for s in m.build_seeds() {
        m.set_seed_make(s, make);
    }
    for s in m.build_seeds() {
        assert_eq!(m.seed_make(s), Some(make), "every seed is made this way");
    }
}

#[test]
fn w2_page_parts() {
    let mut ex = example();
    let bob = seed(ex.b, SeedKind::Cosigner);
    assert_eq!(
        headings(&ex.m),
        [
            "Letters and key order",
            "Your seeds",
            "The root",
            "Plates",
            "The sitting",
            "Each seat's key"
        ]
    );
    assert!(ex.m.set_seed_make(bob, Make::Record));
    assert_eq!(
        headings(&ex.m),
        [
            "Letters and key order",
            "Your seeds",
            "Make each seed",
            "The root",
            "Plates",
            "The sitting",
            "Each seat's key"
        ]
    );
}

#[test]
fn w2_page_all_records() {
    let mut ex = example();
    all_to(&mut ex.m, Make::Record);
    assert_eq!(
        headings(&ex.m),
        [
            "Letters and key order",
            "Your seeds",
            "Make each seed",
            "Each seat's key"
        ]
    );
}

#[test]
fn w2_make_defaults() {
    let mut ex = example();
    let (a, b, c, vault) = (ex.a, ex.b, ex.c, ex.vault);
    let d = person(&mut ex.m, "Dave", &[Role::Cosigner, Role::Heir]);
    add_path(&mut ex.m, vault, &[a, b, d], PathKind::Multisig);
    add_path(&mut ex.m, vault, &[d], PathKind::SecondaryHeir);
    let m = &ex.m;
    let make = |s| m.seed_make(s);
    assert_eq!(make(seed(a, SeedKind::Creator)), Some(Make::Grown));
    assert_eq!(make(seed(c, SeedKind::Heir)), Some(Make::Grown));
    assert_eq!(make(seed(b, SeedKind::Cosigner)), Some(Make::Draws));
    assert_eq!(make(seed(d, SeedKind::Cosigner)), Some(Make::Draws));
    assert_eq!(make(seed(d, SeedKind::Heir)), Some(Make::Grown));
}

#[test]
fn w2_cosigner_grown_warns() {
    let mut ex = example();
    let (bob, carol) = (seed(ex.b, SeedKind::Cosigner), seed(ex.c, SeedKind::Heir));
    assert_eq!(ex.m.seed_warning(bob), None, "a drawn co-signer's seed");
    assert_eq!(ex.m.seed_warning(carol), None, "a grown Heir's seed");
    assert!(ex.m.set_seed_make(bob, Make::Grown));
    assert_eq!(
        ex.m.seed_warning(bob).as_deref(),
        Some(
            "Grown from root 1, the Creator's root: whoever holds root 1's plate can make this seed again and sign as Bob. A co-signer's seed is usually drawn."
        )
    );
    assert_eq!(ex.m.seed_warning(carol), None);
}

#[test]
fn w2_grown_letter_a_disabled() {
    let mut ex = example();
    let (alice, bob) = (
        seed(ex.a, SeedKind::Creator),
        seed(ex.b, SeedKind::Cosigner),
    );
    // Alice's seed is grown: pill A is disabled with W2-S-05 and cannot be set.
    assert_eq!(ex.m.seed_letter_refusal(alice, 'A').as_deref(), Some(S_05));
    assert!(!ex.m.set_seed_letter(alice, 'A'));
    assert_eq!(ex.m.seed_letter(alice), Some('B'));
    // Bob's seed is drawn: pill A is enabled and can be set.
    assert_eq!(ex.m.seed_letter_refusal(bob, 'A'), None);
    assert!(ex.m.set_seed_letter(bob, 'A'));
    assert_eq!(ex.m.seed_letter(bob), Some('A'));
}

#[test]
fn w2_letter_defaults_from_b() {
    let ex = example();
    let l = |p, k| ex.m.seed_letter(seed(p, k));
    assert_eq!(l(ex.a, SeedKind::Creator), Some('B'));
    assert_eq!(l(ex.b, SeedKind::Cosigner), Some('C'));
    assert_eq!(l(ex.c, SeedKind::Heir), Some('D'));
}

#[test]
fn w2_brought_no_pills() {
    let mut ex = example();
    let (bob, carol) = (seed(ex.b, SeedKind::Cosigner), seed(ex.c, SeedKind::Heir));
    assert!(ex.m.seed_pills_shown(carol));
    assert_eq!(ex.m.seed_letter_line(carol), None);
    assert!(ex.m.set_seed_make(carol, Make::Existing));
    assert!(!ex.m.seed_pills_shown(carol), "no pills on Carol's block");
    assert_eq!(ex.m.seed_letter_line(carol), Some(S_06));
    assert!(ex.m.seed_pills_shown(bob));
    assert_eq!(ex.m.seed_letter_line(bob), None);
}

#[test]
fn w2_root_section() {
    let ex = example();
    let root = ex.m.root_section().expect("Alice and Carol are grown");
    assert_eq!(
        root.line,
        "Root 1 (Alice, Creator) grows the seeds with letters B, D."
    );
}

#[test]
fn w2_no_root_when_none_grown() {
    let mut ex = example();
    all_to(&mut ex.m, Make::Draws);
    assert_eq!(ex.m.root_section(), None);
    assert!(!headings(&ex.m).contains(&"The root"));
}

#[test]
fn w2_plate_count() {
    let mut ex = example();
    let (bob, carol) = (seed(ex.b, SeedKind::Cosigner), seed(ex.c, SeedKind::Heir));
    let line = |m: &CreateModel| m.plates_section().unwrap().line;
    assert_eq!(
        line(&ex.m),
        "Blank plates for the sitting: 3 (1 root plate, 2 seed plates)."
    );
    assert!(ex.m.set_seed_make(carol, Make::Existing));
    assert_eq!(
        line(&ex.m),
        "Blank plates for the sitting: 3 (1 root plate, 1 seed plate, up to 1 for brought seeds)."
    );
    // The emergency key, grown, is the root plate's, as the Creator's seed is.
    let mut ex = example();
    let (a, vault) = (ex.a, ex.vault);
    let _ = bob;
    add_path(&mut ex.m, vault, &[a], PathKind::Emergency);
    assert_eq!(
        line(&ex.m),
        "Blank plates for the sitting: 3 (1 root plate, 2 seed plates)."
    );
}

#[test]
fn w2p_page_texts() {
    let mut ex = example();
    let page = ex.m.step4_page().unwrap();
    assert_eq!(page.intro, P_01);
    assert_eq!(page.explanation.closing, P_02);
    // STOP-P2 (a): the same two texts with every seed made elsewhere.
    all_to(&mut ex.m, Make::Record);
    let page = ex.m.step4_page().unwrap();
    assert_eq!(page.intro, P_01);
    assert_eq!(page.explanation.closing, P_02);
}

#[test]
fn w2p_make_radios() {
    let mut ex = example();
    let (alice, bob, carol) = (
        seed(ex.a, SeedKind::Creator),
        seed(ex.b, SeedKind::Cosigner),
        seed(ex.c, SeedKind::Heir),
    );
    let labels: Vec<&str> =
        ex.m.seed_make_choices(bob)
            .iter()
            .map(|c| c.label)
            .collect();
    assert_eq!(
        labels,
        [
            "Drawn in the sitting",
            "Grown from root 1",
            "Brought: its holder types an existing seed in the sitting",
            "Made elsewhere: its holder brings its key record"
        ]
    );
    let chosen = |m: &CreateModel, s| -> Vec<bool> {
        m.seed_make_choices(s).iter().map(|c| c.chosen).collect()
    };
    assert_eq!(chosen(&ex.m, bob), [true, false, false, false]);
    assert_eq!(chosen(&ex.m, alice), [false, true, false, false]);
    // A choice is kept while another seed changes, and while the page changes.
    assert!(ex.m.set_seed_make(bob, Make::Existing));
    assert!(ex.m.set_seed_make(carol, Make::Record));
    assert_eq!(chosen(&ex.m, bob), [false, false, true, false]);
    assert_eq!(chosen(&ex.m, carol), [false, false, false, true]);
    ex.m.set_person_name(ex.b, "Robert");
    assert_eq!(chosen(&ex.m, bob), [false, false, true, false]);
    let (vault, a) = (ex.vault, ex.a);
    add_path(&mut ex.m, vault, &[a], PathKind::Emergency);
    assert_eq!(chosen(&ex.m, bob), [false, false, true, false]);
    assert_eq!(chosen(&ex.m, carol), [false, false, false, true]);
}

#[test]
fn w2p_show_words() {
    let mut ex = example();
    let (alice, bob, carol) = (
        seed(ex.a, SeedKind::Creator),
        seed(ex.b, SeedKind::Cosigner),
        seed(ex.c, SeedKind::Heir),
    );
    assert!(ex.m.set_seed_make(bob, Make::Record));
    assert!(ex.m.set_seed_make(carol, Make::Existing));
    // Grown (Alice, B) and record (Bob, C) show the words; brought (Carol) none.
    assert_eq!(
        ex.m.seed_words(alice).map(|w| w.title).as_deref(),
        Some("Show letter B's 128 words")
    );
    assert_eq!(
        ex.m.seed_words(bob).map(|w| w.title).as_deref(),
        Some("Show letter C's 128 words")
    );
    assert!(ex.m.seed_words(carol).is_none());
    assert!(ex.m.set_seed_make(carol, Make::Draws));
    assert!(ex.m.seed_words(carol).is_some());
}

#[test]
fn w2p_signer_line() {
    let mut ex = example();
    let bob = seed(ex.b, SeedKind::Cosigner);
    assert_eq!(ex.m.signer_line(), None, "no record seed");
    assert!(ex.m.make_section().is_none());
    assert!(ex.m.set_seed_make(bob, Make::Record));
    assert!(ex.m.signer_line().is_some());
    assert!(ex.m.make_section().is_some());
}

#[test]
fn w2p_brought_provisional() {
    let mut ex = example();
    let (bob, carol) = (seed(ex.b, SeedKind::Cosigner), seed(ex.c, SeedKind::Heir));
    assert!(ex.m.set_seed_make(carol, Make::Existing));
    // Carol keeps the first free letter, D; it is no other seed's.
    assert_eq!(ex.m.seed_letter(carol), Some('D'));
    assert_ne!(ex.m.seed_letter(carol), ex.m.seed_letter(bob));
    // A seed that appears brought later takes the first free one.
    let (vault, a) = (ex.vault, ex.a);
    let e = person(&mut ex.m, "Eve", &[Role::Heir]);
    add_path(&mut ex.m, vault, &[e], PathKind::SecondaryHeir);
    let eve = seed(e, SeedKind::Heir);
    assert!(ex.m.set_seed_make(eve, Make::Existing));
    assert_eq!(ex.m.seed_letter(eve), Some('E'));
    let _ = a;
}

#[test]
fn w2p_root_texts() {
    let ex = example();
    let root = ex.m.root_section().unwrap();
    assert_eq!(root.hint, R_02);
}

#[test]
fn w2p_plate_hint() {
    let mut ex = example();
    assert_eq!(ex.m.plates_section().unwrap().hint, PC_02_ROOT);
    // With no root there is no "one more" clause.
    all_to(&mut ex.m, Make::Draws);
    assert_eq!(ex.m.plates_section().unwrap().hint, PC_02_NO_ROOT);
}

#[test]
fn w2p_root_mask_shrinks() {
    let mut ex = example();
    let (alice, carol) = (seed(ex.a, SeedKind::Creator), seed(ex.c, SeedKind::Heir));
    assert_eq!(ex.m.root_mask(), ['B', 'D']);
    assert!(ex.m.set_seed_make(carol, Make::Draws));
    assert_eq!(ex.m.root_mask(), ['B']);
    assert_eq!(
        ex.m.root_section().unwrap().line,
        "Root 1 (Alice, Creator) grows the seeds with letters B."
    );
    assert!(ex.m.set_seed_make(alice, Make::Draws));
    assert!(ex.m.root_mask().is_empty());
    assert_eq!(ex.m.root_section(), None);
}

#[test]
fn w2p_sitting_seat_before_handback() {
    let mut ex = example();
    let node = Node::new(
        Network::signet(),
        PathBuf::from("/nonexistent/signet/.cookie"),
    );
    let bob = seed(ex.b, SeedKind::Cosigner);
    let seat = ex.m.seat_seeds().iter().position(|s| *s == bob).unwrap();
    // Bob's seed is drawn in the sitting: hint, no record command, a read-only field.
    let blk = &ex.m.seat_blocks(&node)[seat];
    assert_eq!(blk.key_hint, Some(K_02));
    assert!(blk.key_readonly);
    assert_eq!(blk.record, None);
    assert_eq!(blk.record_lead, None);
    assert_eq!(blk.record_remedy, None);
    assert!(!ex.m.edit_key(seat, "@1=[00000000/270028h/1h/1h]xpub"));
    assert!(ex.m.key_field(seat).record().is_none());
    // A record seed's seat: today's key field and record command.
    assert!(ex.m.set_seed_make(bob, Make::Record));
    let blk = &ex.m.seat_blocks(&node)[seat];
    assert_eq!(blk.key_hint, None);
    assert!(!blk.key_readonly);
    assert!(blk.record.is_some());
}

/// STOP-Q1 (Brian 2026-11-18: refuse): a seed that holds A is not made grown, and
/// nothing changes.
#[test]
fn w2p_grown_refused_on_a() {
    let mut ex = example();
    let alice = seed(ex.a, SeedKind::Creator);
    assert!(ex.m.set_seed_make(alice, Make::Draws));
    assert!(ex.m.set_seed_letter(alice, 'A'));
    let before = headings(&ex.m);
    assert!(
        !ex.m.set_seed_make(alice, Make::Grown),
        "STOP-Q1: Grown is refused while the seed holds A"
    );
    assert_eq!(ex.m.seed_make(alice), Some(Make::Draws));
    assert_eq!(ex.m.seed_letter(alice), Some('A'));
    assert_eq!(ex.m.root_mask(), ['D']);
    assert_eq!(headings(&ex.m), before);
}

/// STOP-Q2 (Brian 2026-11-18: keep the current letter): a seed switched to Brought
/// keeps its letter as its provisional one, even when a lower letter is free.
#[test]
fn w2p_brought_keeps_letter() {
    let mut ex = example();
    let (alice, carol) = (seed(ex.a, SeedKind::Creator), seed(ex.c, SeedKind::Heir));
    // B is free after this, lower than Carol's D.
    assert!(ex.m.set_seed_letter(alice, 'H'));
    assert!(ex.m.set_seed_make(carol, Make::Existing));
    assert_eq!(
        ex.m.seed_letter(carol),
        Some('D'),
        "STOP-Q2: the brought seed keeps its letter"
    );
}

/// W2-15's schema-1 rule at A1 (the draft is still schema 1): a loaded draft makes
/// every seed elsewhere, its letters as saved; its radios still work.
#[test]
fn w2p_draft_load_makes() {
    let mut ex = example();
    let alice = seed(ex.a, SeedKind::Creator);
    let bob = seed(ex.b, SeedKind::Cosigner);
    assert!(ex.m.set_seed_make(alice, Make::Draws));
    assert!(ex.m.set_seed_letter(alice, 'A'));
    let d = ex.m.to_draft();
    let mut m = CreateModel::new();
    assert!(m.from_draft(&d));
    for s in m.build_seeds() {
        assert_eq!(
            m.seed_make(s),
            Some(Make::Record),
            "{s:?} is made elsewhere"
        );
    }
    m.set_person_name(ex.b, "Bobby");
    assert_eq!(m.seed_make(alice), Some(Make::Record));
    assert_eq!(m.seed_letter(alice), Some('A'));
    assert!(m.root_mask().is_empty(), "no grown seed holds A");
    assert!(
        m.set_seed_make(bob, Make::Draws),
        "the radios work after a load"
    );
}

/// W2-8: a seat whose seed becomes a sitting seed drops the record typed for it, so
/// its read-only field shows W2-K-02 and no record.
#[test]
fn w2p_sitting_clears_typed() {
    const REC0: &str = "@0=[9a6a2580/270028h/1h/0h]tpubDCCa6we38HRkaGX8Xt358NCHb2rmXZumb67Bh7JUP2nikAVaWnc6cQ4Ko2raVGuYmYTuQi7PiuvmvPPTdrsyWLydUyRuopMRyBXG3UCUZmZ";
    let mut ex = example();
    let alice = seed(ex.a, SeedKind::Creator);
    all_to(&mut ex.m, Make::Record);
    let seat = ex.m.seat_seeds().iter().position(|s| *s == alice).unwrap();
    assert_eq!(seat, 0);
    assert!(!ex.m.edit_key(0, REC0));
    assert!(ex.m.key_field(0).record().is_some());
    assert!(ex.m.set_seed_make(alice, Make::Draws));
    assert!(
        ex.m.key_field(0).record().is_none(),
        "a sitting seed's seat holds no typed record"
    );
    assert!(ex.m.keys_values().is_empty());
}

/// W2-2 item 4: with 16 seeds every seed has a letter (B to P hold 15), and no grown
/// seed holds A.
#[test]
fn w2p_sixteen_seeds_lettered() {
    let mut m = CreateModel::new();
    assert!(m.choose_build_my_own());
    m.set_now(NOW);
    let a = m.people()[0];
    m.set_person_name(a, "Alice");
    let v = m.add_refuge(Band::Vault).unwrap();
    add_path(&mut m, v, &[a], PathKind::Multisig);
    for i in 0..7 {
        let d = person(&mut m, &format!("D{i}"), &[Role::Cosigner, Role::Heir]);
        add_path(&mut m, v, &[d], PathKind::Multisig);
        add_path(&mut m, v, &[d], PathKind::PrimaryHeir);
    }
    let h = person(&mut m, "H", &[Role::Heir]);
    add_path(&mut m, v, &[h], PathKind::SecondaryHeir);
    let seeds = m.build_seeds();
    assert_eq!(seeds.len(), 16);
    for s in &seeds {
        let l = m.seed_letter(*s);
        assert!(l.is_some(), "{s:?} has no letter");
        assert!(
            !(l == Some('A') && m.seed_make(*s) == Some(Make::Grown)),
            "{s:?} is grown on A"
        );
    }
    // The 16th seed took A and starts on "Drawn in the sitting" (W2-2 item 4 Defaults).
    let on_a = seeds
        .iter()
        .find(|s| m.seed_letter(**s) == Some('A'))
        .unwrap();
    assert_eq!(m.seed_make(*on_a), Some(Make::Draws));
}

/// W2-4: no Plates section while no seed is made in the sitting.
#[test]
fn w2p_plates_none_without_sitting() {
    let mut ex = example();
    all_to(&mut ex.m, Make::Record);
    assert!(
        ex.m.plates_section().is_none(),
        "no sitting seed, no plates section"
    );
}

/// W2-4: the plate count names a root plate only when a seed is grown, and a seed
/// plate count only when a seed needs a plate of its own.
#[test]
fn w2p_plates_line_parts() {
    let mut ex = example();
    let (alice, bob, carol) = (
        seed(ex.a, SeedKind::Creator),
        seed(ex.b, SeedKind::Cosigner),
        seed(ex.c, SeedKind::Heir),
    );
    all_to(&mut ex.m, Make::Draws);
    let l = ex.m.plates_section().unwrap().line;
    assert!(!l.contains("root plate"), "no grown seed, no root: {l}");
    assert!(l.contains("3 seed plates"), "{l}");
    // Only the Creator's seed grown: its plate is the root's; no seed plate at all.
    assert!(ex.m.set_seed_make(alice, Make::Grown));
    assert!(ex.m.set_seed_make(bob, Make::Record));
    assert!(ex.m.set_seed_make(carol, Make::Record));
    let l = ex.m.plates_section().unwrap().line;
    assert!(l.contains("1 root plate"), "{l}");
    assert!(!l.contains("seed plate"), "no seed plate of its own: {l}");
}

/// A radio pressed on the seed's current make changes nothing and says so.
#[test]
fn w2p_same_make_is_no_change() {
    let mut ex = example();
    let alice = seed(ex.a, SeedKind::Creator);
    let cur = ex.m.seed_make(alice).unwrap();
    assert!(
        !ex.m.set_seed_make(alice, cur),
        "the same make is no change"
    );
}

// ---- the pin (phase A, step A2) --------------------------------------------

use mr_codec::sitting::{closing, handback, plan, verify_code};

/// The spec's example plan (§W2-5), the fixture A3 keeps.
const PLAN_EXAMPLE: &str = include_str!("fixtures/w2/plan-example.txt");

/// Row `w2p_pin_sitting_api` (§W2-0, §W2-23): the pinned mr-codec holds
/// `sitting::{plan, closing, handback}` and `verify_code`, and
/// `CreateRequest::default().root_record` is `None`.
#[test]
fn w2p_pin_sitting_api() {
    let plan = plan::parse(PLAN_EXAMPLE.as_bytes()).expect("the spec's plan parses");
    assert_eq!(plan.plan_id, "2290d2c2");
    assert_eq!(plan.keys.len(), 3);
    assert!(closing::parse_i8(b"").is_err());
    assert!(handback::parse(b"").is_err());
    let code = verify_code("a", "b", "c");
    assert_eq!(code.len(), 9, "XXXX-XXXX: {code}");
    assert!(
        mr_codec::api::CreateRequest::default()
            .root_record
            .is_none()
    );
}
