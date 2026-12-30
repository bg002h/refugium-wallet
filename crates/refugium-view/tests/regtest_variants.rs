//! S-8 variants move-in on a real Bitcoin Core regtest node (design/SPEC_variants_move_in.md
//! VM-15 `vm_regtest_move_in`, plan group H): the move-in's saved PSBT spends only the variant's
//! outputs, pays one output to wallet (k, e)'s own receive chain, and its amount is the inputs'
//! sum less the fee. `#[ignore]`d: run by `scripts/regtest.sh <core-bin-dir>` (Core 31.1).
//!
//! The row's card is the regtest session's card of `regtest_send.rs`: its export lists wallet
//! (0, 0) and variant (0, 0, 1) (epoch 0 only), so the row moves variant (0, 0, 1) into wallet
//! (0, 0).
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod regtest_support;
mod watch_support;

use std::collections::BTreeSet;
use std::path::Path;
use std::time::{Duration, Instant};

use base64::Engine;
use mr_codec::api::Network as MrNetwork;
use refugium_node::node::SystemClock;
use refugium_view::action::{ActionKind, ActionModel};
use refugium_view::balance::{BalanceModel, ClockTime, RealAddressApi};
use refugium_view::create::SaveResult;
use refugium_view::variants::VariantNotices;
use regtest_support::*;
use serde_json::Value;
use watch_support::N;

const AT: ClockTime = ClockTime {
    hour: 14,
    minute: 5,
};

fn balance_read(s: &mut Session, b: &mut BalanceModel) {
    let call = b.begin_read(&s.m, &mut s.node).unwrap();
    let mut core = s.core(call.values());
    let done = refugium_view::balance::run_read(call, core.as_mut(), &SystemClock, &RealAddressApi);
    b.finish_read(&mut s.node, done, AT);
}

fn funder(r: &Regtest) -> String {
    r.cli(&["createwallet", "funder"]);
    let a = r.cli(&["-rpcwallet=funder", "getnewaddress"]);
    r.cli(&["generatetoaddress", "101", &a]);
    a
}

/// Wallet N's outputs with 1 confirmation or more, once it lists `n`.
fn confirmed(r: &Regtest, n: usize) -> Vec<Value> {
    let until = Instant::now() + Duration::from_secs(60);
    loop {
        let v: Value =
            serde_json::from_str(&r.cli(&[&format!("-rpcwallet={N}"), "listunspent", "1"]))
                .unwrap();
        let list = v.as_array().unwrap().clone();
        if list.len() >= n {
            return list;
        }
        assert!(Instant::now() < until, "wallet N did not see {n} outputs");
        std::thread::sleep(Duration::from_millis(100));
    }
}

/// mr's address of the kept export's descriptor `i` at `index`, on regtest.
fn mr_addr(s: &Session, i: usize, index: u64) -> String {
    let kept = s.m.kept(&s.node).unwrap();
    mr_codec::export::addresses(
        &kept.descriptors[i].descriptor,
        [index, index],
        MrNetwork::Regtest,
    )
    .unwrap()[0]
        .clone()
}

