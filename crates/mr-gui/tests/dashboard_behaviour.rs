//! The dashboard's behaviour on Slint's testing backend (addendum G-19; plan U2,
//! UI §7). Every rule and every string is refugium-view's; these check that the
//! screen renders the model and forwards the user's actions, and that the
//! stand-in actions sign, send and hand out nothing.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use crate::common;

use common::{by_label, has_label};
use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use mr_gui::shell;
use mr_gui::ui::{AppWindow, DashboardBridge, Route, ShellBridge};
use refugium_view::dashboard::texts;
use refugium_view::fixtures;
use slint::ComponentHandle;

fn app() -> AppWindow {
    i_slint_backend_testing::init_no_event_loop();
    let app = AppWindow::new().unwrap();
    app.window()
        .set_size(slint::LogicalSize::new(1440.0, 3200.0));
    std::mem::forget(shell::install(
        &app,
        fixtures::profiles(),
        Box::new(refugium_node::fake::ScriptedCore::new().factory()),
        std::rc::Rc::new(mr_gui::clock::InstantClock::new()),
    ));
    app.show().unwrap();
    app
}

fn open(app: &AppWindow, profile: i32) {
    app.invoke_open_profile(profile);
    assert_eq!(route(app), Route::Overview);
}

fn route(app: &AppWindow) -> Route {
    app.global::<ShellBridge>().get_route()
}

/// The element with this label and role.
fn by_role(app: &AppWindow, role: AccessibleRole, label: &str) -> ElementHandle {
    ElementHandle::find_by_accessible_label(app, label)
        .find(|e| e.accessible_role() == Some(role))
        .unwrap_or_else(|| panic!("no {role:?} labelled {label:?}"))
}

fn labels(app: &AppWindow) -> Vec<String> {
    common::dump(app).into_iter().map(|n| n.label).collect()
}

const MAINNET: i32 = 0;
const SIGNET: i32 = 1;
const TESTNET4: i32 = 2;
const TESTNET3: i32 = 3;
const REGTEST: i32 = 4;

#[test]
fn overview_shows_d1_d2_and_the_horizon() {
    let app = app();
    open(&app, MAINNET);
    // D-1: the total, each setup and the spending wallet with the spec's note.
    for l in [
        "Total",
        "3.00150000",
        "Family vault",
        "Owner and heir",
        "0.03150000",
    ] {
        assert!(has_label(&app, l), "{l}");
    }
    assert!(has_label(&app, texts::SPENDING_NOTE));
    // D-2: amber, earliest first, with its action.
    let all = labels(&app);
    assert!(
        all.iter().any(|l| l.starts_with(
            "Heir 2 can spend 0.42000000 BTC in Epoch I from block 935,000, estimated between "
        )),
        "{all:#?}"
    );
    assert!(has_label(&app, "Move the excess to cold (0.02150000 BTC)"));
    // D-3: Origin first; each numeral has its accessible name (UI §5.4).
    for name in ["Epoch 1", "Epoch 2", "Epoch 6"] {
        assert!(has_label(&app, name), "{name}");
    }
    let cols: Vec<String> = common::dump(&app)
        .into_iter()
        .filter(|n| {
            n.role == AccessibleRole::ListItem
                && (n.label.starts_with("Epoch ") || n.label.starts_with("Origin epoch"))
        })
        .map(|n| n.label)
        .collect();
    assert!(cols[0].starts_with("Origin epoch, Empty"), "{cols:?}");
    // The column D-2 names starts selected, its paths in words.
    let sel = by_role(
        &app,
        AccessibleRole::ListItem,
        &all.iter()
            .find(|l| l.starts_with("Epoch 1, Move soon"))
            .unwrap()
            .clone(),
    );
    assert_eq!(sel.accessible_item_selected(), Some(true));
    assert!(has_label(&app, "Any 3 of 5: any time"));
    assert!(
        all.iter()
            .any(|l| l.starts_with("Heir 2 alone: from block 935,000, estimated between ")),
        "{all:#?}"
    );
}

