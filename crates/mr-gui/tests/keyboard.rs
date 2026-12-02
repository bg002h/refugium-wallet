//! Lane U's Done-when: a keyboard-only traversal with the focus ring visible
//! (UI §5.5; addendum §3), on the headless platform's real layout (G-19).
#![allow(clippy::unwrap_used, clippy::expect_used)]

use crate::common;

use std::collections::BTreeSet;

use common::{INTERACTIVE, Node, enter, focus_rings, tab};
use mr_gui::screenshot::{self, WIDE};
use mr_gui::shell;
use mr_gui::ui::{AppWindow, Route, ShellBridge};
use refugium_view::fixtures;
use slint::ComponentHandle;
use slint::platform::software_renderer::MinimalSoftwareWindow;

/// The interactive node the single visible ring surrounds (4 px outside it).
fn focused(app: &AppWindow, window: &MinimalSoftwareWindow) -> Node {
    screenshot::capture(window, WIDE, 1.0);
    let rings = focus_rings(app);
    assert_eq!(
        rings.len(),
        1,
        "exactly one visible focus ring, got {rings:?}"
    );
    let (x, y, w, h) = rings[0];
    let nodes = common::dump(app);
    nodes
        .into_iter()
        .filter(|n| INTERACTIVE.contains(&n.role))
        .find(|n| {
            (n.x - 4.0 - x).abs() < 0.5
                && (n.y - 4.0 - y).abs() < 0.5
                && (n.w + 8.0 - w).abs() < 0.5
                && (n.h + 8.0 - h).abs() < 0.5
        })
        .unwrap_or_else(|| panic!("the ring {:?} surrounds no interactive element", rings[0]))
}

fn interactive_labels(app: &AppWindow) -> BTreeSet<String> {
    common::dump(app)
        .into_iter()
        .filter(|n| INTERACTIVE.contains(&n.role))
        .map(|n| n.label)
        .collect()
}

/// Tab through the whole screen; every interactive element is reached, each
/// with its ring, and the traversal wraps.
fn traverse(app: &AppWindow, window: &MinimalSoftwareWindow) -> Vec<String> {
    // Every control, including those a scrolling screen (the dashboard, plan
    // U2) keeps below the fold: list them on a window tall enough to show all.
    screenshot::capture(window, (WIDE.0, 6000), 1.0);
    let all = interactive_labels(app);
    screenshot::capture(window, WIDE, 1.0);
    let mut order = Vec::new();
    for _ in 0..all.len() {
        tab(app.window());
        order.push(focused(app, window).label);
    }
    let reached: BTreeSet<String> = order.iter().cloned().collect();
    assert_eq!(
        reached, all,
        "Tab must reach every interactive element once"
    );
    tab(app.window());
    assert_eq!(
        focused(app, window).label,
        order[0],
        "traversal wraps to the start"
    );
    order
}

#[test]
fn keyboard_only_from_start_to_a_screen() {
    let window = screenshot::headless_window().unwrap();
    let app = AppWindow::new().unwrap();
    std::mem::forget(shell::install(
        &app,
        fixtures::profiles(),
        Box::new(refugium_node::fake::ScriptedCore::new().factory()),
        std::rc::Rc::new(mr_gui::clock::InstantClock::new()),
    ));
    app.show().unwrap();
    screenshot::capture(&window, WIDE, 1.0);
    assert!(
        focus_rings(&app).is_empty(),
        "no ring before the keyboard is used"
    );

    // Start screen (PMD-6, rewritten in D23-2; D23-3 adds "Create a Refugium"):
    // Include the network window selector in keyboard traversal.
    let order = traverse(&app, &window);
    assert_eq!(order.len(), 7);
    assert_eq!(
        order,
        [
            "Create a Refugium",
            "Open a Refugium from its plates",
            "Open saved work",
            "Connect to your node",
            "How Refugium works",
            "Settings",
            "Open Testnet4 window"
        ]
    );
    // Return on "Connect to your node" opens the Node screen.
    while focused(&app, &window).label != "Connect to your node" {
        tab(app.window());
    }
    enter(app.window());
    assert_eq!(app.global::<ShellBridge>().get_route(), Route::Node);
    // The stand-in shell, through its hook.
    app.invoke_open_profile(0);
    assert_eq!(app.global::<ShellBridge>().get_route(), Route::Overview);

    // Shell: the icon-only switch, the seven destinations and the dashboard's
    // "New setup".
    screenshot::capture(&window, WIDE, 1.0);
    let order = traverse(&app, &window);
    for want in [
        "Switch profile",
        "Overview",
        "Receive",
        "Recovery manual",
        "New setup",
    ] {
        assert!(
            order.iter().any(|l| l == want),
            "{want} not reached: {order:?}"
        );
    }
    // Space and Return both operate a destination.
    while focused(&app, &window).label != "Receive" {
        tab(app.window());
    }
    enter(app.window());
    assert_eq!(app.global::<ShellBridge>().get_route(), Route::Receive);
    while focused(&app, &window).label != "Signers" {
        tab(app.window());
    }
    common::press(app.window(), " ");
    assert_eq!(app.global::<ShellBridge>().get_route(), Route::Signers);
    // And the icon-only switch, from the keyboard, goes back to the start.
    while focused(&app, &window).label != "Switch profile" {
        tab(app.window());
    }
    enter(app.window());
    assert_eq!(app.global::<ShellBridge>().get_route(), Route::Start);
}
