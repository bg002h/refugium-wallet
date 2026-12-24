//! Brian 2026-12-24, "Grey out taproot presets for now": Create shows the three `-tr` presets
//! with a reason and none can be chosen, until Send can pay from a taproot wallet.
#![allow(clippy::unwrap_used, clippy::expect_used)]

#[path = "support/taproot.rs"]
mod taproot;

use refugium_node::node::Node;
use refugium_view::create::menu::Band;
use refugium_view::create::{CreateModel, Level, StartFrom};
use refugium_view::dashboard::format::Dating;
use taproot::as_taproot;

const REASON: &str = "Not in this version: Send cannot make a payment from a taproot wallet yet.";
const TR: [&str; 3] = ["owner-heir-tr", "2of3-heir-tr", "3of5-2heirs-tr"];
const WSH: [&str; 3] = ["owner-heir", "2of3-heir", "3of5-2heirs"];

fn advanced() -> CreateModel {
    let mut m = CreateModel::new();
    m.set_level(Level::Advanced);
    m
}

fn loaded(wsh: &str) -> CreateModel {
    let mut m = advanced();
    m.start_toggle_preset(wsh).unwrap();
    as_taproot(&m, wsh)
}

#[test]
fn taproot_presets_shown_with_the_reason() {
    let m = advanced();
    let cards = m.step1_cards(Dating::Unknown);
    let names: Vec<&str> = cards.iter().map(|c| c.name).collect();
    assert_eq!(
        names,
        [
            "owner-heir",
            "owner-heir-tr",
            "2of3-heir",
            "2of3-heir-tr",
            "3of5-2heirs",
            "3of5-2heirs-tr",
            names[6],
        ]
    );
    for c in &cards {
        let want = TR.contains(&c.name).then_some(REASON);
        assert_eq!(c.disabled, want, "{}", c.name);
        assert_eq!(c.note, want, "{}", c.name);
        assert!(!c.selected, "{}", c.name);
    }
}

#[test]
fn taproot_preset_card_refused() {
    for p in TR {
        let mut m = advanced();
        let before = m.to_draft();
        assert_eq!(m.start_toggle_preset(p), Err(REASON.to_owned()), "{p}");
        assert_eq!(m.to_draft(), before, "{p}: nothing changed");
    }
}

#[test]
fn taproot_preset_refused_as_an_extra_refuge() {
    for p in TR {
        let mut m = advanced();
        m.start_toggle_preset("2of3-heir").unwrap();
        let before = m.to_draft();
        assert_eq!(m.start_toggle_preset(p), Err(REASON.to_owned()), "{p}");
        assert_eq!(
            m.add_refuge_as("Deep", StartFrom::Preset(p), Band::Vault),
            Err(REASON.to_owned()),
            "{p}"
        );
        assert_eq!(m.to_draft(), before, "{p}: nothing changed");
    }
}

#[test]
fn taproot_refuge_cannot_be_copied() {
    for p in WSH {
        let mut m = loaded(p);
        let r = m.refuges()[0];
        let before = m.to_draft();
        assert_eq!(
            m.add_refuge_as("Copy", StartFrom::Copy(r), Band::Vault),
            Err(REASON.to_owned()),
            "{p}"
        );
        assert_eq!(m.to_draft(), before, "{p}: nothing changed");
    }
}

#[test]
fn taproot_draft_opens_says_the_reason_and_cannot_mint() {
    for p in WSH {
        let mut m = loaded(p);
        let tr = format!("{p}-tr");
        // It opens as it was saved: the card is the taproot one, never the wsh form.
        let cards = m.step1_cards(Dating::Unknown);
        let chosen: Vec<&str> = cards
            .iter()
            .filter(|c| c.selected)
            .map(|c| c.name)
            .collect();
        assert_eq!(chosen, [tr.as_str()], "{p}");
        assert!(String::from_utf8(m.to_draft()).unwrap().contains(&tr));
        assert_eq!(m.refuges_gate().reason.as_deref(), Some(REASON), "{p}");
        assert!(m.open_step(2), "{p}");
        assert!(!m.step_open(4), "{p}");
        assert!(!m.step_open(5), "{p}");
        let cookie = std::path::PathBuf::from("/nonexistent/signet/.cookie");
        let mut node = Node::new(refugium_node::node::Network::signet(), cookie);
        assert_eq!(m.mint_gate(&node).reason.as_deref(), Some(REASON), "{p}");
        let Err(gate) = m.begin_mint(&mut node) else {
            panic!("{p}: Mint started");
        };
        assert_eq!(gate.reason.as_deref(), Some(REASON), "{p}");
        // Step 2's Continue passes step 3 by on a preset card: it says why it is off.
        let bar = m.action_bar(&node);
        assert!(!bar.primary.expect("step 2's Continue").enabled, "{p}");
        assert_eq!(bar.reason.as_deref(), Some(REASON), "{p}");
    }
}

#[test]
fn taproot_draft_can_take_another_preset() {
    for p in WSH {
        let tr = format!("{p}-tr");
        let mut m = loaded(p);
        // The other preset first: its refuge takes the same people.
        m.start_toggle_preset(p).unwrap();
        assert_eq!(m.refuges_gate().reason.as_deref(), Some(REASON), "{p}");
        m.start_toggle_preset(&tr)
            .expect("the added card removes its refuge");
        assert_eq!(m.refuges().len(), 1, "{p}");
        assert_eq!(m.refuges_gate().reason, None, "{p}");
        assert!(m.open_step(2) && m.step_open(4), "{p}");
        // Once removed it cannot be added again.
        assert_eq!(m.start_toggle_preset(&tr), Err(REASON.to_owned()), "{p}");
    }
}

#[test]
fn wsh_presets_unchanged_at_every_level() {
    for level in [Level::Guided, Level::Advanced] {
        for p in WSH {
            let mut m = CreateModel::new();
            m.set_level(level);
            let card = m
                .step1_cards(Dating::Unknown)
                .into_iter()
                .find(|c| c.name == p)
                .expect("a card");
            assert_eq!(card.disabled, None, "{p}");
            m.start_toggle_preset(p).unwrap();
            assert_eq!(m.refuges_gate().reason, None, "{p}");
            assert!(m.open_step(2) && m.step_open(4), "{p}");
            let r = m.refuges()[0];
            assert!(
                m.add_refuge_as("Copy", StartFrom::Copy(r), Band::Vault)
                    .is_ok()
            );
        }
    }
    let guided = CreateModel::new().step1_cards(Dating::Unknown);
    assert!(guided.iter().all(|c| !c.name.ends_with("-tr")));
}
