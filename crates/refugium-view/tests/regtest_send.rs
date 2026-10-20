//! Plan lane D23, D23-7, `regtest_send.rs` (PMD-1): Send (UI spec §12.3) on
//! a real Bitcoin Core, on regtest, with the real `api::address` on
//! `Network::Regtest` for the change step. `#[ignore]`d: run by
//! `scripts/regtest.sh <core-bin-dir>` (Core 31.1). Each node has its own
//! datadir and free ports; a wallet of the test's own ("funder") pays the
//! watch wallet's addresses.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod regtest_support;
mod watch_support;

use std::collections::BTreeSet;
use std::path::Path;
use std::time::{Duration, Instant};

use base64::Engine;
use mr_codec::api::Network as MrNetwork;
use refugium_node::core::{Core, Failure, Method};
use refugium_node::job::JobKind;
use refugium_node::node::SystemClock;
use refugium_view::balance::{BalanceModel, ClockTime, RealAddressApi};
use refugium_view::create::SaveResult;
use refugium_view::send::{self, SendModel};
use regtest_support::*;
use serde_json::{Map, Value, json};
use watch_support::N;

const AT: ClockTime = ClockTime {
    hour: 14,
    minute: 5,
};

fn balance_read(s: &mut Session, b: &mut BalanceModel) {
    let call = b.begin_read(&s.m, &mut s.node).unwrap();
    let mut core = s.core(call.values());
    let done = refugium_view::balance::run_read(call, core.as_mut(), &SystemClock);
    b.finish_read(&mut s.node, done, AT);
}

