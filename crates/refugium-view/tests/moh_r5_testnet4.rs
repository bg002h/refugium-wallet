//! MOH R5 on a testnet4 session (rw#327 I1): its own test binary, because the session network
//! is bound once per process. Test names are TRACE rows of the rw#327 fold.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use refugium_node::node::Network;
use refugium_view::restore::RestoreModel;
use support::CARD;

#[allow(dead_code)]
mod support;

/// rw#327 I1 (W1g): on a testnet4 session W1g's command names mr-sitting's own spelling,
/// `--network testnet` (mr-sitting refuses `testnet4`, exit 64).
#[test]
fn moh_r5_w1g_testnet4_command_says_testnet() {
    assert!(Network::testnet4().bind_session());
    let mut m = RestoreModel::new();
    assert!(!m.edit_card(CARD));
    let d = m.device_setup().expect("an owner-heir card on testnet4");
    let rows = d.w1g_rows();
    assert_eq!(rows.len(), 2);
    for r in &rows {
        assert!(
            r.command.starts_with(&format!(
                "mr-sitting child --network testnet --letters {}",
                r.letter
            )),
            "{}",
            r.command
        );
    }
}
