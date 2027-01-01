//! Send for an heir whose money must rest (`SPEC_heir_send_restore` sections 3 and 5; rows
//! `rp_*` of its section 8.1). The wallets are the kits' published test family (signet) at tip
//! 331,300: Estate (3-of-5, one heir after 65,535 blocks, one at block 1,260,000) and Family 2of3.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod balance_support;
mod send_support;
mod watch_support;
mod support {
    #[allow(dead_code)]
    pub mod family;
}

use std::path::Path;
use std::str::FromStr;
use std::sync::OnceLock;

use balance_support::*;
use mr_codec::api::WatchDescriptor;
use refugium_node::core::Method;
use refugium_node::fake::ScriptedCore;
use refugium_node::node::Node;
use refugium_view::balance::BalanceModel;
use refugium_view::create::SaveResult;
use refugium_view::dashboard::format::{Dating, Tip, wait_text, when};
use refugium_view::restore::RestoreModel;
use refugium_view::send::{SendModel, SendView, SignerChoice};
use send_support::*;
use serde_json::{Value, json};
use support::family::LINES;
use watch_support::*;

const TIP: u64 = 331_300;
const W: u64 = 65_535;
const ESTATE: usize = 2;
const FAMILY: usize = 1;
const W_TEXT: &str = "65,535 blocks (409 to 501 days)";
const REST: &str = "An heir whose money must rest 65,535 blocks (409 to 501 days), alone";
const EVERYTHING: &str = "Send everything from this wallet";
const EVERYTHING_RESTED: &str = "Send everything that has rested";
const NO_MONEY: &str = "This wallet holds no confirmed money now. Nothing was built.";
const CANNOT_SIGN: &str = "Whoever can spend only after the money has rested cannot sign this PSBT. If that is you, do not save it: find the line with your waiting time under \"Who will sign?\". If you can choose it, choose it and build again. If it is off, the line says why.";
const ISMINE_RESTED: &str = "This address belongs to this Refugium. Money you pay there follows the rules of the wallet it goes to: a waiting time there starts from the beginning, and a date there that has not come still holds. To have the money for yourself, pay an address of a new wallet that is only yours.";
/// What Send's check of the PSBT's bytes says (T-VM-35).
const CHECK_FAILED: &str = refugium_view::variants::PSBT_CHECK_FAILED;

/// What `mr export` gives of the family's card at tip 331,300.
fn family() -> Vec<WatchDescriptor> {
    use mr_codec::api::{ExportRequest, KeyRequest, ScriptedIo, SeatCheckRequest};
    static ALL: OnceLock<Vec<WatchDescriptor>> = OnceLock::new();
    ALL.get_or_init(|| {
        big(|| {
            let req = ExportRequest {
                card: LINES[8..12].iter().map(|l| (*l).to_owned()).collect(),
                keys: KeyRequest {
                    keys: (0..8).map(|i| format!("@{i}={}", LINES[i])).collect(),
                    ..Default::default()
                },
                seat_checks: SeatCheckRequest {
                    seat_check: LINES[13..21]
                        .iter()
                        .map(|c| mr_codec::seatcheck::parse(c).unwrap())
                        .collect(),
                },
                height: Some(u32::try_from(TIP).unwrap()),
                time: Some(1_797_805_524),
                ..Default::default()
            };
            mr_codec::api::export(req, mr_codec::Network::Signet, &mut ScriptedIo::new(""))
                .result
                .unwrap()
                .1
        })
    })
    .clone()
}

/// The receive descriptor of wallet (`k`, 0) in `all`.
fn receive(all: &[WatchDescriptor], k: usize) -> String {
    let shape = format!("; shape {k} (id ");
    all.iter()
        .find(|w| !w.change && w.label.starts_with("member (0, 0) ") && w.label.contains(&shape))
        .unwrap()
        .descriptor
        .clone()
}

fn when_block(block: u64, tip: u64) -> String {
    let tip = Tip {
        height: i64::try_from(tip).unwrap(),
        time: i64::try_from(TIP_TIME).unwrap(),
    };
    when(i64::try_from(block).unwrap(), Dating::Live(tip))
}

fn none_rested(block: u64) -> String {
    let when = when_block(block, TIP);
    format!("No sum has rested long enough yet. The first one can be paid from {when}.")
}

