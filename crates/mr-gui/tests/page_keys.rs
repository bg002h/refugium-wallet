//! Paging keys (UI §5.5 "Paging keys" [W3a-E1], walk W3, 2026-11-17): Page
//! Up, Page Down, Home and End move a screen's page, through the real
//! window on Slint's testing backend, on Restore step 5 (the screen that
//! was walked). The other screens' rows are in `scroll.rs` (start, the
//! dashboard, the wizard), `round_screens.rs` (the round's screens) and
//! `selectable_drag.rs` (the harness).
#![allow(clippy::unwrap_used, clippy::expect_used)]

use crate::common;

use std::rc::Rc;
use std::time::{Duration, Instant};

use common::{by_label, shows_line};
use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use mr_gui::shell;
use mr_gui::ui::{AppWindow, NodeBridge, RestoreBridge, RoundBridge};
use refugium_node::core::Method;
use refugium_node::fake::ScriptedCore;
use refugium_node::node::{Clock, SystemClock};
use refugium_view::fixtures;
use serde_json::json;
use slint::ComponentHandle;
use slint::platform::Key;

/// The restore set (mnemonic-refugium `design/SPEC_mr_codec_api.md` §8.3).
const CARD: &str = "mr1q2qgytesqqs2pprl6hkvsyppqqxpxpgnxjakqqn88sqhsjdx5fvq46wyrwc8kym3hjfgx6uc";
const PLATE0: &str = "mk1qpe88wpqqsqs464za2dx5fvqlcpue0vssqygrqyqsqygpqyqsqyqgdv8eutaeecz7qknq3hrhwuhnmh73lskjz9v2ghy7gyfjmqank3knfxx mk1qpe88wppgwfe0xylqnymu87dk285xpcr597g4eyzh29tyvrw9ejqgqhkrlw43s0dmzrjhavp078mwhgwft5unnhzkumsmzh2ys08lyfdq";
const PLATE1: &str = "mk1qplq0wpqqsqs464zafwn3qmklcpue0vssqygrqyqsqygrqyqsqyqgdv8eucqhdw0x6u65620g08tmhcu86w4a6jz8xu7jw49rgyrxvqy6c75 mk1qplq0wpp9fq27ft6c2shapn4vlvfgzszmv90fvh5r8gzfckx099fg9pwrdc7szuznkqum7msg7m4pgqsmv3ls8h9u5futln6j2m7t8pfq";
const SC0: &str = "2137a84b584e5429:@0=sc:c400-b6d1-75c8-f0f0-9bec-abd1-8fe8-c6f5";
const SC1: &str = "2137a84b584e5429:@1=sc:14cb-7623-adb1-8ddd-d0b4-4567-a689-5f7a";
const TIP_TIME: u64 = 1_790_985_704;

fn now() -> u64 {
    SystemClock.now()
}

/// A tip that passes checks 5 to 7.
fn tip() -> serde_json::Value {
    json!({
        "chain": "signet", "blocks": 324_700, "headers": 324_700, "time": now(),
        "mediantime": TIP_TIME, "initialblockdownload": false, "pruned": false,
    })
}

fn pump_once() {
    slint::quit_event_loop().unwrap();
    slint::run_event_loop_until_quit().unwrap();
}

