//! Plan 6.1 (design/PLAN_grid.md): the grid's lock-kind rows on a real Bitcoin Core 31.1 regtest
//! node, with SMALL locks (older(50), after(200 to 300), a date 30 days past): regtest cannot mine
//! the preset's 65,535-block wait or its height 1,260,000.
//!
//! Each row mints a funded test card with the real `api::create` from public test seeds
//! (`regtest_support::cards`), restores it, pays it, reads it, builds the grid model from the real
//! read (`BalanceModel::grid_read`, `Grid::build`) and asks Core whether the heir's SIGNED spend
//! is accepted (`testmempoolaccept`, which judges the next block) with the tip at the heights the
//! grid's F names: for a block wait (F = h + N; BIP 68: final in block h + N) accepted with the tip
//! at F - 1 and refused at F - 2; for a `from height` lock (F = H; final in block H + 1) accepted
//! at F and refused at F - 1.
//! `#[ignore]`d: run by `scripts/regtest.sh <core-bin-dir>` (Core 31.1).
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod regtest_support;
mod watch_support;

use std::sync::Arc;
use std::time::{Duration, Instant};

use mr_codec::api::Network as MrNetwork;
use refugium_node::node::SystemClock;
use refugium_view::balance::{BalanceModel, ClockTime, RealAddressApi};
use refugium_view::dashboard::format::{Dating, Tip};
use refugium_view::dashboard::grid::{Grid, GridCoin};
use refugium_view::restore::Step5State;
use regtest_support::cards::{self, Delta, Minted};
use regtest_support::*;
use serde_json::Value;