/// "Build PSBT", on a `STACK_BYTES` thread.
fn build(s: &mut Session, send: &mut SendModel, b: &BalanceModel) {
    let call = send.begin_build(b, &s.m, &mut s.node).unwrap();
    let mut core = s.core(call.values());
    let done = std::thread::scope(|t| {
        std::thread::Builder::new()
            .stack_size(mr_codec::par::STACK_BYTES)
            .spawn_scoped(t, || {
                send::run_build(call, core.as_mut(), &SystemClock, &RealAddressApi)
            })
            .unwrap()
            .join()
            .unwrap()
    });
    send.finish_build(&mut s.node, done);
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

fn save_dir(name: &str) -> std::path::PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("refugium-view")
        .join(format!("send-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// `decodepsbt` of the saved file's bytes.
fn decode_saved(r: &Regtest, path: &Path) -> Value {
    let bytes = std::fs::read(path).unwrap();
    let b64 = base64::engine::general_purpose::STANDARD.encode(bytes);
    serde_json::from_str(&r.cli(&["decodepsbt", &b64])).unwrap()
}

fn outpoints(list: &[Value]) -> BTreeSet<(String, u64)> {
    list.iter()
        .map(|o| {
            (
                o["txid"].as_str().unwrap().to_owned(),
                o["vout"].as_u64().unwrap(),
            )
        })
        .collect()
}

#[test]
#[ignore = "needs Bitcoin Core: scripts/regtest.sh"]
fn regtest_send_psbt_member_inputs_only() {
    let Some(r) = Regtest::start("send-member") else {
        return;
    };
    let mut s = first_session(&r);
    let fa = funder(&r);
    // Member (0, 0) at its receive address and at its change address of
    // index 0; member (0, 1) at its receive address.
    let (recv0, change0, recv1) = (mr_addr(&s, 0, 0), mr_addr(&s, 1, 0), mr_addr(&s, 2, 0));
    pay(&r, &recv0, "0.00100000");
    pay(&r, &change0, "0.00050000");
    pay(&r, &recv1, "0.00300000");
    r.cli(&["generatetoaddress", "1", &fa]);
    let all = confirmed(&r, 3);
    let member00: Vec<Value> = all
        .iter()
        .filter(|o| {
            let a = o["address"].as_str().unwrap();
            a == recv0 || a == change0
        })
        .cloned()
        .collect();
    assert_eq!(member00.len(), 2);

    let mut b = BalanceModel::new();
    balance_read(&mut s, &mut b);
    let mut send = SendModel::new();
    let v = send.view(&b, &s.m, &s.node, Duration::ZERO);
    assert!(v.gate.enabled, "{:?}", v.lines);
    assert_eq!(
        v.from[0].confirmed, 150_000,
        "the change-chain output counted"
    );
    assert!(send.choose_from(&b, &s.m, &s.node, 0));
    let to = r.cli(&["-rpcwallet=funder", "getnewaddress"]);
    assert!(!send.edit_pay_to(&to));
    assert!(!send.edit_amount("0.0012"));
    assert!(!send.edit_fee("2"));
    build(&mut s, &mut send, &b);
    let v = send.view(&b, &s.m, &s.node, Duration::ZERO);
    let review = v
        .review
        .unwrap_or_else(|| panic!("{:?} {:?}", v.result, v.shown));
    let path = save_dir("member").join("unsigned.psbt");
    assert_eq!(
        send.save(&b, &s.m, &s.node, &path, false),
        SaveResult::Saved
    );

    let d = decode_saved(&r, &path);
    let vin = d["tx"]["vin"].as_array().unwrap();
    assert_eq!(
        outpoints(vin),
        outpoints(&member00),
        "only member (0, 0)'s inputs, the change-chain output among them"
    );
    // The change: member (0, 0)'s change chain at its first unused index (1).
    let change1 = mr_addr(&s, 1, 1);
    let outs: Vec<String> = d["tx"]["vout"]
        .as_array()
        .unwrap()
        .iter()
        .map(|o| o["scriptPubKey"]["address"].as_str().unwrap().to_owned())
        .collect();
    assert!(outs.contains(&to), "{outs:?}");
    assert!(outs.contains(&change1), "change at index 1: {outs:?}");
    let marked: Vec<&str> = review
        .outputs
        .iter()
        .filter(|o| o.change)
        .map(|o| o.address.as_str())
        .collect();
    assert_eq!(marked, vec![change1.as_str()]);
    for input in d["inputs"].as_array().unwrap() {
        assert!(
            input["bip32_derivs"]
                .as_array()
                .is_some_and(|a| !a.is_empty()),
            "bip32_derivs present: {input}"
        );
    }
    assert_eq!((review.inputs, review.inputs_sum), (2, 150_000));
}

#[test]
#[ignore = "needs Bitcoin Core: scripts/regtest.sh"]
fn regtest_send_everything_no_change() {
    let Some(r) = Regtest::start("send-all") else {
        return;
    };
    let mut s = first_session(&r);
    let fa = funder(&r);
    pay(&r, &mr_addr(&s, 0, 0), "0.00100000");
    r.cli(&["generatetoaddress", "1", &fa]);
    confirmed(&r, 1);

    let mut b = BalanceModel::new();
    balance_read(&mut s, &mut b);
    let mut send = SendModel::new();
    assert!(send.choose_from(&b, &s.m, &s.node, 0));
    let to = r.cli(&["-rpcwallet=funder", "getnewaddress"]);
    assert!(!send.edit_pay_to(&to));
    send.set_everything(true);
    assert!(!send.edit_fee("1"));
    build(&mut s, &mut send, &b);
    let v = send.view(&b, &s.m, &s.node, Duration::ZERO);
    let review = v
        .review
        .unwrap_or_else(|| panic!("{:?} {:?}", v.result, v.shown));
    assert_eq!(review.outputs.len(), 1, "one output");
    assert!(!review.outputs[0].change, "no change");
    assert_eq!(review.outputs[0].address, to);
    assert_eq!(
        review.outputs[0].sats + review.fee,
        100_000,
        "the fee taken from the output"
    );
    let path = save_dir("all").join("unsigned.psbt");
    assert_eq!(
        send.save(&b, &s.m, &s.node, &path, false),
        SaveResult::Saved
    );
    let d = decode_saved(&r, &path);
    assert_eq!(d["tx"]["vout"].as_array().unwrap().len(), 1);
}

#[test]
#[ignore = "needs Bitcoin Core: scripts/regtest.sh"]
fn regtest_amount_strings_accepted() {
    let Some(r) = Regtest::start("send-strings") else {
        return;
    };
    let mut s = first_session(&r);
    let fa = funder(&r);
    pay(&r, &mr_addr(&s, 0, 0), "1.00000000");
    r.cli(&["generatetoaddress", "1", &fa]);
    let utxo = confirmed(&r, 1)[0].clone();
    let to = r.cli(&["-rpcwallet=funder", "getnewaddress"]);
    let change = mr_addr(&s, 1, 0);

    // `walletcreatefundedpsbt` as Send calls it, on wallet N, with this
    // output amount and fee rate (each as given: a JSON string, or a number).
    let mut call = |amount: Value, fee: Value| -> Result<(), String> {
        let ticket = s.node.begin_job(JobKind::Build).unwrap();
        let mut core = s.core(ticket.values());
        let mut p = Map::new();
        p.insert(
            "inputs".into(),
            json!([{ "txid": utxo["txid"], "vout": utxo["vout"] }]),
        );
        p.insert("outputs".into(), json!([{ to.as_str(): amount }]));
        p.insert("locktime".into(), json!(0));
        p.insert(
            "options".into(),
            json!({ "add_inputs": false, "changeAddress": change, "fee_rate": fee,
                    "replaceable": true }),
        );
        p.insert("bip32derivs".into(), json!(true));
        let res = core.call_named(Some(N), Method::WalletCreateFundedPsbt, p);
        s.node.abandon(ticket);
        match res {
            Ok(_) => Ok(()),
            Err(Failure::Rpc { message, .. }) => Err(message),
            Err(f) => panic!("{f:?}"),
        }
    };

    // Accepted, as §12.3 "Amounts" lists them.
    for fee in ["1.5", "1.234", "1.500", "1000.000"] {
        assert_eq!(call(json!("0.00150000"), json!(fee)), Ok(()), "fee {fee}");
    }
    // Refused with "Invalid amount".
    let refused = |r: Result<(), String>, case: &str| {
        let m = r.expect_err(case);
        assert!(m.contains("Invalid amount"), "{case}: {m}");
    };
    refused(
        call(json!(0.1_f64 + 0.2_f64), json!("1.500")),
        "0.30000000000000004 (an f64 sum)",
    );
    refused(call(json!("0.001500001"), json!("1.500")), "0.001500001");
    refused(call(json!("00.00150000"), json!("1.500")), "00.00150000");
    for fee in ["1.2345", "007", "1,5", " 1.5"] {
        refused(
            call(json!("0.00150000"), json!(fee)),
            &format!("fee {fee:?}"),
        );
    }
    // Send's own strings for the same values are accepted.
    assert_eq!(
        call(
            json!(send::amount_string(30_000_000)),
            json!(send::fee_string(send::parse_fee("007").unwrap()))
        ),
        Ok(()),
        "\"0.30000000\" at \"7.000\""
    );
    assert_eq!(
        call(
            json!(send::amount_string(send::parse_amount("0.0015").unwrap())),
            json!(send::fee_string(send::parse_fee("1.5").unwrap()))
        ),
        Ok(()),
        "\"0.00150000\" at \"1.500\""
    );
}
