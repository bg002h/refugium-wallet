//! Plan G1 (screens plan, ruling R4 and the resume 11 ruling): the four `lock-kind-*` rows on a
//! real Bitcoin Core 31.1 regtest node, with SMALL locks (older(50), after(120 to 300), a date 30
//! days ahead or past): regtest cannot mine the preset's 65,535-block wait or its height
//! 1,260,000. The large boundary values stay proven by the label-driven rows of `screens_plan.rs`.
//!
//! Each row mints a funded test card with the real `api::create` from public test seeds
//! (`regtest_support::cards`), restores it, pays it, reads the wallet screen through the
//! production `BalanceModel`, and asks Core whether the heir's SIGNED spend is accepted
//! (`testmempoolaccept`, which judges the next block) with the tip at the heights the screen names.
//! `#[ignore]`d: run by `scripts/regtest.sh <core-bin-dir>` (Core 31.1).
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod regtest_support;
mod watch_support;

use std::sync::Arc;
use std::time::{Duration, Instant};

use mr_codec::api::Network as MrNetwork;
use refugium_node::node::SystemClock;
use refugium_view::balance::{BalanceModel, ClockTime, RealAddressApi};
use refugium_view::restore::Step5State;
use refugium_view::send::fallback::{FallbackKind, fallback_text};
use refugium_view::wallet::{ChoiceInput, WalletScreen, picker_row, wallet_descriptor};
use regtest_support::cards::{self, Delta, Minted};
use regtest_support::*;
use serde_json::Value;

const AT: ClockTime = ClockTime {
    hour: 14,
    minute: 5,
};
const REFUGE: &str = "Family vault";
/// A coin's value, in BTC; every spend sends it whole (the fee comes off it).
const AMOUNT: &str = "0.001";
/// A sequence that is not final, so the spend's `nLockTime` counts.
const NOT_FINAL: u64 = 0xffff_fffd;
const BIP68: &str = "non-BIP68-final";
const LOCKTIME: &str = "non-final";
const DAY: u64 = 86_400;

/// The preset 3of5-2heirs' shape with small locks: heir 1 (seat 5) a wait of 50 blocks, heir 2
/// (seat 6) a height.
fn three_of_five(height: u32) -> String {
    format!(
        "wsh(or_d(thresh(3,pk(@0),s:pk(@1),s:pk(@2),s:pk(@3),s:pk(@4)),or_i(and_v(v:pkh(@5),older(50)),and_v(v:pkh(@6),after({height})))))"
    )
}

fn unix() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs()
}

fn json(s: &str) -> Value {
    serde_json::from_str(s).unwrap_or_else(|e| panic!("{e}: {s}"))
}

/// `YYYY-MM-DD` of a Unix time, as mr's label writes a date lock.
fn ymd(t: u64) -> String {
    chrono::DateTime::from_timestamp(i64::try_from(t).unwrap(), 0)
        .unwrap()
        .format("%Y-%m-%d")
        .to_string()
}

/// The height after the first "at block " of `text` (commas dropped).
fn block_of(text: &str) -> u64 {
    let at = text
        .find("at block ")
        .or_else(|| text.find("At block "))
        .or_else(|| text.find("Since block ").map(|i| i + 3))
        .unwrap_or_else(|| panic!("no block in {text:?}"));
    text[at + 9..]
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == ',')
        .filter(|c| *c != ',')
        .collect::<String>()
        .parse()
        .unwrap_or_else(|_| panic!("no height in {text:?}"))
}

struct Coin {
    txid: String,
    vout: u64,
}

/// One regtest node, a restored test card watched on it, and the test's own funder wallet.
struct Fx {
    r: Arc<Regtest>,
    s: Session,
    b: BalanceModel,
    funder: String,
    #[allow(dead_code)]
    card: Minted,
}

impl Fx {
    fn new(name: &str, template: &str, seats: usize, delta: Delta) -> Option<Fx> {
        let r = Regtest::start(name)?;
        r.cli(&["createwallet", "funder"]);
        let funder = r.cli(&["-rpcwallet=funder", "getnewaddress"]);
        r.cli(&["generatetoaddress", "101", &funder]);
        let tip = r.cli(&["getblockcount"]).parse::<u32>().unwrap();
        let card = cards::mint(template, seats, tip, u32::try_from(unix()).unwrap(), delta);
        let s = first_session_of(
            Session::with_model(&r, card.restore()),
            Step5State::NotEveryTied,
        );
        Some(Fx {
            r,
            s,
            b: BalanceModel::new(),
            funder,
            card,
        })
    }

