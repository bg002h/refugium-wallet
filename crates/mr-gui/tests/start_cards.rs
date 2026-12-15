//! rw#279 fold r1: the Start page (SH-1) and the Approve save dialog (SH-5) through the real
//! callbacks of the GUI, not through a model twin.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use crate::common;

use std::rc::Rc;
use std::time::{Duration, Instant};

use common::{by_label, has_label};
use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use mr_gui::clock::InstantClock;
use mr_gui::shell;
use mr_gui::ui::{AppWindow, CreateBridge, NodeBridge, RoundBridge, SaveLoadBridge, ShellBridge};
use refugium_node::core::Method;
use refugium_node::fake::ScriptedCore;
use refugium_node::node::{Clock, SystemClock};
use refugium_view::fixtures;
use serde_json::json;
use slint::{ComponentHandle, Timer, TimerMode};

fn now() -> u64 {
    SystemClock.now()
}

fn script() -> ScriptedCore {
    let sc = ScriptedCore::new().synced(now());
    sc.reply(
        Method::GetBlockchainInfo,
        json!({
            "chain": "signet", "blocks": 324_700, "headers": 324_700, "time": now(),
            "mediantime": 1_790_985_704u64, "initialblockdownload": false, "pruned": false,
        }),
    );
    sc
}

fn settle(app: &AppWindow) {
    let busy = |a: &AppWindow| {
        a.global::<NodeBridge>().get_job_running() || a.global::<RoundBridge>().get_mr_running() > 0
    };
    let weak = app.as_weak();
    let deadline = Instant::now() + Duration::from_secs(60);
    let t = Timer::default();
    let mut quit = false;
    t.start(TimerMode::Repeated, Duration::from_millis(5), move || {
        if quit {
            return;
        }
        let still = weak.upgrade().is_some_and(|a| busy(&a));
        if !still || Instant::now() > deadline {
            quit = true;
            slint::quit_event_loop().unwrap();
        }
    });
    slint::run_event_loop_until_quit().unwrap();
    t.stop();
}

/// Create opened on its Start page, nothing chosen.
fn open_start(sc: &ScriptedCore) -> AppWindow {
    static INIT: std::sync::Once = std::sync::Once::new();
    INIT.call_once(i_slint_backend_testing::init_integration_test_with_system_time);
    let app = AppWindow::new().unwrap();
    app.window()
        .set_size(slint::LogicalSize::new(1440.0, 40000.0));
    std::mem::forget(shell::install(
        &app,
        fixtures::profiles(),
        Box::new(sc.factory()),
        Rc::new(InstantClock::new()),
    ));
    app.show().unwrap();
    shell::start_up_connect(&app);
    settle(&app);
    by_label(&app, "Create a Refugium").invoke_accessible_default_action();
    common::blank_start(&app);
    let _ = app.global::<ShellBridge>().get_route();
    app
}

/// Press a radio card by its label, as a click does.
fn click_card(app: &AppWindow, label: &str) {
    ElementHandle::find_by_accessible_label(app, label)
        .find(|e| e.accessible_role() == Some(AccessibleRole::RadioButton))
        .unwrap_or_else(|| panic!("no card {label:?}"))
        .invoke_accessible_default_action();
}

/// rw#279 s1 I4: a click on the "Build my own" card adds one own refuge (SH-1), through the card's
/// real callback.
#[test]
fn start_build_my_own_card_click_adds_a_refuge() {
    let sc = script();
    let app = open_start(&sc);
    let b = app.global::<CreateBridge>();
    assert_eq!(
        b.get_bar_reason().as_str(),
        "Pick a refuge for this Refugium first."
    );
    click_card(&app, "Build my own");
    // MOH A2: Continue is enabled, and the line says Owner and heir is not the picked card.
    assert_eq!(
        b.get_bar_reason().as_str(),
        "Pick a ready-made refuge, then press Continue."
    );
}

/// rw#279 s1 I2: Approve with no save file open opens the Save dialog titled "Save this Refugium
/// first" (SH-5).
#[test]
fn approve_without_save_file_titles_the_dialog() {
    let sc = script();
    let app = open_start(&sc);
    click_card(&app, "Build my own");
    let b = app.global::<CreateBridge>();
    b.invoke_approve_offline();
    let sl = app.global::<SaveLoadBridge>();
    assert!(sl.get_save_open());
    assert_eq!(sl.get_save_intro().as_str(), "Save this Refugium first");
}

/// rw#279 s1 I1 (SH-1): a preset card added shows the pill "Added", the list "Refuges in this
/// Refugium" holds its refuge with a Remove button, and "Add another preset" is drawn; Remove
/// empties the list.
#[test]
fn start_added_pill_list_and_remove() {
    let sc = script();
    let app = open_start(&sc);
    assert!(!has_label(&app, "Added"));
    assert!(!has_label(&app, "Refuges in this Refugium"));
    assert!(!has_label(&app, "Add another preset"));
    click_card(&app, "Owner and heir");
    assert!(has_label(&app, "Added"), "no Added pill");
    assert!(has_label(&app, "Refuges in this Refugium"), "no list");
    assert!(
        has_label(&app, "Add another preset"),
        "no Add another preset"
    );
    by_label(&app, "Remove Owner and heir").invoke_accessible_default_action();
    assert!(!has_label(&app, "Added"));
    assert!(!has_label(&app, "Refuges in this Refugium"));
}

/// rw#279 s1 I1 (SH-1, RF-S1): after 8 refuges every add control is off and the page says why.
#[test]
fn start_rf_s1_at_8_refuges() {
    let sc = script();
    let app = open_start(&sc);
    let reason = "A Refugium holds at most 8 refuges.";
    for _ in 0..8 {
        assert!(!has_label(&app, reason));
        click_card(&app, "Build my own");
    }
    assert!(has_label(&app, reason), "RF-S1 is not on the page");
    for card in ["Build my own", "Owner and heir"] {
        let e = ElementHandle::find_by_accessible_label(&app, card)
            .find(|e| e.accessible_role() == Some(AccessibleRole::RadioButton))
            .unwrap();
        assert_eq!(e.accessible_enabled(), Some(false), "{card}");
    }
    assert_eq!(
        by_label(&app, "Add another preset").accessible_enabled(),
        Some(false)
    );
}
