//! Restore's step rail marks a step done once its result stands (walk-1118 Q3,
//! canvas-cmp-1122 S-2): 1 Node synced, 2 plate read, 3 key plates read, 4 seats
//! checked, 5 Checked, 6 Watching. One row per step state.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod watch_support;

use refugium_node::node::{Network, Node};
use refugium_view::create::RailStatus;
use refugium_view::restore::RestoreModel;
use watch_support::*;

fn statuses(m: &RestoreModel, node: &Node) -> Vec<RailStatus> {
    (1u8..=6).map(|n| m.rail_status(node, n)).collect()
}

const NONE: RailStatus = RailStatus::None;
const DONE: RailStatus = RailStatus::Done;

fn fresh_node() -> Node {
    Node::new(Network::signet(), resolve())
}

#[test]
fn rail_done_fresh_nothing_marked() {
    let m = RestoreModel::new();
    assert_eq!(statuses(&m, &fresh_node()), [NONE; 6]);
}

#[test]
fn rail_done_step1_node_synced() {
    // Q22 (architect canvas Q12-27): done once step 2 or later is current with the node
    // checks passed (open() skips to step 2 while Synced).
    let (node, _sc) = connected();
    let mut m = RestoreModel::new();
    m.open(&node);
    assert_eq!(m.current_step(), 2);
    assert_eq!(statuses(&m, &node), [DONE, NONE, NONE, NONE, NONE, NONE]);
    assert!(m.open_step(5));
    assert_eq!(m.rail_status(&node, 1), DONE);
}

#[test]
fn rail_done_step1_not_done_while_current() {
    let (node, _sc) = connected();
    let m = RestoreModel::new();
    assert_eq!(m.current_step(), 1);
    assert_eq!(m.rail_status(&node, 1), NONE);
}

#[test]
fn rail_done_step1_not_done_unsynced_later_step() {
    let mut m = RestoreModel::new();
    assert!(m.open_step(3));
    assert_eq!(m.rail_status(&fresh_node(), 1), NONE);
}

#[test]
fn rail_done_step2_plate_read() {
    let m = model(CARD, &[], &[]);
    assert_eq!(
        statuses(&m, &fresh_node()),
        [NONE, DONE, NONE, NONE, NONE, NONE]
    );
}

#[test]
fn rail_done_step3_key_plates_read() {
    let m = model(CARD, &[&format!("@0={PLATE0}")], &[]);
    assert_eq!(
        statuses(&m, &fresh_node()),
        [NONE, DONE, DONE, NONE, NONE, NONE]
    );
}

#[test]
fn rail_done_step3_refused_plate_not_done() {
    let m = model(CARD, &[&format!("@0={PLATE0}"), "notaplate"], &[]);
    assert_eq!(m.rail_status(&fresh_node(), 3), NONE);
}

#[test]
fn rail_done_step4_seats_checked() {
    let m = model(CARD, &[&format!("@0={PLATE0}")], &[SC0]);
    assert_eq!(
        statuses(&m, &fresh_node()),
        [NONE, DONE, DONE, DONE, NONE, NONE]
    );
}

#[test]
fn rail_done_step5_checked() {
    let (mut node, sc) = connected();
    let mut m = restore_set();
    check_fast(&mut m, &mut node, &sc);
    m.open(&node);
    assert_eq!(statuses(&m, &node), [DONE, DONE, DONE, DONE, DONE, NONE]);
}

#[test]
fn rail_done_step6_watching() {
    let (mut m, node, _sc) = watching_fast();
    m.open(&node);
    assert_eq!(statuses(&m, &node), [DONE; 6]);
}

#[test]
fn rail_done_input_change_clears_steps_5_and_6() {
    let (mut m, node, _sc) = watching_fast();
    assert!(!m.edit_digest("0000000000000000"));
    let s = statuses(&m, &node);
    assert_eq!(s[4], NONE);
    assert_eq!(s[5], NONE);
}

#[test]
fn restore_step6_intro_as_board_d7() {
    assert_eq!(
        refugium_view::restore::STEP6_INTRO,
        "Bitcoin Core watches this Refugium's wallet. Its amounts and addresses show on the dashboard."
    );
}