    fn tip(&self) -> u64 {
        self.r.cli(&["getblockcount"]).parse().unwrap()
    }

    fn mine_to(&self, h: u64) {
        let tip = self.tip();
        assert!(tip <= h, "the tip {tip} is past {h}");
        if tip < h {
            self.r.mine(u32::try_from(h - tip).unwrap());
        }
    }

    /// Pay member (0, 0)'s receive address `index` one coin and mine it into the next block.
    fn pay(&self, index: u64) -> Coin {
        let kept = self.s.m.kept(&self.s.node).unwrap();
        let addr = mr_codec::export::addresses(
            &kept.descriptors[0].descriptor,
            [index, index],
            MrNetwork::Regtest,
        )
        .unwrap()[0]
            .clone();
        let txid = self
            .r
            .cli(&["-rpcwallet=funder", "sendtoaddress", &addr, AMOUNT]);
        let tx = json(&self.r.cli(&["getrawtransaction", &txid, "true"]));
        let vout = tx["vout"]
            .as_array()
            .unwrap()
            .iter()
            .find(|o| o["scriptPubKey"]["address"].as_str() == Some(addr.as_str()))
            .unwrap()["n"]
            .as_u64()
            .unwrap();
        self.r.mine(1);
        wait_coin(&self.r, &kept.wallet, &txid);
        Coin { txid, vout }
    }

    /// A balance read, then wallet (0, 0)'s screen.
    fn read(&mut self) -> WalletScreen {
        let call = self.b.begin_read(&self.s.m, &mut self.s.node).unwrap();
        let mut core = self.s.core(call.values());
        let done =
            refugium_view::balance::run_read(call, core.as_mut(), &SystemClock, &RealAddressApi);
        self.b.finish_read(&mut self.s.node, done, AT);
        self.b
            .wallet_screen(&self.s.m, &self.s.node, 0, 0, REFUGE)
            .unwrap_or_else(|| {
                panic!(
                    "no wallet screen: {:?}",
                    self.b
                        .balance(&self.s.m, &self.s.node, Duration::ZERO)
                        .lines
                )
            })
    }

    /// The picker row text of refuge 0 (T-RC-03 to T-RC-12), from the production `picker_row`
    /// over the latest read's d, tip and the kept export's label.
    fn picker(&self) -> String {
        let v = self.b.epoch_values(&self.s.m, &self.s.node).unwrap();
        let kept = self.s.m.kept(&self.s.node).unwrap();
        let label = wallet_descriptor(&kept.descriptors, 0, 0)
            .unwrap()
            .label
            .clone();
        picker_row(&ChoiceInput {
            descriptor: "",
            k: 0,
            refuge: REFUGE,
            e: 0,
            kind: refugium_view::epoch::Kind::TakesDeposits,
            suggested: true,
            date_passed: false,
            label: &label,
            roles_known: true,
            blocks: v.blocks,
            mediantime: v.mediantime,
        })
        .text
    }

    /// The change fallback's lines (T-SD-10 and its body) at the latest read.
    fn fallback(&self) -> Vec<String> {
        let v = self.b.epoch_values(&self.s.m, &self.s.node).unwrap();
        let kept = self.s.m.kept(&self.s.node).unwrap();
        let label = wallet_descriptor(&kept.descriptors, 0, 0)
            .unwrap()
            .label
            .clone();
        fallback_text(
            REFUGE,
            0,
            &label,
            FallbackKind::Open,
            v.blocks,
            v.mediantime,
        )
        .lines
    }

    /// A wallet of Core's that holds the test seeds' PRIVATE keys of `private` seats and the
    /// other seats' public keys, with the kept export's descriptors imported: it signs only the
    /// paths those seats' keys open.
    fn signer(&self, name: &str, private: &[usize]) -> String {
        self.r
            .cli(&["createwallet", name, "false", "true", "", "false", "true"]);
        let kept = self.s.m.kept(&self.s.node).unwrap();
        let mut imports = Vec::new();
        for d in kept.descriptors.iter().filter(|d| !d.discovery) {
            let mut text = d.descriptor.split('#').next().unwrap().to_owned();
            for &i in private {
                let (public, private_key) = cards::descriptor_key(i);
                assert!(text.contains(&public), "seat {i}'s key is not in {text}");
                text = text.replace(&public, &private_key);
            }
            let info = json(&self.r.cli(&["getdescriptorinfo", &text]));
            let checksum = info["checksum"].as_str().unwrap();
            imports.push(serde_json::json!({
                "desc": format!("{text}#{checksum}"),
                "timestamp": 0,
                "range": [0, 20],
            }));
        }
        let out = json(&self.r.cli(&[
            &format!("-rpcwallet={name}"),
            "importdescriptors",
            &Value::Array(imports).to_string(),
        ]));
        assert!(
            out.as_array().unwrap().iter().all(|o| o["success"] == true),
            "{out}"
        );
        name.to_owned()
    }

