//! W-14 S2 S4, `create_menu.rs`: the Create wizard's "Build my own" entry
//! (design/SPEC_w14s2_s4_create.md), one test per TRACE row. The model is
//! `refugium_view::create`; each test drives it as the screens do and reads
//! back what they show. Signet test wallets only; no node but a scripted one.
#![allow(clippy::unwrap_used, clippy::expect_used)]

#[allow(dead_code)]
#[path = "support/menu_records.rs"]
mod menu_records;
#[allow(dead_code)]
mod support;

use refugium_node::core::Method;
use refugium_node::fake::ScriptedCore;
use refugium_node::node::{Clock, Network, Node, NodeState};
use refugium_view::create::{CreateModel, Entry, Level, RailStatus};
use refugium_view::dashboard::format::Dating;
use serde_json::{Value, json};
use support::TIP_TIME;

// ---- fixtures ---------------------------------------------------------------

/// This computer's clock in these tests (as `tests/create_round.rs`'s `NOW`).
const NOW: u64 = 1_790_986_000;

struct FixedClock(u64);

impl Clock for FixedClock {
    fn now(&self) -> u64 {
        self.0
    }
}

const CLOCK: FixedClock = FixedClock(NOW);

/// A tip read that passes checks 5 to 7.
fn tip_reply(blocks: u64, mediantime: u64) -> Value {
    json!({
        "chain": "signet",
        "blocks": blocks,
        "headers": blocks,
        "time": NOW,
        "mediantime": mediantime,
        "initialblockdownload": false,
        "pruned": false,
        "signet_challenge": "512103ad",
    })
}

fn resolve() -> std::path::PathBuf {
    std::path::PathBuf::from("/nonexistent/signet/.cookie")
}

/// A node a Connect gave Synced, its tip at `blocks`.
fn connected(blocks: u64) -> (Node, ScriptedCore) {
    let sc = ScriptedCore::new().synced_but(
        NOW,
        Method::GetBlockchainInfo,
        tip_reply(blocks, TIP_TIME as u64),
    );
    let mut node = Node::new(Network::signet(), resolve());
    let f = sc.factory();
    node.connect_with(&f, &CLOCK, &resolve).unwrap();
    assert_eq!(node.state(), &NodeState::Synced);
    (node, sc)
}

const NO: Dating = Dating::Unknown;

// ---- G1: entry, rail, bar, intros, step 1 (S4-1, S4-2) -----------------------

const BMO_LINES: [&str; 2] = [
    "You choose the people first, then each refuge and who can spend from it.",
    "Up to 8 refuges on one card.",
];

#[test]
fn s4_build_my_own_card() {
    // Guided: three presets, then the fourth card.
    let mut m = CreateModel::new();
    assert_eq!(m.entry(), Entry::Preset);
    let cards = m.step1_cards(NO);
    let titles: Vec<&str> = cards.iter().map(|c| c.title.as_str()).collect();
    assert_eq!(
        titles,
        [
            "Owner and heir",
            "2-of-3 and heir",
            "3-of-5 and two heirs",
            "Build my own"
        ]
    );
    let last = cards.last().unwrap();
    assert_eq!(last.blurb, "");
    assert_eq!(
        last.lines
            .iter()
            .map(|l| l.text.as_str())
            .collect::<Vec<_>>(),
        BMO_LINES
    );
    assert_eq!(last.heir_note, None);
    // No Details disclosure: step 1's details list the presets only.
    assert!(
        m.step1_details()
            .iter()
            .all(|d| !d.contains("Build my own")),
        "{:?}",
        m.step1_details()
    );
    assert!(cards.iter().all(|c| !c.selected));
    // Advanced: the fourth card after the -tr forms.
    m.set_level(Level::Advanced);
    let cards = m.step1_cards(NO);
    assert_eq!(cards.len(), 7);
    assert_eq!(cards[6].title, "Build my own");
    assert_eq!(cards[5].name, "3of5-2heirs-tr");
    // Choosing it sets the entry and is the only card chosen.
    assert!(m.choose_build_my_own());
    assert_eq!(m.entry(), Entry::BuildMyOwn);
    let chosen: Vec<String> = m
        .step1_cards(NO)
        .into_iter()
        .filter(|c| c.selected)
        .map(|c| c.title)
        .collect();
    assert_eq!(chosen, ["Build my own"]);
    // Picking a preset makes the entry Preset again.
    assert!(m.choose_preset("owner-heir"));
    assert_eq!(m.entry(), Entry::Preset);
    let chosen: Vec<String> = m
        .step1_cards(NO)
        .into_iter()
        .filter(|c| c.selected)
        .map(|c| c.title)
        .collect();
    assert_eq!(chosen, ["Owner and heir"]);
    // A key typed under the preset entry: the switch to Build my own, and the
    // switch back, each clear every key field.
    m.edit_key(0, "@0=tpubKeyOne");
    m.edit_key(1, "@1=tpubKeyTwo");
    assert_eq!(m.keys_values().len(), 2);
    assert!(m.choose_build_my_own());
    assert!(m.keys_values().is_empty(), "the switch clears the keys");
    assert_eq!(m.key_field(0).text(), "");
    assert!(m.choose_preset("owner-heir"));
    assert!(m.keys_values().is_empty());
    assert_eq!(m.key_field(0).text(), "");
    assert_eq!(m.key_field(1).text(), "");
    // A switch with no key typed sets no notice.
    let mut fresh = CreateModel::new();
    assert!(fresh.choose_build_my_own());
    assert_eq!(fresh.cleared_notice(), None);
}