#[test]
fn selecting_a_column_shows_its_paths() {
    let app = app();
    open(&app, MAINNET);
    let label = labels(&app)
        .into_iter()
        .find(|l| l.starts_with("Epoch 2, Funded"))
        .unwrap();
    by_role(&app, AccessibleRole::ListItem, &label).invoke_accessible_default_action();
    assert_eq!(app.global::<DashboardBridge>().get_selected_epoch(), 2);
    assert_eq!(
        by_role(&app, AccessibleRole::ListItem, &label).accessible_item_selected(),
        Some(true)
    );
    let all = labels(&app);
    assert!(
        all.iter().any(|l| l.starts_with(
            "Heir 1 alone: 65,535 blocks (409 to 501 days) after each deposit, earliest block 970,535, estimated between "
        )),
        "{all:#?}"
    );
    // Epoch 2 is Funded: no "Plan the move" for it.
    assert!(!has_label(&app, "Plan the move: Epoch II"));
}

#[test]
fn several_setups_switch_and_reset_the_column() {
    let app = app();
    open(&app, MAINNET);
    by_role(&app, AccessibleRole::ListItem, "Owner and heir").invoke_accessible_default_action();
    let b = app.global::<DashboardBridge>();
    assert_eq!(b.get_selected_setup(), 1);
    assert_eq!(b.get_selected_epoch(), 0);
    assert!(has_label(&app, "Epoch horizon · Owner and heir"));
    assert!(has_label(&app, "Register this member"));
    assert_eq!(
        by_role(&app, AccessibleRole::ListItem, "Owner and heir").accessible_item_selected(),
        Some(true)
    );
}

#[test]
fn plan_the_move_opens_the_recovery_manual() {
    // UI §7 "Move coins": "Plan the move" opens the Recovery manual.
    let app = app();
    open(&app, MAINNET);
    by_label(&app, "Plan the move").invoke_accessible_default_action();
    assert_eq!(route(&app), Route::RecoveryManual);
    by_label(&app, "Overview").invoke_accessible_default_action();
    // The selected column's own button, told apart by its accessible name.
    by_label(&app, "Plan the move: Epoch I").invoke_accessible_default_action();
    assert_eq!(route(&app), Route::RecoveryManual);
}

#[test]
fn signet_shows_the_specs_d2_example_and_the_refusals_ways_out() {
    let app = app();
    open(&app, SIGNET);
    assert!(has_label(
        &app,
        "Heir 1 can spend 0.30000000 sBTC in Epoch III from block 270,000, estimated between 2025-10-18 and 2025-11-01: \
         refresh these coins before then."
    ));
    assert!(has_label(&app, texts::ADD_DEADLINE));
    for way in [
        "Consent now (Advanced)",
        "Move to a new setup",
        "Enter the consent lines again",
    ] {
        assert!(has_label(&app, way), "{way}");
    }
    // A way out is stand-in: it reports which plan builds it, and hands out nothing.
    by_label(&app, "Consent now (Advanced)").invoke_accessible_default_action();
    let notice = app.global::<DashboardBridge>().get_notice();
    assert!(
        notice.contains("Consent now (Advanced)") && notice.contains("M0c"),
        "{notice}"
    );
    // An ms1 plate is re-checked only in a sitting.
    assert!(has_label(&app, "Check plate B in a sitting"));
}

#[test]
fn a_pending_broadcast_shows_the_next_start_text_and_offers_no_send() {
    // Plan U2 Done-when (stand-in for A4's record): the next-start text, and no
    // send offered before the lookup on the node has answered.
    let app = app();
    open(&app, TESTNET4);
    assert!(has_label(&app, texts::NEXT_START_AFTER_SEND));
    assert!(has_label(&app, texts::LOOKUP_WAITING));
    assert!(!has_label(&app, "Send from the spending wallet"));
    // A holder's sitting: the reason and the spec's way out, on the second setup.
    by_role(&app, AccessibleRole::ListItem, "Family 3 of 5").invoke_accessible_default_action();
    assert!(has_label(&app, &texts::holder_way_out("Dana")));
    // The first setup was opened from its plates: D-5 unknown, and Receive
    // asks for the consent lines before the first hand-out (review I8).
    by_role(&app, AccessibleRole::ListItem, "Practice vault").invoke_accessible_default_action();
    assert!(has_label(&app, texts::SIGNERS_UNKNOWN));
    assert!(!has_label(&app, "Consent now (Advanced)"));
    assert!(has_label(&app, texts::CONSENT_LINES_ASK));
    for a in texts::CONSENT_LINES_ACTIONS {
        assert!(has_label(&app, a), "{a}");
    }
}

