//! UI D24-E31 build impact item 1: `mr_gui::modifiers::releases_for`, the
//! keys a modifier report gives as up (§5.5 "Modifier keys").
#![allow(clippy::unwrap_used, clippy::expect_used)]

use mr_gui::modifiers::releases_for;
use slint::platform::Key;
use slint::winit_030::winit::keyboard::ModifiersState;

#[test]
fn modifiers_releases_for_each_state() {
    use Key::{Alt, Control, ControlR, Meta, MetaR, Shift, ShiftR};
    let (s, c, a, u) = (
        ModifiersState::SHIFT,
        ModifiersState::CONTROL,
        ModifiersState::ALT,
        ModifiersState::SUPER,
    );
    let e = ModifiersState::empty();
    let all = vec![Shift, ShiftR, Control, ControlR, Alt, Meta, MetaR];
    let cases: [(ModifiersState, bool, Vec<Key>); 10] = [
        (e, false, all.clone()),
        (s, false, vec![Control, ControlR, Alt, Meta, MetaR]),
        (c, false, vec![Shift, ShiftR, Alt, Meta, MetaR]),
        (
            a,
            false,
            vec![Shift, ShiftR, Control, ControlR, Meta, MetaR],
        ),
        (u, false, vec![Shift, ShiftR, Control, ControlR, Alt]),
        (s | c | a | u, false, vec![]),
        (e, true, all.clone()),
        (c, true, vec![Shift, ShiftR, Control, ControlR, Alt]),
        (u, true, vec![Shift, ShiftR, Alt, Meta, MetaR]),
        (s | c | a | u, true, vec![]),
    ];
    for (state, apple, want) in cases {
        assert_eq!(
            releases_for(state, apple),
            want,
            "releases_for({state:?}, {apple})"
        );
    }
}
