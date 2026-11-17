//! walk1 M-3: a disabled button (or tab) must report disabled over AT-SPI,
//! not "enabled" and "sensitive" (UI §5.5: real buttons a screen reader can
//! read). Slint 1.18.1 marks a control whose `accessible-enabled` is false as
//! disabled in its AccessKit tree (i-slint-backend-winit 1.18.1
//! `accesskit.rs`, `build_node_without_children`: `node.set_disabled()`), and
//! the testing backend's half of the chain is the `round_screens` row
//! `walk1_m3_disabled_buttons_accessible_state`. This file checks the other
//! half: the AT-SPI states accesskit_atspi_common gives such a node. 0.19.1
//! from crates.io gave every node without a read-only state (a button, a tab)
//! "enabled" and "sensitive" even when disabled; the workspace patches it
//! (root `Cargo.toml`, `[patch.crates-io]`).
#![cfg(target_os = "linux")]
#![allow(clippy::unwrap_used, clippy::expect_used)]

use accesskit::{ActionHandler, ActionRequest, Node, NodeId, Role, Tree, TreeId, TreeUpdate};
use accesskit_atspi_common::{
    Adapter, AdapterCallback, AppContext, Event, InterfaceSet, State, StateSet, WindowBounds,
};

struct NoCallback;

impl AdapterCallback for NoCallback {
    fn register_interfaces(&self, _: &Adapter, _: accesskit_atspi_common::NodeId, _: InterfaceSet) {
    }
    fn unregister_interfaces(
        &self,
        _: &Adapter,
        _: accesskit_atspi_common::NodeId,
        _: InterfaceSet,
    ) {
    }
    fn emit_event(&self, _: &Adapter, _: Event) {}
}

struct NoAction;

impl ActionHandler for NoAction {
    fn do_action(&mut self, _: ActionRequest) {}
}

/// The AT-SPI states of each child of a window, in order, as the adapter
/// reports them for these AccessKit nodes.
fn states(children: Vec<Node>) -> Vec<StateSet> {
    let mut window = Node::new(Role::Window);
    window.set_label("Refugium Wallet");
    let ids: Vec<NodeId> = (0..children.len() as u64).map(|i| NodeId(i + 2)).collect();
    window.set_children(ids.clone());
    let mut nodes = vec![(NodeId(1), window)];
    nodes.extend(ids.iter().copied().zip(children));
    let update = TreeUpdate {
        nodes,
        tree: Some(Tree::new(NodeId(1))),
        tree_id: TreeId::ROOT,
        focus: NodeId(1),
    };
    let app = AppContext::new(Some("mr-gui".to_owned()));
    let adapter = Adapter::new(
        &app,
        NoCallback,
        update,
        true,
        WindowBounds::default(),
        NoAction,
    );
    let root = adapter.platform_node(adapter.root_id());
    (0..ids.len())
        .map(|i| {
            let id = root.child_at_index(i).unwrap().unwrap();
            adapter.platform_node(id).state()
        })
        .collect()
}

fn control(role: Role, label: &str, disabled: bool) -> Node {
    let mut n = Node::new(role);
    n.set_label(label);
    if disabled {
        n.set_disabled();
    }
    n
}

#[test]
fn walk1_m3_atspi_disabled_button_state() {
    // The walk's three buttons ("Mint" while a Restore run waits, "Print…",
    // "Watch this Refugium" before a Check), a disabled page tab (Create step
    // 1's Guided while a Mint runs), and each enabled.
    let cases = [
        (Role::Button, "Mint"),
        (Role::Button, "Print…"),
        (Role::Button, "Watch this Refugium"),
        (Role::Tab, "Guided"),
    ];
    let mut nodes = Vec::new();
    for (role, label) in cases {
        nodes.push(control(role, label, true));
        nodes.push(control(role, label, false));
    }
    let got = states(nodes);
    let mut failures = Vec::new();
    for (i, (role, label)) in cases.iter().enumerate() {
        let (off, on) = (&got[2 * i], &got[2 * i + 1]);
        if off.contains(State::Enabled) || off.contains(State::Sensitive) {
            failures.push(format!(
                "disabled {role:?} {label:?} reports enabled/sensitive: {off:?}"
            ));
        }
        if !(on.contains(State::Enabled) && on.contains(State::Sensitive)) {
            failures.push(format!(
                "enabled {role:?} {label:?} does not report enabled and sensitive: {on:?}"
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "AT-SPI states (UI §5.5):\n{}",
        failures.join("\n")
    );
}