#[test]
fn receive_renders_every_state() {
    // Review GUI-M1-R2-B I8, on the screen.
    let app = app();
    open(&app, TESTNET4);
    by_role(&app, AccessibleRole::ListItem, "Old laptop setup").invoke_accessible_default_action();
    assert!(has_label(&app, texts::SETUP_RECEIVE_STOPPED));
    by_role(&app, AccessibleRole::ListItem, "Open-row trial").invoke_accessible_default_action();
    assert!(has_label(&app, texts::OPEN_MEMBER));
    assert!(has_label(&app, texts::CONFIRM_OPEN_MEMBER));
    assert!(
        labels(&app)
            .iter()
            .any(|l| l.starts_with("Stand-in for mr's words: @1 can spend"))
    );
    by_label(&app, "Switch profile").invoke_accessible_default_action();
    open(&app, SIGNET);
    by_role(&app, AccessibleRole::ListItem, "Signet lead test").invoke_accessible_default_action();
    assert!(has_label(&app, &texts::longest_lead_offer(240)));
    assert!(has_label(&app, "Use the address at 240 days"));
    by_label(&app, "Switch profile").invoke_accessible_default_action();
    open(&app, MAINNET);
    // Every line mr's hand-out prints, shown with the address.
    assert!(has_label(
        &app,
        "path @5 opens about 65,535 blocks (409 to 501 days) after each deposit confirms: spend or refresh each UTXO before then (§7a)"
    ));
    by_label(&app, "Switch profile").invoke_accessible_default_action();
    open(&app, REGTEST);
    by_role(&app, AccessibleRole::ListItem, "Retired lab").invoke_accessible_default_action();
    assert!(has_label(&app, texts::SETUP_RETIRED));
}

#[test]
fn an_unfinished_plate_shows_on_the_overview_at_start() {
    // UI §10.3, plan U3 Done-when (review GUI-M1-R2-B I9): opening the
    // profile shows the stored record's guidance on the Overview, as D-2's
    // first item; a profile with none shows none.
    let guidance = refugium_view::wizard::texts::plate_guidance("FAM-2", "mr1 card, copy 2");
    let app = app();
    open(&app, TESTNET4);
    assert!(has_label(&app, &guidance));
    let banner = app.global::<DashboardBridge>().get_banner();
    assert_eq!(slint::Model::row_data(&banner, 0).unwrap().text, guidance);
    by_label(&app, "Switch profile").invoke_accessible_default_action();
    open(&app, MAINNET);
    assert!(
        !labels(&app)
            .iter()
            .any(|l| l.contains("engraving completed"))
    );
}

#[test]
fn send_states_the_limit_and_signs_nothing() {
    let app = app();
    open(&app, MAINNET);
    assert!(!has_label(&app, texts::SEND_LIMIT));
    by_label(&app, "Send from the spending wallet").invoke_accessible_default_action();
    assert!(has_label(&app, texts::SEND_CHECK));
    assert!(has_label(&app, texts::SEND_LIMIT));
    let notice = app.global::<DashboardBridge>().get_notice();
    assert!(notice.contains("nothing is signed or sent"), "{notice}");
}

#[test]
fn the_compromise_entry_goes_to_its_flow() {
    let app = app();
    open(&app, MAINNET);
    by_label(&app, texts::LOST_OR_COMPROMISED).invoke_accessible_default_action();
    assert_eq!(route(&app), Route::ReportCompromise);
}

#[test]
fn without_a_node_no_amount_and_every_date_says_estimated() {
    // UI §10.2 (no amount) and §4.2 "No node at all" (review GUI-M1-R2-B I1):
    // every date shown comes from the stored tip, labelled.
    let app = app();
    open(&app, REGTEST);
    let all = labels(&app);
    assert!(has_label(&app, "No node set up"));
    for l in &all {
        if l.contains("estimated between ") {
            assert!(
                l.contains("(estimated, no node)"),
                "an unlabelled date: {l}"
            );
        }
        assert!(!l.contains("0.0000"), "an amount without a node: {l}");
    }
    assert!(
        all.iter().any(|l| l.contains("(estimated, no node)")),
        "{all:#?}"
    );
    assert!(has_label(&app, "block 1,000"));
}

#[test]
fn a_profile_without_setups_says_so() {
    let app = app();
    open(&app, TESTNET3);
    assert!(has_label(&app, texts::NO_SETUPS));
    assert!(!has_label(&app, "Plates"));
}

