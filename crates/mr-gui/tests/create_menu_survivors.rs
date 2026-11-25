#![allow(clippy::unwrap_used, clippy::expect_used)]

use crate::common;

use std::rc::Rc;
use std::time::{Duration, Instant};

use common::{by_label, has_label};
use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use mr_gui::clock::InstantClock;
use mr_gui::shell;
use mr_gui::ui::{AppWindow, CreateBridge, NodeBridge, RoundBridge, ShellBridge};
use refugium_node::core::Method;
use refugium_node::fake::ScriptedCore;
use refugium_node::node::{Clock, SystemClock};
use refugium_view::create::menu::{self, Offer};
use refugium_view::create::{CreateModel, HeirCard, Role};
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

/// Open the round's Create and choose Build my own.
fn open_bmo(sc: &ScriptedCore) -> AppWindow {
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
    by_label(&app, "Create a New Refugium").invoke_accessible_default_action();
    let _ = app.global::<ShellBridge>().get_route();
    app.global::<CreateBridge>()
        .invoke_choose_preset(menu::BMO_CARD.into());
    app
}

/// Press the `nth` element (from 0) labelled `label`.
fn click(app: &AppWindow, label: &str, nth: usize) {
    ElementHandle::find_by_accessible_label(app, label)
        .nth(nth)
        .unwrap_or_else(|| panic!("no element {nth} labelled {label:?}"))
        .invoke_accessible_default_action();
}

/// Each label drawn, each below the one before.
fn by_role(app: &AppWindow, label: &str, role: AccessibleRole) -> Vec<ElementHandle> {
    let mut v: Vec<ElementHandle> = ElementHandle::find_by_accessible_label(app, label)
        .filter(|e| e.accessible_role() == Some(role))
        .collect();
    v.sort_by(|a, b| a.absolute_position().y.total_cmp(&b.absolute_position().y));
    v
}

/// Survivor 1042:94 (`i + 1` -> `i * 1` in `bands`): each refuge's `index`
/// is the 1-based number `open-path-editor` takes back; a 0-based one opens
/// nothing for the first refuge and the first refuge's path for the second.
#[test]
fn gui_surv_edit_button_opens_its_own_refuges_path() {
    let sc = script();
    let app = open_bmo(&sc);
    let b = app.global::<CreateBridge>();
    let mut m = twin();
    assert!(b.invoke_open_step(2));
    assert!(m.open_step(2));
    let hid = b.invoke_add_person();
    let h = m.add_person();
    b.invoke_tick_role(hid, 2, true);
    m.tick_role(h, Role::Heir, true);
    assert!(b.invoke_open_step(3));
    assert!(m.open_step(3));
    b.invoke_press_offer(0);
    let r1 = m.offer_press(Offer::Everyday).unwrap();
    b.invoke_press_offer(1);
    let r2 = m.offer_press(Offer::M1).unwrap();
    let (p1, p2) = (m.paths(r1)[0], m.paths(r2)[0]);
    // The editors differ in the wait box: Everyday has no wait, M1 has one.
    assert!(
        !m.wait_on(p1) && m.wait_on(p2),
        "the two editors must differ"
    );
    let wait_box = || {
        by_role(&app, "Wait after each deposit", AccessibleRole::Checkbox)
            .first()
            .map(|e| e.accessible_checked())
    };
    // The second refuge's Edit button.
    click(
        &app,
        &format!("Edit spending path 1 of {}", m.refuge_name(r2)),
        0,
    );
    m.open_editor(p2);
    assert_eq!(m.editor_open(), Some(p2));
    assert_eq!(
        wait_box(),
        Some(Some(true)),
        "second Edit did not open the second path"
    );
    click(&app, "Done", 0);
    m.close_editor();
    // The first refuge's Edit button.
    click(
        &app,
        &format!("Edit spending path 1 of {}", m.refuge_name(r1)),
        0,
    );
    m.open_editor(p1);
    assert_eq!(
        wait_box(),
        Some(Some(false)),
        "first Edit did not open the first path"
    );
}

/// Survivor 1242:48 (guard -> false / true in `people_rows`): Build my own's
/// step 2 draws the Executor mode's line (S4-3, P-9) for an Heir whose card
/// is an Executor row, and nothing once that row is gone.
#[test]
fn gui_surv_bmo_executor_mode_line() {
    let sc = script();
    let app = open_bmo(&sc);
    let b = app.global::<CreateBridge>();
    let mut m = twin();
    assert!(b.invoke_open_step(2));
    assert!(m.open_step(2));
    let hid = b.invoke_add_person();
    let h = m.add_person();
    b.invoke_tick_role(hid, 2, true);
    m.tick_role(h, Role::Heir, true);
    let eid = b.invoke_add_person();
    let e = m.add_person();
    b.invoke_tick_role(eid, 3, true);
    m.tick_role(e, Role::Helper, true);
    let pill = m
        .person_heir_pills(h)
        .into_iter()
        .find(|p| matches!(p.card, HeirCard::Executor(Some(_))))
        .expect("an Executor pill");
    click(&app, &pill.label, 0);
    m.set_person_heir_card(h, pill.card);
    let line = refugium_view::wizard::texts::fill(
        refugium_view::create::EXECUTOR_LINE,
        &[("<that row's title>", &m.person_title(e))],
    );
    assert!(has_label(&app, &line), "no Executor line {line:?}");
    // Probe (reported, not asserted): the card once the Executor row is removed.
    b.invoke_remove_person(eid);
    m.remove_person(e);
    eprintln!("after removal: {:?}", m.person_heir_card(h));
    assert!(!has_label(&app, &line), "the line outlives its row");
    assert!(
        !common::text_items(app.window())
            .iter()
            .any(|i| i.text.contains("keeps the heir's card in their kit")),
        "an Executor line is drawn for a removed Executor row"
    );
}
fn twin() -> CreateModel {
    let mut m = CreateModel::new();
    assert!(m.choose_build_my_own());
    m
}
