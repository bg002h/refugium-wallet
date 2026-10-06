//! Create-wizard wiring (plan U3, UI §8). OWNED BY THE CREATE-WIZARD WORK,
//! together with `ui/wizard/` and refugium-view's `wizard` module.
//!
//! `install` runs once when the shell starts; `refresh` runs after every shell
//! state change. Fill `WizardBridge` from A9's model here; put no rule here
//! (plan lane U). Blocking work (key derivation, signer I/O) goes through
//! [`crate::worker::spawn_blocking`] (addendum G-6).
#![deny(clippy::unwrap_used, clippy::expect_used)]

use refugium_view::app::AppView;

use crate::shell::SharedView;
use crate::ui::AppWindow;

/// Wire the wizard's callbacks.
pub fn install(_app: &AppWindow, _view: &SharedView) {}

/// Push the wizard's model after a shell state change.
pub fn refresh(_app: &AppWindow, _view: &AppView) {}