/// `vm_regtest_move_in`.
#[test]
#[ignore = "needs Bitcoin Core: scripts/regtest.sh"]
fn vm_regtest_move_in() {
    let Some(r) = Regtest::start("vm-move-in") else {
        return;
    };
    let mut s = first_session(&r);
    let fa = funder(&r);
    // Descriptor 0 is wallet (0, 0)'s receive chain, 1 its change chain, 2 variant (0, 0, 1).
    let kept = s.m.kept(&s.node).unwrap();
    assert!(kept.descriptors[2].label.starts_with("member (0, 1) "));
    let variant_addr = mr_addr(&s, 2, 0);
    r.cli(&[
        "-rpcwallet=funder",
        "sendtoaddress",
        &variant_addr,
        "0.02000000",
    ]);
    r.cli(&["generatetoaddress", "1", &fa]);
    let all = confirmed(&r, 1);
    assert_eq!(all.len(), 1);
    let mut b = BalanceModel::new();
    balance_read(&mut s, &mut b);
    // The wallet screen names the variant: one notice, with its button on.
    let ns: VariantNotices = b
        .variant_notices(&s.m, &s.node, 0, 0, "Test refuge")
        .expect("a read with amounts");
    assert_eq!(ns.notices.len(), 1);
    assert!(ns.notices[0].button.enabled, "{:?}", ns.notices[0].button);
    let mut a = ActionModel::new();
    a.open(ActionKind::MoveIn { slot: 1 }, 0, 0);
    assert!(!a.edit_fee("2"));
    // Whatever block step 1 asks for, the holder gives.
    let v = a.view(&b, &s.m, &s.node).expect("step 1");
    if let Some(block) = &v.block {
        if block.sentence.is_some() {
            a.edit_sentence("I know my heir can spend this immediately");
        }
        if block.tick.is_some() {
            a.set_tick(true);
        }
    }
    let call = a.begin_continue(&b, &s.m, &mut s.node).unwrap_or_else(|g| {
        panic!(
            "Continue is off: {g:?} {:?}",
            a.view(&b, &s.m, &s.node).map(|v| v.lead)
        )
    });
    let mut core = s.core(call.values());
    let done = std::thread::scope(|t| {
        std::thread::Builder::new()
            .stack_size(mr_codec::par::STACK_BYTES)
            .spawn_scoped(t, || {
                refugium_view::action::run_continue(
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
    a.finish_continue(&mut b, &s.m, &mut s.node, done);
    let v = a.view(&b, &s.m, &s.node).expect("view");
    assert!(a.at_step2(), "{:?} {:?}", v.result, v.changed);
    let review = v.step2.expect("step 2");
    let fee = review
        .lines
        .iter()
        .find(|l| l.starts_with("Fee: "))
        .expect("fee");
    let (_, rate) = fee
        .strip_suffix(" sat/vB)")
        .and_then(|s| s.split_once(" sBTC ("))
        .expect("paid rate");
    let (whole, frac) = rate.split_once('.').expect("decimal rate");
    assert_eq!(frac.len(), 3, "{fee}");
    assert!(
        frac.bytes().all(|b| b.is_ascii_digit()) && whole.parse::<u64>().unwrap() >= 2,
        "{fee}"
    );
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("refugium-view")
        .join(format!("move-in-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("unsigned.psbt");
    assert_eq!(a.save(&path, false), SaveResult::Saved);
    let bytes = std::fs::read(&path).unwrap();
    let b64 = base64::engine::general_purpose::STANDARD.encode(bytes);
    let d: Value = serde_json::from_str(&r.cli(&["decodepsbt", &b64])).unwrap();
    let ins: BTreeSet<(String, u64)> = d["tx"]["vin"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| {
            (
                i["txid"].as_str().unwrap().to_owned(),
                i["vout"].as_u64().unwrap(),
            )
        })
        .collect();
    let want: BTreeSet<(String, u64)> = all
        .iter()
        .map(|o| {
            (
                o["txid"].as_str().unwrap().to_owned(),
                o["vout"].as_u64().unwrap(),
            )
        })
        .collect();
    assert_eq!(ins, want, "the variant's outputs are the only inputs");
    let outs = d["tx"]["vout"].as_array().unwrap();
    assert_eq!(outs.len(), 1, "one output");
    let to = outs[0]["scriptPubKey"]["address"].as_str().unwrap();
    let info: Value =
        serde_json::from_str(&r.cli(&[&format!("-rpcwallet={N}"), "getaddressinfo", to])).unwrap();
    assert_eq!(
        info["parent_desc"].as_str().unwrap(),
        kept.descriptors[0].descriptor,
        "the output pays wallet (0, 0)'s receive chain"
    );
    let value = outs[0]["value"].as_f64().unwrap();
    let fee = d["fee"].as_f64().unwrap();
    assert!(
        ((value + fee) - 0.02).abs() < 1e-9,
        "amount {value} + fee {fee} is the inputs' sum"
    );
}
