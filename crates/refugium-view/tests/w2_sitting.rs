//! W2 (design/SPEC_w2_mr_gui_sitting.md §W2-21), `w2_sitting.rs`: one test per
//! TRACE row of mr-gui's side of the sitting that runs in the model suite
//! (the TRACE file of W2 indexes them). Phase D adds the first row.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::PathBuf;
use std::process::Command;
use std::sync::Mutex;

use mr_codec::api::{
    CreateRequest, Failure as MrFailure, Io, MintedCard, Network as MrNetwork, Outcome, Report,
};
use refugium_node::core::Method;
use refugium_node::fake::ScriptedCore;
use refugium_node::node::{Clock, Network, Node, NodeState, Tip};
#[path = "support/port_compat.rs"]
mod port_compat;
use port_compat::PortCompat as _;
use refugium_view::create::menu::path::PathKind;
use refugium_view::create::menu::seeds::{Make, SeedId, SeedKind};
use refugium_view::create::menu::{Band, RefugeId};
use refugium_view::create::phone::{PHONE_NO, PHONE_YES};
use refugium_view::create::sitting::{ExportOutcome, Found, Platform, ReadOutcome};
use refugium_view::create::{CreateApi, PathLine};
use refugium_view::create::{CreateModel, Role, RowId};
use refugium_view::mr_panel::USAGE_TEXT;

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
        .args(["ls-files", "crates/mr-gui", "crates/mr-gui-ui"])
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
                || *p == "crates/mr-gui-ui/ui/sitting.slint"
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
const P_01: &str = "Here you choose how each seed this Refugium needs is made. Every seed is made, or typed in, at the sitting: mr-sitting, a program that runs in a terminal on the offline computer, makes or reads it there. Refugium Wallet never sees a seed's words.";
const P_02: &str = "A seed can be drawn in the sitting from dice, coins or pills, brought by its holder, or grown from root 1, the Creator's root: root 1's plate and passphrase can make every seed grown from it again, as a second backup of an heir's seed.";
const S_05: &str = "A is a root's letter: a grown seed takes a letter from B to P.";
const S_06: &str = "Letter: read from the seed in the sitting.";
const R_02: &str = "Root 1 is a seed of its own, made in the sitting and engraved on a plate titled ROOT 1: OFFLINE COMPUTER ONLY. Keep it with the Creator's kit; never load it on a signer.";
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
    m.set_now(NOW);
    let a = m.people()[0];
    m.set_person_name(a, "Alice");
    let b = person(&mut m, "Bob", &[Role::Cosigner]);
    let c = person(&mut m, "Carol", &[Role::Heir]);
    let vault = m.add_refuge(Band::Vault).unwrap();
    add_path(&mut m, vault, &[a, b], PathKind::Multisig);
    add_path(&mut m, vault, &[c], PathKind::PrimaryHeir);
    // SH-4 makes every seed default to W2_S_01 (drawn in the sitting). These rows are about
    // the root (grown seeds, `make grown root 1`), so the fixture sets Grown explicitly on the
    // Creator's seed and the Heir's seed, as the defaults of the earlier Template did.
    for s in m.build_seeds() {
        if s.kind != SeedKind::Cosigner {
            assert!(m.set_seed_make(s, Make::Grown));
        }
    }
    Ex { m, a, b, c, vault }
}

fn seed(person: RowId, kind: SeedKind) -> SeedId {
    SeedId { n: 1, person, kind }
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
    let ex = example();
    assert_eq!(
        headings(&ex.m),
        [
            "Letters and key order",
            "Your seeds",
            "The root",
            "Phone wallet",
            "Plates",
            "The sitting",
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
    // SH-4: a seed added after the fixture's own settings starts drawn (W2_S_01), every kind.
    assert_eq!(make(seed(b, SeedKind::Cosigner)), Some(Make::Draws));
    assert_eq!(make(seed(d, SeedKind::Cosigner)), Some(Make::Draws));
    assert_eq!(make(seed(d, SeedKind::Heir)), Some(Make::Draws));
    // The fixture set these two to Grown by hand and they stay so.
    assert_eq!(make(seed(a, SeedKind::Creator)), Some(Make::Grown));
    assert_eq!(make(seed(c, SeedKind::Heir)), Some(Make::Grown));
    // D1 (MOH T16): Build my own, as above, keeps Draws for every kind. A path from a preset card
    // starts a Creator seed and an Heir seed Grown and a Cosigner seed Draws, by kind.
    let mut p = CreateModel::new();
    p.start_toggle_preset("2of3-heir").unwrap();
    for s in p.build_seeds() {
        let want = match s.kind {
            SeedKind::Creator | SeedKind::Heir => Make::Grown,
            SeedKind::Cosigner | SeedKind::Emergency => Make::Draws,
        };
        assert_eq!(p.seed_make(s), Some(want), "a preset's {:?} seed", s.kind);
    }
}

#[test]
fn w2_cosigner_grown_warns() {
    let mut ex = example();
    let (bob, carol) = (seed(ex.b, SeedKind::Cosigner), seed(ex.c, SeedKind::Heir));
    assert_eq!(ex.m.seed_warning(bob), None, "a drawn co-signer's seed");
    assert_eq!(ex.m.seed_warning(carol), None, "a grown Heir's seed");
    assert!(
        !ex.m.mint_request(MINT_TIP).accept_grown_cosigner,
        "a grown Heir seed is not a grown Co-signer"
    );
    assert!(ex.m.set_seed_make(bob, Make::Grown));
    assert_eq!(
        ex.m.seed_warning(bob).as_deref(),
        Some(
            "Grown from root 1, the Creator's root: whoever holds root 1's plate can make this seed again and sign as Bob. A co-signer's seed is usually drawn."
        )
    );
    assert_eq!(ex.m.seed_warning(carol), None);
    // A6 (§W2-9): Mint's request says a Co-signer seed is grown.
    assert!(ex.m.mint_request(MINT_TIP).accept_grown_cosigner);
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
    // A3: I1 has `key ?` for Carol, and no letter written for her.
    let mut ex = example_at(EXPORT_T);
    let carol = seed(ex.c, SeedKind::Heir);
    assert!(ex.m.set_seed_make(carol, Make::Existing));
    let (_dir, bytes) = export_bytes(&mut ex, &idle_node(), &PathApi::new(Reply::Line));
    let p = plan::parse(&bytes).unwrap();
    let k = p.keys.iter().find(|k| k.person == "heir1").unwrap();
    assert_eq!(k.letter, None, "key ?");
    assert_eq!(k.make, plan::Make::Existing);
}

#[test]
fn w2_root_section() {
    let ex = example();
    let root = ex.m.root_section().expect("Alice and Carol are grown");
    assert_eq!(
        root.line,
        "Root 1 (Alice, Creator) grows the seeds with letters B, D."
    );
    // A3: I1's `root 1` block.
    let mut ex = example_at(EXPORT_T);
    let (_dir, bytes) = export_bytes(&mut ex, &idle_node(), &PathApi::new(Reply::Line));
    let p = plan::parse(&bytes).unwrap();
    let r = &p.roots[0];
    assert_eq!((r.number, r.letters.clone()), (1, vec!['B', 'D']));
    assert_eq!((r.person.as_str(), r.role.as_str()), ("creator", "creator"));
}

#[test]
fn w2_no_root_when_none_grown() {
    let mut ex = example();
    all_to(&mut ex.m, Make::Draws);
    assert_eq!(ex.m.root_section(), None);
    assert!(!headings(&ex.m).contains(&"The root"));
    // A3: no `root` line in I1.
    ex.m.set_now(EXPORT_T);
    let (_dir, bytes) = export_bytes(&mut ex, &idle_node(), &PathApi::new(Reply::Line));
    assert!(!plan_text(&bytes).lines().any(|l| l.starts_with("root")));
    assert!(plan::parse(&bytes).unwrap().roots.is_empty());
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
    // B1 (leg L12): a phone wallet with its plate counts one more.
    assert!(ex.m.set_phone_wallet(true));
    assert_eq!(
        line(&ex.m),
        "Blank plates for the sitting: 4 (1 root plate, 1 seed plate, up to 1 for brought seeds, 1 phone wallet plate)."
    );
    // The emergency key, grown, is the root plate's, as the Creator's seed is.
    let mut ex = example();
    let (a, vault) = (ex.a, ex.vault);
    let _ = bob;
    add_path(&mut ex.m, vault, &[a], PathKind::Emergency);
    assert!(ex.m.set_seed_make(seed(a, SeedKind::Emergency), Make::Grown));
    assert_eq!(
        line(&ex.m),
        "Blank plates for the sitting: 3 (1 root plate, 2 seed plates)."
    );
}

#[test]
fn w2p_page_texts() {
    let ex = example();
    let page = ex.m.step4_page().unwrap();
    assert_eq!(page.intro, P_01);
    assert_eq!(page.explanation.closing, P_02);
    let page = ex.m.step4_page().unwrap();
    assert_eq!(page.intro, P_01);
    assert_eq!(page.explanation.closing, P_02);
}

#[test]
fn w2p_show_words() {
    let mut ex = example();
    let (alice, bob, carol) = (
        seed(ex.a, SeedKind::Creator),
        seed(ex.b, SeedKind::Cosigner),
        seed(ex.c, SeedKind::Heir),
    );
    assert!(ex.m.set_seed_make(carol, Make::Existing));
    // Grown (Alice, B) and record (Bob, C) show the words; brought (Carol) none.
    assert_eq!(
        ex.m.seed_words(alice).map(|w| w.title).as_deref(),
        Some("Alice’s backup label: Seed B")
    );
    assert_eq!(
        ex.m.seed_words(bob).map(|w| w.title).as_deref(),
        Some("Bob’s backup label: Seed C")
    );
    assert!(ex.m.seed_words(carol).is_none());
    assert!(ex.m.set_seed_make(carol, Make::Draws));
    assert!(ex.m.seed_words(carol).is_some());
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

/// W2-2 item 4: with 16 seeds every seed has a letter (B to P hold 15), and no grown
/// seed holds A.
#[test]
fn w2p_sixteen_seeds_lettered() {
    let mut m = CreateModel::new();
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
    assert!(ex.m.set_seed_make(bob, Make::Existing));
    assert!(ex.m.set_seed_make(carol, Make::Existing));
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

// ---- the brought seed's letter question (step A9a; Brian 2026-11-18) ---------------

const S_08: &str = "Which block holds this seed's first word?";
const S_11: &str = "The BIP-39 word list is in alphabetical order, and each block of 128 words gives one letter: a seed's letter is the block of its first word. Refugium Wallet never asks for the words; the sitting reads the letter from them.";
/// W2-S-10's sixteen labels, from the BIP-39 English list (bitcoin/bips bip-0039/english.txt).
const BLOCKS: [&str; 16] = [
    "A: abandon to avocado",
    "B: avoid to cable",
    "C: cactus to copper",
    "D: copy to divide",
    "E: divorce to exit",
    "F: exotic to garment",
    "G: gas to husband",
    "H: hybrid to lend",
    "I: length to morning",
    "J: mosquito to paper",
    "K: parade to quiz",
    "L: quote to say",
    "M: scale to soup",
    "N: source to that",
    "O: theme to useful",
    "P: useless to zoo",
];

fn chosen(m: &CreateModel, s: SeedId) -> Option<char> {
    let q = m.brought_letter(s).unwrap();
    let c: Vec<_> = q.choices.iter().filter(|c| c.chosen).collect();
    assert_eq!(c.len(), 1, "one radio chosen");
    c[0].letter
}

/// Row `w2_brought_letter_table` (§W2-2 item 4): the question, its 17 radios, the
/// not-known-yet warning; an answer becomes the seed's letter.
#[test]
fn w2_brought_letter_table() {
    let mut ex = example();
    let (bob, carol) = (seed(ex.b, SeedKind::Cosigner), seed(ex.c, SeedKind::Heir));
    assert!(ex.m.set_seed_make(carol, Make::Existing));
    let q =
        ex.m.brought_letter(carol)
            .expect("Carol's block asks the letter");
    assert_eq!(q.label, S_08);
    assert_eq!(q.hint, S_11);
    let labels: Vec<&str> = q.choices.iter().map(|c| c.label.as_str()).collect();
    let mut want = vec!["Not known yet"];
    want.extend(BLOCKS);
    assert_eq!(labels, want);
    assert!(q.choices.iter().all(|c| c.refusal.is_none()));
    assert_eq!(chosen(&ex.m, carol), None, "Not known yet is the default");
    assert_eq!(
        q.warning.as_deref(),
        Some(
            "Not known yet: if this seed's first word is in block B (Alice's seed) or C (Bob's seed), the sitting stops before any draw and this plan is made again with that letter."
        )
    );
    assert_eq!(
        ex.m.brought_letter(bob),
        None,
        "a drawn seed has no question"
    );
    assert!(ex.m.set_brought_letter(carol, Some('K')));
    assert_eq!(ex.m.seed_letter(carol), Some('K'));
    assert_eq!(chosen(&ex.m, carol), Some('K'));
    assert_eq!(ex.m.brought_letter(carol).unwrap().warning, None);
    assert!(!ex.m.seed_pills_shown(carol), "still no pills");
    assert!(
        ex.m.seed_letter_refusal(bob, 'K')
            .unwrap()
            .starts_with("K is already Carol's seed's letter."),
        "Bob's pill K is disabled with S5-4's reason"
    );
    assert!(ex.m.set_brought_letter(carol, None));
    assert_eq!(chosen(&ex.m, carol), None);
    assert_eq!(
        ex.m.seed_letter(carol),
        Some('K'),
        "the letter stays, provisional"
    );
}

/// Row `w2_brought_letter_moves` (§W2-2 item 4): an answer that is a drawn or grown
/// seed's letter moves that seed to the first free letter from B, with W2-S-14.
#[test]
fn w2_brought_letter_moves() {
    let mut ex = example();
    let (alice, bob, carol) = (
        seed(ex.a, SeedKind::Creator),
        seed(ex.b, SeedKind::Cosigner),
        seed(ex.c, SeedKind::Heir),
    );
    assert!(ex.m.set_seed_make(carol, Make::Existing));
    assert!(ex.m.set_brought_letter(carol, Some('C')));
    assert_eq!(ex.m.seed_letter(carol), Some('C'));
    assert_eq!(
        ex.m.seed_letter(bob),
        Some('D'),
        "Bob takes the first free letter"
    );
    assert_eq!(
        ex.m.seed_letter_notice(bob).as_deref(),
        Some("Letter moved from C to D: C is Carol's seed's letter, from its first word.")
    );
    assert_eq!(ex.m.seed_letter_notice(alice), None);
    assert!(ex.m.set_brought_letter(carol, Some('B')));
    assert_eq!(
        ex.m.seed_letter(alice),
        Some('C'),
        "grown Alice takes the freed C"
    );
    assert_eq!(ex.m.seed_make(alice), Some(Make::Grown));
    assert_eq!(ex.m.root_mask(), ['C']);
    assert_eq!(
        ex.m.seed_letter_notice(bob),
        None,
        "one notice: the last move"
    );
    assert!(ex.m.seed_letter_notice(alice).is_some());
    assert!(ex.m.set_seed_letter(bob, 'E'));
    assert_eq!(
        ex.m.seed_letter_notice(alice),
        None,
        "a letter change clears it"
    );
}

/// Plan row: the answer lasts while the seed stays brought.
#[test]
fn w2p_brought_answer_lasts() {
    let mut ex = example();
    let carol = seed(ex.c, SeedKind::Heir);
    assert!(ex.m.set_seed_make(carol, Make::Existing));
    assert!(ex.m.set_brought_letter(carol, Some('K')));
    ex.m.set_person_name(ex.b, "Bobby");
    assert_eq!(chosen(&ex.m, carol), Some('K'), "a name change keeps it");
    assert!(
        !ex.m.set_brought_letter(carol, Some('K')),
        "the same answer is no change"
    );
    assert!(ex.m.set_seed_make(carol, Make::Draws));
    assert!(ex.m.set_seed_make(carol, Make::Existing));
    assert_eq!(
        chosen(&ex.m, carol),
        None,
        "a seed brought again is not known yet"
    );
    assert_eq!(ex.m.seed_letter(carol), Some('K'));
}

/// Plan row: with 16 seeds, the seed an answer moves can only take A; a grown one
/// becomes drawn (W2-2 item 4).
#[test]
fn w2p_brought_moves_onto_a() {
    let mut m = CreateModel::new();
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
    for s in m.build_seeds() {
        if s.kind != SeedKind::Cosigner {
            // The seed holding letter A cannot be grown (STOP-Q1); it stays drawn.
            let _ = m.set_seed_make(s, Make::Grown);
        }
    }
    let seeds = m.build_seeds();
    let on_a = *seeds
        .iter()
        .find(|s| m.seed_letter(**s) == Some('A'))
        .unwrap();
    let alice = seed(a, SeedKind::Creator);
    assert_eq!(
        (m.seed_letter(alice), m.seed_make(alice)),
        (Some('B'), Some(Make::Grown))
    );
    assert!(m.set_seed_make(on_a, Make::Existing));
    assert!(m.set_brought_letter(on_a, Some('B')));
    assert_eq!(m.seed_letter(alice), Some('A'));
    assert_eq!(
        m.seed_make(alice),
        Some(Make::Draws),
        "a grown seed on A becomes drawn"
    );
    assert!(
        m.seed_letter_notice(alice)
            .unwrap()
            .starts_with("Letter moved from B to A: ")
    );
    assert!(!m.root_mask().contains(&'A'));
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

// ---- the plan file, Export and the sitting section (phase A, step A3) --------

const W2_X_01: &str = "mr gave no seat paths for this plan, so nothing was exported:";
const W2_X_03: &str =
    "Refugium Wallet could not write the plan to <folder> (<os error>). Choose another folder.";
const W2_X_05: &str = "Your node is not synced (Node: <state>). Export does not need it: a seat's path does not depend on the chain tip. mr has not checked the locks against the chain tip yet; it checks them at Mint (step 5), which waits for a synced node. If mr refuses a lock there, change that lock at step 3 and press Mint again: the plan holds no lock, so the hand-back still fits.";
const W2_SI_01: &str = "Approve, then run the sitting from the approval file (refugium-approval-<id>.json; on a USB drive for an offline computer). Every holder whose seed is drawn or brought types it there, with no one else looking.";
const BTN_FOLDER: &str = "Choose the sitting folder…";
const BTN_EXPORT: &str = "Export the plan and start the sitting";
/// The export time of the fixture rows.
const EXPORT_T: u64 = 1_790_985_704;
/// mr's signet anchor (K28).
const ANCHOR_TIME: u32 = 1_598_918_400;

/// A folder under the OS temp directory, removed at drop.
struct TempDir(PathBuf);

impl TempDir {
    fn new() -> TempDir {
        use std::sync::atomic::{AtomicU64, Ordering};
        static N: AtomicU64 = AtomicU64::new(0);
        let p = std::env::temp_dir().join(format!(
            "w2-sitting-test-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&p).unwrap();
        TempDir(p)
    }
    fn path(&self) -> PathBuf {
        self.0.clone()
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&self.0, std::fs::Permissions::from_mode(0o755));
        }
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// What the stub path line call gives.
#[derive(Clone)]
enum Reply {
    /// mr's path line, with `typed @0` to `@3`, under mr's class for it (INVALID, 2).
    Line,
    /// The same line under another code (exit-code review M2: only the INVALID bit is
    /// the path line).
    LineAs(u8),
    /// A usage error (code 64).
    Usage,
}

/// mr's path line text (no `mr: ` prefix), with `typed @0` to `@19`.
fn path_text() -> String {
    let typed: Vec<String> = (0..20)
        .map(|i| format!("typed @{i} at m/270028'/1'/{i}'"))
        .collect();
    format!(
        "create needs a key for every seat: {}; `mr` never generates a seed",
        typed.join(", ")
    )
}

/// A `CreateApi` that records each call's height and time and gives `reply`.
struct PathApi {
    calls: Mutex<Vec<(Option<u32>, Option<u32>)>>,
    reply: Mutex<Reply>,
}

impl PathApi {
    fn new(reply: Reply) -> PathApi {
        PathApi {
            calls: Mutex::new(Vec::new()),
            reply: Mutex::new(reply),
        }
    }
    fn calls(&self) -> Vec<(Option<u32>, Option<u32>)> {
        self.calls.lock().unwrap().clone()
    }
}

impl CreateApi for PathApi {
    fn create(
        &self,
        req: CreateRequest,
        _network: MrNetwork,
        _io: &mut dyn Io,
    ) -> Outcome<Option<MintedCard>> {
        self.calls.lock().unwrap().push((req.height, req.time));
        let failure = match *self.reply.lock().unwrap() {
            Reply::Line => MrFailure::invalid(path_text()),
            Reply::LineAs(code) => MrFailure::with_code(code, path_text()),
            Reply::Usage => MrFailure::usage("bad request"),
        };
        Outcome {
            report: Report::default(),
            result: Err(failure),
        }
    }
}

struct FixedClock(u64);

impl Clock for FixedClock {
    fn now(&self) -> u64 {
        self.0
    }
}

fn cookie() -> PathBuf {
    PathBuf::from("/nonexistent/signet/.cookie")
}

/// A node that has not connected.
fn idle_node() -> Node {
    Node::new(Network::signet(), cookie())
}

/// A node a Connect gave Synced.
fn synced_node() -> Node {
    let info = serde_json::json!({
        "chain": "signet", "blocks": 100, "headers": 100, "time": NOW,
        "mediantime": 1_790_985_000u64, "initialblockdownload": false,
        "pruned": false, "signet_challenge": "512103ad",
    });
    let sc = ScriptedCore::new().synced_but(NOW, Method::GetBlockchainInfo, info);
    let mut node = idle_node();
    node.connect_with(&sc.factory(), &FixedClock(NOW), &cookie)
        .unwrap();
    assert_eq!(node.state(), &NodeState::Synced);
    node
}

const PHONE_DIFFERS: &str = "The returned phone wallet or its seat differs from approval.";

fn example_at(now: u64) -> Ex {
    let mut ex = example();
    ex.m.set_now(now);
    ex
}

/// Export `ex` to a fresh folder; the plan bytes.
fn export_bytes(ex: &mut Ex, node: &Node, api: &PathApi) -> (TempDir, Vec<u8>) {
    let dir = TempDir::new();
    ex.m.choose_sitting_folder(dir.path());
    let ExportOutcome::Written(_) = ex.m.export_plan(node, api) else {
        panic!("Export made no plan")
    };
    // RW-2 (spec 4.1): the plan is held for the approval; no text plan file is written.
    let bytes = ex.m.exported_plan().unwrap().to_vec();
    (dir, bytes)
}

const PLAN_FIXTURE: &str = include_str!("fixtures/w2/plan-example.txt");

fn plan_text(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec()).unwrap()
}

#[test]
fn w2_plan_bytes() {
    let mut ex = example_at(EXPORT_T);
    let api = PathApi::new(Reply::Line);
    let (dir, bytes) = export_bytes(&mut ex, &idle_node(), &api);
    assert_eq!(plan_text(&bytes), PLAN_FIXTURE);
    plan::parse(&bytes).expect("mr-sitting parses what mr-gui wrote");
    // RW-2 (4.1): the plan is held for the approval; no text plan file is written.
    assert!(!dir.path().join("refugium-plan-2290d2c2.txt").exists());
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
    assert_eq!(ex.m.exported_plan(), Some(bytes.as_slice()));
    assert_eq!(ex.m.exported_to(), Some(dir.path().as_path()));
}

#[test]
fn w2_plan_person_tokens() {
    let mut ex = example_at(EXPORT_T);
    let (a, vault) = (ex.a, ex.vault);
    add_path(&mut ex.m, vault, &[a], PathKind::Emergency);
    let api = PathApi::new(Reply::Line);
    let (_dir, bytes) = export_bytes(&mut ex, &idle_node(), &api);
    let text = plan_text(&bytes);
    let persons: Vec<&str> = text
        .lines()
        .filter_map(|l| l.strip_prefix("person "))
        .collect();
    assert_eq!(
        persons,
        [
            "creator",
            "creator",
            "cosigner1",
            "heir1",
            "creator-emergency"
        ],
        "the root's person, then each key's"
    );
    for name in ["Alice", "Bob", "Carol"] {
        assert!(!text.contains(name), "{name} is in the bytes");
    }
    let p = plan::parse(&bytes).unwrap();
    let e = p.keys.last().unwrap();
    assert_eq!(
        (e.person.as_str(), e.role.as_str()),
        ("creator-emergency", "creator")
    );
}

#[test]
fn w2_export_refusals() {
    let node = idle_node();
    let state = node.state().name();
    // (1) A node that never synced, a folder chosen: warned, nothing asked, exported.
    let mut ex = example_at(EXPORT_T);
    let api = PathApi::new(Reply::Line);
    let want = W2_X_05.replace("<state>", state);
    let sec = ex.m.sitting_section(&node).expect("the sitting section");
    assert_eq!(sec.warning.as_deref(), Some(want.as_str()));
    let (_dir, bytes) = export_bytes(&mut ex, &node, &api);
    assert_eq!(plan_text(&bytes), PLAN_FIXTURE);
    assert_eq!(
        api.calls(),
        [(Some(0), Some(ANCHOR_TIME))],
        "the one anchor call"
    );
    assert!(
        matches!(ex.m.path_line(&node), PathLine::Waiting(_)),
        "step 3's path line still waits"
    );
    assert_eq!(ex.m.sitting_section(&synced_node()).unwrap().warning, None);
    // (2) The path line call gives usage (64): W2-X-01 and the usage text; no picker, no file.
    let mut ex = example_at(EXPORT_T);
    let api = PathApi::new(Reply::Usage);
    assert_eq!(
        ex.m.export_plan(&node, &api),
        ExportOutcome::Refused(vec![W2_X_01.to_owned(), USAGE_TEXT.to_owned()])
    );
    assert!(ex.m.exported_plan().is_none());
    // (2b) The path line itself under a code without the INVALID bit (exit-code review
    // M2): not the path call's result, so no plan; a refusal leads with its line, usage
    // with the usage text.
    for (code, lead) in [
        (1u8, format!("mr: {}", path_text())),
        (8, format!("mr: {}", path_text())),
        (64, USAGE_TEXT.to_owned()),
    ] {
        let mut ex = example_at(EXPORT_T);
        let api = PathApi::new(Reply::LineAs(code));
        assert_eq!(
            ex.m.export_plan(&node, &api),
            ExportOutcome::Refused(vec![W2_X_01.to_owned(), lead]),
            "code {code}"
        );
        assert!(ex.m.exported_plan().is_none(), "code {code}");
    }
    // (3) The folder cannot be written: W2-X-03 with the folder and the OS error, no file.
    let mut ex = example_at(EXPORT_T);
    let api = PathApi::new(Reply::Line);
    let missing = TempDir::new().path().join("not-there");
    ex.m.choose_sitting_folder(missing.clone());
    let os = std::fs::File::create_new(missing.join("x")).unwrap_err();
    let want = W2_X_03
        .replace("<folder>", &missing.display().to_string())
        .replace("<os error>", &os.to_string());
    assert_eq!(
        ex.m.export_plan(&node, &api),
        ExportOutcome::Refused(vec![want])
    );
    assert!(ex.m.exported_plan().is_none());
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let dir = TempDir::new();
        std::fs::set_permissions(&dir.0, std::fs::Permissions::from_mode(0o555)).unwrap();
        ex.m.choose_sitting_folder(dir.path());
        let ExportOutcome::Refused(lines) = ex.m.export_plan(&node, &api) else {
            panic!("a read-only folder is refused")
        };
        assert!(
            lines[0].contains("could not write the plan to"),
            "{lines:?}"
        );
        assert!(lines[0].contains("Permission denied"), "{lines:?}");
        assert_eq!(std::fs::read_dir(&dir.0).unwrap().count(), 0);
    }
    // (4) No folder chosen: the picker opens; cancelled, nothing is written.
    let mut ex = example_at(EXPORT_T);
    assert_eq!(
        ex.m.export_plan(&node, &PathApi::new(Reply::Line)),
        ExportOutcome::PickFolder
    );
    assert!(ex.m.exported_plan().is_none());
}

#[test]
fn w2p_sitting_section() {
    let ex = example();
    let sec = ex.m.sitting_section(&idle_node()).unwrap();
    assert_eq!(sec.body, W2_SI_01);
    let labels: Vec<(&str, bool)> = sec.buttons.iter().map(|b| (b.label, b.primary)).collect();
    assert_eq!(labels, [(BTN_FOLDER, false), (BTN_EXPORT, true)]);
}

#[test]
fn w2p_folder_kept() {
    let mut ex = example_at(EXPORT_T);
    let api = PathApi::new(Reply::Line);
    let (dir, _) = export_bytes(&mut ex, &idle_node(), &api);
    let other = TempDir::new();
    ex.m.choose_sitting_folder(other.path());
    assert_eq!(ex.m.sitting_folder(), Some(other.path().as_path()));
    assert_eq!(
        ex.m.exported_to(),
        Some(dir.path().as_path()),
        "the exported plan stays"
    );
}

#[test]
fn w2p_export_refusal_missing() {
    let mut ex = example_at(EXPORT_T);
    let (v, a) = (ex.vault, ex.a);
    for i in 0..14 {
        let d = person(&mut ex.m, &format!("D{i}"), &[Role::Cosigner]);
        add_path(&mut ex.m, v, &[a, d], PathKind::Multisig);
    }
    let seeds = ex.m.build_seeds();
    assert_eq!(seeds.len(), 17, "one more seed than there are letters");
    // Step 3's gate is off at 17 seeds, so refusal 1 comes first with the gate's reason
    // (refusal 2, a seed with no letter, is then unreachable by the model's public
    // calls; the crate's own unit test `export_refusal_missing_letter` covers it).
    let api = PathApi::new(Reply::Line);
    ex.m.choose_sitting_folder(TempDir::new().path());
    let ExportOutcome::Refused(lines) = ex.m.export_plan(&idle_node(), &api) else {
        panic!("17 seeds are refused")
    };
    assert_eq!(lines[0], W2_X_01);
    assert!(
        lines[1].starts_with("This Refugium needs 17 seeds"),
        "{lines:?}"
    );
    assert!(ex.m.exported_plan().is_none());
}

#[test]
fn w2p_unsynced_warning_scope() {
    let ex = example();
    assert_eq!(ex.m.sitting_section(&synced_node()).unwrap().warning, None);
    let idle = idle_node();
    let w = ex.m.sitting_section(&idle).unwrap().warning.unwrap();
    assert_eq!(w, W2_X_05.replace("<state>", idle.state().name()));
    for t in [W2_X_01, W2_X_05] {
        for word in t.split(|c: char| !c.is_alphanumeric()) {
            assert!(
                !["may", "maybe", "might", "could"].contains(&word.to_lowercase().as_str()),
                "`{word}` in {t}"
            );
        }
    }
}

// ---- spawn and command texts (phase A, step A4) ------------------------------

const W2_SI_04: &str =
    "Run this command in a terminal on this computer (x-terminal-emulator was not found):";
const W2_SI_05: &str = "mr-sitting runs on Linux only: on the mr-sitting-stick or a Linux computer. Copy the approval file there, run this command in its folder, and bring the result file it writes (refugium-result-<id>.json) back here:";

#[allow(dead_code)]
fn plan_id_of(p: &std::path::Path) -> String {
    let n = p.file_name().unwrap().to_str().unwrap();
    n.strip_prefix("refugium-plan-")
        .unwrap()
        .strip_suffix(".txt")
        .unwrap()
        .to_owned()
}

/// PORT w2_export_twice (the tail): a changed plan after approval is refused with
/// HELD_EXPORT; once the approval is set aside, the changed plan is held with a new plan-id.
#[test]
fn w2_export_twice() {
    let mut ex = example_at(EXPORT_T);
    let api = PathApi::new(Reply::Line);
    let node = idle_node();
    let dir = TempDir::new();
    ex.m.choose_sitting_folder(dir.path());
    let ExportOutcome::Written(_) = ex.m.export_plan(&node, &api) else {
        panic!("the first Export holds the plan")
    };
    let id1 = plan::parse(ex.m.exported_plan().unwrap()).unwrap().plan_id;
    ex.m.set_sibling_tick(true);
    let tip = Tip {
        blocks: 200_000,
        mediantime: 1_790_985_400,
    };
    ex.m.approve_offline_sitting(tip).unwrap();
    let bob = seed(ex.b, SeedKind::Cosigner);
    assert!(ex.m.set_seed_letter(bob, 'F'));
    let held = "This draft holds an offline approval, and its sitting may already have made backups, so a changed plan is not exported over it. Undo the change to use that approval again, or set the approval aside first.";
    assert_eq!(
        ex.m.export_plan(&node, &api),
        ExportOutcome::Refused(vec![held.to_owned()])
    );
    assert_eq!(
        plan::parse(ex.m.exported_plan().unwrap()).unwrap().plan_id,
        id1
    );
    ex.m.discard_offline_approval().unwrap();
    let ExportOutcome::Written(_) = ex.m.export_plan(&node, &api) else {
        panic!("a changed plan is held once the approval is set aside")
    };
    let id2 = plan::parse(ex.m.exported_plan().unwrap()).unwrap().plan_id;
    assert_ne!(id1, id2);
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
}

/// RW-2: approve the exported example at the fixed tip; the approval's id and its file name.
fn approve_exported(ex: &mut Ex) -> (String, PathBuf) {
    let tip = refugium_node::node::Tip {
        blocks: 200000,
        mediantime: NOW - 600,
    };
    let path = ex.m.approve_offline_sitting(tip).unwrap();
    let id = path
        .file_name()
        .unwrap()
        .to_str()
        .unwrap()
        .strip_prefix("refugium-approval-")
        .unwrap()
        .strip_suffix(".json")
        .unwrap()
        .to_owned();
    (id, path)
}

#[test]
fn w2_not_linux_text() {
    let found = Found {
        terminal: true,
        mr_sitting: true,
    };
    let mut ex = example_at(EXPORT_T);
    ex.m.set_platform(Platform::Other);
    let (_dir, _) = export_bytes(&mut ex, &idle_node(), &PathApi::new(Reply::Line));
    // RW-2: before the approval there is no command to show (it names the approval).
    assert!(ex.m.sitting_start_text(found).is_none());
    let (id, _) = approve_exported(&mut ex);
    let t =
        ex.m.sitting_start_text(found)
            .expect("not Linux shows the command");
    assert_eq!(t.lines, [W2_SI_05.replace("<id>", &id)]);
    assert_eq!(
        t.command,
        Some(format!(
            "mr-sitting sit --plan ./refugium-approval-{id}.json --hand-back ./refugium-handback-{id}.txt \
             --closing-in ./refugium-closing-in-{id}.txt --closing-out ./refugium-closing-out-{id}.txt"
        ))
    );
    // B1 (W1T §T19.3 item 2): every plan gets the closing pair; a plan with a `hot` block too.
    let mut ex = example_at(EXPORT_T);
    ex.m.set_platform(Platform::Other);
    assert!(ex.m.set_phone_wallet(true));
    let (_dir, _) = export_bytes(&mut ex, &idle_node(), &PathApi::new(Reply::Line));
    let (id, _) = approve_exported(&mut ex);
    let t =
        ex.m.sitting_start_text(found)
            .expect("not Linux shows the command");
    assert_eq!(t.lines, [W2_SI_05.replace("<id>", &id)]);
    assert_eq!(
        t.command,
        Some(format!(
            "mr-sitting sit --plan ./refugium-approval-{id}.json --hand-back ./refugium-handback-{id}.txt \
             --closing-in ./refugium-closing-in-{id}.txt --closing-out ./refugium-closing-out-{id}.txt"
        ))
    );
}

#[test]
fn w2p_command_quote() {
    let mut ex = example_at(EXPORT_T);
    ex.m.set_platform(Platform::Linux);
    let base = TempDir::new();
    let folder = base.path().join("it's here");
    std::fs::create_dir_all(&folder).unwrap();
    ex.m.choose_sitting_folder(folder.clone());
    let ExportOutcome::Written(_) = ex.m.export_plan(&idle_node(), &PathApi::new(Reply::Line))
    else {
        panic!("exports")
    };
    let (id, plan_path) = approve_exported(&mut ex);
    let t =
        ex.m.sitting_start_text(Found {
            terminal: false,
            mr_sitting: true,
        })
        .expect("no terminal: the command to run");
    assert_eq!(t.lines, [W2_SI_04]);
    let q = |p: &std::path::Path| format!("'{}'", p.display().to_string().replace('\'', "'\\''"));
    let hb = folder.join(format!("refugium-handback-{id}.txt"));
    assert_eq!(
        t.command,
        Some(format!(
            "mr-sitting sit --plan {} --hand-back {} --closing-in {} --closing-out {}",
            q(&plan_path),
            q(&hb),
            q(&folder.join(format!("refugium-closing-in-{id}.txt"))),
            q(&folder.join(format!("refugium-closing-out-{id}.txt")))
        ))
    );
    assert!(
        t.command.unwrap().contains("it'\\''s here"),
        "the quote is escaped"
    );
    // Both found on Linux: nothing to show, the caller spawns.
    assert_eq!(
        ex.m.sitting_start_text(Found {
            terminal: true,
            mr_sitting: true
        }),
        None
    );
}

// ---- reading the hand-back (phase A, step A5) --------------------------------

#[allow(dead_code)]
const W2_HB_01: &str = "The hand-back <path> could not be read (<os error>). If the sitting has not finished, finish it first.";
#[allow(dead_code)]
const W2_HB_02: &str =
    "The hand-back <path> is not a hand-back mr-sitting wrote: line <n>: <reason>.";
#[allow(dead_code)]
const W2_HB_03: &str = "The hand-back <path> is not for the plan exported last: its <plan-id, plan-sha256 or network> differs.";
#[allow(dead_code)]
const W2_HB_04: &str = "The hand-back <path> does not answer the plan exported last: <what differs>. Export the plan again and run a new sitting.";
const W2_HB_05: &str = "Public keys received from the sitting.";
const W2_HB_W1: &str = "The sitting ran on a computer with a network (the hand-back says so). On signet this is allowed; for real funds, make seeds only on the mr-sitting-stick or an offline computer.";
const W2_K_01: &str = "Filled in from the sitting's hand-back.";
const W2_S_07: &str = "Letter: <L>, read from the seed in the sitting.";

const HANDBACK_FIXTURE: &str = include_str!("fixtures/w2/handback-example.txt");

fn sha_hex(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// A hand-back answering `plan_bytes`: the fixture's records by seat, brought keys given
/// the letters in `brought` (by person).
fn handback_for(plan_bytes: &[u8], brought: &[(&str, char)], networked: bool) -> String {
    let p = plan::parse(plan_bytes).unwrap();
    let fx = handback::parse(HANDBACK_FIXTURE.as_bytes()).unwrap();
    // Derive additional test seats at their actual paths from a fixed test seed.
    let rec = |seat: u32, path: &str| {
        let mut r = fx
            .keys
            .iter()
            .flat_map(|k| k.records.iter())
            .find(|r| r.seat == seat)
            .cloned()
            .unwrap_or_else(|| {
                let seed = mr_codec::seeds::Seed::from_entropy(
                    mr_codec::seeds::SeedLanguage::English,
                    &[0x45; 32],
                    "",
                )
                .unwrap();
                handback::Record {
                    seat,
                    fingerprint: seed.master_fingerprint().to_string(),
                    path: path.trim_start_matches("m/").to_owned(),
                    xpub: seed
                        .xpub_at(&path.parse().unwrap(), mr_codec::api::Network::Signet)
                        .unwrap()
                        .to_string(),
                }
            });
        r.seat = seat;
        r.path = path.trim_start_matches("m/").to_owned();
        r
    };
    let keys: Vec<handback::Key> = p
        .keys
        .iter()
        .enumerate()
        .map(|(index, k)| {
            let letter = k
                .letter
                .or_else(|| {
                    brought
                        .iter()
                        .filter(|(who, _)| *who == k.person)
                        .nth(
                            p.keys[..index]
                                .iter()
                                .filter(|prev| prev.person == k.person && prev.letter.is_none())
                                .count(),
                        )
                        .map(|(_, l)| *l)
                })
                .unwrap();
            let records: Vec<handback::Record> =
                k.seats.iter().map(|s| rec(s.seat, &s.path)).collect();
            handback::Key {
                letter,
                person: k.person.clone(),
                role: k.role.clone(),
                fingerprint: records[0].fingerprint.clone(),
                records,
                verified: true,
            }
        })
        .collect();
    let roots = p
        .roots
        .iter()
        .map(|r| handback::Root {
            number: r.number,
            letters: r.letters.clone(),
            children: r
                .letters
                .iter()
                .map(|l| handback::Child {
                    letter: *l,
                    index: 274_000 + u32::from(*l),
                    fingerprint: keys
                        .iter()
                        .find(|k| k.letter == *l)
                        .unwrap()
                        .fingerprint
                        .clone(),
                })
                .collect(),
            verified: true,
        })
        .collect();
    let h = handback::HandBack {
        network: "signet".to_owned(),
        plan_id: p.plan_id.clone(),
        plan_sha256: sha_hex(plan_bytes),
        made_by_version: "0.1.0".to_owned(),
        made_by_commit: "00000000".to_owned(),
        networked,
        roots,
        keys,
        hot: None,
        practice: false,
    };
    String::from_utf8(handback::write(&h)).unwrap()
}

/// Export the example to a fresh folder and approve it (RW-2: the sitting starts from the
/// approval); the folder, the plan bytes and the path where the sitting's result file lands.
fn exported(ex: &mut Ex) -> (TempDir, Vec<u8>, PathBuf) {
    let (dir, bytes) = export_bytes(ex, &idle_node(), &PathApi::new(Reply::Line));
    ex.m.set_sibling_tick(true);
    let tip = Tip {
        blocks: 200_000,
        mediantime: 1_790_985_400,
    };
    ex.m.approve_offline_sitting(tip).unwrap();
    let hb = ex.m.offline_return_path().unwrap();
    (dir, bytes, hb)
}

/// Write the sitting's result file for hand-back `text` at `path` (RW-2, architect-rw2-groupb
/// Q3): the v2 result of the approval when the finalizer takes `text`; for a text the finalizer
/// refuses, the v2 result of the plan's good hand-back with `core.handback` set to `text`.
fn result_for(ex: &Ex, text: &str) -> serde_json::Value {
    let a = ex.m.retained_offline_approval().unwrap().clone();
    if CreateModel::offline_request(&a, Some(text)).is_ok() {
        v2_result(&a, text)
    } else {
        // The finalizer refuses `text`: a v2 file of this approval whose `core.handback` is
        // `text`; the import re-makes the core from it and refuses before any receipt check.
        use sha2::Digest;
        let approval = format!("{:x}", sha2::Sha256::digest(a.to_string().as_bytes()));
        serde_json::json!({"core":{"approval":approval,"handback":text},
            "format":"refugium-offline-result-2","receipt":{}})
    }
}

/// Read the sitting's result as the holder does: the compare of the result check (spec 3.3.1)
/// is pressed when it is asked, then the read runs again.
fn read_hb(ex: &mut Ex, from: Option<&std::path::Path>) -> ReadOutcome {
    match ex.m.read_handback(from) {
        ReadOutcome::Refused(t) if t == RESULT_CHECK_ASK => {
            ex.m.confirm_offline_result_check();
            ex.m.read_handback(from)
        }
        other => other,
    }
}

fn put_hb(ex: &Ex, path: &std::path::Path, text: &str) {
    std::fs::write(path, result_for(ex, text).to_string()).unwrap();
}

fn after_eq(record: &str) -> &str {
    record.split_once('=').unwrap().1
}

fn assert_nothing_kept(m: &CreateModel) {
    assert!(m.handback_notice().is_empty());
    assert!(m.handback_bytes().is_none());
    for j in 0..3 {
        assert_eq!(m.key_field(j).record(), None, "seat {j}");
    }
}

#[test]
fn w2_handback_reads() {
    let mut ex = example_at(EXPORT_T);
    let (_dir, _bytes, hb) = exported(&mut ex);
    put_hb(&ex, &hb, HANDBACK_FIXTURE);
    assert_eq!(read_hb(&mut ex, None), ReadOutcome::Read);
    assert_eq!(ex.m.handback_notice(), [W2_HB_05]);
    let fx = handback::parse(HANDBACK_FIXTURE.as_bytes()).unwrap();
    let blocks = ex.m.seat_blocks(&idle_node());
    for k in &fx.keys {
        for r in &k.records {
            let j = r.seat as usize;
            let line = HANDBACK_FIXTURE
                .lines()
                .find_map(|l| {
                    l.strip_prefix("record ")
                        .filter(|x| x.starts_with(&format!("@{j}=")))
                })
                .unwrap();
            assert_eq!(ex.m.key_field(j).text(), after_eq(line), "seat {j}");
            assert_eq!(ex.m.key_field(j).record().as_deref(), Some(line));
            assert!(blocks[j].key_readonly, "seat {j} is read-only");
            assert_eq!(blocks[j].key_hint, Some(W2_K_01));
        }
    }
}

#[test]
fn w2_handback_refusals() {
    let mut ex = example_at(EXPORT_T);
    let (_dir, _bytes, hb) = exported(&mut ex);
    // RW-2 (architect-rw2-groupb Q3): W2_HB_01..04 do not survive on the v2 route; their
    // checks do, with the texts mapped there (read error alone, parser message, "The public
    // keys belong to a different sitting.", the `answers` fragment alone).
    // (1) A missing file.
    let os = std::fs::read(&hb).unwrap_err().to_string();
    assert_eq!(read_hb(&mut ex, None), ReadOutcome::Refused(os));
    assert_nothing_kept(&ex.m);
    // (2) A line `bogus x`.
    let bad = HANDBACK_FIXTURE.replacen("networked no\n", "networked no\nbogus x\n", 1);
    let e = handback::parse(bad.as_bytes()).unwrap_err();
    put_hb(&ex, &hb, &bad);
    assert_eq!(read_hb(&mut ex, None), ReadOutcome::Refused(e.to_string()));
    assert_nothing_kept(&ex.m);
    // (3) plan-sha256 changed.
    let sha = sha_hex(PLAN_FIXTURE.as_bytes());
    let bad = HANDBACK_FIXTURE.replacen(&sha, &format!("0{}", &sha[1..]), 1);
    put_hb(&ex, &hb, &bad);
    assert_eq!(
        read_hb(&mut ex, None),
        ReadOutcome::Refused("The public keys belong to a different sitting.".into())
    );
    assert_nothing_kept(&ex.m);
    // (4) Key C's role is `heir`.
    let bad = HANDBACK_FIXTURE.replacen("role cosigner", "role heir", 1);
    put_hb(&ex, &hb, &bad);
    assert_eq!(
        read_hb(&mut ex, None),
        ReadOutcome::Refused("key C's role differs".into())
    );
    assert_nothing_kept(&ex.m);
}

#[test]
fn w2_brought_letter_read() {
    let mut ex = example_at(EXPORT_T);
    let (bob, carol) = (seed(ex.b, SeedKind::Cosigner), seed(ex.c, SeedKind::Heir));
    assert!(ex.m.set_seed_make(carol, Make::Existing));
    assert!(
        ex.m.set_brought_letter(carol, Some('M')),
        "Carol answered M"
    );
    assert!(
        ex.m.brought_letter(carol).is_some(),
        "asked before the read"
    );
    let (_dir, bytes, hb) = exported(&mut ex);
    put_hb(&ex, &hb, &handback_for(&bytes, &[("heir1", 'K')], false));
    assert_eq!(read_hb(&mut ex, None), ReadOutcome::Read);
    assert_eq!(
        ex.m.seed_letter_text(carol).as_deref(),
        Some(W2_S_07.replace("<L>", "K").as_str())
    );
    assert_eq!(
        ex.m.brought_letter(carol),
        None,
        "the question is gone after the read"
    );
    assert_eq!(ex.m.seed_letter(carol), Some('K'));
    assert!(!ex.m.seed_pills_shown(carol), "the pills stay hidden");
    assert!(
        ex.m.seed_letter_refusal(bob, 'K').is_some(),
        "Bob's pill for K is disabled"
    );
    let tip = refugium_node::node::Tip {
        blocks: 1,
        mediantime: 2,
    };
    let r = ex.m.path_request(tip);
    assert_eq!(r.seat_map.as_deref(), Some("B,C,K"));
    assert!(r.role.contains(&"heir1=heir:K".to_owned()), "{:?}", r.role);
    // It stays gone while the hand-back is kept, stale or not (§W2-7).
    assert!(ex.m.set_seed_letter(bob, 'E'));
    assert_eq!(
        ex.m.brought_letter(carol),
        None,
        "gone while the hand-back is kept"
    );
}

#[test]
fn w2_networked_warns() {
    for networked in [false, true] {
        let mut ex = example_at(EXPORT_T);
        let (_dir, bytes, hb) = exported(&mut ex);
        put_hb(&ex, &hb, &handback_for(&bytes, &[], networked));
        assert_eq!(read_hb(&mut ex, None), ReadOutcome::Read);
        let want: Vec<&str> = if networked {
            vec![W2_HB_05, W2_HB_W1]
        } else {
            vec![W2_HB_05]
        };
        assert_eq!(ex.m.handback_notice(), want, "networked {networked}");
    }
}

#[test]
fn w2p_handback_not_automatic() {
    let mut ex = example_at(EXPORT_T);
    let (dir, _bytes, hb) = exported(&mut ex);
    put_hb(&ex, &hb, HANDBACK_FIXTURE);
    // Export again (nothing changed: nothing written): the file is not read.
    assert!(matches!(
        ex.m.export_plan(&idle_node(), &PathApi::new(Reply::Line)),
        ExportOutcome::Unchanged(_)
    ));
    assert_nothing_kept(&ex.m);
    // RW-2: no `refugium-handback-<id>.txt` is written beside the plan (SPEC :51 D18).
    let _ = &dir;
    assert_eq!(
        read_hb(&mut ex, None),
        ReadOutcome::Read,
        "only the button reads it"
    );
}

#[test]
fn w2p_read_other_file() {
    let mut ex = example_at(EXPORT_T);
    let (_dir, _bytes, hb) = exported(&mut ex);
    assert!(!hb.exists(), "the default path holds nothing");
    let other = TempDir::new()
        .path()
        .join("brought-from-another-machine.txt");
    std::fs::create_dir_all(other.parent().unwrap()).unwrap();
    put_hb(&ex, &other, HANDBACK_FIXTURE);
    assert_eq!(read_hb(&mut ex, Some(&other)), ReadOutcome::Read);
    assert_eq!(ex.m.handback_bytes(), Some(HANDBACK_FIXTURE.as_bytes()));
}

// ---- Mint's gate and request, the stale rule (phase A, step A6) ----------------

const MINT_TIP: Tip = Tip {
    blocks: 100,
    mediantime: 1_790_985_000,
};
const W2_M_01: &str =
    "Mint waits for the sitting: start it at step 4, then read its hand-back at step 5.";
const W2_HB_06: &str = "The plan changed after it was exported, so the hand-back no longer fits it. Export the plan again and run a new sitting.";

/// S4's wait line.
fn mint_wait(state: &str) -> String {
    format!("Mint waits for a key record for every seat and a synced node (Node: {state}).")
}

/// A node a Connect gave Synced, with its script (for a Mint's tip read).
fn synced_pair() -> (Node, ScriptedCore) {
    let info = serde_json::json!({
        "chain": "signet", "blocks": 100, "headers": 100, "time": NOW,
        "mediantime": 1_790_985_000u64, "initialblockdownload": false,
        "pruned": false, "signet_challenge": "512103ad",
    });
    let sc = ScriptedCore::new().synced_but(NOW, Method::GetBlockchainInfo, info.clone());
    let mut node = idle_node();
    node.connect_with(&sc.factory(), &FixedClock(NOW), &cookie)
        .unwrap();
    sc.reply(Method::GetBlockchainInfo, info);
    assert_eq!(node.state(), &NodeState::Synced);
    (node, sc)
}

/// Runs `f` on a thread with `STACK_BYTES` of stack.
fn big<T: Send>(f: impl FnOnce() -> T + Send) -> T {
    std::thread::scope(|s| {
        std::thread::Builder::new()
            .stack_size(mr_codec::par::STACK_BYTES)
            .spawn_scoped(s, f)
            .unwrap()
            .join()
            .unwrap()
    })
}

/// The other-cards tick and every first-word check ticked: Mint's other reasons off.
fn mint_ready(m: &mut CreateModel) {
    m.set_sibling_tick(true);
}

/// What one Mint's request held, with the `root_record` file's bytes read during the call.
#[derive(Clone, Debug, Default)]
struct Seen {
    keys: Vec<String>,
    seat_map: Option<String>,
    root_record: Option<PathBuf>,
    root_bytes: Option<Vec<u8>>,
    root_first_card: bool,
    accept_grown_cosigner: bool,
    role: Vec<String>,
    hot_child: Option<String>,
    hot_record: Vec<String>,
    hot_key: Vec<String>,
    hot_parent_passphrase: Option<String>,
    hot_parent_fp: Option<String>,
    first_hot_child: Vec<String>,
}

#[derive(Default)]
struct ReqApi {
    seen: Mutex<Vec<Seen>>,
}

impl ReqApi {
    fn seen(&self) -> Vec<Seen> {
        self.seen.lock().unwrap().clone()
    }
}

impl CreateApi for ReqApi {
    fn create(
        &self,
        req: CreateRequest,
        _network: MrNetwork,
        _io: &mut dyn Io,
    ) -> Outcome<Option<MintedCard>> {
        self.seen.lock().unwrap().push(Seen {
            keys: req.keys.keys.clone(),
            seat_map: req.seat_map.clone(),
            root_bytes: req.root_record.as_ref().and_then(|p| std::fs::read(p).ok()),
            root_record: req.root_record.clone(),
            root_first_card: req.root_first_card,
            accept_grown_cosigner: req.accept_grown_cosigner,
            role: req.role.clone(),
            hot_child: req.hot_child.clone(),
            hot_record: req.hot_record.clone(),
            hot_key: req.hot_key.clone(),
            hot_parent_passphrase: req.hot_parent_passphrase.clone(),
            hot_parent_fp: req.hot_parent_fp.clone(),
            first_hot_child: req.first_hot_child.clone(),
        });
        Outcome {
            report: Report::default(),
            result: Ok((0, None)),
        }
    }
}

/// The fixture's `record @j=...` lines, the three key records.
fn fixture_records() -> Vec<String> {
    HANDBACK_FIXTURE
        .lines()
        .filter_map(|l| l.strip_prefix("record "))
        .map(str::to_owned)
        .collect()
}

/// Export, write and read the fixture hand-back.
fn read_example(ex: &mut Ex) -> (TempDir, PathBuf) {
    let (dir, _bytes, hb) = exported(ex);
    put_hb(ex, &hb, HANDBACK_FIXTURE);
    assert_eq!(read_hb(ex, None), ReadOutcome::Read);
    (dir, hb)
}

#[test]
fn w2_stale_on_change() {
    let api = PathApi::new(Reply::Line);
    // (a) A rename keeps the plan's bytes: the window, then the kept hand-back.
    let mut ex = example_at(EXPORT_T);
    let (_dir, _hb) = read_example(&mut ex);
    let idle = idle_node();
    for j in 0..3 {
        assert!(ex.m.key_field(j).record().is_some(), "read: seat {j}");
    }
    mint_ready(&mut ex.m);
    ex.m.set_person_name(ex.a, "Alicia");
    for j in 0..3 {
        assert_eq!(ex.m.key_field(j).record(), None, "window: seat {j}");
    }
    assert_eq!(
        ex.m.mint_gate(&idle).reason,
        Some(mint_wait(idle.state().name())),
        "the window: S4's wait line"
    );
    assert_ne!(ex.m.cleared_notice().as_deref(), Some(W2_HB_06));
    assert!(!ex.m.handback_notice().iter().any(|l| l == W2_HB_06));
    assert_eq!(ex.m.sitting_section(&idle).unwrap().stale, None);
    let call = ex.m.anchor_call_due().expect("the anchor call is due");
    let done = big(|| refugium_view::create::run_path_call(call, &api));
    ex.m.finish_anchor_call(done);
    assert_eq!(ex.m.anchor_call_due().map(|_| ()), None, "none is due now");
    let want = fixture_records();
    assert_eq!(want.len(), 3);
    for (j, w) in want.iter().enumerate() {
        assert_eq!(ex.m.key_field(j).record().as_deref(), Some(w.as_str()));
    }
    assert_eq!(ex.m.sitting_section(&idle).unwrap().stale, None);
    assert!(!ex.m.handback_notice().iter().any(|l| l == W2_HB_06));
    let (node, _sc) = synced_pair();
    assert!(ex.m.mint_gate(&node).enabled, "Mint is enabled again");
    // (b) Bob's letter changes the plan: stale at once, no window.
    let mut ex = example_at(EXPORT_T);
    let (_dir, _hb) = read_example(&mut ex);
    let bob = seed(ex.b, SeedKind::Cosigner);
    assert!(ex.m.set_seed_letter(bob, 'E'));
    for j in 0..3 {
        assert_eq!(ex.m.key_field(j).record(), None, "stale: seat {j}");
    }
    assert_eq!(ex.m.cleared_notice().as_deref(), Some(W2_HB_06));
    assert_eq!(ex.m.sitting_section(&idle).unwrap().stale, Some(W2_HB_06));
    assert_eq!(ex.m.handback_bytes(), None);
    assert_eq!(ex.m.mint_gate(&idle).reason.as_deref(), Some(W2_M_01));
    assert_eq!(ex.m.anchor_call_due().map(|_| ()), None, "a result is kept");
}

#[test]
fn w2_mint_request() {
    let mut ex = example_at(EXPORT_T);
    let (_dir, _hb) = read_example(&mut ex);
    let (mut node, sc) = synced_pair();
    mint_ready(&mut ex.m);
    let api = ReqApi::default();
    let mut core = sc.clone();
    big(|| ex.m.mint(&mut node, &mut core, &FixedClock(NOW), &api)).unwrap();
    let seen = api.seen();
    assert_eq!(seen.len(), 1, "one create call");
    let s = &seen[0];
    assert_eq!(s.keys, fixture_records());
    assert_eq!(s.seat_map.as_deref(), Some("B,C,D"));
    let path = s.root_record.as_ref().expect("a root_record file");
    assert_eq!(s.root_bytes.as_deref(), Some(HANDBACK_FIXTURE.as_bytes()));
    assert!(s.root_first_card);
    assert!(!s.accept_grown_cosigner);
    assert!(!path.exists(), "the file is gone after the call");
}

#[test]
fn w2p_mint_gate_reason() {
    let mut ex = example_at(EXPORT_T);
    // Today's reason is S4's wait line; W2-M-01 comes before it.
    let idle = idle_node();
    assert_eq!(ex.m.mint_gate(&idle).reason.as_deref(), Some(W2_M_01));
    // Before the other reasons too: the other-cards tick unticked.
    ex.m.set_sibling_tick(false);
    assert_eq!(ex.m.mint_gate(&idle).reason.as_deref(), Some(W2_M_01));
    // Exported, no hand-back read, a Synced node and the ticks.
    let (node, _sc) = synced_pair();
    mint_ready(&mut ex.m);
    let _ = exported(&mut ex);
    assert_eq!(ex.m.mint_gate(&node).reason.as_deref(), Some(W2_M_01));
}

/// PORT w2p_mint_temp_write_failure: the import (which now makes the card) under a temporary
/// folder that cannot be written: refused with the kept re-make text, no card. Its own process.
#[test]
fn w2p_mint_temp_write_failure() {
    const TEXT: &str = "Refugium Wallet could not write its working file in this computer's temporary folder, so mr was not asked and nothing was minted. Free some space there, or make it writable, then try again.";
    let mut ex = example_at(EXPORT_T);
    let (_dir, _bytes, hb) = exported(&mut ex);
    put_hb(&ex, &hb, HANDBACK_FIXTURE);
    // SAFETY: nextest runs each test in its own process, and nothing else runs here.
    unsafe {
        std::env::set_var("TMPDIR", "/nonexistent/w2-unwritable-tmp");
        std::env::set_var("TMP", "/nonexistent/w2-unwritable-tmp");
        std::env::set_var("TEMP", "/nonexistent/w2-unwritable-tmp");
    }
    assert_eq!(
        read_hb(&mut ex, None),
        ReadOutcome::Refused(TEXT.to_owned())
    );
    assert!(ex.m.minted().is_none());
}

// ---- plates not checked in the sitting (phase A, step A7) -------------------------

use refugium_view::create::sitting::Plate;

const W2_V_01: &str = "Plate <TITLE> was not checked in the sitting (<the keys it covers>). Check it before you rely on it: check it here, type the verify code mr-sitting verify printed, or type that its holder checked it at their kit.";
const W2_V_02: &str = "Plate <TITLE>: checked (verify code).";
const W2_V_03: &str = "That is not plate <TITLE>'s verify code. The code is printed by mr-sitting verify when the plate matches.";
const W2_V_04: &str = "Type exactly: <holder> checked plate <TITLE> at their kit and it matched";
const W2_V_04_HINT: &str =
    "Only for a check that passed: a plate that failed its check stays unchecked.";
const W2_V_05: &str = "Plate <TITLE>: checked by its holder's word.";
const W2_V_06: &str = "That is not the sentence above. Type it exactly.";

fn title_fill(t: &str, title: &str) -> String {
    t.replace("<TITLE>", title)
}

/// The fixture hand-back with `f` applied, written again.
fn handback_with(f: impl Fn(&mut handback::HandBack)) -> String {
    let mut h = handback::parse(HANDBACK_FIXTURE.as_bytes()).unwrap();
    f(&mut h);
    String::from_utf8(handback::write(&h)).unwrap()
}

/// Export the example, read a hand-back with the plates `root_no` and `c_no` unchecked.
fn read_unverified(root_no: bool, c_no: bool) -> (Ex, TempDir) {
    let mut ex = example_at(EXPORT_T);
    let (dir, _b, hb) = exported(&mut ex);
    let text = handback_with(|h| {
        h.roots[0].verified = !root_no;
        h.keys[1].verified = !c_no;
    });
    put_hb(&ex, &hb, &text);
    assert_eq!(read_hb(&mut ex, None), ReadOutcome::Read);
    (ex, dir)
}

fn root_w() -> String {
    title_fill(W2_V_01, "ROOT 1: OFFLINE COMPUTER ONLY")
        .replace("<the keys it covers>", "root 1, key B, key D")
}

fn c_w() -> String {
    title_fill(W2_V_01, "SEED C").replace("<the keys it covers>", "key C")
}

#[test]
fn w2_verified_no_warning() {
    let (mut ex, _dir) = read_unverified(true, false);
    let w = ex.m.plate_warnings();
    assert_eq!(w.len(), 1, "one warning for the root and its grown keys");
    assert_eq!(w[0].plate, Plate::Root);
    assert_eq!(w[0].text, root_w());
    // Not blocking: Mint is enabled.
    let (node, _sc) = synced_pair();
    mint_ready(&mut ex.m);
    assert!(ex.m.mint_gate(&node).enabled);
    // A key's plate beside it: one warning each, the root's first.
    let (ex, _dir) = read_unverified(true, true);
    let w = ex.m.plate_warnings();
    assert_eq!(
        w.iter().map(|x| x.text.clone()).collect::<Vec<_>>(),
        [root_w(), c_w()]
    );
    assert_eq!(w[1].plate, Plate::Key('C'));
    // B4: the hot hand-back (child letter L), its `hot` block `verified no`: the HOT SEED L plate.
    let mut ex = example_at(EXPORT_T);
    assert!(ex.m.set_phone_wallet(true));
    let mut hot = hot_block('B', 24, 5, "L");
    hot.verified = Some(false);
    let (_dir, _bytes) = hot_read(&mut ex, &[], Some(hot));
    let w = ex.m.plate_warnings();
    assert_eq!(w.len(), 1);
    assert_eq!(w[0].plate, Plate::Hot);
    assert_eq!(
        w[0].text,
        "Plate HOT SEED L was not checked in the sitting (the phone wallet seed). Check it before you rely on it: check it here, type the verify code mr-sitting verify printed, or type that its holder checked it at their kit."
    );
    assert!(!w[0].text.contains("HOT SEED B"));
    // The code of block `hot` with the first hot key's fingerprint; the holder's sentence.
    let sha = sha_hex(ex.m.exported_plan().unwrap());
    let code = verify_code(&sha, "hot", "7fc514ac");
    assert!(ex.m.type_verify_code(Plate::Hot, &code).accepted);
    assert_eq!(ex.m.plate_states().get("hot").copied(), Some("code"));
    assert!(ex.m.plate_warnings().is_empty());
    assert_eq!(
        ex.m.holder_prompt(Plate::Hot).unwrap().text,
        "Type exactly: Alice checked plate HOT SEED L at their kit and it matched"
    );
    let v = ex.m.verify_command(Plate::Hot).unwrap();
    assert_eq!(&v.args()[v.args().len() - 1..], ["--hot"]);
    assert!(!v.args().iter().any(|a| a.starts_with("--closing")));
}

#[test]
fn w2p_verified_yes_silent() {
    let mut ex = example_at(EXPORT_T);
    assert!(ex.m.plate_warnings().is_empty(), "no hand-back");
    let _ = read_example(&mut ex);
    assert!(ex.m.plate_warnings().is_empty(), "every block verified yes");
    assert!(ex.m.plate_states().is_empty());
}

#[test]
fn w2_verify_code() {
    let (mut ex, _dir) = read_unverified(true, true);
    let sha = sha_hex(ex.m.exported_plan().unwrap());
    let code = verify_code(&sha, "root 1", "9a6a2580,0586b1ce");
    assert_eq!(code.len(), 9);
    let typed = code.replace('-', "").to_lowercase();
    let r = ex.m.type_verify_code(Plate::Root, &typed);
    assert!(r.accepted);
    assert_eq!(r.text, title_fill(W2_V_02, "ROOT 1: OFFLINE COMPUTER ONLY"));
    let w: Vec<String> = ex.m.plate_warnings().into_iter().map(|x| x.text).collect();
    assert_eq!(w, [c_w()], "the root's warning is gone");
    assert_eq!(
        ex.m.plate_states().get("root 1").copied(),
        Some("code"),
        "the draft's state"
    );
    // A wrong code: W2-V-03, the warning stays, the state stays absent.
    let r = ex.m.type_verify_code(Plate::Key('C'), "ZZZZ-ZZZZ");
    assert!(!r.accepted);
    assert_eq!(r.text, title_fill(W2_V_03, "SEED C"));
    assert_eq!(ex.m.plate_warnings().len(), 1);
    assert_eq!(ex.m.plate_states().get("key C"), None);
    // The right code with the hyphen, in upper case, also passes.
    let c_code = verify_code(&sha, "key C", "8c7e2500");
    assert!(ex.m.type_verify_code(Plate::Key('C'), &c_code).accepted);
    assert!(ex.m.plate_warnings().is_empty());
    // A change, a new export and a new hand-back with root 1 `verified no`: the states go.
    let bob = seed(ex.b, SeedKind::Cosigner);
    assert!(ex.m.set_seed_letter(bob, 'E'));
    let dir2 = TempDir::new();
    ex.m.choose_sitting_folder(dir2.path());
    let ExportOutcome::Written(_) = ex.m.export_plan(&idle_node(), &PathApi::new(Reply::Line))
    else {
        panic!("a changed plan is written")
    };
    let plan2 = ex.m.exported_plan().unwrap().to_vec();
    ex.m.set_sibling_tick(true);
    ex.m.approve_offline_sitting(Tip {
        blocks: 200_000,
        mediantime: 1_790_985_400,
    })
    .unwrap();
    let text = handback_for(&plan2, &[], false);
    let text = {
        let mut h = handback::parse(text.as_bytes()).unwrap();
        h.roots[0].verified = false;
        String::from_utf8(handback::write(&h)).unwrap()
    };
    put_hb(&ex, &ex.m.offline_return_path().unwrap(), &text);
    assert_eq!(read_hb(&mut ex, None), ReadOutcome::Read);
    assert!(ex.m.plate_states().is_empty(), "plates is empty");
    let w = ex.m.plate_warnings();
    assert_eq!(w.len(), 1);
    assert_eq!(w[0].plate, Plate::Root);
}

#[test]
fn w2_holder_word() {
    let (mut ex, _dir) = read_unverified(false, true);
    let p = ex.m.holder_prompt(Plate::Key('C')).expect("the prompt");
    assert_eq!(
        p.text,
        title_fill(W2_V_04, "SEED C").replace("<holder>", "Bob")
    );
    assert_eq!(p.hint, W2_V_04_HINT);
    let sentence = "Bob checked plate SEED C at their kit and it matched";
    assert!(p.text.ends_with(sentence));
    let typed = format!("  {}  ", sentence.to_uppercase().replace(' ', "   "));
    let r = ex.m.type_holder_word(Plate::Key('C'), &typed);
    assert!(r.accepted);
    assert_eq!(r.text, title_fill(W2_V_05, "SEED C"));
    assert!(ex.m.plate_warnings().is_empty());
    assert_eq!(
        ex.m.plate_states().get("key C").copied(),
        Some("word"),
        "distinct from code"
    );
    // A different sentence: W2-V-06 (a fresh model).
    let (mut ex, _dir) = read_unverified(false, true);
    let r = ex.m.type_holder_word(Plate::Key('C'), "it matched");
    assert!(!r.accepted);
    assert_eq!(r.text, W2_V_06);
    assert_eq!(ex.m.plate_warnings().len(), 1);
    assert!(ex.m.plate_states().is_empty());
}

// ---- the draft, schema 2, and the texts check (phase A, step A8) -------------------

use refugium_view::create::texts as tx;
use serde_json::{Value, json};

fn draft_json(m: &CreateModel) -> Value {
    serde_json::from_slice(&m.to_draft()).unwrap()
}

/// The anchor call's result, given to a model that has none (a loaded draft).
fn give_anchor(m: &mut CreateModel) {
    let api = PathApi::new(Reply::Line);
    let call = m.anchor_call_due().expect("the anchor call is due");
    let done = big(|| refugium_view::create::run_path_call(call, &api));
    m.finish_anchor_call(done);
}

/// PORT w2_draft_schema2 (the tail): the import moves to step 6; a draft-only reload keeps
/// every other field (the card comes back by the save's replay, not the draft).
#[test]
fn w2_draft_schema2() {
    let mut ex = example_at(EXPORT_T);
    let (_dir, plan_bytes, hb) = exported(&mut ex);
    put_hb(&ex, &hb, HANDBACK_FIXTURE);
    assert_eq!(read_hb(&mut ex, None), ReadOutcome::Read);
    let mut m2 = CreateModel::new();
    m2.set_now(EXPORT_T);
    assert!(m2.from_draft(&ex.m.to_draft()));
    assert_eq!(m2.handback_bytes(), Some(HANDBACK_FIXTURE.as_bytes()));
    assert_eq!(m2.exported_plan(), Some(plan_bytes.as_slice()));
    give_anchor(&mut m2);
    let mut a = draft_json(&ex.m);
    let mut b = draft_json(&m2);
    assert_eq!(a["step"], json!(6), "the import moves to the step after it");
    a.as_object_mut().unwrap().remove("step");
    b.as_object_mut().unwrap().remove("step");
    assert_eq!(b, a, "written back unchanged but for the step");
}

#[test]
fn w2p_draft_schema_above_2() {
    let ex = example_at(EXPORT_T);
    let mut v = draft_json(&ex.m);
    v["schema"] = json!(3);
    let mut m = CreateModel::new();
    let before = m.to_draft();
    assert!(!m.from_draft(v.to_string().as_bytes()));
    assert_eq!(m.to_draft(), before, "the model is unchanged");
}

/// §W2-17's cell of each id (the first backtick span of its row), by id.
fn spec_cells() -> Vec<(String, String)> {
    let spec =
        std::fs::read_to_string(workspace_root().join("design/SPEC_w2_mr_gui_sitting.md")).unwrap();
    spec.lines()
        .filter_map(|l| {
            let rest = l.strip_prefix("| W2-")?;
            let (id, rest) = rest.split_once(" | ")?;
            let (_role, cell) = rest.split_once(" | ")?;
            let cell = cell.strip_prefix('`')?;
            let end = cell.find("` |").or_else(|| cell.find("` ("))?;
            Some((format!("W2-{id}"), cell[..end].to_owned()))
        })
        .collect()
}

#[test]
fn w2_texts_unique() {
    let cells = spec_cells();
    // B4: every id of §W2-17 (W2-S-08 to W2-S-16 are A9a's, plan EXTEND A9a; W2-H-*, W2-C-*
    // and W2-W-* are phase B's).
    let phase_a: Vec<&(String, String)> = cells.iter().collect();
    assert_eq!(phase_a.len(), 81, "the ids of §W2-17");
    let mut ids: Vec<&str> = phase_a.iter().map(|(i, _)| i.as_str()).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), 81, "every id once in the spec");
    let ours: Vec<(&str, String)> = vec![
        ("W2-P-02", tx::W2_P_02.into()),
        ("W2-S-01", tx::W2_S_01.into()),
        ("W2-S-02", tx::W2_S_02.into()),
        ("W2-S-03", tx::W2_S_03.into()),
        ("W2-S-04", tx::w2_s_04("<row title>")),
        ("W2-S-05", tx::W2_S_05.into()),
        ("W2-S-06", tx::W2_S_06.into()),
        ("W2-S-07", tx::W2_S_07.into()),
        ("W2-S-08", tx::W2_S_08.into()),
        ("W2-S-09", tx::W2_S_09.into()),
        ("W2-S-11", tx::W2_S_11.into()),
        ("W2-S-12", tx::w2_s_12("<list>")),
        ("W2-R-01", tx::w2_r_01("<Creator's row title>", "<letters>")),
        ("W2-R-02", tx::W2_R_02.into()),
        ("W2-PC-01", tx::w2_pc_01("<n>", "<parts>")),
        ("W2-PC-02", tx::w2_pc_02(true)),
        ("W2-X-01", tx::W2_X_01.into()),
        ("W2-X-02", tx::W2_X_02.into()),
        ("W2-X-03", tx::W2_X_03.into()),
        ("W2-X-04", tx::W2_X_04.into()),
        ("W2-X-05", tx::W2_X_05.into()),
        // RW-2: W2-SI-01 is replaced by backup spec 3.1 SH-5 (row rv_sitting_page_texts_new_w2_si).
        // RW-2: W2-SI-02 is replaced by backup spec 3.1 SH-5 (row rv_sitting_page_texts_new_w2_si).
        ("W2-SI-03", tx::W2_SI_03.into()),
        ("W2-SI-04", tx::W2_SI_04.into()),
        // RW-2: W2-SI-05 is replaced by backup spec 3.1 SH-5 (row rv_sitting_page_texts_new_w2_si).
        ("W2-SI-06", tx::W2_SI_06.into()),
        // RW-2: W2-SI-08 is replaced by backup spec 3.1 SH-5 (row rv_sitting_page_texts_new_w2_si).
        ("W2-HB-01", tx::W2_HB_01.into()),
        ("W2-HB-02", tx::W2_HB_02.into()),
        ("W2-HB-03", tx::W2_HB_03.into()),
        ("W2-HB-04", tx::W2_HB_04.into()),
        ("W2-HB-05", tx::W2_HB_05.into()),
        ("W2-HB-06", tx::W2_HB_06.into()),
        ("W2-HB-W1", tx::W2_HB_W1.into()),
        ("W2-K-01", tx::W2_K_01.into()),
        ("W2-K-02", tx::W2_K_02.into()),
        ("W2-M-01", tx::W2_M_01.into()),
        ("W2-M-02", tx::W2_M_02.into()),
        ("W2-V-01", tx::W2_V_01.into()),
        ("W2-V-02", tx::W2_V_02.into()),
        ("W2-V-03", tx::W2_V_03.into()),
        ("W2-V-04", tx::W2_V_04.into()),
        ("W2-V-05", tx::W2_V_05.into()),
        ("W2-V-06", tx::W2_V_06.into()),
        ("W2-V-07", tx::W2_V_07.into()),
        ("W2-L-01", tx::W2_L_01.into()),
        ("W2-L-02", tx::W2_L_02.into()),
        ("W2-L-03", tx::W2_L_03.into()),
        ("W2-H-01", tx::W2_H_01.into()),
        ("W2-H-05", tx::W2_H_05.into()),
        ("W2-H-08", tx::w2_h_08("<holder>", "<parent title>")),
        ("W2-C-01", tx::W2_C_01.into()),
        ("W2-C-02", tx::W2_C_02.into()),
        ("W2-C-03", tx::W2_C_03.into()),
        ("W2-C-04", tx::W2_C_04.into()),
        ("W2-C-05", tx::W2_C_05.into()),
        ("W2-C-06", tx::W2_C_06.into()),
        ("W2-C-07", tx::W2_C_07.into()),
        ("W2-C-08", tx::W2_C_08.into()),
        ("W2-C-09", tx::W2_C_09.into()),
        ("W2-W-01", tx::W2_W_01.into()),
        ("W2-W-02", tx::W2_W_02.into()),
        ("W2-W-03", tx::W2_W_03.into()),
        ("W2-W-04", tx::w2_w_04("<account>")),
        ("W2-W-05", tx::W2_W_05.into()),
        ("W2-W-06", tx::W2_W_06.into()),
    ];
    let mut seen = 0;
    for (id, cell) in &phase_a {
        if let Some((_, text)) = ours.iter().find(|(i, _)| i == id) {
            assert_eq!(text, cell, "{id}");
            seen += 1;
        }
    }
    assert_eq!(seen, ours.len(), "every text of ours has its cell");
    // W2-S-10, -14, -15, -16 take a letter (a `char`): their cells hold `<L>` and `<M>`.
    let cell = |id: &str| phase_a.iter().find(|(i, _)| i == id).unwrap().1.clone();
    assert!(cell("W2-S-10").starts_with("<L>: <first word> to <last word>"));
    assert_eq!(
        tx::w2_s_14('A', 'B', "<brought seed title>"),
        cell("W2-S-14").replace("<L>", "A").replace("<M>", "B")
    );
    assert_eq!(
        tx::w2_s_15('A', "<other seed title>"),
        cell("W2-S-15").replace("<L>", "A")
    );
    // Phase B's texts that take a letter or a length (`<L>`, `<len>`; `<index>` stays written).
    assert_eq!(
        tx::w2_h_02("<parent title>", 'B', 24),
        cell("W2-H-02").replace("<L>", "B").replace("<len>", "24")
    );
    assert_eq!(tx::w2_h_03('B'), cell("W2-H-03").replace("<L>", "B"));
    assert_eq!(tx::w2_h_07('B'), cell("W2-H-07").replace("<L>", "B"));
    // RW-1 (SH-4, DS-13): W2-H-06 is replaced; its spec cell holds the retired text.
    assert!(cell("W2-H-06").contains("plate is optional"));
    assert_eq!(
        tx::W2_H_06,
        "The phone wallet's words go on a backup made and checked in the sitting, like every seed's."
    );
    // W2-S-10 called for A to P is the sixteen labels of `w2_brought_letter_table`.
    let labels: Vec<String> = (0..16u8)
        .map(|i| {
            let (first, last) = mr_codec::seeds::block_bounds(i);
            tx::w2_s_10((b'A' + i) as char, first, last)
        })
        .collect();
    assert_eq!(labels, BLOCKS);
    // Each text is defined once in the texts module.
    // SP-2.2: the words file and the old `texts.rs` together.
    let src = [
        "crates/refugium-words/src/create.rs",
        "crates/refugium-view/src/create/texts.rs",
    ]
    .iter()
    .map(|p| std::fs::read_to_string(workspace_root().join(p)).unwrap())
    .collect::<String>();
    let mut defined: Vec<&str> = ours.iter().map(|(i, _)| *i).collect();
    defined.extend([
        "W2-S-10", "W2-S-14", "W2-S-15", "W2-H-02", "W2-H-03", "W2-H-06", "W2-H-07",
    ]);
    for id in &defined {
        let name = id.replace('-', "_");
        let konst = format!("pub const {name}: &str");
        let func = format!("pub fn {}(", name.to_lowercase());
        let n = src.matches(&konst).count() + src.matches(&func).count();
        assert!(n == 1, "{id}: defined {n} times");
    }
}

// ---- A9: Receive's plate warnings (§W2-10 "Receive") -------------------------------

const W2_V_07: &str =
    "Plate <TITLE> is not yet checked; <holder> can check it with mr-sitting verify.";

/// A saved minted Create item of an open file: the card's text and the Create draft.
fn minted_item(card: &[String], draft: Vec<u8>) -> refugium_view::saveload::format::Item {
    use refugium_view::saveload::format::{Item, KIND_CARD_TEXT, KIND_CREATE_DRAFT, Record};
    Item {
        id: [7; 16],
        kind: 3,
        saved_at: 0,
        records: vec![
            Record {
                kind: KIND_CARD_TEXT,
                tier: 2,
                data: card.join("\n").into_bytes(),
            },
            Record {
                kind: KIND_CREATE_DRAFT,
                tier: 2,
                data: draft,
            },
        ],
    }
}

#[test]
fn w2_receive_warns() {
    use refugium_view::balance::receive_warnings;
    use refugium_view::saveload::format::Body;
    let card: Vec<String> = vec!["mk1 first string".into(), "mk1 second string".into()];
    let other: Vec<String> = vec!["mk1 another set's string".into()];
    // Key D's plate is `verified no`; the root's is checked.
    let mut ex = example_at(EXPORT_T);
    let (_dir, _b, hb) = exported(&mut ex);
    let text = handback_with(|h| {
        h.roots[0].verified = true;
        h.keys[2].verified = false;
    });
    put_hb(&ex, &hb, &text);
    assert_eq!(read_hb(&mut ex, None), ReadOutcome::Read);
    let d_w = W2_V_07
        .replace("<TITLE>", "SEED D")
        .replace("<holder>", "Carol");
    let body = Body {
        items: vec![minted_item(&card, ex.m.to_draft())],
    };
    assert_eq!(receive_warnings(&body, &card), std::slice::from_ref(&d_w));
    assert!(
        receive_warnings(&body, &other).is_empty(),
        "a card of another set"
    );
    // An item that is not a finished setup is no minted item.
    let mut draft_only = body.clone();
    draft_only.items[0].kind = 1;
    assert!(receive_warnings(&draft_only, &card).is_empty());
    // Another item of the file with another card adds nothing; one of this card adds its own.
    let (verified, _d) = {
        let mut v = example_at(EXPORT_T);
        let (d, _b, hb) = exported(&mut v);
        put_hb(&v, &hb, HANDBACK_FIXTURE);
        assert_eq!(read_hb(&mut v, None), ReadOutcome::Read);
        (v, d)
    };
    let mut two = body.clone();
    two.items.push(minted_item(&other, verified.m.to_draft()));
    assert_eq!(receive_warnings(&two, &card), std::slice::from_ref(&d_w));
    // Checked by its code, the plate no longer warns (the saved state).
    let sha = sha_hex(ex.m.exported_plan().unwrap());
    let fp = handback::parse(HANDBACK_FIXTURE.as_bytes()).unwrap().keys[2]
        .fingerprint
        .clone();
    let code = verify_code(&sha, "key D", &fp).replace('-', "");
    assert!(ex.m.type_verify_code(Plate::Key('D'), &code).accepted);
    let checked = Body {
        items: vec![minted_item(&card, ex.m.to_draft())],
    };
    assert!(receive_warnings(&checked, &card).is_empty());
    // Every plate checked in the sitting: nothing.
    let silent = Body {
        items: vec![minted_item(&card, verified.m.to_draft())],
    };
    assert!(receive_warnings(&silent, &card).is_empty());
    // B3: an item minted with a phone wallet and no closing result: W2-C-01; its result `fail`:
    // W2-C-06; `pass`: nothing. Receive is never blocked.
    let (hot, _hdir) = hot_example();
    let hot_body = |closing: Value| {
        let mut v = draft_json(&hot.m);
        v["sitting"]["hot"]["closing"] = closing;
        Body {
            items: vec![minted_item(&card, v.to_string().into_bytes())],
        }
    };
    assert_eq!(
        receive_warnings(&hot_body(Value::Null), &card),
        [C_01.to_owned()]
    );
    assert_eq!(
        receive_warnings(&hot_body(json!("fail")), &card),
        [C_06.to_owned()]
    );
    assert!(receive_warnings(&hot_body(json!("pass")), &card).is_empty());
}

/// A saved setup of this card that this version cannot read (a newer one wrote a member of its own
/// into the draft, or the item holds the draft record twice): Receive cannot say whether its plates
/// were checked, and says that once for each such item. It never says nothing.
#[test]
fn w2_receive_warns_of_a_saved_setup_it_cannot_read() {
    use refugium_view::balance::receive_warnings;
    use refugium_view::saveload::format::{Body, KIND_CREATE_DRAFT};
    const UNREAD: &str = "This version of Refugium Wallet cannot read the saved setup of this card, so it cannot say whether its plates were checked. A newer version may have made it.";
    let card: Vec<String> = vec!["mk1 first string".into(), "mk1 second string".into()];
    let other: Vec<String> = vec!["mk1 another set's string".into()];
    let mut ex = example_at(EXPORT_T);
    let (_dir, _b, hb) = exported(&mut ex);
    put_hb(&ex, &hb, &handback_with(|h| h.keys[2].verified = false));
    assert_eq!(read_hb(&mut ex, None), ReadOutcome::Read);
    let before = receive_warnings(
        &Body {
            items: vec![minted_item(&card, ex.m.to_draft())],
        },
        &card,
    );
    assert!(!before.is_empty() && !before.contains(&UNREAD.to_owned()));
    let later = {
        let mut v = draft_json(&ex.m);
        v["later"] = json!(1);
        v.to_string().into_bytes()
    };
    let unread = minted_item(&card, later.clone());
    let body = |items: Vec<_>| Body { items };
    assert_eq!(
        receive_warnings(&body(vec![unread.clone()]), &card),
        [UNREAD]
    );
    assert!(receive_warnings(&body(vec![unread.clone()]), &other).is_empty());
    // The draft record twice: once for the item, whatever either record holds.
    let mut twice = minted_item(&card, ex.m.to_draft());
    twice.records.push(twice.records[1].clone());
    assert_eq!(receive_warnings(&body(vec![twice]), &card), [UNREAD]);
    // Once for each item, in file order with the lines of the items that do read.
    let mut want = vec![UNREAD.to_owned()];
    want.extend(before.clone());
    want.push(UNREAD.to_owned());
    let readable = minted_item(&card, ex.m.to_draft());
    assert_eq!(
        receive_warnings(&body(vec![unread.clone(), readable, unread.clone()]), &card),
        want
    );
    // An item with no draft record says nothing.
    let mut bare = unread;
    bare.records.retain(|r| r.kind != KIND_CREATE_DRAFT);
    assert!(receive_warnings(&body(vec![bare]), &card).is_empty());
}

/// A saved setup with two card text records, one of them this card's: this version does not say
/// which card the setup is, so Receive says that it cannot read it, once for the item.
#[test]
fn w2_receive_warns_of_a_saved_setup_with_two_card_texts() {
    use refugium_view::balance::receive_warnings;
    use refugium_view::saveload::format::{Body, KIND_CREATE_DRAFT};
    const UNREAD: &str = "This version of Refugium Wallet cannot read the saved setup of this card, so it cannot say whether its plates were checked. A newer version may have made it.";
    let card: Vec<String> = vec!["mk1 first string".into(), "mk1 second string".into()];
    let other: Vec<String> = vec!["mk1 another set's string".into()];
    let third: Vec<String> = vec!["mk1 a third set's string".into()];
    let mut ex = example_at(EXPORT_T);
    let (_dir, _b, hb) = exported(&mut ex);
    put_hb(&ex, &hb, &handback_with(|h| h.keys[2].verified = false));
    assert_eq!(read_hb(&mut ex, None), ReadOutcome::Read);
    // The item's first and second card text, in that order.
    let item = |first: &[String], second: &[String]| {
        let mut item = minted_item(first, ex.m.to_draft());
        let added = minted_item(second, Vec::new()).records[0].clone();
        item.records.push(added);
        item
    };
    let warns = |items: Vec<_>, card: &[String]| receive_warnings(&Body { items }, card);
    assert_eq!(warns(vec![item(&card, &other)], &card), [UNREAD]);
    assert_eq!(warns(vec![item(&other, &card)], &card), [UNREAD]);
    assert_eq!(warns(vec![item(&card, &card)], &card), [UNREAD]);
    assert!(warns(vec![item(&other, &other)], &card).is_empty());
    assert!(warns(vec![item(&card, &other)], &third).is_empty());
    assert_eq!(
        warns(vec![item(&card, &other), item(&other, &card)], &card),
        [UNREAD, UNREAD]
    );
    // With no draft record either.
    let mut bare = item(&other, &card);
    bare.records.retain(|r| r.kind != KIND_CREATE_DRAFT);
    assert_eq!(warns(vec![bare], &card), [UNREAD]);
}

/// An heir who joined after the export takes the letter the sitting gave: the hand-back is
/// refused, and no two seeds share a letter.
#[test]
fn probe_s1_read_letter_unique() {
    let mut ex = example_at(EXPORT_T);
    let bob = seed(ex.b, SeedKind::Cosigner);
    assert!(ex.m.set_seed_make(bob, Make::Existing));
    let (_dir, bytes, hb) = exported(&mut ex);
    // After the export a new heir joins; the new seed takes the first free letter.
    let d = person(&mut ex.m, "Dave", &[Role::Heir]);
    add_path(&mut ex.m, ex.vault, &[d], PathKind::PrimaryHeir);
    let dave = seed(d, SeedKind::Heir);
    let l = ex.m.seed_letter(dave).expect("Dave's letter");
    put_hb(&ex, &hb, &handback_for(&bytes, &[("cosigner1", l)], false));
    let out = ex.m.read_handback(None);
    assert_eq!(
        out,
        ReadOutcome::Refused(refugium_words::create::RF_G8.to_owned())
    );
    let all: Vec<(SeedId, Option<char>)> =
        ex.m.build_seeds()
            .into_iter()
            .map(|s| (s, ex.m.seed_letter(s)))
            .collect();
    let mut held: Vec<char> = all.iter().filter_map(|(_, c)| *c).collect();
    let n = held.len();
    held.sort_unstable();
    held.dedup();
    assert_eq!(held.len(), n, "two seeds share a letter after {out:?}");
}

/// W2-HB-03 names `plan-id`, `plan-sha256` or `network`; `w2_handback_refusals` row (3) drives
/// only `plan-sha256`. A hand-back whose `plan-id` differs (its `plan-sha256` right) is refused.
#[test]
fn duplicate_signing_key_under_another_origin_refuses_handback() {
    let mut ex = example_at(EXPORT_T);
    let (_dir, _, path) = exported(&mut ex);
    let mut hb = handback::parse(HANDBACK_FIXTURE.as_bytes()).unwrap();
    let original = hb.keys[0].records[0].clone();
    let other = &mut hb.keys[1].records[0];
    assert_ne!(original.seat, other.seat);
    let expected = format!(
        "seats @{} and @{} have the same signing public key",
        original.seat, other.seat
    );
    other.xpub = original.xpub;
    put_hb(
        &ex,
        &path,
        &String::from_utf8(handback::write(&hb)).unwrap(),
    );
    assert!(
        matches!(read_hb(&mut ex, None), ReadOutcome::Refused(reason) if reason.to_lowercase().contains(&expected))
    );
    assert_nothing_kept(&ex.m);
}

#[test]
fn w2_handback_refusals_plan_id() {
    let mut ex = example_at(EXPORT_T);
    let (_dir, _bytes, hb) = exported(&mut ex);
    let bad = HANDBACK_FIXTURE.replacen("plan-id 2290d2c2", "plan-id 2290d2c3", 1);
    put_hb(&ex, &hb, &bad);
    assert_eq!(
        read_hb(&mut ex, None),
        ReadOutcome::Refused("The public keys belong to a different sitting.".into())
    );
    assert_nothing_kept(&ex.m);
}

/// §W2-7: a seed no longer brought since the export gets no read letter.
#[test]
fn w2_read_skips_seed_no_longer_brought() {
    let mut ex = example_at(EXPORT_T);
    let bob = seed(ex.b, SeedKind::Cosigner);
    assert!(ex.m.set_seed_make(bob, Make::Existing));
    let (_dir, bytes, hb) = exported(&mut ex);
    put_hb(
        &ex,
        &hb,
        &handback_for(&bytes, &[("cosigner1", 'K')], false),
    );
    assert!(ex.m.set_seed_make(bob, Make::Draws));
    let _ = ex.m.read_handback(None);
    assert_ne!(
        ex.m.seed_letter(bob),
        Some('K'),
        "a drawn seed keeps its own letter"
    );
}

// ---- phase B, step B1: the phone wallet question and I1's `hot` block (§W2-12) ----------

fn h_02(parent: &str, l: char, len: u8) -> String {
    format!(
        "The phone wallet's seed is a BIP-85 child of {parent} (seed {l}), at m/83696968'/39'/0'/{len}'/<index>', the index found in the sitting. More phone wallets can be added later, each on a new card, in another sitting with {parent}."
    )
}

fn h_06(_parent: &str, _l: Option<char>) -> String {
    "The phone wallet's words go on a backup made and checked in the sitting, like every seed's."
        .to_owned()
}

fn h_08(holder: &str, parent: &str) -> String {
    format!(
        "{holder} brings this phone wallet's seed to the sitting: the 12 or 24 words of a BIP-85 child of {parent}, index 0 to 15. The sitting finds its index and records it on the card, with no passphrase of its own."
    )
}

const H_01: &str = "Make a phone wallet in this sitting?";
const HOT_PATHS: [&str; 4] = [
    "hot-path m/86h/1h/0h",
    "hot-path m/84h/1h/0h",
    "hot-path m/49h/1h/0h",
    "hot-path m/44h/1h/0h",
];

/// I1's lines from the `hot` block on.
fn hot_tail(bytes: &[u8]) -> Vec<String> {
    plan_text(bytes)
        .lines()
        .skip_while(|l| !l.starts_with("hot "))
        .map(str::to_owned)
        .collect()
}

fn tail_of(head: &[&str]) -> Vec<String> {
    head.iter()
        .copied()
        .chain(HOT_PATHS)
        .map(str::to_owned)
        .collect()
}

#[test]
fn w2_hot_plan_block() {
    let mut ex = example_at(EXPORT_T);
    let alice = seed(ex.a, SeedKind::Creator);
    assert!(ex.m.set_phone_wallet(true));
    assert!(
        !ex.m.set_phone_holder(ex.a),
        "Alice is the first: no change"
    );
    let s = ex.m.phone_section().expect("the section is shown");
    assert_eq!(s.question, H_01);
    assert!(s.on);
    assert_eq!(s.parents.iter().map(|p| p.id).collect::<Vec<_>>(), [alice]);
    assert_eq!(
        s.words.iter().map(|w| (w.id, w.chosen)).collect::<Vec<_>>(),
        [(24, true), (12, false)]
    );
    assert_eq!(
        s.plate_hint,
        h_06("Alice", Some('B')),
        "W2-H-06, the same for every parent"
    );
    assert_eq!(s.hint, h_02("Alice", 'B', 24));
    let (_dir, bytes) = export_bytes(&mut ex, &idle_node(), &PathApi::new(Reply::Line));
    assert_eq!(
        hot_tail(&bytes),
        tail_of(&[
            "hot B 24",
            "hot-holder creator",
            "hot-floor none",
            "hot-taken C,D",
            "hot-plate yes"
        ])
    );
    assert!(
        !plan_text(&bytes).contains("hot-seat"),
        "Build my own makes no hot seat"
    );
    plan::parse(&bytes).expect("mr-sitting parses the plan");
    // L11: Words 12 (the plate is always made, SH-4).
    let mut ex = example_at(EXPORT_T);
    assert!(ex.m.set_phone_wallet(true));
    assert!(ex.m.set_phone_words(12));
    assert_eq!(ex.m.phone_section().unwrap().hint, h_02("Alice", 'B', 12));
    let (_dir, bytes) = export_bytes(&mut ex, &idle_node(), &PathApi::new(Reply::Line));
    assert_eq!(
        hot_tail(&bytes),
        tail_of(&[
            "hot B 12",
            "hot-holder creator",
            "hot-floor none",
            "hot-taken C,D",
            "hot-plate yes"
        ])
    );
}

#[test]
fn w2_hot_brought_plan_block() {
    let mut ex = example_at(EXPORT_T);
    let bob = seed(ex.b, SeedKind::Cosigner);
    assert!(ex.m.set_seed_make(bob, Make::Existing));
    assert!(ex.m.set_phone_wallet(true));
    assert!(ex.m.set_phone_holder(ex.b));
    assert!(ex.m.set_phone_parent(bob) || ex.m.phone_parent() == Some(bob));
    let s = ex.m.phone_section().unwrap();
    assert!(s.words.is_empty(), "a brought parent has no Words select");
    assert_eq!(s.hint, h_08("Bob", "Bob"), "W2-H-08 in place of W2-H-02");
    assert_eq!(
        s.plate_hint,
        h_06("Bob", None),
        "W2-H-06, the same for every parent"
    );
    assert!(!ex.m.set_phone_words(12), "no Words for a brought parent");
    let (_dir, bytes) = export_bytes(&mut ex, &idle_node(), &PathApi::new(Reply::Line));
    assert_eq!(
        hot_tail(&bytes),
        tail_of(&[
            "hot ?",
            "hot-holder cosigner1",
            "hot-parent cosigner1 cosigner",
            "hot-taken B,D",
            "hot-plate yes"
        ])
    );
    let text = plan_text(&bytes);
    assert!(!text.contains("hot-floor"), "no floor line for `hot ?`");
    plan::parse(&bytes).expect("mr-sitting parses the plan");
}

#[test]
fn w2_hot_offer_list() {
    let mut ex = example();
    let (a, b, c, vault) = (ex.a, ex.b, ex.c, ex.vault);
    let d = person(&mut ex.m, "Dave", &[Role::Cosigner, Role::Heir]);
    add_path(&mut ex.m, vault, &[a, b, d], PathKind::Multisig);
    add_path(&mut ex.m, vault, &[d], PathKind::SecondaryHeir);
    assert!(ex.m.set_phone_wallet(true));
    let whose = |m: &CreateModel| {
        m.phone_section()
            .map(|s| s.whose.iter().map(|p| p.id).collect::<Vec<_>>())
    };
    assert_eq!(
        whose(&ex.m),
        Some(vec![a, b, d]),
        "no Heir (Carol) is listed"
    );
    assert!(ex.m.set_phone_holder(d));
    let s = ex.m.phone_section().unwrap();
    assert_eq!(
        s.parents.iter().map(|p| p.id).collect::<Vec<_>>(),
        [seed(d, SeedKind::Cosigner)],
        "Dave's Co-signer seed only"
    );
    assert!(!s.parents.iter().any(|p| p.id == seed(c, SeedKind::Heir)));
}

#[test]
fn w2_hot_emergency_parent() {
    let mut ex = example_at(EXPORT_T);
    let (a, vault) = (ex.a, ex.vault);
    add_path(&mut ex.m, vault, &[a], PathKind::Emergency);
    let emergency = seed(a, SeedKind::Emergency);
    assert!(ex.m.set_phone_wallet(true));
    assert!(ex.m.set_phone_parent(emergency));
    assert_eq!(ex.m.phone_parent(), Some(emergency));
    let s = ex.m.phone_section().unwrap();
    assert_eq!(s.parents.len(), 2, "Alice's seed and her emergency key");
    let (_dir, bytes) = export_bytes(&mut ex, &idle_node(), &PathApi::new(Reply::Line));
    assert_eq!(
        hot_tail(&bytes),
        tail_of(&[
            "hot E 24",
            "hot-holder creator-emergency",
            "hot-floor none",
            "hot-taken B,C,D",
            "hot-plate yes"
        ])
    );
    plan::parse(&bytes).expect("ST-PLAN-20: `hot-holder` is the parent's person");
    // B2: with a hand-back answering it, the request's `creator` role value lists E, ends `,hot`.
    let mut ex = example_at(EXPORT_T);
    let (a, vault) = (ex.a, ex.vault);
    add_path(&mut ex.m, vault, &[a], PathKind::Emergency);
    assert!(ex.m.set_phone_wallet(true));
    assert!(ex.m.set_phone_parent(emergency));
    let (_dir, _bytes) = hot_read(&mut ex, &[], Some(hot_block('E', 24, 0, "L")));
    let s = mint_once(&mut ex);
    let role = s
        .role
        .iter()
        .find(|r| r.starts_with("creator=creator:"))
        .unwrap();
    assert!(role.contains('E') && role.ends_with(",hot"), "{role}");
    assert_eq!(s.hot_child.as_deref(), Some("E:24"));
}

#[test]
fn w2p_hot_words() {
    let mut ex = example();
    assert!(ex.m.set_phone_wallet(true));
    let words = |m: &CreateModel| {
        m.phone_section()
            .unwrap()
            .words
            .iter()
            .map(|w| (w.id, w.chosen))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        words(&ex.m),
        [(24, true), (12, false)],
        "24 is the default; 12 is offered"
    );
    assert!(!ex.m.set_phone_words(24), "no change");
    assert!(!ex.m.set_phone_words(18), "only 12 or 24");
    assert!(ex.m.set_phone_words(12));
    assert_eq!(words(&ex.m), [(24, false), (12, true)]);
    ex.m.set_now(EXPORT_T);
    let (_dir, bytes) = export_bytes(&mut ex, &idle_node(), &PathApi::new(Reply::Line));
    assert_eq!(hot_tail(&bytes)[0], "hot B 12");
    assert!(ex.m.set_phone_wallet(false));
    let (_dir, bytes) = export_bytes(&mut ex, &idle_node(), &PathApi::new(Reply::Line));
    assert!(
        !plan_text(&bytes).contains("hot "),
        "12 is in no I1 once the answer is No"
    );
}

#[test]
fn w2p_hot_default_no() {
    let mut ex = example_at(EXPORT_T);
    let s = ex.m.phone_section().expect("the section is shown");
    assert!(!s.on, "the answer is No by default");
    assert_eq!((PHONE_NO, PHONE_YES), ("No", "Yes"));
    let (_dir, bytes) = export_bytes(&mut ex, &idle_node(), &PathApi::new(Reply::Line));
    assert!(!plan_text(&bytes).lines().any(|l| l.starts_with("hot")));
    assert_eq!(ex.m.phone_parent(), None);
}

#[test]
fn w2p_hot_draft_keys() {
    let mut ex = example_at(EXPORT_T);
    let alice = seed(ex.a, SeedKind::Creator);
    assert!(ex.m.set_phone_wallet(true));
    assert!(ex.m.set_phone_words(12));
    let v = draft_json(&ex.m);
    let hot = v["sitting"]["hot"].as_object().unwrap();
    let mut keys: Vec<&str> = hot.keys().map(String::as_str).collect();
    keys.sort_unstable();
    assert_eq!(
        keys,
        [
            "account", "closing", "declined", "holder", "on", "parent", "plate", "use", "words"
        ]
    );
    assert_eq!(hot["on"], json!(true));
    assert_eq!(hot["holder"], json!(ex.a.0));
    assert_eq!(hot["parent"], v["sitting"]["make"][0]["seed"]);
    assert_eq!(hot["words"], json!(12));
    assert_eq!(hot["plate"], json!(true));
    // Reload: the answers come back; a draft with no `hot` loads with the defaults.
    let mut m2 = CreateModel::new();
    m2.set_now(EXPORT_T);
    assert!(m2.from_draft(&ex.m.to_draft()));
    assert_eq!(m2.phone_parent(), Some(alice));
    assert_eq!(m2.to_draft(), ex.m.to_draft(), "written back unchanged");
    let mut w = v;
    w["sitting"].as_object_mut().unwrap().remove("hot");
    let mut m3 = CreateModel::new();
    assert!(m3.from_draft(w.to_string().as_bytes()));
    let s = m3.phone_section().unwrap();
    assert!(!s.on);
    assert_eq!(draft_json(&m3)["sitting"]["hot"]["words"], json!(24));
}

// ---- phase B, step B2: the hot request fields and the missing phone wallet (§W2-12) ------

/// The four `hot-key` values of seed B's child 24/5 (the hot-wallet test vectors).
const HOT_KEYS: [&str; 4] = [
    "[7fc514ac/86h/1h/0h]tpubDDGBaz5h4AZkrcUF5YBYqmTxvKDdZV3bqCgW59fmgdbcKLRA1rkCsWg26WawgoBYDXeoNu3NDaLxbbxKoDr5B9NZdqaALfsPRUyn5cqLDg1",
    "[7fc514ac/84h/1h/0h]tpubDCvoHhSAPYRVn5ozh4NB9Ak1PHa2XnRuBSYAkPykEskARouivBtAbT5SC5UTsUKhhom3C6sJPxAxiJtBgwo3RuHCk5tUZowWVWdQTvVbTjY",
    "[7fc514ac/49h/1h/0h]tpubDD1gJWZgci2NPHGNCZdpz8uJJos2K2hSyuLNkkbxm25zGTeKJvCCipPVHMyQXVA81Mknmsgm8XnywXY7iUxZMjfEHJyLpPU3hYCLVqCP863",
    "[7fc514ac/44h/1h/0h]tpubDC6xBU757D6K21qHLnYvDSCszvFcjTXfiBQCVTCuid8WJbss6YoBMhoHUBEB9vMy64eBeP812tTX6rqqAmgusmEbGw6pQHskLUsQbMvWoZk",
];

fn hot_block(letter: char, words: u8, index: u32, child: &str) -> handback::Hot {
    handback::Hot {
        letter,
        words,
        index,
        word1: child.to_owned(),
        parent_passphrase: false,
        seat: None,
        keys: HOT_KEYS.map(str::to_owned).to_vec(),
        verified: Some(true),
    }
}

/// `hb` with a `hot` block (or none).
fn with_hot(hb: &str, hot: Option<handback::Hot>) -> String {
    let mut h = handback::parse(hb.as_bytes()).unwrap();
    h.hot = hot;
    String::from_utf8(handback::write(&h)).unwrap()
}

/// Export a model whose phone wallet is Yes (Alice, her seed), write `hb_of(plan bytes)` as its
/// hand-back and read it.
fn hot_read(
    ex: &mut Ex,
    brought: &[(&str, char)],
    hot: Option<handback::Hot>,
) -> (TempDir, Vec<u8>) {
    let (dir, bytes, hb) = exported(ex);
    // RW-2: the approval fixes the phone seed's length and seat; the result must match them.
    let hot = hot.map(|mut h| {
        let plan = mr_codec::sitting::plan::parse(&bytes).unwrap();
        if let Some(hp) = &plan.hot {
            if let mr_codec::sitting::plan::HotParent::Letter { words, .. } = hp.parent {
                h.words = words;
            }
            h.seat = hp.seat.as_ref().map(|s| s.seat);
        }
        h
    });
    put_hb(
        ex,
        &hb,
        &with_hot(&handback_for(&bytes, brought, false), hot),
    );
    assert_eq!(read_hb(ex, None), ReadOutcome::Read);
    (dir, bytes)
}

/// Mint the model once with the fake api; what the request held.
fn mint_once(ex: &mut Ex) -> Seen {
    let (mut node, sc) = synced_pair();
    mint_ready(&mut ex.m);
    let api = ReqApi::default();
    let mut core = sc.clone();
    big(|| ex.m.mint(&mut node, &mut core, &FixedClock(NOW), &api)).unwrap();
    let seen = api.seen();
    assert_eq!(seen.len(), 1, "one create call");
    seen[0].clone()
}

#[test]
fn w2_hot_request() {
    let mut ex = example_at(EXPORT_T);
    assert!(ex.m.set_phone_wallet(true));
    // L13: the plan says 24; the hand-back's `hot` line says 12 (ST-HOT-02 may change it).
    let (_dir, _bytes) = hot_read(&mut ex, &[], Some(hot_block('B', 24, 5, "L")));
    let fp_b = handback::parse(ex.m.handback_bytes().unwrap())
        .unwrap()
        .keys[0]
        .fingerprint
        .clone();
    let s = mint_once(&mut ex);
    assert_eq!(s.hot_child.as_deref(), Some("B:24"));
    assert_eq!(s.hot_record, ["B/24/5=L"]);
    assert_eq!(s.hot_key, HOT_KEYS);
    assert_eq!(s.hot_parent_passphrase.as_deref(), Some("no"));
    assert_eq!(s.hot_parent_fp.as_deref(), Some(fp_b.as_str()));
    assert_eq!(s.first_hot_child, ["B"]);
    assert!(
        s.role.iter().any(|r| r == "creator=creator:B,hot"),
        "Alice's role value ends `,hot`: {:?}",
        s.role
    );
    assert!(
        s.role
            .iter()
            .all(|r| !r.starts_with("cosigner1") || !r.ends_with(",hot"))
    );
}

#[test]
fn w2_hot_parent_passphrase_yes() {
    // I2's `hot-parent-passphrase yes` reaches `create` as `yes`, not a fixed `no`.
    let mut ex = example_at(EXPORT_T);
    assert!(ex.m.set_phone_wallet(true));
    let mut h = hot_block('B', 24, 5, "L");
    h.parent_passphrase = true;
    let (_dir, _bytes) = hot_read(&mut ex, &[], Some(h));
    let s = mint_once(&mut ex);
    assert_eq!(s.hot_parent_passphrase.as_deref(), Some("yes"));
}

/// PORT w2_hot_brought_request (second half): the brought-phone plan, a hand-back with no
/// `hot` block: refused at the import, no card.
#[test]
fn w2_hot_brought_request() {
    let mut ex = example_at(EXPORT_T);
    let bob = seed(ex.b, SeedKind::Cosigner);
    assert!(ex.m.set_seed_make(bob, Make::Existing));
    assert!(ex.m.set_phone_wallet(true));
    assert!(ex.m.set_phone_holder(ex.b));
    let brought = [("cosigner1", 'K')];
    let (_dir, bytes, hb) = exported(&mut ex);
    put_hb(
        &ex,
        &hb,
        &with_hot(&handback_for(&bytes, &brought, false), None),
    );
    assert_eq!(
        read_hb(&mut ex, None),
        ReadOutcome::Refused(PHONE_DIFFERS.to_owned())
    );
    assert!(ex.m.minted().is_none());
}

/// PORT w2_hot_missing: a plan with a phone wallet, a hand-back with none. The sitting's own
/// finalizer refuses it (nothing is delivered), and a result carrying it is refused at the
/// import's re-make with the kept text; no card. The reverse (a `hot` block for a plan with
/// no phone wallet) is refused the same way. No phone wallet planned and none returned: read.
#[test]
fn w2_hot_missing() {
    let mut ex = example_at(EXPORT_T);
    assert!(ex.m.set_phone_wallet(true));
    let (_dir, bytes, hb) = exported(&mut ex);
    let text = with_hot(&handback_for(&bytes, &[], false), None);
    let a = ex.m.retained_offline_approval().unwrap().clone();
    assert_eq!(
        CreateModel::offline_request(&a, Some(&text)).unwrap_err(),
        PHONE_DIFFERS
    );
    put_hb(&ex, &hb, &text);
    assert_eq!(
        read_hb(&mut ex, None),
        ReadOutcome::Refused(PHONE_DIFFERS.to_owned())
    );
    assert!(ex.m.minted().is_none());
    // The reverse: no phone wallet planned, a `hot` block returned.
    let mut ex = example_at(EXPORT_T);
    let (_dir, bytes, hb) = exported(&mut ex);
    let text = with_hot(
        &handback_for(&bytes, &[], false),
        Some(hot_block('B', 24, 5, "L")),
    );
    put_hb(&ex, &hb, &text);
    assert_eq!(
        read_hb(&mut ex, None),
        ReadOutcome::Refused("it has a phone wallet, and the plan has none".to_owned())
    );
    assert!(ex.m.minted().is_none());
    // No phone wallet planned and none returned: read, the card is the import's.
    let mut ex = example_at(EXPORT_T);
    let (_dir, _bytes) = hot_read(&mut ex, &[], None);
    assert!(ex.m.minted().is_some());
}

// ---- phase B, step B3: the closing check, I8 and I9 (§W2-12, W1T §T10.1, §T19.3) ----------

#[cfg(unix)]
use refugium_view::create::phone::CLOSING_WRITE_AGAIN;
use refugium_view::create::phone::ClosingRead;

const C_01: &str = "Wallet check before any deposit: not yet done.";
#[cfg(unix)]
const C_02: &str = "Refugium wallet file written: <path>. Go back to mr-sitting to verify it.";
const C_06: &str =
    "Wallet check failed: make no deposit to this wallet. The sitting's screen says why.";
#[cfg(unix)]
const C_07: &str = "Refugium Wallet could not write the closing file <path> (<os error>). The sitting reads it from there: put that drive back or make the folder writable, then write it again.";
/// K16's closing line for a card whose phone wallet is `B/24/5` (mr's `parentage_step`).
fn k16_line(extra_span: bool, twice: bool) -> Vec<String> {
    let keys: String = HOT_KEYS.iter().map(|k| format!(" \"{k}\"")).collect();
    let cmd = format!(
        "`mr verify MR1_CARD --network signet --seeds - --keys \"KEY_1\" \"KEY_2\" --hot-record B/24/5 --hot-key{keys} --hot-parent-passphrase no --hot-parent-fp 9a6a2580 --first-hot-child B`"
    );
    let mut v = vec!["card:".to_owned()];
    if extra_span {
        v.push("other: `mr verify MR1_CARD --network signet --keys \"KEY_1\" \"KEY_2\"` (no parentage)".to_owned());
    }
    v.push(format!("before the first deposit, check hot child 12-word 3's parentage: {cmd} (MR1_CARD this card)"));
    if twice {
        v.push(format!("again: {cmd}"));
    }
    v
}

/// A fake api that gives a card and prints `lines`.
struct CardApi {
    lines: Vec<String>,
}

impl CreateApi for CardApi {
    fn create(
        &self,
        _req: CreateRequest,
        _network: MrNetwork,
        _io: &mut dyn Io,
    ) -> Outcome<Option<MintedCard>> {
        let mut report = Report::default();
        for l in &self.lines {
            report.line(l.clone());
        }
        Outcome {
            report,
            result: Ok((
                0,
                Some(MintedCard {
                    strings: vec!["mr1cardone".to_owned(), "mr1cardtwo".to_owned()],
                    set_id: "d4b55973d663a7a1".into(),
                    digest: "0000000000000003".into(),
                }),
            )),
        }
    }
}

fn mint_card(ex: &mut Ex, lines: Vec<String>) {
    let (mut node, sc) = synced_pair();
    mint_ready(&mut ex.m);
    let api = CardApi { lines };
    let mut core = sc.clone();
    big(|| ex.m.mint(&mut node, &mut core, &FixedClock(NOW), &api)).unwrap();
    assert!(ex.m.minted().is_some(), "a card is minted");
}

/// The model after a hot hand-back is read (phone wallet Yes, Alice, her seed).
fn hot_example() -> (Ex, TempDir) {
    let mut ex = example_at(EXPORT_T);
    assert!(ex.m.set_phone_wallet(true));
    let (dir, _bytes) = hot_read(&mut ex, &[], Some(hot_block('B', 24, 5, "L")));
    (ex, dir)
}

fn closing_in_path(ex: &Ex) -> PathBuf {
    ex.m.sit_command().unwrap().closing.unwrap().0
}

fn closing_out_path(ex: &Ex) -> PathBuf {
    ex.m.sit_command().unwrap().closing.unwrap().1
}

fn lines_of(ex: &Ex) -> Vec<String> {
    ex.m.closing_view().expect("the closing check shows").lines
}

/// The I8 the hot example's Mint must write (W1T §T10.1).
#[cfg(unix)]
fn expected_i8(ex: &Ex) -> closing::ClosingIn {
    let plan_bytes = ex.m.exported_plan().unwrap().to_vec();
    let hb_bytes = ex.m.handback_bytes().unwrap().to_vec();
    let hb = handback::parse(&hb_bytes).unwrap();
    let r = &hb.keys[0].records[0];
    let mut args: Vec<String> = [
        "mr1cardone",
        "mr1cardtwo",
        "--network",
        "signet",
        "--seeds",
        "-",
        "--keys",
    ]
    .map(str::to_owned)
    .to_vec();
    args.push(format!(
        "@{}=[{}/{}]{}",
        r.seat, r.fingerprint, r.path, r.xpub
    ));
    args.extend(["--hot-record", "B/24/5", "--hot-key"].map(str::to_owned));
    args.extend(HOT_KEYS.map(str::to_owned));
    args.extend(
        [
            "--hot-parent-passphrase",
            "no",
            "--hot-parent-fp",
            "9a6a2580",
            "--first-hot-child",
            "B",
        ]
        .map(str::to_owned),
    );
    closing::ClosingIn {
        network: "signet".to_owned(),
        plan_id: plan::parse(&plan_bytes).unwrap().plan_id,
        plan_sha256: sha_hex(&plan_bytes),
        handback_sha256: sha_hex(&hb_bytes),
        cards: vec!["mr1cardone".to_owned(), "mr1cardtwo".to_owned()],
        records: Vec::new(),
        args,
    }
}

fn write_i9(ex: &Ex, pass: bool, plan_id: Option<&str>) {
    let plan_bytes = ex.m.exported_plan().unwrap().to_vec();
    let c = closing::ClosingOut {
        network: "signet".to_owned(),
        plan_id: plan_id.map_or_else(|| plan::parse(&plan_bytes).unwrap().plan_id, str::to_owned),
        plan_sha256: sha_hex(&plan_bytes),
        // The I8 this card's Mint wrote (s1 I-1).
        closing_in_sha256: sha_hex(&std::fs::read(closing_in_path(ex)).unwrap()),
        pass,
    };
    std::fs::write(closing_out_path(ex), closing::write_i9(&c)).unwrap();
}

#[cfg(unix)]
#[test]
fn w2_closing_write_fails() {
    use std::os::unix::fs::PermissionsExt;
    let (mut ex, dir) = hot_example();
    let folder = dir.path().to_path_buf();
    std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o555)).unwrap();
    mint_card(&mut ex, k16_line(false, false));
    let l = lines_of(&ex);
    assert_eq!(l[0], C_01);
    let shown = closing_in_path(&ex).display().to_string();
    assert!(
        l[1].starts_with("Refugium Wallet could not write the closing file "),
        "{l:?}"
    );
    assert!(
        l[1].contains(&shown) && l[1].contains("(Permission denied (os error 13))"),
        "{l:?}"
    );
    assert_eq!(
        l[1],
        C_07.replace("<path>", &shown)
            .replace("<os error>", "Permission denied (os error 13)")
    );
    assert_eq!(ex.m.closing_view().unwrap().actions, [CLOSING_WRITE_AGAIN]);
    std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o755)).unwrap();
    assert!(ex.m.write_closing_again());
    assert_eq!(
        lines_of(&ex),
        [C_01.to_owned(), C_02.replace("<path>", &shown)]
    );
    assert_eq!(
        closing::parse_i8(&std::fs::read(closing_in_path(&ex)).unwrap()).unwrap(),
        expected_i8(&ex)
    );
}

#[test]
fn w2_closing_every_plan() {
    // W1T §T19.3 items 2 and 3: a plan without a `hot` block gets its I8 with no `arg` line.
    let mut ex = example_at(EXPORT_T);
    let (_dir, _hb) = read_example(&mut ex);
    mint_card(&mut ex, vec!["card:".to_owned()]);
    let bytes = std::fs::read(closing_in_path(&ex)).expect("I8 is written");
    let i8 = closing::parse_i8(&bytes).unwrap();
    assert!(i8.args.is_empty());
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(closing_in_path(&ex))
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, 0o600, "the closing-in file is private (R4)");
    }
    assert_eq!(i8.cards, ["mr1cardone", "mr1cardtwo"]);
    assert_eq!(i8.handback_sha256, sha_hex(HANDBACK_FIXTURE.as_bytes()));
    assert!(
        i8.records.is_empty(),
        "every seat is filled by a key of the hand-back"
    );
    assert_eq!(lines_of(&ex)[0], C_01);
}

#[test]
fn w2_cross_repo_w1t() {
    // mr's W1T grammar at the pin, read by mr-gui's side: the hot line's fourth field is the
    // child's letter, `practice yes` is accepted, I8 carries `handback-sha256` and `card`.
    let (mut ex, _dir) = hot_example();
    let hb = handback::parse(ex.m.handback_bytes().unwrap()).unwrap();
    assert_eq!(hb.hot.as_ref().unwrap().word1, "L", "a letter, not a word");
    mint_card(&mut ex, k16_line(false, false));
    let i8 = closing::parse_i8(&std::fs::read(closing_in_path(&ex)).unwrap()).unwrap();
    assert_eq!(i8.handback_sha256, sha_hex(ex.m.handback_bytes().unwrap()));
    assert_eq!(i8.cards.len(), 2);
    // A practice hand-back is read, not refused (the host test's M-1).
    let mut ex = example_at(EXPORT_T);
    let (_dir, bytes, path) = exported(&mut ex);
    let mut h = handback::parse(handback_for(&bytes, &[], false).as_bytes()).unwrap();
    h.practice = true;
    put_hb(&ex, &path, &String::from_utf8(handback::write(&h)).unwrap());
    assert_eq!(read_hb(&mut ex, None), ReadOutcome::Read);
}

// ---- phase B, step B4: spend or watch (§W2-13) --------------------------------------------

const W_01: &str = "The phone wallet's words were shown in the sitting. Where do they go?";
const W_02: &str =
    "Spending from this computer comes with Refugium Wallet's hot wallet, in a later version.";
const W_03: &str = "Open the phone wallet app with those words. Which of these does it show as its first receive address?";
const W_05: &str = "Then the app uses another account or address type: set it to one of the four above, or type the words again.";
const ADDRESSES: [(&str, &str); 4] = [
    ("86", "tb1pfirstaddress86"),
    ("84", "tb1qfirstaddress84"),
    ("49", "2NfirstAddress49"),
    ("44", "mfirstAddress44"),
];

/// K16's line with the cheap wallet's lines before it (mr's `cheap_wallet`).
fn k16_with_addresses() -> Vec<String> {
    let addrs: Vec<String> = ADDRESSES
        .iter()
        .map(|(n, a)| format!("{a} (BIP {n})"))
        .collect();
    let mut v = vec![
        "cheap hot wallet hot child B/12/3: tr(...)".to_owned(),
        format!("  first receive address of account 0: {}", addrs.join(", ")),
        "  the hot child's master fingerprint: 7fc514ac".to_owned(),
    ];
    v.extend(k16_line(false, false));
    v
}

#[test]
fn w2_spend_or_watch() {
    let (mut ex, _dir) = hot_example();
    mint_card(&mut ex, k16_with_addresses());
    assert_eq!(ex.m.spend_or_watch(), None, "only after W2-C-05");
    assert!(!ex.m.exchange_complete());
    write_i9(&ex, true, None);
    assert_eq!(ex.m.read_closing_result(), ClosingRead::Pass);
    let s = ex.m.spend_or_watch().expect("W2-W-01 shows");
    assert_eq!(s.body, W_01);
    assert_eq!(s.spend_label, "Spend from this computer");
    assert!(!s.spend_enabled, "spend is disabled");
    assert_eq!(s.spend_reason, W_02);
    assert_eq!(s.watch_label, "Watch only; my phone spends");
    assert!(
        !s.watch && s.accounts.is_empty(),
        "no account before Watch only"
    );
    assert!(!ex.m.exchange_complete(), "an account is kept first");
    assert!(ex.m.choose_watch(true));
    let s = ex.m.spend_or_watch().unwrap();
    assert_eq!(s.account_question, Some(W_03));
    let labels: Vec<String> = s.accounts.iter().map(|a| a.label.clone()).collect();
    assert_eq!(
        labels,
        ADDRESSES.map(|(n, a)| format!("BIP {n}: {a}")).to_vec()
    );
    assert_eq!(s.none_label, "None of these");
    assert!(ex.m.choose_account(Some(84)));
    let s = ex.m.spend_or_watch().unwrap();
    assert_eq!(
        s.account_line.as_deref(),
        Some("Watching the phone wallet: its first address matches BIP 84.")
    );
    let v = draft_json(&ex.m);
    assert_eq!(
        (&v["sitting"]["hot"]["use"], &v["sitting"]["hot"]["account"]),
        (&json!("watch"), &json!(84))
    );
    assert!(ex.m.exchange_complete());
    // None of these: W2-W-05, the question stays, no account kept.
    assert!(ex.m.choose_account(None));
    let s = ex.m.spend_or_watch().unwrap();
    assert_eq!(s.none_warning.as_deref(), Some(W_05));
    assert_eq!(s.account_line, None);
    assert_eq!(draft_json(&ex.m)["sitting"]["hot"]["account"], Value::Null);
    assert!(!ex.m.exchange_complete());
}

/// PORT handback_retry_preserves_verified_wallet: after the import, a half result file is
/// refused and the same whole file is read again, the draft and the card unchanged.
#[test]
fn handback_retry_preserves_verified_wallet() {
    let (mut ex, dir) = hot_example();
    let card =
        ex.m.minted()
            .expect("the import made the card")
            .digest
            .clone();
    let before = draft_json(&ex.m);
    let retry = dir.path().join("retry.txt");
    let whole = std::fs::read(ex.m.offline_return_path().unwrap()).unwrap();
    std::fs::write(&retry, &whole[..whole.len() / 2]).unwrap();
    assert!(matches!(
        read_hb(&mut ex, Some(&retry)),
        ReadOutcome::Refused(_)
    ));
    assert_eq!(draft_json(&ex.m), before);
    std::fs::write(&retry, &whole).unwrap();
    assert_eq!(read_hb(&mut ex, Some(&retry)), ReadOutcome::Read);
    assert_eq!(draft_json(&ex.m), before);
    assert_eq!(ex.m.minted().unwrap().digest, card);
}

#[test]
fn w2_closing_reset_on_remint() {
    // A second card is not the checked one: W2-C-05, the watch choice and the account go.
    let (mut ex, _dir) = hot_example();
    mint_card(&mut ex, k16_with_addresses());
    write_i9(&ex, true, None);
    assert_eq!(ex.m.read_closing_result(), ClosingRead::Pass);
    assert!(ex.m.choose_watch(true));
    assert!(ex.m.choose_account(Some(84)));
    assert!(ex.m.exchange_complete());
    mint_card(&mut ex, k16_with_addresses());
    assert_eq!(lines_of(&ex)[0], C_01, "W2-C-01 again");
    assert_eq!(ex.m.spend_or_watch(), None);
    assert!(!ex.m.exchange_complete());
    let v = draft_json(&ex.m);
    assert_eq!(
        (
            &v["sitting"]["hot"]["closing"],
            &v["sitting"]["hot"]["use"],
            &v["sitting"]["hot"]["account"]
        ),
        (&Value::Null, &Value::Null, &Value::Null)
    );
}

// ---- architect rw144 I-1 / I-2 (Claude Opus 5.5, claude-opus-5-5) ----

const C_09: &str = "The closing result <path> is not for this wallet card: the sitting checked a closing file other than the one Refugium Wallet wrote for this card.";

/// A fake api that gives a card other than `CardApi`'s and prints `lines`.
struct OtherCardApi {
    lines: Vec<String>,
}

impl CreateApi for OtherCardApi {
    fn create(
        &self,
        _req: CreateRequest,
        _network: MrNetwork,
        _io: &mut dyn Io,
    ) -> Outcome<Option<MintedCard>> {
        let mut report = Report::default();
        for l in &self.lines {
            report.line(l.clone());
        }
        Outcome {
            report,
            result: Ok((
                0,
                Some(MintedCard {
                    strings: vec!["mr1cardthree".to_owned(), "mr1cardfour".to_owned()],
                    set_id: "881b843e8775d318".into(),
                    digest: "0000000000000004".into(),
                }),
            )),
        }
    }
}

fn mint_other_card(ex: &mut Ex, lines: Vec<String>) {
    let (mut node, sc) = synced_pair();
    mint_ready(&mut ex.m);
    let api = OtherCardApi { lines };
    let mut core = sc.clone();
    big(|| ex.m.mint(&mut node, &mut core, &FixedClock(NOW), &api)).unwrap();
    assert!(ex.m.minted().is_some(), "a card is minted");
}

/// An I9 `result pass` naming the I8 bytes `checked` (W1T §T10.5).
fn write_i9_checked(ex: &Ex, checked: &[u8]) {
    let plan_bytes = ex.m.exported_plan().unwrap().to_vec();
    let text = format!(
        "refugium-closing-out 1\nnetwork signet\nplan-id {}\nplan-sha256 {}\nclosing-in-sha256 {}\nresult pass\n",
        plan::parse(&plan_bytes).unwrap().plan_id,
        sha_hex(&plan_bytes),
        sha_hex(checked)
    );
    std::fs::write(closing_out_path(ex), text).unwrap();
}

/// §W2-12 (s1 I-1): a closing result is this card's iff it names this card's I8.
#[test]
fn w2_closing_result_of_another_card() {
    let (mut ex, _dir) = hot_example();
    mint_card(&mut ex, k16_line(false, false));
    let first = std::fs::read(closing_in_path(&ex)).unwrap();
    write_i9_checked(&ex, &first);
    assert_eq!(
        ex.m.read_closing_result(),
        ClosingRead::Pass,
        "this card's check"
    );
    // Another card: a new I8; the I9 on disk is the first card's.
    mint_other_card(&mut ex, k16_line(false, false));
    assert_ne!(std::fs::read(closing_in_path(&ex)).unwrap(), first);
    let c09 = C_09.replace("<path>", &closing_out_path(&ex).display().to_string());
    assert_eq!(
        ex.m.read_closing_result(),
        ClosingRead::Refused(c09.clone())
    );
    let lines = lines_of(&ex);
    assert_eq!(lines[0], C_01, "W2-C-01 stays");
    assert_eq!(lines.last(), Some(&c09));
    assert!(ex.m.spend_or_watch().is_none(), "no spend or watch");
    assert!(!ex.m.exchange_complete());
    // The first card made again: the same I8 bytes, so the sitting's check is this card's.
    mint_card(&mut ex, k16_line(false, false));
    assert_eq!(std::fs::read(closing_in_path(&ex)).unwrap(), first);
    assert_eq!(ex.m.read_closing_result(), ClosingRead::Pass, "the same I8");
}

/// §W2-7 item 4 (s1 I-2): I2's `hot <L>` is the plan's phone wallet parent.
#[test]
fn w2_handback_hot_parent_differs() {
    // RW-2 (architect-rw2-groupb Q3): W2_HB_04's `answers` fragment alone is the refusal.
    let differs = |ex: &mut Ex, _hbp: &PathBuf| {
        assert_eq!(
            read_hb(ex, None),
            ReadOutcome::Refused("the phone wallet's parent differs".to_owned())
        );
        assert_nothing_kept(&ex.m);
    };
    // `hot B 12`: a hand-back `hot C` (Bob's seed) or `hot D` (Carol the Heir's).
    for l in ['C', 'D'] {
        let mut ex = example_at(EXPORT_T);
        assert!(ex.m.set_phone_wallet(true));
        let (_dir, bytes, hbp) = exported(&mut ex);
        let hb = with_hot(
            &handback_for(&bytes, &[], false),
            Some(hot_block(l, 24, 5, "E")),
        );
        put_hb(&ex, &hbp, &hb);
        differs(&mut ex, &hbp);
    }
    // `hot ?` with `hot-parent` Bob (cosigner1, brought as K): a hand-back `hot B` (Alice's).
    let mut ex = example_at(EXPORT_T);
    let bob = seed(ex.b, SeedKind::Cosigner);
    assert!(ex.m.set_seed_make(bob, Make::Existing));
    assert!(ex.m.set_phone_wallet(true));
    assert!(ex.m.set_phone_holder(ex.b));
    let (_dir, bytes, hbp) = exported(&mut ex);
    let hb = with_hot(
        &handback_for(&bytes, &[("cosigner1", 'K')], false),
        Some(hot_block('B', 24, 0, "E")),
    );
    put_hb(&ex, &hbp, &hb);
    differs(&mut ex, &hbp);
    // `hot ?` with two brought seeds: a hand-back `hot L` (Carol the Heir's brought key) is not Bob's.
    let mut ex = example_at(EXPORT_T);
    let bob = seed(ex.b, SeedKind::Cosigner);
    let carol = seed(ex.c, SeedKind::Heir);
    assert!(ex.m.set_seed_make(bob, Make::Existing));
    assert!(ex.m.set_seed_make(carol, Make::Existing));
    assert!(ex.m.set_phone_wallet(true));
    assert!(ex.m.set_phone_holder(ex.b));
    let (_dir, bytes, hbp) = exported(&mut ex);
    let hb = with_hot(
        &handback_for(&bytes, &[("cosigner1", 'K'), ("heir1", 'L')], false),
        Some(hot_block('L', 24, 0, "E")),
    );
    put_hb(&ex, &hbp, &hb);
    differs(&mut ex, &hbp);
    // Its length may differ (ST-HOT-02): `hot B 24` for the plan's `hot B 12` is read.
    let mut ex = example_at(EXPORT_T);
    assert!(ex.m.set_phone_wallet(true));
    let (_dir, _bytes) = hot_read(&mut ex, &[], Some(hot_block('B', 24, 3, "E")));
}

// ---- First-word checks for sitting seeds (architect first-word-checks, walk 11-20 H-7) ----

/// With the hand-back read, Mint waits for no first-word tick.
#[test]
fn w2_mint_needs_no_first_word_tick_for_sitting_seeds() {
    let mut ex = example_at(EXPORT_T);
    let (_dir, _hb) = read_example(&mut ex);
    ex.m.set_sibling_tick(true);
    let (node, _sc) = synced_pair();
    let g = ex.m.mint_gate(&node);
    assert!(g.enabled, "Mint is enabled with no tick: {:?}", g.reason);
}

// ---- Create's finish waits for the exchange (SP-4 item 3, T-EN-03; Claude Sonnet 5.5, claude-sonnet-5-5) ----

/// T-EN-03's text, read from its row in SPEC_screens_plan's table.
fn t_en_03() -> String {
    let spec =
        std::fs::read_to_string(workspace_root().join("design/SPEC_screens_plan.md")).unwrap();
    let row = spec
        .lines()
        .find(|l| l.starts_with("| T-EN-03 | "))
        .expect("the T-EN-03 row");
    row.split(" | ").nth(2).expect("the text cell").to_owned()
}

/// PORT w2_finish_no_phone_wallet_stays_enabled: no phone wallet planned: the finish gate
/// opens on the import alone (3.3.7), with no Mint.
#[test]
fn w2_finish_no_phone_wallet_stays_enabled() {
    let mut ex = example_at(EXPORT_T);
    let (_dir, _hb) = read_example(&mut ex);
    let node = synced_node();
    assert!(ex.m.minted().is_some(), "the import made the card");
    let g = ex.m.finish_gate(&node);
    assert!(g.enabled, "{:?}", g.reason);
}

#[test]
fn w2_finish_node_line_before_exchange() {
    let (mut ex, _dir) = hot_example();
    mint_card(&mut ex, k16_with_addresses());
    assert!(!ex.m.exchange_complete());
    let idle = idle_node();
    let g = ex.m.finish_gate(&idle);
    assert!(!g.enabled);
    let reason = g.reason.expect("a reason");
    assert_ne!(reason, t_en_03(), "the node's line comes first");
    assert_eq!(
        reason,
        refugium_view::restore::check_waits(idle.state().name())
    );
}

#[test]
fn refused_replay_does_not_publish_kit_files() {
    let (mut ex, _dir) = hot_example();
    let node = synced_node();
    mint_card(&mut ex, k16_with_addresses());
    write_i9(&ex, true, None);
    assert_eq!(ex.m.read_closing_result(), ClosingRead::Pass);
    assert!(ex.m.choose_watch(true));
    assert!(ex.m.choose_account(Some(84)));
    assert!(ex.m.finish_gate(&node).enabled);
    let card = ex.m.minted().unwrap().clone();
    let draft = ex.m.to_draft();
    let replay = ex.m.mint_replay().unwrap();
    let path = closing_in_path(&ex);
    std::fs::write(&path, b"previous wallet").unwrap();
    let call = CreateModel::replay_call(&draft, &replay).unwrap();
    let api = CardApi {
        lines: k16_with_addresses(),
    };
    let done = big(|| refugium_view::create::run_replay(call, &api));
    assert!(
        CreateModel::new()
            .replayed(
                &draft,
                &replay,
                done,
                &card.strings.join("\n"),
                &card.digest,
                "wrong kit notes"
            )
            .is_none()
    );
    assert_eq!(std::fs::read(path).unwrap(), b"previous wallet");
}

/// SPEC_w2 §W2-15 keeps `hot.use` and `hot.account`; a reopened item whose exchange was
/// complete keeps it, so Create's finish stays enabled (SP-4 item 3).
#[test]
fn w2_finish_reopen_keeps_exchange() {
    let (mut ex, _dir) = hot_example();
    let node = synced_node();
    mint_card(&mut ex, k16_with_addresses());
    write_i9(&ex, true, None);
    assert_eq!(ex.m.read_closing_result(), ClosingRead::Pass);
    assert!(ex.m.choose_watch(true));
    assert!(ex.m.choose_account(Some(84)));
    assert!(ex.m.finish_gate(&node).enabled);
    let card = ex.m.minted().unwrap().clone();
    let draft = ex.m.to_draft();
    let replay = ex.m.mint_replay().unwrap();
    let notes = ex.m.save_text().unwrap();
    let call = CreateModel::replay_call(&draft, &replay).unwrap();
    let api = CardApi {
        lines: k16_with_addresses(),
    };
    let done = big(|| refugium_view::create::run_replay(call, &api));
    let m2 = CreateModel::new()
        .replayed(
            &draft,
            &replay,
            done,
            &card.strings.join("\n"),
            &card.digest,
            &notes,
        )
        .expect("the reopened item");
    assert!(
        m2.exchange_complete(),
        "the kept exchange survives the reopen"
    );
    let g = m2.finish_gate(&node);
    assert!(g.enabled, "{:?}", g.reason);
}

#[test]
fn custody_follows_seed_sources_and_handback_checks_each_planned_child() {
    let mut ex = example_at(EXPORT_T);
    let path = ex.m.paths(ex.vault)[0];
    all_to(&mut ex.m, Make::Grown);
    let row = ex.m.path_row(path);
    assert!(
        row.contains("Alice, Bob") && row.contains("root alone meets the threshold"),
        "{row}"
    );
    ex.m.set_seed_make(seed(ex.b, SeedKind::Cosigner), Make::Draws);
    assert!(
        ex.m.path_row(path)
            .contains("one additional signature is needed")
    );

    let mut ex = example_at(EXPORT_T);
    let (_dir, _, hb) = exported(&mut ex);
    let incomplete = handback_with(|h| {
        h.roots[0].children.clear();
    });
    put_hb(&ex, &hb, &incomplete);
    assert!(matches!(read_hb(&mut ex, None), ReadOutcome::Refused(_)));
    assert!(ex.m.handback_bytes().is_none());
    put_hb(&ex, &hb, HANDBACK_FIXTURE);
    assert_eq!(read_hb(&mut ex, None), ReadOutcome::Read);
    let mut saved = draft_json(&ex.m);
    saved["sitting"]["handback"] = json!(incomplete);
    assert!(!CreateModel::new().from_draft(&serde_json::to_vec(&saved).unwrap()));
}

/// Export the example and read `text` as its hand-back: what W2-HB-04's `<what differs>` says.
fn refused_for_what_differs(text: &str) -> String {
    let mut ex = example_at(EXPORT_T);
    let (_dir, _bytes, hb) = exported(&mut ex);
    put_hb(&ex, &hb, text);
    let ReadOutcome::Refused(shown) = read_hb(&mut ex, None) else {
        panic!("a hand-back that does not answer the plan was read");
    };
    assert!(ex.m.handback_bytes().is_none());
    // RW-2 (architect-rw2-groupb Q3): on the v2 route the `answers` fragment is the refusal.
    shown
}

#[test]
fn codex_rw_handback_consistency_import_root_count() {
    let extra = handback_with(|h| {
        let mut second = h.roots[0].clone();
        second.number = 2;
        h.roots.push(second);
    });
    assert_eq!(
        refused_for_what_differs(&extra),
        "its number of roots differs from the plan"
    );
}

#[test]
fn codex_rw_handback_consistency_import_child_records() {
    let differs = "root 1's child records differ from its planned keys";
    // A planned child with no child line.
    let missing = handback_with(|h| {
        h.roots[0].children.pop();
    });
    assert_eq!(refused_for_what_differs(&missing), differs);
    // A child line for a fingerprint the planned key B does not have.
    let foreign = handback_with(|h| {
        h.roots[0].children[0].fingerprint = "deadbeef".to_owned();
    });
    assert_eq!(refused_for_what_differs(&foreign), differs);
    // The same letter twice, the other planned child absent.
    let twice = handback_with(|h| {
        let first = h.roots[0].children[0].clone();
        h.roots[0].children[1] = first;
    });
    assert_eq!(refused_for_what_differs(&twice), differs);
    // A key B (and its records) at another fingerprint than its child line.
    let record = handback_with(|h| {
        h.keys[0].fingerprint = "deadbeef".to_owned();
        h.keys[0].records[0].fingerprint = "deadbeef".to_owned();
    });
    assert_eq!(refused_for_what_differs(&record), differs);
}

#[test]
fn s2_extra_child_line_is_refused() {
    let differs = "root 1's child records differ from its planned keys";
    let extra = handback_with(|h| {
        let mut c = h.roots[0].children[0].clone();
        c.letter = 'P';
        h.roots[0].children.push(c);
    });
    assert_eq!(refused_for_what_differs(&extra), differs);
}

/// The example's saved draft with the hand-back replaced by `text` and nothing else changed.
fn draft_with_handback(text: &str) -> Vec<u8> {
    let mut ex = example_at(EXPORT_T);
    let (_dir, _bytes, hb) = exported(&mut ex);
    put_hb(&ex, &hb, HANDBACK_FIXTURE);
    assert_eq!(read_hb(&mut ex, None), ReadOutcome::Read);
    let mut saved = draft_json(&ex.m);
    saved["sitting"]["handback"] = json!(text);
    serde_json::to_vec(&saved).unwrap()
}

#[test]
fn codex_rw_handback_consistency_resume_checks() {
    // The control: the fixture itself resumes.
    assert!(CreateModel::new().from_draft(&draft_with_handback(HANDBACK_FIXTURE)));
    // Each failing hand-back is T14: `from_draft` false (the model is left as it was; no text).
    let refused = |text: &str| {
        let mut m = CreateModel::new();
        let before = m.to_draft();
        let loaded = m.from_draft(&draft_with_handback(text));
        assert_eq!(m.to_draft(), before, "a T14 draft leaves the model alone");
        loaded
    };
    // Another plan's id.
    assert!(!refused(&HANDBACK_FIXTURE.replacen(
        "plan-id 2290d2c2",
        "plan-id 2290d2c3",
        1
    )));
    // Another network.
    assert!(!refused(&HANDBACK_FIXTURE.replacen(
        "network signet",
        "network testnet",
        1
    )));
    // Another plan's digest.
    let sha = sha_hex(PLAN_FIXTURE.as_bytes());
    assert!(!refused(&HANDBACK_FIXTURE.replacen(
        &sha,
        &format!("0{}", &sha[1..]),
        1
    )));
    // Answers another plan: a child record missing (the number of roots and the
    // children are the new checks; the key checks were there before).
    assert!(!refused(&handback_with(|h| {
        h.roots[0].children.clear();
    })));
    assert!(!refused(&handback_with(|h| {
        let mut second = h.roots[0].clone();
        second.number = 2;
        h.roots.push(second);
    })));
}

#[test]
fn creator_photo_receipt_clears_only_the_matching_wallet_recovery_prompts() {
    let mut ex = example_at(EXPORT_T);
    let (_dir, plan, hb) = exported(&mut ex);
    let pending = handback_with(|h| {
        h.roots[0].verified = false;
        h.keys[1].verified = false;
    });
    put_hb(&ex, &hb, &pending);
    assert_eq!(read_hb(&mut ex, None), ReadOutcome::Read);
    let (mut node, sc) = synced_pair();
    mint_ready(&mut ex.m);
    big(|| {
        ex.m.mint(
            &mut node,
            &mut sc.clone(),
            &FixedClock(NOW),
            &refugium_view::create::RealApi,
        )
    })
    .unwrap();
    let input = closing_in_path(&ex);
    let binding = sha_hex(&std::fs::read(&input).unwrap());
    type HolderKit = (String, String, Vec<String>, Vec<String>);
    let (map_hash, groups): (String, Vec<HolderKit>) =
        serde_json::from_slice(&std::fs::read(input.with_extension("holder-kits.json")).unwrap())
            .unwrap();
    assert_eq!(map_hash, binding);
    let cards = ex.m.step5().unwrap().cards;
    assert_eq!(cards.len(), groups.len());
    for (n, (person, role, values, assigned)) in groups.iter().enumerate() {
        assert_eq!(
            *assigned,
            ex.m.seed_rows()
                .into_iter()
                .filter(|r| r.owner == Some(n))
                .map(|r| r.name)
                .collect::<Vec<_>>()
        );
        assert_eq!(*person, cards[n].token);
        assert_eq!(
            role,
            match cards[n].role.as_str() {
                "helper" => "executor",
                "co-signer" => "cosigner",
                r => r,
            }
        );
        let public = ex.m.public_kit(n).unwrap();
        assert_eq!(
            *values,
            public
                .records
                .into_iter()
                .map(|r| match r.seat {
                    Some(j) => format!("@{j}={}", r.value),
                    None => r.value,
                })
                .collect::<Vec<_>>()
        );
    }
    let handback = handback::parse(pending.as_bytes()).unwrap();
    let plan_hash = sha_hex(&plan);
    let root_fps = handback.roots[0]
        .children
        .iter()
        .map(|c| c.fingerprint.as_str())
        .collect::<Vec<_>>()
        .join(",");
    let check = |block: &str, fp: &str| mr_codec::sitting::verify_code(&plan_hash, block, fp);
    let root = check("root 1", &root_fps);
    let key = check("key C", &handback.keys[1].fingerprint);
    let output = closing_out_path(&ex).with_extension("creator-check.json");
    let write = |binding: &str, c: &str| {
        std::fs::write(
            &output,
            serde_json::to_vec(&(
                binding,
                std::collections::BTreeMap::from([("root 1", &root[..]), ("key C", c)]),
            ))
            .unwrap(),
        )
        .unwrap()
    };
    write(&binding, &key);
    assert!(!ex.m.read_creator_check());
    write_i9(&ex, true, None);
    assert_eq!(ex.m.read_closing_result(), ClosingRead::Pass);
    write("a different wallet", &key);
    assert!(!ex.m.read_creator_check());
    write(&binding, "wrong code");
    assert!(!ex.m.read_creator_check());
    assert_eq!(ex.m.plate_warnings().len(), 2);
    write(&binding, &key);
    assert!(ex.m.read_creator_check());
    assert_eq!(
        ex.m.plate_warnings().len(),
        2,
        "a creator photo does not check an engraved plate"
    );
    // The photo is its own status: it proves a backup exists, and marks no plate.
    assert!(ex.m.creator_photo_verified());
    assert!(!ex.m.plate_states().contains_key("key C"));
    assert!(!ex.m.backups_complete());
    mint_other_card(&mut ex, k16_with_addresses());
    assert!(!ex.m.creator_photo_verified());
    assert!(!ex.m.plate_states().contains_key("key C"));
    assert!(!ex.m.plate_warnings().is_empty());
}

/// cx1205 rwa-3: the hand-back read takes at most 1,048,576 bytes. A file of exactly that size
/// reaches the parser; one byte more, a folder or a FIFO is refused with W2-HB-01, nothing kept.
#[test]
fn cx1205_rwa3_handback_cap_edge() {
    const CAP: usize = 1_048_576;
    let mut ex = example_at(EXPORT_T);
    let (_dir, _bytes, hb) = exported(&mut ex);
    // RW-2 (architect-rw2-groupb Q3): the cap applies to the v2 result file; W2_HB_01's text is
    // the result route's refusal (the read error alone), W2_HB_02's the parser's own message.
    // (1) One byte over the cap.
    let mut over = result_for(&ex, HANDBACK_FIXTURE).to_string().into_bytes();
    over.resize(CAP + 1, b'\n');
    std::fs::write(&hb, &over).unwrap();
    assert_eq!(
        ex.m.read_handback(None),
        ReadOutcome::Refused("file is larger than 1,048,576 bytes".to_owned())
    );
    assert_nothing_kept(&ex.m);
    // (2) Exactly the cap: the read passes all the bytes on, and the hand-back inside is refused.
    let bad = HANDBACK_FIXTURE.replacen("networked no\n", "networked no\nbogus x\n", 1);
    let e = handback::parse(bad.as_bytes()).unwrap_err();
    let mut at = result_for(&ex, &bad).to_string().into_bytes();
    at.resize(CAP, b'\n');
    std::fs::write(&hb, &at).unwrap();
    assert_eq!(
        ex.m.read_handback(None),
        ReadOutcome::Refused(e.to_string())
    );
    assert_nothing_kept(&ex.m);
    // (3) A chosen path that is not a regular file (a folder).
    let mut ex = example_at(EXPORT_T);
    let (dir, _bytes, _hb) = exported(&mut ex);
    let folder = dir.0.join("a-folder");
    std::fs::create_dir(&folder).unwrap();
    assert_eq!(
        ex.m.read_handback(Some(&folder)),
        ReadOutcome::Refused("not a regular file".to_owned())
    );
    assert_nothing_kept(&ex.m);
    // (4) On Unix, a FIFO: refused before any open, so the read does not wait for a writer.
    #[cfg(unix)]
    {
        let fifo = dir.0.join("a-fifo");
        let made = std::process::Command::new("mkfifo")
            .arg(&fifo)
            .status()
            .unwrap();
        assert!(made.success(), "mkfifo");
        assert_eq!(
            ex.m.read_handback(Some(&fifo)),
            ReadOutcome::Refused("not a regular file".to_owned())
        );
        assert_nothing_kept(&ex.m);
    }
}

#[test]
fn approved_offline_sitting_reconstructs_public_wallet_before_import() {
    use refugium_view::create::RealApi;
    let mut ex = example();
    all_to(&mut ex.m, Make::Draws);
    ex.m.set_sibling_tick(true);
    let dir = TempDir::new();
    ex.m.choose_sitting_folder(dir.path());
    assert!(matches!(
        ex.m.export_plan(&idle_node(), &RealApi),
        ExportOutcome::Written(_)
    ));
    let tip = refugium_node::node::Tip {
        blocks: 200000,
        mediantime: NOW - 600,
    };
    let path = ex.m.approve_offline_sitting(tip).unwrap();
    let a: serde_json::Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    assert_eq!(a["names"]["creator"], "Alice");
    assert_eq!(CreateModel::offline_request(&a, None).unwrap(), "ready");
    let h = handback_for(ex.m.exported_plan().unwrap(), &[], false);
    let mut duplicate = handback::parse(h.as_bytes()).unwrap();
    duplicate.keys[1].records[0].xpub = duplicate.keys[0].records[0].xpub.clone();
    let duplicate = String::from_utf8(handback::write(&duplicate)).unwrap();
    assert!(
        CreateModel::offline_request(&a, Some(&duplicate))
            .unwrap_err()
            .to_lowercase()
            .contains("same signing public key")
    );
    assert!(ex.m.minted().is_none());
    let packet = v2_result(&a, &h);
    assert_eq!(
        ex.m.import_offline_result(&packet),
        Err(RESULT_CHECK_ASK.to_owned())
    );
    ex.m.confirm_offline_result_check();
    let mut changed = packet.clone();
    changed["core"]["holders"] = serde_json::json!("[]");
    assert!(ex.m.import_offline_result(&changed).is_err());
    assert!(ex.m.import_offline_result(&changed).is_err());
    assert!(ex.m.minted().is_none());
    ex.m.import_offline_result(&packet).unwrap();
    assert_eq!(
        ex.m.minted().unwrap().digest,
        packet["core"]["digest"].as_str().unwrap()
    );
    ex.m.import_offline_result(&packet).unwrap();
    assert!(ex.m.import_offline_result(&changed).is_err());
}

/// Warning F's tick never enters the approval; the sitting's return is accepted all the same, the
/// import keeps the tick, and the card is asked nothing more.
#[test]
fn a_ticked_wallet_goes_through_its_sitting() {
    use refugium_view::create::RealApi;
    let mut ex = example();
    let second = ex.m.add_refuge(Band::Middle).unwrap();
    add_path(&mut ex.m, second, &[ex.a, ex.b], PathKind::Multisig);
    all_to(&mut ex.m, Make::Draws);
    ex.m.set_sibling_tick(true);
    let dir = TempDir::new();
    ex.m.choose_sitting_folder(dir.path());
    assert!(
        !matches!(
            ex.m.export_plan(&idle_node(), &RealApi),
            ExportOutcome::Written(_)
        ),
        "no sitting before the tick"
    );
    ex.m.set_needs_tick(second, true);
    assert!(matches!(
        ex.m.export_plan(&idle_node(), &RealApi),
        ExportOutcome::Written(_)
    ));
    let tip = refugium_node::node::Tip {
        blocks: 200000,
        mediantime: NOW - 600,
    };
    let path = ex.m.approve_offline_sitting(tip).unwrap();
    let a: serde_json::Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    assert!(a["configuration"].get("needs_ticked").is_none());
    let h = handback_for(ex.m.exported_plan().unwrap(), &[], false);
    let packet = v2_result(&a, &h);
    assert_eq!(
        ex.m.import_offline_result(&packet),
        Err(RESULT_CHECK_ASK.to_owned())
    );
    ex.m.confirm_offline_result_check();
    ex.m.import_offline_result(&packet).unwrap();
    assert!(ex.m.minted().is_some(), "the card came");
    assert!(ex.m.needs_tick(second).unwrap().ticked);
    assert_eq!(ex.m.refuges_gate().reason, None);
}

// ---- rw#257 fold (Brian 2026-12-06): approval locks, chain reference, photo, edits ----

/// Brian 12-06 (stale approval): a retained approval keeps its tip and locks; a later tip
/// typed or pre-filled from the node never silently replaces it.
#[test]
fn retained_offline_approval_keeps_its_tip_and_locks() {
    use refugium_view::create::RealApi;
    let mut ex = example();
    let d = person(&mut ex.m, "Dave", &[Role::Heir]);
    add_path(&mut ex.m, ex.vault, &[d], PathKind::SecondaryHeir);
    all_to(&mut ex.m, Make::Draws);
    ex.m.set_sibling_tick(true);
    let dir = TempDir::new();
    ex.m.choose_sitting_folder(dir.path());
    assert!(matches!(
        ex.m.export_plan(&idle_node(), &RealApi),
        ExportOutcome::Written(_)
    ));
    let first = Tip {
        blocks: 200_000,
        mediantime: NOW - 600,
    };
    let v1 = ex.m.preview_offline_sitting(first).unwrap();
    ex.m.accept_offline_preview(&v1).unwrap();
    let a1 = ex.m.retained_offline_approval().unwrap().clone();
    assert!(
        a1["policy"].as_str().unwrap().contains("after("),
        "an absolute lock"
    );
    // Re-opened later: the guide pre-fills the node's newer tip and the creator approves again.
    let later = Tip {
        blocks: 200_150,
        mediantime: NOW + 90_000,
    };
    assert!(
        ex.m.preview_offline_sitting(later).is_err(),
        "a different reference must be refused before accepting a new preview"
    );
    assert_eq!(
        ex.m.retained_offline_approval(),
        Some(&a1),
        "a retained approval's tip and absolute locks changed without an explicit replacement"
    );
    // The same reference launches the same sitting again.
    assert_eq!(ex.m.preview_offline_sitting(first).unwrap(), a1);
}

/// A rig with a secondary heir (an absolute lock), exported, nothing approved.
fn offline_rig() -> (Ex, TempDir) {
    use refugium_view::create::RealApi;
    let mut ex = example();
    let d = person(&mut ex.m, "Dave", &[Role::Heir]);
    add_path(&mut ex.m, ex.vault, &[d], PathKind::SecondaryHeir);
    all_to(&mut ex.m, Make::Draws);
    ex.m.set_sibling_tick(true);
    let dir = TempDir::new();
    ex.m.choose_sitting_folder(dir.path());
    assert!(matches!(
        ex.m.export_plan(&idle_node(), &RealApi),
        ExportOutcome::Written(_)
    ));
    (ex, dir)
}

fn utc(secs: u64) -> String {
    chrono::DateTime::from_timestamp(i64::try_from(secs).unwrap(), 0)
        .unwrap()
        .format("%Y-%m-%d %H:%M UTC")
        .to_string()
}

/// Brian 12-06 ruling 1: the user may change an approved tip, but only by an explicit action,
/// with a LOUD notice naming each lock change and that old backups cannot be imported.
#[test]
fn retained_offline_approval_changes_only_by_the_explicit_action() {
    let (mut ex, _dir) = offline_rig();
    let first = Tip {
        blocks: 200_000,
        mediantime: NOW - 600,
    };
    let later = Tip {
        blocks: 200_150,
        mediantime: NOW + 90_000,
    };
    let v1 = ex.m.preview_offline_sitting(first).unwrap();
    ex.m.accept_offline_preview(&v1).unwrap();
    let a1 = ex.m.retained_offline_approval().unwrap().clone();
    // Nothing nudges: the approval's own reference is just the approval.
    assert!(ex.m.offline_replacement_notice(&a1).is_none());
    // A different tip is refused and names the approved reference.
    let err = ex.m.preview_offline_sitting(later).unwrap_err();
    assert!(err.contains("200000"), "{err}");
    assert!(err.contains(&utc(NOW - 600)), "{err}");
    // The explicit action sets the approval aside; nothing is lost until a new one is approved.
    ex.m.discard_offline_approval().unwrap();
    assert!(ex.m.retained_offline_approval().is_none());
    assert!(ex.m.offline_approval_superseded());
    let v2 = ex.m.preview_offline_sitting(later).unwrap();
    let notice = ex.m.offline_replacement_notice(&v2).expect("a loud notice");
    for want in ["305120", "305270", "cannot be imported", "200000", "200150"] {
        assert!(notice.contains(want), "{want}: {notice}");
    }
    ex.m.accept_offline_preview(&v2).unwrap();
    assert_eq!(ex.m.retained_offline_approval().unwrap()["height"], 200_150);
    assert!(!ex.m.offline_approval_superseded());
}

/// The explicit action can be taken back before a new approval exists.
#[test]
fn set_aside_offline_approval_can_be_kept() {
    let (mut ex, _dir) = offline_rig();
    let first = Tip {
        blocks: 200_000,
        mediantime: NOW - 600,
    };
    let v1 = ex.m.preview_offline_sitting(first).unwrap();
    ex.m.accept_offline_preview(&v1).unwrap();
    let a1 = ex.m.retained_offline_approval().unwrap().clone();
    ex.m.discard_offline_approval().unwrap();
    // Closing the wallet now does not lose the approval: the draft still holds it.
    let draft: serde_json::Value = serde_json::from_slice(&ex.m.to_draft()).unwrap();
    assert_eq!(draft["sitting"]["offline_approval"], a1);
    assert!(ex.m.keep_earlier_offline_approval());
    assert_eq!(ex.m.retained_offline_approval(), Some(&a1));
    assert!(!ex.m.offline_approval_superseded());
    assert!(!ex.m.keep_earlier_offline_approval());
}

/// An approval that was imported, or none at all, has nothing to set aside.
#[test]
fn nothing_to_set_aside_without_a_pending_approval() {
    let (mut ex, _dir) = offline_rig();
    assert!(ex.m.discard_offline_approval().is_err());
}

fn tip_at(blocks: u64, mediantime: u64) -> Tip {
    Tip { blocks, mediantime }
}

/// Brian 12-06 (chain-tip ruling, desktop part; mr#278 ruling 2): a typed value that
/// contradicts a synced node is not believed silently; the date is shown as a date.
#[test]
fn typed_height_below_the_node_asks_if_it_is_a_typing_mistake() {
    let node = tip_at(200_000, NOW - 600);
    let q = CreateModel::typing_doubt(tip_at(199_990, NOW - 600), node).expect("asks");
    assert!(q.contains("typing mistake"), "{q}");
    assert!(q.contains("200000") && q.contains("199990"), "{q}");
    assert!(q.contains(&utc(NOW - 600)), "{q}");
    assert!(!q.contains(&(NOW - 600).to_string()), "no raw seconds: {q}");
}

#[test]
fn typed_date_before_the_node_asks_if_it_is_a_typing_mistake() {
    let node = tip_at(200_000, NOW - 600);
    // Five hours earlier, the same height: the height fits (30 blocks off), the date does not.
    let q = CreateModel::typing_doubt(tip_at(200_000, NOW - 600 - 18_000), node).expect("asks");
    assert!(q.contains("typing mistake"), "{q}");
    assert!(q.contains(&utc(NOW - 600 - 18_000)), "{q}");
}

#[test]
fn typed_height_and_date_that_disagree_ask_if_it_is_a_typing_mistake() {
    let node = tip_at(200_000, NOW - 600);
    // 5000 blocks later but the same hour.
    assert!(CreateModel::typing_doubt(tip_at(205_000, NOW - 600), node).is_some());
    // One day later (about 144 blocks) but 1000 blocks on.
    assert!(CreateModel::typing_doubt(tip_at(201_000, NOW - 600 + 86_400), node).is_some());
    // Twenty percent of 1000 expected blocks is 200: 250 off asks, 150 off does not.
    assert!(CreateModel::typing_doubt(tip_at(201_250, NOW - 600 + 600_000), node).is_some());
    assert!(CreateModel::typing_doubt(tip_at(201_150, NOW - 600 + 600_000), node).is_none());
}

#[test]
fn typed_values_that_fit_the_node_do_not_ask() {
    let node = tip_at(200_000, NOW - 600);
    assert!(CreateModel::typing_doubt(node, node).is_none());
    // A day later and its 144 blocks, a few blocks either way.
    assert!(CreateModel::typing_doubt(tip_at(200_150, NOW - 600 + 86_400), node).is_none());
    assert!(CreateModel::typing_doubt(tip_at(200_040, NOW - 600 + 86_400), node).is_none());
}

/// The approval records where its chain reference came from, and a contradicting typed
/// value goes in only after the creator said it is no typing mistake.
#[test]
fn approval_records_where_the_chain_reference_came_from() {
    use refugium_view::create::sitting::ChainRef;
    let (mut ex, _dir) = offline_rig();
    let node = tip_at(200_000, NOW - 600);
    // The synced node's own values: from the node.
    let a =
        ex.m.preview_offline_chain(&ChainRef {
            tip: node,
            node: Some(node),
            typing_confirmed: false,
        })
        .unwrap();
    assert_eq!(a["tip_source"], "node");
    assert!(a.get("node_height").is_none());
    // No synced node: typed, and nothing was checked against a node.
    let a =
        ex.m.preview_offline_chain(&ChainRef {
            tip: node,
            node: None,
            typing_confirmed: false,
        })
        .unwrap();
    assert_eq!(a["tip_source"], "typed");
    assert!(a.get("node_height").is_none());
    // MOH A6: the page's typed height and date make the typed reference, at noon UTC of the date.
    let page = refugium_view::create::approve::a6_check(
        mr_codec::Network::Signet,
        "199,000",
        "2026-12-13",
        None,
        true,
    );
    let a =
        ex.m.preview_offline_chain(&ChainRef {
            tip: page.tip.expect("a readable height and date"),
            node: None,
            typing_confirmed: false,
        })
        .unwrap();
    assert_eq!(a["tip_source"], "typed");
    assert_eq!(a["height"], 199_000);
    assert_eq!(
        a["median_time"].as_u64().unwrap() % 86_400,
        43_200,
        "noon UTC"
    );
    // Typed against a synced node, contradicting it: asked first.
    let typed = tip_at(199_000, NOW - 600);
    let ask = ChainRef {
        tip: typed,
        node: Some(node),
        typing_confirmed: false,
    };
    let err = ex.m.preview_offline_chain(&ask).unwrap_err();
    assert!(err.contains("typing mistake"), "{err}");
    let sure = ChainRef {
        typing_confirmed: true,
        ..ask
    };
    let a = ex.m.preview_offline_chain(&sure).unwrap();
    assert_eq!(a["tip_source"], "typed");
    assert_eq!(a["height"], 199_000);
    assert_eq!(a["node_height"], 200_000);
    assert_eq!(a["node_median_time"], NOW - 600);
    assert_eq!(a["typing_confirmed"], true);
    // The confirmed approval is accepted, and the offline side recomputes it.
    let mut ex = ex;
    ex.m.accept_offline_preview(&a).unwrap();
    let kept = ex.m.retained_offline_approval().unwrap().clone();
    assert_eq!(kept, a);
    assert_eq!(CreateModel::offline_request(&kept, None).unwrap(), "ready");
    // A forged source is refused offline.
    let mut forged = kept.clone();
    forged["tip_source"] = serde_json::json!("node");
    assert!(CreateModel::offline_request(&forged, None).is_err());
    // The loud text shows the date and the source, never raw seconds.
    let text = CreateModel::describe_chain_reference(&kept);
    assert!(
        text.contains("199000") && text.contains(&utc(NOW - 600)),
        "{text}"
    );
    assert!(text.contains("typed by you"), "{text}");
    assert!(!text.contains(&(NOW - 600).to_string()), "{text}");
}

/// Brian 12-06 ruling 2: edits keep a launched, not-yet-imported approval; a new approval needs
/// the explicit discard; the import refuses until the edit is undone.
#[test]
fn edit_after_offline_approval_does_not_silently_drop_it() {
    use refugium_view::create::RealApi;
    let mut ex = example();
    all_to(&mut ex.m, Make::Draws);
    ex.m.set_sibling_tick(true);
    let dir = TempDir::new();
    ex.m.choose_sitting_folder(dir.path());
    assert!(matches!(
        ex.m.export_plan(&idle_node(), &RealApi),
        ExportOutcome::Written(_)
    ));
    let tip = Tip {
        blocks: 200_000,
        mediantime: NOW - 600,
    };
    let v = ex.m.preview_offline_sitting(tip).unwrap();
    ex.m.accept_offline_preview(&v).unwrap();
    let approval = ex.m.retained_offline_approval().unwrap().clone();
    let result = ex.m.offline_return_path().unwrap();
    // Back at the desktop while the sitting runs: fix a typo in a name.
    ex.m.set_person_name(ex.b, "Robert");
    assert_eq!(
        ex.m.retained_offline_approval(),
        Some(&approval),
        "the approval of a launched sitting was dropped by an edit"
    );
    assert_eq!(ex.m.offline_return_path(), Some(result));
}

#[test]
fn edit_after_offline_approval_refuses_the_import_until_it_is_undone() {
    let (mut ex, _dir) = offline_rig();
    let tip = tip_at(200_000, NOW - 600);
    let v = ex.m.preview_offline_sitting(tip).unwrap();
    ex.m.accept_offline_preview(&v).unwrap();
    let a = ex.m.retained_offline_approval().unwrap().clone();
    let h = handback_for(ex.m.exported_plan().unwrap(), &[], false);
    let packet = v2_result(&a, &h);
    ex.m.set_sibling_tick(true);
    ex.m.set_person_name(ex.b, "Robert");
    let err = ex.m.import_offline_result(&packet).unwrap_err();
    assert!(err.contains("settings changed after approval"), "{err}");
    assert!(ex.m.minted().is_none());
    // A new approval of the edited settings is not made by pressing Next again.
    let err = ex.m.preview_offline_sitting(tip).unwrap_err();
    assert!(err.contains("changed after"), "{err}");
    assert_eq!(ex.m.retained_offline_approval(), Some(&a));
    // Undone: the same result imports once the holder compared its result check.
    ex.m.set_person_name(ex.b, "Bob");
    assert_eq!(
        ex.m.import_offline_result(&packet),
        Err(RESULT_CHECK_ASK.to_owned())
    );
    ex.m.confirm_offline_result_check();
    ex.m.import_offline_result(&packet).unwrap();
    assert!(ex.m.minted().is_some());
}

#[test]
fn edit_after_offline_approval_needs_the_explicit_action_for_a_new_one() {
    use refugium_view::create::RealApi;
    let (mut ex, _dir) = offline_rig();
    let tip = tip_at(200_000, NOW - 600);
    let v = ex.m.preview_offline_sitting(tip).unwrap();
    ex.m.accept_offline_preview(&v).unwrap();
    let a = ex.m.retained_offline_approval().unwrap().clone();
    // An edit that changes the plan itself: one more heir with her own seat.
    let eve = person(&mut ex.m, "Eve", &[Role::Heir]);
    add_path(&mut ex.m, ex.vault, &[eve], PathKind::SecondaryHeir);
    all_to(&mut ex.m, Make::Draws);
    ex.m.set_sibling_tick(true);
    // The held approval blocks a silent re-export of the changed plan.
    assert!(matches!(
        ex.m.export_plan(&idle_node(), &RealApi),
        ExportOutcome::Refused(_)
    ));
    assert_eq!(ex.m.retained_offline_approval(), Some(&a));
    ex.m.discard_offline_approval().unwrap();
    assert!(matches!(
        ex.m.export_plan(&idle_node(), &RealApi),
        ExportOutcome::Written(_)
    ));
    let v2 = ex.m.preview_offline_sitting(tip).unwrap();
    let notice = ex.m.offline_replacement_notice(&v2).expect("a loud notice");
    assert!(notice.contains("cannot be imported"), "{notice}");
    ex.m.accept_offline_preview(&v2).unwrap();
    assert_ne!(ex.m.retained_offline_approval(), Some(&a));
}

/// Brian 12-06 ruling 3: the creator's photo is proof a backup exists, in its own status; it
/// asks once whether another backup (the plate set) should be verified, and a no is kept.
#[test]
fn creator_photo_status_asks_once_for_another_backup_check() {
    let mut ex = example_at(EXPORT_T);
    let (_dir, plan, hb) = exported(&mut ex);
    let pending = handback_with(|h| {
        h.roots[0].verified = false;
        h.keys[1].verified = false;
    });
    put_hb(&ex, &hb, &pending);
    assert_eq!(read_hb(&mut ex, None), ReadOutcome::Read);
    let (mut node, sc) = synced_pair();
    mint_ready(&mut ex.m);
    big(|| {
        ex.m.mint(
            &mut node,
            &mut sc.clone(),
            &FixedClock(NOW),
            &refugium_view::create::RealApi,
        )
    })
    .unwrap();
    let input = closing_in_path(&ex);
    let binding = sha_hex(&std::fs::read(&input).unwrap());
    let handback = handback::parse(pending.as_bytes()).unwrap();
    let plan_hash = sha_hex(&plan);
    let root_fps = handback.roots[0]
        .children
        .iter()
        .map(|c| c.fingerprint.as_str())
        .collect::<Vec<_>>()
        .join(",");
    let root = verify_code(&plan_hash, "root 1", &root_fps);
    let key = verify_code(&plan_hash, "key C", &handback.keys[1].fingerprint);
    write_i9(&ex, true, None);
    assert_eq!(ex.m.read_closing_result(), ClosingRead::Pass);
    let output = closing_out_path(&ex).with_extension("creator-check.json");
    std::fs::write(
        &output,
        serde_json::to_vec(&(
            &binding,
            std::collections::BTreeMap::from([("root 1", &root[..]), ("key C", &key[..])]),
        ))
        .unwrap(),
    )
    .unwrap();
    assert!(!ex.m.creator_photo_verified());
    assert!(ex.m.more_backup_check_offer().is_none());
    assert!(ex.m.read_creator_check());
    assert!(ex.m.creator_photo_verified());
    let offer = ex.m.more_backup_check_offer().expect("asks once");
    assert!(offer.contains("plate"), "{offer}");
    assert!(offer.contains("backup"), "{offer}");
    assert_eq!(ex.m.plate_warnings().len(), 2, "the photo checks no plate");
    // The no is remembered, also across a re-read of the receipt and a saved draft.
    ex.m.answer_more_backup_check(false);
    assert!(ex.m.more_backup_check_offer().is_none());
    assert!(ex.m.read_creator_check());
    assert!(ex.m.more_backup_check_offer().is_none(), "asked again");
    let draft: serde_json::Value = serde_json::from_slice(&ex.m.to_draft()).unwrap();
    assert_eq!(draft["sitting"]["photo_offer"], "no");
    assert!(draft["sitting"]["creator_photo"].is_string());
    assert_eq!(ex.m.plate_warnings().len(), 2);
}

// ---- rw-s2 review (Sonnet 5.5): the finalizer's tip, the import's packet equality, the approval check ----

/// rw-s2 review: the approved height and median time are what the offline finalizer mints at.
/// A "not before N blocks" heir path makes the minted card depend on the tip; the second tip must change it,
/// and the card at the approved tip must be the one the approval's own tip gives.
fn finalized_at(tip: Tip) -> serde_json::Value {
    use refugium_view::create::RealApi;
    use refugium_view::create::menu::path::{Field, NbMode};
    let mut ex = example();
    let (vault, e) = (ex.vault, person(&mut ex.m, "Eve", &[Role::Heir]));
    add_path(&mut ex.m, vault, &[e], PathKind::SecondaryHeir);
    let p = *ex.m.paths(vault).last().unwrap();
    ex.m.set_nb_on(p, true);
    ex.m.set_nb_mode(p, NbMode::Blocks);
    ex.m.set_field(p, Field::NotBefore, "70000");
    all_to(&mut ex.m, Make::Draws);
    ex.m.set_sibling_tick(true);
    let dir = TempDir::new();
    ex.m.choose_sitting_folder(dir.path());
    let out = ex.m.export_plan(&idle_node(), &RealApi);
    assert!(
        matches!(out, ExportOutcome::Written(_)),
        "{out:?} {:?}",
        ex.m.field_refusal(p, Field::NotBefore)
    );
    let path = ex.m.approve_offline_sitting(tip).unwrap();
    let a: serde_json::Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    let h = handback_for(ex.m.exported_plan().unwrap(), &[], false);
    CreateModel::offline_request(&a, Some(&h)).unwrap()["core"].clone()
}

#[test]
fn offline_finalizer_mints_at_the_approved_tip() {
    let t1 = Tip {
        blocks: 200000,
        mediantime: NOW - 600,
    };
    let t2 = Tip {
        blocks: 205000,
        mediantime: NOW - 600,
    };
    let (p1, p2) = (finalized_at(t1), finalized_at(t2));
    assert_ne!(
        p1["card"], p2["card"],
        "the card follows the approved height"
    );
    // Golden: the card at the approved tip t1, minted once by the unplanted code.
    assert_eq!(p1["digest"], GOLDEN_T1, "{}", p1["digest"]);
    assert_eq!(p2["digest"], GOLDEN_T2, "{}", p2["digest"]);
}
const GOLDEN_T1: &str = "eabed3d7ef5a3ca8";
const GOLDEN_T2: &str = "9dfacb8863978297";

/// rw-s2 review: the desktop import accepts only the packet it reproduces itself, field by field.
fn import_rig(tip_blocks: u64) -> (Ex, TempDir, serde_json::Value) {
    use refugium_view::create::RealApi;
    let mut ex = example();
    all_to(&mut ex.m, Make::Draws);
    ex.m.set_sibling_tick(true);
    let dir = TempDir::new();
    ex.m.choose_sitting_folder(dir.path());
    assert!(matches!(
        ex.m.export_plan(&idle_node(), &RealApi),
        ExportOutcome::Written(_)
    ));
    let tip = Tip {
        blocks: tip_blocks,
        mediantime: NOW - 600,
    };
    let path = ex.m.approve_offline_sitting(tip).unwrap();
    let a: serde_json::Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    let h = handback_for(ex.m.exported_plan().unwrap(), &[], false);
    let packet = v2_result(&a, &h);
    (ex, dir, packet)
}

fn try_import(ex: &mut CreateModel, packet: &serde_json::Value) -> Result<(), String> {
    match ex.import_offline_result(packet) {
        Err(e) if e == RESULT_CHECK_ASK => {
            ex.confirm_offline_result_check();
            ex.import_offline_result(packet)
        }
        other => other,
    }
}

#[test]
fn offline_import_refuses_every_changed_or_extra_field() {
    let (mut ex, _d, packet) = import_rig(200000);
    for key in [
        "format",
        "approval",
        "handback",
        "digest",
        "card",
        "closing",
        "inventory",
        "holders",
    ] {
        let mut changed = packet.clone();
        changed["core"][key] = match &packet["core"][key] {
            serde_json::Value::Array(v) => {
                let mut v = v.clone();
                v.reverse();
                v.push(serde_json::json!("mr1changed"));
                serde_json::Value::Array(v)
            }
            v => serde_json::json!(format!("{}x", v.as_str().unwrap())),
        };
        assert!(
            try_import(&mut ex.m, &changed).is_err(),
            "changed {key} was accepted"
        );
        assert!(ex.m.minted().is_none(), "{key}");
    }
    for key in [
        "seed",
        "words",
        "ms1",
        "xprv",
        "passphrase",
        "verified_seats",
    ] {
        let mut extra = packet.clone();
        extra["core"][key] = serde_json::json!("abandon abandon about");
        assert!(
            try_import(&mut ex.m, &extra).is_err(),
            "extra {key} was accepted"
        );
        assert!(ex.m.minted().is_none(), "{key}");
    }
    let mut dropped = packet.clone();
    dropped["core"].as_object_mut().unwrap().remove("inventory");
    assert!(try_import(&mut ex.m, &dropped).is_err());
    try_import(&mut ex.m, &packet).unwrap();
}

#[test]
fn offline_import_refuses_another_wallets_result() {
    let (mut ex, _d, _own) = import_rig(200000);
    let (_other, _d2, theirs) = import_rig(200001);
    assert_ne!(_own["core"]["approval"], theirs["core"]["approval"]);
    assert!(try_import(&mut ex.m, &theirs).is_err());
    assert!(ex.m.minted().is_none());
}

/// rw-s2 review: the offline side refuses an approval that is not exactly what the desktop built.
#[test]
fn offline_request_refuses_a_changed_approval() {
    let (ex, _d, packet) = import_rig(200000);
    let a = ex.m.retained_offline_approval().unwrap().clone();
    let h = packet["core"]["handback"].as_str().unwrap();
    for (key, value) in [
        ("network", json!("testnet4")),
        ("network", json!("main")),
        ("policy", json!("tampered")),
        ("kits", json!([])),
    ] {
        let mut changed = a.clone();
        changed[key] = value;
        assert!(
            CreateModel::offline_request(&changed, None).is_err(),
            "{key}"
        );
        assert!(
            CreateModel::offline_request(&changed, Some(h)).is_err(),
            "{key}"
        );
    }
    assert_eq!(CreateModel::offline_request(&a, None).unwrap(), "ready");
}

// ---- Brian 2026-12-08: the holder never types a hash (architect-handback-no-typed-hash-1208) ----

const RESULT_CHECK_ASK: &str = "The wallet from the offline sitting is here and matches this approval. Compare its result check with the one on the offline sitting's last screen.";

/// The result check of `packet`: the first 16 hex of SHA-256 of its JSON, in four groups.
fn result_check_of(packet: &serde_json::Value) -> String {
    use sha2::Digest;
    let id = format!(
        "{:x}",
        sha2::Sha256::digest(packet["core"].to_string().as_bytes())
    );
    format!("{} {} {} {}", &id[0..4], &id[4..8], &id[8..12], &id[12..16])
}

/// RC-1: a result that passes every automatic check waits for the holder's comparison (a
/// press, no typing), and the import then runs.
#[test]
fn rc1_offline_result_waits_for_the_compared_result_check() {
    let (mut ex, _d, packet) = import_rig(200000);
    assert_eq!(ex.m.offline_result_check(), None);
    assert_eq!(
        ex.m.import_offline_result(&packet),
        Err(RESULT_CHECK_ASK.to_owned())
    );
    assert!(ex.m.minted().is_none());
    let (cin, _) = ex.m.sit_command().unwrap().closing.unwrap();
    for f in [
        cin.with_extension("kits.json"),
        cin.with_extension("holder-kits.json"),
        cin.clone(),
    ] {
        assert!(
            !f.exists(),
            "{} was published before the comparison",
            f.display()
        );
    }
    assert_eq!(ex.m.offline_result_check(), Some(result_check_of(&packet)));
    ex.m.confirm_offline_result_check();
    ex.m.import_offline_result(&packet).unwrap();
    assert_eq!(
        ex.m.minted().unwrap().digest,
        packet["core"]["digest"].as_str().unwrap()
    );
    assert_eq!(ex.m.offline_result_check(), None);
}

/// RC-2: a confirmation covers only the result it was shown for: another self-consistent
/// result for the same approval asks again, with its own check.
#[test]
fn rc2_a_confirmed_result_check_covers_only_its_own_result() {
    let (mut ex, _d, packet) = import_rig(200000);
    let a = ex.m.retained_offline_approval().unwrap().clone();
    let h = packet["core"]["handback"].as_str().unwrap();
    let h2 = h.replace("made-by mr-sitting 0.1.0", "made-by mr-sitting 0.1.1");
    assert_ne!(h2, h);
    let other = v2_result(&a, &h2);
    assert_ne!(result_check_of(&other), result_check_of(&packet));
    assert!(ex.m.import_offline_result(&packet).is_err());
    ex.m.confirm_offline_result_check();
    assert_eq!(
        ex.m.import_offline_result(&other),
        Err(RESULT_CHECK_ASK.to_owned())
    );
    assert!(ex.m.minted().is_none());
    assert_eq!(ex.m.offline_result_check(), Some(result_check_of(&other)));
}

/// A private folder standing for `$XDG_RUNTIME_DIR`.
#[cfg(unix)]
fn private_run(d: &TempDir) -> PathBuf {
    use std::os::unix::fs::PermissionsExt;
    let run = d.0.join("run");
    std::fs::create_dir(&run).unwrap();
    std::fs::set_permissions(&run, std::fs::Permissions::from_mode(0o700)).unwrap();
    run
}

/// The mark mr-sitting leaves in the runtime folder when it delivers `packet` on this computer:
/// `refugium-result-<approval>.sha256` holding the result's SHA-256.
#[cfg(unix)]
fn mark_delivered(run: &std::path::Path, ex: &CreateModel, packet: &serde_json::Value) {
    use sha2::Digest;
    let name = ex.offline_return_path().unwrap().with_extension("sha256");
    let id = sha2::Sha256::digest(packet["core"].to_string().as_bytes());
    std::fs::write(run.join(name.file_name().unwrap()), format!("{id:x}\n")).unwrap();
}

/// RC-3: a result mr-sitting delivered on this computer (its mark in this session's private
/// runtime folder names this approval and this exact result) is read at the return path with no
/// comparison: one computer, one source.
#[cfg(unix)]
#[test]
fn rc3_a_result_delivered_here_is_read_by_itself() {
    let (mut ex, d, packet) = import_rig(200000);
    let run = private_run(&d);
    mark_delivered(&run, &ex.m, &packet);
    ex.m.set_runtime_dir(Some(run));
    std::fs::write(ex.m.offline_return_path().unwrap(), packet.to_string()).unwrap();
    assert_eq!(ex.m.read_handback(None), ReadOutcome::Read);
    assert_eq!(
        ex.m.minted().unwrap().digest,
        packet["core"]["digest"].as_str().unwrap()
    );
}

/// RC-4: a result file the holder chose elsewhere is compared even when marked delivered here.
#[cfg(unix)]
#[test]
fn rc4_a_chosen_result_file_is_still_compared() {
    let (mut ex, d, packet) = import_rig(200000);
    let run = private_run(&d);
    mark_delivered(&run, &ex.m, &packet);
    ex.m.set_runtime_dir(Some(run));
    let chosen = d.0.join("copied-result.json");
    std::fs::write(&chosen, packet.to_string()).unwrap();
    assert_eq!(
        ex.m.read_handback(Some(&chosen)),
        ReadOutcome::Refused(RESULT_CHECK_ASK.to_owned())
    );
    assert!(ex.m.minted().is_none());
}

/// RC-9 (s1 M-2): a read that fails before the import clears the waiting result check, so step 5
/// never shows an earlier file's check and button beside another refusal.
#[test]
fn rc9_a_failed_read_clears_the_waiting_result_check() {
    let (mut ex, d, packet) = import_rig(200000);
    std::fs::write(ex.m.offline_return_path().unwrap(), packet.to_string()).unwrap();
    assert_eq!(
        ex.m.read_handback(None),
        ReadOutcome::Refused(RESULT_CHECK_ASK.to_owned())
    );
    assert_eq!(ex.m.offline_result_check(), Some(result_check_of(&packet)));
    let broken = d.0.join("broken-result.json");
    std::fs::write(&broken, "{").unwrap();
    assert_eq!(
        ex.m.read_handback(Some(&broken)),
        ReadOutcome::Refused("Expected the complete offline result JSON file.".to_owned())
    );
    assert_eq!(ex.m.offline_result_check(), None);
}

/// RC-10 (in place of s2 I-2's row): a mark vouches for its one result only: another result for
/// the same approval (the sitting run again on another computer, a swapped drive) is compared.
#[cfg(unix)]
#[test]
fn rc10_a_mark_vouches_only_for_its_own_result() {
    let (mut ex, d, packet) = import_rig(200000);
    let a = ex.m.retained_offline_approval().unwrap().clone();
    let h = packet["core"]["handback"].as_str().unwrap();
    let h2 = h.replace("made-by mr-sitting 0.1.0", "made-by mr-sitting 0.1.1");
    let other = v2_result(&a, &h2);
    assert_ne!(result_check_of(&other), result_check_of(&packet));
    let run = private_run(&d);
    mark_delivered(&run, &ex.m, &other);
    ex.m.set_runtime_dir(Some(run));
    std::fs::write(ex.m.offline_return_path().unwrap(), packet.to_string()).unwrap();
    assert_eq!(
        ex.m.read_handback(None),
        ReadOutcome::Refused(RESULT_CHECK_ASK.to_owned())
    );
    assert!(ex.m.minted().is_none());
    assert_eq!(ex.m.offline_result_check(), Some(result_check_of(&packet)));
}

/// RC-11: a mark in a folder other users can write proves nothing about this computer's sitting.
#[cfg(unix)]
#[test]
fn rc11_a_mark_in_a_shared_folder_is_not_trusted() {
    use std::os::unix::fs::PermissionsExt;
    let (mut ex, d, packet) = import_rig(200000);
    let run = private_run(&d);
    std::fs::set_permissions(&run, std::fs::Permissions::from_mode(0o1777)).unwrap();
    mark_delivered(&run, &ex.m, &packet);
    ex.m.set_runtime_dir(Some(run));
    std::fs::write(ex.m.offline_return_path().unwrap(), packet.to_string()).unwrap();
    assert_eq!(
        ex.m.read_handback(None),
        ReadOutcome::Refused(RESULT_CHECK_ASK.to_owned())
    );
    assert!(ex.m.minted().is_none());
}

/// 4.1: the approval's configuration is a schema 6 draft; its plan has no `record-seed` block;
/// the phone wallet's plate is on (`hot-plate yes`).
#[test]
fn rv_approval_embeds_schema5_without_record_seed() {
    use refugium_view::create::RealApi;
    let mut ex = example();
    all_to(&mut ex.m, Make::Draws);
    ex.m.set_sibling_tick(true);
    assert!(ex.m.set_phone_wallet(true));
    let dir = TempDir::new();
    ex.m.choose_sitting_folder(dir.path());
    assert!(matches!(
        ex.m.export_plan(&idle_node(), &RealApi),
        ExportOutcome::Written(_)
    ));
    let tip = Tip {
        blocks: 200_000,
        mediantime: NOW - 600,
    };
    let v = ex.m.preview_offline_sitting(tip).unwrap();
    ex.m.accept_offline_preview(&v).unwrap();
    let a = ex.m.retained_offline_approval().unwrap().clone();
    assert_eq!(a["configuration"]["schema"], json!(6));
    let plan = a["plan"].as_str().unwrap();
    assert!(!plan.contains("record-seed"), "{plan}");
    assert!(plan.contains("hot-plate yes"), "{plan}");
    assert_eq!(a["configuration"]["sitting"]["hot"]["plate"], json!(true));
    assert!(!a["configuration"].to_string().contains("elsewhere"));
}

// ---- restored from 12e93ea5 (RW-1 port) ----

/// Derive two receive and two change addresses independently for each restored key set.
fn journey_addresses(cards: Vec<String>, keys: Vec<String>, checks: &[String]) -> Vec<String> {
    use mr_codec::api::{
        AddressRequest, FirstReceivableEpochRequest, KeyRequest, ScriptedIo, SeatCheckRequest,
        TipRequest,
    };
    let tip = TipRequest {
        height: 200_000,
        time: (NOW - 600) as u32,
        accept_tip: false,
    };
    let mut io = ScriptedIo::new("");
    let epoch = mr_codec::api::first_receivable_epoch(
        FirstReceivableEpochRequest {
            card: cards.clone(),
            tip,
            ..Default::default()
        },
        MrNetwork::Signet,
        &mut io,
    )
    .result
    .unwrap()
    .1
    .unwrap();
    let mut addresses = Vec::new();
    for change in [false, true] {
        for index in [0, 1] {
            let req = AddressRequest {
                card: cards.clone(),
                keys: KeyRequest {
                    keys: keys.clone(),
                    ..Default::default()
                },
                tip,
                epoch,
                index,
                change,
                seat_checks: SeatCheckRequest {
                    seat_check: checks
                        .iter()
                        .map(|s| mr_codec::seatcheck::parse(s).unwrap())
                        .collect(),
                },
                ..Default::default()
            };
            addresses.push(
                mr_codec::api::address(req, MrNetwork::Signet, &mut io)
                    .result
                    .unwrap()
                    .1
                    .unwrap(),
            );
        }
    }
    addresses
}

/// Driver for the real-terminal offline recovery drill. The second invocation is a fresh desktop model.
#[test]
#[ignore = "run with the offline sitting journey"]
fn offline_sitting_journey() {
    use refugium_view::create::RealApi;
    let dir = PathBuf::from(std::env::var_os("REFUGIUM_OFFLINE_JOURNEY").unwrap());
    let draft = dir.join("desktop.json");
    let layout = std::env::var("REFUGIUM_JOURNEY_LAYOUT").unwrap();
    if dir.join("gui-wallet").is_file() {
        // The actual window still has its save locked. Reopen a copy of each
        // atomic generation until the asynchronous save contains the minted item.
        use refugium_view::saveload::file::{OpenFile, SaveServices};
        use refugium_view::saveload::format::{KIND_CARD_DIGEST, KIND_CARD_TEXT, Password};
        let svc = SaveServices::production();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(25);
        let copy = dir.join("reopen-wallet");
        let result_path = std::fs::read_dir(&dir)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .find(|p| {
                p.file_name()
                    .unwrap()
                    .to_string_lossy()
                    .starts_with("refugium-result-")
            })
            .unwrap();
        let file: serde_json::Value =
            serde_json::from_slice(&std::fs::read(result_path).unwrap()).unwrap();
        // RW-2 (architect Q4): the delivered file is the v2 result; `core` holds digest and card.
        assert_eq!(file["format"], "refugium-offline-result-2");
        let result = file["core"].clone();
        loop {
            std::fs::copy(dir.join("gui-wallet"), &copy).unwrap();
            let reopened = OpenFile::open(&svc, &copy, Password::new("")).unwrap();
            if let Some(setup) = reopened.body().items.iter().find(|i| i.kind == 3) {
                let record = |kind| {
                    std::str::from_utf8(
                        &setup.records.iter().find(|r| r.kind == kind).unwrap().data,
                    )
                    .unwrap()
                };
                assert_eq!(record(KIND_CARD_DIGEST), result["digest"].as_str().unwrap());
                let cards = record(KIND_CARD_TEXT).lines().collect::<Vec<_>>();
                assert_eq!(serde_json::json!(cards), result["card"]);
                let mut restore = refugium_view::restore::RestoreModel::new();
                assert!(restore.from_setup(&setup.records));
                // Architect Q2: each holder's public kit comes from the wallet itself (the saved
                // wallet's public kits, as the window's Restore page prepares them); the kit
                // spend drill reads `<Name>-public-kit.txt`.
                let reference = restore
                    .saved_public_reference()
                    .expect("the saved wallet keeps its public reference");
                let kits = refugium_view::create::public_kit::PublicKit::from_saved(
                    &reference.notes,
                    &reference.inputs,
                );
                assert_eq!(kits.len(), 2, "one public kit per holder");
                for kit in kits {
                    let who = match kit.title.as_str() {
                        t if t.contains("creator") => "Brian",
                        t if t.contains("heir1") => "Liz",
                        t => panic!("unexpected kit title {t}"),
                    };
                    std::fs::write(dir.join(format!("{who}-public-kit.txt")), kit.text()).unwrap();
                }
                return;
            }
            assert!(
                std::time::Instant::now() < deadline,
                "GUI save still contains only an unminted draft"
            );
            std::thread::sleep(std::time::Duration::from_millis(500));
        }
    }
    if draft.exists() {
        let mut m = CreateModel::new();
        assert!(m.from_draft(&std::fs::read(&draft).unwrap()));
        assert!(m.minted().is_none());
        // RW-2 (architect Q4): mr-sitting delivered on this computer and marked the result in the
        // runtime folder (mr-gui's XDG_RUNTIME_DIR is the work folder), so the import reads it by
        // itself: no comparison file, no compare, no sibling tick (no seed is Brought).
        m.set_runtime_dir(Some(dir.clone()));
        assert_eq!(m.read_handback(None), ReadOutcome::Read);
        let result: serde_json::Value =
            serde_json::from_slice(&std::fs::read(m.offline_return_path().unwrap()).unwrap())
                .unwrap();
        assert_eq!(result["format"], "refugium-offline-result-2");
        assert_eq!(
            m.minted().unwrap().digest,
            result["core"]["digest"].as_str().unwrap()
        );
        // OP-OK: "<n> backups in <m> kits", n the receipt's item count.
        let n = result["receipt"]["items"].as_array().unwrap().len();
        let banner = m.import_banner().unwrap();
        assert!(
            banner.starts_with(&format!(
                "Every backup of this wallet was read back in the sitting: {n} backups in "
            )) && banner.contains(" kits."),
            "{banner}"
        );
        let held = refugium_view::create::finish::held_inputs(&m.finish_source().unwrap()).unwrap();
        let expected = journey_addresses(held.card, held.plates, &held.seat_checks);
        let public = std::fs::read_to_string(dir.join("restored-public.txt")).unwrap();
        let mut by_seat = std::collections::BTreeMap::<&str, Vec<&str>>::new();
        for line in public.lines().filter(|s| s.starts_with('@')) {
            let (seat, chunk) = line.split_once('=').unwrap();
            by_seat.entry(seat).or_default().push(chunk);
        }
        let restored = journey_addresses(
            public
                .lines()
                .filter(|s| s.starts_with("mr1"))
                .map(str::to_owned)
                .collect(),
            by_seat
                .into_iter()
                .map(|(seat, chunks)| format!("{seat}={}", chunks.join(" ")))
                .collect(),
            &public
                .lines()
                .filter_map(|s| s.strip_prefix("--seat-check "))
                .map(str::to_owned)
                .collect::<Vec<_>>(),
        );
        assert_eq!(expected, restored);
        assert_eq!(
            restored
                .iter()
                .collect::<std::collections::BTreeSet<_>>()
                .len(),
            4
        );
        return;
    }
    let mut m = CreateModel::new();
    m.set_now(NOW);
    let _heir = if layout == "brian-liz" {
        assert!(m.select_preset_for_sitting("owner-heir"));
        assert!(m.open_step(2));
        let [brian, liz] = m.people()[..] else {
            panic!("expected two preset people")
        };
        m.set_person_name(brian, "Brian");
        m.set_person_name(liz, "Liz");
        assert!(m.open_step(3));
        let [middle] = m.refuges()[..] else {
            panic!("expected one configured refuge")
        };
        assert_eq!(m.refuge_band(middle), Some(Band::Middle));
        assert_eq!(m.refuge_name(middle), "owner-heir");
        assert_eq!(m.paths(middle).len(), 2);
        let seeds = m.build_seeds();
        assert_eq!(seeds.len(), 2);
        for (s, person, letter) in [(seeds[0], brian, 'B'), (seeds[1], liz, 'C')] {
            assert_eq!(s.person, person);
            assert_eq!(m.seed_letter(s), Some(letter));
            assert_eq!(m.seed_make(s), Some(Make::Grown));
        }
        liz
    } else {
        assert!(m.choose_build_my_own());
        let creator = m.people()[0];
        m.set_person_name(creator, "Brian");
        let heir = person(&mut m, "Robin", &[Role::Heir]);
        let vault = m.add_refuge(Band::Vault).unwrap();
        add_path(&mut m, vault, &[creator], PathKind::Multisig);
        add_path(&mut m, vault, &[heir], PathKind::PrimaryHeir);
        heir
    };
    match layout.as_str() {
        "brian-liz" => {}
        _ => all_to(&mut m, Make::Draws),
    }
    assert!(m.open_step(4));
    if layout == "brian-liz" {
        assert!(!m.sibling_tick());
    } else {
        m.set_sibling_tick(true);
    }
    m.choose_sitting_folder(dir.clone());
    assert!(matches!(
        m.export_plan(&idle_node(), &RealApi),
        ExportOutcome::Written(_)
    ));
    let tip = refugium_node::node::Tip {
        blocks: 200000,
        mediantime: NOW - 600,
    };
    let v = m.preview_offline_sitting(tip).unwrap();
    if layout == "brian-liz" {
        assert_eq!(v["names"]["creator"], "Brian");
        assert_eq!(v["names"]["heir1"], "Liz");
    }
    m.accept_offline_preview(&v).unwrap();
    std::fs::write(
        dir.join("helper-args.json"),
        serde_json::to_vec(&m.sit_command().unwrap().args()).unwrap(),
    )
    .unwrap();
    std::fs::write(draft, m.to_draft()).unwrap();
}

/// R54 (RF-S4, DS-14): the phone wallet brought (its parent seed typed in at the sitting) and no other
/// seed brought: the other-cards question is asked, and Next (Export) waits on the tick.
#[test]
fn rv_phone_brought_no_seed_next_waits_on_tick() {
    const RF_S4: &str = "The sitting waits for your answer about other cards (step 4).";
    let mut ex = example();
    let node = synced_node();
    // Nothing brought: no question, nothing waits on a tick.
    assert!(!ex.m.other_cards_asked());
    assert!(ex.m.open_step(4));
    let bar = ex.m.action_bar(&node);
    assert_ne!(bar.reason.as_deref(), Some(RF_S4));
    // The phone wallet is brought: the question is asked.
    let alice = seed(ex.a, SeedKind::Creator);
    assert!(ex.m.set_seed_make(alice, Make::Existing));
    assert!(ex.m.set_phone_wallet(true));
    assert_eq!(ex.m.phone_parent(), Some(alice));
    assert!(ex.m.other_cards_asked());
    let bar = ex.m.action_bar(&node);
    let primary = bar.primary.expect("a primary button");
    assert!(!primary.enabled, "Next waits on the tick");
    assert_eq!(bar.reason.as_deref(), Some(RF_S4));
    ex.m.set_sibling_tick(true);
    let bar = ex.m.action_bar(&node);
    assert!(bar.primary.expect("a primary button").enabled);
    assert_ne!(bar.reason.as_deref(), Some(RF_S4));
}

// ---- RW-2 group A: the switch (approval -2, W2_SI texts, finalizer v2) ----

const SPEC_SI_01: &str = "Approve, then run the sitting from the approval file (refugium-approval-<id>.json; on a USB drive for an offline computer). Every holder whose seed is drawn or brought types it there, with no one else looking.";
const SPEC_SI_02: &str = "The sitting opened in a terminal. When it finishes, return here. Follow any comparison prompt before accepting the wallet.";
const SPEC_SI_05: &str = "mr-sitting runs on Linux only: on the mr-sitting-stick or a Linux computer. Copy the approval file there, run this command in its folder, and bring the result file it writes (refugium-result-<id>.json) back here:";
const SPEC_SI_08: &str = "mr-sitting was not found on this computer. Copy the approval file to the mr-sitting-stick, or to a Linux computer that has mr-sitting, run this command in its folder, and bring the result file it writes (refugium-result-<id>.json) back here:";

/// An approval made through the real export and approve calls; the exported example.
fn approved_example(ex: &mut Ex) -> (TempDir, PathBuf, serde_json::Value) {
    use refugium_view::create::RealApi;
    all_to(&mut ex.m, Make::Draws);
    ex.m.set_sibling_tick(true);
    let dir = TempDir::new();
    ex.m.choose_sitting_folder(dir.path());
    assert!(matches!(
        ex.m.export_plan(&idle_node(), &RealApi),
        ExportOutcome::Written(_)
    ));
    let tip = refugium_node::node::Tip {
        blocks: 200000,
        mediantime: NOW - 600,
    };
    let path = ex.m.approve_offline_sitting(tip).unwrap();
    let a: serde_json::Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    (dir, path, a)
}

/// R36 (E-12): on another platform the start text names the approval file and the result file.
#[test]
fn rv_start_text_other_platform_names_approval_and_result() {
    let mut ex = example();
    ex.m.set_platform(Platform::Other);
    let (_dir, path, _a) = approved_example(&mut ex);
    let id = path
        .file_name()
        .unwrap()
        .to_str()
        .unwrap()
        .strip_prefix("refugium-approval-")
        .unwrap()
        .strip_suffix(".json")
        .unwrap()
        .to_owned();
    let t =
        ex.m.sitting_start_text(Found {
            terminal: true,
            mr_sitting: true,
        })
        .expect("another platform shows the command");
    assert_eq!(t.lines, [SPEC_SI_05.replace("<id>", &id)]);
    assert!(t.command.as_deref().unwrap().starts_with(&format!(
        "mr-sitting sit --plan ./refugium-approval-{id}.json"
    )));
}

/// Pw26 (E-12): the Sitting page texts W2_SI_01, 02, 05 and 08 are the spec's.
#[test]
fn rv_sitting_page_texts_new_w2_si() {
    use refugium_view::create::texts as tx;
    assert_eq!(tx::W2_SI_01, SPEC_SI_01);
    assert_eq!(tx::W2_SI_02, SPEC_SI_02);
    assert_eq!(tx::W2_SI_05, SPEC_SI_05);
    assert_eq!(tx::W2_SI_08, SPEC_SI_08);
    let ex = example();
    assert_eq!(ex.m.sitting_section(&idle_node()).unwrap().body, SPEC_SI_01);
    // Spec 3.1 line 220: W2_SI_07 (verify code) is removed with the per-plate checks.
    assert!(
        ![
            include_str!("../../refugium-words/src/create.rs"),
            include_str!("../src/create/texts.rs")
        ]
        .concat()
        .contains("W2_SI_07"),
        "W2_SI_07 is kept"
    );
}

/// Pw17 (4.1): the approval's format is `-2` and no text plan file is written.
#[test]
fn rv_approval_v2_format_value_and_no_text_plan_written() {
    let mut ex = example();
    let (dir, path, a) = approved_example(&mut ex);
    assert_eq!(a["format"], "refugium-offline-sitting-3");
    assert_eq!(
        a["plan"].as_str().map(|p| p.contains("record-seed")),
        Some(false)
    );
    let names: Vec<String> = std::fs::read_dir(dir.path())
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(
        names,
        [path.file_name().unwrap().to_string_lossy().into_owned()],
        "only the approval file is in the folder"
    );
}

/// Delegates to the real codec, except that the label run (`root_label_set_id`) changes the
/// first card string, so the finalizer's cross-check fails.
struct LabelDiffers;

impl CreateApi for LabelDiffers {
    fn create(
        &self,
        req: CreateRequest,
        network: MrNetwork,
        io: &mut dyn Io,
    ) -> Outcome<Option<MintedCard>> {
        let label_run = req.root_label_set_id;
        let mut o = refugium_view::create::RealApi.create(req, network, io);
        if label_run && let Ok((_, Some(card))) = &mut o.result {
            card.strings[0].push('x');
        }
        o
    }
}

/// The approval of the example with the given make for every seed, and its hand-back.
fn approval_and_handback(ex: &mut Ex, make: Make) -> (serde_json::Value, String, TempDir) {
    use refugium_view::create::RealApi;
    all_to(&mut ex.m, make);
    ex.m.set_sibling_tick(true);
    let dir = TempDir::new();
    ex.m.choose_sitting_folder(dir.path());
    assert!(matches!(
        ex.m.export_plan(&idle_node(), &RealApi),
        ExportOutcome::Written(_)
    ));
    let tip = refugium_node::node::Tip {
        blocks: 200000,
        mediantime: NOW - 600,
    };
    let path = ex.m.approve_offline_sitting(tip).unwrap();
    let a: serde_json::Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    let h = handback_for(ex.m.exported_plan().unwrap(), &[], false);
    (a, h, dir)
}

/// Pw18 (4.3): the finalizer's response is {core, labels, refuges, executors}; the last three
/// stand outside `core`, and `core` is the v1 packet.
#[test]
fn rv_finalizer_response_core_and_labels() {
    let mut ex = example();
    let (a, h, _dir) = approval_and_handback(&mut ex, Make::Draws);
    let r = CreateModel::offline_request(&a, Some(&h)).unwrap();
    let mut keys: Vec<&str> = r.as_object().unwrap().keys().map(String::as_str).collect();
    keys.sort_unstable();
    assert_eq!(keys, ["core", "executors", "labels", "refuges"]);
    let core = &r["core"];
    assert_eq!(core["format"], "refugium-offline-result-1");
    for k in ["labels", "refuges", "executors"] {
        assert!(core.get(k).is_none(), "{k} is outside core");
    }
    assert_eq!(r["labels"], serde_json::json!([]), "no root: no labels");
    // With a root (a grown seed) the response carries the label rows.
    let mut ex = example();
    let (a, h, _dir) = approval_and_handback(&mut ex, Make::Grown);
    let r = CreateModel::offline_request(&a, Some(&h)).unwrap();
    let labels = r["labels"].as_array().unwrap();
    assert_eq!(labels.len(), 1);
    assert_eq!(labels[0]["root"], 1);
    assert!(!labels[0]["strings"].as_array().unwrap().is_empty());
    assert!(r["core"].get("labels").is_none());
}

/// Pw19 (4.3): the label run that changes the card is refused with W2_L_02's text.
#[test]
fn rv_finalizer_refuses_label_set_mismatch() {
    let mut ex = example();
    let (a, h, _dir) = approval_and_handback(&mut ex, Make::Grown);
    let err = CreateModel::offline_request_with(&a, Some(&h), &LabelDiffers).unwrap_err();
    assert_eq!(
        err,
        refugium_view::create::texts::W2_L_02.replace("<what differs>", "card string 1 differs")
    );
}

/// Pw45 (4.3): `refuges` and `executors` come from the typed kits of the minting call.
#[test]
fn rv_finalizer_returns_refuges_and_executors() {
    let mut ex = example();
    let eve = person(&mut ex.m, "Eve", &[Role::Helper]);
    ex.m.set_person_heir_card(ex.c, refugium_view::create::HeirCard::Executor(Some(eve)));
    ex.m.set_refuge_name(ex.vault, "Vault one");
    let second = ex.m.add_refuge(Band::Vault).unwrap();
    ex.m.set_refuge_name(second, "Vault two");
    add_path(&mut ex.m, second, &[ex.a, ex.b], PathKind::Multisig);
    ex.m.set_needs_tick(second, true);
    let guide = ex.m.sitting_refuge_seats();
    let kits = ex.m.sitting_public_kits();
    let (a, h, _dir) = approval_and_handback(&mut ex, Make::Draws);
    let r = CreateModel::offline_request(&a, Some(&h)).unwrap();
    let refuges = r["refuges"].as_array().unwrap();
    assert_eq!(refuges.len(), 2);
    assert_eq!(refuges[0]["shape"], 0);
    assert_eq!(refuges[0]["name"], "Vault one");
    assert_eq!(refuges[1]["name"], "Vault two");
    assert_eq!(guide.len(), refuges.len());
    for ((title, seats), rf) in guide.iter().zip(refuges) {
        assert_eq!(title, rf["name"].as_str().unwrap());
        let exported: std::collections::BTreeSet<_> = rf["paths"]
            .as_array()
            .unwrap()
            .iter()
            .flat_map(|path| path["seats"].as_array().unwrap())
            .map(|seat| usize::try_from(seat.as_u64().unwrap()).unwrap())
            .collect();
        assert_eq!(*seats, exported.into_iter().collect::<Vec<_>>());
    }
    // The same two signers are reused. A second refuge does not add kits.
    assert_eq!(
        kits,
        [
            ("Alice".to_owned(), vec![1, 2]),
            ("Bob".to_owned(), vec![0, 2]),
            ("Eve".to_owned(), vec![0, 1, 2]),
        ]
    );
    for rf in refuges {
        assert!(rf["epoch"].is_u64());
        let paths = rf["paths"].as_array().unwrap();
        assert!(!paths.is_empty());
        for p in paths {
            assert!(!p["seats"].as_array().unwrap().is_empty());
            assert!(p["opens"].is_array());
        }
    }
    let ex_rows = r["executors"].as_array().unwrap();
    assert_eq!(ex_rows.len(), 1, "one Executor-mode heir");
    let inv: serde_json::Value =
        serde_json::from_str(r["core"]["inventory"].as_str().unwrap()).unwrap();
    let titles: Vec<&str> = inv[1]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i[0].as_str().unwrap())
        .collect();
    let heir = ex_rows[0]["heir"].as_str().unwrap();
    let executor = ex_rows[0]["executor"].as_str().unwrap();
    assert!(titles.contains(&heir) && titles.contains(&executor) && heir != executor);
}

/// Review I-1: an executor person who also holds another role (Co-signer and Executor) has two
/// kits of one name; the executors row names the Executor kit, not the Co-signer kit.
#[test]
fn rw2_executor_kit_is_bound_by_role() {
    let mut ex = example();
    ex.m.tick_role(ex.b, Role::Helper, true);
    ex.m.set_person_heir_card(ex.c, refugium_view::create::HeirCard::Executor(Some(ex.b)));
    let (a, h, _dir) = approval_and_handback(&mut ex, Make::Draws);
    let r = CreateModel::offline_request(&a, Some(&h)).unwrap();
    let rows = r["executors"].as_array().unwrap();
    assert_eq!(rows.len(), 1);
    let inv: serde_json::Value =
        serde_json::from_str(r["core"]["inventory"].as_str().unwrap()).unwrap();
    let titles: Vec<&str> = inv[1]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i[0].as_str().unwrap())
        .collect();
    assert!(
        titles.iter().any(|t| t.contains("(Co-signer)"))
            && titles.iter().any(|t| t.contains("(Executor)")),
        "both of the person's kits are in the inventory: {titles:?}"
    );
    let executor = rows[0]["executor"].as_str().unwrap();
    assert!(
        executor.ends_with("(Executor)"),
        "the executor kit is the Executor kit: {executor}"
    );
}

// ---- RW-2 group B: the v2 result import (spec 3.3.1, 4.3, 4.4, RF-G1 to RF-G8) ----

/// The v2 result file the sitting delivers (4.3) for `approval` and `handback`, built the way
/// the architect's contract says (architect-rw2-groupb-1209 Q2): `core` from the finalizer, the
/// receipt with both hashes computed here by sha2 (never by production code), one `verified`
/// item per inventory triple.
fn v2_result(approval: &serde_json::Value, handback: &str) -> serde_json::Value {
    use sha2::Digest;
    let core = CreateModel::offline_request(approval, Some(handback)).unwrap()["core"].clone();
    let hex = |b: &[u8]| format!("{:x}", sha2::Sha256::digest(b));
    let inventory: serde_json::Value =
        serde_json::from_str(core["inventory"].as_str().unwrap()).unwrap();
    let items: Vec<serde_json::Value> = inventory[1]
        .as_array()
        .unwrap()
        .iter()
        .enumerate()
        .map(|(i, t)| {
            let value = t[2].as_str().unwrap();
            let kind = ["mr1", "mk1", "md1"]
                .into_iter()
                .find(|p| value.starts_with(p))
                .unwrap_or("seed");
            serde_json::json!({"index":i,"kit":t[0],"label":t[1],"kind":kind,
                "state":"verified","copies":[{"form":"paper"}]})
        })
        .collect();
    let network = mr_codec::sitting::plan::parse(approval["plan"].as_str().unwrap().as_bytes())
        .unwrap()
        .network;
    let receipt = serde_json::json!({
        "format":"refugium-sitting-receipt-1",
        "core_sha256":hex(core.to_string().as_bytes()),
        "inventory_sha256":hex(core["inventory"].as_str().unwrap().as_bytes()),
        "network":network,"test_network_skip":false,"wallet_check":"passed",
        "made_by":"mr-sitting 0.0.0 (00000000)","seeds":[],"items":items,
        "creator_sheet":"none","bags":[],"seedhammer_cleared":false,"recovery":[]});
    serde_json::json!({"core":core,"format":"refugium-offline-result-2","receipt":receipt})
}

/// RF-G1 with no open file (the ruling of 2026-12-09: no `<` remains).
const RF_G1: &str = "This Refugium has no approval for this result. Open the file you saved when you approved it (a .refugium file, or copy it from the computer that approved it), then read the result there.";
const RF_G2: &str = "This result comes from an older mr-sitting and carries no backup receipt, so it is not taken. Run the sitting again from the same approval with this version. Destroy every plate and paper of the seeds made in that sitting. A plate or paper made there for a seed you brought is still a backup of that seed: keep it unless you still hold that seed's own backup. Destroy that sitting's recovery sheet if one was made, and delete every photo of it.";
const RF_G3: &str = "This result is for another approval, not the one this Refugium exported.";
const RF_G4: &str = "This result does not show every backup checked in the sitting, so it is not taken. Run the sitting again from the same approval. Destroy every plate and paper of the seeds made in that sitting. A plate or paper made there for a seed you brought is still a backup of that seed: keep it unless you still hold that seed's own backup. Destroy that sitting's recovery sheet if one was made, and delete every photo of it.";
const RF_G5: &str = "The sitting skipped backups on mainnet, which mr-sitting never allows: this result is not taken.";
const RF_G6: &str = "A different result or wallet is already associated with this approval. Keep the plates of the sitting this Refugium shows; destroy every plate and paper of seeds made in any other sitting of this approval, and its recovery sheet if one was made.";
const RF_G7: &str =
    "The returned card, public keys or holder kits differ from the locally reproduced wallet.";
const RF_G8: &str = "The local wallet settings changed after approval.";
const OP_KIT_NOTES: &str = " Each kit also needs its kit notes: press Print kit notes and put each kit's page in that kit (beside a sealed bag, never inside it) before you hand it over.";
const OP_SKIP: &str = "Backups were skipped in the sitting (test network). This wallet is not backed up: send it test coins only.";

/// A model with an approval, the sitting's hand-back and the v2 result for them.
fn b_rig() -> (Ex, TempDir, serde_json::Value, String) {
    let mut ex = example();
    let (a, h, dir) = approval_and_handback(&mut ex, Make::Draws);
    (ex, dir, a, h)
}

/// `file` with one hex digit of the string at `path` changed.
fn flip_digit(file: &serde_json::Value, key: &str) -> serde_json::Value {
    let mut f = file.clone();
    let s = f["receipt"][key].as_str().unwrap().to_owned();
    let first = if s.starts_with('0') { "1" } else { "0" };
    f["receipt"][key] = serde_json::json!(format!("{first}{}", &s[1..]));
    f
}

/// R18 (RF-G2): a v1 result (the bare packet, or no v2 format or receipt) is refused, whole text.
#[test]
fn rv_import_refuses_v1_result() {
    let (mut ex, _d, a, h) = b_rig();
    let file = v2_result(&a, &h);
    assert_eq!(
        ex.m.import_offline_result(&file["core"]),
        Err(RF_G2.to_owned()),
        "the bare v1 packet"
    );
    let mut old = file.clone();
    old["format"] = serde_json::json!("refugium-offline-result-1");
    assert_eq!(ex.m.import_offline_result(&old), Err(RF_G2.to_owned()));
    let mut bare = file.clone();
    bare.as_object_mut().unwrap().remove("receipt");
    assert_eq!(ex.m.import_offline_result(&bare), Err(RF_G2.to_owned()));
    let mut text = file.clone();
    text["receipt"] = serde_json::json!("no");
    assert_eq!(ex.m.import_offline_result(&text), Err(RF_G2.to_owned()));
    assert!(ex.m.minted().is_none());
    assert!(
        RF_G2.contains("Destroy every plate and paper")
            && RF_G2.ends_with("delete every photo of it.")
    );
}

/// R19 (RF-G4): an incomplete or wrong receipt is refused with the whole text, ending with the
/// sheet clause.
#[test]
fn rv_import_refuses_incomplete_receipt() {
    let (mut ex, _d, a, h) = b_rig();
    let file = v2_result(&a, &h);
    let n = file["receipt"]["items"].as_array().unwrap().len();
    assert!(n >= 2);
    assert!(RF_G4.ends_with(
        "Destroy that sitting's recovery sheet if one was made, and delete every photo of it."
    ));
    #[allow(clippy::type_complexity)]
    let cases: Vec<(&str, Box<dyn Fn(&mut serde_json::Value)>)> = vec![
        (
            "item n-1 missing",
            Box::new(|f| {
                f["receipt"]["items"].as_array_mut().unwrap().pop();
            }),
        ),
        (
            "first item missing",
            Box::new(|f| {
                f["receipt"]["items"].as_array_mut().unwrap().remove(0);
            }),
        ),
        (
            "wrong kit title",
            Box::new(|f| {
                f["receipt"]["items"][0]["kit"] = serde_json::json!("Another kit");
            }),
        ),
        (
            "wrong label",
            Box::new(|f| {
                f["receipt"]["items"][1]["label"] = serde_json::json!("Another label");
            }),
        ),
        (
            "wrong index",
            Box::new(|f| {
                f["receipt"]["items"][1]["index"] = serde_json::json!(7000);
            }),
        ),
        (
            "wrong network",
            Box::new(|f| {
                f["receipt"]["network"] = serde_json::json!("regtest");
            }),
        ),
        (
            "wallet check failed",
            Box::new(|f| {
                f["receipt"]["wallet_check"] = serde_json::json!("failed");
            }),
        ),
        (
            "an item not verified",
            Box::new(|f| {
                f["receipt"]["items"][0]["state"] = serde_json::json!("skipped-test-network");
            }),
        ),
        (
            "a path not restorable",
            Box::new(|f| {
                f["receipt"]["recovery"] =
                    serde_json::json!([{"refuge":"R","path":"P","holders":[],"restorable":false}]);
            }),
        ),
        (
            "a skip flag without skipped items",
            Box::new(|f| {
                f["receipt"]["test_network_skip"] = serde_json::json!(true);
            }),
        ),
        (
            "an extra item of another kind",
            Box::new(|f| {
                let n = f["receipt"]["items"].as_array().unwrap().len();
                f["receipt"]["items"].as_array_mut().unwrap().push(serde_json::json!({"index":n,"kit":"x","label":"x","kind":"mk1","state":"verified","copies":[]}));
            }),
        ),
        (
            "an extra item with a gap in its index",
            Box::new(|f| {
                let n = f["receipt"]["items"].as_array().unwrap().len();
                f["receipt"]["items"].as_array_mut().unwrap().push(serde_json::json!({"index":n + 1,"kit":"x","label":"x","kind":"md1","state":"verified","copies":[]}));
            }),
        ),
        (
            "two md1 items",
            Box::new(|f| {
                let n = f["receipt"]["items"].as_array().unwrap().len();
                for i in 0..2 {
                    f["receipt"]["items"].as_array_mut().unwrap().push(serde_json::json!({"index":n + i,"kit":"x","label":"x","kind":"md1","state":"verified","copies":[]}));
                }
            }),
        ),
    ];
    for (name, edit) in cases {
        let mut bad = file.clone();
        edit(&mut bad);
        assert_eq!(
            ex.m.import_offline_result(&bad),
            Err(RF_G4.to_owned()),
            "{name}"
        );
        assert!(ex.m.minted().is_none(), "{name}");
    }
}

/// R20 (paired with R19): the complete receipt is accepted and the OP-OK banner counts it.
#[test]
fn rv_import_takes_complete_receipt() {
    let (mut ex, _d, a, h) = b_rig();
    assert_eq!(ex.m.import_banner(), None, "no banner before an import");
    let file = v2_result(&a, &h);
    try_import(&mut ex.m, &file).unwrap();
    assert!(ex.m.minted().is_some());
    let items = file["receipt"]["items"].as_array().unwrap();
    let kits: std::collections::BTreeSet<&str> =
        items.iter().map(|i| i["kit"].as_str().unwrap()).collect();
    assert_eq!(
        ex.m.import_banner(),
        Some(format!(
            "Every backup of this wallet was read back in the sitting: {} backups in {} kits.{OP_KIT_NOTES}",
            items.len(),
            kits.len()
        ))
    );
}

/// RF-G4u (BW 4.4, rw-4 RW-13 R13c): a later mr-sitting's result is refused without telling the
/// holder to destroy the backups it checked. Its third sentence is Brian's of 2026-12-14 (rw#313 s1 M-1).
const RF_G4U: &str = "This result was written by a newer mr-sitting than this Refugium Wallet reads, so it is not taken. Keep every plate and paper of that sitting, and the result file. Keep mr-sitting's last screen open, or the recovery sheet, to compare the result check. Update Refugium Wallet, then import the same result file.";

/// The import refused `file` with `want` and took nothing.
#[track_caller]
fn refused_with(ex: &mut Ex, file: &serde_json::Value, want: &str) {
    assert_eq!(ex.m.import_offline_result(file), Err(want.to_owned()));
    assert!(ex.m.minted().is_none());
    assert!(ex.m.import_banner().is_none());
    assert!(ex.m.offline_result_check().is_none());
}

/// RW-13 R13b/R13c: an intact result with an item state not in 4.4's list gets RF-G4u.
#[test]
fn rv_import_unknown_state_keeps_backups() {
    let (mut ex, _d, a, h) = b_rig();
    let mut file = v2_result(&a, &h);
    file["receipt"]["items"][0]["state"] = serde_json::json!("new-receipt-state");
    refused_with(&mut ex, &file, RF_G4U);
}

/// RW-13 R13b: an intact result whose receipt format is a later `refugium-sitting-receipt-`
/// version gets RF-G4u.
#[test]
fn rv_import_later_receipt_format_keeps_backups() {
    let (mut ex, _d, a, h) = b_rig();
    for format in [
        "refugium-sitting-receipt-2",
        "refugium-sitting-receipt-10",
        "refugium-sitting-receipt-",
    ] {
        let mut file = v2_result(&a, &h);
        file["receipt"]["format"] = serde_json::json!(format);
        refused_with(&mut ex, &file, RF_G4U);
    }
}

/// M-3 (architect-rw-later-formats-1214 Q1): a result whose outer `format` is a later
/// `refugium-offline-result-` version gets RF-G4u where RF-G2 is checked, whatever it holds
/// (its fields are not read, so not RF-G3 either); RF-G1 still comes first.
#[test]
fn rv_import_later_result_format_keeps_backups() {
    let (mut ex, _d, a, h) = b_rig();
    let good = v2_result(&a, &h);
    for format in [
        "refugium-offline-result-3",
        "refugium-offline-result-10",
        "refugium-offline-result-",
    ] {
        let mut file = good.clone();
        file["format"] = serde_json::json!(format);
        refused_with(&mut ex, &file, RF_G4U);
        // A later format may move `core` and `receipt`.
        let moved = serde_json::json!({"format": format, "result": good["core"].clone()});
        refused_with(&mut ex, &moved, RF_G4U);
    }
    let (_o, _d2, mut other) = import_rig(200001);
    other["format"] = serde_json::json!("refugium-offline-result-3");
    refused_with(&mut ex, &other, RF_G4U);
    let mut none = example();
    let mut later = good.clone();
    later["format"] = serde_json::json!("refugium-offline-result-3");
    assert_eq!(none.m.import_offline_result(&later), Err(RF_G1.to_owned()));
}

/// M-3 (architect-rw-later-formats-1214 Q1): a JSON file that is not a sitting result (the
/// approval picked by mistake, the receipt alone, no `format`) gets the read refusal, never
/// RF-G2's "Destroy every plate".
#[test]
fn rv_import_not_a_result_file() {
    const NOT_A_RESULT: &str = "Expected the complete offline result JSON file.";
    let mut ex = example();
    let (a, h, dir) = approval_and_handback(&mut ex, Make::Draws);
    let picked = dir.path().join("picked-approval.json");
    std::fs::write(&picked, a.to_string()).unwrap();
    assert_eq!(
        ex.m.read_handback(Some(&picked)),
        ReadOutcome::Refused(NOT_A_RESULT.to_owned()),
        "the approval file picked as the result"
    );
    let good = v2_result(&a, &h);
    for other in [
        "other-refugium-offline-result-2",
        "REFUGIUM-OFFLINE-RESULT-2",
        "refugium-offline-result",
        "",
    ] {
        let mut packet = good.clone();
        packet["format"] = serde_json::json!(other);
        refused_with(&mut ex, &packet, NOT_A_RESULT);
    }
    let mut numeric = good.clone();
    numeric["format"] = serde_json::json!(2);
    let mut unformatted = good.clone();
    unformatted.as_object_mut().unwrap().remove("format");
    for file in [
        good["receipt"].clone(),
        numeric,
        unformatted,
        serde_json::json!({}),
        serde_json::json!([]),
    ] {
        refused_with(&mut ex, &file, NOT_A_RESULT);
    }
}

/// RW-13 R13a: the integrity block runs first, so an altered result keeps RF-G4 whatever state
/// or later format it also carries.
#[test]
fn rv_import_unknown_state_after_integrity() {
    let (mut ex, _d, a, h) = b_rig();
    let good = v2_result(&a, &h);
    let mut state = flip_digit(&good, "core_sha256");
    state["receipt"]["items"][0]["state"] = serde_json::json!("new-receipt-state");
    refused_with(&mut ex, &state, RF_G4);
    let mut format = flip_digit(&good, "core_sha256");
    format["receipt"]["format"] = serde_json::json!("refugium-sitting-receipt-2");
    refused_with(&mut ex, &format, RF_G4);
}

/// RW-13 R13a: RF-G5 stays first: a skip on main with an unknown state gets RF-G5.
#[test]
fn rv_import_unknown_state_skip_on_main_rf_g5() {
    let (mut ex, _d, a, h) = b_rig();
    let mut file = v2_result(&a, &h);
    file["receipt"]["items"][0]["state"] = serde_json::json!("new-receipt-state");
    file["receipt"]["network"] = serde_json::json!("main");
    file["receipt"]["test_network_skip"] = serde_json::json!(true);
    refused_with(&mut ex, &file, RF_G5);
}

/// RW-13: a missing or non-text item state is no later mr-sitting's state: RF-G4.
#[test]
fn rv_import_non_text_state_rf_g4() {
    let (mut ex, _d, a, h) = b_rig();
    for state in [serde_json::json!(7), serde_json::Value::Null] {
        let mut file = v2_result(&a, &h);
        file["receipt"]["items"][0]["state"] = state;
        refused_with(&mut ex, &file, RF_G4);
    }
}

/// RW-13 R13b: every other receipt format keeps RF-G4, an unknown state beside it included.
#[test]
fn rv_import_other_receipt_format_rf_g4() {
    let (mut ex, _d, a, h) = b_rig();
    for format in [
        serde_json::json!("refugium-sitting-receipt"),
        serde_json::json!("other-receipt-2"),
        serde_json::json!(2),
        serde_json::Value::Null,
    ] {
        let mut file = v2_result(&a, &h);
        file["receipt"]["format"] = format.clone();
        refused_with(&mut ex, &file, RF_G4);
        file["receipt"]["items"][0]["state"] = serde_json::json!("new-receipt-state");
        refused_with(&mut ex, &file, RF_G4);
    }
}

/// RW-13 R13a: every member of the integrity block keeps RF-G4 beside an unknown state or a later format.
#[test]
fn rv_import_each_integrity_failure_keeps_rf_g4_beside_a_later_writer() {
    let (mut ex, _d, a, h) = b_rig();
    let breaks: [fn(&mut serde_json::Value); 5] = [
        |f| f["receipt"]["inventory_sha256"] = serde_json::json!("00"),
        |f| f["receipt"]["network"] = serde_json::json!("regtest-x"),
        |f| f["receipt"]["wallet_check"] = serde_json::json!("failed"),
        |f| f["receipt"]["made_by"] = serde_json::json!(7),
        |f| {
            f["receipt"]["items"].as_array_mut().unwrap().clear();
        },
    ];
    for brk in breaks {
        for later in [0, 1] {
            let mut file = v2_result(&a, &h);
            if later == 0 {
                file["receipt"]["format"] = serde_json::json!("refugium-sitting-receipt-2");
            } else {
                file["receipt"]["items"][0]["state"] = serde_json::json!("new-receipt-state");
            }
            brk(&mut file);
            refused_with(&mut ex, &file, RF_G4);
        }
    }
}

/// RW-13 (D6 "inventory items and SI-7b items alike"): an unknown state on an SI-7b item only.
#[test]
fn rv_import_unknown_state_on_an_si7b_item_keeps_backups() {
    let (mut ex, _d, a, h) = b_rig();
    for kind in ["md1", "label"] {
        let mut file = v2_result(&a, &h);
        let items = file["receipt"]["items"].as_array_mut().unwrap();
        let n = items.len();
        items.push(
            serde_json::json!({"index":n,"kit":"x","label":"x","kind":kind,
            "state":"new-receipt-state","copies":[]}),
        );
        refused_with(&mut ex, &file, RF_G4U);
    }
}

/// R21 (RF-G5): a skip on main is refused with RF-G5, not RF-G4.
#[test]
fn rv_import_skipped_on_main_refused() {
    let (mut ex, _d, a, h) = b_rig();
    let file = v2_result(&a, &h);
    let mut skipped = file.clone();
    skipped["receipt"]["network"] = serde_json::json!("main");
    skipped["receipt"]["test_network_skip"] = serde_json::json!(true);
    for i in skipped["receipt"]["items"].as_array_mut().unwrap() {
        i["state"] = serde_json::json!("skipped-test-network");
        i["copies"] = serde_json::json!([]);
    }
    assert_eq!(ex.m.import_offline_result(&skipped), Err(RF_G5.to_owned()));
    // One skipped item on main, the flag false: RF-G5 as well.
    let mut one = file.clone();
    one["receipt"]["network"] = serde_json::json!("main");
    one["receipt"]["items"][0]["state"] = serde_json::json!("skipped-test-network");
    assert_eq!(ex.m.import_offline_result(&one), Err(RF_G5.to_owned()));
    // The plan's own network main is the same: RF-G5 on the reader.
    let core = &file["core"];
    let err = refugium_view::create::sitting::offline::check_sitting_receipt(
        core,
        &skipped["receipt"],
        "main",
    )
    .unwrap_err();
    assert_eq!(err, RF_G5);
    // Main, nothing skipped, the receipt's network differing from the plan: RF-G4.
    let mut plain = file.clone();
    plain["receipt"]["network"] = serde_json::json!("main");
    assert_eq!(ex.m.import_offline_result(&plain), Err(RF_G4.to_owned()));
    assert!(ex.m.minted().is_none());
}

/// R22: neither the other-cards (sibling) confirmation nor a per-seed confirmation is asked.
#[test]
fn rv_import_no_sibling_or_seed_confirm() {
    let (mut ex, _d, a, h) = b_rig();
    ex.m.set_sibling_tick(false);
    let file = v2_result(&a, &h);
    let first = ex.m.import_offline_result(&file).unwrap_err();
    assert_eq!(first, RESULT_CHECK_ASK, "only the compare is asked");
    ex.m.confirm_offline_result_check();
    ex.m.import_offline_result(&file).unwrap();
    assert!(ex.m.minted().is_some());
    for gone in [
        "Confirm the other-cards check before accepting the verified wallet.",
        "Confirm the backup and derivation path for each supplied seed before accepting the verified wallet.",
    ] {
        assert!(!first.contains(gone));
    }
}

/// R23 (RF-G3): a result for another approval is named, not the generic text.
#[test]
fn rv_result_for_other_approval_named() {
    let (mut ex, _d, _own) = import_rig(200000);
    let (_other, _d2, theirs) = import_rig(200001);
    assert_eq!(ex.m.import_offline_result(&theirs), Err(RF_G3.to_owned()));
    assert!(ex.m.minted().is_none());
}

/// R44: the optional label and md1 items are taken, and OP-OK's `<n>` counts them.
#[test]
fn rv_import_takes_receipt_with_optional_items() {
    let (mut ex, _d, a, h) = b_rig();
    let mut file = v2_result(&a, &h);
    let base = file["receipt"]["items"].as_array().unwrap().len();
    let kit = file["receipt"]["items"][0]["kit"].clone();
    for (i, kind) in ["label", "md1"].into_iter().enumerate() {
        file["receipt"]["items"].as_array_mut().unwrap().push(serde_json::json!({
            "index":base + i,"kit":kit,"label":kind,"kind":kind,"state":"verified","copies":[{"form":"paper"}]}));
    }
    file["receipt"]["seeds"] = serde_json::json!([{"letter":"root 1","holder":"Alice","origin":"drawn","passphrase":"none"}]);
    try_import(&mut ex.m, &file).unwrap();
    let banner = ex.m.import_banner().unwrap();
    let kits: std::collections::BTreeSet<&str> = file["receipt"]["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i["kit"].as_str().unwrap())
        .collect();
    assert!(
        banner.starts_with(&format!(
            "Every backup of this wallet was read back in the sitting: {} backups in {} kits.",
            base + 2,
            kits.len()
        )),
        "{banner}"
    );
}

/// R51: a testnet4 approval's receipt names the network "testnet" and is accepted.
#[test]
fn rv_import_takes_testnet4_receipt() {
    assert!(refugium_node::node::Network::testnet4().bind_session());
    let (mut ex, _d, a, h) = b_rig();
    // The fixture hand-back says signet; the testnet4 plan says testnet.
    let mut hb = handback::parse(h.as_bytes()).unwrap();
    hb.network = "testnet".to_owned();
    let h = String::from_utf8(handback::write(&hb)).unwrap();
    let file = v2_result(&a, &h);
    assert_eq!(file["receipt"]["network"], "testnet");
    assert_eq!(a["network"], "testnet4");
    try_import(&mut ex.m, &file).unwrap();
    assert!(ex.m.minted().is_some());
}

/// Review s1 I-3 ruling: RF-G1 names the open saved file (the name T2 prints) when one is open,
/// and with none says "a .refugium file"; no `<` remains in either text.
#[test]
fn rw2_rf_g1_fills_the_file_name() {
    let (ex, _d, a, h) = b_rig();
    let file = v2_result(&a, &h);
    let mut none = example();
    let no_file = none.m.import_offline_result(&file["core"]).unwrap_err();
    assert_eq!(no_file, RF_G1);
    assert!(!no_file.contains('<'), "{no_file}");
    drop(ex);
    let mut open = example();
    open.m.set_open_file_name("wallet-one.refugium");
    let named = open.m.import_offline_result(&file["core"]).unwrap_err();
    assert_eq!(
        named,
        "This Refugium has no approval for this result. Open the file you saved when you approved it (wallet-one.refugium, or copy it from the computer that approved it), then read the result there."
    );
    assert!(!named.contains('<'), "{named}");
}

/// Pw20 (3.3.1): RF-G1, RF-G2, RF-G3, RF-G6, the settings and core checks, then the receipt
/// (RF-G5 before RF-G4), then the compare.
#[test]
fn rv_import_check_order() {
    let (mut ex, _d, a, h) = b_rig();
    let file = v2_result(&a, &h);
    let mut bad_receipt = file.clone();
    bad_receipt["receipt"]["items"]
        .as_array_mut()
        .unwrap()
        .pop();
    // RF-G1 before RF-G2: no approval, and the file is a v1 packet.
    let mut none = example();
    assert_eq!(
        none.m.import_offline_result(&file["core"]),
        Err(RF_G1.to_owned())
    );
    let mut no_core = file.clone();
    no_core.as_object_mut().unwrap().remove("core");
    assert_eq!(ex.m.import_offline_result(&no_core), Err(RF_G2.to_owned()));
    for bad in [
        serde_json::json!(null),
        serde_json::json!([]),
        serde_json::json!(2),
    ] {
        let mut malformed = file.clone();
        malformed["core"] = bad;
        assert_eq!(
            ex.m.import_offline_result(&malformed),
            Err(RF_G2.to_owned())
        );
    }
    // RF-G2 before RF-G3: a v1 packet of another approval.
    let (_o, _d2, other) = import_rig(200001);
    assert_eq!(
        ex.m.import_offline_result(&other["core"]),
        Err(RF_G2.to_owned())
    );
    // RF-G3 before the receipt: another approval's result with a bad receipt.
    let mut other_bad = other.clone();
    other_bad["receipt"]["items"].as_array_mut().unwrap().pop();
    assert_eq!(
        ex.m.import_offline_result(&other_bad),
        Err(RF_G3.to_owned())
    );
    // RF-G5 before RF-G4: main, skipped, and the items incomplete too.
    let mut main_skip = bad_receipt.clone();
    main_skip["receipt"]["network"] = serde_json::json!("main");
    main_skip["receipt"]["test_network_skip"] = serde_json::json!(true);
    assert_eq!(
        ex.m.import_offline_result(&main_skip),
        Err(RF_G5.to_owned())
    );
    // The receipt before the compare: a bad receipt shows RF-G4, a good one asks the compare.
    assert_eq!(
        ex.m.import_offline_result(&bad_receipt),
        Err(RF_G4.to_owned())
    );
    assert_eq!(
        ex.m.import_offline_result(&file),
        Err(RESULT_CHECK_ASK.to_owned())
    );
    // The core check before the receipt: a changed core with a bad receipt shows RF-G7.
    let mut core_bad = bad_receipt.clone();
    core_bad["core"]["holders"] = serde_json::json!("[]");
    assert_eq!(ex.m.import_offline_result(&core_bad), Err(RF_G7.to_owned()));
    // RF-G6 before the settings, the core and the receipt: accept one result, then another.
    assert_eq!(
        ex.m.import_offline_result(&file),
        Err(RESULT_CHECK_ASK.to_owned())
    );
    ex.m.confirm_offline_result_check();
    ex.m.import_offline_result(&file).unwrap();
    let h2 = h.replace("made-by mr-sitting 0.1.0", "made-by mr-sitting 0.1.1");
    let mut second = v2_result(&a, &h2);
    second["receipt"]["items"].as_array_mut().unwrap().pop();
    assert_eq!(ex.m.import_offline_result(&second), Err(RF_G6.to_owned()));
    // RF-G8 before the core and the receipt (a fresh model with the settings changed).
    let (mut ex2, _d3, a2, h3) = b_rig();
    let mut bad2 = v2_result(&a2, &h3);
    bad2["receipt"]["items"].as_array_mut().unwrap().pop();
    bad2["core"]["holders"] = serde_json::json!("[]");
    ex2.m.set_person_name(ex2.b, "Robert");
    assert_eq!(ex2.m.import_offline_result(&bad2), Err(RF_G8.to_owned()));
}

/// Pw21 (4.3): the accepted id and the delivered-here mark hash `core`, not the whole file;
/// RF-G6's text carries its PARK-1 sentence.
#[cfg(unix)]
#[test]
fn rv_import_accepted_id_and_marks_hash_core() {
    let (mut ex, d, a, h) = b_rig();
    let file = v2_result(&a, &h);
    try_import(&mut ex.m, &file).unwrap();
    // The same core under another receipt is the same result.
    let mut again = file.clone();
    again["receipt"]["made_by"] = serde_json::json!("mr-sitting 9.9.9 (ffffffff)");
    ex.m.import_offline_result(&again).unwrap();
    // Another core for the same approval is RF-G6, with the PARK-1 sentence.
    let h2 = h.replace("made-by mr-sitting 0.1.0", "made-by mr-sitting 0.1.1");
    let err = ex.m.import_offline_result(&v2_result(&a, &h2)).unwrap_err();
    assert_eq!(err, RF_G6);
    assert!(err.ends_with("and its recovery sheet if one was made."));
    // The mark holds the hash of `core`: a marked result at the return path is read with no
    // compare; a mark over the whole file vouches for nothing.
    let (mut fresh, d2, a2, h4) = b_rig();
    let file2 = v2_result(&a2, &h4);
    let run = private_run(&d2);
    mark_delivered(&run, &fresh.m, &file2);
    fresh.m.set_runtime_dir(Some(run));
    std::fs::write(fresh.m.offline_return_path().unwrap(), file2.to_string()).unwrap();
    assert_eq!(fresh.m.read_handback(None), ReadOutcome::Read);
    let (mut whole, d3, a3, h5) = b_rig();
    let file3 = v2_result(&a3, &h5);
    let run = private_run(&d3);
    {
        use sha2::Digest;
        let name = whole
            .m
            .offline_return_path()
            .unwrap()
            .with_extension("sha256");
        let id = sha2::Sha256::digest(file3.to_string().as_bytes());
        std::fs::write(run.join(name.file_name().unwrap()), format!("{id:x}\n")).unwrap();
    }
    whole.m.set_runtime_dir(Some(run));
    std::fs::write(whole.m.offline_return_path().unwrap(), file3.to_string()).unwrap();
    assert_eq!(
        whole.m.read_handback(None),
        ReadOutcome::Refused(RESULT_CHECK_ASK.to_owned())
    );
    drop((d, d2, d3));
}

/// Pw22 (3.3.1): the OP-OK and OP-SKIP texts, OP-OK's passphrase line, and no "backed up" for
/// a skipped seat.
#[test]
fn rv_import_banner_ok_and_skip_texts() {
    // OP-OK with two passphrases: the passphrase line comes before the kit-notes sentence.
    let (mut ex, _d, a, h) = b_rig();
    let mut file = v2_result(&a, &h);
    file["receipt"]["seeds"] = serde_json::json!([
        {"letter":"A","holder":"Alice","origin":"drawn","passphrase":"set"},
        {"letter":"B","holder":"Bob","origin":"drawn","passphrase":"none"},
        {"letter":"C","holder":"Cy","origin":"brought","passphrase":"set"}]);
    try_import(&mut ex.m, &file).unwrap();
    let items = file["receipt"]["items"].as_array().unwrap();
    let kits: std::collections::BTreeSet<&str> =
        items.iter().map(|i| i["kit"].as_str().unwrap()).collect();
    assert_eq!(
        ex.m.import_banner(),
        Some(format!(
            "Every backup of this wallet was read back in the sitting: {} backups in {} kits. Seeds A, C also need their passphrases, which no backup holds.{OP_KIT_NOTES}",
            items.len(),
            kits.len()
        ))
    );
    assert_eq!(ex.m.import_seat_line(), None);
    // OP-SKIP: the test-network skip.
    let (mut sk, _d2, a2, h2) = b_rig();
    let mut skipped = v2_result(&a2, &h2);
    skipped["receipt"]["test_network_skip"] = serde_json::json!(true);
    for i in skipped["receipt"]["items"].as_array_mut().unwrap() {
        i["state"] = serde_json::json!("skipped-test-network");
        i["copies"] = serde_json::json!([]);
    }
    try_import(&mut sk.m, &skipped).unwrap();
    assert_eq!(sk.m.import_banner(), Some(OP_SKIP.to_owned()));
    let line = sk.m.import_seat_line().unwrap();
    assert_eq!(line, "Backup: skipped (test network)");
    assert!(!line.contains("backed up"));
    assert!(
        !sk.m
            .import_banner()
            .unwrap()
            .contains("Every backup of this wallet")
    );
}

/// Pw23 (3.3.1, E-9): the OP-0 compare note names the plan's network as the mr-sitting flag,
/// and never testnet4.
#[test]
fn rv_import_compare_note_text_with_network() {
    let want = |n: &str| {
        format!(
            "If they differ, do not press it: copy the result from the offline computer again. If that screen is closed, compare with the result check you wrote down. If you wrote none down and you made a creator recovery sheet, run mr-sitting restore-sheet --network {n} --photo <photo of the printed sheet> on the offline computer: it shows the result check recorded on the sheet. That photo is a copy of every seed on the sheet: delete it afterwards from the phone or camera that took it, from that phone's recently deleted album and cloud photo backup, from the drive and from any computer that copied it. With no sheet, run the sitting again from the same approval, then destroy every plate and paper of the seeds made in the first sitting. A plate or paper made there for a seed you brought is still a backup of that seed: keep it unless you still hold that seed's own backup. Destroy that sitting's recovery sheet if one was made, and delete every photo of it."
        )
    };
    for n in ["main", "signet", "testnet", "regtest"] {
        assert_eq!(CreateModel::compare_note(n), want(n));
    }
    assert_eq!(CreateModel::compare_note("testnet4"), want("testnet"));
    assert!(!CreateModel::compare_note("testnet4").contains("testnet4"));
    let (ex, _d, _a, _h) = b_rig();
    assert_eq!(ex.m.offline_network().as_deref(), Some("signet"));
}

/// Pw25: RF-G7 and RF-G8 keep their texts.
#[test]
fn rv_import_core_and_settings_refusals_kept() {
    let (mut ex, _d, a, h) = b_rig();
    let file = v2_result(&a, &h);
    let mut core = file.clone();
    core["core"]["holders"] = serde_json::json!("[]");
    assert_eq!(ex.m.import_offline_result(&core), Err(RF_G7.to_owned()));
    ex.m.set_sibling_tick(true);
    ex.m.set_person_name(ex.b, "Robert");
    assert_eq!(ex.m.import_offline_result(&file), Err(RF_G8.to_owned()));
}

/// Pw46 (architect-rw2-groupb-1209 Q1): either receipt hash changed in one hex digit is RF-G4.
#[test]
fn rv_import_refuses_altered_receipt_hashes() {
    let (mut ex, _d, a, h) = b_rig();
    let file = v2_result(&a, &h);
    for key in ["core_sha256", "inventory_sha256"] {
        let bad = flip_digit(&file, key);
        assert_eq!(
            ex.m.import_offline_result(&bad),
            Err(RF_G4.to_owned()),
            "{key}"
        );
        assert_eq!(
            refugium_view::create::sitting::offline::check_sitting_receipt(
                &bad["core"],
                &bad["receipt"],
                "signet"
            ),
            Err(RF_G4.to_owned()),
            "{key}"
        );
    }
    let n = file["receipt"]["items"].as_array().unwrap().len();
    assert_eq!(
        refugium_view::create::sitting::offline::check_sitting_receipt(
            &file["core"],
            &file["receipt"],
            "signet"
        ),
        Ok(n)
    );
    try_import(&mut ex.m, &file).unwrap();
}

/// The golden result of mnemonic-refugium cf4674ad (`mr-sitting` tests/fixtures/receipt-v1.golden.json,
/// copied byte for byte; sha256 edbae57b20453f3a0d591bc0a1fbd4dad17a4fbd4a626039c581653818badfed).
const MR_GOLDEN: &str = include_str!("fixtures/receipt-v1.golden.json");

#[test]
fn rv_import_takes_mr_golden_receipt() {
    use refugium_view::create::sitting::offline::check_sitting_receipt;
    let file: serde_json::Value = serde_json::from_str(MR_GOLDEN).unwrap();
    let count = file["receipt"]["items"].as_array().unwrap().len();
    assert_eq!(count, 74, "the golden's item count");
    assert_eq!(
        check_sitting_receipt(&file["core"], &file["receipt"], "signet"),
        Ok(count),
        "reader and writer agree on every field (PD-6)"
    );
    for key in ["core_sha256", "inventory_sha256"] {
        let mut bad = file.clone();
        let h = bad["receipt"][key].as_str().unwrap().to_owned();
        let first = if h.starts_with('0') { '1' } else { '0' };
        bad["receipt"][key] = serde_json::Value::String(format!("{first}{}", &h[1..]));
        assert_eq!(
            check_sitting_receipt(&bad["core"], &bad["receipt"], "signet"),
            Err(RF_G4.to_owned()),
            "{key} changed in one hex digit"
        );
    }
}

// ---- RW-2 group C wiring: the walk is built at import and kept with its record -----------------

/// An accepted v2 import of the example wallet; the model after `import_offline_result`.
fn imported_example() -> CreateModel {
    use refugium_view::create::RealApi;
    let mut ex = example();
    all_to(&mut ex.m, Make::Draws);
    ex.m.set_sibling_tick(true);
    let dir = TempDir::new();
    ex.m.choose_sitting_folder(dir.path());
    assert!(matches!(
        ex.m.export_plan(&idle_node(), &RealApi),
        ExportOutcome::Written(_)
    ));
    let tip = refugium_node::node::Tip {
        blocks: 200000,
        mediantime: NOW - 600,
    };
    let path = ex.m.approve_offline_sitting(tip).unwrap();
    let a: serde_json::Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    let h = handback_for(ex.m.exported_plan().unwrap(), &[], false);
    let mut packet = v2_result(&a, &h);
    // The receipt's seeds, as mr-sitting writes them: a letter, its holder, how it was made.
    let seeds: Vec<serde_json::Value> = handback::parse(h.as_bytes())
        .unwrap()
        .keys
        .iter()
        .map(|k| {
            serde_json::json!({"letter":k.letter.to_string(),"holder":k.person,
                "origin":"drawn","passphrase":"none"})
        })
        .collect();
    packet["receipt"]["seeds"] = serde_json::json!(seeds);
    let _ = ex.m.import_offline_result(&packet);
    ex.m.confirm_offline_result_check();
    ex.m.import_offline_result(&packet).unwrap();
    ex.m
}

/// An accepted v2 import of the example wallet with a phone wallet (a hot seat); the model after `import_offline_result`.
fn imported_hot_example() -> CreateModel {
    use refugium_view::create::RealApi;
    let mut ex = example();
    assert!(ex.m.set_phone_wallet(true));
    all_to(&mut ex.m, Make::Draws);
    ex.m.set_sibling_tick(true);
    let dir = TempDir::new();
    ex.m.choose_sitting_folder(dir.path());
    assert!(matches!(
        ex.m.export_plan(&idle_node(), &RealApi),
        ExportOutcome::Written(_)
    ));
    let tip = refugium_node::node::Tip {
        blocks: 200000,
        mediantime: NOW - 600,
    };
    let path = ex.m.approve_offline_sitting(tip).unwrap();
    let a: serde_json::Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    let plan = mr_codec::sitting::plan::parse(ex.m.exported_plan().unwrap()).unwrap();
    let mut hot = hot_block('B', 24, 5, "L");
    if let Some(hp) = &plan.hot {
        if let mr_codec::sitting::plan::HotParent::Letter { words, .. } = hp.parent {
            hot.words = words;
        }
        hot.seat = hp.seat.as_ref().map(|s| s.seat);
    }
    let h = with_hot(
        &handback_for(ex.m.exported_plan().unwrap(), &[], false),
        Some(hot),
    );
    let mut packet = v2_result(&a, &h);
    // The receipt's seeds, as mr-sitting writes them: a letter, its holder, how it was made.
    let seeds: Vec<serde_json::Value> = handback::parse(h.as_bytes())
        .unwrap()
        .keys
        .iter()
        .map(|k| {
            serde_json::json!({"letter":k.letter.to_string(),"holder":k.person,
                "origin":"drawn","passphrase":"none"})
        })
        .collect();
    packet["receipt"]["seeds"] = serde_json::json!(seeds);
    let _ = ex.m.import_offline_result(&packet);
    ex.m.confirm_offline_result_check();
    ex.m.import_offline_result(&packet).unwrap();
    ex.m
}

/// Gap 2c (review s2 I-3, the phone-rows plant): a card with a hot seat lists its phone wallet's
/// accounts, `BIP <n>: <first address>`, from the card's own first receive addresses; a card
/// without one lists none.
#[test]
fn rw2_gap2c_phone_rows_list_the_hot_seat_accounts() {
    let m = imported_hot_example();
    assert!(
        m.walk().unwrap().input().hot.is_some(),
        "the walk has a hot seat"
    );
    let rows = m.walk_phone_accounts();
    assert!(!rows.is_empty(), "a hot seat's accounts are listed");
    let mut accounts: Vec<u16> = Vec::new();
    for r in &rows {
        let (acct, addr) = r.split_once(": ").expect("BIP <n>: <address>");
        accounts.push(acct.strip_prefix("BIP ").unwrap().parse().unwrap());
        assert!(addr.len() > 20, "{r}");
    }
    accounts.sort_unstable();
    assert_eq!(accounts, [44, 49, 84, 86], "{rows:?}");
    assert!(imported_example().walk_phone_accounts().is_empty());
}

#[test]
fn walk_is_built_at_import_from_the_receipt_and_card() {
    let mut m = imported_example();
    let w = m.walk().expect("an accepted import leaves the Open walk");
    let input = w.input();
    assert!(!input.seeds.is_empty(), "the receipt's seeds");
    assert!(
        input.seeds.iter().all(|s| s.fp.len() == 8),
        "the hand-back's fingerprints"
    );
    assert!(!input.refuges.is_empty(), "the card's refuges");
    assert!(
        input
            .refuges
            .iter()
            .all(|r| !r.paths.is_empty() && !r.seat_letters.contains(&'?')),
        "every refuge has its paths and every seat its letter"
    );
    // Kept bytes resume at the same screen, with the answers given.
    m.walk_mut().unwrap().skip();
    let (input_bytes, record_bytes) = m.walk_bytes().expect("the walk has bytes to keep");
    let mut other = imported_example();
    assert!(other.resume_walk(&input_bytes, &record_bytes));
    assert_eq!(other.walk().unwrap().screen(), m.walk().unwrap().screen());
    assert!(!other.resume_walk(b"nope", &record_bytes));
}

// ---- RW-2 walk gaps 2a-2c (walk gaps of continuation 7, ruling 2 of -2h) ----------------------

/// The first seed letter that sits at refuge 0 of the imported example.
fn walk_letter_at_refuge0(m: &CreateModel) -> char {
    let w = m.walk().expect("the import leaves the walk");
    *w.input().refuges[0]
        .seat_letters
        .iter()
        .find(|l| w.input().seeds.iter().any(|s| s.letter == **l))
        .expect("a seed sits at refuge 0")
}

/// Gap 2a: with no node, OP-ADDR shows its reason line and only Back and Skip (fail closed:
/// no address, so nothing to compare or count).
#[test]
fn rw2_gap2a_op_addr_without_node_shows_reason_and_back_skip_only() {
    use refugium_view::create::walk::SeedScreen;
    let mut m = imported_example();
    let l = walk_letter_at_refuge0(&m);
    let w = m.walk_mut().unwrap();
    w.set_connected(false);
    assert_eq!(
        w.seed_text(SeedScreen::Addr(l, 0)),
        "Connect to your node to see this address."
    );
    assert_eq!(w.seed_buttons(SeedScreen::Addr(l, 0)), ["Skip", "Back"]);
}

/// Gap 2a: connected, the address is read from the node first: the page says so, then shows
/// the address (or the line the read ended with), and the match buttons come with an address.
#[test]
fn rw2_gap2a_op_addr_connected_waits_then_shows_address_or_line() {
    use refugium_view::create::walk::SeedScreen;
    let mut m = imported_example();
    let l = walk_letter_at_refuge0(&m);
    let w = m.walk_mut().unwrap();
    w.set_connected(true);
    assert_eq!(
        w.seed_text(SeedScreen::Addr(l, 0)),
        "Reading this address from your node."
    );
    assert_eq!(w.seed_buttons(SeedScreen::Addr(l, 0)), ["Skip", "Back"]);
    w.set_address_line(0, "mr refused the request.");
    assert_eq!(
        w.seed_text(SeedScreen::Addr(l, 0)),
        "mr refused the request."
    );
    assert_eq!(w.seed_buttons(SeedScreen::Addr(l, 0)), ["Skip", "Back"]);
    w.set_first_address(0, "tb1qfirstaddress");
    assert!(
        w.seed_text(SeedScreen::Addr(l, 0))
            .ends_with("tb1qfirstaddress")
    );
    assert_eq!(
        w.seed_buttons(SeedScreen::Addr(l, 0)),
        ["Yes, it matches", "No, it is different", "Skip", "Back"]
    );
}

/// Gap 2b: "Connect" on the node screen asks the screen for the existing node-connect path;
/// "Skip" does not.
#[test]
fn rw2_gap2b_connect_button_asks_for_the_node_connect_path() {
    use refugium_view::create::walk::{Screen, WalkRecord};
    use refugium_view::create::walk_ui::{WalkAction, WalkUi};
    let mut m = imported_example();
    let w = m.walk_mut().unwrap();
    w.set_connected(false);
    assert_eq!(w.screen(), Screen::Node);
    let mut ui = WalkUi::new();
    let buttons = ui.view(w, &[]).buttons;
    let connect = buttons.iter().position(|b| b == "Connect").unwrap();
    let skip = buttons.iter().position(|b| b == "Skip").unwrap();
    assert_eq!(ui.press(w, &[], None, connect), Some(WalkAction::Connect));
    assert_eq!(w.screen(), Screen::Node, "Connect alone leaves the screen");
    assert_eq!(ui.press(w, &[], None, skip), None);
    assert_eq!(w.screen(), Screen::Devices);
    let _ = WalkRecord::new();
}

/// Gap 2c: the phone wallet's rows come from the card's phone wallet: none for a card with
/// none, and a chosen row is the account the record keeps.
#[test]
fn rw2_gap2c_phone_rows_come_from_the_card_and_a_row_is_kept() {
    use refugium_view::create::walk::{Screen, Walk, WalkRecord};
    use refugium_view::create::walk_ui::WalkUi;
    let m = imported_example();
    if m.walk().unwrap().input().hot.is_none() {
        assert!(
            m.walk_phone_accounts().is_empty(),
            "no phone wallet, no rows"
        );
    }
    let mut input = m.walk().unwrap().input().clone();
    input.hot = Some('P');
    input.phone_label = Some("Phone".to_owned());
    input.connected = true;
    let record = WalkRecord {
        screen: "phone".to_owned(),
        ..WalkRecord::new()
    };
    let mut w = Walk::resume(input, record);
    assert_eq!(w.screen(), Screen::Phone);
    let accounts = vec!["BIP 84: tb1qa".to_owned(), "BIP 86: tb1qb".to_owned()];
    let mut ui = WalkUi::new();
    let v = ui.view(&w, &accounts);
    assert_eq!(v.rows[0].text, "BIP 84: tb1qa");
    assert_eq!(ui.press(&mut w, &accounts, Some(1), 0), None);
    assert_eq!(w.record().phone, "matched BIP 86");
}

/// Gap 2d: the Finish screen's button leaves the walk (the page it led from shows again); the
/// kept record is unchanged, so a resume opens the walk at its Finish screen.
#[test]
fn rw2_gap2d_finish_leaves_the_walk() {
    use refugium_view::create::walk::{Screen, Walk, WalkRecord};
    use refugium_view::create::walk_ui::WalkUi;
    let m = imported_example();
    let record = WalkRecord {
        screen: "finish".to_owned(),
        ..WalkRecord::new()
    };
    let mut w = Walk::resume(m.walk().unwrap().input().clone(), record);
    assert_eq!(w.screen(), Screen::Finish);
    assert!(!w.is_left());
    let mut ui = WalkUi::new();
    let before = w.record().clone();
    assert_eq!(ui.press(&mut w, &[], None, 0), None);
    assert!(w.is_left(), "Finish leaves the walk");
    assert_eq!(
        *w.record(),
        before,
        "the kept record is not changed by leaving"
    );
}

/// Gap 2e: an answer is in the kept bytes at once (the autosave writes those bytes).
#[test]
fn rw2_gap2e_each_answer_is_kept_at_once() {
    let mut m = imported_example();
    let (_, before) = m.walk_bytes().expect("bytes");
    m.walk_mut().unwrap().skip();
    let (_, after) = m.walk_bytes().expect("bytes");
    assert_ne!(before, after, "the answer changed what is kept");
}

/// Review s1 I-4 / s2 I-1 ruling: OP-REG offers what it prints. Its screen has the two controls,
/// and the file they save is mr's policy for (k, e) at the import tip in the Coldcard file form
/// (`name`, `desc_template`, `keys_info`), named `<set id>-r<k>e<e>s0`.
#[test]
fn rw2_op_reg_offers_the_registration_file_and_qr() {
    use refugium_view::create::walk::SeedScreen;
    use refugium_view::create::walk_ui::{WalkAction, WalkUi};
    let mut m = imported_example();
    let letter = walk_letter_at_refuge0(&m);
    let mut ui = WalkUi::new();
    let w = m.walk_mut().unwrap();
    let buttons = w.seed_buttons(SeedScreen::Reg(letter, 0));
    assert!(
        buttons.contains(&"Save the registration file…".to_owned()),
        "{buttons:?}"
    );
    assert!(
        buttons.contains(&"Show it as a QR code".to_owned()),
        "{buttons:?}"
    );
    // Open the seed's screens up to OP-REG, then press each control.
    w.set_connected(false);
    let skip = ui
        .view(w, &[])
        .buttons
        .iter()
        .position(|b| b == "Skip")
        .unwrap();
    assert_eq!(ui.press(w, &[], None, skip), None);
    assert_eq!(w.screen(), refugium_view::create::walk::Screen::Devices);
    let rows = ui.view(w, &[]).rows;
    let (row, reg) = rows
        .iter()
        .enumerate()
        .find_map(|(i, r)| {
            r.buttons
                .iter()
                .position(|b| b.starts_with("Register") || b.starts_with("Load"))
                .map(|b| (i, b))
        })
        .expect("a Register button");
    assert_eq!(ui.press(w, &[], Some(row), reg), None);
    if let Some(done) = ui
        .view(w, &[])
        .buttons
        .iter()
        .position(|b| b == "Done" || b == "My device now holds my seed")
    {
        assert_eq!(ui.press(w, &[], None, done), None);
    }
    let fp = ui
        .view(w, &[])
        .buttons
        .iter()
        .position(|b| b == "It matches")
        .unwrap();
    assert_eq!(ui.press(w, &[], None, fp), None);
    let at_reg = ui.view(w, &[]);
    let save = at_reg
        .buttons
        .iter()
        .position(|b| b == "Save the registration file…")
        .unwrap();
    let qr = at_reg
        .buttons
        .iter()
        .position(|b| b == "Show it as a QR code")
        .unwrap();
    assert_eq!(
        ui.press(w, &[], None, save),
        Some(WalkAction::SaveRegistration(0))
    );
    assert_eq!(
        ui.press(w, &[], None, qr),
        Some(WalkAction::RegistrationQr(0))
    );
}

#[test]
fn rw2_registration_file_is_mrs_policy_for_the_refuge() {
    let m = imported_example();
    let file = m.walk_registration_file(0).expect("the file");
    let src = m.finish_source().unwrap();
    let held = refugium_view::create::finish::held_inputs(&src).unwrap();
    let e = m.walk().unwrap().input().refuges[0].epoch;
    let tip = m.minted().unwrap().tip;
    let req = mr_codec::api::MemberRequest {
        card: held.card.clone(),
        epoch: e,
        shape: None,
        slot: 0,
        keys: mr_codec::api::KeyRequest {
            keys: held.plates.clone(),
            ..Default::default()
        },
        tip: mr_codec::api::TipRequest {
            height: u32::try_from(tip.blocks).unwrap(),
            time: u32::try_from(tip.mediantime).unwrap(),
            accept_tip: false,
        },
        guards: mr_codec::api::GuardRequest {
            min_lead: 180,
            ..Default::default()
        },
        seat_checks: mr_codec::api::SeatCheckRequest {
            seat_check: held
                .seat_checks
                .iter()
                .filter_map(|s| mr_codec::seatcheck::parse(s).ok())
                .collect(),
        },
        ..Default::default()
    };
    let policy = std::thread::Builder::new()
        .stack_size(mr_codec::par::STACK_BYTES)
        .spawn(move || {
            let mut io = mr_codec::api::ScriptedIo::new("");
            let o = mr_codec::api::member_policy(
                req,
                refugium_view::restore::check::session_network(),
                &mut io,
            );
            let (_, p) = o.result.unwrap();
            let p = p.unwrap();
            (p.desc_template, p.keys_info)
        })
        .unwrap()
        .join()
        .unwrap();
    let id: String = src.set_id.chars().take(8).collect();
    let name = format!("{id}-r0e{e}s0");
    let want = serde_json::to_vec_pretty(&serde_json::json!({
        "name": name, "desc_template": policy.0, "keys_info": policy.1,
    }))
    .unwrap();
    assert_eq!(file.bytes, want);
    assert_eq!(file.file_name, format!("{name}.json"));
}

/// C-1 (the Receive limit): the card the import left limits Receive while the walk has no
/// count for the refuge, and lifts it once every seed of refuge 0 is counted; another card is
/// not limited by it.
#[test]
fn rw2_receive_limit_of_the_imported_card() {
    use refugium_view::create::walk::RcvCondition;
    let mut m = imported_example();
    let card = m
        .minted()
        .expect("the import leaves the card")
        .strings
        .clone();
    let n = m
        .receive_limit_for(&card, 0, 0)
        .expect("limited after the import");
    assert_eq!(n.condition, RcvCondition::None);
    assert!(
        m.receive_limit_for(&["mr1qother".to_owned()], 0, 0)
            .is_none()
    );
    let letters = m.walk().unwrap().input().refuges[0].seat_letters.clone();
    // Stand in for the completed OP-ADDR read before matching any device.
    m.walk_mut().unwrap().set_first_address(0, "tb1qexample");
    for l in letters {
        let w = m.walk_mut().unwrap();
        let _ = w.answer_fp(l, true);
        let _ = w.answer_addr(l, 0, true);
    }
    assert!(m.walk().unwrap().limit_lifted(0), "every seat counted");
    assert!(
        m.receive_limit_for(&card, 0, 0).is_none(),
        "the limit lifted"
    );
}

// ---- architect arch-f10f13-1211 scratch rows (walk-create F10) ---------------------------------

/// An accepted v2 import of the example wallet (every seed drawn), approved at `r`.
fn f10_imported_at(r: &refugium_view::create::sitting::ChainRef) -> CreateModel {
    use refugium_view::create::RealApi;
    let mut ex = example();
    all_to(&mut ex.m, Make::Draws);
    ex.m.set_sibling_tick(true);
    let dir = TempDir::new();
    ex.m.choose_sitting_folder(dir.path());
    assert!(matches!(
        ex.m.export_plan(&idle_node(), &RealApi),
        ExportOutcome::Written(_)
    ));
    let path = ex.m.approve_offline_chain(r).unwrap();
    let a: serde_json::Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    let h = handback_for(ex.m.exported_plan().unwrap(), &[], false);
    let mut packet = v2_result(&a, &h);
    let seeds: Vec<serde_json::Value> = handback::parse(h.as_bytes())
        .unwrap()
        .keys
        .iter()
        .map(|k| {
            serde_json::json!({"letter":k.letter.to_string(),"holder":k.person,
                "origin":"drawn","passphrase":"none"})
        })
        .collect();
    packet["receipt"]["seeds"] = serde_json::json!(seeds);
    let _ = ex.m.import_offline_result(&packet);
    ex.m.confirm_offline_result_check();
    ex.m.import_offline_result(&packet).unwrap();
    assert!(ex.m.minted().is_some(), "the import minted the card");
    ex.m
}

/// Create's finish, then Restore's Check and Watch on a node at `tip_blocks`; the objects of
/// every `importdescriptors` call.
fn f10_finish_imports(m: &CreateModel, tip_blocks: u64) -> Vec<serde_json::Value> {
    f10_finish_run(m, tip_blocks, false).0
}

/// As `f10_finish_imports`; `found`: the import finds a transaction, so item 7 runs one pass.
/// Gives the import objects and each `rescanblockchain` call's params.
fn f10_finish_run(
    m: &CreateModel,
    tip_blocks: u64,
    found: bool,
) -> (Vec<serde_json::Value>, Vec<Vec<serde_json::Value>>) {
    f10_finish_run_as(m, tip_blocks, found, false)
}

/// As `f10_finish_run`; `released`: the holder releases the held inputs, then types the same
/// inputs in again, so Restore runs them as the holder's own.
fn f10_finish_run_as(
    m: &CreateModel,
    tip_blocks: u64,
    found: bool,
    released: bool,
) -> (Vec<serde_json::Value>, Vec<Vec<serde_json::Value>>) {
    f10_at_processed(m, tip_blocks, found, released, tip_blocks, false)
}

fn f10_at_processed(
    m: &CreateModel,
    tip_blocks: u64,
    found: bool,
    released: bool,
    processed: u64,
    check_parked: bool,
) -> (Vec<serde_json::Value>, Vec<Vec<serde_json::Value>>) {
    use refugium_node::fake::Event;
    use serde_json::json;
    let src = m.finish_source().unwrap();
    let n = format!("watch-{}", &src.set_id[..8]);
    let held = refugium_view::create::finish::held_inputs(&src).unwrap();
    let mut r = refugium_view::restore::RestoreModel::new();
    let typed = (
        held.card.join("\n"),
        held.digest.clone(),
        held.plates.clone(),
        held.seat_checks.clone(),
    );
    r.hold(held);
    if released {
        r.release_held();
        assert!(!r.held());
        assert!(!r.edit_card(&typed.0));
        assert!(!r.edit_digest(&typed.1));
        for p in &typed.2 {
            let i = r.add_plate();
            assert!(!r.edit_plate(i, p));
        }
        for c in &typed.3 {
            let i = r.add_seat_check();
            assert!(!r.edit_seat_check(i, c));
        }
    }
    let info = json!({
        "chain": "signet", "blocks": tip_blocks, "headers": tip_blocks, "time": NOW,
        "mediantime": NOW - 300, "initialblockdownload": false,
        "pruned": false, "signet_challenge": "512103ad",
    });
    let sc = ScriptedCore::new().synced_but(NOW, Method::GetBlockchainInfo, info.clone());
    let mut node = idle_node();
    node.connect_with(&sc.factory(), &FixedClock(NOW), &cookie)
        .unwrap();
    assert_eq!(node.state(), &NodeState::Synced);
    sc.reply(Method::GetBlockchainInfo, info);
    let mut core = sc.clone();
    std::thread::scope(|s| {
        std::thread::Builder::new()
            .stack_size(mr_codec::par::STACK_BYTES)
            .spawn_scoped(s, || {
                r.check(
                    &mut node,
                    &mut core,
                    &FixedClock(NOW),
                    &refugium_view::restore::RealApi,
                )
            })
            .unwrap()
            .join()
            .unwrap()
    })
    .unwrap();
    sc.clear();
    assert!(
        r.step5(&node).state.watchable(),
        "{:?}",
        r.step5(&node).state
    );
    let wi = json!({
        "walletname": n, "private_keys_enabled": false, "descriptors": true,
        "scanning": false, "txcount": 0,
        "lastprocessedblock": { "hash": "00", "height": processed },
    });
    sc.reply(Method::ListWallets, json!([n]));
    sc.reply(Method::GetWalletInfo, wi.clone());
    sc.reply(Method::GetWalletInfo, wi.clone());
    sc.reply(
        Method::ListDescriptors,
        json!({ "wallet_name": n, "descriptors": [] }),
    );
    sc.reply(Method::GetWalletInfo, wi.clone());
    let ok: Vec<serde_json::Value> = (0..64).map(|_| json!({ "success": true })).collect();
    sc.reply(Method::ImportDescriptors, serde_json::Value::Array(ok));
    if found {
        let mut w1 = wi.clone();
        w1["txcount"] = json!(1);
        sc.reply(Method::GetWalletInfo, w1.clone());
        sc.reply(
            Method::RescanBlockchain,
            json!({ "start_height": 0, "stop_height": tip_blocks }),
        );
        sc.reply(Method::GetWalletInfo, w1);
    } else {
        sc.reply(Method::GetWalletInfo, wi);
    }
    let mut core = sc.clone();
    r.watch(
        &mut node,
        &mut core,
        &FixedClock(NOW),
        std::time::Duration::ZERO,
    )
    .unwrap();
    if check_parked {
        assert_eq!(
            r.step6(&node, std::time::Duration::ZERO).state,
            refugium_view::restore::Step6State::Watching
        );
        assert!(
            r.watching_set_id(&node, std::time::Duration::ZERO)
                .is_none()
        );
    }
    let rescans: Vec<Vec<serde_json::Value>> = sc
        .events()
        .into_iter()
        .filter_map(|e| match e {
            Event::Call {
                method: Method::RescanBlockchain,
                params,
                ..
            } => Some(params),
            _ => None,
        })
        .collect();
    let objects: Vec<serde_json::Value> = sc
        .events()
        .into_iter()
        .filter_map(|e| match e {
            Event::Call {
                method: Method::ImportDescriptors,
                params,
                ..
            } => Some(params),
            _ => None,
        })
        .flat_map(|p| p[0].as_array().cloned().unwrap_or_default())
        .collect();
    assert!(!objects.is_empty(), "the run imported nothing");
    (objects, rescans)
}

const ARCH_REF: Tip = Tip {
    blocks: 200000,
    mediantime: NOW - 600,
};

/// F10 (Brian 2026-12-11): every seed born in this sitting, the approval's reference read from
/// the node: the import scans from that reference less one day, not from the genesis block.
#[test]
fn f10_born_in_sitting_import_starts_at_the_approval() {
    let m = f10_imported_at(&refugium_view::create::sitting::ChainRef {
        tip: ARCH_REF,
        node: Some(ARCH_REF),
        typing_confirmed: false,
    });
    let stamps: Vec<serde_json::Value> = f10_finish_imports(&m, 200010)
        .iter()
        .map(|o| o["timestamp"].clone())
        .collect();
    let want = serde_json::json!(NOW - 600 - 86_400);
    assert!(
        stamps.iter().all(|t| *t == want),
        "import timestamps {stamps:?}, want every one {want}"
    );
}

/// F10: a typed reference with no node fact is not a fact the wallet holds: a full scan.
#[test]
fn f10_typed_reference_scans_the_whole_chain() {
    let m = f10_imported_at(&refugium_view::create::sitting::ChainRef {
        tip: ARCH_REF,
        node: None,
        typing_confirmed: false,
    });
    let stamps: Vec<serde_json::Value> = f10_finish_imports(&m, 200010)
        .iter()
        .map(|o| o["timestamp"].clone())
        .collect();
    assert!(
        stamps.iter().all(|t| *t == serde_json::json!(0)),
        "import timestamps {stamps:?}, want every one 0"
    );
}

/// F10: the reference ahead of the node's tip (another node, or one behind): a full scan.
#[test]
fn f10_reference_past_the_tip_scans_the_whole_chain() {
    let m = f10_imported_at(&refugium_view::create::sitting::ChainRef {
        tip: ARCH_REF,
        node: Some(ARCH_REF),
        typing_confirmed: false,
    });
    let stamps: Vec<serde_json::Value> = f10_finish_imports(&m, 199_990)
        .iter()
        .map(|o| o["timestamp"].clone())
        .collect();
    assert!(
        stamps.iter().all(|t| *t == serde_json::json!(0)),
        "import timestamps {stamps:?}, want every one 0"
    );
}

/// F10: item 7's pass after a born-in-sitting import starts at the approval's height less 144.
#[test]
fn f10_born_in_sitting_pass_starts_at_the_approval() {
    let m = f10_imported_at(&refugium_view::create::sitting::ChainRef {
        tip: ARCH_REF,
        node: Some(ARCH_REF),
        typing_confirmed: false,
    });
    let (_, rescans) = f10_finish_run(&m, 200010, true);
    assert_eq!(
        rescans,
        vec![vec![serde_json::json!(200000 - 144)]],
        "one pass, from the approval's height less 144"
    );
}

/// A Brought seed (Carol, heir1, `make existing`), every other seed drawn: never born in the sitting.
#[test]
fn f10r_brought_seed_scans_the_whole_chain() {
    use refugium_view::create::RealApi;
    let r = refugium_view::create::sitting::ChainRef {
        tip: ARCH_REF,
        node: Some(ARCH_REF),
        typing_confirmed: false,
    };
    let mut ex = example();
    all_to(&mut ex.m, Make::Draws);
    let carol = seed(ex.c, SeedKind::Heir);
    assert!(ex.m.set_seed_make(carol, Make::Existing));
    ex.m.set_sibling_tick(true);
    let dir = TempDir::new();
    ex.m.choose_sitting_folder(dir.path());
    assert!(matches!(
        ex.m.export_plan(&idle_node(), &RealApi),
        ExportOutcome::Written(_)
    ));
    let path = ex.m.approve_offline_chain(&r).unwrap();
    let a: serde_json::Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    let h = handback_for(ex.m.exported_plan().unwrap(), &[("heir1", 'K')], false);
    let mut packet = v2_result(&a, &h);
    let seeds: Vec<serde_json::Value> = handback::parse(h.as_bytes()).unwrap().keys.iter().map(|k| {
        let origin = if k.person == "heir1" { "brought" } else { "drawn" };
        serde_json::json!({"letter":k.letter.to_string(),"holder":k.person,"origin":origin,"passphrase":"none"})
    }).collect();
    packet["receipt"]["seeds"] = serde_json::json!(seeds);
    let _ = ex.m.import_offline_result(&packet);
    ex.m.confirm_offline_result_check();
    ex.m.import_offline_result(&packet).unwrap();
    assert!(ex.m.minted().is_some(), "the import minted the card");
    assert_eq!(
        ex.m.born_in_sitting(),
        None,
        "a brought seed is never born in the sitting"
    );
    let stamps: Vec<serde_json::Value> = f10_finish_imports(&ex.m, 200010)
        .iter()
        .map(|o| o["timestamp"].clone())
        .collect();
    assert!(
        stamps.iter().all(|t| *t == serde_json::json!(0)),
        "import timestamps {stamps:?}, want every one 0"
    );
}

/// As `f10_imported_at`, for a model `prep` has set up (it starts as `example()`, grown seeds
/// for the Creator and Heir); `brought` is the hand-back's brought seats.
fn f10_imported_with(
    r: &refugium_view::create::sitting::ChainRef,
    prep: impl FnOnce(&mut Ex),
    brought: &[(&str, char)],
) -> CreateModel {
    use refugium_view::create::RealApi;
    let mut ex = example();
    prep(&mut ex);
    ex.m.set_sibling_tick(true);
    let dir = TempDir::new();
    ex.m.choose_sitting_folder(dir.path());
    assert!(matches!(
        ex.m.export_plan(&idle_node(), &RealApi),
        ExportOutcome::Written(_)
    ));
    let path = ex.m.approve_offline_chain(r).unwrap();
    let a: serde_json::Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    let h = handback_for(ex.m.exported_plan().unwrap(), brought, false);
    let mut packet = v2_result(&a, &h);
    let seeds: Vec<serde_json::Value> = handback::parse(h.as_bytes())
        .unwrap()
        .keys
        .iter()
        .map(|k| {
            let origin = if brought.iter().any(|(p, _)| *p == k.person) {
                "brought"
            } else {
                "drawn"
            };
            serde_json::json!({"letter":k.letter.to_string(),"holder":k.person,
                "origin":origin,"passphrase":"none"})
        })
        .collect();
    packet["receipt"]["seeds"] = serde_json::json!(seeds);
    let _ = ex.m.import_offline_result(&packet);
    ex.m.confirm_offline_result_check();
    ex.m.import_offline_result(&packet).unwrap();
    assert!(ex.m.minted().is_some(), "the import minted the card");
    ex.m
}

fn f10_ref_node() -> refugium_view::create::sitting::ChainRef {
    refugium_view::create::sitting::ChainRef {
        tip: ARCH_REF_F10,
        node: Some(ARCH_REF_F10),
        typing_confirmed: false,
    }
}

const ARCH_REF_F10: Tip = Tip {
    blocks: 200000,
    mediantime: NOW - 600,
};

fn f10_stamps(m: &CreateModel, tip: u64) -> Vec<serde_json::Value> {
    f10_finish_imports(m, tip)
        .iter()
        .map(|o| o["timestamp"].clone())
        .collect()
}

/// F10: a seed its holder brought was not born in the sitting: a full scan.
#[test]
fn f10_brought_seed_scans_the_whole_chain() {
    let m = f10_imported_with(
        &f10_ref_node(),
        |ex| {
            all_to(&mut ex.m, Make::Draws);
            let carol = seed(ex.c, SeedKind::Heir);
            assert!(ex.m.set_seed_make(carol, Make::Existing));
            assert!(ex.m.set_brought_letter(carol, Some('K')));
        },
        &[("heir1", 'K')],
    );
    assert!(m.born_in_sitting().is_none());
    assert!(
        f10_stamps(&m, 200010)
            .iter()
            .all(|t| *t == serde_json::json!(0))
    );
}

/// F10: seeds grown from the root are born in the sitting too: the start still applies.
#[test]
fn f10_grown_seeds_start_at_the_approval() {
    let m = f10_imported_with(&f10_ref_node(), |_| {}, &[]);
    assert!(m.born_in_sitting().is_some());
    let want = serde_json::json!(NOW - 600 - 86_400);
    assert!(f10_stamps(&m, 200010).iter().all(|t| *t == want));
}

/// F10: the node's tip equal to the approval's reference is not "past the tip".
#[test]
fn f10_reference_at_the_tip_starts_at_the_approval() {
    let m = f10_imported_at(&f10_ref_node());
    let want = serde_json::json!(NOW - 600 - 86_400);
    assert!(f10_stamps(&m, 200000).iter().all(|t| *t == want));
}

/// F10: a reference near the genesis block saturates at 0, never wraps.
#[test]
fn f10_reference_near_genesis_saturates_at_zero() {
    let r = refugium_view::create::sitting::ChainRef {
        tip: Tip {
            blocks: 100,
            mediantime: NOW - 600,
        },
        node: Some(Tip {
            blocks: 100,
            mediantime: NOW - 600,
        }),
        typing_confirmed: false,
    };
    let m = f10_imported_at(&r);
    assert!(
        f10_stamps(&m, 120)
            .iter()
            .all(|t| *t == serde_json::json!(NOW - 600 - 86_400))
    );
    let (_, rescans) = f10_finish_run(&m, 120, true);
    assert_eq!(rescans, vec![vec![serde_json::json!(0)]]);
}

/// F10: a born finish, released and run as a Restore, scans the whole chain (timestamp 0).
#[test]
fn f10_released_finish_restores_with_a_full_scan() {
    let m = f10_imported_at(&f10_ref_node());
    let want = serde_json::json!(NOW - 600 - 86_400);
    assert!(
        f10_stamps(&m, 200010).iter().all(|t| *t == want),
        "held: born start"
    );
    let (objects, _) = f10_finish_run_as(&m, 200010, false, true);
    let stamps: Vec<serde_json::Value> = objects.iter().map(|o| o["timestamp"].clone()).collect();
    assert!(
        stamps.iter().all(|t| *t == serde_json::json!(0)),
        "import timestamps {stamps:?}, want every one 0"
    );
}

/// W2-28 item 4 (architect 2026-12-11): an edit after the approval keeps it, but while the
/// settings differ from it (the import's RF-G8 test) step 5 does not open and the seat step's
/// bar says why; undoing the edit opens step 5 on the same approval.
#[test]
fn edit_after_offline_approval_closes_step_5_with_the_reason() {
    let (mut ex, _dir) = offline_rig();
    let tip = tip_at(200_000, NOW - 600);
    let v = ex.m.preview_offline_sitting(tip).unwrap();
    ex.m.accept_offline_preview(&v).unwrap();
    let a = ex.m.retained_offline_approval().unwrap().clone();
    assert!(ex.m.open_step(ex.m.seat_step()));
    assert!(ex.m.step_open(5));
    // The review's sequence: switch Carol's seed to Brought after the approval.
    let carol = seed(ex.c, SeedKind::Heir);
    assert!(ex.m.set_seed_make(carol, Make::Existing));
    assert!(ex.m.sibling_tick(), "the rig ticked other cards");
    assert!(
        !ex.m.step_open(5),
        "step 5 opens on an approval the import would refuse"
    );
    let bar = ex.m.action_bar(&idle_node());
    assert_eq!(
        bar.primary.map(|b| (b.label, b.enabled)),
        Some(("Continue to Sitting".to_owned(), false))
    );
    let changed = "The wallet settings changed after the approval was made. Undo the change to use that approval again, or set the approval aside first; backups already made from it could then not be imported.";
    assert_eq!(bar.reason.as_deref(), Some(changed));
    // The changed settings come first when the other-cards question also waits.
    ex.m.set_sibling_tick(false);
    assert_eq!(
        ex.m.action_bar(&idle_node()).reason.as_deref(),
        Some(changed)
    );
    ex.m.set_sibling_tick(true);
    assert_eq!(
        ex.m.retained_offline_approval(),
        Some(&a),
        "the approval is kept (W2-28 item 4)"
    );
    // Undone: step 5 opens again on the same approval, with no reason.
    assert!(ex.m.set_seed_make(carol, Make::Draws));
    assert!(ex.m.step_open(5));
    let bar = ex.m.action_bar(&idle_node());
    assert_eq!(bar.primary.map(|b| b.enabled), Some(true));
    assert_eq!(bar.reason, None);
}

/// The other-cards tick is the returning creator's answer, not an approved setting (the
/// import takes the live tick): toggling it after the approval keeps step 5 open.
#[test]
fn other_cards_tick_after_offline_approval_keeps_step_5() {
    let (mut ex, _dir) = offline_rig();
    let tip = tip_at(200_000, NOW - 600);
    let v = ex.m.preview_offline_sitting(tip).unwrap();
    ex.m.accept_offline_preview(&v).unwrap();
    assert!(ex.m.open_step(ex.m.seat_step()));
    ex.m.set_sibling_tick(false);
    assert!(!ex.m.other_cards_asked());
    assert!(ex.m.step_open(5), "the tick alone closed step 5");
    assert_eq!(ex.m.action_bar(&idle_node()).reason, None);
}

/// A held approval with a Brought seed whose other-cards tick is taken back: the seat step's
/// bar names the question that blocks step 5 (walk-create F13 F1 observation: reason was empty).
#[test]
fn held_offline_approval_untick_names_the_other_cards_question() {
    use refugium_view::create::RealApi;
    let mut ex = example();
    let d = person(&mut ex.m, "Dave", &[Role::Heir]);
    add_path(&mut ex.m, ex.vault, &[d], PathKind::SecondaryHeir);
    all_to(&mut ex.m, Make::Draws);
    assert!(ex.m.set_seed_make(seed(ex.c, SeedKind::Heir), Make::Existing));
    ex.m.set_sibling_tick(true);
    let dir = TempDir::new();
    ex.m.choose_sitting_folder(dir.path());
    assert!(matches!(
        ex.m.export_plan(&idle_node(), &RealApi),
        ExportOutcome::Written(_)
    ));
    let tip = tip_at(200_000, NOW - 600);
    let v = ex.m.preview_offline_sitting(tip).unwrap();
    assert!(ex.m.other_cards_shown());
    ex.m.accept_offline_preview(&v).unwrap();
    assert!(ex.m.open_step(ex.m.seat_step()));
    assert!(!ex.m.other_cards_shown());
    let brought = seed(ex.c, SeedKind::Heir);
    assert!(!ex.m.offline_approval_changed());
    assert!(ex.m.set_seed_make(brought, Make::Draws));
    assert!(ex.m.offline_approval_changed());
    assert!(ex.m.set_seed_make(brought, Make::Existing));
    assert!(!ex.m.offline_approval_changed());
    ex.m.set_sibling_tick(false);
    assert!(ex.m.other_cards_shown());
    assert!(!ex.m.step_open(5));
    assert_eq!(
        ex.m.action_bar(&idle_node()).reason.as_deref(),
        Some("The sitting waits for your answer about other cards (step 4).")
    );
}

/// Adding a person, a refuge and a path and removing them again after the approval moves only
/// the id counters: it is undone, and the same result imports (W2-28 item 4 "until the edit is
/// undone").
#[test]
fn add_and_remove_a_person_after_offline_approval_is_undone() {
    let (mut ex, _dir) = offline_rig();
    let tip = tip_at(200_000, NOW - 600);
    let v = ex.m.preview_offline_sitting(tip).unwrap();
    ex.m.accept_offline_preview(&v).unwrap();
    let a = ex.m.retained_offline_approval().unwrap().clone();
    let h = handback_for(ex.m.exported_plan().unwrap(), &[], false);
    let packet = v2_result(&a, &h);
    let eve = ex.m.add_person();
    ex.m.remove_person(eve);
    assert!(ex.m.step_open(5), "a removed person still closes step 5");
    let r = ex.m.add_refuge(Band::Vault).unwrap();
    add_path(&mut ex.m, r, &[ex.c], PathKind::PrimaryHeir);
    ex.m.remove_refuge(r);
    assert!(ex.m.step_open(5), "a removed refuge still closes step 5");
    assert_eq!(
        ex.m.import_offline_result(&packet),
        Err(RESULT_CHECK_ASK.to_owned())
    );
    ex.m.confirm_offline_result_check();
    ex.m.import_offline_result(&packet).unwrap();
    assert!(ex.m.minted().is_some());
}

#[test]
fn other_edits_after_offline_approval_close_step_5_until_undone() {
    let (mut ex, _dir) = offline_rig();
    let tip = tip_at(200_000, NOW - 600);
    let v = ex.m.preview_offline_sitting(tip).unwrap();
    ex.m.accept_offline_preview(&v).unwrap();
    assert!(ex.m.open_step(ex.m.seat_step()));
    assert!(ex.m.step_open(5));
    let eve = ex.m.add_person();
    assert!(!ex.m.step_open(5), "a kept new person");
    ex.m.remove_person(eve);
    assert!(ex.m.step_open(5), "undone");
    let r = ex.m.add_refuge(Band::Vault).unwrap();
    assert!(!ex.m.step_open(5), "a kept new refuge");
    ex.m.remove_refuge(r);
    assert!(ex.m.step_open(5), "undone");
    let d = ex.m.people()[0];
    ex.m.set_name(d, "Renamed");
    assert!(!ex.m.step_open(5), "a renamed person");
}

#[test]
fn edit_after_the_import_does_not_report_a_changed_approval() {
    let (mut ex, _dir) = offline_rig();
    let tip = tip_at(200_000, NOW - 600);
    let v = ex.m.preview_offline_sitting(tip).unwrap();
    ex.m.accept_offline_preview(&v).unwrap();
    let a = ex.m.retained_offline_approval().unwrap().clone();
    let h = handback_for(ex.m.exported_plan().unwrap(), &[], false);
    let packet = v2_result(&a, &h);
    assert_eq!(
        ex.m.import_offline_result(&packet),
        Err(RESULT_CHECK_ASK.to_owned())
    );
    ex.m.confirm_offline_result_check();
    ex.m.import_offline_result(&packet).unwrap();
    let carol = seed(ex.c, SeedKind::Heir);
    assert!(ex.m.set_seed_make(carol, Make::Existing));
    assert!(
        !ex.m.offline_approval_changed(),
        "changed reported after import"
    );
}

/// BW 4.4 (architect-public-kit-skip-1212): a public item whose printed page was not read back is
/// taken, and OP-OK names it instead of saying every backup was read back; the state on a seed
/// item, or in a skipped receipt, is still RF-G4.
#[test]
fn rv_import_printed_not_read_back_public_item() {
    let (mut ex, _d, a, h) = b_rig();
    let file = v2_result(&a, &h);
    let items = file["receipt"]["items"].as_array().unwrap().clone();
    let public = items
        .iter()
        .position(|i| i["kind"] == "mr1" || i["kind"] == "mk1")
        .expect("a public item");
    let seed = items
        .iter()
        .position(|i| i["kind"] == "seed")
        .expect("a seed item");
    let mut on_seed = file.clone();
    on_seed["receipt"]["items"][seed]["state"] = serde_json::json!("printed-not-read-back");
    on_seed["receipt"]["items"][seed]["copies"] = serde_json::json!([]);
    assert_eq!(
        ex.m.import_offline_result(&on_seed),
        Err(RF_G4.to_owned()),
        "a seed item"
    );
    let mut ok = file.clone();
    ok["receipt"]["items"][public]["state"] = serde_json::json!("printed-not-read-back");
    ok["receipt"]["items"][public]["copies"] = serde_json::json!([]);
    try_import(&mut ex.m, &ok).unwrap();
    assert!(ex.m.minted().is_some());
    // Every accepted kind (s2 I-1): mr1, mk1 from the inventory; md1 and label as SI-7b items.
    for kind in ["mr1", "mk1", "md1", "label"] {
        let (mut ex, _d, a, h) = b_rig();
        let mut f = v2_result(&a, &h);
        let arr = f["receipt"]["items"].as_array().unwrap().clone();
        if kind == "mr1" || kind == "mk1" {
            let Some(p) = arr.iter().position(|i| i["kind"] == kind) else {
                continue;
            };
            f["receipt"]["items"][p]["state"] = serde_json::json!("printed-not-read-back");
            f["receipt"]["items"][p]["copies"] = serde_json::json!([]);
        } else {
            let n = arr.len();
            f["receipt"]["seeds"] = serde_json::json!([{"letter":"root N"}]);
            f["receipt"]["items"].as_array_mut().unwrap().push(serde_json::json!({"index":n,"kit":"x","label":"x","kind":kind,"state":"printed-not-read-back","copies":[]}));
        }
        assert!(try_import(&mut ex.m, &f).is_ok(), "PRINTED {kind} refused");
    }
    // A skipped receipt (s2 I-2): one PRINTED public item among skipped ones is still RF-G4.
    let (mut ex2, _d2, a2, h2) = b_rig();
    let mut mixed = v2_result(&a2, &h2);
    mixed["receipt"]["test_network_skip"] = serde_json::json!(true);
    for i in mixed["receipt"]["items"].as_array_mut().unwrap() {
        i["state"] = serde_json::json!("skipped-test-network");
        i["copies"] = serde_json::json!([]);
    }
    mixed["receipt"]["items"][public]["state"] = serde_json::json!("printed-not-read-back");
    assert_eq!(
        ex2.m.import_offline_result(&mixed),
        Err(RF_G4.to_owned()),
        "PRINTED in a skipped receipt"
    );
    let kits: std::collections::BTreeSet<&str> =
        items.iter().map(|i| i["kit"].as_str().unwrap()).collect();
    assert_eq!(
        ex.m.import_banner(),
        Some(format!(
            "{} backups in {} kits were made in the sitting. Every one was read back except these printed public items, whose read-back was skipped: {} · {}.{OP_KIT_NOTES}",
            items.len(),
            kits.len(),
            items[public]["kit"].as_str().unwrap(),
            items[public]["label"].as_str().unwrap()
        ))
    );
}

/// BW 4.4 (walk-qr3 W7, rw#299 s1 I1): the receipt's own `kind` is not trusted for an inventory
/// item; a seed item labelled mr1 with PRINTED is RF-G4 and nothing is imported.
#[test]
fn rv_import_printed_not_read_back_kind_from_inventory() {
    let (mut ex, _d, a, h) = b_rig();
    let file = v2_result(&a, &h);
    let items = file["receipt"]["items"].as_array().unwrap().clone();
    let seed = items
        .iter()
        .position(|i| i["kind"] == "seed")
        .expect("a seed item");
    let mut bad = file.clone();
    bad["receipt"]["items"][seed]["kind"] = serde_json::json!("mr1");
    bad["receipt"]["items"][seed]["state"] = serde_json::json!("printed-not-read-back");
    bad["receipt"]["items"][seed]["copies"] = serde_json::json!([]);
    assert_eq!(
        try_import(&mut ex.m, &bad).err(),
        Some(RF_G4.to_owned()),
        "a seed inventory item relabelled mr1 was taken"
    );
    assert!(ex.m.minted().is_none(), "something was imported");
}

/// BW 4.1 `receipt_states` (D28, architect-skip-capability-1212): the approval names the receipt
/// states this Refugium Wallet takes at import, so mr-sitting may offer the printed read-back skip;
/// any other list is refused offline. An approval without it (written before D28 and kept in the
/// draft over the update) is still ready offline, previewed unchanged and imported.
#[test]
fn rv_approval_names_receipt_states() {
    use refugium_view::create::sitting::ChainRef;
    let (ex, _d, a, h) = b_rig();
    assert_eq!(
        a["receipt_states"],
        serde_json::json!(["verified", "printed-not-read-back", "skipped-test-network"])
    );
    assert_eq!(CreateModel::offline_request(&a, None).unwrap(), "ready");
    let mut other = a.clone();
    other["receipt_states"] = serde_json::json!(["verified", "skipped-test-network"]);
    assert!(CreateModel::offline_request(&other, None).is_err());
    // An approval from before D28, kept in the draft across the update.
    let mut older = a.clone();
    older.as_object_mut().unwrap().remove("receipt_states");
    assert_eq!(CreateModel::offline_request(&older, None).unwrap(), "ready");
    let mut draft: serde_json::Value = serde_json::from_slice(&ex.m.to_draft()).unwrap();
    draft["sitting"]["offline_approval"] = older.clone();
    let mut m = CreateModel::new();
    m.set_now(NOW);
    assert!(m.from_draft(draft.to_string().as_bytes()));
    assert_eq!(m.retained_offline_approval(), Some(&older));
    let at = ChainRef {
        tip: Tip {
            blocks: 200000,
            mediantime: NOW - 600,
        },
        node: None,
        typing_confirmed: false,
    };
    assert_eq!(m.preview_offline_chain(&at), Ok(older.clone()));
    try_import(&mut m, &v2_result(&older, &h)).unwrap();
    assert!(m.minted().is_some());
}

#[test]
fn printed_banner_separates_both_public_items() {
    let (mut ex, _d, a, h) = b_rig();
    let mut file = v2_result(&a, &h);
    file["receipt"]["seeds"] = serde_json::json!([{"letter":"root N"}]);
    let items = file["receipt"]["items"].as_array_mut().unwrap();
    for (kit, label, kind) in [("kit one", "first", "md1"), ("kit two", "second", "label")] {
        let index = items.len();
        items.push(serde_json::json!({"index":index,"kit":kit,"label":label,"kind":kind,"state":"printed-not-read-back","copies":[]}));
    }
    try_import(&mut ex.m, &file).unwrap();
    let banner = ex.m.import_banner().unwrap();
    assert!(
        banner.contains("kit one · first; kit two · second"),
        "{banner}"
    );
}

#[test]
fn f10_equal_height_compares_median_time() {
    for (delta, expected) in [(0, NOW - 300 - 86_400), (1, 0)] {
        let tip = Tip {
            blocks: 200_000,
            mediantime: NOW - 300 + delta,
        };
        let m = f10_imported_at(&refugium_view::create::sitting::ChainRef {
            tip,
            node: Some(tip),
            typing_confirmed: false,
        });
        let stamps = f10_stamps(&m, tip.blocks);
        assert!(!stamps.is_empty());
        assert!(
            stamps.iter().all(|t| *t == serde_json::json!(expected)),
            "{delta} {stamps:?}"
        );
    }
}

#[test]
fn f10_scan_start_must_have_been_processed() {
    let m = f10_imported_at(&f10_ref_node());
    for (processed, start) in [
        (199_855, vec![]),
        (199_856, vec![serde_json::json!(199_856)]),
    ] {
        let (_, rescans) = f10_at_processed(&m, 200_010, true, false, processed, true);
        assert_eq!(rescans, vec![start]);
    }
}

// ---- the consents `mr` asks of the policy, offered before the approval ------------------

use refugium_view::create::Consent;

/// The tip the offline rows approve at.
const SET_END_TIP: Tip = Tip {
    blocks: 200_000,
    mediantime: NOW - 600,
};

/// Alice and Bob's vault with a Secondary heir path, its two last paths dated, the plan exported.
fn dated_sitting(second: &str) -> (Ex, TempDir) {
    use refugium_view::create::menu::path::NbMode;
    let mut ex = example();
    let (vault, d) = (ex.vault, person(&mut ex.m, "Dave", &[Role::Heir]));
    add_path(&mut ex.m, vault, &[d], PathKind::SecondaryHeir);
    let paths = ex.m.paths(vault);
    for p in &paths[paths.len() - 2..] {
        ex.m.set_nb_on(*p, true);
        ex.m.set_nb_mode(*p, NbMode::Date);
    }
    set_dates(&mut ex, ["2027-10-03", second]);
    all_to(&mut ex.m, Make::Draws);
    ex.m.set_sibling_tick(true);
    let dir = TempDir::new();
    ex.m.choose_sitting_folder(dir.path());
    export_again(&mut ex.m);
    (ex, dir)
}

/// The dates of the vault's last two paths.
fn set_dates(ex: &mut Ex, dates: [&str; 2]) {
    use refugium_view::create::menu::path::Field;
    let paths = ex.m.paths(ex.vault);
    for (p, date) in paths[paths.len() - 2..].iter().zip(dates) {
        ex.m.set_field(*p, Field::NotBefore, date);
    }
}

fn export_again(m: &mut CreateModel) {
    use refugium_view::create::RealApi;
    let out = m.export_plan(&idle_node(), &RealApi);
    assert!(
        matches!(out, ExportOutcome::Written(_) | ExportOutcome::Unchanged(_)),
        "{out:?}"
    );
}

/// The set-end box's words, from the lines `mr` printed.
fn set_end_words_of(mr: &str) -> String {
    let lines: Vec<&str> = mr
        .lines()
        .map(|l| l.strip_prefix("mr: ").unwrap_or(l))
        .filter(|l| l.contains("before the tip plus the horizon ("))
        .collect();
    let why = mr
        .lines()
        .find_map(|l| l.strip_prefix("why: "))
        .expect("mr says why");
    assert!(!lines.is_empty(), "{mr}");
    format!("I accept: {}; {why}.", lines.join("; "))
}

/// No approval is written; `mr` says why; its box is offered, unticked and enabled.
fn offline_asks(m: &mut CreateModel, tip: Tip) -> String {
    let why = m.preview_offline_sitting(tip).unwrap_err();
    assert_eq!(m.approve_offline_sitting(tip).unwrap_err(), why);
    assert!(m.retained_offline_approval().is_none(), "no approval");
    let offers = m.consent_offers(&idle_node());
    assert_eq!(
        offers.iter().map(|o| o.consent).collect::<Vec<_>>(),
        [Consent::AcceptSetEnd]
    );
    assert!(!offers[0].ticked, "never ticked by itself");
    assert!(offers[0].gate.enabled, "{:?}", offers[0].gate.reason);
    let label = offers[0].label.to_string();
    assert_eq!(label, set_end_words_of(&why));
    label
}

/// The holder ticks a box at the offline step: no Mint runs.
fn offline_tick(m: &mut CreateModel, c: Consent) {
    let call = m.begin_consent(c, &mut idle_node()).expect("may be ticked");
    assert!(call.is_none(), "no Mint before the hand-back");
}

fn approval(m: &mut CreateModel, tip: Tip) -> serde_json::Value {
    let path = m.approve_offline_sitting(tip).expect("approved");
    serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap()
}

#[test]
fn offline_set_end_box_comes_before_the_approval() {
    let (mut ex, _dir) = dated_sitting("2028-10-02");
    assert!(ex.m.consent_offers(&idle_node()).is_empty());
    let label = offline_asks(&mut ex.m, SET_END_TIP);
    assert!(label.contains("slot 0 ends at epoch "), "{label}");
    offline_tick(&mut ex.m, Consent::AcceptSetEnd);
    let shown = ex.m.preview_offline_sitting(SET_END_TIP).expect("ticked");
    assert_eq!(shown["consents"][5], true);
    let a = approval(&mut ex.m, SET_END_TIP);
    assert_eq!(a["consents"][5], true);
    let h = handback_for(ex.m.exported_plan().unwrap(), &[], false);
    let core =
        CreateModel::offline_request(&a, Some(&h)).expect("the card is made")["core"].clone();
    assert!(!core["card"].as_array().unwrap().is_empty());

    // The import keeps the box's words, and its tick takes the card back with no Mint.
    let packet = v2_result(&a, &h);
    assert_eq!(
        ex.m.import_offline_result(&packet),
        Err(RESULT_CHECK_ASK.to_owned())
    );
    ex.m.confirm_offline_result_check();
    ex.m.import_offline_result(&packet).unwrap();
    assert_eq!(ex.m.consent_offers(&idle_node())[0].label, label);
    ex.m.untick_consent(Consent::AcceptSetEnd);
    let mut node = synced_node();
    let call =
        ex.m.begin_consent(Consent::AcceptSetEnd, &mut node)
            .unwrap();
    assert!(call.is_none(), "the imported card is taken back");
    assert!(ex.m.minted().is_some());
}

#[test]
fn offline_one_date_twice_approves_with_no_box() {
    let (mut ex, _dir) = dated_sitting("2028-10-02");
    offline_asks(&mut ex.m, SET_END_TIP);
    offline_tick(&mut ex.m, Consent::AcceptSetEnd);
    // Moved so that nothing ends early: approved, the tick and its box gone.
    set_dates(&mut ex, ["2028-10-02", "2028-10-02"]);
    export_again(&mut ex.m);
    let a = approval(&mut ex.m, SET_END_TIP);
    assert_eq!(a["consents"][5], false);
    assert!(ex.m.consent_offers(&idle_node()).is_empty());
    assert!(!ex.m.offline_approval_changed());
}

/// `mr` refuses the wallet itself, and no box accepts it: said before the sitting, not after it.
#[test]
fn offline_refusal_with_no_box_comes_before_the_approval() {
    use refugium_view::create::menu::path::{Field, Unit};
    let mut ex = example();
    let heir = *ex.m.paths(ex.vault).last().unwrap();
    ex.m.set_path_unit(heir, Unit::Blocks);
    ex.m.set_field(heir, Field::Wait, "2016");
    all_to(&mut ex.m, Make::Draws);
    ex.m.set_sibling_tick(true);
    let dir = TempDir::new();
    ex.m.choose_sitting_folder(dir.path());
    export_again(&mut ex.m);
    let refused = ex.m.preview_offline_sitting(SET_END_TIP).unwrap_err();
    assert!(refused.contains("kit spends today"), "{refused}");
    assert_eq!(ex.m.approve_offline_sitting(SET_END_TIP), Err(refused));
    assert!(ex.m.retained_offline_approval().is_none());
    assert!(ex.m.consent_offers(&idle_node()).is_empty());

    // A wait that `mr` takes: approved, and the finalizer makes the card.
    ex.m.set_field(heir, Field::Wait, "4383");
    export_again(&mut ex.m);
    let a = approval(&mut ex.m, SET_END_TIP);
    let h = handback_for(ex.m.exported_plan().unwrap(), &[], false);
    assert!(CreateModel::offline_request(&a, Some(&h)).is_ok());
}

#[test]
fn offline_other_set_end_words_ask_again() {
    let (mut ex, _dir) = dated_sitting("2028-10-02");
    let first = offline_asks(&mut ex.m, SET_END_TIP);
    offline_tick(&mut ex.m, Consent::AcceptSetEnd);
    approval(&mut ex.m, SET_END_TIP);

    set_dates(&mut ex, ["2027-10-03", "2029-10-01"]);
    ex.m.discard_offline_approval().unwrap();
    export_again(&mut ex.m);
    let second = offline_asks(&mut ex.m, SET_END_TIP);
    assert_ne!(first, second);
    offline_tick(&mut ex.m, Consent::AcceptSetEnd);
    ex.m.preview_offline_sitting(SET_END_TIP).expect("ticked");

    // A year on, `mr` names one more line.
    let later = Tip {
        blocks: 252_560,
        mediantime: SET_END_TIP.mediantime + 31_536_000,
    };
    let third = offline_asks(&mut ex.m, later);
    assert_ne!(second, third);
}

/// The order-of-paths consent is asked of the policy too.
#[test]
fn offline_reorder_slot_box_comes_before_the_approval() {
    use refugium_view::create::Level;
    let mut m = CreateModel::new();
    m.set_now(NOW);
    let a = m.people()[0];
    m.set_person_name(a, "Alice");
    let b = person(&mut m, "Bob", &[Role::Heir]);
    let c = person(&mut m, "Carol", &[Role::Heir]);
    let vault = m.add_refuge(Band::Vault).unwrap();
    add_path(&mut m, vault, &[a], PathKind::Multisig);
    add_path(&mut m, vault, &[a], PathKind::Emergency);
    add_path(&mut m, vault, &[b], PathKind::PrimaryHeir);
    add_path(&mut m, vault, &[c], PathKind::SecondaryHeir);
    m.set_level(Level::Advanced);
    m.set_refuge_classic(vault, true);
    all_to(&mut m, Make::Draws);
    m.set_sibling_tick(true);
    let dir = TempDir::new();
    m.choose_sitting_folder(dir.path());
    export_again(&mut m);
    let why = m.preview_offline_sitting(SET_END_TIP).unwrap_err();
    assert!(why.contains("override: --reorder-slot"), "{why}");
    assert!(m.retained_offline_approval().is_none(), "no approval");
    let offers = m.consent_offers(&idle_node());
    assert_eq!(
        offers.iter().map(|o| o.consent).collect::<Vec<_>>(),
        [Consent::ReorderSlot]
    );
    assert!(offers[0].gate.enabled, "{:?}", offers[0].gate.reason);
    offline_tick(&mut m, Consent::ReorderSlot);
    let approved = approval(&mut m, SET_END_TIP);
    assert_eq!(approved["consents"][1], true);
    let h = handback_for(m.exported_plan().unwrap(), &[], false);
    CreateModel::offline_request(&approved, Some(&h)).expect("the card is made");
}

/// An earlier approval taken back brings its own words with its tick.
#[test]
fn offline_kept_approval_shows_the_words_it_covers() {
    let (mut ex, _dir) = dated_sitting("2028-10-02");
    let first = offline_asks(&mut ex.m, SET_END_TIP);
    offline_tick(&mut ex.m, Consent::AcceptSetEnd);
    approval(&mut ex.m, SET_END_TIP);
    ex.m.discard_offline_approval().unwrap();
    let later = Tip {
        blocks: 252_560,
        mediantime: SET_END_TIP.mediantime + 31_536_000,
    };
    assert_ne!(offline_asks(&mut ex.m, later), first);
    assert!(ex.m.keep_earlier_offline_approval());
    let offers = ex.m.consent_offers(&idle_node());
    assert!(offers[0].ticked);
    assert_eq!(offers[0].label, first);
}

/// The same for the seeds: an approval taken back shows the seeds it covers, not the ones a
/// later look named.
#[test]
fn offline_kept_approval_shows_the_seeds_it_covers() {
    let mut ex = example();
    let second = ex.m.add_refuge(Band::Middle).unwrap();
    add_path(&mut ex.m, second, &[ex.a], PathKind::Multisig);
    all_to(&mut ex.m, Make::Draws);
    ex.m.set_sibling_tick(true);
    ex.m.set_needs_tick(second, true);
    let dir = TempDir::new();
    ex.m.choose_sitting_folder(dir.path());
    export_again(&mut ex.m);
    assert!(ex.m.preview_offline_sitting(SET_END_TIP).is_err());
    let one = ex.m.consent_offers(&idle_node())[0].label.to_string();
    offline_tick(&mut ex.m, Consent::HotColdSeed);
    approval(&mut ex.m, SET_END_TIP);
    ex.m.discard_offline_approval().unwrap();

    let third = ex.m.add_refuge(Band::Everyday).unwrap();
    add_path(&mut ex.m, third, &[ex.b], PathKind::Multisig);
    all_to(&mut ex.m, Make::Draws);
    ex.m.set_needs_tick(third, true);
    export_again(&mut ex.m);
    assert!(ex.m.preview_offline_sitting(SET_END_TIP).is_err());
    assert_ne!(ex.m.consent_offers(&idle_node())[0].label, one);
    // Ticked, but no approval made with it.
    offline_tick(&mut ex.m, Consent::HotColdSeed);

    ex.m.remove_refuge(third);
    all_to(&mut ex.m, Make::Draws);
    export_again(&mut ex.m);
    assert!(ex.m.keep_earlier_offline_approval(), "the same plan again");
    let offers = ex.m.consent_offers(&idle_node());
    assert!(offers[0].ticked);
    assert_eq!(offers[0].label, one);
}

/// With two refuges `mr` names the shape in its refusal. The box keeps those words over the
/// import, so a later Mint of the same wallet asks nothing new.
#[test]
fn offline_import_keeps_the_words_the_box_showed() {
    let (mut ex, _dir) = dated_sitting("2028-10-02");
    let second = ex.m.add_refuge(Band::Middle).unwrap();
    add_path(&mut ex.m, second, &[ex.a, ex.b], PathKind::Multisig);
    all_to(&mut ex.m, Make::Draws);
    ex.m.set_needs_tick(second, true);
    export_again(&mut ex.m);
    let label = offline_asks(&mut ex.m, SET_END_TIP);
    assert!(label.contains("shape 0: "), "{label}");
    offline_tick(&mut ex.m, Consent::AcceptSetEnd);
    let a = approval(&mut ex.m, SET_END_TIP);
    let h = handback_for(ex.m.exported_plan().unwrap(), &[], false);
    let packet = v2_result(&a, &h);
    assert_eq!(
        ex.m.import_offline_result(&packet),
        Err(RESULT_CHECK_ASK.to_owned())
    );
    ex.m.confirm_offline_result_check();
    ex.m.import_offline_result(&packet).unwrap();
    assert_eq!(ex.m.consent_offers(&idle_node())[0].label, label);
}

/// A seed that can spend alone and is also a key of a multisig is one key at both places, so
/// `mr` asks for it from the policy: the box comes before the approval too, and covers the
/// seeds it names.
#[test]
fn offline_hot_cold_box_comes_before_the_approval() {
    let mut ex = example();
    let second = ex.m.add_refuge(Band::Middle).unwrap();
    add_path(&mut ex.m, second, &[ex.a], PathKind::Multisig);
    all_to(&mut ex.m, Make::Draws);
    ex.m.set_sibling_tick(true);
    ex.m.set_needs_tick(second, true);
    let dir = TempDir::new();
    ex.m.choose_sitting_folder(dir.path());
    export_again(&mut ex.m);
    let ask = |m: &mut CreateModel| {
        let why = m.preview_offline_sitting(SET_END_TIP).unwrap_err();
        assert!(why.contains("--hot-cold-seed"), "{why}");
        assert!(m.retained_offline_approval().is_none(), "no approval");
        let offers = m.consent_offers(&idle_node());
        assert_eq!(
            offers.iter().map(|o| o.consent).collect::<Vec<_>>(),
            [Consent::HotColdSeed]
        );
        assert!(!offers[0].ticked, "never ticked by itself");
        assert!(offers[0].gate.enabled, "{:?}", offers[0].gate.reason);
        offers[0].label.to_string()
    };
    let one = ask(&mut ex.m);
    assert!(one.contains("Alice") && !one.contains("Bob"), "{one}");
    offline_tick(&mut ex.m, Consent::HotColdSeed);
    let a = approval(&mut ex.m, SET_END_TIP);
    assert_eq!(a["consents"][4], true);
    let h = handback_for(ex.m.exported_plan().unwrap(), &[], false);
    CreateModel::offline_request(&a, Some(&h)).expect("the card is made");

    // Another seed joins them: asked again, unticked, naming both.
    ex.m.discard_offline_approval().unwrap();
    let third = ex.m.add_refuge(Band::Everyday).unwrap();
    add_path(&mut ex.m, third, &[ex.b], PathKind::Multisig);
    all_to(&mut ex.m, Make::Draws);
    ex.m.set_needs_tick(second, true);
    ex.m.set_needs_tick(third, true);
    export_again(&mut ex.m);
    let two = ask(&mut ex.m);
    assert_ne!(one, two);
    assert!(two.contains("Alice") && two.contains("Bob"), "{two}");
    offline_tick(&mut ex.m, Consent::HotColdSeed);

    // No seed at two places any more: approved, the tick and its box gone.
    ex.m.remove_refuge(third);
    ex.m.remove_refuge(second);
    all_to(&mut ex.m, Make::Draws);
    export_again(&mut ex.m);
    assert_eq!(approval(&mut ex.m, SET_END_TIP)["consents"][4], false);
    assert!(ex.m.consent_offers(&idle_node()).is_empty());

    // Both back; ticked, and the box keeps its words over the import.
    ex.m.discard_offline_approval().unwrap();
    let second = ex.m.add_refuge(Band::Middle).unwrap();
    add_path(&mut ex.m, second, &[ex.a], PathKind::Multisig);
    let third = ex.m.add_refuge(Band::Everyday).unwrap();
    add_path(&mut ex.m, third, &[ex.b], PathKind::Multisig);
    all_to(&mut ex.m, Make::Draws);
    ex.m.set_needs_tick(second, true);
    ex.m.set_needs_tick(third, true);
    export_again(&mut ex.m);
    assert_eq!(ask(&mut ex.m), two);
    offline_tick(&mut ex.m, Consent::HotColdSeed);
    let a = approval(&mut ex.m, SET_END_TIP);
    let h = handback_for(ex.m.exported_plan().unwrap(), &[], false);
    let packet = v2_result(&a, &h);
    assert_eq!(
        ex.m.import_offline_result(&packet),
        Err(RESULT_CHECK_ASK.to_owned())
    );
    ex.m.confirm_offline_result_check();
    ex.m.import_offline_result(&packet).unwrap();
    assert_eq!(ex.m.consent_offers(&idle_node())[0].label, two);
}

#[test]
fn lw_create_offline_sitting() {
    use refugium_view::create::{RealApi, menu::path::Field};
    let mut ex = example();
    let r = ex.m.add_refuge(Band::Middle).unwrap();
    add_path(&mut ex.m, r, &[ex.a, ex.b], PathKind::Multisig);
    let p = ex.m.paths(r)[0];
    ex.m.set_nb_on(p, true);
    ex.m.set_field(p, Field::NotBefore, "5000");
    ex.m.close_editor();
    ex.m.set_needs_tick(r, true);
    ex.m.set_locked_tick(r, true);
    all_to(&mut ex.m, Make::Draws);
    ex.m.set_sibling_tick(true);
    let dir = TempDir::new();
    ex.m.choose_sitting_folder(dir.path());
    assert!(matches!(
        ex.m.export_plan(&idle_node(), &RealApi),
        ExportOutcome::Written(_)
    ));
    let tip = refugium_node::node::Tip {
        blocks: 200000,
        mediantime: NOW - 600,
    };
    ex.m.set_locked_tick(r, false);
    assert_eq!(
        ex.m.approve_offline_sitting(tip).unwrap_err(),
        format!(
            "Tick on {}'s card that at first nobody can spend from it.",
            ex.m.refuge_name(r)
        )
    );
    ex.m.set_locked_tick(r, true);
    let path = ex.m.approve_offline_sitting(tip).unwrap();
    let a: serde_json::Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    assert_eq!(CreateModel::offline_request(&a, None).unwrap(), "ready");
    let h = handback_for(ex.m.exported_plan().unwrap(), &[], false);
    let packet = v2_result(&a, &h);
    let mut reopened = CreateModel::new();
    reopened.set_now(NOW);
    assert!(reopened.from_draft(&ex.m.to_draft()));
    assert!(!reopened.locked_ticked(r));
    assert!(reopened.step_open(4) && reopened.step_open(5));
    assert_eq!(
        reopened.import_offline_result(&packet),
        Err(RESULT_CHECK_ASK.to_owned())
    );
    reopened.confirm_offline_result_check();
    reopened.import_offline_result(&packet).unwrap();
    assert!(reopened.minted().is_some());
}

fn several_keys() -> Ex {
    let mut m = CreateModel::new();
    m.set_now(EXPORT_T);
    let a = m.people()[0];
    m.set_person_name(a, "Brian");
    let vault = m.add_refuge(Band::Vault).unwrap();
    m.set_refuge_name(vault, "Savings");
    m.open_picker(vault);
    m.picker_tick(a, true);
    m.picker_set_keys(a, 2);
    m.picker_choose(PathKind::Multisig);
    m.picker_add().unwrap();
    Ex {
        m,
        a,
        b: a,
        c: a,
        vault,
    }
}

#[test]
fn skp_plan() {
    let mut ex = several_keys();
    let (_dir, bytes, hb) = exported(&mut ex);
    let p = plan::parse(&bytes).unwrap();
    assert_eq!(p.keys.len(), 2);
    for (i, key) in p.keys.iter().enumerate() {
        assert_eq!(key.letter, Some(['B', 'C'][i]));
        assert_eq!((&*key.person, &*key.role), ("creator", "creator"));
        assert_eq!(key.seats.len(), 1);
        assert_eq!(key.seats[0].seat as usize, i);
    }
    put_hb(&ex, &hb, &handback_for(&bytes, &[], false));
    assert_eq!(read_hb(&mut ex, None), ReadOutcome::Read);
    for i in 0..2 {
        assert!(ex.m.key_field(i).record().is_some());
    }
}

#[test]
fn skp_two_brought() {
    let mut ex = several_keys();
    let seeds = ex.m.build_seeds();
    for &s in &seeds {
        assert!(ex.m.set_seed_make(s, Make::Existing));
    }
    let (_dir, bytes, hb) = exported(&mut ex);
    put_hb(
        &ex,
        &hb,
        &handback_for(&bytes, &[("creator", 'M'), ("creator", 'N')], false),
    );
    assert_eq!(read_hb(&mut ex, None), ReadOutcome::Read);
    assert_eq!(ex.m.seed_letter(seeds[0]), Some('M'));
    assert_eq!(ex.m.seed_letter(seeds[1]), Some('N'));
}

#[test]
fn skp_phone_choices() {
    let mut ex = several_keys();
    let m = &mut ex.m;
    let seeds = m.build_seeds();
    for &s in &seeds {
        m.set_seed_make(s, Make::Existing);
    }
    assert!(m.phone_section().is_none());
    for &s in &seeds {
        assert_eq!(
            m.seed_hint(s),
            Some(refugium_words::create::NO_PHONE_WALLET_FROM_TWO_BROUGHT)
        );
    }
    m.set_seed_make(seeds[1], Make::Draws);
    assert_eq!(
        m.phone_section()
            .unwrap()
            .parents
            .iter()
            .map(|p| p.id)
            .collect::<Vec<_>>(),
        seeds
    );
    for &s in &seeds {
        assert_eq!(m.seed_hint(s), None);
    }
    assert!(m.set_phone_wallet(true));
    assert_eq!(m.phone_parent(), Some(seeds[0]));
    m.set_seed_make(seeds[1], Make::Existing);
    assert_eq!(m.phone_parent(), None);
    m.set_seed_make(seeds[1], Make::Draws);
    assert!(!m.phone_section().unwrap().on);
    let h = person(m, "Carl", &[Role::Heir]);
    m.open_picker(ex.vault);
    m.picker_tick(h, true);
    m.picker_set_keys(h, 2);
    m.picker_choose(PathKind::Multisig);
    m.picker_add().unwrap();
    let heirs = m
        .build_seeds()
        .into_iter()
        .filter(|s| s.person == h)
        .collect::<Vec<_>>();
    assert_eq!(heirs.len(), 2);
    for &s in &heirs {
        m.set_seed_make(s, Make::Existing);
    }
    for &s in &heirs {
        assert_eq!(m.seed_hint(s), None);
    }
}

#[test]
fn skp_phone_brought_hint() {
    let mut ex = several_keys();
    let parent = ex.m.build_seeds()[1];
    ex.m.set_seed_make(parent, Make::Existing);
    assert!(ex.m.set_phone_wallet(true));
    assert!(ex.m.set_phone_parent(parent));
    assert_eq!(
        ex.m.phone_section().unwrap().hint,
        h_08("Brian", "Brian's seed 2")
    );
}

#[test]
fn skp_phone_record_required_after_approval() {
    let mut ex = several_keys();
    let parent = ex.m.build_seeds()[1];
    ex.m.set_seed_make(parent, Make::Existing);
    ex.m.set_phone_wallet(true);
    ex.m.set_phone_parent(parent);
    let (_dir, bytes, hb) = exported(&mut ex);
    let text = handback_for(&bytes, &[("creator", 'M')], false);
    put_hb(&ex, &hb, &text);
    assert_eq!(
        read_hb(&mut ex, None),
        ReadOutcome::Refused(PHONE_DIFFERS.to_owned())
    );
    assert!(ex.m.minted().is_none());
}

#[test]
fn skp_kit_lines() {
    for (grown, emergency, want) in [
        (
            0,
            false,
            "Keep seed plates B and C in different places, so that nobody who finds one finds them all.",
        ),
        (
            0,
            true,
            "Keep seed plate D in a different place from seed plates B and C; an emergency key kept with your main seeds adds no safety.\nKeep seed plates B and C in different places, so that nobody who finds one finds them all.",
        ),
        (
            1,
            false,
            "Keep root 1's plate and seed plate C in different places, so that nobody who finds one finds them all.",
        ),
        (2, false, ""),
    ] {
        let ex = skp_accepted_kit(grown, emergency);
        let cards = ex.m.step5().unwrap().cards;
        let card = cards
            .iter()
            .find(|c| c.token == "creator" && c.role == "creator")
            .unwrap();
        assert_eq!(card.emergency_line.as_deref().unwrap_or(""), want);
        assert!(card.spoken.contains(want));
    }
}

fn skp_accepted_kit(grown: usize, emergency: bool) -> Ex {
    let mut ex = several_keys();
    if emergency {
        ex.m.open_picker(ex.vault);
        ex.m.picker_tick(ex.a, true);
        ex.m.picker_choose(PathKind::Emergency);
        ex.m.picker_add().unwrap();
    }
    for s in ex.m.build_seeds().into_iter().take(grown) {
        ex.m.set_seed_make(s, Make::Grown);
    }
    let (_dir, bytes, hb) = exported(&mut ex);
    put_hb(&ex, &hb, &handback_for(&bytes, &[], false));
    assert_eq!(read_hb(&mut ex, None), ReadOutcome::Read);
    let (mut node, mut sc) = synced_pair();
    mint_ready(&mut ex.m);
    big(|| {
        ex.m.mint(
            &mut node,
            &mut sc,
            &FixedClock(NOW),
            &refugium_view::create::RealApi,
        )
    })
    .unwrap();
    ex
}

#[test]
fn skp_longest_name() {
    let mut ex = several_keys();
    let name = "B".repeat(64);
    ex.m.set_person_name(ex.a, &name);
    for seed in ex.m.build_seeds() {
        assert_eq!(ex.m.seed_title(seed), format!("{name}'s seed {}", seed.n));
    }
    let (_dir, bytes, hb) = exported(&mut ex);
    let approval = ex.m.retained_offline_approval().unwrap();
    assert_eq!(approval["names"]["creator"], name);
    let plan = plan::parse(&bytes).unwrap();
    assert_eq!(plan.keys.len(), 2);
    assert!(
        plan.keys
            .iter()
            .all(|k| k.person == "creator" && k.role == "creator")
    );
    put_hb(&ex, &hb, &handback_for(&bytes, &[], false));
    assert_eq!(read_hb(&mut ex, None), ReadOutcome::Read);
    let (mut node, mut sc) = synced_pair();
    mint_ready(&mut ex.m);
    big(|| {
        ex.m.mint(
            &mut node,
            &mut sc,
            &FixedClock(NOW),
            &refugium_view::create::RealApi,
        )
    })
    .unwrap();
    let card =
        ex.m.step5()
            .unwrap()
            .cards
            .into_iter()
            .find(|c| c.role == "creator")
            .unwrap();
    assert_eq!(card.title, format!("{name}'s kit"));
    assert_eq!(card.token, "creator");
    assert!(
        card.notes
            .iter()
            .any(|line| line == "kit creator (creator):")
    );
    assert!(
        !card
            .notes
            .iter()
            .any(|line| line.contains(&format!("{name}'s seed")))
    );
}

mod support {
    #[allow(dead_code)]
    pub mod family;
    pub mod kits;
}

mod kit_paper {
    use super::support::kits::*;
    use super::{TempDir, Tip, skp_accepted_kit};
    use mr_codec::sitting::kit_files as kf;
    use refugium_view::kits::{
        KitsModel, NodeView, cover::InBox, moves::Move, page, people::Names,
    };
    use refugium_view::saveload::format::Record;

    // One creator, two seats of Savings. The original kit notes come from the mint.
    fn creator(grown: usize) -> (Vec<Record>, KitsModel, NodeView) {
        let ex = skp_accepted_kit(grown, false);
        let src = ex.m.finish_source().unwrap();
        let held = refugium_view::create::finish::held_inputs(&src).unwrap();
        let mut records = vec![
            record(CARD_TEXT, held.card.join("\n")),
            record(CARD_DIGEST, held.digest),
            record(KIT_NOTES, ex.m.save_text().unwrap()),
        ];
        records.extend(held.plates.into_iter().map(|s| record(PLATE, s)));
        records.extend(held.seat_checks.into_iter().map(|s| record(SEAT_CHECK, s)));
        let names = Names {
            by_seat: [(0, "creator".into()), (1, "creator".into())].into(),
            owner: 0,
            one_person: ["creator".to_owned()].into(),
        };
        let mut model = KitsModel::open(&records, seams(), Some(&names), false).unwrap();
        for seat in [0, 1] {
            do_move(&mut model, Move::InBox { person: 0, seat });
        }
        let node = NodeView {
            state: "Synced".to_owned(),
            tip: Some(Tip {
                blocks: 331_300,
                mediantime: 1_797_805_524,
            }),
            coins: None,
        };
        (records, model, node)
    }

    fn paper(records: &[Record], model: &KitsModel, node: &NodeView) -> page::Page {
        let press = page::Press {
            node,
            address: None,
            release: false,
        };
        page::make_page(records, model, 0, &press, &|_| Some("<svg/>".to_owned())).unwrap()
    }

    const FIRST: &str = "The following notes describe the original backups. The table above lists the seed plates for this kit.";
    const HERE: &str = "This kit holds SEED B and SEED C. Whoever finds it whole finds both.";

    #[test]
    fn skp_kit_paper_before_and_after_checks() {
        let (records, mut model, node) = creator(1);
        let early = paper(&records, &model, &node);
        do_move(&mut model, Move::PageMade { person: 0 });
        let dir = TempDir::new();
        let request = save_request(&mut model, &dir.path());
        tick_all(&mut model, 0);
        for (l, seat, source) in [('B', 0, kf::From::Root), ('C', 1, kf::From::Plate)] {
            assert!(model.start_pack(0).is_err());
            let mut file = check_file(&model, &request, l, seat);
            file.from = source;
            let bytes = file.to_text();
            let found = model.read_check(bytes.as_bytes()).unwrap();
            let mv = model
                .code_typed(&found, &kf::check_code(bytes.as_bytes()))
                .unwrap();
            do_move(&mut model, mv);
        }
        assert!(model.start_pack(0).is_ok());
        let checked = paper(&records, &model, &node);
        assert!(early.html == checked.html);
        assert_eq!(&checked.table[0][..2], ["Plate 1", "SEED B: DEVICE"]);
        assert_eq!(&checked.table[1][..2], ["Plate 1b", "SEED C: DEVICE"]);
        let html = &checked.html;
        assert!(html.contains(&format!("</table>\n<p>{HERE}</p>\n<figure")));
        let keep = "Keep root 1's plate and seed plate C in different places, so that nobody who finds one finds them all.";
        assert_eq!(html.matches(keep).count(), 1);
        assert!(html.contains(&format!(
            "</figure>\n<p>{FIRST}</p>\n<p>{keep}</p>\n<p>These notes are from the program mr."
        )));
        assert!(html.contains("ms1 plates: seed C\n  root plates: root 1"));
    }

    #[test]
    fn skp_kit_paper_root_alone() {
        let (records, model, node) = creator(2);
        let html = paper(&records, &model, &node).html;
        assert!(html.contains("ms1 plates: none\n  root plates: root 1"));
        assert!(!html.contains("This kit holds SEED"));
        assert!(html.contains(&format!(
            "</figure>\n<p>{FIRST}</p>\n<p>These notes are from the program mr."
        )));
    }

    #[test]
    fn skp_box_shared_root() {
        let (records, model, node) = creator(2);
        let answers = [(0, InBox::Root), (1, InBox::Root)].into();
        let p = page::box_page(&records, &model, &answers, &node).unwrap();
        assert!(
            p.cover[0].ends_with("The root plate or plates from which SEED B and SEED C grow.")
        );
        assert!(!p.html.contains("2 root plates"));
    }
}