const AT: ClockTime = ClockTime {
    hour: 14,
    minute: 5,
};
/// A coin's value, in BTC; every spend sends it whole (the fee comes off it).
const AMOUNT: &str = "0.001";
/// A sequence that is not final, so the spend's `nLockTime` counts.
const NOT_FINAL: u64 = 0xffff_fffd;
const BIP68: &str = "non-BIP68-final";
const LOCKTIME: &str = "non-final";
const DAY: u64 = 86_400;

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

    /// The block `coin` confirmed in.
    fn height_of(&self, coin: &Coin) -> u64 {
        let tx = json(
            &self
                .r
                .cli(&["-rpcwallet=funder", "gettransaction", &coin.txid]),
        );
        tx["blockheight"].as_u64().unwrap()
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

    /// A balance read, then the grid model of the real read.
    fn read(&mut self) -> Grid {
        let call = self.b.begin_read(&self.s.m, &mut self.s.node).unwrap();
        let mut core = self.s.core(call.values());
        let done =
            refugium_view::balance::run_read(call, core.as_mut(), &SystemClock, &RealAddressApi);
        self.b.finish_read(&mut self.s.node, done, AT);
        let read = self
            .b
            .grid_read(&self.s.m, &self.s.node)
            .expect("a read with amounts");
        let kept = self.s.m.kept(&self.s.node).unwrap();
        assert_eq!(
            read.set_id, kept.set_id,
            "the grid read carries the Refugium's set id"
        );
        assert_eq!(read.set_id.len(), 16, "mr prints a set id as 16 hex digits");
        Grid::build(&read)
    }

    /// The `Dating` of the latest read's tip.
    fn dating(&self) -> Dating {
        let v = self.b.epoch_values(&self.s.m, &self.s.node).unwrap();
        Dating::Live(Tip {
            height: i64::try_from(v.blocks).unwrap(),
            time: i64::try_from(v.mediantime).unwrap(),
        })
    }

    /// A wallet of Core's that holds the test seeds' PRIVATE keys of `private` seats and the
    /// other seats' public keys, with the kept export's descriptors imported.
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

    /// Core's `testmempoolaccept` of that signed spend at the current tip.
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

/// F of cell (0, 0).
fn f_of(g: &Grid) -> Option<u64> {
    g.cell(0, 0).and_then(|c| c.first).map(|f| f.f)
}

/// Every line of cell (0, 0)'s reading and hover texts.
fn lines(fx: &Fx, g: &Grid) -> Vec<String> {
    let t = g.cell_text(0, 0, fx.dating()).expect("cell (0, 0)");
    t.reading.into_iter().chain(t.hover).collect()
}

/// The grid has a coin of the cell whose outpoint is `coin`.
fn has_coin(fx: &Fx, coin: &Coin) -> bool {
    let read = fx.b.grid_read(&fx.s.m, &fx.s.node).unwrap();
    read.wallets.iter().any(|w| {
        w.coins
            .iter()
            .any(|c: &GridCoin| c.txid == coin.txid && u64::from(c.vout) == coin.vout)
    })
}

// ---- grp_regtest_coin_opening_oldest ----------------------------------------------------

/// 6.1: F of the cell is the oldest coin's h + N, and Core accepts the heir's spend of that coin
/// with the tip at F - 1 and refuses it at F - 2; after that coin is refreshed and confirmed the
/// next read's F is the next coin's (no value kept from the read before).
#[test]
#[ignore = "needs Bitcoin Core: scripts/regtest.sh"]
fn grp_regtest_coin_opening_oldest() {
    let template = "wsh(or_d(pk(@0),and_v(v:pkh(@1),older(50))))";
    let Some(mut fx) = Fx::new("grid-oldest", template, 2, Delta::None) else {
        return;
    };
    let owner = fx.signer("owner", &[0]);
    let heir = fx.signer("heir", &[1]);
    let oldest = fx.pay(0);
    fx.mine_to(109);
    let next = fx.pay(1);
    let (h1, h2) = (fx.height_of(&oldest), fx.height_of(&next));
    assert!(h1 < h2, "two blocks apart: {h1} {h2}");
    let g = fx.read();
    assert!(has_coin(&fx, &oldest) && has_coin(&fx, &next));
    let f = f_of(&g).expect("F of a funded wait cell");
    assert_eq!(f, h1 + 50, "the oldest coin's h + N, not the newest coin's");
    let wait = (50, 0);
    for at in [f - 2, f - 1] {
        fx.mine_to(at);
        fx.expect("oldest coin", &heir, &oldest, wait, f - 1, BIP68);
    }
    // The owner moves the oldest coin; a block confirms it.
    let hex = fx.signed(&owner, &oldest, NOT_FINAL, 0);
    fx.r.cli(&["sendrawtransaction", &hex]);
    fx.r.mine(1);
    let g = fx.read();
    assert!(!has_coin(&fx, &oldest), "the moved coin is gone");
    let f2 = f_of(&g).expect("F of the next coin");
    assert_eq!(f2, h2 + 50, "the next coin's h + N");
    assert_ne!(f2, f, "no cached F");
    fx.mine_to(f2 - 1);
    fx.expect("next coin", &heir, &next, wait, f2 - 1, BIP68);
}

// ---- grp_regtest_wait_cell_floor -------------------------------------------------------

/// 6.1: with a `from height` floor ahead and a wait, F is the later of h + N and the floor, and
/// Core refuses the heir's spend until the tip is at the floor though the wait ended long before;
/// the empty cell's T-GR-116 names the floor's block; a date floor in the past gives T-GR-113
/// absent and F = h + N.
#[test]
#[ignore = "needs Bitcoin Core: scripts/regtest.sh"]
fn grp_regtest_wait_cell_floor() {
    let template = "wsh(or_d(pk(@0),and_v(v:pkh(@1),and_v(v:older(50),after(300)))))";
    if let Some(mut fx) = Fx::new("grid-floor", template, 2, Delta::Blocks(52_560)) {
        let heir = fx.signer("heir", &[1]);
        let g = fx.read();
        let empty = g.cell(0, 0).expect("cell (0, 0)");
        assert_eq!(
            empty.new_opening,
            Some(300),
            "T-GR-116 names the floor's block, not h + N"
        );
        assert!(
            lines(&fx, &g).iter().any(|l| l.contains("block 300")),
            "T-GR-116 text: {:?}",
            lines(&fx, &g)
        );
        let c1 = fx.pay(0);
        let h = fx.height_of(&c1);
        assert!(h + 50 < 300, "the wait ends before the floor: {h}");
        let g = fx.read();
        assert_eq!(f_of(&g), Some(300), "the later of h + N and the floor");
        for at in [299, 300] {
            fx.mine_to(at);
            fx.expect("the heir", &heir, &c1, (50, 300), 300, LOCKTIME);
        }
    }
    // A date floor in the past: T-GR-113 is absent and F is h + N.
    let past = unix() - 30 * DAY;
    let template = format!("wsh(or_d(pk(@0),and_v(v:pkh(@1),and_v(v:older(50),after({past})))))");
    if let Some(mut fx) = Fx::new("grid-floor-past", &template, 2, Delta::Seconds(31_536_000)) {
        let heir = fx.signer("heir", &[1]);
        let c1 = fx.pay(0);
        let h = fx.height_of(&c1);
        let g = fx.read();
        assert_eq!(f_of(&g), Some(h + 50), "the floor date is reached: h + N");
        assert!(
            lines(&fx, &g)
                .iter()
                .all(|l| !l.contains("at the earliest") && !l.contains("whichever")),
            "T-GR-113 absent: {:?}",
            lines(&fx, &g)
        );
        for at in [h + 48, h + 49] {
            fx.mine_to(at);
            fx.expect("the heir", &heir, &c1, (50, past), h + 49, BIP68);
        }
    }
}

// ---- grp_regtest_second_date_opens -----------------------------------------------------

/// Two heirs with a date each, the first date beside a wait: once the second date is past too, its
/// heir spends every coin at once (Core's own judgement), so the cell, the wallet's page and the
/// arrived banner say open, not the first heir's far later block.
#[test]
#[ignore = "needs Bitcoin Core: scripts/regtest.sh"]
fn grp_regtest_second_date_opens() {
    let day = unix() / DAY;
    let (first, second) = ((day - 60) * DAY, (day - 30) * DAY);
    let template = format!(
        "wsh(or_i(pk(@0),or_i(and_v(v:pkh(@1),and_v(v:after({first}),older(5000))),and_v(v:pkh(@2),after({second})))))"
    );
    let delta = Delta::Seconds(31_536_000);
    let Some(mut fx) = Fx::new("grid-second-date", &template, 3, delta) else {
        return;
    };
    let (waits, dated) = (fx.signer("waits", &[1]), fx.signer("dated", &[2]));
    let coin = fx.pay(0);
    let h = fx.height_of(&coin);
    let g = fx.read();
    let tip = fx.tip();
    // Core: the second heir at once, the first only in block h + 5000.
    assert_eq!(fx.judge(&dated, &coin, NOT_FINAL, second), Ok(()));
    let early = fx.judge(&waits, &coin, 5_000, first);
    assert_eq!(early, Err(BIP68.to_owned()));
    let cell = g.cell(0, 0).unwrap();
    let page = fx.b.wallet_screen(&fx.s.m, &fx.s.node, 0, 0, "Savings");
    let page = page.expect("the wallet's page");
    let read = fx.b.grid_read(&fx.s.m, &fx.s.node).unwrap();
    let arrived = refugium_view::dashboard::grid::banner::arrived(&read);
    eprintln!(
        "tip {tip}, coin at {h}: first {:?}, tag {:?}",
        cell.first, cell.tag
    );
    eprintln!("cell: {:#?}", lines(&fx, &g));
    eprintln!(
        "page: note {:?}, card {:?}, rows {:?}",
        page.note, page.card, page.rows
    );
    eprintln!("page: lanes {:?}", page.lanes);
    eprintln!("arrived: {}", arrived.len());
    let f = f_of(&g).expect("an opening");
    assert!(
        f <= tip,
        "the cell opens at {f}, Core lets the heir spend at {tip}"
    );
    let far = format!("{:?}", (&page.card, &page.rows, &page.lanes));
    assert!(!far.contains(&(h + 5_000).to_string()), "{far}");
}

// ---- grp_regtest_cell_both_dates -------------------------------------------------------

/// 6.1: a date wallet with a `from height` ahead and a past `from <date>` (the B2 card): both
/// date lines (T-GR-105 second line, T-GR-106 in the hover), and Core accepts the heir's spend
/// at the first moment: the date's heir at once, the height's heir at F.
#[test]
#[ignore = "needs Bitcoin Core: scripts/regtest.sh"]
fn grp_regtest_cell_both_dates() {
    // The date (2 days ahead) comes before the estimate of block 450 (about 3.5 days): the cell
    // shows both lines. mr's date lock and the height lock are separate paths of the B2 card.
    let t = unix() + 2 * DAY;
    let template =
        format!("wsh(or_d(pk(@0),or_i(and_v(v:pkh(@1),after(450)),and_v(v:pkh(@2),after({t})))))");
    let delta = Delta::Both(52_560, 31_536_000);
    let Some(mut fx) = Fx::new("grid-both", &template, 3, delta) else {
        return;
    };
    let (height_heir, date_heir) = (fx.signer("height", &[1]), fx.signer("date", &[2]));
    let c1 = fx.pay(0);
    let g = fx.read();
    let all = lines(&fx, &g);
    let date = ymd(t);
    assert!(
        all.iter()
            .any(|l| l == &format!("opens {date} at the latest")),
        "T-GR-105: {all:?}"
    );
    assert!(
        all.iter().any(|l| l.contains(&format!(
            "itself opens to your heirs on {date}, if that comes first."
        ))),
        "T-GR-106: {all:?}"
    );
    let f = f_of(&g).expect("F of the cell");
    assert_eq!(f, 450, "F is the height lock");
    // Neither lock is reached yet.
    fx.expect(
        "the date's heir",
        &date_heir,
        &c1,
        (NOT_FINAL, t),
        u64::MAX,
        LOCKTIME,
    );
    fx.expect(
        "the height's heir",
        &height_heir,
        &c1,
        (NOT_FINAL, 450),
        f,
        LOCKTIME,
    );
    // The first moment is the date: Core's clock passes it (mock time), a dozen blocks carry the
    // median time over it, and the date's heir is accepted with the tip far before F.
    fx.r.cli(&["setmocktime", &(t + 3600).to_string()]);
    fx.r.mine(12);
    assert!(fx.tip() < f - 1, "the tip {} is before F {f}", fx.tip());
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
        (NOT_FINAL, 450),
        f,
        LOCKTIME,
    );
    // The height's heir at F.
    for at in [f - 1, f] {
        fx.mine_to(at);
        fx.expect(
            "the height's heir",
            &height_heir,
            &c1,
            (NOT_FINAL, 450),
            f,
            LOCKTIME,
        );
    }
}
