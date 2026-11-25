//! Lane U's Done-when, on the headless platform's real layout (addendum G-19,
//! G-20 layer 1): an accessibility-tree dump where every interactive element,
//! icon-only ones included, has a name; and a 44 px minimum target on every
//! interactive element (UI §5.5).
//!
//! G-20's layer 2 (the AccessKit tree read over AT-SPI under Xvfb) is not built
//! in this milestone; see the U1 report.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use crate::common;

use common::{INTERACTIVE, Node};
use mr_gui::screenshot::{self, SHOTS};
use mr_gui::shell;
use mr_gui::ui::{AppWindow, MessageWindow};
use refugium_view::fixtures;
use slint::ComponentHandle;

fn check(name: &str, nodes: &[Node]) {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("a11y-dumps");
    std::fs::create_dir_all(&dir).unwrap();
    let text: String = nodes
        .iter()
        .map(|n| {
            format!(
                "{:?}\t{:?}\tvalue={:?}\tdesc={:?}\t{}x{} at ({}, {})\t{}\n",
                n.role, n.label, n.value, n.description, n.w, n.h, n.x, n.y, n.type_name
            )
        })
        .collect();
    std::fs::write(dir.join(format!("{name}.txt")), &text).unwrap();

    let interactive: Vec<&Node> = nodes
        .iter()
        .filter(|n| INTERACTIVE.contains(&n.role))
        .collect();
    assert!(
        !interactive.is_empty(),
        "{name}: no interactive element at all?\n{text}"
    );
    for n in &interactive {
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
    // Images carry a name too.
    for n in nodes
        .iter()
        .filter(|n| n.role == i_slint_backend_testing::AccessibleRole::Image)
    {
        assert!(!n.label.is_empty(), "{name}: unnamed image");
    }
}

#[test]
fn every_shell_state_names_its_controls_and_meets_44px() {
    let window = screenshot::headless_window().unwrap();
    for shot in SHOTS {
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
        let nodes = common::dump(&app);
        check(shot.name, &nodes);
        if shot.name == "shell-open-from-plates" {
            // A start flow: no profile, so only the way back (R1-I2).
            let back = nodes.iter().find(|n| n.label == "Back to start").unwrap();
            assert_eq!(back.role, i_slint_backend_testing::AccessibleRole::Button);
            assert!(!nodes.iter().any(|n| n.label == "Switch profile"));
        } else if shot.name != "shell-start"
            && shot.name != "shell-start-narrow"
            && !shot.name.starts_with("intro-step-")
        {
            // The icon-only control has its name (UI §5.5).
            let switch = nodes.iter().find(|n| n.label == "Switch profile").unwrap();
            assert_eq!(switch.role, i_slint_backend_testing::AccessibleRole::Button);
        }
        app.hide().unwrap();
    }
    let msg = MessageWindow::new().unwrap();
    msg.set_message("Refugium Wallet stopped unexpectedly.".into());
    msg.show().unwrap();
    screenshot::capture(&window, (560, 260), 1.0);
    check("message", &common::dump(&msg));
}
