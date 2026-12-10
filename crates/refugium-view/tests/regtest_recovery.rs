//! Practice-only cross-process recovery. Run through scripts/recovery-drill.sh.
#![cfg(target_os = "linux")]
#![allow(clippy::unwrap_used, clippy::expect_used)]
#[path = "recovery_support/ceremony.rs"]
mod ceremony;
use ceremony::drill::Layout;

#[test]
#[ignore = "scripts/recovery-drill.sh (the pty approval driver starts it)"]
fn issue_independent_kit() {
    ceremony::issue(Some(Layout::Independent));
}

#[test]
#[ignore = "scripts/recovery-drill.sh (the pty approval driver starts it)"]
fn issue_root_kit() {
    ceremony::issue(Some(Layout::Root));
}

#[path = "recovery_support/gui.rs"]
mod gui;
#[path = "recovery_support/holders.rs"]
mod holders;
#[path = "recovery_support/recover.rs"]
mod recover;
mod regtest_support;
mod watch_support;

#[test]
#[ignore = "scripts/recovery-drill.sh"]
fn recover_independent_kit() {
    recover::run(false);
}

#[test]
#[ignore = "scripts/recovery-drill.sh"]
fn recover_root_kit() {
    recover::run(true);
}
