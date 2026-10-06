//! Dashboard wiring (plan U2, UI §7). OWNED BY THE DASHBOARD WORK, together with
//! `ui/dashboard/` and refugium-view's `dashboard` module.
//!
//! `install` runs once when the shell starts; `refresh` runs after every shell
//! state change (profile switch, navigation). Fill `DashboardBridge` from the
//! dashboard's view model here; put no rule here (plan lane U).
#![deny(clippy::unwrap_used, clippy::expect_used)]

use refugium_view::app::AppView;
use slint::ComponentHandle;

use crate::shell::SharedView;
use crate::ui::{AppWindow, DashboardBridge};

/// Wire the dashboard's callbacks.
pub fn install(_app: &AppWindow, _view: &SharedView) {}

/// Push the dashboard's model after a shell state change.
pub fn refresh(app: &AppWindow, view: &AppView) {
    let unit = view.active_profile().map_or("BTC", |p| p.network().unit());
    app.global::<DashboardBridge>().set_unit(unit.into());
}