    /// `coin` spent whole to the funder by `signer`: input sequence `sequence`, `nLockTime`
    /// `locktime`; the signed transaction's hex.
    fn signed(&self, signer: &str, coin: &Coin, sequence: u64, locktime: u64) -> String {
        wait_coin(&self.r, signer, &coin.txid);
        let w = format!("-rpcwallet={signer}");
        let inputs =
            serde_json::json!([{"txid": coin.txid, "vout": coin.vout, "sequence": sequence}]);
        let mut pay_to = serde_json::Map::new();
        pay_to.insert(self.funder.clone(), serde_json::json!(0.001));
        let outputs = Value::Array(vec![Value::Object(pay_to)]);
        let options = serde_json::json!({
            "add_inputs": false, "subtractFeeFromOutputs": [0], "fee_rate": 10
        });
        let made = json(&self.r.cli(&[
            &w,
            "walletcreatefundedpsbt",
            &inputs.to_string(),
            &outputs.to_string(),
            &locktime.to_string(),
            &options.to_string(),
        ]));
        let processed =
            json(
                &self
                    .r
                    .cli(&[&w, "walletprocesspsbt", made["psbt"].as_str().unwrap()]),
            );
        let done = json(
            &self
                .r
                .cli(&["finalizepsbt", processed["psbt"].as_str().unwrap()]),
        );
        assert_eq!(
            done["complete"], true,
            "{signer} could not sign the heir's spend: {processed} {done}"
        );
        done["hex"].as_str().unwrap().to_owned()
    }

    /// Core's `testmempoolaccept` of that signed spend at the current tip: `Ok` if accepted,
    /// else `Err(reject reason)`.
    fn judge(&self, signer: &str, coin: &Coin, sequence: u64, locktime: u64) -> Result<(), String> {
        let hex = self.signed(signer, coin, sequence, locktime);
        let v = json(&self.r.cli(&["testmempoolaccept", &format!("[\"{hex}\"]")]));
        if v[0]["allowed"] == true {
            Ok(())
        } else {
            Err(v[0]["reject-reason"].as_str().unwrap_or("?").to_owned())
        }
    }

    /// At the current tip, the spend is accepted exactly when the tip is at least `from`, and
    /// before that Core's reason is `reason`.
    fn expect(
        &self,
        what: &str,
        signer: &str,
        coin: &Coin,
        (sequence, locktime): (u64, u64),
        from: u64,
        reason: &str,
    ) {
        let tip = self.tip();
        let got = self.judge(signer, coin, sequence, locktime);
        if tip >= from {
            assert_eq!(got, Ok(()), "{what}: tip {tip} is at or past {from}");
        } else {
            assert_eq!(
                got,
                Err(reason.to_owned()),
                "{what}: tip {tip} is before {from}"
            );
        }
    }
}

/// Wait (bounded) until wallet `w` lists output `txid` with 1 confirmation or more.
fn wait_coin(r: &Regtest, w: &str, txid: &str) {
    let until = Instant::now() + Duration::from_secs(60);
    loop {
        let v = json(&r.cli(&[&format!("-rpcwallet={w}"), "listunspent", "1"]));
        if v.as_array().unwrap().iter().any(|o| o["txid"] == txid) {
            return;
        }
        assert!(Instant::now() < until, "wallet {w} did not list {txid}");
        std::thread::sleep(Duration::from_millis(100));
    }
}

fn has(lines: &[String], i: usize, part: &str) {
    assert!(
        lines.get(i).is_some_and(|l| l.contains(part)),
        "line {i} of {lines:?} lacks {part:?}"
    );
}

// ---- scpp_regtest_coin_opening ---------------------------------------------------------

