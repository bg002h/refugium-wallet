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
