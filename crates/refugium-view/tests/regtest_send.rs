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
use std::time::Duration;

use base64::Engine;
use mr_codec::api::Network as MrNetwork;
use refugium_node::node::{Network, Node, SystemClock};
use refugium_view::balance::{BalanceModel, ClockTime, RealAddressApi};
use refugium_view::create::SaveResult;
use refugium_view::restore::Step6State;
use refugium_view::send::{self, SendModel};
use regtest_support::*;
use serde_json::Value;
use watch_support::{SET_ID, model};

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

/// Opening Receive, on a `STACK_BYTES` thread.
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

/// Pay `amount` to `to`; the payment's output.
fn pay(r: &Regtest, to: &str, amount: &str) -> (String, u64) {
    let txid = r.cli(&["-rpcwallet=funder", "sendtoaddress", to, amount]);
    let tx: Value = serde_json::from_str(&r.cli(&["getrawtransaction", &txid, "true"])).unwrap();
    let outs = tx["vout"].as_array().unwrap();
    let paid = outs.iter().find(|o| o["scriptPubKey"]["address"] == to);
    let vout = paid.unwrap()["n"].as_u64().unwrap();
    (txid, vout)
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
    let member00 = BTreeSet::from([
        pay(&r, &recv0, "0.00100000"),
        pay(&r, &change0, "0.00050000"),
    ]);
    pay(&r, &recv1, "0.00300000");
    r.cli(&["generatetoaddress", "1", &fa]);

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
        member00,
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

/// The rule itself (SPEC_no_trace 1): Connect, Restore, Balance, Receive and a Build, and then Bitcoin
/// Core's own log and folders tell nothing of this Refugium. The test makes no wallet in this node:
/// Core logs a wallet's payments with their txid.
#[test]
#[ignore = "needs Bitcoin Core: scripts/regtest.sh"]
fn regtest_nt_leaves_nothing() {
    let Some(r) = Regtest::start("leaves-nothing") else {
        return;
    };
    let wallets = || {
        let mut names: Vec<String> = std::fs::read_dir(r.datadir.join("regtest/wallets"))
            .map(|d| {
                d.map(|e| e.unwrap().file_name().into_string().unwrap())
                    .collect()
            })
            .unwrap_or_default();
        names.sort();
        (names, r.cli(&["listwalletdir"]), r.cli(&["listwallets"]))
    };
    let before = wallets();
    let mut s = first_session(&r);
    let ours = mr_addr(&s, 0, 0);
    let mined: Value = serde_json::from_str(&r.cli(&["generatetoaddress", "1", &ours])).unwrap();
    let block = r.cli(&["getblock", mined[0].as_str().unwrap()]);
    let block: Value = serde_json::from_str(&block).unwrap();
    let txid = block["tx"][0].as_str().unwrap().to_owned();
    r.mine(100);

    let mut b = BalanceModel::new();
    balance_read(&mut s, &mut b);
    receive_read(&mut s, &mut b);
    let mut send = SendModel::new();
    assert!(send.choose_from(&b, &s.m, &s.node, 0));
    assert!(!send.edit_pay_to("bcrt1qw508d6qejxtdg4y5r3zarvary0c5xw7kygt080"));
    assert!(!send.edit_amount("0.5"));
    assert!(!send.edit_fee("2"));
    build(&mut s, &mut send, &b);
    let v = send.view(&b, &s.m, &s.node, Duration::ZERO);
    assert!(v.review.is_some(), "{:?} {:?}", v.result, v.shown);

    // What a reader of Core's files would look for: this program's name for the Refugium, its set id,
    // its payment, and the addresses and scripts of each chain's first five indexes.
    let mut marks = vec!["watch-".to_owned(), SET_ID[..8].to_owned(), txid];
    let kept = s.m.kept(&s.node).unwrap();
    for d in &kept.descriptors {
        for a in mr_codec::export::addresses(&d.descriptor, [0, 4], MrNetwork::Regtest).unwrap() {
            let a: Value = serde_json::from_str(&r.cli(&["validateaddress", &a])).unwrap();
            marks.push(a["address"].as_str().unwrap().to_owned());
            marks.push(a["scriptPubKey"].as_str().unwrap().to_owned());
        }
    }
    assert_eq!(wallets(), before);
    drop((s, b, send));
    r.stop();
    let log = std::fs::read_to_string(r.datadir.join("regtest/debug.log")).unwrap();
    assert!(log.contains("UpdateTip"), "the log is the node's");
    for m in &marks {
        assert!(!log.contains(m.as_str()), "debug.log holds {m}");
    }
}
// ---- FIX_xr_send_change_refuge: a card with two refuges ----------------------------

/// Two refuges on one card, minted by `mr create` (mnemonic-refugium fe4e09b8,
/// whose crates are the pinned 32dab049's) from a shapes file as Build my own
/// writes one: shape 0 "Everyday" `wsh(pk(@0))`, shape 1 "Vault"
/// `wsh(or_i(multi(2,@1,@2),and_v(v:pkh(@3),older(26280))))`; set id
/// 4bd0732aa9c679de.
const TWO: &str = "mr1pe7gqsgqy9pzyyzq8kcggqzpzrrz4hl27ejqyqpqqxpzstgy6dgjcqzqtfw9kw3m6hvps\nmr1pe7gqsg9qsqrqnyvzz9xd9ecqqqv65qhe3rr7y5qyzcdvwwja8zphva37wu5uy2e7dm";
/// The four seats' plates (`@j=` and the plate's two strings).
const TWO_PLATES: [&str; 4] = [
    "@0=mk1ppcrxspqpcqetcgxaxdx5fvqlcpue0vssqygrqyqsqygpqyqsqyqgdv8eutaeecz7qknq3hrhwuhnmh73lskjz9v2ghy7tvup337vsaruz6e mk1ppcrxsppgwfe0xylqnymu87dk285xpcr597g4eyzh29tyvrw9ejqgqhkrlw43s0dmzrjhavp078mwhgwft5upngveqrnqfypy79z45mg5",
    "@1=mk1ppckrvpqpcq3fl4pfwx8ufgqlcpue0vssqygrqyqsqygrqyqsqyqgdv8eukzwm62nd2r29k222un0dak94cxl6zuarshqw6609tue63ux8xz mk1ppckrvpp3s3que6jsgd6caqx5adgy2grwy0ygr9gpfw0lecl2zmdnpd38hxqyw8yend63fjz09ly57q09ptvtpky35r64dw2j6u9hffn0",
    "@2=mk1ppu6nrpqpcq3fl4pfvzcdvwwlcpue0vssqygrqyqsqyg9qyqsqyqgdv8e77pvdfk4rsuk359lwfqvtwpzjas5zhe5frvzcpx62pkz98ycf4p mk1ppu6nrppfe9fjywmq6na6afpjwms7ucz5yj52qt52d0tfvnducdrqysl6ll5jw56rrj2y4cj5t792z0amm47df3mp5yae0kjh9vusw6zq",
    "@3=mk1pphfmypqpcq3fl4pfdwn3qmklcpue0vssqygrqyqsqyg8qyqsqyqgdv8eucqhdw0vvj3j2ljv7dte6f6aavymvad9aj05jucw7z48aj9vsa0 mk1pphfmyppx0mz2mdrsfk5symyyrwzxyqz6wsnrngmr323648juvc6ckhd4cdlk43xlc32cglsllsujt9jrj3t5ajgsv2j9ye5hqnz3auzr",
];
/// The four seat checks.
const TWO_SC: [&str; 4] = [
    "4bd0732aa9c679de:@0=sc:d114-0f78-87b6-4013-1d10-348b-7ad7-8c49",
    "4bd0732aa9c679de:@1=sc:6398-17a1-303c-d58c-d8b7-1ab7-b046-99a2",
    "4bd0732aa9c679de:@2=sc:de2b-6ae4-3d17-fd61-0559-cf3a-1c28-c45a",
    "4bd0732aa9c679de:@3=sc:7215-771c-6e5a-13c6-43bc-649c-c937-bd27",
];

/// A session on [`TWO`] that reaches Watching.
fn two_refuge_session(r: &Regtest) -> Session {
    assert!(Network::regtest().bind_session());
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
    s.watch();
    assert_eq!(
        s.state(),
        Step6State::Watching,
        "{:?}",
        s.m.step6(&s.node, Duration::ZERO).lines
    );
    s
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
        everyday.label.ends_with("; shape 0 (id db2033ce)"),
        "{}",
        everyday.label
    );
    assert!(
        vault.label.ends_with("; shape 1 (id beea34e2)"),
        "{}",
        vault.label
    );
    assert!(kept.descriptors[1].change && kept.descriptors[3].change);
    let fa = funder(&r);
    pay(&r, &mr_addr(&s, 2, 0), "0.01000000");
    r.cli(&["generatetoaddress", "1", &fa]);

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