/// G1: the opening heights the wallet screen names (T-WS-07, T-WS-13, T-RC-12, T-WS-34, T-WS-09)
/// match Core: the heir's spend uses the card's own lock values (the template's, never the height
/// the screen printed), so a screen height is checked in both directions. On a 3of5-2heirs shaped card (a wait earliest,
/// then a height earliest) and a Build-my-own style card (a height alone), the heir's signed spend is accepted with the tip at
/// X - 1 and refused with it at X - 2 for a block wait (BIP 68: final in block h + N), and
/// accepted at X and refused at X - 1 for a `from height` lock (`IsFinalTx`).
#[test]
#[ignore = "needs Bitcoin Core: scripts/regtest.sh"]
fn scpp_regtest_coin_opening() {
    // The wait is earliest: heir 1's older(50) opens before heir 2's height 300.
    if let Some(mut fx) = Fx::new("open-wait", &three_of_five(300), 7, Delta::Blocks(52_560)) {
        let heir1 = fx.signer("heir1", &[5]);
        let c1 = fx.pay(0);
        let w = fx.read();
        let x = block_of(&w.card[0]);
        assert_eq!(block_of(&w.rows[0]), x, "T-WS-13 names T-WS-07's block");
        let y = block_of(&w.deposits[0]);
        assert!(
            w.deposits[0].starts_with("A deposit confirmed in the next block opens"),
            "T-WS-34: {:?}",
            w.deposits
        );
        let picker = fx.picker();
        assert!(
            picker.contains("A deposit confirmed in the next block opens"),
            "T-RC-12: {picker}"
        );
        assert_eq!(block_of(&picker), y, "T-RC-12 names T-WS-34's block");
        // A deposit in the next block opens at the block T-WS-34 named.
        let c2 = fx.pay(1);
        let w = fx.read();
        assert_eq!(block_of(&w.card[0]), x, "T-WS-07");
        assert_eq!(block_of(&w.rows[0]), y, "T-WS-13, the new coin");
        assert_eq!(block_of(&w.rows[1]), x, "T-WS-13, the first coin");
        let wait = (50, 0);
        for at in [x - 2, x - 1, y - 2, y - 1] {
            fx.mine_to(at);
            fx.expect("first coin", &heir1, &c1, wait, x - 1, BIP68);
            fx.expect("second coin", &heir1, &c2, wait, y - 1, BIP68);
        }
    }
    // A height is earliest: heir 2's after(120) opens before heir 1's wait (h + 50 is 153).
    if let Some(mut fx) = Fx::new("open-height", &three_of_five(120), 7, Delta::Blocks(52_560)) {
        let heir2 = fx.signer("heir2", &[6]);
        let c1 = fx.pay(0);
        let w = fx.read();
        let x = block_of(&w.card[0]);
        assert_eq!(block_of(&w.rows[0]), x, "T-WS-13 names T-WS-07's block");
        assert_eq!(block_of(&w.deposits[0]), x, "T-WS-34 names the same height");
        assert_eq!(block_of(&fx.picker()), x, "T-RC-12");
        // The spend's locktime is the template's own after(120), not the height the screen printed.
        let height = (NOT_FINAL, 120);
        for at in [x - 1, x] {
            fx.mine_to(at);
            fx.expect("heir 2", &heir2, &c1, height, x, LOCKTIME);
        }
    }
    // A Build-my-own style card: one heir, a height alone (the date card, T-WS-09).
    let own = "wsh(or_d(pk(@0),and_v(v:pkh(@1),after(200))))";
    if let Some(mut fx) = Fx::new("open-own", own, 2, Delta::Blocks(52_560)) {
        let heir = fx.signer("heir", &[1]);
        let c1 = fx.pay(0);
        let w = fx.read();
        assert!(
            w.card[0].starts_with("At block 200, "),
            "T-WS-09: {:?}",
            w.card
        );
        let x = block_of(&w.card[0]);
        assert_eq!(block_of(&fx.picker()), x, "T-RC-03");
        // The template's own after(200).
        let height = (NOT_FINAL, 200);
        for at in [x - 1, x] {
            fx.mine_to(at);
            fx.expect("heir", &heir, &c1, height, x, LOCKTIME);
        }
    }
}

// ---- scpp_regtest_refresh_recompute ----------------------------------------------------

