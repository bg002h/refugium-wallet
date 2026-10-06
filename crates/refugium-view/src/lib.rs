//! GUI-free view models for `mr-gui` (plan lane U: "each screen renders lane A's
//! models and holds no rule of its own").
//!
//! This crate has no Slint dependency. The shell's models live here: profiles and
//! networks (UI §4.2), navigation (UI §6), and the crash and start-failure texts
//! (UI §10.3). The [`dashboard`] and [`wizard`] modules are deliberately empty:
//! their models are built by the dashboard (U2) and create-wizard (U3) work, each
//! in its own module, on top of plan A2 and A9 once the mr library API (plan M0)
//! exists. Until then screens are fed from [`fixtures`].

pub mod app;
pub mod dashboard;
pub mod fixtures;
pub mod network;
pub mod node;
pub mod profile;
pub mod route;
pub mod texts;
pub mod wizard;
