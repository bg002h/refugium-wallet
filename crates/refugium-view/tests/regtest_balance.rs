//! Plan lane D23, D23-6, `regtest_balance.rs` (PMD-1): Balance and Receive
//! (UI spec §12.2) on a real Bitcoin Core, on regtest, with the real
//! `api::address` on `Network::Regtest`. `#[ignore]`d: run by
//! `scripts/regtest.sh <core-bin-dir>` (Core 31.1). Each node has its own
//! datadir and free ports; a wallet of the test's own ("funder") pays the
//! watch wallet's addresses.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod regtest_support;
mod watch_support;

use std::time::{Duration, Instant};

use mr_codec::api::Network as MrNetwork;
use refugium_node::node::SystemClock;
use refugium_view::balance::{BalanceModel, ClockTime, RealAddressApi, ReceiveState};
use regtest_support::*;
use watch_support::N;

const AT: ClockTime = ClockTime {
    hour: 14,
    minute: 5,
};

/// Opening Balance, or its Refresh.
fn balance_read(s: &mut Session, b: &mut BalanceModel) {
    let call = b.begin_read(&s.m, &mut s.node).unwrap();
    let mut core = s.core(call.values());
    let done = refugium_view::balance::run_read(call, core.as_mut(), &SystemClock, &RealAddressApi);
    b.finish_read(&mut s.node, done, AT);
}

/// Opening Receive, or its Refresh, on a `STACK_BYTES` thread.
fn receive_read(s: &mut Session, b: &mut BalanceModel) {
    let call = b.begin_receive(&s.m, &mut s.node).unwrap();
    let mut core = s.core(call.values());
    let done = std::thread::scope(|t| {
        std::thread::Builder::new()
            .stack_size(mr_codec::par::STACK_BYTES)
            .spawn_scoped(t, || {
                refugium_view::balance::run_receive(
                    call,
                    core.as_mut(),
                    &SystemClock,
                    &RealAddressApi,
                )
            })
            .unwrap()
            .join()
            .unwrap()
    });
    b.finish_receive(&s.m, &mut s.node, done);
}

/// A wallet of the test's own with 101 blocks mined to it; its address.
fn funder(r: &Regtest) -> String {
    r.cli(&["createwallet", "funder"]);
    let a = r.cli(&["-rpcwallet=funder", "getnewaddress"]);
    r.cli(&["generatetoaddress", "101", &a]);
    a
}

fn pay(r: &Regtest, to: &str, amount: &str) {
    r.cli(&["-rpcwallet=funder", "sendtoaddress", to, amount]);
}

/// Wait (bounded) until wallet N lists `n` unspent outputs, any confirmations.
fn wait_unspent(r: &Regtest, n: usize) {
    let until = Instant::now() + Duration::from_secs(60);
    loop {
        let v: serde_json::Value =
            serde_json::from_str(&r.cli(&[&format!("-rpcwallet={N}"), "listunspent", "0"]))
                .unwrap();
        if v.as_array().unwrap().len() >= n {
            return;
        }
        assert!(Instant::now() < until, "wallet N did not see {n} outputs");
        std::thread::sleep(Duration::from_millis(100));
    }
}

#[test]
#[ignore = "needs Bitcoin Core: scripts/regtest.sh"]
fn regtest_receive_pay_next_index() {
    let Some(r) = Regtest::start("receive") else {
        return;
    };
    let mut s = first_session(&r);
    let mut b = BalanceModel::new();
    balance_read(&mut s, &mut b);
    assert!(
        b.balance(&s.m, &s.node, Duration::ZERO).sums.is_some(),
        "{:?}",
        b.balance(&s.m, &s.node, Duration::ZERO).lines
    );
    receive_read(&mut s, &mut b);
    let v = b.receive(&s.m, &s.node, Duration::ZERO);
    assert_eq!(
        v.state,
        ReceiveState::AddressReady,
        "mr's and Core's equal: {:?}",
        v.lines
    );
    assert_eq!(v.index, Some(0));
    let a0 = v.address.clone().unwrap();
    assert!(a0.starts_with("bcrt1"), "{a0}");

    // A Refresh before Core sees a payment: the same address.
    receive_read(&mut s, &mut b);
    let v = b.receive(&s.m, &s.node, Duration::ZERO);
    assert_eq!(
        v.address.as_deref(),
        Some(a0.as_str()),
        "before the payment"
    );

    // Pay it; once Core sees the payment, Refresh gives the next index.
    funder(&r);
    pay(&r, &a0, "0.00100000");
    wait_unspent(&r, 1);
    receive_read(&mut s, &mut b);
    let v = b.receive(&s.m, &s.node, Duration::ZERO);
    assert_eq!(v.state, ReceiveState::AddressReady, "{:?}", v.lines);
    assert_eq!(v.index, Some(1), "the next index after the payment");
    let a1 = v.address.clone().unwrap();
    assert_ne!(a1, a0);
    let kept = s.m.kept(&s.node).unwrap();
    let mr1 =
        mr_codec::export::addresses(&kept.descriptors[0].descriptor, [1, 1], MrNetwork::Regtest)
            .unwrap();
    assert_eq!(mr1, [a1], "mr's and Core's addresses equal");
}

#[test]
#[ignore = "needs Bitcoin Core: scripts/regtest.sh"]
fn regtest_balance_split() {
    let Some(r) = Regtest::start("split") else {
        return;
    };
    let mut s = first_session(&r);
    let kept = s.m.kept(&s.node).unwrap();
    let addr = |i: usize| {
        mr_codec::export::addresses(&kept.descriptors[i].descriptor, [0, 0], MrNetwork::Regtest)
            .unwrap()[0]
            .clone()
    };
    // Balance opened before any payment: every amount 0.
    let mut b = BalanceModel::new();
    balance_read(&mut s, &mut b);
    let v = b.balance(&s.m, &s.node, Duration::ZERO);
    let sums = v.sums.unwrap_or_else(|| panic!("{:?}", v.lines));
    assert_eq!((sums.confirmed, sums.unconfirmed), (0, 0));
    assert!(sums.members.is_empty());

    let fa = funder(&r);
    // One confirmed payment to member (0, 0), one unconfirmed to member (0, 1).
    pay(&r, &addr(0), "0.00100000");
    r.cli(&["generatetoaddress", "1", &fa]);
    pay(&r, &addr(2), "0.00200000");
    wait_unspent(&r, 2);

    // Refresh.
    balance_read(&mut s, &mut b);
    let v = b.balance(&s.m, &s.node, Duration::ZERO);
    let sums = v.sums.unwrap_or_else(|| panic!("{:?}", v.lines));
    assert_eq!(sums.confirmed, 100_000, "Confirmed");
    assert_eq!(sums.unconfirmed, 200_000, "Unconfirmed");
    let rows: Vec<(String, u64, u64)> = sums
        .members
        .iter()
        .map(|m| (m.label.clone(), m.confirmed, m.unconfirmed))
        .collect();
    assert_eq!(
        rows,
        vec![
            (kept.descriptors[0].label.clone(), 100_000, 0),
            (kept.descriptors[2].label.clone(), 0, 200_000),
        ],
        "each under its member"
    );
    assert_eq!(sums.core_line, None, "getbalances agrees");
}