/// G1: after the oldest coin is refreshed (spent to a new address by the owner's key), the next
/// read's T-WS-07 names the next-oldest coin's opening, which Core agrees with: no value carried
/// from the read before.
#[test]
#[ignore = "needs Bitcoin Core: scripts/regtest.sh"]
fn scpp_regtest_refresh_recompute() {
    let template = "wsh(or_d(pk(@0),and_v(v:pkh(@1),older(50))))";
    let Some(mut fx) = Fx::new("refresh", template, 2, Delta::None) else {
        return;
    };
    let owner = fx.signer("owner", &[0]);
    let heir = fx.signer("heir", &[1]);
    let oldest = fx.pay(0);
    fx.mine_to(109);
    let next = fx.pay(1);
    let w = fx.read();
    let first = block_of(&w.card[0]);
    assert_eq!(w.rows.len(), 2, "both coins: {:?}", w.rows);
    // The owner moves the oldest coin; a block confirms it.
    let hex = fx.signed(&owner, &oldest, NOT_FINAL, 0);
    fx.r.cli(&["sendrawtransaction", &hex]);
    fx.r.mine(1);
    let w = fx.read();
    let second = block_of(&w.card[0]);
    assert_eq!(w.rows.len(), 1, "only the next coin: {:?}", w.rows);
    assert_ne!(second, first, "the old value stays");
    assert_eq!(block_of(&w.rows[0]), second, "T-WS-13");
    let wait = (50, 0);
    for at in [second - 2, second - 1] {
        fx.mine_to(at);
        fx.expect("next coin", &heir, &next, wait, second - 1, BIP68);
    }
}

// ---- scpp_regtest_height_floor ---------------------------------------------------------

/// G1: the S2 label (a wait with a height floor later than h + N): the open height is the later
/// of the two (T-WS-07, T-WS-34, T-SD-21), and Core refuses the heir's spend (sequence 50,
/// `nLockTime` the floor) until the tip is at the floor, though the wait ended long before.
#[test]
#[ignore = "needs Bitcoin Core: scripts/regtest.sh"]
fn scpp_regtest_height_floor() {
    let template = "wsh(or_d(pk(@0),and_v(v:pkh(@1),and_v(v:older(50),after(300)))))";
    let Some(mut fx) = Fx::new("floor", template, 2, Delta::Blocks(52_560)) else {
        return;
    };
    let heir = fx.signer("heir", &[1]);
    let c1 = fx.pay(0);
    let w = fx.read();
    let x = block_of(&w.card[0]);
    assert!(
        w.subtitle.contains("not before its date"),
        "T-WS-31: {}",
        w.subtitle
    );
    assert_eq!(block_of(&w.rows[0]), x, "T-WS-13");
    assert!(
        w.deposits[0].starts_with("A deposit confirmed in the next block opens"),
        "T-WS-34: {:?}",
        w.deposits
    );
    assert_eq!(
        block_of(&w.deposits[0]),
        x,
        "T-WS-34 names the later: the floor"
    );
    let fallback = fx.fallback();
    assert!(
        fallback
            .last()
            .unwrap()
            .contains("confirmed in the next block, it opens to your heirs"),
        "T-SD-21: {fallback:?}"
    );
    assert_eq!(block_of(fallback.last().unwrap()), x, "T-SD-21");
    // The wait ended at h + 50; the floor holds the coin until X.
    // The template's own older(50) and after(300).
    let both = (50, 300);
    for at in [x - 1, x] {
        fx.mine_to(at);
        fx.expect("heir", &heir, &c1, both, x, LOCKTIME);
    }
}

// ---- scpp_regtest_unordered ------------------------------------------------------------

