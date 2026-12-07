//! W2 phase B, RULING 2 item (c): the cross-repo row with the REAL `mr-sitting` binary built
//! from mr at the pin (mr a904ac9b1c95737ab5ab9adc6279a759712ae5ec, `Cargo.toml`'s
//! `mr-codec` rev). Practice data (the signet test seeds of mr's SPEC_mr_sitting §9.6), no
//! real funds. Row: `w2_cross_repo_mr_sitting` (ignored: it needs that binary).
//!
//! mr-gui exports the plan of a phone wallet card; the real sitting reads it and answers
//! with a hand-back; mr-gui reads it, Mints with the real `api::create`, and writes the
//! closing file I8; the sitting reads I8, runs the parentage check and writes I9; mr-gui
//! reads I9 (W2-C-05) and spend or watch shows.
//!
//! Run (the binary: `CARGO_TARGET_DIR=/scratch/cache/mr-pin-target cargo build --locked -p
//! mr-sitting` in a checkout of mr at the pin; Linux with `unshare -rn`, as mr's own rows):
//!
//! `MR_SITTING_BIN=/scratch/cache/mr-pin-target/debug/mr-sitting cargo nextest run --locked
//! -p mr-gui --test gui_tests w2_cross_repo_sitting::w2_cross_repo_mr_sitting --run-ignored only`
#![allow(clippy::unwrap_used, clippy::expect_used)]
#![cfg(target_os = "linux")]

#[path = "../../refugium-view/tests/recovery_support/ceremony.rs"]
pub(crate) mod ceremony;

#[test]
#[ignore = "needs the real mr-sitting at mr a904ac9b in MR_SITTING_BIN (see this file's header for the command)"]
fn w2_cross_repo_mr_sitting() {
    ceremony::walk(false, None);
}

#[test]
#[ignore = "requires MR_SITTING_BIN built with physical backup support"]
fn offline_paper_kit_round_trip() {
    ceremony::walk(true, None);
}