#[test]
fn switching_profiles_starts_on_the_new_profiles_first_setup() {
    let app = app();
    open(&app, MAINNET);
    by_role(&app, AccessibleRole::ListItem, "Owner and heir").invoke_accessible_default_action();
    by_label(&app, "Re-check mr1 card").invoke_accessible_default_action();
    let b = app.global::<DashboardBridge>();
    assert!(!b.get_notice().is_empty());
    by_label(&app, "Switch profile").invoke_accessible_default_action();
    open(&app, SIGNET);
    assert_eq!(b.get_selected_setup(), 0);
    // D-2's column (Epoch III) starts selected; the old notice is gone.
    assert_eq!(b.get_selected_epoch(), 3);
    assert!(b.get_notice().is_empty());
    // The unit follows the profile.
    assert_eq!(b.get_unit(), "sBTC");
}

#[test]
fn epoch_columns_show_their_own_lock_and_the_earlier_deadline_on_its_own_line() {
    // Brian 2026-12-04, option 1: a column's block and date are the epoch's own
    // absolute lock; Heir 1's earlier relative deadline (block 270,000) is a
    // separate line in Epoch III's column, whose tag, banner and order stay.
    let app = app();
    open(&app, SIGNET);
    let all = labels(&app);
    assert!(has_label(&app, "block 415,200"), "{all:#?}");
    assert!(
        all.iter().any(|l| l
            .starts_with("Heir 1 alone can spend from block 270,000, estimated between ")
            && !l.contains(": ")),
        "{all:#?}"
    );
    // No column shows block 270,000 as its own date.
    assert!(!has_label(&app, "block 270,000"), "{all:#?}");
    // The column's spoken label: Refresh soon (the earliest deadline), own lock first.
    let col = all
        .iter()
        .find(|l| l.starts_with("Epoch 3, Refresh soon"))
        .unwrap_or_else(|| panic!("{all:#?}"));
    assert!(
        col.contains(", opens block 415,200, estimated between "),
        "{col}"
    );
    // The banner keeps the earliest deadline.
    assert!(
        all.iter()
            .any(|l| l
                .starts_with("Heir 1 can spend 0.30000000 sBTC in Epoch III from block 270,000")),
        "{all:#?}"
    );
    // The columns stay in epoch order.
    let cols: Vec<String> = common::dump(&app)
        .into_iter()
        .filter(|n| {
            n.role == AccessibleRole::ListItem
                && (n.label.starts_with("Epoch ") || n.label.starts_with("Origin epoch"))
        })
        .map(|n| n.label)
        .collect();
    let want = ["Origin epoch", "Epoch 1", "Epoch 2", "Epoch 3", "Epoch 4"];
    assert_eq!(cols.len(), want.len(), "{cols:#?}");
    for (c, w) in cols.iter().zip(want) {
        assert!(c.starts_with(w), "{c} vs {w}");
    }
}

/// Lay the screen out until its conditional parts exist (a pass makes the row, the next its buttons).
fn settle(app: &AppWindow) {
    for _ in 0..4 {
        let _ = common::dump(app);
    }
}

/// The edge indicators, as (side arrow, label): every button naming an epoch with an arrow.
fn edge_buttons(app: &AppWindow) -> Vec<common::Node> {
    common::dump(app)
        .into_iter()
        .filter(|n| {
            n.role == AccessibleRole::Button
                && (n.label.starts_with("\u{2190} Epoch") || n.label.contains(" \u{2192} "))
        })
        .collect()
}

/// A column on screen (a column clipped out of the strip is not in the dump).
fn column_on_screen(app: &AppWindow, title: &str) -> Option<common::Node> {
    common::dump(app)
        .into_iter()
        .find(|n| n.role == AccessibleRole::ListItem && n.label.starts_with(title))
}

fn column(app: &AppWindow, title: &str) -> common::Node {
    column_on_screen(app, title).unwrap_or_else(|| panic!("no column {title}"))
}

