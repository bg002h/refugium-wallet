//! Taproot cards of Create, made inside the crate: Create lets no `-tr` preset be chosen
//! (Brian 2026-12-24), and its Mint refuses one, so these rows make the Mint's call
//! themselves, as the replay of a finished setup does.

use refugium_node::node::{Network, Node, Tip};

use super::super::{CreateModel, Level, RealApi, preset_refusal};
use super::{ReplayCall, ReplayDone, run_replay};

#[allow(dead_code)]
#[path = "../../tests/support/menu_records.rs"]
mod menu_records;

const NOW: u64 = 1_790_000_000;

/// Turn every refuge of the preset `wsh` into its `-tr` form.
fn as_taproot(m: &mut CreateModel, wsh: &str, tr: &'static str) {
    for r in &mut m.plane.refuges {
        if r.catalog == Some(wsh) {
            r.catalog = Some(tr);
        }
    }
}

/// The Mint's call for `m`, with a signet record typed for every seat, and its card taken.
fn minted(m: &mut CreateModel) {
    const W: [&str; 7] = ["bacon", "flag", "gas", "slice", "summer", "they", "zebra"];
    m.type_keys_by_hand();
    for s in 0..m.seat_count() {
        m.edit_key(s, menu_records::record(W[s % 7], s as u32));
    }
    m.set_sibling_tick(true);
    m.consents = [true; 6];
    let call = ReplayCall {
        inputs: m.inputs(),
        tip: Tip {
            blocks: 324_700,
            mediantime: NOW - 600,
        },
        label: None,
    };
    let done: ReplayDone = std::thread::Builder::new()
        .stack_size(32 << 20)
        .spawn(move || run_replay(call, &RealApi))
        .unwrap()
        .join()
        .unwrap();
    // not words: Test fixture or assertion, never displayed in the wallet.
    let called = done.result.expect("the call was made");
    assert_eq!(called.code, 0, "{}", called.panel.copy_all());
    m.take_result(called, done.consents, done.seed_letters, NOW);
    assert!(m.minted.is_some());
}

/// A taproot setup already minted (before the presets were greyed) still continues, and
/// gives no new card.
#[test]
fn taproot_finished_setup_continues_and_cannot_mint_again() {
    let mut m = CreateModel::new();
    m.set_now(NOW);
    m.start_toggle_preset("owner-heir").unwrap();
    as_taproot(&mut m, "owner-heir", "owner-heir-tr");
    minted(&mut m);
    assert!(m.open_step(m.after_mint_step()), "its kits still open");
    let why = preset_refusal("owner-heir-tr").unwrap();
    let cookie = std::path::PathBuf::from("/nonexistent/signet/.cookie");
    let node = Node::new(Network::signet(), cookie);
    assert_eq!(m.mint_gate(&node).reason.as_deref(), Some(why));
}

/// The deadline heir is one seat across both taproot shapes and the plain one (SH-1a).
#[test]
fn named_preset_set_taproot_card_keeps_heirs_and_key_assignments() {
    let mut m = CreateModel::new();
    m.set_now(NOW);
    m.set_level(Level::Advanced);
    m.start_toggle_preset("3of5-2heirs").unwrap();
    m.start_toggle_preset("2of3-heir").unwrap();
    as_taproot(&mut m, "3of5-2heirs", "3of5-2heirs-tr");
    as_taproot(&mut m, "2of3-heir", "2of3-heir-tr");
    m.start_toggle_preset("2of3-heir").unwrap();
    assert_eq!(m.seat_count(), 7);
    minted(&mut m);
    let blocks = super::super::menu::mint::mr_blocks(&m.minted().expect("a card").panel);
    assert_eq!(blocks.len(), 3);
    assert!(blocks[0].paths[2].contains("@6"), "{:?}", blocks[0].paths);
    let tip = m.minted().expect("a card").tip;
    let forms: Vec<bool> = m
        .refuges()
        .into_iter()
        .map(|r| m.template_text(r, tip).starts_with("tr("))
        .collect();
    assert_eq!(forms, [true, true, false]);
    assert!(blocks[1].header.contains("2-of-3 and heir"));
    assert!(blocks[1].paths.iter().any(|p| p.contains("@6")));
    assert!(blocks[2].paths.iter().any(|p| p.contains("@6")));
}
