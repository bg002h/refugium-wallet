//! GUI-free view models for `mr-gui` (plan lane U: "each screen renders lane A's
//! models and holds no rule of its own").
//!
//! This crate has no Slint dependency. The shell's models live here: profiles and
//! networks (UI §4.2), navigation (UI §6), and the crash and start-failure texts
//! (UI §10.3). The [`dashboard`] and [`wizard`] modules hold the dashboard (U2) and
//! create-wizard (U3) models, each in its own module. They are shaped after plan
//! A2 and A9. Their sample routes use [`dashboard::fixtures`] (stand-in data).
//! The shipped UI does not enter this stand-in shell.
//!
//! Lane D23 (the round on the built mr API): [`mr_panel`] shows what an mr
//! call printed, and [`field_guard`] is the one input guard every field of
//! the round uses; [`create`] and [`restore`] are the round's Create and
//! Restore, [`balance`] the round's Balance and Receive, and [`send`] its
//! Send.

pub mod action;
pub mod app;
pub mod balance;
pub mod create;
pub mod dashboard;
pub mod epoch;
pub mod field_guard;
pub mod fixtures;
pub mod kits;
#[allow(dead_code)]
pub mod local;
pub mod mr_panel;
pub mod network;
pub mod node;
pub mod profile;
pub mod restore;
pub use refugium_bridge::route;
pub mod saveload;
pub mod send;
pub mod texts;
pub mod variants;
pub mod wallet;
pub mod wizard;
