//! Refugium's modifier state follows the modifiers the platform reports (UI
//! §5.5 "Modifier keys" [D24-E31]; framework addendum G-1, G-4 and §3, row
//! "§5.5 keyboard operation"). Each winit `ModifiersChanged` report releases,
//! on both sides, every one of Shift, Ctrl, Alt and Super it gives as up,
//! whether or not that key's own release reached Slint (W-38: a Shift release
//! named `Caps_Lock`, which Slint drops). A report never presses a key and
//! never releases one it gives as held. AltGr is not covered.
#![deny(clippy::unwrap_used, clippy::expect_used)]

use slint::platform::Key;
use slint::winit_030::winit::keyboard::ModifiersState;

/// The keys `state` reports up, in the fixed order `Shift`, `ShiftR`,
/// `Control`, `ControlR`, `Alt`, `Meta`, `MetaR`. With `apple`, Slint's
/// Control and Meta are swapped against winit's (macOS: Cmd is Slint's
/// Control). Never `AltGr` or any other key.
pub fn releases_for(_state: ModifiersState, _apple: bool) -> Vec<Key> {
    Vec::new()
}

/// Release each key of `releases_for(state, cfg!(target_os = "macos"))` on
/// `window`, in that order, and dispatch nothing else. In a build with debug
/// assertions it first records `state` (see [`resync_record`]).
pub fn resync(_window: &slint::Window, _state: ModifiersState) {}

/// The states [`resync`] was given on this thread, oldest first
/// (debug builds only, as `test_hooks`).
#[cfg(debug_assertions)]
pub fn resync_record() -> Vec<ModifiersState> {
    Vec::new()
}
