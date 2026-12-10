//! W2 phase B, RULING 2 item (c): the cross-repo row with the REAL `mr-sitting` binary built
//! from mr at the pin (`ci/regtest/recovery-helper.rev`). Practice data, no real funds.
//! Row: `w2_cross_repo_mr_sitting` (ignored: it needs that binary, the finalizer beside it, a
//! private runtime and the pty approval driver).
//!
//! The model approves the example plan (multisig Alice+Bob, primary heir Carol, phone wallet,
//! every seed drawn), starts the helper through terminal.py's pty mode with the launcher's argv,
//! imports the delivered result by itself, and checks the receipt, the delivered closing pair,
//! the inventory and the secret canary. `scripts/offline-sitting-journey.py` types the helper's
//! screens.
//!
//! Run: `scripts/offline-sitting-journey.py <dir holding mr-sitting and mr-finalize-sitting>
//! issue --layout example` inside a private `XDG_RUNTIME_DIR` (an empty directory).
#![allow(clippy::unwrap_used, clippy::expect_used)]
#![cfg(target_os = "linux")]

#[path = "../../refugium-view/tests/recovery_support/ceremony.rs"]
pub(crate) mod ceremony;

#[test]
#[ignore = "started by scripts/offline-sitting-journey.py issue --layout example"]
fn w2_cross_repo_mr_sitting() {
    ceremony::issue(None);
}

/// The launcher script copied into the issue case is the production one.
#[test]
fn ceremony_script_is_the_launcher_script() {
    assert_eq!(ceremony::LAUNCH_SCRIPT, mr_gui::sitting_spawn::SCRIPT);
}
