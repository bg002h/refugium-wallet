//! Lane U's Done-when for the create wizard: keyboard-only traversal with the
//! focus ring visible (UI §5.5; addendum §3), on the headless platform's real
//! layout (G-19).
#![allow(clippy::unwrap_used, clippy::expect_used)]

use crate::common;

use std::collections::BTreeSet;

use common::{INTERACTIVE, enter, focus_rings, tab};
use mr_gui::screenshot;
use mr_gui::ui::{AppWindow, Route, ShellBridge, WizardBridge};
use mr_gui::{shell, wizard};
use refugium_view::fixtures::{self, wizard as fx};
use slint::ComponentHandle;
use slint::platform::software_renderer::MinimalSoftwareWindow;

/// Wide, and tall enough that no control is scrolled out of the testing API's
/// view (it skips elements a Flickable clips away).
const WIDE: (u32, u32) = (1440, 4000);

fn focused(app: &AppWindow, window: &MinimalSoftwareWindow) -> String {
    screenshot::capture(window, WIDE, 1.0);
    let rings = focus_rings(app);
    assert_eq!(
        rings.len(),
        1,
        "exactly one visible focus ring, got {rings:?}"
    );
    let (x, y, w, h) = rings[0];
    common::dump(app)
        .into_iter()
        .filter(|n| INTERACTIVE.contains(&n.role))
        .find(|n| {
            (n.x - 4.0 - x).abs() < 0.5
                && (n.y - 4.0 - y).abs() < 0.5
                && (n.w + 8.0 - w).abs() < 0.5
                && (n.h + 8.0 - h).abs() < 0.5
        })
        .unwrap_or_else(|| panic!("the ring {:?} surrounds no interactive element", rings[0]))
        .label
}

fn interactive(app: &AppWindow) -> BTreeSet<String> {
    common::dump(app)
        .into_iter()
        .filter(|n| INTERACTIVE.contains(&n.role))
        .map(|n| n.label)
        .collect()
}

/// Tab until `label` has the focus ring; fails after a full round.
fn tab_to(app: &AppWindow, window: &MinimalSoftwareWindow, label: &str) {
    let n = interactive(app).len() + 2;
    for _ in 0..n {
        tab(app.window());
        if focused(app, window) == label {
            return;
        }
    }
    panic!("{label} never focused");
}

fn open(window: &MinimalSoftwareWindow) -> AppWindow {
    let app = AppWindow::new().unwrap();
    std::mem::forget(shell::install(
        &app,
        fixtures::profiles(),
        Box::new(refugium_node::fake::ScriptedCore::new().factory()),
        std::rc::Rc::new(mr_gui::clock::InstantClock::new()),
    ));
    app.show().unwrap();
    screenshot::capture(window, WIDE, 1.0);
    app.invoke_open_profile(0);
    screenshot::capture(window, WIDE, 1.0);
    tab_to(&app, window, "New setup");
    enter(app.window());
    assert_eq!(app.global::<ShellBridge>().get_route(), Route::CreateWizard);
    app
}

#[test]
fn keyboard_reaches_every_wizard_control_with_its_ring() {
    let window = screenshot::headless_window().unwrap();
    let app = open(&window);
    screenshot::capture(&window, WIDE, 1.0);
    let all = interactive(&app);
    let mut reached = BTreeSet::new();
    for _ in 0..all.len() * 2 {
        tab(app.window());
        reached.insert(focused(&app, &window));
        if reached == all {
            break;
        }
    }
    assert_eq!(reached, all, "Tab must reach every interactive element");
    for want in [
        "Guided",
        "Advanced",
        "Manual",
        "Step 1, Setup, current step",
        "Continue to people",
        "Leave for now",
        "Abandon this draft",
    ] {
        assert!(reached.contains(want), "{want}: {reached:?}");
    }
}

#[test]
fn keyboard_only_walk_with_space_and_return() {
    let window = screenshot::headless_window().unwrap();
    let app = open(&window);
    // A preset by Space; Advanced by Return; on to step 2 by Return.
    // The card speaks its title, mr's name and description, then its paths.
    let presets = app.global::<WizardBridge>().get_presets();
    let card = slint::Model::row_data(&presets, 2)
        .unwrap()
        .spoken
        .to_string();
    assert!(
        card.starts_with("3-of-5 and two heirs (3of5-2heirs). "),
        "{card}"
    );
    tab_to(&app, &window, &card);
    common::press(app.window(), " ");
    let presets = app.global::<WizardBridge>().get_presets();
    assert!(slint::Model::row_data(&presets, 2).unwrap().selected);
    tab_to(&app, &window, "Advanced");
    enter(app.window());
    assert_eq!(app.global::<WizardBridge>().get_level(), 1);
    tab_to(&app, &window, "Continue to people");
    enter(app.window());
    assert_eq!(app.global::<WizardBridge>().get_step(), 2);
    // Back to step 1 from the rail, by keyboard.
    tab_to(&app, &window, "Step 1, Setup, done");
    enter(app.window());
    assert_eq!(app.global::<WizardBridge>().get_step(), 1);
}

#[test]
fn a_disabled_continue_is_focusable_and_does_nothing() {
    let window = screenshot::headless_window().unwrap();
    let app = open(&window);
    wizard::load(&app, fx::refusals_draft(), &fx::store_clean());
    wizard::with_model(&app, |m| {
        let _ = m.proceed();
    });
    screenshot::capture(&window, WIDE, 1.0);
    tab_to(&app, &window, "Continue");
    enter(app.window());
    common::press(app.window(), " ");
    assert_eq!(app.global::<WizardBridge>().get_step(), 2);
}
