//! Shared fixtures of the Create 6-9 model rows (the Create 6-9 plan, "Test seams"):
//! a Minted preset card (UI §8.3's example) and a Minted Build my own card, each minted
//! through mr's real `api::create` over a scripted Core, on signet test keys only.
#![allow(clippy::unwrap_used, clippy::expect_used, dead_code)]

use refugium_node::core::Method;
use refugium_node::fake::ScriptedCore;
use refugium_node::node::{Clock, Network, Node, NodeState};
use refugium_view::create::menu::Band;
use refugium_view::create::menu::path::PathKind;
use refugium_view::create::{CreateModel, RealApi, Role, RowId};
use serde_json::{Value, json};

use crate::menu_records;
use crate::support::{self, REC0, REC1, TIP_TIME};

/// This computer's clock in these tests (as `tests/create_round.rs`'s `NOW`).
pub const NOW: u64 = 1_790_986_000;

pub struct FixedClock(pub u64);

impl Clock for FixedClock {
    fn now(&self) -> u64 {
        self.0
    }
}

pub const CLOCK: FixedClock = FixedClock(NOW);

/// A tip read that passes checks 5 to 7.
pub fn tip_reply(blocks: u64, mediantime: u64) -> Value {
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

pub fn resolve() -> std::path::PathBuf {
    std::path::PathBuf::from("/nonexistent/signet/.cookie")
}

/// A node a Connect gave Synced, its tip at `blocks`.
pub fn connected(blocks: u64) -> (Node, ScriptedCore) {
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

/// Runs `f` on a thread with `STACK_BYTES` of stack (UI §4.1.1).
pub fn big<T: Send>(f: impl FnOnce() -> T + Send) -> T {
    std::thread::scope(|s| {
        std::thread::Builder::new()
            .stack_size(mr_codec::par::STACK_BYTES)
            .spawn_scoped(s, f)
            .unwrap()
            .join()
            .unwrap()
    })
}

/// Press Mint on `m` at the API spec's tip, through mr's real `api::create`.
pub fn mint_now(m: &mut CreateModel) {
    let (mut node, sc) = connected(324_700);
    sc.reply(
        Method::GetBlockchainInfo,
        tip_reply(324_700, u64::from(TIP_TIME)),
    );
    let mut core = sc.clone();
    big(|| m.mint(&mut node, &mut core, &CLOCK, &RealApi)).unwrap();
}

/// Toggle a letter in the row's first seat-holding set.
fn one_toggle(m: &mut CreateModel, id: RowId, letter: char) {
    if let Some(r) = m.roles(id).into_iter().find(|r| *r != Role::Helper) {
        m.toggle_kit_letter(id, r, letter);
    }
}

/// UI §8.3's example, steps 1 and 2: `owner-heir`, Guided, a creator (B) and an
/// heir (P), seat map `B,P`, the sibling tick, with its two key records.
pub fn preset_example() -> CreateModel {
    let mut m = CreateModel::new();
    m.set_now(NOW);
    assert!(m.start_toggle_preset("owner-heir").is_ok());
    let p = m.people();
    m.set_person_name(p[0], "Ann");
    m.set_person_name(p[1], "Ben");
    // The Template example gave the heir the first-word label P; keep it so the ported rows read the same.
    m.set_seed_letter(
        refugium_view::create::menu::seeds::SeedId {
            n: 1,
            person: p[1],
            kind: refugium_view::create::menu::seeds::SeedKind::Heir,
        },
        'P',
    );
    support::records_everywhere(&mut m);
    m.set_sibling_tick(true);
    m.edit_key(0, REC0);
    m.edit_key(1, REC1);
    m
}

/// The preset example, Minted.
pub fn preset_minted() -> CreateModel {
    let mut m = preset_example();
    mint_now(&mut m);
    assert!(m.minted().is_some(), "the preset example mints");
    m
}

/// Fill every key, tick the other-cards answer and every first-word check.
pub fn ready(m: &mut CreateModel) {
    const W: [&str; 7] = ["bacon", "flag", "gas", "slice", "summer", "they", "zebra"];
    support::records_everywhere(m);
    for s in 0..m.seat_count() {
        assert!(!m.edit_key(s, menu_records::record(W[s % 7], s as u32)));
    }
    m.set_sibling_tick(true);
}

fn add_path(
    m: &mut CreateModel,
    r: refugium_view::create::menu::RefugeId,
    ticked: &[RowId],
    kind: PathKind,
) {
    m.open_picker(r);
    for t in ticked {
        m.picker_tick(*t, true);
    }
    m.picker_choose(kind);
    m.picker_add().expect("the path is added");
}

/// Build my own, Minted: Alice (Creator) and Bob (Heir), one Vault refuge with
/// Alice's Multisig and Bob as Primary heir (a one-refuge card).
pub fn bmo_minted() -> CreateModel {
    let mut m = CreateModel::new();
    m.set_now(NOW);
    let a = m.people()[0];
    m.set_person_name(a, "Alice");
    let b = m.add_person();
    m.set_person_name(b, "Bob");
    m.tick_role(b, Role::Heir, true);
    let v = m.add_refuge(Band::Vault).unwrap();
    add_path(&mut m, v, &[a], PathKind::Multisig);
    add_path(&mut m, v, &[b], PathKind::PrimaryHeir);
    ready(&mut m);
    mint_now(&mut m);
    assert!(m.minted().is_some(), "the Build my own fixture mints");
    m
}

/// Build my own, Minted, with two refuges: Everyday (Alice's Multisig) above the Vault of
/// `bmo_minted`.
pub fn bmo_two_refuges_minted() -> CreateModel {
    let mut m = CreateModel::new();
    m.set_now(NOW);
    let a = m.people()[0];
    m.set_person_name(a, "Alice");
    let b = m.add_person();
    m.set_person_name(b, "Bob");
    m.tick_role(b, Role::Heir, true);
    let e = m.add_refuge(Band::Everyday).unwrap();
    add_path(&mut m, e, &[a], PathKind::Multisig);
    let v = m.add_refuge(Band::Vault).unwrap();
    add_path(&mut m, v, &[a], PathKind::Multisig);
    add_path(&mut m, v, &[b], PathKind::PrimaryHeir);
    ready(&mut m);
    mint_now(&mut m);
    assert!(m.minted().is_some(), "the two-refuge fixture mints");
    m
}

/// Add a path through the picker and give its id.
fn add_path_id(
    m: &mut CreateModel,
    r: refugium_view::create::menu::RefugeId,
    ticked: &[RowId],
    kind: PathKind,
) -> refugium_view::create::menu::path::PathId {
    m.open_picker(r);
    for t in ticked {
        m.picker_tick(*t, true);
    }
    m.picker_choose(kind);
    m.picker_add().expect("the path is added")
}

/// The Creator-only set of `s6_creator_only_kit_save_holds_extra_plates`
/// (`tests/create_menu.rs`), Minted: Alice alone with a Vault refuge holding her Multisig and
/// her Emergency key (wait 61215), seed letters B and F. mr mints two extra mk1 plates for it.
pub fn extras_minted() -> CreateModel {
    use refugium_view::create::menu::path::Field;
    use refugium_view::create::menu::seeds::{SeedId, SeedKind};
    let mut m = CreateModel::new();
    m.set_now(NOW);
    let a = m.people()[0];
    m.set_person_name(a, "Alice");
    let v = m.add_refuge(Band::Vault).unwrap();
    add_path_id(&mut m, v, &[a], PathKind::Multisig);
    let em = add_path_id(&mut m, v, &[a], PathKind::Emergency);
    m.set_wait_on(em, true);
    m.set_field(em, Field::Wait, "61215");
    let creator = SeedId {
        n: 1,
        person: a,
        kind: SeedKind::Creator,
    };
    let emerg = SeedId {
        n: 1,
        person: a,
        kind: SeedKind::Emergency,
    };
    for (i, (s, _)) in [(creator, 'B'), (emerg, 'F')].iter().enumerate() {
        m.set_seed_letter(*s, ['H', 'I'][i]);
    }
    for (s, l) in [(creator, 'B'), (emerg, 'F')] {
        m.set_seed_letter(s, l);
        assert_eq!(m.seed_letter(s), Some(l));
    }
    ready(&mut m);
    mint_now(&mut m);
    assert!(m.minted().is_some(), "the Creator-only fixture mints");
    m
}
