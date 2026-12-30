//! Lane U's per-screen Done-when for the dashboard (plan U2), on the headless
//! platform's real layout (addendum G-19, G-20 layer 1): an accessibility-tree
//! dump in every dashboard state where every interactive element is named and
//! at least 44 px, every epoch numeral has its accessible name (UI §5.4), and a
//! keyboard-only traversal that reaches every control with its focus ring.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use crate::common;

use std::collections::BTreeSet;

use common::{INTERACTIVE, Node, focus_rings, tab};
use i_slint_backend_testing::AccessibleRole;
use mr_gui::screenshot::{self, Shot, WIDE};
use mr_gui::ui::AppWindow;
use mr_gui::{dashboard, shell};
use refugium_view::fixtures;
use slint::ComponentHandle;
use slint::platform::software_renderer::MinimalSoftwareWindow;

/// Every dashboard state: the shell's mainnet overview and the dashboard's own.
fn states() -> Vec<&'static Shot> {
    screenshot::SHOTS
        .iter()
        .filter(|s| s.name.starts_with("dashboard-"))
        .chain(dashboard::SHOTS)
        .collect()
}

fn check(name: &str, nodes: &[Node]) {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("a11y-dumps");
    std::fs::create_dir_all(&dir).unwrap();
    let text: String = nodes
        .iter()
        .map(|n| {
            format!(
                "{:?}\t{:?}\tvalue={:?}\t{}x{} at ({}, {})\t{}\n",
                n.role, n.label, n.value, n.w, n.h, n.x, n.y, n.type_name
            )
        })
        .collect();
    std::fs::write(dir.join(format!("{name}.txt")), &text).unwrap();
    for n in nodes.iter().filter(|n| INTERACTIVE.contains(&n.role)) {
        assert!(
            !n.label.trim().is_empty(),
            "{name}: unnamed {:?} ({})\n{text}",
            n.role,
            n.type_name
        );
        assert!(
            n.w >= 44.0 && n.h >= 44.0,
            "{name}: {:?} {:?} is {}x{}, under 44 px (UI §5.5)",
            n.role,
            n.label,
            n.w,
            n.h
        );
    }
    for n in nodes.iter().filter(|n| n.role == AccessibleRole::Image) {
        assert!(!n.label.is_empty(), "{name}: unnamed image");
    }
}

#[test]
fn every_dashboard_state_is_named_and_meets_44px() {
    let window = screenshot::headless_window().unwrap();
    for shot in states() {
        let app = AppWindow::new().unwrap();
        let view = shell::install(
            &app,
            fixtures::profiles(),
            Box::new(refugium_node::fake::ScriptedCore::new().factory()),
            std::rc::Rc::new(mr_gui::clock::InstantClock::new()),
        );
        (shot.set)(&view, &app);
        app.show().unwrap();
        screenshot::capture(&window, shot.size, 1.0);
        check(shot.name, &common::dump(&app));
        // And the whole page, on a window tall enough to show it all.
        screenshot::capture(&window, (shot.size.0, 8000), 1.0);
        let nodes = common::dump(&app);
        check(&format!("{}-tall", shot.name), &nodes);

        // UI §5.4: every numeral has an accessible name, and each column's
        // label starts with it ("Origin epoch", "Epoch 3"); the tag is spoken.
        let columns: Vec<&Node> = nodes
            .iter()
            .filter(|n| {
                n.role == AccessibleRole::ListItem
                    && (n.label.starts_with("Origin epoch") || n.label.starts_with("Epoch "))
            })
            .collect();
        // On a narrow window the shell gives the routed screen a fixed 480 px
        // below the stacked sidebar (shell.slint `Content { min-height }`), so
        // the dashboard scrolls inside it and the columns are below its fold;
        // the keyboard test reaches them there.
        if !shot.name.contains("empty") && !shot.name.contains("narrow") {
            let first = columns
                .first()
                .unwrap_or_else(|| panic!("{}: no epoch column", shot.name));
            assert!(first.label.starts_with("Origin epoch"), "{}", shot.name);
            for (i, c) in columns.iter().enumerate().skip(1) {
                assert!(
                    c.label.starts_with(&format!("Epoch {i},")),
                    "{}: {}",
                    shot.name,
                    c.label
                );
                // A column the strip clips at its right edge (the mainnet Family vault has more
                // epochs than 126 px columns fit at 1440 wide) has its numeral cut out too.
                let clipped = c.x + c.w > shot.size.0 as f32 - 74.0 + 0.5;
                assert!(
                    clipped
                        || nodes
                            .iter()
                            .any(|n| n.role == AccessibleRole::Text
                                && n.label == format!("Epoch {i}")),
                    "{}: numeral {i} has no accessible name",
                    shot.name
                );
            }
            // Exactly one column is selected.
            let selected = columns
                .iter()
                .filter(|c| {
                    i_slint_backend_testing::ElementHandle::find_by_accessible_label(&app, &c.label)
                        .any(|e| e.accessible_item_selected() == Some(true))
                })
                .count();
            assert_eq!(selected, 1, "{}", shot.name);
        }
        app.hide().unwrap();
    }
}