#[test]
fn s4_rail_ten_steps() {
    let mut m = CreateModel::new();
    assert!(m.choose_build_my_own());
    let rail = m.rail();
    assert_eq!(rail.len(), 10);
    let titles: Vec<&str> = rail.iter().map(|r| r.title).collect();
    assert_eq!(
        titles,
        [
            "Setup",
            "People and roles",
            "Refuges",
            "Seeds and keys",
            "Check and mint",
            "Plate plan",
            "Engrave",
            "Closing sitting",
            "Register signers",
            "First address"
        ]
    );
    let numerals: Vec<&str> = rail.iter().map(|r| r.numeral.as_str()).collect();
    assert_eq!(
        numerals,
        ["I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X"]
    );
    let pages: Vec<&str> = (1..=10).map(|n| m.page_title(n)).collect();
    assert_eq!(
        pages,
        [
            "Who can spend, and when?",
            "Who is in this Refugium?",
            "What goes in each refuge?",
            "Bring each seat's public key",
            "Check, then mint the card",
            "What each kit gets",
            "",
            "",
            "",
            ""
        ]
    );
    assert_eq!(m.kicker(3), "STEP III OF X");
    assert_eq!(m.kicker(10), "STEP X OF X");
    assert_eq!(m.kicker_spoken(3), "Step 3 of 10");
    // Steps 7 to 10: disabled, with today's reason.
    for r in &rail[6..] {
        assert!(!r.open, "{}", r.title);
        assert_eq!(
            r.reason,
            Some(
                "Engraving, the closing sitting, signer registration and the first address are \
                 not part of this version."
            ),
            "{}",
            r.title
        );
    }
    assert!(rail[..6].iter().all(|r| r.reason.is_none()));
    assert!(rail[0].open && rail[0].current && rail[1].open);
    assert_eq!(rail[0].status, RailStatus::Done, "a card is chosen");
    // The preset entry's rail is the nine-step one.
    let p = CreateModel::new();
    assert_eq!(p.rail().len(), 9);
    assert_eq!(p.kicker(3), "STEP III OF IX");
    assert_eq!(p.kicker_spoken(3), "Step 3 of 9");
}

#[test]
fn s4_action_bar_texts() {
    let mut m = CreateModel::new();
    assert!(m.choose_build_my_own());
    let back: Vec<Option<String>> = (1..=6).map(|n| m.bar_labels(n).0).collect();
    assert_eq!(
        back,
        [
            None,
            Some("Back to Setup".to_owned()),
            Some("Back to People and roles".to_owned()),
            Some("Back to Refuges".to_owned()),
            Some("Back to Seeds and keys".to_owned()),
            Some("Back to Check and mint".to_owned()),
        ]
    );
    let next: Vec<Option<String>> = (1..=6).map(|n| m.bar_labels(n).1).collect();
    assert_eq!(
        next,
        [
            Some("Continue to People and roles".to_owned()),
            Some("Continue to Refuges".to_owned()),
            Some("Continue to Seeds and keys".to_owned()),
            Some("Continue to Check and mint".to_owned()),
            None,
            None,
        ]
    );
    // The bar itself, at the steps that can be reached.
    let (node, _sc) = connected(100);
    let bar = m.action_bar(&node);
    assert_eq!(bar.back, None);
    let p = bar.primary.unwrap();
    assert_eq!(
        (p.label.as_str(), p.opens, p.enabled),
        ("Continue to People and roles", Some(2), true)
    );
    assert_eq!(bar.reason, None);
    assert!(m.open_step(2));
    let bar = m.action_bar(&node);
    let b = bar.back.unwrap();
    assert_eq!((b.label.as_str(), b.opens), ("Back to Setup", Some(1)));
    assert_eq!(bar.primary.unwrap().label, "Continue to Refuges");
    // The preset entry keeps its own texts.
    let p = CreateModel::new();
    assert_eq!(p.bar_labels(2).0.as_deref(), Some("Back to Setup"));
    assert_eq!(
        p.bar_labels(2).1.as_deref(),
        Some("Continue to Seeds and keys")
    );
}