fn pump_until(app: &AppWindow, what: &str, cond: impl Fn(&AppWindow) -> bool) {
    let until = Instant::now() + Duration::from_secs(60);
    loop {
        pump_once();
        if cond(app) {
            return;
        }
        assert!(Instant::now() < until, "timed out: {what}");
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn idle(a: &AppWindow) -> bool {
    !a.global::<NodeBridge>().get_job_running() && a.global::<RoundBridge>().get_mr_running() == 0
}

fn by_role(app: &AppWindow, role: AccessibleRole, label: &str) -> Option<ElementHandle> {
    ElementHandle::find_by_accessible_label(app, label).find(|e| e.accessible_role() == Some(role))
}

fn press(app: &AppWindow, label: &str) {
    by_role(app, AccessibleRole::Button, label)
        .unwrap_or_else(|| panic!("no button {label:?}"))
        .invoke_accessible_default_action();
}

/// One key press and release, with `held` modifier keys down around it, then
/// the queued events (the testing backend runs `changed` handlers only as
/// mock time moves).
fn key(app: &AppWindow, k: Key, held: &[Key]) {
    use slint::platform::WindowEvent;
    for m in held {
        app.window()
            .dispatch_event(WindowEvent::KeyPressed { text: (*m).into() });
    }
    app.window()
        .dispatch_event(WindowEvent::KeyPressed { text: k.into() });
    app.window()
        .dispatch_event(WindowEvent::KeyReleased { text: k.into() });
    for m in held.iter().rev() {
        app.window()
            .dispatch_event(WindowEvent::KeyReleased { text: (*m).into() });
    }
    i_slint_backend_testing::mock_elapsed_time(Duration::from_millis(16));
    pump_once();
}

/// The Restore page (a `RoundPage`).
fn page(app: &AppWindow) -> ElementHandle {
    i_slint_backend_testing::ElementQuery::from_root(app)
        .match_descendants()
        .match_type_name("RoundPage")
        .find_first()
        .expect("RoundPage")
}

fn button_y(app: &AppWindow, label: &str) -> Option<f32> {
    by_role(app, AccessibleRole::Button, label).map(|e| e.absolute_position().y)
}

fn in_view(app: &AppWindow, label: &str) -> bool {
    let p = page(app);
    let (top, bottom) = (
        p.absolute_position().y,
        p.absolute_position().y + p.size().height,
    );
    by_role(app, AccessibleRole::Button, label).is_some_and(|e| {
        let y = e.absolute_position().y;
        y >= top && y + e.size().height <= bottom
    })
}

fn fill_restore_set(b: &RestoreBridge) {
    b.invoke_edit_card(CARD.into());
    let i = b.invoke_add_plate();
    b.invoke_edit_plate(i, format!("@0={PLATE0}").into());
    let j = b.invoke_add_plate();
    b.invoke_edit_plate(j, format!("@1={PLATE1}").into());
    let k = b.invoke_add_seat_check();
    b.invoke_edit_seat_check(k, SC0.into());
    let l = b.invoke_add_seat_check();
    b.invoke_edit_seat_check(l, SC1.into());
}

/// Restore step 5 opened, with no click on the page, at `size`.
fn restore_step5(size: (f32, f32)) -> AppWindow {
    i_slint_backend_testing::init_integration_test_with_mock_time();
    let sc = ScriptedCore::new().synced(now());
    sc.reply(Method::GetBlockchainInfo, tip());
    let app = AppWindow::new().unwrap();
    app.window()
        .set_size(slint::LogicalSize::new(size.0, size.1));
    std::mem::forget(shell::install(
        &app,
        fixtures::profiles(),
        Box::new(sc.factory()),
        Rc::new(mr_gui::clock::InstantClock::new()),
    ));
    app.show().unwrap();
    shell::start_up_connect(&app);
    pump_until(&app, "the start-up Connect", idle);
    by_label(&app, "Open a Refugium from its plates").invoke_accessible_default_action();
    // The real event loop runs `changed` handlers every turn; the testing
    // backend only as mock time moves.
    i_slint_backend_testing::mock_elapsed_time(Duration::from_millis(16));
    pump_once();
    let b = app.global::<RestoreBridge>();
    fill_restore_set(&b);
    assert!(b.invoke_open_step(5));
    i_slint_backend_testing::mock_elapsed_time(Duration::from_millis(16));
    pump_once();
    app
}

/// Step 5 Checked, mr's panels open, the page at its top.
fn checked_open(size: (f32, f32)) -> AppWindow {
    let app = restore_step5(size);
    press(&app, "Check");
    pump_until(&app, "the Check", |a| {
        idle(a) && a.global::<RestoreBridge>().get_watch_enabled()
    });
    if let Some(d) = by_role(&app, AccessibleRole::Button, "Show details") {
        d.invoke_accessible_default_action();
    }
    pump_until(&app, "details", |a| shows_line(a, "What mr printed"));
    app
}

/// The tallest selectable block on the screen (export's panel text, with
/// mr's panels open): its top and bottom.
fn export_block(app: &AppWindow) -> Option<(f32, f32)> {
    common::dump(app)
        .into_iter()
        .filter(|n| n.role == AccessibleRole::Text && n.type_name == "TextInput")
        .max_by(|a, b| a.h.total_cmp(&b.h))
        .map(|n| (n.y, n.y + n.h))
}

fn page_bottom(app: &AppWindow) -> f32 {
    page(app).absolute_position().y + page(app).size().height
}

/// R1: Page Down moves the page by its height less 40 px, again by as
/// much, and Page Up moves it back.
#[test]
fn restore_step5_page_down_pages() {
    let app = checked_open((1440.0, 900.0));
    let step = page(&app).size().height - 40.0;
    key(&app, Key::PageDown, &[]);
    let y1 = export_block(&app).expect("export's block in view").0;
    key(&app, Key::PageDown, &[]);
    let y2 = export_block(&app).expect("export's block in view").0;
    assert_eq!(y1 - y2, step, "W3a: Page Down pages by the page less 40 px");
    key(&app, Key::PageUp, &[]);
    assert_eq!(
        export_block(&app).map(|b| b.0),
        Some(y1),
        "Page Up pages back"
    );
}

/// R2: End reaches the end of the step (export's block ends in view), Home
/// brings Check back.
#[test]
fn restore_step5_end_and_home() {
    let app = checked_open((1440.0, 900.0));
    let y0 = button_y(&app, "Check").unwrap();
    key(&app, Key::End, &[]);
    assert!(!in_view(&app, "Check"), "W3a: End leaves the top");
    let end = export_block(&app).expect("export's block in view").1;
    assert!(
        end <= page_bottom(&app) + 0.5,
        "W3a: End reaches the step's end"
    );
    key(&app, Key::Home, &[]);
    assert_eq!(button_y(&app, "Check"), Some(y0), "Home: the top");
}

/// The ring's rectangle matches a read-only text input: the focus is in a
/// selectable block.
fn block_focused(app: &AppWindow) -> bool {
    let rings = common::focus_rings(app);
    let Some(r) = rings.first() else {
        return false;
    };
    common::dump(app).iter().any(|n| {
        n.type_name == "TextInput"
            && n.role == AccessibleRole::Text
            && (n.x - 4.0 - r.0).abs() < 0.5
            && (n.y - 4.0 - r.1).abs() < 0.5
    })
}

fn tab_to_block(app: &AppWindow) {
    for _ in 0..40 {
        common::tab(app.window());
        pump_once();
        pump_once();
        if block_focused(app) {
            return;
        }
    }
    panic!("Tab does not reach a selectable block");
}

/// R3: Page Down pages from a focused selectable block.
#[test]
fn page_down_from_a_selectable_block() {
    let app = checked_open((1440.0, 900.0));
    tab_to_block(&app);
    let y0 = button_y(&app, "Check").unwrap();
    key(&app, Key::PageDown, &[]);
    assert_ne!(
        button_y(&app, "Check"),
        Some(y0),
        "W3a: Page Down pages from a selectable block"
    );
}

/// R4 (guard): End in a selectable block moves the text cursor, not the page.
#[test]
fn home_end_stay_in_a_selectable_block() {
    let app = checked_open((1440.0, 900.0));
    tab_to_block(&app);
    let y0 = button_y(&app, "Check");
    key(&app, Key::End, &[]);
    assert_eq!(
        button_y(&app, "Check"),
        y0,
        "End leaves the page where it is"
    );
}

/// R7 (guard): with Ctrl, Page Down is not paging.
#[test]
fn ctrl_page_down_is_not_paging() {
    let app = checked_open((1440.0, 900.0));
    key(&app, Key::PageDown, &[]);
    let y1 = button_y(&app, "Check");
    key(&app, Key::PageDown, &[Key::Control]);
    assert_eq!(button_y(&app, "Check"), y1, "Ctrl+Page Down moves nothing");
}

/// W3a Q3: after a step change the page has the keys, with no click and no
/// ring: End pages, Home returns, Page Down pages.
#[test]
fn w3a_q3_step_change_gives_the_page_the_keys() {
    let app = checked_open((1440.0, 900.0));
    let b = app.global::<RestoreBridge>();
    assert!(b.invoke_open_step(4));
    pump_until(&app, "step 4", |a| {
        a.global::<RestoreBridge>().get_step() == 4
    });
    i_slint_backend_testing::mock_elapsed_time(Duration::from_millis(16));
    assert!(b.invoke_open_step(5));
    pump_until(&app, "step 5", |a| {
        a.global::<RestoreBridge>().get_step() == 5
    });
    i_slint_backend_testing::mock_elapsed_time(Duration::from_millis(16));
    assert!(
        shows_line(&app, "What mr printed"),
        "precondition: panels shown"
    );
    assert!(
        in_view(&app, "Check"),
        "precondition: the step opens at its top"
    );
    assert!(common::focus_rings(&app).is_empty(), "no ring on the page");
    key(&app, Key::End, &[]);
    assert!(
        !in_view(&app, "Check"),
        "W3a: End pages after a step change, with no click"
    );
    key(&app, Key::Home, &[]);
    assert!(in_view(&app, "Check"), "W3a: Home returns to the top");
    key(&app, Key::PageDown, &[]);
    assert!(!in_view(&app, "Check"), "W3a: Page Down pages");
}

/// R8 (guard, SL-E36): keys pressed with the save dialog open page nothing
/// under it.
#[test]
fn dialog_keys_do_not_page() {
    let app = checked_open((1440.0, 900.0));
    app.global::<mr_gui::ui::SaveLoadBridge>()
        .set_save_open(true);
    pump_once();
    let y0 = button_y(&app, "Check");
    key(&app, Key::PageDown, &[]);
    key(&app, Key::End, &[]);
    assert_eq!(
        button_y(&app, "Check"),
        y0,
        "SL-E36: the dialog's keys page nothing"
    );
}

/// H-13, a second screen: a control with the focus is scrolled out of view
/// with the wheel; Home still pages to the top.
#[test]
fn h13_restore_step5_home_after_the_wheel_scrolled_the_focus_away() {
    let app = checked_open((1440.0, 900.0));
    let y0 = button_y(&app, "Check").unwrap();
    // Tab onto the page's first control (Check), then scroll it away.
    for _ in 0..8 {
        key(&app, Key::Tab, &[]);
        if common::focus_rings(&app)
            .iter()
            .any(|r| (r.1 - (y0 - 4.0)).abs() < 1.0)
        {
            break;
        }
    }
    let position = slint::LogicalPosition::new(900.0, 250.0);
    for _ in 0..40 {
        use slint::platform::WindowEvent;
        app.window()
            .dispatch_event(WindowEvent::PointerMoved { position });
        app.window().dispatch_event(WindowEvent::PointerScrolled {
            position,
            delta_x: 0.0,
            delta_y: -600.0,
        });
        i_slint_backend_testing::mock_elapsed_time(Duration::from_millis(1000));
        pump_once();
    }
    assert!(!in_view(&app, "Check"), "the wheel scrolled Check away");
    key(&app, Key::Home, &[]);
    assert_eq!(
        button_y(&app, "Check"),
        Some(y0),
        "H-13: Home pages to the top after the wheel"
    );
}

/// H-13 review I-1: a small wheel scroll does not take the focus from a
/// selectable block; End still moves the text cursor, not the page.
#[test]
fn h13_wheel_leaves_the_focus_in_a_selectable_block() {
    let app = checked_open((1440.0, 900.0));
    tab_to_block(&app);
    let position = slint::LogicalPosition::new(900.0, 250.0);
    {
        use slint::platform::WindowEvent;
        app.window()
            .dispatch_event(WindowEvent::PointerMoved { position });
        app.window().dispatch_event(WindowEvent::PointerScrolled {
            position,
            delta_x: 0.0,
            delta_y: -20.0,
        });
    }
    i_slint_backend_testing::mock_elapsed_time(Duration::from_millis(1000));
    pump_once();
    let y1 = button_y(&app, "Check");
    key(&app, Key::End, &[]);
    assert_eq!(
        button_y(&app, "Check"),
        y1,
        "End leaves the page: the block keeps the focus"
    );
}