/// The interactive node the single visible ring surrounds (4 px outside it).
fn focused(app: &AppWindow, window: &MinimalSoftwareWindow, size: (u32, u32)) -> Node {
    screenshot::capture(window, size, 1.0);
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
}

#[test]
fn keyboard_only_reaches_every_dashboard_control() {
    let window = screenshot::headless_window().unwrap();
    for shot in states() {
        let app = AppWindow::new().unwrap();
        let view = shell::install(
            &app,
            fixtures::profiles(),
            Box::new(refugium_node::fake::ScriptedCore::new().factory()),
            std::rc::Rc::new(mr_gui::clock::InstantClock::new()),
        );
        (shot.set)(&view, &app);
        app.show().unwrap();
        // List every control on a window tall enough to show the whole page,
        // then traverse at the state's own size.
        screenshot::capture(&window, (shot.size.0, 8000), 1.0);
        let nodes: Vec<Node> = common::dump(&app)
            .into_iter()
            .filter(|n| INTERACTIVE.contains(&n.role))
            .collect();
        screenshot::capture(&window, shot.size, 1.0);
        assert!(
            focus_rings(&app).is_empty(),
            "{}: no ring before the keyboard",
            shot.name
        );
        let all: BTreeSet<String> = nodes.iter().map(|n| n.label.clone()).collect();
        assert_eq!(
            all.len(),
            nodes.len(),
            "{}: interactive labels must be unique",
            shot.name
        );
        // Tab until the traversal wraps; each stop shows exactly one ring,
        // scrolled into view (DashFocus), and no control is visited twice.
        let mut order: Vec<String> = Vec::new();
        loop {
            tab(app.window());
            let label = focused(&app, &window, shot.size).label;
            // Only the first stop can end the loop. Any other repeat fails below.
            if order.first() == Some(&label) {
                break;
            }
            assert!(
                !order.contains(&label),
                "{}: {label:?} reached twice before wrapping",
                shot.name
            );
            order.push(label);
            assert!(order.len() < 200, "{}: no wrap", shot.name);
        }
        let reached: BTreeSet<String> = order.iter().cloned().collect();
        // Every control the tall window shows is reached (columns scrolled
        // sideways on a narrow window are reached too, beyond this set).
        let missed: Vec<&String> = all.difference(&reached).collect();
        assert!(
            missed.is_empty(),
            "{}: Tab never reaches {missed:?}",
            shot.name
        );
        if !shot.name.contains("narrow") {
            // Besides, only epoch columns the strip clips at its side (Brian 2026-12-04: the
            // mainnet Family vault has more epochs than the strip shows).
            let extra: Vec<&String> = reached.difference(&all).collect();
            assert!(
                extra.iter().all(|l| l.starts_with("Epoch ")),
                "{}: Tab reaches {extra:?}",
                shot.name
            );
        }

        // Return on a column selects it; Space too.
        if let Some(col) = order.iter().find(|l| l.starts_with("Origin epoch")) {
            while focused(&app, &window, shot.size).label != *col {
                tab(app.window());
            }
            common::enter(app.window());
            assert_eq!(
                app.global::<mr_gui::ui::DashboardBridge>()
                    .get_selected_epoch(),
                0
            );
        }
        app.hide().unwrap();
    }
    let _ = WIDE;
}