// ---- G2: people and roles (S4-3) ---------------------------------------------

use refugium_view::create::{HeirCard, Role, RowId};

const ADD_FIRST: &str = "Add a participant first.";
const MAKE_CREATOR: &str =
    "Make one person the Creator: the one making this setup, who keeps a seed of it.";

fn bmo() -> CreateModel {
    let mut m = CreateModel::new();
    assert!(m.choose_build_my_own());
    m
}

fn gate(m: &CreateModel) -> Option<String> {
    let g = m.people_gate();
    assert_eq!(g.enabled, g.reason.is_none());
    g.reason
}

#[test]
fn s4_people_gate_order() {
    let mut m = bmo();
    // A new Create starts with one Creator row.
    let people = m.people();
    assert_eq!(people.len(), 1);
    assert_eq!(m.person_roles(people[0]), [Role::Creator]);
    assert_eq!(gate(&m), None);
    // 1: no row.
    m.remove_person(people[0]);
    assert_eq!(gate(&m).as_deref(), Some(ADD_FIRST));
    // 2: a row with no role.
    let a = m.add_person();
    assert_eq!(m.person_roles(a), []);
    assert_eq!(
        gate(&m).as_deref(),
        Some("Pick a role for New participant.")
    );
    m.set_person_name(a, "Alice");
    assert_eq!(gate(&m).as_deref(), Some("Pick a role for Alice."));
    assert_eq!(m.person_notices(a), ["Pick a role for Alice."]);
    // 3: no Creator.
    m.tick_role(a, Role::Heir, true);
    assert_eq!(gate(&m).as_deref(), Some(MAKE_CREATOR));
    // 4: a second Creator (the later row is named).
    m.tick_role(a, Role::Heir, false);
    m.tick_role(a, Role::Creator, true);
    let b = m.add_person();
    m.set_person_name(b, "Bob");
    m.tick_role(b, Role::Creator, true);
    assert_eq!(
        gate(&m).as_deref(),
        Some("Only one person can be the Creator: pick another role for Bob.")
    );
    assert_eq!(
        m.person_notices(b),
        ["Only one person can be the Creator: pick another role for Bob."]
    );
    assert_eq!(m.person_notices(a), Vec::<String>::new());
    // 5: the Creator with another role (item 5 comes after item 4).
    m.tick_role(b, Role::Creator, false);
    m.tick_role(b, Role::Cosigner, true);
    m.tick_role(a, Role::Helper, true);
    let five = "Alice is the Creator, who holds no other role: untick their other roles.";
    assert_eq!(gate(&m).as_deref(), Some(five));
    assert_eq!(m.person_notices(a), [five]);
    m.tick_role(a, Role::Helper, false);
    assert_eq!(gate(&m), None);
    // Items 4 before 5: two Creators and the first also an Executor.
    m.tick_role(a, Role::Helper, true);
    m.tick_role(b, Role::Creator, true);
    assert_eq!(
        gate(&m).as_deref(),
        Some("Only one person can be the Creator: pick another role for Bob.")
    );
    m.tick_role(b, Role::Creator, false);
    m.tick_role(a, Role::Helper, false);
    // 6: duplicate names; equal titles.
    m.set_person_name(b, "Alice");
    let eq = "Two people are called \"Alice\": give each their own name.";
    assert_eq!(gate(&m).as_deref(), Some(eq));
    assert_eq!(m.person_notices(a), Vec::<String>::new());
    assert_eq!(m.person_notices(b), [eq]);
    // 6: titles that differ only in capitals (earlier then later row title).
    m.set_person_name(b, "alice");
    let case = "Two people are called \"Alice\" and \"alice\": names that differ only in \
                capitals count as one. Give each their own name.";
    assert_eq!(gate(&m).as_deref(), Some(case));
    assert_eq!(m.person_notices(b), [case]);
    // Names are trimmed of outer spaces for the title.
    m.set_person_name(b, "  Alice ");
    assert_eq!(m.person_title(b), "Alice");
    assert_eq!(gate(&m).as_deref(), Some(eq));
    m.set_person_name(b, "Bob");
    assert_eq!(gate(&m), None);
    // The rail follows the gate: step 3 opens only while it passes.
    assert!(m.step_open(3));
    m.set_person_name(b, "alice");
    assert!(!m.step_open(3));
}

