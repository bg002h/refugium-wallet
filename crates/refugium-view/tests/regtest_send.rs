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
use std::sync::Arc;
use std::time::{Duration, Instant};

use base64::Engine;
use mr_codec::api::Network as MrNetwork;
use refugium_node::core::{Failure, Method};
use refugium_node::job::JobKind;
use refugium_node::node::{Network, Node, SystemClock};
use refugium_view::balance::{BalanceModel, ClockTime, RealAddressApi};
use refugium_view::create::SaveResult;
use refugium_view::restore::Step6State;
use refugium_view::send::{self, SendModel};
use regtest_support::*;
use serde_json::{Map, Value, json};
use watch_support::{N, model};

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

// ---- FIX_xr_send_change_refuge: a card with two refuges ----------------------------

/// Two refuges on one card, minted by `mr create` (mnemonic-refugium fe4e09b8,
/// whose crates are the pinned 32dab049's) from a shapes file as Build my own
/// writes one: shape 0 "Everyday" `wsh(pk(@0))`, shape 1 "Vault"
/// `wsh(or_i(multi(2,@1,@2),and_v(v:pkh(@3),older(26280))))`; set id
/// d61ec4786a1ce74d.
const TWO: &str = "mr1l7032qsqzs3zzpqrmyyyqpq3p332ml40veqpqqgqpsg5z6pxn2ykqzpqakgxcnm7h2fxl\nmr1l7032qsgsqrqnyvzz9xd9ecqqqv65qhe3rr7y5qyzcdvwwja8zphvqk63nfkw2kvf5v";
/// The four seats' plates (`@j=` and the plate's two strings).
const TWO_PLATES: [&str; 4] = [
    "@0=mk1qphr22pqqsqeyz84jzdx5fvqlcpue0vssqygrqyqsqygpqyqsqyqgdv8eutaeecz7qknq3hrhwuhnmh73lskjz9v2ghy7d0jetxzm00srzp9 mk1qphr22ppgwfe0xylqnymu87dk285xpcr597g4eyzh29tyvrw9ejqgqhkrlw43s0dmzrjhavp078mwhgwft5m349rlqsnq0kz40z8rjmmu",
    "@1=mk1qp70gnpqqsqeeawdg6x8ufgqlcpue0vssqygrqyqsqygrqyqsqyqgdv8eukzwm62nd2r29k222un0dak94cxl6zuarshqnrv0uh76nwqp9u6 mk1qp70gnpp3s3que6jsgd6caqx5adgy2grwy0ygr9gpfw0lecl2zmdnpd38hxqyw8yend63fjz09ly57q09pt085f6wcp9e4qv97jve67w0",
    "@2=mk1qpgnt5pqqsqeeawdgczcdvwwlcpue0vssqygrqyqsqyg9qyqsqyqgdv8e77pvdfk4rsuk359lwfqvtwpzjas5zhe5frvzwu6gxd9nks0h80s mk1qpgnt5ppfe9fjywmq6na6afpjwms7ucz5yj52qt52d0tfvnducdrqysl6ll5jw56rrj2y4cj5t792z0amm45f46ydy3naytcj72mvvhlm",
    "@3=mk1qpcv5gpqqsqeeawdgewn3qmklcpue0vssqygrqyqsqyg8qyqsqyqgdv8eucqhdw0vvj3j2ljv7dte6f6aavymvad9aj056kg3lza2xym093k mk1qpcv5gppx0mz2mdrsfk5symyyrwzxyqz6wsnrngmr323648juvc6ckhd4cdlk43xlc32cglsllsujt9jrj3vx2yv2vfgwwqnyf3ywgt2v",
];
/// The four seat checks.
const TWO_SC: [&str; 4] = [
    "d61ec4786a1ce74d:@0=sc:e07e-8190-bc26-c1aa-d55d-aa99-832c-0592",
    "d61ec4786a1ce74d:@1=sc:2f26-6231-f435-75ec-5fb0-f928-c5c0-95a3",
    "d61ec4786a1ce74d:@2=sc:613a-a00b-a7fa-f460-a834-2446-57d8-fd1c",
    "d61ec4786a1ce74d:@3=sc:bb8c-61e9-5f92-f7c9-45c3-0e02-c110-64d5",
];

/// A session on [`TWO`] that reaches Watching by an import.
fn two_refuge_session(r: &Regtest) -> Session {
    let mut node = Node::new(Network::regtest(), r.cookie());
    node.edit_port(&r.rpc_port.to_string());
    node.edit_cookie_file(r.cookie().to_str().unwrap());
    let mut s = Session {
        node,
        m: model(TWO, &TWO_PLATES, &TWO_SC),
        log: Arc::default(),
        before: Arc::default(),
        after: Arc::default(),
    };
    s.connect();
    s.check();
    s.watch_through();
    assert_eq!(
        s.state(),
        Step6State::Watching,
        "{:?}",
        s.m.step6(&s.node, Duration::ZERO).lines
    );
    s
}

