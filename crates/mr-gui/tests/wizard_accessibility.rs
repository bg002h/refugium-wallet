//! Lane U's Done-when for the create wizard, on the headless platform's real
//! layout (addendum G-19, G-20 layer 1): every interactive element named, icon
//! controls included, and at least 44 px (UI §5.5), in every wizard state the
//! screenshot harness renders.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use crate::common;

use common::INTERACTIVE;
use i_slint_backend_testing::AccessibleRole;
use mr_gui::screenshot;
use mr_gui::ui::AppWindow;
use mr_gui::{shell, wizard};
use refugium_view::fixtures;
use slint::ComponentHandle;

#[test]
fn every_wizard_state_names_its_controls_and_meets_44px() {
    let window = screenshot::headless_window().unwrap();
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("a11y-dumps");
    std::fs::create_dir_all(&dir).unwrap();
    let mut failures = Vec::new();
    for shot in wizard::SHOTS {
        let app = AppWindow::new().unwrap();
        let view = shell::install(
            &app,
            fixtures::profiles(),
            Box::new(refugium_node::fake::ScriptedCore::new().factory()),
            std::rc::Rc::new(mr_gui::clock::InstantClock::new()),
        );
        (shot.set)(&view, &app);
        app.show().unwrap();
        // Tall enough that the testing API sees every control (it skips
        // elements a Flickable clips away); the width is the shot's.
        screenshot::capture(&window, (shot.size.0, 4000), 1.0);
        let nodes = common::dump(&app);
        let text: String = nodes
            .iter()
            .map(|n| {
                format!(
                    "{:?}\t{:?}\tdesc={:?}\t{}x{}\t{}\n",
                    n.role, n.label, n.description, n.w, n.h, n.type_name
                )
            })
            .collect();
        std::fs::write(dir.join(format!("{}.txt", shot.name)), &text).unwrap();
        let interactive: Vec<_> = nodes
            .iter()
            .filter(|n| INTERACTIVE.contains(&n.role))
            .collect();
        if interactive.is_empty() {
            failures.push(format!("{}: nothing interactive", shot.name));
        }
        for n in interactive {
            if n.label.trim().is_empty() {
                failures.push(format!(
                    "{}: unnamed {:?} ({})",
                    shot.name, n.role, n.type_name
                ));
            }
            if n.w < 44.0 || n.h < 44.0 {
                failures.push(format!(
                    "{}: {:?} {:?} is {}x{}",
                    shot.name, n.role, n.label, n.w, n.h
                ));
            }
        }
        // No stock text input anywhere in the wizard (UI §10.1: secrets never
        // in a stock input; Manual's template is shown read-only for now).
        if nodes.iter().any(|n| n.role == AccessibleRole::TextInput) {
            failures.push(format!("{}: a text input", shot.name));
        }
        // The disabled primary action carries its reason (UI §8.1).
        for n in nodes.iter().filter(|n| n.role == AccessibleRole::Button) {
            if n.label == "Continue" && !n.description.is_empty() {
                assert!(text.contains(&format!("Continue is disabled: {}", n.description)));
            }
        }
        app.hide().unwrap();
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