/// G1: the B1 card (a wait beside a calendar date): while neither lock is reached both texts
/// show and Core refuses both heirs; once the wait is reached the screen says so and Core accepts
/// that heir only; with the date in the past at creation the date's answer shows and Core
/// accepts the date's heir at once.
fn unordered_b1() {
    let wait_and_date = |t: u64| {
        format!("wsh(or_d(pk(@0),or_i(and_v(v:pkh(@1),older(50)),and_v(v:pkh(@2),after({t})))))")
    };
    let delta = Delta::Seconds(31_536_000);
    // Both locks ahead (a date 30 days away).
    let t = unix() + 30 * DAY;
    if let Some(mut fx) = Fx::new("b1-ahead", &wait_and_date(t), 3, delta) {
        let (wait_heir, date_heir) = (fx.signer("wait", &[1]), fx.signer("date", &[2]));
        let c1 = fx.pay(0);
        let w = fx.read();
        assert_eq!(w.card.len(), 2, "both texts: {:?}", w.card);
        has(
            &w.card,
            0,
            "The oldest coins here open to your heirs at block",
        );
        has(
            &w.card,
            1,
            &format!(
                "itself opens to your heirs on {}, if that comes first.",
                ymd(t)
            ),
        );
        assert_eq!(w.deposits.len(), 2, "T-WS-11 and T-WS-25: {:?}", w.deposits);
        has(
            &w.deposits,
            1,
            &format!("also open to your heirs from {}.", ymd(t)),
        );
        let x = block_of(&w.card[0]);
        for at in [x - 2, x - 1, x] {
            fx.mine_to(at);
            fx.expect("the wait's heir", &wait_heir, &c1, (50, 0), x - 1, BIP68);
            fx.expect(
                "the date's heir",
                &date_heir,
                &c1,
                (NOT_FINAL, t),
                u64::MAX,
                LOCKTIME,
            );
        }
        let w = fx.read();
        has(&w.card, 0, "reached");
        assert_eq!(
            w.card.len(),
            1,
            "the wait came first, so the date row is gone: {:?}",
            w.card
        );
        assert!(!w.card.iter().any(|row| row.contains("if that comes first")));
    }
    // The date in the past at creation, the wait ahead.
    let t = unix() - 30 * DAY;
    if let Some(mut fx) = Fx::new("b1-past", &wait_and_date(t), 3, delta) {
        let (wait_heir, date_heir) = (fx.signer("wait", &[1]), fx.signer("date", &[2]));
        let c1 = fx.pay(0);
        let w = fx.read();
        let note = w.note.as_ref().expect("the open note");
        assert_eq!(
            note.heading.as_deref(),
            Some("Your heirs can spend these coins now")
        );
        assert!(
            note.body
                .contains(&format!("opened to your heirs on {}", ymd(t))),
            "T-WS-21: {note:?}"
        );
        assert_eq!(
            w.card,
            vec![format!(
                "The oldest coins here still have 50 blocks (7 to 10 hours) left on their own wait. Origin itself opened to Heir or emergency key 2 on {}, so the wait no longer holds Heir or emergency key 2 back.",
                ymd(t)
            )],
            "G3-N18, Brian 2026-11-25 (name the heirs): the date's path (the plain line's second heir path) opened, the wait's path is still held: {:?}",
            w.card
        );
        fx.expect(
            "the date's heir",
            &date_heir,
            &c1,
            (NOT_FINAL, t),
            0,
            LOCKTIME,
        );
        fx.expect("the wait's heir", &wait_heir, &c1, (50, 0), u64::MAX, BIP68);
    }
}

/// G1: the B2 card (a `from height` lock beside a calendar date, separate paths).
fn unordered_b2() {
    let both = |t: u64| {
        format!("wsh(or_d(pk(@0),or_i(and_v(v:pkh(@1),after(200)),and_v(v:pkh(@2),after({t})))))")
    };
    let delta = Delta::Both(52_560, 31_536_000);
    let t = unix() + 30 * DAY;
    if let Some(mut fx) = Fx::new("b2-ahead", &both(t), 3, delta) {
        let (height_heir, date_heir) = (fx.signer("height", &[1]), fx.signer("date", &[2]));
        let c1 = fx.pay(0);
        let w = fx.read();
        assert_eq!(w.card.len(), 1, "T-WS-30: {:?}", w.card);
        has(&w.card, 0, "At block 200, ");
        has(
            &w.card,
            0,
            &format!(
                ", or on {}, whichever comes first, your heirs can spend every coin in this wallet.",
                ymd(t)
            ),
        );
        fx.expect(
            "the height's heir",
            &height_heir,
            &c1,
            (NOT_FINAL, 200),
            200,
            LOCKTIME,
        );
        fx.expect(
            "the date's heir",
            &date_heir,
            &c1,
            (NOT_FINAL, t),
            u64::MAX,
            LOCKTIME,
        );
        fx.mine_to(199);
        fx.expect(
            "the height's heir",
            &height_heir,
            &c1,
            (NOT_FINAL, 200),
            200,
            LOCKTIME,
        );
        fx.mine_to(200);
        fx.expect(
            "the height's heir",
            &height_heir,
            &c1,
            (NOT_FINAL, 200),
            200,
            LOCKTIME,
        );
        fx.expect(
            "the date's heir",
            &date_heir,
            &c1,
            (NOT_FINAL, t),
            u64::MAX,
            LOCKTIME,
        );
        let w = fx.read();
        has(&w.card, 0, "Since block 200, ");
        has(
            &w.card,
            0,
            &format!(", or since {}, whichever came first, your heirs", ymd(t)),
        );
        let note = w.note.as_ref().expect("the open note");
        assert!(
            note.body
                .contains(&format!("or on {}, whichever came first", ymd(t))),
            "T-WS-28: {note:?}"
        );
    }
    let t = unix() - 30 * DAY;
    if let Some(mut fx) = Fx::new("b2-past", &both(t), 3, delta) {
        let (height_heir, date_heir) = (fx.signer("height", &[1]), fx.signer("date", &[2]));
        let c1 = fx.pay(0);
        let w = fx.read();
        // The date is reached (epoch 0 is open, the height ahead): the note's one answer is the
        // calendar date (T-WS-21), with no height in it.
        let note = w.note.as_ref().expect("the open note");
        assert_eq!(
            note.heading.as_deref(),
            Some("Your heirs can spend these coins now")
        );
        assert!(
            note.body
                .starts_with(&format!("Origin opened to your heirs on {},", ymd(t)))
                && !note.body.contains("block"),
            "T-WS-21: {note:?}"
        );
        assert_eq!(
            w.card,
            vec![format!(
                "Since {}, your heirs can spend every coin in this wallet.",
                ymd(t)
            )],
            "T-WS-37"
        );
        fx.expect(
            "the date's heir",
            &date_heir,
            &c1,
            (NOT_FINAL, t),
            0,
            LOCKTIME,
        );
        fx.expect(
            "the height's heir",
            &height_heir,
            &c1,
            (NOT_FINAL, 200),
            200,
            LOCKTIME,
        );
    }
}