/// Wallet `w`'s outputs with 1 confirmation or more, once it lists `n`.
fn confirmed_in(r: &Regtest, w: &str, n: usize) {
    let until = Instant::now() + Duration::from_secs(60);
    loop {
        let v: Value =
            serde_json::from_str(&r.cli(&[&format!("-rpcwallet={w}"), "listunspent", "1"]))
                .unwrap();
        if v.as_array().unwrap().len() >= n {
            return;
        }
        assert!(Instant::now() < until, "wallet {w} did not see {n} outputs");
        std::thread::sleep(Duration::from_millis(100));
    }
}

/// s10 C-1 (Brian 2026-11-11: change stays in its refuge): a partial spend
/// from the Vault (shape 1) puts its change on the Vault's own change chain,
/// in the Review and in the saved PSBT, never on the Everyday refuge's.
#[test]
#[ignore = "needs Bitcoin Core: scripts/regtest.sh"]
fn regtest_send_change_stays_in_its_refuge() {
    let Some(r) = Regtest::start("send-refuge") else {
        return;
    };
    let mut s = two_refuge_session(&r);
    assert_eq!(
        s.node.version(),
        Some(expected_version()),
        "RW_CORE_VERSION"
    );
    let kept = s.m.kept(&s.node).unwrap();
    let (everyday, vault) = (kept.descriptors[0].clone(), kept.descriptors[2].clone());
    assert!(
        everyday.label.ends_with("; shape 0 (id 3fb05f4e)"),
        "{}",
        everyday.label
    );
    assert!(
        vault.label.ends_with("; shape 1 (id c2a070fd)"),
        "{}",
        vault.label
    );
    assert!(kept.descriptors[1].change && kept.descriptors[3].change);
    let fa = funder(&r);
    pay(&r, &mr_addr(&s, 2, 0), "0.01000000");
    r.cli(&["generatetoaddress", "1", &fa]);
    confirmed_in(&r, &kept.wallet, 1);

    let mut b = BalanceModel::new();
    balance_read(&mut s, &mut b);
    let mut send = SendModel::new();
    let v = send.view(&b, &s.m, &s.node, Duration::ZERO);
    assert_eq!(v.from.len(), 1, "{:?}", v.from);
    assert_eq!(v.from[0].label, vault.label);
    assert!(v.from[0].selectable, "{:?}", v.from[0].reason);
    assert!(send.choose_from(&b, &s.m, &s.node, 0));
    let to = r.cli(&["-rpcwallet=funder", "getnewaddress"]);
    assert!(!send.edit_pay_to(&to));
    assert!(!send.edit_amount("0.004"));
    assert!(!send.edit_fee("2"));
    build(&mut s, &mut send, &b);
    let v = send.view(&b, &s.m, &s.node, Duration::ZERO);
    let review = v
        .review
        .unwrap_or_else(|| panic!("{:?} {:?}", v.result, v.shown));
    // send-actual-fee-rate R5: real Core replies give the rate form (not the silent "No rate"
    // fallback), at or above the typed 2 sat/vB.
    let fee_line = review
        .lines
        .iter()
        .find(|l| l.starts_with("Fee: "))
        .unwrap_or_else(|| panic!("{:?}", review.lines));
    let rate = fee_line
        .strip_suffix(" sat/vB)")
        .and_then(|l| l.split_once(" sBTC ("))
        .map(|(amount, rate)| (amount.strip_prefix("Fee: ").unwrap_or(""), rate))
        .unwrap_or_else(|| panic!("no rate in {fee_line:?}"));
    let digits = |t: &str, int: bool, dec: usize| {
        t.split_once('.').is_some_and(|(i, d)| {
            (!int || (i.len() == 1 && i.bytes().all(|c| c.is_ascii_digit())))
                && d.len() == dec
                && d.bytes().all(|c| c.is_ascii_digit())
        })
    };
    assert!(digits(rate.0, true, 8), "{fee_line:?}");
    assert!(digits(rate.1, false, 3), "{fee_line:?}");
    let milli: u64 = rate.1.replace('.', "").parse().unwrap();
    assert!(
        milli >= 2_000,
        "the paid rate is not below the typed one: {fee_line:?}"
    );
    let (vault0, everyday0) = (mr_addr(&s, 3, 0), mr_addr(&s, 1, 0));
    let marked: Vec<&str> = review
        .outputs
        .iter()
        .filter(|o| o.change)
        .map(|o| o.address.as_str())
        .collect();
    assert_eq!(
        marked,
        vec![vault0.as_str()],
        "the Vault's change is on the Vault's change chain at index 0, not the Everyday \
         refuge's ({everyday0})"
    );
    let path = save_dir("refuge").join("unsigned.psbt");
    assert_eq!(
        send.save(&b, &s.m, &s.node, &path, false),
        SaveResult::Saved
    );
    let d = decode_saved(&r, &path);
    let outs: Vec<String> = d["tx"]["vout"]
        .as_array()
        .unwrap()
        .iter()
        .map(|o| o["scriptPubKey"]["address"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(outs.len(), 2, "{outs:?}");
    assert!(outs.contains(&to) && outs.contains(&vault0), "{outs:?}");
    assert!(!outs.contains(&everyday0), "{outs:?}");
}