#[test]
fn s4_role_ticks() {
    let mut m = bmo();
    let alice = m.people()[0];
    // Four checkboxes in the order Creator, Co-signer, Heir, Executor.
    assert_eq!(
        Role::ALL.map(Role::label),
        ["Creator", "Co-signer", "Heir", "Executor"]
    );
    let bob = m.add_person();
    for r in [Role::Cosigner, Role::Heir, Role::Helper] {
        m.tick_role(bob, r, true);
    }
    assert_eq!(
        m.person_roles(bob),
        [Role::Cosigner, Role::Heir, Role::Helper]
    );
    // The title fallback is the first role's, with the number it took.
    assert_eq!(m.person_title(alice), "Creator");
    assert_eq!(m.person_title(bob), "Co-signer 1");
    // A row takes the lowest number no other row holds for that role, whether
    // or not it is the row's first role; unticking frees it.
    let carol = m.add_person();
    m.tick_role(carol, Role::Heir, true);
    assert_eq!(m.person_title(carol), "Heir 2");
    let dave = m.add_person();
    m.tick_role(dave, Role::Heir, true);
    m.tick_role(dave, Role::Cosigner, true);
    assert_eq!(
        m.person_title(dave),
        "Co-signer 2",
        "first role in the fixed order"
    );
    m.tick_role(bob, Role::Cosigner, false);
    assert_eq!(m.person_title(bob), "Heir 1");
    let erin = m.add_person();
    m.tick_role(erin, Role::Cosigner, true);
    assert_eq!(m.person_title(erin), "Co-signer 1", "the freed number");
    // A name wins over the fallback.
    m.set_person_name(bob, " Bobby ");
    assert_eq!(m.person_title(bob), "Bobby");
    // Heir cards: Sealed, Open, and one Executor pill for each OTHER row that
    // ticks Executor; never one for the heir's own row.
    let labels = |m: &CreateModel, id: RowId| -> Vec<String> {
        m.person_heir_pills(id)
            .into_iter()
            .map(|p| p.label)
            .collect()
    };
    assert_eq!(
        labels(&m, bob),
        ["Sealed", "Open"],
        "Bob is his own Executor only"
    );
    let frank = m.add_person();
    m.set_person_name(frank, "Frank");
    m.tick_role(frank, Role::Helper, true);
    assert_eq!(labels(&m, bob), ["Sealed", "Open", "Executor: Frank"]);
    assert_eq!(
        labels(&m, carol),
        ["Sealed", "Open", "Executor: Bobby", "Executor: Frank"]
    );
    let pills = m.person_heir_pills(carol);
    assert_eq!(pills[0].card, HeirCard::Sealed);
    assert_eq!(pills[1].card, HeirCard::Open);
    assert_eq!(pills[3].card, HeirCard::Executor(Some(frank)));
    // A non-heir row has no pills.
    assert!(m.person_heir_pills(alice).is_empty());
}

