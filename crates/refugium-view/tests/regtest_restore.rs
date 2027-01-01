//! Plan lane D23, D23-5, `regtest_restore.rs` (PMD-1): Restore steps 5 and 6
//! on a real Bitcoin Core, on regtest, with the real `api::verify` and
//! `api::export` on `Network::Regtest`. `#[ignore]`d: run by
//! `scripts/regtest.sh <core-bin-dir>`, which sets `RW_BITCOIN_BIN`,
//! `RW_REQUIRE_BITCOIND=1` and `RW_CORE_VERSION`. Each node has its own
//! datadir and free ports (FOLLOWUPS gui-plan-d23-r2 build M-1). The rows
//! whose outcome depends on a race hold the window open with a Core wrapper
//! that acts between the run's calls, with a bounded number of attempts
//! (FOLLOWUPS gui-plan-d23-r1 tests M-8). The harness is in
//! `regtest_support` (shared with D23-6's `regtest_balance.rs`).
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod regtest_support;
mod watch_support;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use refugium_node::core::{Method, Value};
use refugium_node::node::NodeState;
use refugium_node::reply::Reason;
use refugium_view::restore::{Step5State, Step6State};
use regtest_support::*;
// ---- the rows ----------------------------------------------------------------------

#[test]
#[ignore = "needs Bitcoin Core: scripts/regtest.sh"]
fn regtest_restore_fresh_watching() {
    let Some(r) = Regtest::start("fresh") else {
        return;
    };
    let mut s = Session::new(&r);
    s.check();
    s.watch();
    let s6 = s.m.step6(&s.node, Duration::ZERO);
    assert_eq!(s6.state, Step6State::Watching, "{:?}", s6.lines);
    assert_eq!(
        s6.found.as_deref(),
        Some("This Refugium has no transactions so far.")
    );
    assert!(s.methods().contains(&Method::GetDescriptorActivity));
    // Bitcoin Core worked out the first address of each descriptor, and holds no wallet.
    let kept = s.m.kept(&s.node).unwrap();
    let derived = s.methods().into_iter();
    let derived = derived.filter(|m| *m == Method::DeriveAddresses).count();
    assert_eq!(derived, kept.descriptors.len());
    let wallets: Value = serde_json::from_str(&r.cli(&["listwallets"])).unwrap();
    assert_eq!(wallets, serde_json::json!([]));
}

/// Bitcoin Core stops while its blocks are read: no Watching, and after a restart the reading goes on
/// from the last batch that was kept.
#[test]
#[ignore = "needs Bitcoin Core: scripts/regtest.sh"]
fn regtest_nt_restart_during_reading() {
    let Some(r) = Regtest::start("restart") else {
        return;
    };
    r.mine(2_000);
    let mut s = Session::new(&r);
    s.check();
    // Core stops just before the third batch of 100 blocks is asked for.
    let asked = Arc::new(AtomicUsize::new(0));
    let (r1, asked1) = (r.clone(), asked.clone());
    *s.before.lock().unwrap() = Some(Arc::new(move |m| {
        if m == Method::GetDescriptorActivity && asked1.fetch_add(1, Ordering::SeqCst) == 2 {
            r1.stop();
        }
    }));
    s.watch();
    *s.before.lock().unwrap() = None;
    assert_eq!(asked.load(Ordering::SeqCst), 3, "the run ends there");
    let state = s.node.state().clone();
    let NodeState::NotReachable(
        reason @ (Reason::U1 { .. } | Reason::U2 { .. } | Reason::U3 | Reason::U7),
    ) = state
    else {
        panic!("{state:?}, step 6 {:?}", s.state());
    };
    assert_ne!(s.state(), Step6State::Watching, "{reason:?}");
    assert_eq!(
        s.m.step5(&s.node).state,
        Step5State::WaitsForCheck,
        "{reason:?}: cleared"
    );
    assert!(s.m.kept(&s.node).is_none(), "{reason:?}: cleared");
    // Restarted, Retry, Check and "Watch this Refugium": from block 201 on.
    r.launch();
    s.connect();
    s.check();
    s.log.lock().unwrap().clear();
    s.watch();
    assert_eq!(s.state(), Step6State::Watching, "{reason:?}");
    let tip = r.cli(&["getblockcount"]).parse::<u64>().unwrap();
    let heights: Vec<u64> = (s.log.lock().unwrap().iter())
        .filter(|(m, _)| *m == Method::GetBlockHash)
        .filter_map(|(_, p)| p[0].as_u64())
        .collect();
    // 200, the last block read, is asked for again: it is still in the chain.
    assert_eq!(heights[0], 200, "{heights:?}");
    let new = heights[1..].iter().copied().take_while(|h| *h <= tip);
    assert_eq!(
        new.take(1_800).collect::<Vec<_>>(),
        (201..=2_000).collect::<Vec<_>>()
    );
}
