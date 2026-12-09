//! H-13 (walk 2026-11-20): Create's page keys after Mint, on the details.
//! After Mint, "Show details" and a mouse scroll to the bottom, Home, End,
//! Page Up and Page Down did nothing. Through the real window on Slint's
//! testing backend with mock time (as `page_keys.rs`).
#![allow(clippy::unwrap_used, clippy::expect_used)]

use crate::common;

use std::rc::Rc;
use std::time::{Duration, Instant};

use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use mr_gui::shell;
use mr_gui::ui::{AppWindow, CreateBridge, NodeBridge, RoundBridge};
use refugium_node::core::Method;
use refugium_node::fake::ScriptedCore;
use refugium_node::node::{Clock, SystemClock};
use refugium_view::fixtures;
use serde_json::json;
use slint::ComponentHandle;
use slint::platform::{Key, WindowEvent};

const TIP_TIME: u64 = 1_790_985_704;

fn pump_once() {
    slint::quit_event_loop().unwrap();
    slint::run_event_loop_until_quit().unwrap();
}

fn tick(ms: u64) {
    i_slint_backend_testing::mock_elapsed_time(Duration::from_millis(ms));
    pump_once();
}

fn idle(a: &AppWindow) -> bool {
    !a.global::<NodeBridge>().get_job_running() && a.global::<RoundBridge>().get_mr_running() == 0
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

fn press(app: &AppWindow, label: &str) {
    ElementHandle::find_by_accessible_label(app, label)
        .find(|e| e.accessible_role() == Some(AccessibleRole::Button))
        .unwrap_or_else(|| panic!("no button {label:?}"))
        .invoke_accessible_default_action();
    tick(16);
}

fn key(app: &AppWindow, k: Key) {
    app.window()
        .dispatch_event(WindowEvent::KeyPressed { text: k.into() });
    app.window()
        .dispatch_event(WindowEvent::KeyReleased { text: k.into() });
    tick(16);
}

/// The wheel over the page, then the time its animation takes.
fn wheel(app: &AppWindow, dy: f32) {
    let position = slint::LogicalPosition::new(900.0, 250.0);
    app.window()
        .dispatch_event(WindowEvent::PointerMoved { position });
    app.window().dispatch_event(WindowEvent::PointerScrolled {
        position,
        delta_x: 0.0,
        delta_y: dy,
    });
    tick(16);
    tick(1000);
}

/// Where the page is: the details button's text y (a clipped item keeps its
/// place in the tree).
fn y(app: &AppWindow) -> f32 {
    common::text_items(app.window())
        .into_iter()
        .find(|t| t.text == "Show details" || t.text == "Hide details")
        .expect("the details button's text")
        .rect
        .1
}

/// The example, minted, in a tall window (a clipped button is not in the
/// accessibility tree, so the buttons are pressed tall).
fn minted() -> AppWindow {
    i_slint_backend_testing::init_integration_test_with_mock_time();
    let sc = ScriptedCore::new().synced(SystemClock.now());
    sc.reply(
        Method::GetBlockchainInfo,
        json!({
            "chain": "signet", "blocks": 324_700, "headers": 324_700, "time": SystemClock.now(),
            "mediantime": TIP_TIME, "initialblockdownload": false, "pruned": false,
        }),
    );
    let app = AppWindow::new().unwrap();
    app.window()
        .set_size(slint::LogicalSize::new(1440.0, 4000.0));
    let installed = shell::install_round(
        &app,
        fixtures::profiles(),
        Box::new(sc.factory()),
        Rc::new(mr_gui::clock::InstantClock::new()),
    );
    app.show().unwrap();
    shell::start_up_connect(&app);
    pump_until(&app, "the start-up Connect", idle);
    press(&app, "Create a Refugium");
    common::plane_preset_example(&app, &installed.create);
    let b = app.global::<CreateBridge>();
    pump_until(&app, "step 3's path call", idle);
    assert!(b.invoke_open_step(5));
    tick(16);
    assert!(b.get_mint_enabled(), "{}", b.get_mint_reason());
    press(&app, "Mint");
    pump_until(&app, "Mint", idle);
    tick(16);
    assert!(b.get_minted(), "not Minted: {}", b.get_job_text());
    // T24 (SL-11): the Save question after a Mint with no file open.
    press(&app, "Not now");
    tick(16);
    app
}

fn details_shown() -> AppWindow {
    let app = minted();
    press(&app, "Show details");
    pump_until(&app, "details", idle);
    short(&app);
    app
}

fn short(app: &AppWindow) {
    app.window()
        .set_size(slint::LogicalSize::new(1440.0, 500.0));
    tick(16);
    tick(500);
}

fn tall(app: &AppWindow) {
    app.window()
        .set_size(slint::LogicalSize::new(1440.0, 4000.0));
    tick(16);
}

/// H-13: Show details, a mouse scroll to the bottom: Home, PgUp, End and
/// PgDn each move the page (End and PgDn stay at the bottom).
#[test]
fn h13_page_keys_after_mouse_scroll_on_minted_details() {
    let app = details_shown();
    let top = y(&app);
    for _ in 0..30 {
        wheel(&app, -600.0);
    }
    let bottom = y(&app);
    assert!(bottom < top, "the wheel moved the page ({top} -> {bottom})");
    key(&app, Key::PageDown);
    assert_eq!(y(&app), bottom, "PageDown at the bottom stays");
    key(&app, Key::End);
    assert_eq!(y(&app), bottom, "End at the bottom stays");
    key(&app, Key::PageUp);
    let up = y(&app);
    assert!(up > bottom, "PageUp moves up ({bottom} -> {up})");
    key(&app, Key::Home);
    assert_eq!(y(&app), top, "Home is the top");
}

/// H-13: right after Show details, before any scroll, the keys page.
#[test]
fn h13_page_keys_right_after_show_details() {
    let app = details_shown();
    let top = y(&app);
    key(&app, Key::PageDown);
    let down = y(&app);
    assert!(down < top, "PageDown pages ({top} -> {down})");
    key(&app, Key::End);
    assert!(y(&app) < down, "End goes below PageDown's place");
    key(&app, Key::Home);
    assert_eq!(y(&app), top, "Home is the top");
}

/// H-13: after Hide details the keys still page.
#[test]
fn h13_page_keys_after_hide_details() {
    let app = details_shown();
    for _ in 0..30 {
        wheel(&app, -600.0);
    }
    key(&app, Key::Home);
    tall(&app);
    press(&app, "Hide details");
    pump_until(&app, "hide", idle);
    short(&app);
    let top = y(&app);
    key(&app, Key::End);
    assert!(y(&app) < top, "End after Hide moves the page");
    key(&app, Key::Home);
    assert_eq!(y(&app), top, "Home after Hide is the top");
}
