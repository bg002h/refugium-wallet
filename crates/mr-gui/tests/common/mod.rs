//! Shared helpers for mr-gui's integration tests.
#![allow(dead_code, clippy::unwrap_used, clippy::expect_used)]

use i_slint_backend_testing::{AccessibleRole, ElementHandle};

use slint::platform::{Key, WindowEvent};

/// Roles a user operates; each needs a name, a focus ring and 44 px (UI §5.5).
pub const INTERACTIVE: &[AccessibleRole] = &[
    AccessibleRole::Button,
    AccessibleRole::Checkbox,
    AccessibleRole::Combobox,
    AccessibleRole::Slider,
    AccessibleRole::Spinbox,
    AccessibleRole::Tab,
    AccessibleRole::TextInput,
    AccessibleRole::Switch,
    AccessibleRole::ListItem,
    AccessibleRole::RadioButton,
];

/// One accessible node as the dump records it.
#[derive(Debug, Clone)]
pub struct Node {
    pub role: AccessibleRole,
    pub label: String,
    pub value: String,
    pub description: String,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub type_name: String,
}

/// Every visible element with an accessible role other than `none`.
pub fn dump(root: &impl i_slint_backend_testing::ElementRoot) -> Vec<Node> {
    let root = root.root_element();
    let mut out = Vec::new();
    root.visit_descendants(|e| {
        if let Some(role) = e.accessible_role()
            && role != AccessibleRole::None
        {
            let size = e.size();
            let pos = e.absolute_position();
            out.push(Node {
                role,
                label: e.accessible_label().unwrap_or_default().to_string(),
                value: e.accessible_value().unwrap_or_default().to_string(),
                description: e.accessible_description().unwrap_or_default().to_string(),
                x: pos.x,
                y: pos.y,
                w: size.width,
                h: size.height,
                type_name: e.type_name().unwrap_or_default().to_string(),
            });
        }
        std::ops::ControlFlow::<()>::Continue(())
    });
    out
}

/// The visible focus rings, as (x, y, w, h).
pub fn focus_rings(root: &impl i_slint_backend_testing::ElementRoot) -> Vec<(f32, f32, f32, f32)> {
    let root = root.root_element();
    let mut out = Vec::new();
    root.visit_descendants(|e| {
        if e.type_name().as_deref() == Some("FocusRing") {
            let p = e.absolute_position();
            let s = e.size();
            out.push((p.x, p.y, s.width, s.height));
        }
        std::ops::ControlFlow::<()>::Continue(())
    });
    out
}

/// Press and release a key on a window.
pub fn press(window: &slint::Window, key: impl Into<slint::SharedString>) {
    let text = key.into();
    window.dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
    window.dispatch_event(WindowEvent::KeyReleased { text });
}

pub fn tab(window: &slint::Window) {
    press(window, Key::Tab);
}

pub fn enter(window: &slint::Window) {
    press(window, Key::Return);
}

/// The first element with this accessible label.
pub fn by_label(root: &impl i_slint_backend_testing::ElementRoot, label: &str) -> ElementHandle {
    ElementHandle::find_by_accessible_label(root, label)
        .next()
        .unwrap_or_else(|| panic!("no element labelled {label:?}"))
}

pub fn has_label(root: &impl i_slint_backend_testing::ElementRoot, label: &str) -> bool {
    ElementHandle::find_by_accessible_label(root, label)
        .next()
        .is_some()
}

/// Whether `line` is shown: an element labelled with it, or a line of a
/// selectable text (a panel "What mr printed" or Send's Review is one
/// selectable text holding every line, walk1 I-1).
pub fn shows_line(root: &impl i_slint_backend_testing::ElementRoot, line: &str) -> bool {
    if has_label(root, line) {
        return true;
    }
    let mut found = false;
    root.root_element().visit_descendants(|e| {
        if e.accessible_read_only() == Some(true)
            && e.accessible_label()
                .is_some_and(|l| l.split('\n').any(|x| x == line))
        {
            found = true;
            return std::ops::ControlFlow::Break(());
        }
        std::ops::ControlFlow::<()>::Continue(())
    });
    found
}
