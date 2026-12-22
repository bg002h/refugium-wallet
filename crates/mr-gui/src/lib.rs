//! `mr-gui`: the Refugium Wallet desktop app (plan U1 shell).
//!
//! The crate root holds module declarations only. Every hand-written module
//! starts with `#![deny(clippy::unwrap_used, clippy::expect_used)]` (addendum
//! G-5a); `ui` (the generated Slint module) is the one exception, and
//! `scripts/check-unwrap-deny.sh` checks both facts.

pub mod app_settings;
pub mod args;
pub mod balance_round;
pub mod child;
pub mod clipboard;
pub mod clock;
pub mod create_round;
pub mod dashboard;
mod designs;
pub mod diagnostics;
pub mod grid_round;
pub mod help;
mod kit_readback;
pub mod kits_round;
pub mod launcher;
pub mod libcheck;
pub mod message_child;
pub mod modifiers;
pub mod node_screen;
pub mod picker;
pub mod protocol;
pub mod restore_round;
pub mod round_fields;
pub mod round_timers;
pub mod save_load;
pub mod screenshot;
pub mod shell;
pub mod sitting_spawn;
pub mod test_hooks;
pub mod ui;
pub mod wizard;
pub mod worker;
pub mod zero_free;