/// A coin of the From wallet: its number, amount and confirmations.
type Coin = (u64, &'static str, u64);

struct Rig {
    s: SendModel,
    b: BalanceModel,
    m: RestoreModel,
    node: Node,
    sc: ScriptedCore,
    tip: u64,
}

fn outs(parent: &str, coins: &[Coin]) -> Vec<String> {
    coins
        .iter()
        .map(|(n, amount, conf)| out(*n, 0, amount, *conf, &[parent]))
        .collect()
}

impl Rig {
    fn new(descs: Vec<WatchDescriptor>, outputs: &[String]) -> Rig {
        let (s, b, m, node, sc) = watching_set(descs, outputs);
        let mut r = Rig {
            s,
            b,
            m,
            node,
            sc,
            tip: TIP,
        };
        r.read(outputs);
        r
    }

    /// Estate's wallet of epoch 0 with `coins`, chosen in From.
    fn estate(coins: &[Coin]) -> Rig {
        let all = family();
        let parent = receive(&all, ESTATE);
        let mut r = Rig::new(all, &outs(&parent, coins));
        r.from(ESTATE);
        r
    }

    /// A Balance read at the rig's tip that finds `outputs`.
    fn read(&mut self, outputs: &[String]) {
        script_read(
            &self.sc,
            self.tip,
            &unspent(outputs),
            &balances("0.00000000", "0.00000000"),
        );
        read(&mut self.b, &self.m, &mut self.node, &self.sc).unwrap();
        self.sc.clear();
    }

    fn read_estate(&mut self, coins: &[Coin]) {
        self.read(&outs(&receive(&family(), ESTATE), coins));
    }

    fn from(&mut self, k: usize) {
        let shape = format!("; shape {k} (id ");
        let v = self.view();
        let i = v
            .from
            .iter()
            .position(|f| f.label.contains(&shape))
            .unwrap_or_else(|| panic!("{v:#?}"));
        assert!(self.s.choose_from(&self.b, &self.m, &self.node, i));
    }

    fn view(&self) -> SendView {
        view(&self.s, &self.b, &self.m, &self.node)
    }

    fn choices(&self) -> Vec<SignerChoice> {
        self.view().signers.expect("Who will sign?").choices
    }

    fn choose(&mut self, i: usize) -> bool {
        self.s.choose_signer(&self.b, &self.m, &self.node, i)
    }

    /// Pay to and Fee rate, and everything.
    fn fill(&mut self) {
        assert!(!self.s.edit_pay_to(PAY));
        assert!(!self.s.edit_fee("2"));
        self.s.set_everything(true);
    }

    /// Script a Build whose `listunspent` is `list` and whose PSBT is `p`, and run it.
    fn build(&mut self, list: &[String], p: &Psbt, ismine: bool) {
        self.sc
            .reply(Method::GetBlockchainInfo, tip_reply(self.tip, TIP_TIME));
        script_validate(&self.sc, PAY, true);
        script_addressinfo(&self.sc, PAY, ismine);
        if p.change.is_some() {
            script_change(&self.sc, 0);
        }
        script_unspent(&self.sc, list);
        p.script(&self.sc);
        self.press();
    }

    fn press(&mut self) {
        build(
            &mut self.s,
            &self.b,
            &self.m,
            &mut self.node,
            &self.sc,
            &change_api(),
        )
        .unwrap();
    }

    fn funded(&self) -> bool {
        self.sc.events().iter().any(|e| {
            matches!(
                e,
                refugium_node::fake::Event::NamedCall {
                    method: Method::WalletCreateFundedPsbt,
                    ..
                }
            )
        })
    }
}

/// Core's PSBT: its inputs (number, amount, sequence), Pay to's amount, the change, the
/// transaction's version and locktime. The fee is what is left.
#[derive(Clone)]
struct Psbt {
    inputs: Vec<(u64, &'static str, u32)>,
    paid: &'static str,
    change: Option<&'static str>,
    version: i32,
    locktime: u32,
    /// The inputs' script, when it is not [`coin_script`].
    script: Option<bitcoin::ScriptBuf>,
}

/// One input of 0.30000000 sBTC, all of it paid, 402 satoshis of fee.
fn one(sequence: u32) -> Psbt {
    Psbt {
        inputs: vec![(1, "0.30000000", sequence)],
        paid: "0.29999598",
        change: None,
        version: 2,
        locktime: 0,
        script: None,
    }
}

const TODAY: u32 = 0xffff_fffd;

impl Psbt {
    fn script(&self, sc: &ScriptedCore) {
        self.script_to(sc, PAY);
    }

    fn script_to(&self, sc: &ScriptedCore, to: &str) {
        let change = addr(1, 0);
        let mut outputs = vec![(to, self.paid)];
        outputs.extend(self.change.map(|c| (change.as_str(), c)));
        let amounts: Vec<&str> = self.inputs.iter().map(|i| i.1).collect();
        let vin: Vec<(String, u32)> = self.inputs.iter().map(|i| (txid(i.0), 0)).collect();
        let sum = |v: &[&str]| -> u64 { v.iter().map(|a| sats_of(a)).sum() };
        let out: Vec<&str> = outputs.iter().map(|o| o.1).collect();
        let fee = refugium_view::send::amount_string(sum(&amounts) - sum(&out));
        let ins: Vec<u64> = amounts.iter().map(|a| sats_of(a)).collect();
        let pay: Vec<(&str, u64)> = outputs.iter().map(|(a, v)| (*a, sats_of(v))).collect();
        let mut p = bitcoin::Psbt::deserialize(&psbt_bytes(&vin, &ins, &pay, &[])).unwrap();
        p.unsigned_tx.version = bitcoin::transaction::Version(self.version);
        p.unsigned_tx.lock_time = bitcoin::absolute::LockTime::from_consensus(self.locktime);
        for ((txin, input), i) in p
            .unsigned_tx
            .input
            .iter_mut()
            .zip(&mut p.inputs)
            .zip(&self.inputs)
        {
            txin.sequence = bitcoin::Sequence(i.2);
            if let Some(s) = &self.script {
                input.witness_utxo.as_mut().unwrap().script_pubkey = s.clone();
            }
        }
        let changepos = if self.change.is_some() { 1 } else { -1 };
        script_funded_psbt(sc, &fee, changepos, &p.serialize());
        script_decode_vin(sc, &vin, &outputs, &amounts, &fee, None);
    }
}

fn estate_outs(coins: &[Coin]) -> Vec<String> {
    outs(&receive(&family(), ESTATE), coins)
}

/// A wallet of one owner and two heirs, after 9 and after 20 blocks.
fn two_waits(coins: &[Coin]) -> (Rig, String) {
    let key = |i: usize| LINES[21 + i].split_once('=').unwrap().1;
    let desc = |chain: u32| {
        format!(
            "wsh(or_d(pk({}/{chain}/*),or_i(and_v(v:pkh({}/{chain}/*),older(9)),and_v(v:pkh({}/{chain}/*),older(20)))))",
            key(0),
            key(1),
            key(2)
        )
    };
    let label = "member (0, 0) [card 0af3092e]: chain 0, change chain 1; @0 any time; @1 after 9 blocks; @2 after 20 blocks; shape 0 (id 41a87051)";
    let descs = vec![wd(label, &desc(0), false), wd("", &desc(1), true)];
    let list = outs(&desc(0), coins);
    let mut r = Rig::new(descs, &list);
    assert!(r.s.choose_from(&r.b, &r.m, &r.node, 0));
    (r, desc(0))
}

#[test]
fn rp_chooser_shown_only_with_rest_path() {
    let r = Rig::estate(&[(1, "0.30000000", W)]);
    let signers = r.view().signers.expect("Estate has a rest path");
    assert_eq!(signers.heading, "Who will sign?");
    let labels: Vec<&str> = signers.choices.iter().map(|c| c.label.as_str()).collect();
    assert_eq!(labels, ["Those who can spend at any time: 3-of-5", REST]);
    assert!(signers.choices[0].chosen && !signers.choices[1].chosen);
    assert_eq!(signers.choices[0].off, None);
    assert!(signers.choices[0].lines.is_empty());

    let all = family();
    let list = outs(&receive(&all, FAMILY), &[(1, "0.30000000", W)]);
    let mut r = Rig::new(all, &list);
    assert_eq!(r.view().signers, None, "no wallet chosen");
    r.from(FAMILY);
    assert_eq!(r.view().signers, None);
    assert!(!r.choose(0) && !r.choose(1));
}

/// The date heir's height is reached: today's payment names her too.
#[test]
fn rp_chooser_names_a_reached_date() {
    let mut r = Rig::estate(&[(1, "0.30000000", W)]);
    for (tip, label) in [
        (1_259_999, "Those who can spend at any time: 3-of-5"),
        (
            1_260_000,
            "Those who can spend at any time: 3-of-5, or the heir whose lock at block 1,260,000 is reached",
        ),
    ] {
        r.tip = tip;
        r.read_estate(&[(1, "0.30000000", W)]);
        assert_eq!(r.choices()[0].label, label);
    }
}

#[test]
fn rp_chooser_lines() {
    let r = Rig::estate(&[
        (1, "0.10000000", 10),
        (2, "0.30000000", W),
        (3, "0.20000000", W - 1),
        (4, "0.50000000", 0),
    ]);
    let rest = &r.choices()[1];
    assert_eq!(rest.off, None);
    assert_eq!(
        rest.lines,
        [
            "Rested long enough: 1 of 3 sums, 0.30000000 sBTC.".to_owned(),
            format!("0.20000000 sBTC rests until {}.", when_block(331_302, TIP)),
            format!("0.10000000 sBTC rests until {}.", when_block(396_826, TIP)),
        ]
    );
    assert!(rest.lines[1].contains("block 331,302, estimated between "));
}

#[test]
fn rp_chooser_many() {
    // Coin 0 has rested; the others open one block after another, one opening block twice.
    let coins = |n: u64| -> Vec<Coin> {
        let mut v = vec![(100, "0.30000000", W), (101, "0.01000000", W - 1)];
        v.extend((1..=n).map(|i| (i, "0.01000000", W - i)));
        v
    };
    let lines = |n: u64| Rig::estate(&coins(n)).choices()[1].lines.clone();
    let eleven = lines(11);
    assert_eq!(eleven.len(), 12, "{eleven:#?}");
    assert!(eleven[1].starts_with("0.02000000 sBTC rests until block 331,302, "));
    assert!(eleven[11].starts_with("0.01000000 sBTC rests until block 331,312, "));
    let twelve = lines(12);
    assert_eq!(twelve.len(), 12, "{twelve:#?}");
    assert!(twelve[10].starts_with("0.01000000 sBTC rests until block 331,311, "));
    assert_eq!(
        twelve[11],
        format!(
            "2 more sums, 0.02000000 sBTC together, rest longer. The last one rests until {}.",
            when_block(331_313, TIP)
        )
    );
}

#[test]
fn rp_none_rested_not_choosable() {
    let mut r = Rig::estate(&[(1, "0.30000000", W - 1)]);
    let line = none_rested(331_302);
    let rest = r.choices()[1].clone();
    assert_eq!(rest.off, Some(line.clone()));
    assert_eq!(rest.lines[0], line);
    assert!(!r.choose(1));
    assert!(r.choices()[0].chosen);
    assert!(!r.choose(2), "no such choice");
}

#[test]
fn rp_amount_is_the_rested_sum() {
    let mut r = Rig::estate(&[(1, "0.30000000", W), (2, "0.10000000", 5)]);
    assert!(!r.s.edit_pay_to(PAY));
    assert!(!r.s.edit_fee("2"));
    assert!(!r.s.edit_amount("0.35"));
    assert_eq!(r.view().amount.refusal, None);
    assert!(r.view().build.enabled);
    assert_eq!(r.view().everything_label, EVERYTHING);
    assert!(r.choose(1));
    let v = r.view();
    assert_eq!(v.amount.refusal, Some(amount_refused("0.30000000")));
    assert!(!v.build.enabled);
    assert_eq!(v.everything_label, EVERYTHING_RESTED);
    assert!(!r.s.edit_amount("0.3"));
    assert_eq!(r.view().amount.refusal, None);
    assert!(r.view().build.enabled);
}

/// Blocks undone after the choice was made: nothing has rested, and Amount names no sum of zero.
#[test]
fn rp_amount_with_nothing_rested() {
    let mut r = Rig::estate(&[(1, "0.30000000", W)]);
    assert!(r.choose(1));
    assert!(!r.s.edit_pay_to(PAY));
    assert!(!r.s.edit_fee("2"));
    assert!(!r.s.edit_amount("0.1"));
    assert!(r.view().build.enabled);
    r.read_estate(&[(1, "0.30000000", W - 1)]);
    let v = r.view();
    assert_eq!(v.amount.refusal, None);
    assert!(!v.build.enabled);
    assert_eq!(v.build.reason, Some(none_rested(331_302)));
}

#[test]
fn rp_build_call() {
    let coins = [(1, "0.30000000", W), (2, "0.10000000", W - 1)];
    for tip in [TIP, 1_260_000] {
        let mut r = Rig::estate(&coins);
        r.tip = tip;
        r.read_estate(&coins);
        assert!(r.choose(1));
        r.fill();
        r.build(&estate_outs(&coins), &one(65_535), false);
        let (_, params) = funded_call(&r.sc);
        assert_eq!(
            params["inputs"],
            json!([{ "txid": txid(1), "vout": 0, "sequence": 65_535 }])
        );
        assert_eq!(params["locktime"], json!(0), "tip {tip}");
        assert_eq!(params["outputs"], json!([{ PAY: "0.30000000" }]));
        assert_eq!(params["options"]["replaceable"], json!(true));
        assert!(r.view().review.is_some(), "{:#?}", r.view().result);
    }
}

#[test]
fn rp_build_none_left() {
    let family = family();
    let other = out(9, 0, "0.90000000", W, &[&receive(&family, FAMILY)]);
    let young = estate_outs(&[(2, "0.10000000", 7), (3, "0.10000000", 90)]);
    let mut young_and_other = young.clone();
    young_and_other.push(other.clone());
    for (list, line) in [
        (young, none_rested(TIP - 90 + 1 + W)),
        (young_and_other, none_rested(TIP - 90 + 1 + W)),
        (Vec::new(), NO_MONEY.to_owned()),
        (vec![other], NO_MONEY.to_owned()),
    ] {
        let mut r = Rig::estate(&[(1, "0.30000000", W)]);
        assert!(r.choose(1));
        r.fill();
        r.build(&list, &one(65_535), false);
        assert_eq!(r.view().result, std::slice::from_ref(&line));
        assert!(r.view().review.is_none());
        assert!(!r.funded(), "{line}");
    }
}

/// Build finds less rested money than Amount: Amount's refusal with that sum.
#[test]
fn rp_build_sum_changed() {
    let mut r = Rig::estate(&[(1, "0.30000000", W), (2, "0.10000000", W)]);
    assert!(r.choose(1));
    assert!(!r.s.edit_pay_to(PAY));
    assert!(!r.s.edit_fee("2"));
    assert!(!r.s.edit_amount("0.35"));
    let p = Psbt {
        change: Some("0.00000001"),
        ..one(65_535)
    };
    let now = estate_outs(&[(1, "0.30000000", W), (2, "0.10000000", 3)]);
    r.build(&now, &p, false);
    assert_eq!(r.view().amount.refusal, Some(amount_refused("0.30000000")));
    assert!(!r.funded());
    // Under today's payment that sum does not bind.
    assert!(r.choose(0));
    assert_eq!(r.view().amount.refusal, None);
}

#[test]
fn rp_bytes_check_sequence() {
    let coins = [(1, "0.30000000", W), (2, "0.10000000", W + 5)];
    let two = |a: u32, b: u32| Psbt {
        inputs: vec![(1, "0.30000000", a), (2, "0.10000000", b)],
        paid: "0.39999598",
        ..one(0)
    };
    let run = |choice: usize, p: &Psbt| -> Vec<String> {
        let mut r = Rig::estate(&coins);
        assert!(r.choose(choice));
        r.fill();
        r.build(&estate_outs(&coins), p, false);
        let v = r.view();
        assert_eq!(v.review.is_none(), v.save_label.is_none());
        assert_eq!(v.review.is_none(), r.s.psbt(&r.b, &r.m, &r.node).is_none());
        v.result
    };
    let version = |version: i32, p: Psbt| Psbt { version, ..p };
    let failed = [CHECK_FAILED.to_owned()];
    assert!(run(1, &two(65_535, 65_535)).is_empty());
    assert_eq!(run(1, &two(65_534, 65_534)), failed);
    assert_eq!(run(1, &two(TODAY, TODAY)), failed);
    assert_eq!(run(1, &two(65_535, TODAY)), failed);
    assert_eq!(run(1, &two(65_535, 65_534)), failed);
    assert_eq!(run(1, &version(1, two(65_535, 65_535))), failed);
    let locktime = Psbt {
        locktime: 5,
        ..two(65_535, 65_535)
    };
    assert_eq!(run(1, &locktime), failed);
    assert!(run(0, &two(TODAY, TODAY)).is_empty());
    assert_eq!(run(0, &two(65_535, 65_535)), failed);
    assert_eq!(run(0, &two(TODAY, 65_535)), failed);
}

/// Every fault put into the PSBT alone, and then into Core's account of it too, is refused: the check
/// judges the bytes that are saved, against what was asked.
#[test]
fn rp_bytes_check_every_fault() {
    use bitcoin::{Amount, Psbt as Bytes, Sequence, absolute::LockTime, transaction::Version};
    type Fault = fn(&mut Bytes);
    let coins = [
        (1, "0.30000000", W),
        (2, "0.10000000", W + 5),
        (3, "0.20000000", W - 1),
    ];
    let run = |fault: Fault, both: bool| {
        let mut r = Rig::estate(&coins);
        assert!(r.choose(1));
        r.fill();
        r.s.set_everything(false);
        assert!(!r.s.edit_amount("0.1"));
        r.sc.reply(Method::GetBlockchainInfo, tip_reply(TIP, TIP_TIME));
        script_validate(&r.sc, PAY, true);
        script_addressinfo(&r.sc, PAY, false);
        script_change(&r.sc, 0);
        script_unspent(&r.sc, &estate_outs(&coins));
        let honest = |sequence| {
            let vin = [(txid(1), 0), (txid(2), 0)];
            let pay = [(PAY, 10_000_000), (&addr(1, 0) as &str, 29_999_598)];
            let bytes = psbt_bytes(&vin, &[30_000_000, 10_000_000], &pay, &[]);
            let mut p = Bytes::deserialize(&bytes).unwrap();
            for i in &mut p.unsigned_tx.input {
                i.sequence = Sequence(sequence);
            }
            p
        };
        let mut p = honest(65_535);
        fault(&mut p);
        let told = if both { p.clone() } else { honest(65_535) };
        let vin: Vec<(String, u32)> = told
            .unsigned_tx
            .input
            .iter()
            .map(|i| (i.previous_output.txid.to_string(), i.previous_output.vout))
            .collect();
        let name = |s: &bitcoin::Script| {
            bitcoin::Address::from_script(s, bitcoin::Network::Signet)
                .unwrap()
                .to_string()
        };
        let text = refugium_view::send::amount_string;
        let outputs: Vec<(String, String)> = told
            .unsigned_tx
            .output
            .iter()
            .map(|o| (name(&o.script_pubkey), text(o.value.to_sat())))
            .collect();
        let outputs: Vec<(&str, &str)> = outputs.iter().map(|(a, v)| (&a[..], &v[..])).collect();
        let sats: Vec<u64> = told
            .inputs
            .iter()
            .map(|i| i.witness_utxo.as_ref().unwrap().value.to_sat())
            .collect();
        let paid: u64 = told
            .unsigned_tx
            .output
            .iter()
            .map(|o| o.value.to_sat())
            .sum();
        let fee = text(sats.iter().sum::<u64>().saturating_sub(paid));
        let amounts: Vec<String> = sats.iter().map(|a| text(*a)).collect();
        let amounts: Vec<&str> = amounts.iter().map(String::as_str).collect();
        let change = if outputs.len() > 1 { 1 } else { -1 };
        script_funded_psbt(&r.sc, &fee, change, &p.serialize());
        script_decode_vin(&r.sc, &vin, &outputs, &amounts, &fee, None);
        r.press();
        let v = r.view();
        let kept = r.s.psbt(&r.b, &r.m, &r.node).map(<[u8]>::to_vec);
        assert_eq!(v.review.is_some(), kept.is_some());
        assert_eq!(v.review.is_some(), v.save_label.is_some());
        (v.result, kept, p.serialize())
    };
    let (result, kept, bytes) = run(|_| {}, true);
    assert_eq!((result, kept), (Vec::new(), Some(bytes)));
    let faults: [(&str, Fault); 14] = [
        ("version 1", |p| p.unsigned_tx.version = Version::ONE),
        ("version 3", |p| p.unsigned_tx.version = Version(3)),
        ("first sequence", |p| {
            p.unsigned_tx.input[0].sequence = Sequence(TODAY);
        }),
        ("last sequence", |p| {
            p.unsigned_tx.input[1].sequence = Sequence(65_534);
        }),
        // BIP 68: the same count in units of 512 seconds, and with the lock turned off.
        ("time units", |p| {
            p.unsigned_tx.input[1].sequence = Sequence(1 << 22 | 65_535);
        }),
        ("lock off", |p| {
            p.unsigned_tx.input[1].sequence = Sequence(1 << 31 | 65_535);
        }),
        ("locktime", |p| {
            p.unsigned_tx.lock_time = LockTime::from_consensus(u32::try_from(TIP).unwrap());
        }),
        ("a coin that has not rested", |p| {
            p.unsigned_tx.input[1].previous_output.txid = txid(3).parse().unwrap();
            p.inputs[1].witness_utxo.as_mut().unwrap().value = Amount::from_sat(20_000_000);
            p.unsigned_tx.output[1].value = Amount::from_sat(39_999_598);
        }),
        ("a coin left out", |p| {
            p.unsigned_tx.input.pop();
            p.inputs.pop();
            p.unsigned_tx.output[1].value = Amount::from_sat(19_999_598);
        }),
        ("an input's amount", |p| {
            p.inputs[0].witness_utxo.as_mut().unwrap().value = Amount::from_sat(30_000_001);
        }),
        ("the amount paid", |p| {
            p.unsigned_tx.output[0].value = Amount::from_sat(9_999_999);
        }),
        ("the address paid", |p| {
            p.unsigned_tx.output[0].script_pubkey = p.unsigned_tx.output[1].script_pubkey.clone();
        }),
        ("the change's address", |p| {
            p.unsigned_tx.output[1].script_pubkey = p.unsigned_tx.output[0].script_pubkey.clone();
        }),
        ("a third output", |p| {
            let mut more = p.unsigned_tx.output[1].clone();
            more.value = Amount::from_sat(1_000);
            p.unsigned_tx.output[1].value -= Amount::from_sat(1_000);
            p.unsigned_tx.output.push(more);
            p.outputs.push(Default::default());
        }),
    ];
    let failed = (vec![CHECK_FAILED.to_owned()], None);
    for (name, fault) in faults {
        for both in [false, true] {
            let (result, kept, _) = run(fault, both);
            assert_eq!((result, kept), failed, "{name}, told: {both}");
        }
    }
    // The change is less by what the fee is more: only Core's account can show it, so the bytes
    // alone are refused, and an account that agrees is shown as the fee it is.
    let fee: Fault = |p| p.unsigned_tx.output[1].value = Amount::from_sat(19_999_598);
    let (result, kept, _) = run(fee, false);
    assert_eq!((result, kept), failed);
    assert!(run(fee, true).1.is_some());
}

fn part() -> Psbt {
    Psbt {
        paid: "0.10000000",
        change: Some("0.19999598"),
        ..one(65_535)
    }
}

/// The Review's lines, with the coin's own descriptor, so that the paid rate can be planned.
#[test]
fn rp_review_lines() {
    let parent = receive(&family(), ESTATE);
    let definite = miniscript::Descriptor::<miniscript::DescriptorPublicKey>::from_str(&parent)
        .unwrap()
        .derive_at_index(0)
        .unwrap();
    let script = definite.script_pubkey();
    let list = [out_desc(
        1,
        0,
        "0.30000000",
        W,
        &[&parent],
        Some(&definite.to_string()),
    )
    .replace(&coin_script().to_hex_string(), &script.to_hex_string())];
    let mut r = Rig::new(family(), &list);
    r.from(ESTATE);
    assert!(r.choose(1));
    r.fill();
    r.s.set_everything(false);
    assert!(!r.s.edit_amount("0.1"));
    let p = Psbt {
        script: Some(script.clone()),
        change: Some("0.19999500"),
        ..part()
    };
    r.build(&list, &p, false);
    let lines = r
        .view()
        .review
        .unwrap_or_else(|| panic!("{:#?}", r.view()))
        .lines;
    assert_eq!(lines.len(), 6, "{lines:#?}");
    assert_eq!(lines[0], "Inputs: 1, 0.30000000 sBTC");
    assert_eq!(lines[1], format!("{PAY}: 0.10000000 sBTC"));
    assert!(lines[2].starts_with(&format!("{}: 0.19999500 sBTC (Change, ", addr(1, 0))));
    assert!(
        lines[3].starts_with("Fee: 0.00000500 sBTC (2.000 to 2.")
            && lines[3].ends_with(" sat/vB, by the path that signs)"),
        "{}",
        lines[3]
    );
    assert_eq!(
        lines[4],
        format!(
            "If you sign as the heir whose money must rest {W_TEXT}: the change, 0.19999500 sBTC, starts to rest again when this payment confirms. You cannot spend it alone for {W_TEXT} from then. To keep it within your reach, do not save this PSBT: put an address of a new wallet that is only yours in Pay to, tick \"{EVERYTHING_RESTED}\" and build again."
        )
    );
    assert_eq!(
        lines[5],
        format!(
            "Not signed. This PSBT can be signed by an heir whose money must rest {W_TEXT}, alone, or by a path that spends at any time: 3-of-5. Refugium Wallet cannot sign or broadcast in this version."
        )
    );
    // Everything: no change, no such line. A fee above a tenth is said before it.
    r.sc.clear();
    r.s.set_everything(true);
    let p = Psbt {
        paid: "0.20000000",
        script: Some(script),
        ..one(65_535)
    };
    r.build(&list, &p, false);
    let lines = r.view().review.unwrap().lines;
    assert_eq!(lines.len(), 5, "{lines:#?}");
    assert_eq!(lines[3], FEE_WARNING);
    assert!(lines[4].starts_with("Not signed. This PSBT can be signed by an heir "));
}

#[test]
fn rp_review_names_every_rest_heir() {
    let (nine, twenty) = (wait_text(9), wait_text(20));
    let by = |w: &str| format!("by an heir whose money must rest {w}, alone, or ");
    let new_wallet = format!(
        "To keep it within your reach, do not save this PSBT: put an address of a new wallet that is only yours in Pay to, tick \"{EVERYTHING_RESTED}\" and build again."
    );
    for (choice, sequence, rests, change) in [
        (
            1,
            9,
            by(&nine),
            format!(
                "If you sign as the heir whose money must rest {nine}: the change, 0.19999598 sBTC, starts to rest again when this payment confirms. You cannot spend it alone for {nine} from then. {new_wallet}"
            ),
        ),
        (
            2,
            20,
            format!("{}{}", by(&nine), by(&twenty)),
            format!(
                "If you sign as an heir whose money must rest {nine}, or {twenty}: the change, 0.19999598 sBTC, starts to rest again when this payment confirms. You cannot spend it alone until it has rested that long again. {new_wallet}"
            ),
        ),
    ] {
        let (mut r, parent) = two_waits(&[(1, "0.30000000", 20)]);
        let labels: Vec<String> = r.choices().into_iter().map(|c| c.label).collect();
        assert_eq!(
            labels[1..],
            [&nine, &twenty].map(|w| format!("An heir whose money must rest {w}, alone"))
        );
        assert!(r.choose(choice));
        r.fill();
        r.s.set_everything(false);
        assert!(!r.s.edit_amount("0.1"));
        let p = Psbt {
            inputs: vec![(1, "0.30000000", sequence)],
            ..part()
        };
        r.build(&outs(&parent, &[(1, "0.30000000", 20)]), &p, false);
        let lines = r
            .view()
            .review
            .unwrap_or_else(|| panic!("{:#?}", r.view()))
            .lines;
        assert_eq!(lines[lines.len() - 2], change);
        assert_eq!(
            lines[lines.len() - 1],
            format!(
                "Not signed. This PSBT can be signed {rests}by a path that spends at any time: @0 any time. Refugium Wallet cannot sign or broadcast in this version."
            )
        );
    }
}

#[test]
fn rp_review_choice1_warns_rest_heir() {
    for confirmations in [W, W - 1] {
        let coins = [(1, "0.30000000", confirmations)];
        let mut r = Rig::estate(&coins);
        r.fill();
        r.build(&estate_outs(&coins), &one(TODAY), false);
        let lines = r.view().review.unwrap().lines;
        assert_eq!(lines[lines.len() - 2], CANNOT_SIGN);
        assert_eq!(lines[lines.len() - 1], not_signed("3-of-5"));
        let off = (confirmations < W).then(|| none_rested(331_302));
        assert_eq!(r.choices()[1].off, off);
    }
    let all = family();
    let list = outs(&receive(&all, FAMILY), &[(1, "0.30000000", W)]);
    let mut r = Rig::new(all, &list);
    r.from(FAMILY);
    r.fill();
    r.build(&list, &one(TODAY), false);
    let lines = r.view().review.unwrap().lines;
    assert!(!lines.contains(&CANNOT_SIGN.to_owned()), "{lines:#?}");
}

/// Estate with one rested coin, everything built for the heir.
fn built_rest() -> Rig {
    let coins = [(1, "0.30000000", W)];
    let mut r = Rig::estate(&coins);
    assert!(r.choose(1));
    r.fill();
    r.build(&estate_outs(&coins), &one(65_535), false);
    assert!(r.view().review.is_some(), "{:#?}", r.view().result);
    r.sc.clear();
    r
}

#[test]
fn rp_choice_change_drops_review() {
    let mut r = built_rest();
    assert!(!r.s.edit_amount("0.2"));
    r.s.set_everything(false);
    r.build(
        &estate_outs(&[(1, "0.30000000", W)]),
        &Psbt {
            paid: "0.20000000",
            change: Some("0.09999598"),
            ..one(65_535)
        },
        false,
    );
    assert!(r.view().review.is_some());
    assert!(r.choose(1), "the same answer again");
    assert!(r.view().review.is_some(), "nothing changed");
    assert!(r.choose(0));
    let v = r.view();
    assert!(v.review.is_none() && v.save_label.is_none());
    assert!(r.s.psbt(&r.b, &r.m, &r.node).is_none());
    assert_eq!(
        (&*v.pay_to.text, &*v.amount.text, &*v.fee.text, v.everything),
        (PAY, "0.2", "2", false)
    );
    r.s.set_everything(true);
    assert!(r.choose(1));
    assert!(r.view().everything, "the tick stays");
}

#[test]
fn rp_choice_stays() {
    let mut r = built_rest();
    r.read_estate(&[(1, "0.30000000", W - 1)]);
    let v = r.view();
    let choices = v.signers.unwrap().choices;
    assert!(choices[1].chosen && !choices[0].chosen);
    assert_eq!(choices[1].off, Some(none_rested(331_302)));
    assert!(!v.build.enabled);
    assert_eq!(v.build.reason, Some(none_rested(331_302)));
    r.read_estate(&[(1, "0.30000000", W)]);
    assert!(r.choices()[1].chosen);
    assert!(r.view().build.enabled);
    // Another From wallet: today's payment; and back: still today's payment.
    let all = family();
    let mut both = estate_outs(&[(1, "0.30000000", W)]);
    both.push(out(2, 0, "0.10000000", W, &[&receive(&all, FAMILY)]));
    r.read(&both);
    r.from(ESTATE);
    assert!(r.choices()[1].chosen, "the same wallet again");
    r.from(FAMILY);
    r.from(ESTATE);
    assert!(r.choices()[0].chosen);
    assert_eq!(r.view().everything_label, EVERYTHING);
    // Send opened again: today's payment.
    assert!(r.choose(1));
    r.s.open_wallet(&r.b, &r.m, &r.node, ESTATE, 0);
    assert!(r.choices()[0].chosen);
}

#[test]
fn rp_undone_blocks() {
    let mut r = built_rest();
    assert_eq!(r.view().review.unwrap().above, None);
    r.read_estate(&[(1, "0.30000000", W - 1), (2, "0.10000000", 1)]);
    let v = r.view();
    assert_eq!(
        v.review.unwrap().above,
        Some(format!(
            "Bitcoin Core undid blocks after this PSBT was built: not every sum it spends has rested long enough now. Bitcoin Core refuses this payment before {}. After that the same PSBT works.",
            when_block(331_302, TIP)
        ))
    );
    assert!(v.save_label.is_some());
    assert!(r.s.psbt(&r.b, &r.m, &r.node).is_some());
    r.read_estate(&[(1, "0.30000000", W)]);
    assert_eq!(r.view().review.unwrap().above, None);
    // A coin that is not confirmed any more: today's text.
    r.read_estate(&[(1, "0.30000000", 0), (2, "0.10000000", 1)]);
    let v = r.view();
    assert!(v.review.is_none());
    assert!(v.result[0].starts_with("Balance's latest read no longer shows every coin"));
}

/// T-RP-14 names the latest opening block among the inputs.
#[test]
fn rp_undone_blocks_names_the_last() {
    let (mut r, parent) = two_waits(&[(1, "0.30000000", 9), (2, "0.10000000", 9)]);
    assert!(r.choose(1));
    r.fill();
    let p = Psbt {
        inputs: vec![(1, "0.30000000", 9), (2, "0.10000000", 9)],
        paid: "0.39999598",
        ..one(0)
    };
    let coins = |a, b| outs(&parent, &[(1, "0.30000000", a), (2, "0.10000000", b)]);
    r.build(&coins(9, 9), &p, false);
    r.sc.clear();
    r.read(&coins(5, 8));
    let above = r.view().review.unwrap().above.unwrap();
    assert!(above.contains(&when_block(TIP + 5, TIP)), "{above}");
}

#[test]
fn rp_own_address() {
    let coins = [(1, "0.30000000", W)];
    for (choice, sequence, text) in [(1, 65_535, ISMINE_RESTED), (0, TODAY, ISMINE)] {
        let mut r = Rig::estate(&coins);
        assert!(r.choose(choice));
        r.fill();
        r.build(&estate_outs(&coins), &one(sequence), true);
        assert_eq!(r.view().ismine, Some(text));
        assert!(!text.contains("blocks"));
        // The text goes with the answer.
        assert!(r.choose(1 - choice));
        let other = if choice == 1 { ISMINE } else { ISMINE_RESTED };
        assert_eq!(r.view().ismine, Some(other));
    }
}

#[test]
fn rp_save_name() {
    let home = Path::new("/home/holder");
    let mut r = built_rest();
    assert_eq!(
        r.s.save_dialog_path(home),
        home.join("unsigned-rested-65535-blocks.psbt")
    );
    assert!(r.choose(0));
    r.build(&estate_outs(&[(1, "0.30000000", W)]), &one(TODAY), false);
    assert_eq!(r.s.save_dialog_path(home), home.join("unsigned.psbt"));
    let dir =
        Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("rp-save-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = r.s.save_dialog_path(&dir);
    assert_eq!(
        r.s.save(&r.b, &r.m, &r.node, &path, false),
        SaveResult::Saved
    );
}

/// A Build that Core answers with another wallet's rule in mind never reaches the holder: the
/// request itself names no sequence under today's payment.
#[test]
fn rp_today_asks_no_sequence() {
    let coins = [(1, "0.30000000", W)];
    let mut r = Rig::estate(&coins);
    r.fill();
    r.build(&estate_outs(&coins), &one(TODAY), false);
    let (_, params) = funded_call(&r.sc);
    let expected: Value = json!([{ "txid": txid(1), "vout": 0 }]);
    assert_eq!(params["inputs"], expected);
}

/// "Refresh the wait" and "Move forward" on a wallet with a rest path ask for no sequence, and
/// take only a PSBT whose inputs have today's.
#[test]
fn rp_sweeps_unchanged() {
    use refugium_view::action::{ActionKind, ActionModel};
    use refugium_view::balance::FirstEpoch;
    const TARGET: &str = "tb1qvnvlycx3rjm64kg3p9npmnhj7vv2mp0v9wxj9je9zq2wm0ynncuqgmt5dk";
    // Estate's wallets alone, as the first refuge of the set.
    let mut descs = Vec::new();
    let mut keep = false;
    for mut w in family() {
        keep = if w.change {
            keep
        } else {
            w.label.contains("; shape 2 (id ")
        };
        if keep {
            w.label = w.label.replace("; shape 2 (id ", "; shape 0 (id ");
            descs.push(w);
        }
    }
    // The epoch money moves forward to: the date moves, the wait does not.
    let next: Vec<WatchDescriptor> = descs
        .iter()
        .map(|w| WatchDescriptor {
            label: w.label.replace("member (0, 0) ", "member (1, 0) "),
            descriptor: w
                .descriptor
                .split('#')
                .next()
                .unwrap()
                .replace("1260000", "1312560"),
            ..w.clone()
        })
        .collect();
    descs.extend(next);
    let list = estate_outs(&[(1, "0.30000000", W)]);
    for (kind, deposits) in [(ActionKind::Refresh, 0), (ActionKind::Move, 1)] {
        for (sequence, held) in [(TODAY, true), (65_535, false)] {
            let mut r = Rig::new(descs.clone(), &list);
            let api = Constructed::address(TARGET).first(FirstEpoch::Epoch(deposits));
            script_read(
                &r.sc,
                TIP,
                &unspent(&list),
                &balances("0.00000000", "0.00000000"),
            );
            let mut core = r.sc.clone();
            r.b.read(&r.m, &mut r.node, &mut core, &CLOCK, AT, &api)
                .unwrap();
            r.sc.clear();
            let mut a = ActionModel::new();
            a.open(kind, 0, 0);
            assert!(!a.edit_fee("2"));
            r.sc.reply(Method::GetBlockchainInfo, tip_reply(TIP, TIP_TIME));
            r.sc.reply(Method::DeriveAddresses, json!([TARGET]));
            r.sc.reply_text(Method::GetReceivedByAddress, "0.00000000");
            script_unspent(&r.sc, &list);
            one(sequence).script_to(&r.sc, TARGET);
            big(|| a.continue_run(&mut r.b, &r.m, &mut r.node, &mut core, &CLOCK, &api))
                .unwrap_or_else(|g| panic!("{kind:?}: {g:?}"));
            assert!(r.funded(), "{kind:?}: {:#?}", a.view(&r.b, &r.m, &r.node));
            let (_, params) = funded_call(&r.sc);
            assert_eq!(params["inputs"], json!([{ "txid": txid(1), "vout": 0 }]));
            assert_eq!(params["locktime"], json!(0));
            assert_eq!(a.at_step2(), held, "{kind:?} {sequence}");
        }
    }
}

/// Deep read rw-send, S-1: a later read of the tip alone (a Receive or a Continue whose d(k)
/// moved) keeps the block and the dates at which a sum has rested.
#[test]
fn rp_chooser_keeps_the_opening_after_a_later_tip() {
    const LATER: u64 = TIP + 1_000;
    let coins = [(1, "0.30000000", W - 2_000)];
    let mut r = Rig::estate(&coins);
    let before = r.choices()[1].lines.clone();
    assert!(
        before[1].contains("rests until block 333,301, "),
        "{before:#?}"
    );

    // Receive for this wallet at a later tip, where new money goes to epoch 1.
    r.sc.reply(Method::GetBlockchainInfo, tip_reply(LATER, TIP_TIME));
    receive_read_wallet(
        &mut r.b,
        &r.m,
        &mut r.node,
        &r.sc,
        &Constructed::none().first(refugium_view::balance::FirstEpoch::Epoch(1)),
        (ESTATE, 0),
        refugium_view::balance::ReceiveStart::ShowNext,
    )
    .unwrap();
    r.sc.clear();
    let after = r.choices()[1].lines.clone();

    // What a Balance read at that tip says of the same coin.
    r.tip = LATER;
    r.read_estate(&[(1, "0.30000000", W - 1_000)]);
    let fresh = r.choices()[1].lines.clone();
    assert!(
        fresh[1].contains("rests until block 333,301, "),
        "{fresh:#?}"
    );
    assert_eq!(after, fresh);
}

/// Another wallet is opened while an heir's Build runs: its end shows no Review there, and the
/// node is free.
#[test]
fn left_wallet_heir_send() {
    let coins = [(1, "0.30000000", W)];
    for left in [false, true] {
        let mut r = Rig::estate(&coins);
        assert!(r.choose(1));
        r.fill();
        r.sc.reply(Method::GetBlockchainInfo, tip_reply(r.tip, TIP_TIME));
        script_validate(&r.sc, PAY, true);
        script_addressinfo(&r.sc, PAY, false);
        script_unspent(&r.sc, &estate_outs(&coins));
        one(65_535).script(&r.sc);
        let call = r.s.begin_build(&r.b, &r.m, &mut r.node).unwrap();
        if left {
            assert!(r.m.from_draft(&restore_set().to_draft()));
        }
        let api = change_api();
        let done = big(|| refugium_view::send::run_build(call, &mut r.sc.clone(), &CLOCK, &api));
        r.s.finish_build(&mut r.node, done);
        assert_eq!(r.view().review.is_some(), !left, "{:#?}", r.view().result);
        assert_eq!(r.node.running(), None);
    }
}

/// 500 random coins, tips and later tips against the rule itself (BIP 68): a coin of block B can
/// be spent after a wait of W by a payment in block B + W, and in none before it. It holds after
/// the Balance read, and after a Receive that met a later tip.
#[test]
fn rp_openings_match_the_rule_500() {
    let mut seed = 0x9e37_79b9_7f4a_7c15_u64;
    let mut next = |below: u64| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed % below
    };
    let grouped = |n: u64| format!("{},{:03}", n / 1_000, n % 1_000);
    // What the choice's lines must say of coins in these blocks when `tip` is the last block.
    let check = |lines: &[String], blocks: &[u64], tip: u64, what: &str| {
        let mut waiting = Vec::new();
        for (block, amount) in blocks.iter().zip(["0.30000000", "0.20000000"]) {
            // The first block after the tip that is W or more after the coin's own block.
            let first = (block + W).max(tip + 1);
            let line = format!("{amount} sBTC rests until block {},", grouped(first));
            let resting = first > tip + 1;
            assert_eq!(
                lines.iter().any(|l| l.starts_with(&line)),
                resting,
                "{what}: {line} {lines:#?}"
            );
            if resting {
                waiting.push(first);
            }
        }
        let none = waiting.len() == blocks.len();
        assert_eq!(
            lines[0].starts_with("No sum has rested"),
            none,
            "{lines:#?}"
        );
        if none {
            let first = format!(
                "can be paid from block {},",
                grouped(*waiting.iter().min().unwrap())
            );
            assert!(lines[0].contains(&first), "{what}: {first} {lines:#?}");
        }
    };
    let mut r = Rig::estate(&[(1, "0.30000000", 1)]);
    let mut turned = 0;
    for i in 0..500 {
        let tip = TIP + next(100_000);
        let later = tip + 1 + next(5_000);
        // Around the wait's end, where a block more or less counts; two sums never open together.
        let a = tip + 1 - (W - 6_000 + next(7_000));
        let b = a - 1 - next(3_000);
        r.tip = tip;
        r.read_estate(&[
            (1, "0.30000000", tip - a + 1),
            (2, "0.20000000", tip - b + 1),
        ]);
        let before = r.choices()[1].lines.clone();
        check(&before, &[a, b], tip, &format!("{i}, the read at {tip}"));

        r.sc.reply(Method::GetBlockchainInfo, tip_reply(later, TIP_TIME));
        receive_read_wallet(
            &mut r.b,
            &r.m,
            &mut r.node,
            &r.sc,
            &Constructed::none().first(refugium_view::balance::FirstEpoch::Epoch(1)),
            (ESTATE, 0),
            refugium_view::balance::ReceiveStart::ShowNext,
        )
        .unwrap();
        r.sc.clear();
        let after = r.choices()[1].lines.clone();
        check(
            &after,
            &[a, b],
            later,
            &format!("{i}, a Receive at {later}"),
        );
        turned += usize::from(before[0] != after[0]);
    }
    assert!(turned > 50, "sums came to rest between the two: {turned}");
}

const UNREADABLE: &str = "Refugium Wallet could not read when these coins came in, so it cannot tell which have rested. Press Recheck balance on the wallet screen to read again.";
fn custom(path: &str) -> (Rig, String) {
    let key = |i: usize| LINES[21 + i].split_once('=').unwrap().1;
    let desc = |chain: u32| {
        (0..4).fold(format!("wsh(or_d(pk(@0),{path}))"), |s, i| {
            s.replace(&format!("@{i}"), &format!("{}/{chain}/*", key(i)))
        })
    };
    let label = "member (0, 0) [card 0af3092e]: chain 0, change chain 1; @0 any time; shape 0 (id 41a87051)";
    let r = Rig::new(
        vec![wd(label, &desc(0), false), wd("", &desc(1), true)],
        &[],
    );
    (r, desc(0))
}
fn day() -> (Rig, Vec<String>) {
    let (r, d) = custom("and_v(v:pkh(@1),older(4254304))");
    (r, outs(&d, &[(1, "0.30000000", 2), (2, "0.10000000", 1)]))
}
fn headers(sc: &ScriptedCore, variant: u8) {
    use refugium_node::core::Failure;
    for i in 0..2 {
        sc.reply(
            Method::GetBlockHash,
            json!(format!("{:064x}", i + if variant == 2 { 3 } else { 1 })),
        );
        if (variant == 1 && i == 1) || variant == 3 || (variant == 5 && i == 0) {
            sc.fail(
                Method::GetBlockHeader,
                if variant == 1 || variant == 5 {
                    Failure::Rpc {
                        code: -5,
                        message: "not found".into(),
                    }
                } else {
                    Failure::NoReply
                },
            );
            if variant == 5 {
                continue;
            }
            return;
        }
        sc.reply(
            Method::GetBlockHeader,
            json!({"mediantime":TIP_TIME-30_720_000+i*600+if variant==4{1}else{0}}),
        );
    }
}
fn day_read(r: &mut Rig, coins: &[String], variant: u8) {
    script_read(
        &r.sc,
        r.tip,
        &unspent(coins),
        &balances("0.00000000", "0.00000000"),
    );
    headers(&r.sc, variant);
    read(&mut r.b, &r.m, &mut r.node, &r.sc).unwrap();
    if variant != 3 {
        r.from(0);
    }
}
#[test]
fn pw_times_unreadable() {
    let (mut r, coins) = day();
    day_read(&mut r, &coins, 1);
    assert_eq!(r.choices()[1].off.as_deref(), Some(UNREADABLE));
    assert!(!r.choose(1));
    assert!(r.choose(0));
    r.fill();
    r.build(
        &coins,
        &Psbt {
            inputs: vec![(1, "0.30000000", TODAY), (2, "0.10000000", TODAY)],
            paid: "0.39999598",
            ..one(TODAY)
        },
        false,
    );
    assert!(r.view().review.is_some());
}
#[test]
fn pw_times_disconnect() {
    let (mut r, coins) = day();
    day_read(&mut r, &coins, 3);
    assert!(
        r.b.balance(&r.m, &r.node, std::time::Duration::ZERO)
            .sums
            .is_none()
    );
}
fn day_build(variant: u8) -> Rig {
    let (mut r, coins) = day();
    day_read(&mut r, &coins, 0);
    assert!(r.choose(1));
    r.fill();
    r.sc.reply(Method::GetBlockchainInfo, tip_reply(TIP, TIP_TIME));
    script_validate(&r.sc, PAY, true);
    script_addressinfo(&r.sc, PAY, false);
    script_unspent(&r.sc, &coins);
    headers(&r.sc, variant);
    if variant == 0 {
        one(4254304).script(&r.sc);
    }
    r.press();
    r
}
#[test]
fn pw_build_times_changed_or_missing() {
    for variant in [1, 2] {
        let r = day_build(variant);
        assert!(!r.funded());
        assert_eq!(r.view().result, [UNREADABLE]);
    }
}
#[test]
fn pw_build_days() {
    let r = day_build(0);
    let (_, p) = funded_call(&r.sc);
    assert_eq!(
        p["inputs"],
        json!([{"txid":txid(1),"vout":0,"sequence":4254304}])
    );
    assert_eq!(p["locktime"], 0);
    assert!(r.view().review.is_some(), "{:?}", r.view().result);
    assert!(
        r.s.save_dialog_path(std::path::Path::new("."))
            .ends_with("unsigned-rested-356-days.psbt")
    );
}
/// A date that has come when Send reads the money, and has not when it builds (blocks undone in
/// between): no payment.
#[test]
fn pw_build_date_undone() {
    let (mut r, d) = custom("and_v(v:pkh(@1),and_v(v:older(52560),after(1260000)))");
    let coins = outs(&d, &[(1, "0.30000000", 52560)]);
    r.tip = 1260000;
    r.read(&coins);
    r.from(0);
    assert!(r.choose(1));
    r.fill();
    r.tip = 1259999;
    r.build(&coins, &one(52560), false);
    assert!(!r.funded());
    assert!(r.view().result[0].starts_with(
        "The date has not come yet. Nothing can be paid before block 1,260,000, estimated between"
    ));
}
#[test]
fn pw_build_rest_and_date() {
    let (mut r, d) = custom("and_v(v:pkh(@1),and_v(v:older(52560),after(1260000)))");
    let coins = outs(&d, &[(1, "0.30000000", 52560)]);
    r.read(&coins);
    r.from(0);
    assert!(r.choices()[1].lines[0].starts_with(
        "The date has not come yet. Nothing can be paid before block 1,260,000, estimated between"
    ));
    assert!(!r.choose(1));
    r.tip = 1260000;
    r.read(&coins);
    assert!(r.choose(1));
    r.fill();
    r.build(
        &coins,
        &Psbt {
            locktime: 1260000,
            ..one(52560)
        },
        false,
    );
    let (_, p) = funded_call(&r.sc);
    assert_eq!(p["locktime"], 1260000);
    assert_eq!(p["inputs"][0]["sequence"], 52560);
    assert!(
        r.view()
            .review
            .unwrap()
            .not_signed
            .contains("and whose date, block 1,260,000, has come, alone")
    );
}

fn pair(dated_wait: bool) -> (Rig, String) {
    let age = |lock| {
        if dated_wait {
            format!("and_v(v:older(52560),after({lock}))")
        } else {
            format!("after({lock})")
        }
    };
    custom(&format!(
        "or_i(and_v(v:pkh(@1),{}),and_v(v:pkh(@2),{}))",
        age(1260000),
        age(1300000)
    ))
}
#[test]
fn pw_some_dates_come() {
    let (mut r, d) = pair(true);
    r.tip = 1260000;
    r.read(&outs(&d, &[(1, "0.30000000", 52560)]));
    r.from(0);
    assert_eq!(
        r.choices()[1].lines[0],
        "A date has come: block 1,260,000. Not yet: block 1,300,000. If yours is not yet, this choice is not for you."
    );
}
#[test]
fn pw_no_date_come_yet() {
    let (mut r, d) = pair(true);
    r.read(&outs(&d, &[(1, "0.30000000", 52560)]));
    r.from(0);
    assert!(
        r.choices()[1]
            .off
            .as_deref()
            .unwrap()
            .contains("before block 1,260,000, estimated between")
    );
}
fn today_at((mut r, d): (Rig, String), tip: u64, locktime: u32) -> String {
    let coins = outs(&d, &[(1, "0.30000000", 52560)]);
    r.tip = tip;
    r.read(&coins);
    r.from(0);
    if locktime > 0 {
        assert!(r.view().signers.is_none());
    }
    r.fill();
    r.build(
        &coins,
        &Psbt {
            locktime,
            ..one(TODAY)
        },
        false,
    );
    assert_eq!(funded_call(&r.sc).1["locktime"], locktime);
    r.view().review.unwrap().not_signed
}
#[test]
fn pw_today_keeps_zero() {
    today_at(pair(true), 1260000, 0);
}
#[test]
fn pw_today_two_dates() {
    assert!(
        today_at(pair(false), 1260000, 1260000).contains("whose date has come: block 1,260,000.")
    );
    assert!(
        today_at(pair(false), 1300000, 1300000).contains("block 1,260,000 and block 1,300,000")
    );
}
#[test]
fn pw_today_with_dates() {
    assert!(
        today_at(
            custom("and_v(v:pkh(@1),after(1700000000))"),
            TIP,
            1700000000
        )
        .contains("whose date has come: 15 November 2023.")
    );
}

#[test]
fn pw_change_lines() {
    for (who, prefix) in [
        ("pkh(@1)", "If you sign as the heir"),
        (
            "and_v(v:pkh(@1),pkh(@2))",
            "If you sign together after the money has rested",
        ),
    ] {
        let (mut r, d) = custom(&format!("and_v(v:{who},and_v(v:older(9),after(300)))"));
        let coins = outs(&d, &[(1, "0.30000000", 10)]);
        r.read(&coins);
        r.from(0);
        assert!(r.choose(1));
        r.fill();
        r.s.set_everything(false);
        assert!(!r.s.edit_amount("0.1"));
        r.build(
            &coins,
            &Psbt {
                inputs: vec![(1, "0.30000000", 9)],
                locktime: 300,
                ..part()
            },
            false,
        );
        let lines = r.view().review.unwrap().lines;
        assert!(lines.iter().any(|s| s.starts_with(prefix)), "{lines:?}");
        assert!(
            !lines
                .iter()
                .any(|s| s.contains("If you sign because your date has come"))
        );
    }
}

#[test]
fn pw_recheck_time_after_build() {
    let mut r = day_build(0);
    let (_, coins) = day();
    for variant in [4, 5, 0] {
        r.sc.clear();
        script_read(
            &r.sc,
            r.tip,
            &unspent(&coins),
            &balances("0.00000000", "0.00000000"),
        );
        headers(&r.sc, variant);
        read(&mut r.b, &r.m, &mut r.node, &r.sc).unwrap();
        let view = r.view();
        let above = view.review.unwrap().above;
        match variant {
            4 => assert!(
                above
                    .unwrap()
                    .starts_with("Bitcoin Core undid blocks after this PSBT was built")
            ),
            5 => assert_eq!(above.as_deref(), Some(UNREADABLE)),
            _ => assert_eq!(above, None),
        }
        assert_eq!(view.save_label.is_some(), variant != 5);
        assert_eq!(r.s.psbt(&r.b, &r.m, &r.node).is_some(), variant != 5);
    }
}

#[test]
fn pw_hidden_wait_warns_without_a_chooser() {
    let (mut r, d) =
        custom("or_i(and_v(v:pkh(@1),older(4254210)),and_v(v:pkh(@2),older(4254211)))");
    let coins = outs(&d, &[(1, "0.30000000", 12)]);
    r.read(&coins);
    r.from(0);
    assert!(r.view().signers.is_none());
    r.fill();
    r.build(&coins, &one(TODAY), false);
    let lines = r.view().review.unwrap().lines;
    assert_eq!(
        lines[lines.len() - 2],
        format!("{CANNOT_SIGN} If there is no such line, this version cannot build your payment.")
    );
}
#[path = "support/heir_locked.rs"]
mod locked;
