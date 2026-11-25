//! Walk intro (Brian 2026-11-22): the three-panel "How Refugium works" intro on the Start screen.
//! Each test function carries its row name: (a) first launch shows step 1 on Start, (b) the
//! second launch does not, (c) Start's button opens step 1, (d) Next, Back, Done, Esc and the
//! focus on return, (e) T-NV-01 no longer shows in the modal.
#![allow(clippy::unwrap_used, clippy::expect_used, dead_code)]

use crate::common;

use common::text_items;
use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use mr_gui::app_settings;
use mr_gui::ui::{AppWindow, HelpBridge, Route, ShellBridge};
use slint::ComponentHandle;
use slint::platform::Key;

const T_NV_01: &str = "Not in this version yet.";
const TITLES: [&str; 3] = [
    "One backup, many wallets",
    "Each row is a refuge",
    "Each column is an epoch",
];
const STEPS: [&str; 3] = ["1 of 3", "2 of 3", "3 of 3"];

fn app(name: &str) -> AppWindow {
    let d = std::env::temp_dir().join(format!("intro-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    mr_gui::grid_round::set_settings_dir(Some(d));
    fresh_app()
}

fn fresh_app() -> AppWindow {
    static INIT: std::sync::Once = std::sync::Once::new();
    INIT.call_once(i_slint_backend_testing::init_integration_test_with_mock_time);
    let app = AppWindow::new().unwrap();
    app.window()
        .set_size(slint::LogicalSize::new(1000.0, 700.0));
    mr_gui::help::install(&app);
    app.global::<ShellBridge>().set_route(Route::Start);
    app.show().unwrap();
    app
}

fn modal_open(app: &AppWindow) -> bool {
    app.global::<HelpBridge>().get_explainer_open()
}

fn modal_texts(app: &AppWindow) -> Vec<String> {
    text_items(app.window())
        .into_iter()
        .filter(|t| t.within("ExplainerModal"))
        .map(|t| t.text)
        .collect()
}

fn by_role(app: &AppWindow, role: AccessibleRole, label: &str) -> Option<ElementHandle> {
    ElementHandle::find_by_accessible_label(app, label).find(|e| e.accessible_role() == Some(role))
}

/// Two event-loop turns: a `changed` handler runs after the turn that set the property.
fn pump() {
    for _ in 0..2 {
        slint::quit_event_loop().unwrap();
        slint::run_event_loop_until_quit().unwrap();
    }
}

fn press(app: &AppWindow, label: &str) {
    by_role(app, AccessibleRole::Button, label)
        .unwrap_or_else(|| panic!("no button {label:?}"))
        .invoke_accessible_default_action();
    pump();
}

fn key(app: &AppWindow, k: Key) {
    common::press(app.window(), k);
    pump();
}

fn has_button(app: &AppWindow, label: &str) -> bool {
    by_role(app, AccessibleRole::Button, label).is_some()
}

fn focused(app: &AppWindow) -> Option<String> {
    let nodes = common::dump(app);
    let &(x, y, w, h) = common::focus_rings(app).first()?;
    nodes
        .into_iter()
        .filter(|n| common::INTERACTIVE.contains(&n.role))
        .filter(|n| {
            n.x >= x - 1.0 && n.y >= y - 1.0 && n.x + n.w <= x + w + 1.0 && n.y + n.h <= y + h + 1.0
        })
        .min_by(|a, b| {
            let gap = |n: &common::Node| {
                (n.x - x).abs() + (n.y - y).abs() + (n.w - w).abs() + (n.h - h).abs()
            };
            gap(a).total_cmp(&gap(b))
        })
        .map(|n| n.label)
}

fn on_step(app: &AppWindow, i: usize) -> bool {
    let t = modal_texts(app);
    t.contains(&TITLES[i].to_owned()) && t.contains(&STEPS[i].to_owned())
}

#[test]
fn intro_a_first_launch_shows_step_1_on_start() {
    let app = app("a");
    assert!(!app_settings::intro_seen());
    mr_gui::help::start_opened(&app);
    pump();
    assert!(modal_open(&app), "the intro opens by itself");
    assert_eq!(app.global::<ShellBridge>().get_route(), Route::Start);
    assert!(on_step(&app, 0), "{:?}", modal_texts(&app));
    assert!(app_settings::intro_seen(), "recorded as shown");
}

#[test]
fn intro_b_second_launch_does_not() {
    let a = app("b");
    mr_gui::help::start_opened(&a);
    assert!(modal_open(&a), "the first launch shows it");
    drop(a);
    // A restart: the settings are read again from the file.
    mr_gui::app_settings::reset();
    let a = fresh_app();
    mr_gui::help::start_opened(&a);
    assert!(!modal_open(&a), "no second automatic showing");
}

#[test]
fn intro_c_start_button_opens_step_1() {
    let a = app("c");
    assert!(has_button(&a, "How Refugium works"), "Start has the button");
    assert!(!modal_open(&a));
    press(&a, "How Refugium works");
    assert!(modal_open(&a));
    assert!(on_step(&a, 0));
    // Reopened after a step 3 visit, it starts at step 1 again.
    press(&a, "Next");
    press(&a, "Next");
    assert!(on_step(&a, 2));
    key(&a, Key::Escape);
    press(&a, "How Refugium works");
    assert!(on_step(&a, 0), "step 1 again");
}

#[test]
fn intro_d_next_back_done_esc_and_focus() {
    let a = app("d");
    mr_gui::help::start_opened(&a);
    pump();
    assert_eq!(focused(&a).as_deref(), Some("Next"), "focus lands on Next");
    assert!(!has_button(&a, "Back"), "no Back on step 1");
    press(&a, "Next");
    assert!(on_step(&a, 1));
    assert_eq!(focused(&a).as_deref(), Some("Next"));
    press(&a, "Back");
    assert!(on_step(&a, 0));
    key(&a, Key::RightArrow);
    assert!(on_step(&a, 1), "Right arrow is Next");
    key(&a, Key::LeftArrow);
    assert!(on_step(&a, 0), "Left arrow is Back");
    press(&a, "Next");
    press(&a, "Next");
    assert!(on_step(&a, 2));
    assert!(!has_button(&a, "Next"), "no Next on step 3");
    // Enter on the focused Done (a key press, so the focus ring shows).
    key(&a, Key::Return);
    assert!(!modal_open(&a));
    assert_eq!(
        focused(&a).as_deref(),
        Some("Create a New Refugium"),
        "the automatic showing returns to Start's first action"
    );
    // From the button: Esc returns to the button.
    press(&a, "How Refugium works");
    key(&a, Key::Escape);
    assert!(!modal_open(&a));
    assert_eq!(focused(&a).as_deref(), Some("How Refugium works"));
}

#[test]
fn intro_e_no_t_nv_01_in_the_modal() {
    let a = app("e");
    press(&a, "How Refugium works");
    for i in 0..3 {
        assert!(!modal_texts(&a).contains(&T_NV_01.to_owned()), "step {i}");
        if i < 2 {
            press(&a, "Next");
        }
    }
}

#[test]
fn intro_f_intro_auto_for_four_cases() {
    use mr_gui::test_hooks::intro_auto_for;
    assert!(!intro_auto_for(true, false));
    assert!(intro_auto_for(true, true));
    assert!(intro_auto_for(false, false));
    assert!(intro_auto_for(false, true));
}

#[test]
fn intro_g_launch_with_the_hook_on_opens_the_intro() {
    // SAFETY: nextest runs each test in its own process; nothing else reads the environment here.
    unsafe { std::env::set_var(mr_gui::test_hooks::HOOK_VAR, "intro-auto") };
    let app = app("g");
    mr_gui::help::launch(&app);
    pump();
    assert!(modal_open(&app), "the hook on: launch opens the intro");
    assert!(on_step(&app, 0), "{:?}", modal_texts(&app));
}

#[test]
fn intro_h_launch_with_the_hook_unset_does_not() {
    // SAFETY: as in intro_g.
    unsafe { std::env::remove_var(mr_gui::test_hooks::HOOK_VAR) };
    let app = app("h");
    mr_gui::help::launch(&app);
    pump();
    assert!(
        !modal_open(&app),
        "the hook unset: no intro in a debug build"
    );
    assert!(!app_settings::intro_seen());
}