/// G1: the S4 card (a block wait with a calendar floor).
fn unordered_s4() {
    let floor =
        |t: u64| format!("wsh(or_d(pk(@0),and_v(v:pkh(@1),and_v(v:older(50),after({t})))))");
    let delta = Delta::Seconds(31_536_000);
    let t = unix() + 30 * DAY;
    if let Some(mut fx) = Fx::new("s4-ahead", &floor(t), 2, delta) {
        let heir = fx.signer("heir", &[1]);
        let c1 = fx.pay(0);
        let w = fx.read();
        assert_eq!(w.card.len(), 1, "T-WS-32: {:?}", w.card);
        has(
            &w.card,
            0,
            &format!("or on {}, whichever comes later.", ymd(t)),
        );
        has(
            &w.deposits,
            0,
            &format!("or on {}, whichever comes later.", ymd(t)),
        );
        assert_eq!(
            w.rows,
            vec!["0.00100000 sBTC".to_owned()],
            "the amount alone"
        );
        let x = block_of(&w.card[0]);
        // The wait ends at X; the date holds the coin after that.
        for at in [x - 1, x, x + 5] {
            fx.mine_to(at);
            fx.expect("the heir", &heir, &c1, (50, t), u64::MAX, LOCKTIME);
        }
    }
    let t = unix() - 30 * DAY;
    if let Some(mut fx) = Fx::new("s4-past", &floor(t), 2, delta) {
        let heir = fx.signer("heir", &[1]);
        let c1 = fx.pay(0);
        let w = fx.read();
        // The date is reached, so the floor's text (T-WS-32, both locks) is gone and the card holds only the
        // wait's own line (G3-N18: the floor's wait still runs); h + N is the block Core accepts the heir's spend in.
        assert!(
            w.card.iter().all(|l| !l.contains("whichever")),
            "T-WS-32 is gone: {:?}",
            w.card
        );
        assert!(
            w.deposits.iter().all(|l| !l.contains("whichever")),
            "T-WS-33 is gone: {:?}",
            w.deposits
        );
        let mined = json(&fx.r.cli(&["-rpcwallet=funder", "gettransaction", &c1.txid]));
        let x = mined["blockheight"].as_u64().unwrap() + 50;
        assert_eq!(
            w.card,
            vec!["The oldest coins here still have 50 blocks (7 to 10 hours) left on their own wait.".to_owned()],
            "the date is reached; the floor's wait still runs (G3-N18): {:?}",
            w.card
        );
        for at in [x - 2, x - 1] {
            fx.mine_to(at);
            fx.expect("the heir", &heir, &c1, (50, t), x - 1, BIP68);
        }
    }
}

/// G1: the B1, B2 and S4 cards: both texts while unreached, the one answer after each lock is
/// reached (a date in the past at creation, a height ahead), each matched to Core's verdict on
/// the heirs' signed spends.
#[test]
#[ignore = "needs Bitcoin Core: scripts/regtest.sh"]
fn scpp_regtest_unordered() {
    unordered_b1();
    unordered_b2();
    unordered_s4();
}

