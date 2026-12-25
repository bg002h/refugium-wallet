//! An heir pays with Send after her date, in each wallet a preset makes, and what the Review says
//! about her change (FIX_heir_payment_1221); an heir whose money must rest, as soon as it has rested
//! (SPEC_heir_send_restore.md 8.2). Bitcoin Core judges every payment here. Small locks: a regtest node cannot mine 1,260,000 blocks.
#![allow(clippy::unwrap_used, dead_code)]

mod regtest_support;
mod watch_support;

use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use base64::Engine;
use mr_codec::api::Network as MrNetwork;
use refugium_node::node::SystemClock;
use refugium_view::balance::{BalanceModel, ClockTime, RealAddressApi};
use refugium_view::create::SaveResult;
use refugium_view::dashboard::format::{self, Dating};
use refugium_view::restore::Step5State;
use refugium_view::send::{self, SendModel, SendView};
use regtest_support::cards::{self, Delta};
use regtest_support::*;
use serde_json::{Value, json};

const AT: ClockTime = ClockTime {
    hour: 14,
    minute: 5,
};
const DELTA: u32 = 52_560;

struct Fx {
    r: Arc<Regtest>,
    s: Session,
    b: BalanceModel,
    funder: String,
    h0: u32,
    /// Pay to of the latest [`Fx::send`].
    to: String,
}

fn unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs()
}