#[test]
fn s4p_entry_and_step1_rules() {
    // Each entry keeps its inputs separately for the session.
    let mut m = CreateModel::new();
    assert!(m.choose_preset("2of3-heir"));
    m.set_level(Level::Advanced);
    assert!(m.choose_slot_table(refugium_view::create::SlotTable::Classic));
    let preset_rows = m.participants().len();
    assert!(m.choose_build_my_own());
    let added = m.add_person();
    m.set_person_name(added, "Zed");
    assert_eq!(m.people().len(), 2);
    assert!(m.choose_preset("2of3-heir"));
    assert_eq!(m.preset(), Some("2of3-heir"));
    assert_eq!(m.slot_table(), refugium_view::create::SlotTable::Classic);
    assert_eq!(
        m.participants().len(),
        preset_rows,
        "the preset entry's rows"
    );
    assert!(m.choose_build_my_own());
    assert_eq!(m.people().len(), 2, "Build my own's people are as left");
    assert_eq!(m.person_title(added), "Zed");
    // Step 1: while no card is chosen the bar says so, and Continue is off.
    let (node, _sc) = connected(100);
    let fresh = CreateModel::new();
    let bar = fresh.action_bar(&node);
    assert_eq!(
        bar.reason.as_deref(),
        Some("Pick a shape for this setup first.")
    );
    assert!(!bar.primary.unwrap().enabled);
    assert!(
        fresh
            .step1_details()
            .iter()
            .all(|d| !d.contains("Build my own"))
    );
    // Picking Build my own opens step 2 and drops the reason.
    let m = bmo();
    let bar = m.action_bar(&node);
    assert_eq!(bar.reason, None);
    assert!(bar.primary.unwrap().enabled);
}

// ---- G3a: refuge containers and names (S4-4) -----------------------------------

use refugium_view::create::menu::Band;

#[test]
fn s4_refuge_name_refusals() {
    let mut m = bmo();
    // Default names: the first of "<band>", "<band> 2", ... no refuge is named.
    let v1 = m.add_refuge(Band::Vault).unwrap();
    let v2 = m.add_refuge(Band::Vault).unwrap();
    let e1 = m.add_refuge(Band::Everyday).unwrap();
    assert_eq!(m.refuge_name(v1), "Vault");
    assert_eq!(m.refuge_name(v2), "Vault 2");
    assert_eq!(m.refuge_name(e1), "Everyday");
    // Plane order: Everyday, then Middle, then Vault, each in the order added.
    let mid = m.add_refuge(Band::Middle).unwrap();
    assert_eq!(m.refuges(), [e1, mid, v1, v2]);
    for id in m.refuges() {
        assert_eq!(m.refuge_name_refusal(id), None);
    }
    let name = |m: &mut CreateModel, s: &str| {
        m.set_refuge_name(v1, s);
        m.refuge_name_refusal(v1)
    };
    // 1: empty.
    assert_eq!(
        name(&mut m, "").as_deref(),
        Some("Type a name for this refuge.")
    );
    // 2: over 40 characters; 40 is fine; characters, not bytes.
    let over = "A refuge name has at most 40 characters.";
    assert_eq!(name(&mut m, &"x".repeat(41)).as_deref(), Some(over));
    assert_eq!(name(&mut m, &"x".repeat(40)), None);
    assert_eq!(name(&mut m, &"\u{e9}".repeat(40)), None);
    assert_eq!(name(&mut m, &"\u{e9}".repeat(41)).as_deref(), Some(over));
    // 3: outer space (Rust's trim, so U+00A0 counts; item 3 before item 4).
    let outer = "A refuge name cannot start or end with a space.";
    for n in [" a", "a ", "\u{a0}a", "a\u{a0}", "\ta", "a\n"] {
        assert_eq!(name(&mut m, n).as_deref(), Some(outer), "{n:?}");
    }
    // 4: a control character inside (U+0085 and tab).
    let ctl = "A refuge name cannot hold a tab, a line break or another control character.";
    for n in ["a\u{85}b", "a\tb", "a\u{7f}b", "a\nb"] {
        assert_eq!(name(&mut m, n).as_deref(), Some(ctl), "{n:?}");
    }
    // Accepted: zero-width space and line separator are not control characters.
    assert_eq!(name(&mut m, "a\u{200b}b"), None);
    assert_eq!(name(&mut m, "a\u{2028}b"), None);
    // 5: a later refuge with an equal name is named; the earlier is not.
    m.set_refuge_name(v1, "Same");
    m.set_refuge_name(v2, "Same");
    let dup = "Another refuge is named \"Same\": give each its own name.";
    assert_eq!(m.refuge_name_refusal(v2).as_deref(), Some(dup));
    assert_eq!(m.refuge_name_refusal(v1), None);
    // Plane order decides which is later: Everyday is earlier than the Vault.
    m.set_refuge_name(e1, "Same");
    assert_eq!(m.refuge_name_refusal(e1), None);
    assert_eq!(m.refuge_name_refusal(v1).as_deref(), Some(dup));
    // Mutant guard: only ' ' trimmed would let an outer NBSP through; an
    // ASCII-only control test would let U+0085 through (both asserted above).
}