/// One payment per wallet. Compare Core's descriptor address and the actual
/// outpoint's place in the grid, not merely the total over all four payments.
#[test]
#[ignore]
fn regtest_rc_every_kind() {
    use refugium_view::balance::{ReceiveStart, choice, run_receive};
    use refugium_view::epoch::Kind;
    let template = "wsh(or_d(pk(@0),and_v(v:pkh(@1),after(120))))";
    let Some(r) = Regtest::start("receive-choice") else {
        return;
    };
    r.cli(&["createwallet", "funder"]);
    let funder = r.cli(&["-rpcwallet=funder", "getnewaddress"]);
    r.cli(&["generatetoaddress", "101", &funder]);
    let card = cards::mint(
        template,
        2,
        101,
        u32::try_from(unix()).unwrap(),
        Delta::Blocks(18_000),
    );
    // Unlike the timelock-only screens, Receive needs each seat tied.
    // Make the checks from the test seeds, independently of the plates.
    let mut set = [0u8; 8];
    for (i, b) in set.iter_mut().enumerate() {
        *b = u8::from_str_radix(&card.set_id[2 * i..2 * i + 2], 16).unwrap();
    }
    let keys: Vec<_> = (0..2)
        .map(|j| {
            let path = format!("m/270028'/1'/{j}'").parse().unwrap();
            Some(cards::seed(j).xpub_at(&path, MrNetwork::Signet).unwrap())
        })
        .collect();
    let checks: Vec<_> = mr_codec::render::seat_checks_of(&set, &keys)
        .unwrap()
        .iter()
        .enumerate()
        .map(|(i, v)| format!("{}:@{i}={v}", card.set_id))
        .collect();
    let m = watch_support::model(
        &card.card,
        &card.plates.iter().map(String::as_str).collect::<Vec<_>>(),
        &checks.iter().map(String::as_str).collect::<Vec<_>>(),
    );
    let s = first_session_of(Session::with_model(&r, m), Step5State::Checked);
    let mut fx = Fx {
        r,
        s,
        b: BalanceModel::new(),
        funder,
        card,
    };
    fx.mine_to(121);
    fx.read();
    for (e, kind) in (0u64..).zip([
        Kind::Open,
        Kind::InsideLead,
        Kind::TakesDeposits,
        Kind::Later,
    ]) {
        let s = &mut fx.s;
        let grid = fx.b.grid_read(&s.m, &s.node).unwrap();
        let v = &grid.epochs;
        assert_eq!(choice::receive_kind(e, &v.d[0], &v.o[0]), Some(kind));
        let kept = s.m.kept(&s.node).unwrap();
        let wallet = kept.wallet.clone();
        let desc = &wallet_descriptor(&kept.descriptors, 0, e)
            .unwrap()
            .descriptor;
        let expected = json(&fx.r.cli(&["deriveaddresses", desc, "[0,0]"]));
        fx.b.keep_receive_for(Some((0, e)));
        if choice::needs_tick(kind) {
            fx.b.set_receive_ack(Some((0, e, kind)));
        }
        let call =
            fx.b.begin_receive_wallet(&s.m, &mut s.node, 0, e, ReceiveStart::ShowNext)
                .unwrap();
        let mut core = s.core(call.values());
        let done = std::thread::scope(|scope| {
            std::thread::Builder::new()
                .stack_size(mr_codec::par::STACK_BYTES)
                .spawn_scoped(scope, move || {
                    run_receive(call, core.as_mut(), &SystemClock, &RealAddressApi)
                })
                .unwrap()
                .join()
                .unwrap()
        });
        fx.b.finish_receive(&s.m, &mut s.node, done);
        let shown = fx.b.receive(&s.m, &s.node, Duration::ZERO);
        assert_eq!(shown.wallet, Some((0, e)));
        let address = shown
            .address
            .unwrap_or_else(|| panic!("epoch {e}: {:?} {:?}", shown.state, shown.shown));
        assert_eq!(expected[0], address);
        let info = json(
            &fx.r
                .cli(&[&format!("-rpcwallet={wallet}"), "getaddressinfo", &address]),
        );
        assert_eq!(info["ismine"], true);
        let txid =
            fx.r.cli(&["-rpcwallet=funder", "sendtoaddress", &address, AMOUNT]);
        fx.r.mine(1);
        wait_coin(&fx.r, &wallet, &txid);
        fx.read();
        let grid = fx.b.grid_read(&fx.s.m, &fx.s.node).unwrap();
        assert!(grid.complete);
        let found: Vec<_> = grid
            .wallets
            .iter()
            .flat_map(|w| {
                w.coins
                    .iter()
                    .filter(|c| c.txid == txid)
                    .map(move |c| (w.k, w.e, w.s, c.sats))
            })
            .collect();
        assert_eq!(found, [(0, e, 0, 100_000)]);
    }
}
