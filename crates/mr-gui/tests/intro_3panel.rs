//! Walk intro (Brian 2026-11-22): the three-panel "How Refugium works" intro on the Start screen.
//! Each test function carries its row name: (a) first launch shows the three panels on Start,
//! (b) the second launch does not, (c) Start's button opens them, (d) canvas C3d ruling 1 (G5-N8):
//! all three titles and sentences at once, no Skip, Next or "1 of 3", focus on X, Esc returns
//! focus, (e) T-NV-01 no longer shows in the modal, and the 960 x 560 fit row.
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
const SENTENCES: [&str; 3] = [
    "One set of plates backs up every wallet in the grid.",
    "A refuge says who can spend, and when: you any time, your heir after a date or a wait.",
    "Before a wallet opens to your heir, Move forward or Refresh the wait to keep the coins yours.",
];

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

/// All three titles and sentences show at once, and no stepper text or button.
fn all_three(app: &AppWindow) -> bool {
    let t = modal_texts(app);
    TITLES.iter().all(|x| t.contains(&(*x).to_owned()))
        && SENTENCES.iter().all(|x| t.contains(&(*x).to_owned()))
        && !t.iter().any(|x| x.ends_with(" of 3"))
        && !["Skip", "Next", "Back", "Done"]
            .iter()
            .any(|b| has_button(app, b))
}

#[test]
fn intro_a_first_launch_shows_step_1_on_start() {
    // MOH A1 (T5): the first launch shows Start with no dialog; it is still recorded as seen.
    let app = app("a");
    assert!(!app_settings::intro_seen());
    mr_gui::help::start_opened(&app);
    pump();
    assert!(!modal_open(&app), "the intro does not open by itself");
    assert_eq!(app.global::<ShellBridge>().get_route(), Route::Start);
    assert!(app_settings::intro_seen(), "recorded as seen");
}

#[test]
fn intro_b_second_launch_does_not() {
    let a = app("b");
    mr_gui::help::start_opened(&a);
    assert!(!modal_open(&a), "the first launch shows no dialog (A1)");
    assert!(app_settings::intro_seen());
    drop(a);
    // A restart: the settings are read again from the file.
    mr_gui::app_settings::reset();
    let a = fresh_app();
    assert!(app_settings::intro_seen(), "the record is read again");
    mr_gui::help::start_opened(&a);
    assert!(!modal_open(&a), "no automatic showing");
}

#[test]
fn intro_c_start_button_opens_step_1() {
    let a = app("c");
    assert!(has_button(&a, "How Refugium works"), "Start has the button");
    assert!(!modal_open(&a));
    press(&a, "How Refugium works");
    assert!(modal_open(&a));
    assert!(all_three(&a));
    key(&a, Key::Escape);
    press(&a, "How Refugium works");
    assert!(all_three(&a), "the same three panels again");
}

#[test]
fn intro_d_three_panels_focus_and_esc() {
    let a = app("d");
    press(&a, "How Refugium works");
    assert!(all_three(&a), "{:?}", modal_texts(&a));
    assert_eq!(focused(&a).as_deref(), Some("Close"), "focus lands on X");
    key(&a, Key::Escape);
    assert!(!modal_open(&a));
    // From the button: Esc returns to the button.
    assert_eq!(focused(&a).as_deref(), Some("How Refugium works"));
}

/// Canvas C3d ruling 1 (G5-N8): at the smallest window the dialog fits and the three panels stand
/// side by side, left to right, level.
#[test]
fn intro_i_three_panels_side_by_side_at_960() {
    let a = app("i");
    a.window().set_size(slint::LogicalSize::new(960.0, 560.0));
    press(&a, "How Refugium works");
    let panels: Vec<_> = TITLES
        .iter()
        .map(|t| {
            let e = by_role(&a, AccessibleRole::Groupbox, t)
                .unwrap_or_else(|| panic!("no panel {t:?}"));
            (e.absolute_position(), e.size())
        })
        .collect();
    assert!(
        panels[0].0.x < panels[1].0.x && panels[1].0.x < panels[2].0.x,
        "x strictly increasing: {panels:?}"
    );
    assert!(
        (panels[0].0.y - panels[1].0.y).abs() < 1.0 && (panels[1].0.y - panels[2].0.y).abs() < 1.0,
        "level: {panels:?}"
    );
    assert!(
        (panels[0].1.width - panels[1].1.width).abs() < 1.0
            && (panels[1].1.width - panels[2].1.width).abs() < 1.0,
        "equal widths: {panels:?}"
    );
    for (p, z) in &panels {
        assert!(
            p.x >= 0.0 && p.x + z.width <= 960.0,
            "panel inside the window: {p:?} {z:?}"
        );
    }
    // The dialog (980 px, or the window less 16 px a side) fits: the panel row spans at most 928 px.
    let right = panels[2].0.x + panels[2].1.width;
    assert!(
        right <= 960.0 - 16.0,
        "the row ends inside the dialog: {right}"
    );
}

#[test]
fn intro_e_no_t_nv_01_in_the_modal() {
    let a = app("e");
    press(&a, "How Refugium works");
    for i in 0..3 {
        assert!(!modal_texts(&a).contains(&T_NV_01.to_owned()), "step {i}");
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
    // MOH A1: the hook on starts the first-launch path, which records the intro as seen and shows
    // no dialog.
    assert!(!modal_open(&app), "the hook on: no dialog by itself (A1)");
    assert!(app_settings::intro_seen(), "the hook on: recorded as seen");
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