impl Fx {
    /// `template` with `{H}` replaced by tip+220.
    fn new(name: &str, template: &str, seats: usize, delta: Delta) -> Option<Fx> {
        let r = Regtest::start(name)?;
        r.cli(&["createwallet", "funder"]);
        let funder = r.cli(&["-rpcwallet=funder", "getnewaddress"]);
        r.cli(&["generatetoaddress", "101", &funder]);
        let tip = r.cli(&["getblockcount"]).parse::<u32>().unwrap();
        let h0 = tip + 220;
        let t = template.replace("{H}", &h0.to_string());
        let card = cards::mint(&t, seats, tip, u32::try_from(unix()).unwrap(), delta);
        let mut id = [0u8; 8];
        for (i, b) in id.iter_mut().enumerate() {
            *b = u8::from_str_radix(&card.set_id[2 * i..2 * i + 2], 16).unwrap();
        }
        let keys: Vec<_> = (0..seats)
            .map(|i| {
                let path: bitcoin::bip32::DerivationPath =
                    format!("m/270028'/1'/{i}'").parse().unwrap();
                Some(
                    cards::seed(i)
                        .xpub_at(&path, mr_codec::api::Network::Signet)
                        .unwrap(),
                )
            })
            .collect();
        let sc = mr_codec::render::seat_checks_of(&id, &keys).unwrap();
        let plates: Vec<&str> = card.plates.iter().map(String::as_str).collect();
        let sc: Vec<String> = sc
            .iter()
            .enumerate()
            .map(|(i, v)| format!("@{i}={}{v}", if v.starts_with("sc:") { "" } else { "sc:" }))
            .collect();
        let scs: Vec<&str> = sc.iter().map(String::as_str).collect();
        let s = first_session_of(
            Session::with_model(&r, watch_support::model(&card.card, &plates, &scs)),
            Step5State::Checked,
        );
        Some(Fx {
            r,
            s,
            b: BalanceModel::new(),
            funder,
            h0,
            to: String::new(),
        })
    }
    fn tip(&self) -> u64 {
        self.r.cli(&["getblockcount"]).parse().unwrap()
    }
    fn mine_to(&self, h: u64) {
        let tip = self.tip();
        if tip < h {
            self.r.mine(u32::try_from(h - tip).unwrap());
        }
    }
    fn descs(&self) -> Vec<mr_codec::api::WatchDescriptor> {
        self.s.m.kept(&self.s.node).unwrap().descriptors.clone()
    }
    fn addr(&self, i: usize, n: u64) -> String {
        mr_codec::export::addresses(&self.descs()[i].descriptor, [n, n], MrNetwork::Regtest)
            .unwrap()[0]
            .clone()
    }
    fn fund(&mut self, amount: &str) {
        let a = self.addr(0, 0);
        self.r
            .cli(&["-rpcwallet=funder", "sendtoaddress", &a, amount]);
        self.r.cli(&["generatetoaddress", "1", &self.funder]);
    }
    fn read(&mut self) {
        let until = Instant::now() + Duration::from_secs(60);
        loop {
            let call = self.b.begin_read(&self.s.m, &mut self.s.node).unwrap();
            let mut core = self.s.core(call.values());
            let done = refugium_view::balance::run_read(
                call,
                core.as_mut(),
                &SystemClock,
                &RealAddressApi,
            );
            self.b.finish_read(&mut self.s.node, done, AT);
            let v = self.b.balance(&self.s.m, &self.s.node, Duration::ZERO);
            if v.sums.is_some() {
                return;
            }
            assert!(Instant::now() < until, "{v:?}");
            std::thread::sleep(Duration::from_millis(200));
        }
    }
    fn view(&self, send: &SendModel) -> SendView {
        send.view(&self.b, &self.s.m, &self.s.node, Duration::ZERO)
    }
    fn build(&mut self, send: &mut SendModel) {
        let call = send
            .begin_build(&self.b, &self.s.m, &mut self.s.node)
            .unwrap();
        let mut core = self.s.core(call.values());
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
        send.finish_build(&mut self.s.node, done);
    }
    /// Send from the From member whose label starts `from`, `amount` (None: everything).
    fn send(&mut self, from: &str, amount: Option<&str>) -> (SendModel, SendView) {
        self.send_as(from, 0, amount)
    }
    /// [`Fx::send`] with the answer at `signer` of "Who will sign?" (0: today's payment).
    fn send_as(
        &mut self,
        from: &str,
        signer: usize,
        amount: Option<&str>,
    ) -> (SendModel, SendView) {
        let mut send = SendModel::new();
        let v = self.view(&send);
        let i = v
            .from
            .iter()
            .position(|f| f.label.starts_with(from))
            .unwrap_or_else(|| panic!("{v:#?}"));
        assert!(send.choose_from(&self.b, &self.s.m, &self.s.node, i));
        if signer > 0 {
            assert!(send.choose_signer(&self.b, &self.s.m, &self.s.node, signer));
        }
        self.to = self.r.cli(&["-rpcwallet=funder", "getnewaddress"]);
        send.edit_pay_to(&self.to);
        match amount {
            Some(a) => {
                send.edit_amount(a);
            }
            None => send.set_everything(true),
        }
        send.edit_fee("2");
        self.build(&mut send);
        let v = self.view(&send);
        (send, v)
    }
    fn save(&mut self, send: &mut SendModel, name: &str) -> String {
        let d = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("th-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let p = d.join("unsigned.psbt");
        assert_eq!(
            send.save(&self.b, &self.s.m, &self.s.node, &p, false),
            SaveResult::Saved
        );
        base64::engine::general_purpose::STANDARD.encode(std::fs::read(p).unwrap())
    }
    /// A signer wallet that holds the private keys of `seats` only: whether it completes `psbt`,
    /// and the transaction when it does.
    fn sign(&self, psbt: &str, seats: &[usize], name: &str) -> Option<String> {
        self.r.cli(&[
            "-named",
            "createwallet",
            &format!("wallet_name={name}"),
            "blank=true",
        ]);
        let list: Vec<Value> = self
            .descs()
            .iter()
            .map(|d| {
                let mut body = d.descriptor.split('#').next().unwrap().to_owned();
                for seat in seats {
                    let (public, private) = cards::descriptor_key(*seat);
                    body = body.replace(&public, &private);
                    assert!(body.contains(&private), "{}", d.descriptor);
                }
                let info: Value = serde_json::from_str(&self.r.cli(&["getdescriptorinfo", &body])).unwrap();
                json!({"desc": format!("{body}#{}", info["checksum"].as_str().unwrap()), "timestamp": "now", "range": [0, 20], "active": false})
            })
            .collect();
        let wallet = format!("-rpcwallet={name}");
        let res: Value = serde_json::from_str(&self.r.cli(&[
            &wallet,
            "importdescriptors",
            &Value::Array(list).to_string(),
        ]))
        .unwrap();
        assert!(
            res.as_array()
                .unwrap()
                .iter()
                .all(|x| x["success"] == json!(true)),
            "{res}"
        );
        let out: Value =
            serde_json::from_str(&self.r.cli(&[&wallet, "walletprocesspsbt", psbt])).unwrap();
        let fin: Value =
            serde_json::from_str(&self.r.cli(&["finalizepsbt", out["psbt"].as_str().unwrap()]))
                .unwrap();
        fin["complete"]
            .as_bool()
            .unwrap()
            .then(|| fin["hex"].as_str().unwrap().to_owned())
    }
    fn decode(&self, psbt: &str) -> Value {
        serde_json::from_str(&self.r.cli(&["decodepsbt", psbt])).unwrap()
    }
}

const SOLO: &str = "wsh(or_d(pk(@0),and_v(v:pkh(@1),after({H}))))";
const FAMILY: &str = "wsh(or_d(thresh(2,pk(@0),s:pk(@1),s:pk(@2)),and_v(v:pkh(@3),after({H}))))";
const ESTATE: &str = "wsh(or_d(thresh(3,pk(@0),s:pk(@1),s:pk(@2),s:pk(@3),s:pk(@4)),or_i(and_v(v:pkh(@5),older(144)),and_v(v:pkh(@6),after({H})))))";
const HEIR_PATH: &str = ", or by the heir's path, whose lock at block ";

fn heir_line(v: &SendView) -> Option<String> {
    let lines = &v.review.as_ref().unwrap().lines;
    lines
        .iter()
        .find(|l| l.starts_with("If you are the heir whose lock at "))
        .cloned()
}

/// The date heir `heir` of `template` past her date: Send's payment is complete with her key alone,
/// and with `others`' keys; a part payment says how long the change is locked to her, everything
/// says nothing; a coin is mined by her signature.
fn date_heir_pays(name: &str, template: &str, seats: usize, heir: usize, others: &[usize]) {
    let Some(mut f) = Fx::new(name, template, seats, Delta::Blocks(DELTA)) else {
        return;
    };
    f.fund("0.00100000");
    // One block before her date: not her payment yet, and no line for her.
    f.mine_to(u64::from(f.h0) - 1);
    f.read();
    let (mut early, v) = f.send("member (0, 0)", Some("0.0004"));
    assert!(
        !v.review.as_ref().unwrap().not_signed.contains(HEIR_PATH),
        "{v:#?}"
    );
    assert_eq!(heir_line(&v), None);
    let psbt = f.save(&mut early, &format!("{name}-early"));
    assert_eq!(f.decode(&psbt)["tx"]["locktime"], json!(0));

    f.mine_to(u64::from(f.h0));
    f.read();
    let (mut part, v) = f.send("member (0, 0)", Some("0.0004"));
    let review = v.review.clone().unwrap();
    assert!(
        review.not_signed.contains(HEIR_PATH),
        "{}",
        review.not_signed
    );
    // The heir's signature is the smallest here or the owner's is: the paid rate is a range.
    assert!(
        review.lines.iter().any(|l| l.contains("(2.000 to ")),
        "{review:#?}"
    );
    let change = review.outputs.iter().find(|o| o.change).unwrap().sats;
    let info: Value = serde_json::from_str(&f.r.cli(&["getblockchaininfo"])).unwrap();
    let block = format::when(
        i64::from(f.h0 + DELTA),
        Dating::Live(format::Tip {
            height: info["blocks"].as_i64().unwrap(),
            time: info["mediantime"].as_i64().unwrap(),
        }),
    );
    assert!(block.contains(", estimated between "), "{block}");
    assert_eq!(
        heir_line(&v),
        Some(format!(
            "If you are the heir whose lock at {} is reached: you cannot spend the change, {}, alone before {block}. To keep it within your reach, do not save this PSBT: put an address of a new wallet that is only yours in Pay to, tick \"Send everything from this wallet\" and build again.",
            format::block(i64::from(f.h0)),
            refugium_view::balance::sbtc(change)
        ))
    );
    let psbt = f.save(&mut part, &format!("{name}-part"));
    assert_eq!(f.decode(&psbt)["tx"]["locktime"], json!(f.h0));
    assert!(
        f.sign(&psbt, &[heir], "part-heir").is_some(),
        "the heir alone"
    );
    assert!(f.sign(&psbt, others, "part-others").is_some(), "the others");

    if seats == 2 {
        // What is left over is too small for a change output: nothing to warn about.
        let (_, v) = f.send("member (0, 0)", Some("0.000997"));
        assert!(v.review.as_ref().unwrap().outputs.iter().all(|o| !o.change));
        assert_eq!(heir_line(&v), None);
    }
    let (mut all, v) = f.send("member (0, 0)", None);
    assert_eq!(heir_line(&v), None);
    let psbt = f.save(&mut all, &format!("{name}-all"));
    if seats == 7 {
        // The heir with a waiting time cannot sign it: the line above names the other heir.
        assert!(f.sign(&psbt, &[5], "all-rest").is_none());
    }
    let hex = f.sign(&psbt, &[heir], "all-heir").unwrap();
    f.r.cli(&["sendrawtransaction", &hex]);
    f.r.cli(&["generatetoaddress", "1", &f.funder]);
}

#[test]
#[ignore = "needs Bitcoin Core"]
fn regtest_heir_pays_solo() {
    date_heir_pays("heir-solo", SOLO, 2, 1, &[0]);
}

#[test]
#[ignore = "needs Bitcoin Core"]
fn regtest_heir_pays_2of3() {
    date_heir_pays("heir-2of3", FAMILY, 4, 3, &[0, 1]);
}

#[test]
#[ignore = "needs Bitcoin Core"]
fn regtest_heir_pays_3of5() {
    date_heir_pays("heir-3of5", ESTATE, 7, 6, &[0, 1, 2]);
}

/// Today's payment is not the rest-period heir's: the Review names only the co-signers, before the
/// other heir's date, and tells her where her own payment is (T-RP-12).
#[test]
#[ignore = "needs Bitcoin Core"]
fn regtest_rest_heir_is_told_the_truth() {
    let Some(mut f) = Fx::new("heir-rest", ESTATE, 7, Delta::Blocks(DELTA)) else {
        return;
    };
    f.fund("0.00100000");
    f.r.mine(150);
    assert!(f.tip() < u64::from(f.h0));
    f.read();
    let (mut send, v) = f.send("member (0, 0)", None);
    assert_eq!(
        v.review.as_ref().unwrap().not_signed,
        "Not signed. This PSBT can be signed only by a path that spends at any time: 3-of-5. Refugium Wallet cannot sign or broadcast in this version."
    );
    let lines = &v.review.as_ref().unwrap().lines;
    assert!(
        lines[lines.len() - 2]
            .starts_with("An heir whose money must rest cannot sign this PSBT alone. "),
        "{lines:#?}"
    );
    let psbt = f.save(&mut send, "rest");
    assert!(f.sign(&psbt, &[5], "rest-heir").is_none());
    assert!(f.sign(&psbt, &[0, 1, 2], "rest-others").is_some());
}

/// Two heirs whose money must rest, 9 and 20 blocks, and one at a date.
const TWO_RESTS: &str = "wsh(or_d(pk(@0),or_i(and_v(v:pkh(@1),older(9)),or_i(and_v(v:pkh(@2),older(20)),and_v(v:pkh(@3),after({H}))))))";
const ALL: &str = "member (0, 0)";

impl Fx {
    fn mine(&self, n: u32) {
        self.r
            .cli(&["generatetoaddress", &n.to_string(), &self.funder]);
    }
    /// Bitcoin Core's answer to the signed `hex`: `None` when it would take it, else its reason.
    fn refused(&self, hex: &str) -> Option<String> {
        let list = json!([hex]).to_string();
        let v: Value = serde_json::from_str(&self.r.cli(&["testmempoolaccept", &list])).unwrap();
        (v[0]["allowed"] != json!(true)).then(|| v[0]["reject-reason"].as_str().unwrap().to_owned())
    }
    /// Mine `hex` in the next block, or give the reason Core's validation of that block names.
    fn mine_it(&self, hex: &str) -> Result<(), String> {
        let list = json!([hex]).to_string();
        self.r
            .try_cli(&["generateblock", &self.funder, &list])
            .map(|_| ())
    }
    /// The next block cannot hold `hex`: one of its inputs has not rested long enough.
    fn too_early(&self, hex: &str) {
        assert_eq!(self.refused(hex).as_deref(), Some("non-BIP68-final"));
        let tip = self.tip();
        let e = self.mine_it(hex).unwrap_err();
        assert!(e.contains("bad-txns-nonfinal"), "{e}");
        assert_eq!(self.tip(), tip);
    }
    fn sats_at(&self, txid: &str, to: &str) -> u64 {
        let v: Value = serde_json::from_str(&self.r.cli(&[
            "getrawtransaction",
            txid,
            "1",
            &self.r.cli(&["getbestblockhash"]),
        ]))
        .unwrap();
        assert!(v["confirmations"].as_u64().unwrap() >= 1, "{v}");
        v["vout"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|o| o["scriptPubKey"]["address"] == json!(to))
            .map(|o| send::parse_amount(&format!("{:.8}", o["value"].as_f64().unwrap())).unwrap())
            .sum()
    }
    /// The line T-RP-06 of the rest choice at `i`, or its first line.
    fn first_line(&self, i: usize) -> (bool, String) {
        let mut send = SendModel::new();
        assert!(send.choose_from(&self.b, &self.s.m, &self.s.node, 0));
        let c = self.view(&send).signers.unwrap().choices[i].clone();
        (c.off.is_none(), c.lines[0].clone())
    }
    /// The block a line names.
    fn block_in(line: &str) -> u64 {
        let at = line.find("block ").unwrap() + 6;
        line[at..]
            .chars()
            .take_while(|c| c.is_ascii_digit() || *c == ',')
            .filter(char::is_ascii_digit)
            .collect::<String>()
            .parse()
            .unwrap()
    }
}

/// One block before the wait ends the choice is off and names the block; from then on the heir
/// signs alone, and Bitcoin Core puts her payment in exactly the block the screen named.
#[test]
#[ignore = "needs Bitcoin Core"]
fn regtest_rest_heir_pays() {
    let Some(mut f) = Fx::new("rest-pays", ESTATE, 7, Delta::Blocks(DELTA)) else {
        return;
    };
    f.fund("0.00100000");
    let confirmed = f.tip();
    f.mine(142);
    f.read();
    let (on, line) = f.first_line(1);
    assert!(!on);
    assert!(
        line.starts_with("No sum has rested long enough yet. "),
        "{line}"
    );
    let named = Fx::block_in(&line);
    assert_eq!(named, confirmed + 144);

    f.mine(1);
    f.read();
    assert_eq!(f.tip() + 1, named);
    assert_eq!(
        f.first_line(1),
        (
            true,
            "Rested long enough: 1 of 1 sums, 0.00100000 sBTC.".to_owned()
        )
    );
    let (mut send, v) = f.send_as(ALL, 1, None);
    assert_eq!(v.everything_label, "Send everything that has rested");
    let review = v.review.clone().unwrap_or_else(|| panic!("{v:#?}"));
    assert!(
        review.lines.contains(
            &"Fee: 0.00000402 sBTC (2.000 to 2.310 sat/vB, by the path that signs)".to_owned()
        ),
        "{review:#?}"
    );
    let psbt = f.save(&mut send, "rest-pays");
    let tx = f.decode(&psbt)["tx"].clone();
    assert_eq!((&tx["version"], &tx["locktime"]), (&json!(2), &json!(0)));
    assert_eq!(tx["vin"][0]["sequence"], json!(144));
    assert!(f.sign(&psbt, &[6], "date-heir").is_none(), "the date heir");
    let quorum = f.sign(&psbt, &[0, 1, 2], "co-signers").unwrap();
    assert_eq!(f.refused(&quorum), None);
    let hex = f.sign(&psbt, &[5], "rest-heir").unwrap();
    assert_eq!(f.refused(&hex), None);

    // The same signed payment one block earlier: refused, by the mempool and in a block.
    let tip = f.r.cli(&["getbestblockhash"]);
    f.r.cli(&["invalidateblock", &tip]);
    f.too_early(&hex);
    f.r.cli(&["reconsiderblock", &tip]);
    f.mine_it(&hex).unwrap();
    assert_eq!(f.tip(), named);
    let tx: Value = serde_json::from_str(&f.r.cli(&["decoderawtransaction", &hex])).unwrap();
    let txid = tx["txid"].as_str().unwrap().to_owned();
    assert_eq!(f.sats_at(&txid, &f.to), 100_000 - 402);
}

/// Only the rested coin is spent; the young one stays.
#[test]
#[ignore = "needs Bitcoin Core"]
fn regtest_rest_heir_young_coin_stays() {
    let Some(mut f) = Fx::new("rest-young", ESTATE, 7, Delta::Blocks(DELTA)) else {
        return;
    };
    f.fund("0.00100000");
    f.mine(142);
    f.fund("0.00050000");
    f.read();
    let (mut send, v) = f.send_as(ALL, 1, None);
    let lines = &v.signers.as_ref().unwrap().choices[1].lines;
    assert_eq!(
        lines[0],
        "Rested long enough: 1 of 2 sums, 0.00100000 sBTC."
    );
    assert_eq!(Fx::block_in(&lines[1]), f.tip() + 144);
    assert_eq!(v.review.unwrap().inputs, 1);
    let psbt = f.save(&mut send, "rest-young");
    let hex = f.sign(&psbt, &[5], "rest-heir").unwrap();
    assert_eq!(f.refused(&hex), None);
    f.mine_it(&hex).unwrap();
    f.read();
    let v = f.view(&SendModel::new());
    assert_eq!(v.from[0].confirmed, 50_000);
}

/// A block undone after the Build: Core refuses, the Review says so; the block back: accepted.
#[test]
#[ignore = "needs Bitcoin Core"]
fn regtest_rest_heir_undone_block() {
    let Some(mut f) = Fx::new("rest-undone", ESTATE, 7, Delta::Blocks(DELTA)) else {
        return;
    };
    f.fund("0.00100000");
    f.mine(143);
    f.read();
    let (mut send, _) = f.send_as(ALL, 1, None);
    let psbt = f.save(&mut send, "rest-undone");
    let hex = f.sign(&psbt, &[5], "rest-heir").unwrap();
    assert_eq!(f.refused(&hex), None);
    let named = f.tip() + 1;
    let tip = f.r.cli(&["getbestblockhash"]);
    f.r.cli(&["invalidateblock", &tip]);
    assert_eq!(f.refused(&hex).as_deref(), Some("non-BIP68-final"));
    f.read();
    let above = f.view(&send).review.unwrap().above.unwrap();
    assert!(
        above.starts_with("Bitcoin Core undid blocks after "),
        "{above}"
    );
    assert_eq!(Fx::block_in(&above), named);
    f.r.cli(&["reconsiderblock", &tip]);
    f.read();
    assert_eq!(f.view(&send).review.unwrap().above, None);
    assert_eq!(f.refused(&hex), None);
}

/// A part payment: the change rests again. Then the co-signers move a rested coin first, and the
/// heir's payment of it is refused.
#[test]
#[ignore = "needs Bitcoin Core"]
fn regtest_rest_heir_change_and_moved() {
    let Some(mut f) = Fx::new("rest-change", ESTATE, 7, Delta::Blocks(DELTA)) else {
        return;
    };
    f.fund("0.00100000");
    f.mine(143);
    f.read();
    let (mut send, v) = f.send_as(ALL, 1, Some("0.0004"));
    let review = v.review.clone().unwrap_or_else(|| panic!("{v:#?}"));
    let change = review.outputs.iter().find(|o| o.change).unwrap().sats;
    assert!(
        review.lines.iter().any(|l| l.starts_with(&format!(
            "If you sign as the heir whose money must rest {}: the change, {}, starts to rest again",
            format::wait_text(144),
            refugium_view::balance::sbtc(change)
        ))),
        "{review:#?}"
    );
    let psbt = f.save(&mut send, "rest-part");
    let hex = f.sign(&psbt, &[5], "rest-heir").unwrap();
    assert_eq!(f.refused(&hex), None);
    f.mine_it(&hex).unwrap();
    f.read();
    // The change has one confirmation: nothing has rested.
    let mut again = SendModel::new();
    let from = f.view(&again).from;
    assert_eq!((from.len(), from[0].confirmed), (1, change));
    assert!(again.choose_from(&f.b, &f.s.m, &f.s.node, 0));
    let rest = f.view(&again).signers.unwrap().choices[1].clone();
    assert_eq!(Fx::block_in(rest.off.as_deref().unwrap()), f.tip() + 144);
    assert!(!again.choose_signer(&f.b, &f.s.m, &f.s.node, 1));

    // The change has rested in its turn; the heir signs, and the co-signers are first.
    f.mine(143);
    f.read();
    // The change went to the epoch that takes deposits now.
    let next = "member (1, 0)";
    let (mut hers, _) = f.send_as(next, 1, None);
    let hers = f.save(&mut hers, "rest-hers");
    let hers = f.sign(&hers, &[5], "rest-heir-2").unwrap();
    assert_eq!(f.refused(&hers), None);
    let (mut theirs, _) = f.send(next, None);
    let theirs = f.save(&mut theirs, "rest-theirs");
    let theirs = f.sign(&theirs, &[1, 2, 3], "co-signers").unwrap();
    f.mine_it(&theirs).unwrap();
    assert_eq!(f.refused(&hers).as_deref(), Some("missing-inputs"));
    let sent = f.r.try_cli(&["sendrawtransaction", &hers]).unwrap_err();
    assert!(sent.contains("bad-txns-inputs-missingorspent"), "{sent}");
}

/// Two heirs with two waits, and a date heir whose date is reached: every choice is signed by the
/// heirs the Review names and by no other, and is mined in the first block the screen names.
#[test]
#[ignore = "needs Bitcoin Core"]
fn regtest_rest_two_heirs_and_a_date() {
    let Some(mut f) = Fx::new("rest-two", TWO_RESTS, 4, Delta::Blocks(DELTA)) else {
        return;
    };
    f.mine_to(u64::from(f.h0));
    f.fund("0.00100000");
    let confirmed = f.tip();
    // (choice, wait, the seats that sign it alone, those that cannot)
    f.read();
    for (choice, wait) in [(1, 9), (2, 20)] {
        let (on, line) = f.first_line(choice);
        assert!(!on);
        assert_eq!(Fx::block_in(&line), confirmed + wait);
    }
    f.mine(8);
    f.read();
    assert!(f.first_line(1).0 && !f.first_line(2).0);
    let (mut nine, v) = f.send_as(ALL, 1, None);
    let not_signed = v.review.unwrap().not_signed;
    assert!(!not_signed.contains("20 blocks"), "{not_signed}");
    let nine = f.save(&mut nine, "rest-nine");
    assert_eq!(f.decode(&nine)["tx"]["locktime"], json!(0));
    let first = f.sign(&nine, &[1], "nine-first").unwrap();
    assert!(f.sign(&nine, &[2], "nine-second").is_none());
    assert!(f.sign(&nine, &[3], "nine-date").is_none());
    assert_eq!(f.refused(&first), None);

    // Today's payment serves the date heir, and neither of the two.
    let (mut today, v) = f.send(ALL, None);
    let label = v.signers.unwrap().choices[0].label.clone();
    assert!(
        label.contains(", or the heir whose lock at block "),
        "{label}"
    );
    let today = f.save(&mut today, "rest-today");
    assert_eq!(f.decode(&today)["tx"]["locktime"], json!(f.h0));
    let dated = f.sign(&today, &[3], "today-date").unwrap();
    assert_eq!(f.refused(&dated), None);
    assert!(f.sign(&today, &[1], "today-first").is_none());
    assert!(f.sign(&today, &[2], "today-second").is_none());

    f.mine(11);
    f.read();
    let (mut twenty, v) = f.send_as(ALL, 2, Some("0.0004"));
    let review = v.review.unwrap();
    for wait in ["9 blocks (", "20 blocks ("] {
        assert!(review.not_signed.contains(wait), "{}", review.not_signed);
        assert!(
            review
                .lines
                .iter()
                .any(|l| l.starts_with("If you sign as an heir ") && l.contains(wait)),
            "{review:#?}"
        );
    }
    let twenty = f.save(&mut twenty, "rest-twenty");
    assert!(f.sign(&twenty, &[1], "twenty-first").is_some());
    assert!(f.sign(&twenty, &[0], "twenty-owner").is_some());
    assert!(f.sign(&twenty, &[3], "twenty-date").is_none());
    let hex = f.sign(&twenty, &[2], "twenty-second").unwrap();
    let tip = f.r.cli(&["getbestblockhash"]);
    f.r.cli(&["invalidateblock", &tip]);
    f.too_early(&hex);
    f.r.cli(&["reconsiderblock", &tip]);
    f.mine_it(&hex).unwrap();
    assert_eq!(f.tip(), confirmed + 20);
}