#[test]
fn overview_edge_indicator_shows_only_when_the_warned_epoch_is_off_screen() {
    // Brian 2026-12-04 (e): mainnet's Family vault has Epoch I (Move soon) and Epoch VIII
    // (Refresh soon, Heir 1 alone) warned. At 1800 wide every column shows: no indicator.
    let app = app();
    app.window()
        .set_size(slint::LogicalSize::new(1800.0, 3200.0));
    open(&app, MAINNET);
    settle(&app);
    assert_eq!(edge_buttons(&app).len(), 0, "{:#?}", labels(&app));
    // At 700 wide the strip scrolls: Origin to Epoch 4 show, Epoch VIII is off screen on the
    // right and Epoch I (inside the range) is not flagged.
    app.window()
        .set_size(slint::LogicalSize::new(700.0, 3200.0));
    settle(&app);
    let edges = edge_buttons(&app);
    assert_eq!(edges.len(), 1, "{edges:#?}");
    assert_eq!(
        edges[0].label,
        "Epoch VIII \u{2192} Heir 1 alone can spend in 23,655 blocks (147 to 181 days)"
    );
}

#[test]
fn overview_edge_indicator_is_on_the_side_of_the_off_screen_epoch() {
    let app = app();
    app.window()
        .set_size(slint::LogicalSize::new(700.0, 3200.0));
    open(&app, MAINNET);
    settle(&app);
    // The right indicator sits right of centre.
    let right = edge_buttons(&app).remove(0);
    assert!(right.x + right.w / 2.0 > 700.0 / 2.0, "{right:?}");
    // Bring Epoch VIII into view: Epoch I is now off screen on the left, and its indicator
    // is on the left.
    by_label(&app, &right.label).invoke_accessible_default_action();
    settle(&app);
    let edges = edge_buttons(&app);
    assert_eq!(edges.len(), 1, "{edges:#?}");
    assert!(
        edges[0]
            .label
            .starts_with("\u{2190} Epoch I: Heir 2 alone can spend in 22,655 blocks")
    );
    assert!(
        edges[0].x + edges[0].w / 2.0 < 700.0 / 2.0,
        "{:?}",
        edges[0]
    );
}

#[test]
fn overview_edge_indicator_pressed_brings_the_epoch_into_view() {
    let app = app();
    app.window()
        .set_size(slint::LogicalSize::new(700.0, 3200.0));
    open(&app, MAINNET);
    settle(&app);
    // Epoch VIII is outside the window before the press...
    assert!(
        column_on_screen(&app, "Epoch 8").is_none_or(|c| c.x + c.w > 700.0),
        "Epoch 8 starts off screen"
    );
    let label = edge_buttons(&app).remove(0).label;
    by_label(&app, &label).invoke_accessible_default_action();
    settle(&app);
    // ... and wholly inside it after, selected.
    let after = column(&app, "Epoch 8");
    assert!(after.x >= 0.0 && after.x + after.w <= 700.0, "{after:?}");
    assert_eq!(app.global::<DashboardBridge>().get_selected_epoch(), 8);
    // The edge back to Epoch I returns the strip to the start.
    let back = edge_buttons(&app).remove(0).label;
    by_label(&app, &back).invoke_accessible_default_action();
    settle(&app);
    let first = column(&app, "Epoch 1");
    assert!(first.x >= 0.0 && first.x + first.w <= 700.0, "{first:?}");
    assert_eq!(app.global::<DashboardBridge>().get_selected_epoch(), 1);
}

#[test]
fn overview_edge_indicator_keyboard_activation_returns_focus_to_the_epoch() {
    let app = app();
    app.window()
        .set_size(slint::LogicalSize::new(700.0, 3200.0));
    open(&app, MAINNET);
    settle(&app);
    let btn = edge_buttons(&app).remove(0);
    let on = |r: &(f32, f32, f32, f32), n: &common::Node| {
        (r.0 - (n.x - 4.0)).abs() < 1.5 && (r.1 - (n.y - 4.0)).abs() < 1.5
    };
    let mut focused = false;
    for _ in 0..80 {
        common::tab(app.window());
        settle(&app);
        if common::focus_rings(&app).iter().any(|r| on(r, &btn)) {
            focused = true;
            break;
        }
    }
    assert!(focused, "Tab never reached the edge indicator");
    common::enter(app.window());
    settle(&app);
    // Focus is on Epoch VIII's column (its ring is drawn on it), which is in view.
    let col = column(&app, "Epoch 8");
    assert!(col.x >= 0.0 && col.x + col.w <= 700.0, "{col:?}");
    assert!(
        common::focus_rings(&app).iter().any(|r| on(r, &col)),
        "{:?} vs {col:?}",
        common::focus_rings(&app)
    );
}
