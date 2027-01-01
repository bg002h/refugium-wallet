//! A random comparison of Send's waiting and dated answers with Bitcoin Core. The
//! truth is a second transaction made without the program (raw, one coin, the path's own lock and
//! sequence, signed by a Core wallet with that path's keys only). At every tip around every
//! boundary the program's payments are held against it.
#![allow(clippy::unwrap_used, clippy::needless_range_loop, dead_code)]

mod regtest_support;
mod watch_support;

include!("regtest_support/heir.rs");

use bitcoin::Transaction;
use bitcoin::consensus::encode::deserialize_hex;
use std::collections::{BTreeMap, BTreeSet};

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    fn n(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

const FLAG: u32 = 1 << 22;
static SAVED: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
const DAY: u64 = 86_400;

#[derive(Clone, Debug, PartialEq, Eq)]
struct Path {
    keys: Vec<usize>,
    date: u32,
    wait: u32,
}

struct Shape {
    name: String,
    template: String,
    seats: usize,
    paths: Vec<Path>,
}

fn ks(keys: &[usize]) -> String {
    if keys.len() == 1 {
        format!("pkh(@{})", keys[0])
    } else {
        let l: Vec<String> = keys.iter().map(|k| format!("@{k}")).collect();
        format!("multi({},{})", keys.len(), l.join(","))
    }
}

fn branch(keys: &[usize], date: u32, wait: u32) -> String {
    let k = ks(keys);
    match (date, wait) {
        (0, w) => format!("and_v(v:{k},older({w}))"),
        (d, 0) => format!("and_v(v:{k},after({d}))"),
        (d, w) => format!("and_v(v:{k},and_v(v:older({w}),after({d})))"),
    }
}

/// now: the median time at minting; h: the height there.
fn drawn(r: &mut Rng, i: u64, now: u64, h: u64) -> Shape {
    let height = |r: &mut Rng| (h + 60 + r.n(60)) as u32;
    let time = |r: &mut Rng| {
        let t = now + 3 * DAY + r.n(40 * DAY);
        // One in four at midnight, one a second after it, one a second before it, one anywhere.
        (match r.n(4) {
            0 => t / DAY * DAY,
            1 => t / DAY * DAY + 1,
            2 => t / DAY * DAY - 1,
            _ => t,
        }) as u32
    };
    let blocks = |r: &mut Rng| [1, 2, 3 + r.n(30) as u32][r.n(3) as usize];
    let units = |r: &mut Rng| {
        FLAG | [
            1,
            168,
            169,
            170,
            1 + r.n(2000) as u32,
            1 + r.n(9000) as u32,
            337,
        ][r.n(7) as usize]
    };
    let row = i % 24;
    let (d, t, b, u) = (height(r), time(r), blocks(r), units(r));
    let one = |name: &str, date: u32, wait: u32, keys: &[usize]| {
        let seats = keys.iter().max().unwrap() + 1;
        Shape {
            name: name.into(),
            template: format!("wsh(or_i(pk(@0),{}))", branch(keys, date, wait)),
            seats,
            paths: vec![
                Path {
                    keys: vec![0],
                    date: 0,
                    wait: 0,
                },
                Path {
                    keys: keys.to_vec(),
                    date,
                    wait,
                },
            ],
        }
    };
    let many = |name: &str, legs: Vec<(Vec<usize>, u32, u32)>| {
        let mut paths = vec![Path {
            keys: vec![0],
            date: 0,
            wait: 0,
        }];
        let mut body = String::new();
        for (n, (keys, date, wait)) in legs.iter().enumerate() {
            let b = branch(keys, *date, *wait);
            body = if n == 0 {
                b
            } else {
                format!("or_i({b},{body})")
            };
            paths.push(Path {
                keys: keys.clone(),
                date: *date,
                wait: *wait,
            });
        }
        let seats = paths.iter().flat_map(|p| p.keys.clone()).max().unwrap() + 1;
        Shape {
            name: name.into(),
            template: format!("wsh(or_d(pk(@0),{body}))"),
            seats,
            paths,
        }
    };
    match row {
        0 => one("block date", d, 0, &[1]),
        1 => one("calendar date", t, 0, &[1]),
        2 => one("block rest", 0, b, &[1]),
        3 => one("days rest", 0, u, &[1]),
        4 => one("block rest, block date", d, b, &[1]),
        5 => one("days rest, block date", d, u, &[1]),
        6 => one("block rest, calendar date", t, b, &[1]),
        7 => one("days rest, calendar date", t, u, &[1]),
        8 => one("group of two, calendar date", t, 0, &[1, 2]),
        9 => one("group of three, days rest", 0, u, &[1, 2, 3]),
        10 => one("group of two, days rest and date", t, u, &[2, 1]),
        11 => {
            // Fewer keys later: 3 of 3, then any 2 after the wait or the date.
            let k = r.n(3);
            let lock = match k {
                0 => format!("sln:older({b})"),
                1 => format!("sln:older({u})"),
                _ => format!("sln:after({t})"),
            };
            let (date, wait) = match k {
                0 => (0, b),
                1 => (0, u),
                _ => (t, 0),
            };
            let mut paths = vec![Path {
                keys: vec![0, 1, 2],
                date: 0,
                wait: 0,
            }];
            for keys in [vec![0, 1], vec![0, 2], vec![1, 2]] {
                paths.push(Path { keys, date, wait });
            }
            Shape {
                name: "fewer keys later".into(),
                template: format!("wsh(thresh(3,pk(@0),s:pk(@1),s:pk(@2),{lock}))"),
                seats: 3,
                paths,
            }
        }
        12 => {
            let u2 = FLAG | ((u & 0xffff) + 1 + r.n(900) as u32);
            many(
                "two heirs, two days waits",
                vec![(vec![1], 0, u), (vec![2], 0, u2)],
            )
        }
        13 => many("both clocks", vec![(vec![1], 0, b), (vec![2], 0, u)]),
        14 => many(
            "both clocks and a date",
            vec![
                (vec![1], t, b),
                (vec![2, 3], 0, u),
                (vec![4], t + 1 + r.n(5 * DAY) as u32, 0),
            ],
        ),
        15 => many(
            "dates and rests",
            vec![
                (vec![1], d, 0),
                (vec![2], d + 7, u),
                (vec![3, 4], 0, u),
                (vec![5], 0, b),
            ],
        ),
        _ => {
            // Any mix of one to four legs from a small pool of locks, so that locks meet.
            let kind = r.n(3);
            let (t2, d2) = (time(r), height(r));
            let (b2, u2) = (blocks(r), units(r));
            let mut legs = Vec::new();
            let mut next = 1;
            for _ in 0..1 + r.n(4) {
                let n = 1 + (r.n(5) / 3) as usize + (r.n(8) / 7) as usize;
                let keys: Vec<usize> = (next..next + n).collect();
                next += n;
                let date = match (kind, r.n(2)) {
                    (0, 0) | (2, 0) => [d, d2][r.n(2) as usize],
                    (1, _) | (2, _) => [t, t2][r.n(2) as usize],
                    _ => [d, d2][r.n(2) as usize],
                };
                let wait = [b, b2, u, u2][r.n(4) as usize];
                legs.push(match r.n(3) {
                    0 => (keys, date, 0),
                    1 => (keys, 0, wait),
                    _ => (keys, date, wait),
                });
            }
            many("a mix", legs)
        }
    }
}

/// The seats in the order the template names them, as `create` wants them.
fn draw(r: &mut Rng, i: u64, now: u64, h: u64) -> Shape {
    let mut s = drawn(r, i, now, h);
    let mut order: Vec<usize> = Vec::new();
    for x in s.template.split('@').skip(1) {
        let n = x.chars().next().unwrap().to_digit(10).unwrap() as usize;
        assert!(!x.chars().nth(1).unwrap().is_ascii_digit());
        if !order.contains(&n) {
            order.push(n);
        }
    }
    let new = |k: usize| order.iter().position(|o| *o == k).unwrap();
    for (old, _) in order.iter().enumerate() {
        s.template = s
            .template
            .replace(&format!("@{old}"), &format!("#{}", new(old)));
    }
    s.template = s.template.replace('#', "@");
    for p in &mut s.paths {
        p.keys = p.keys.iter().map(|k| new(*k)).collect();
    }
    s
}

#[derive(Default)]
struct Tally {
    tips: usize,
    refused: usize,
    built: usize,
    judged: usize,
    core_yes: usize,
    bad: Vec<String>,
    late: BTreeMap<String, usize>,
}

struct Coin {
    txid: String,
    vout: u32,
    sats: u64,
    script: String,
    age_from: u64,
    parent: u64,
}

fn info(f: &Fx) -> (u64, u64) {
    let v: Value = serde_json::from_str(&f.r.cli(&["getblockchaininfo"])).unwrap();
    (
        v["blocks"].as_u64().unwrap(),
        v["mediantime"].as_u64().unwrap(),
    )
}

/// The median time of the chain becomes exactly `t` (it is below `t` before).
fn median_to(f: &Fx, t: u64) {
    let (_, m) = info(f);
    if m >= t {
        return;
    }
    f.r.cli(&["setmocktime", &t.to_string()]);
    f.mine(6);
    let (_, m) = info(f);
    assert!(m <= t, "{m} {t}");
    if m < t {
        f.mine(1);
    }
    assert_eq!(info(f).1, t);
}

fn coin(f: &Fx, addr: &str, sats: u64) -> Coin {
    let (h, m) = info(f);
    let amount = format!("0.{sats:08}");
    let txid =
        f.r.cli(&["-rpcwallet=funder", "sendtoaddress", addr, &amount]);
    f.mine(1);
    let raw: Value = serde_json::from_str(&f.r.cli(&[
        "-rpcwallet=funder",
        "gettransaction",
        &txid,
        "true",
        "true",
    ]))
    .unwrap();
    assert_eq!(raw["confirmations"], 1);
    let out = raw["decoded"]["vout"]
        .as_array()
        .unwrap()
        .iter()
        .find(|o| o["scriptPubKey"]["address"] == json!(addr))
        .unwrap()
        .clone();
    Coin {
        txid,
        vout: u32::try_from(out["n"].as_u64().unwrap()).unwrap(),
        sats,
        script: out["scriptPubKey"]["hex"].as_str().unwrap().into(),
        age_from: h + 1,
        parent: m,
    }
}

/// The own payment of coin `c` by path `p`: Core's wallet `w` completes it, nothing of the program.
fn raw(f: &Fx, c: &Coin, p: &Path, w: &str) -> String {
    let to = f.r.cli(&["-rpcwallet=funder", "getnewaddress"]);
    let seq = if p.wait > 0 { p.wait } else { 0xffff_fffe };
    let hex = f.r.cli(&[
        "createrawtransaction",
        &json!([{"txid": c.txid, "vout": c.vout, "sequence": seq}]).to_string(),
        &json!([{to: format!("0.{:08}", c.sats - 5000)}]).to_string(),
        &p.date.to_string(),
    ]);
    // The descriptor wallet knows the script of the coin; the amount comes with prevtxs.
    let got: Value = serde_json::from_str(&f.r.cli(&[
        &format!("-rpcwallet={w}"),
        "listunspent",
        "0",
        "9999999",
    ]))
    .unwrap();
    let ws = got
        .as_array()
        .unwrap()
        .iter()
        .find(|x| x["txid"] == json!(c.txid));
    let mut prev = json!({"txid": c.txid, "vout": c.vout, "scriptPubKey": c.script,
        "amount": format!("0.{:08}", c.sats)});
    if let Some(ws) = ws.and_then(|x| x.get("witnessScript")) {
        prev["witnessScript"] = ws.clone();
    }
    let out: Value = serde_json::from_str(&f.r.cli(&[
        &format!("-rpcwallet={w}"),
        "signrawtransactionwithwallet",
        &hex,
        &json!([prev]).to_string(),
    ]))
    .unwrap();
    assert_eq!(out["complete"], json!(true), "{out}");
    out["hex"].as_str().unwrap().into()
}

fn midnight_after(t: u64) -> u64 {
    t.div_ceil(DAY) * DAY
}

fn one_wallet(r: &mut Rng, i: u64, t: &mut Tally) {
    let now = unix();
    let s = draw(r, i, now, 102);
    let has = |time: bool| {
        s.paths
            .iter()
            .any(|p| p.date > 0 && (p.date >= 500_000_000) == time)
    };
    let delta = match (has(false), has(true)) {
        (false, false) => Delta::None,
        (true, false) => Delta::Blocks(52_560),
        (false, true) => Delta::Seconds(31_536_000),
        _ => Delta::Both(52_560, 31_536_000),
    };
    let tag = format!("own-{i}");
    let mut f = match Fx::try_with_row(&tag, &s.template, s.seats, delta, None) {
        Ok(Some(f)) => f,
        Ok(None) => panic!("no Core"),
        Err(cards::DrawRefusal::HotCold(reason)) => panic!("{}: {reason}", s.template),
        Err(cards::DrawRefusal::Shape(reason)) => {
            eprintln!("REFUSED {i} {}: {} ({reason})", s.name, s.template);
            t.refused += 1;
            return;
        }
    };
    eprintln!("WALLET {i} {}: {}", s.name, s.template);
    let recv: Vec<String> = (0..3).map(|n| f.addr(0, n)).collect();
    let change = f.descs().iter().position(|d| d.change).unwrap();
    let chg = f.addr(change, 0);
    for (n, p) in s.paths.iter().enumerate() {
        f.signer_for(&p.keys, &format!("p{n}"), 2);
    }
    // Coins: an old one, one in the next block (another parent time), one some days later on the
    // change chain, one young.
    let mut coins = vec![coin(&f, &recv[0], 100_000 + r.n(50_000))];
    let (_, m) = info(&f);
    if r.n(2) == 0 {
        median_to(&f, m + 1 + r.n(3000));
    }
    coins.push(coin(&f, &recv[1], 100_000 + r.n(50_000)));
    let gap = [700, 40_000, 86_400, 300_000][r.n(4) as usize] + r.n(500);
    let (_, m) = info(&f);
    median_to(&f, m + gap);
    coins.push(coin(&f, &chg, 100_000 + r.n(50_000)));
    let truth: Vec<Vec<String>> = coins
        .iter()
        .map(|c| {
            s.paths
                .iter()
                .enumerate()
                .map(|(n, p)| raw(&f, c, p, &format!("p{n}")))
                .collect()
        })
        .collect();

    // Boundaries, each as (height or none, time or none).
    let mut times = BTreeSet::new();
    let mut heights = BTreeSet::new();
    for p in &s.paths {
        if p.date >= 500_000_000 {
            for b in [u64::from(p.date), midnight_after(u64::from(p.date))] {
                times.extend([b - 1, b, b + 1]);
            }
        } else if p.date > 0 {
            heights.extend([
                u64::from(p.date) - 1,
                u64::from(p.date),
                u64::from(p.date) + 1,
            ]);
        }
        for c in &coins {
            if p.wait & FLAG != 0 {
                let b = c.parent + 512 * u64::from(p.wait & 0xffff);
                times.extend([b - 1, b, b + 1]);
            } else if p.wait > 0 {
                let b = c.age_from + u64::from(p.wait) - 1;
                heights.extend([b - 1, b, b + 1]);
            }
        }
    }
    // An unconfirmed coin is there all the time.
    f.r.cli(&["-rpcwallet=funder", "sendtoaddress", &recv[2], "0.00200000"]);
    let mut times: Vec<u64> = times.into_iter().collect();
    let heights: Vec<u64> = heights.into_iter().collect();
    // At most 16 times: the first and last six and a random rest.
    while times.len() > 16 {
        let at = 6 + r.n(times.len() as u64 - 12) as usize;
        times.remove(at);
    }
    let first_coin = coins.len();
    assert_eq!(first_coin, 3);
    let mut stops: Vec<(bool, u64)> = Vec::new();
    // Heights first or times first, by draw: the other clock runs along.
    if r.n(2) == 0 {
        stops.extend(heights.iter().map(|h| (false, *h)));
        stops.extend(times.iter().map(|h| (true, *h)));
    } else {
        stops.extend(times.iter().map(|h| (true, *h)));
        stops.extend(heights.iter().map(|h| (false, *h)));
    }
    for (is_time, v) in stops {
        let (h, m) = info(&f);
        if is_time {
            if m >= v {
                continue;
            }
            // Keeps the unconfirmed coin unconfirmed no longer than one block: send another after.
            median_to(&f, v);
        } else {
            if h >= v {
                continue;
            }
            f.mine(u32::try_from(v - h).unwrap());
        }
        f.r.cli(&["-rpcwallet=funder", "sendtoaddress", &recv[2], "0.00200000"]);
        stop(&mut f, r, &s, &coins, &truth, t, i);
    }
}

fn stop(
    f: &mut Fx,
    r: &mut Rng,
    s: &Shape,
    coins: &[Coin],
    truth: &[Vec<String>],
    t: &mut Tally,
    i: u64,
) {
    t.tips += 1;
    let (h, m) = info(f);
    let at = format!("wallet {i} ({}) tip {h} median {m}", s.name);
    // What Core takes now, coin by coin and path by path.
    let core: Vec<Vec<bool>> = truth
        .iter()
        .map(|c| c.iter().map(|x| f.refused(x).is_none()).collect())
        .collect();
    t.core_yes += core.iter().flatten().filter(|x| **x).count();
    f.read();
    let label = "member (0, 0)";
    let choices = {
        let mut send = SendModel::new();
        let k = f
            .view(&send)
            .from
            .iter()
            .position(|x| x.label.starts_with(label))
            .unwrap();
        assert!(send.choose_from(&f.b, &f.s.m, &f.s.node, k));
        f.view(&send).signers.map_or_else(Vec::new, |s| s.choices)
    };
    // offered[path][coin]
    let mut offered = vec![vec![false; coins.len()]; s.paths.len()];
    for answer in 0..choices.len().max(1) {
        if choices.get(answer).is_some_and(|c| c.off.is_some()) {
            let c = &choices[answer];
            eprintln!("OFF {at}: {} | {:?}", c.label, c.lines);
            continue;
        }
        let part = r.n(3) == 0;
        let (mut send, v) = f.send_as(label, answer, part.then_some("0.00030000"));
        let Some(review) = v.review.clone() else {
            t.bad
                .push(format!("NOBUILD {at}: answer {answer} {:?}", v.result));
            continue;
        };
        t.built += 1;
        let psbt = f.save(
            &mut send,
            &format!(
                "own-{i}-{}",
                SAVED.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
            ),
        );
        let name = choices
            .get(answer)
            .map_or("today", |c| c.label.as_str())
            .to_owned();
        eprintln!("BUILT {at}: {name} | {}", review.not_signed);
        let mut anyone = false;
        for (n, p) in s.paths.iter().enumerate() {
            let Some(hex) = f.signed_by(&format!("p{n}"), &psbt) else {
                continue;
            };
            t.judged += 1;
            let no = f.refused(&hex);
            if let Some(no) = &no {
                t.bad
                    .push(format!("EARLY {at}: {name}: path {p:?} signs, Core: {no}"));
            }
            anyone = true;
            let tx: Transaction = deserialize_hex(&hex).unwrap();
            let fee = review.inputs_sum - tx.output.iter().map(|o| o.value.to_sat()).sum::<u64>();
            if fee != review.fee || fee < 2 * tx.vsize() as u64 {
                t.bad
                    .push(format!("FEE {at}: {name} {fee} {} vB", tx.vsize()));
            }
            for (k, c) in coins.iter().enumerate() {
                if tx
                    .input
                    .iter()
                    .any(|x| x.previous_output.txid.to_string() == c.txid)
                {
                    offered[n][k] = true;
                    if !core[k][n] && no.is_none() {
                        t.bad.push(format!("ORACLE {at}: {name}: {p:?} coin {k}"));
                    }
                } else if !part && core[k][n] && p.wait > 0 {
                    // Everything that has rested leaves nothing out.
                    if is_own_answer(p, &name) {
                        t.bad.push(format!("LEFTOUT {at}: {name}: {p:?} coin {k}"));
                    }
                }
                if part {
                    offered[n][k] = offered[n][k] || core[k][n];
                }
            }
        }
        if !anyone {
            t.bad.push(format!("NOBODY {at}: {name}: no path signs"));
        }
    }
    for (n, p) in s.paths.iter().enumerate() {
        for k in 0..coins.len() {
            if core[k][n] && !offered[n][k] {
                let rounding = p.date >= 500_000_000 && m <= midnight_after(u64::from(p.date));
                let key = format!("{} | {p:?} | day not over: {rounding}", s.name);
                *t.late.entry(format!("wallet {i} {key}")).or_default() += 1;
            }
        }
    }
}

fn is_own_answer(p: &Path, name: &str) -> bool {
    let words = if p.wait & FLAG != 0 {
        let s = u64::from(p.wait & 0xffff) * 512;
        let d = (s - 511).div_ceil(DAY);
        if d == 1 {
            "about 1 day".to_owned()
        } else {
            format!("about {d} days")
        }
    } else {
        format!("{} block", p.wait)
    };
    name.contains(&words) && name.contains("date") == (p.date > 0)
}

#[test]
fn draw_refuses_an_unsupported_template_shape() {
    let result = cards::mint_with_row("wsh(unknown(@0))", 1, 102, 1_800_000_000, Delta::None, None);
    assert!(
        matches!(result, Err(cards::DrawRefusal::Shape(reason)) if reason.starts_with("template: "))
    );
}

#[test]
#[should_panic(expected = "create:")]
fn draw_fails_on_a_missing_seat() {
    // The template parses, but the fixture supplies no key for the second seat.
    let _ = cards::mint_with_row(
        "wsh(multi(2,@0,@1))",
        1,
        102,
        1_800_000_000,
        Delta::None,
        None,
    );
}

fn shard(n: u64) {
    let per = std::env::var("RW_HEIR_WALLETS").map_or(1, |x| x.parse().unwrap());
    let base = std::env::var("RW_HEIR_SEED").map_or(31_318, |x| x.parse::<u64>().unwrap());
    let mut t = Tally::default();
    for j in 0..per {
        let i = n + 8 * j;
        one_wallet(&mut Rng(base * 1000 + i), i, &mut t);
    }
    for b in &t.bad {
        eprintln!("BAD {b}");
    }
    for (k, v) in &t.late {
        eprintln!("LATE {v} x {k}");
    }
    eprintln!(
        "TALLY refused {} tips {} built {} judged {} core_yes {} bad {} late {}",
        t.refused,
        t.tips,
        t.built,
        t.judged,
        t.core_yes,
        t.bad.len(),
        t.late.len()
    );
    assert!(t.bad.is_empty());
    assert!(
        t.judged > 0,
        "shard {n} judged no payments ({} refused)",
        t.refused
    );
}

macro_rules! shards { ($($name:ident $n:literal)*) => { $(
    #[test]
    #[ignore = "needs Bitcoin Core"]
    fn $name() { shard($n); }
)* } }
shards! { regtest_pw_random_0 0 regtest_pw_random_1 1 regtest_pw_random_2 2 regtest_pw_random_3 3 regtest_pw_random_4 4 regtest_pw_random_5 5 regtest_pw_random_6 6 regtest_pw_random_7 7 }

/// The inputs (txid, vout, sequence), the locktime and the Review of the payment `send` builds.
type Built = (Vec<(String, u64, u64)>, u64, Vec<String>);
fn built(f: &mut Fx, send: &mut SendModel) -> Option<Built> {
    f.build(send);
    let v = f.view(send);
    let Some(rv) = v.review else {
        eprintln!("ROW   result {:?}", v.result);
        return None;
    };
    static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let p = f.save(send, &format!("edge{n}"));
    let d = f.decode(&p);
    let ins = d["tx"]["vin"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| {
            (
                i["txid"].as_str().unwrap().to_owned(),
                i["vout"].as_u64().unwrap(),
                i["sequence"].as_u64().unwrap(),
            )
        })
        .collect();
    Some((ins, d["tx"]["locktime"].as_u64().unwrap(), rv.lines))
}

/// 65,535 units, with a coin of block 1 (a block's own reward) and one of the tip block.
#[test]
#[ignore = "needs Bitcoin Core"]
fn regtest_pw_longest_wait_and_first_block() {
    let u = FLAG | 65_535;
    let mut f = Fx::new(
        "edge-u",
        &format!("wsh(or_d(pk(@0),and_v(v:pkh(@1),older({u}))))"),
        2,
        Delta::None,
    )
    .unwrap();
    let one = f.r.cli(&["getblockhash", "1"]);
    f.r.cli(&["invalidateblock", &one]);
    let a = f.addr(0, 0);
    f.r.cli(&["generatetoaddress", "1", &a]);
    f.r.cli(&["generatetoaddress", "101", &f.funder.clone()]);
    // Every non-genesis block has changed. Read the replacement chain
    // explicitly before testing the age of its first coin.
    f.s.run(|m, n| m.begin_read_again(n));
    assert_eq!(f.s.state(), refugium_view::restore::Step6State::Watching);
    f.signer_for(&[1], "heir", 3);
    let genesis: Value =
        serde_json::from_str(&f.r.cli(&["getblockheader", &f.r.cli(&["getblockhash", "0"])]))
            .unwrap();
    let g = genesis["mediantime"].as_u64().unwrap();
    let heir = Path {
        keys: vec![1],
        date: 0,
        wait: u,
    };
    let block1: Value =
        serde_json::from_str(&f.r.cli(&["getblock", &f.r.cli(&["getblockhash", "1"]), "2"]))
            .unwrap();
    let old = Coin {
        txid: block1["tx"][0]["txid"].as_str().unwrap().into(),
        vout: 0,
        sats: 0,
        script: String::new(),
        age_from: 1,
        parent: g,
    };
    let addr = f.addr(0, 1);
    let c = coin(&f, &addr, 100_000);
    let truth = raw(&f, &c, &heir, "heir");
    let opens = c.parent + 512 * 65_535;
    eprintln!("ROW genesis {g} now {:?} opens {opens}", info(&f));
    for t in [0, opens - 1, opens, opens + 1] {
        median_to(&f, t);
        let last = coin(&f, &f.addr(0, 2), 50_000);
        let (h, m) = info(&f);
        let core: Value =
            serde_json::from_str(&f.r.cli(&["testmempoolaccept", &json!([truth]).to_string()]))
                .unwrap();
        f.read();
        let mut send = SendModel::new();
        assert!(send.choose_from(&f.b, &f.s.m, &f.s.node, 0));
        let v = f.view(&send);
        let ch = &v.signers.as_ref().unwrap().choices[1];
        eprintln!(
            "ROW tip {h} median {m}: {} | off {:?} | {:?} | core {}",
            ch.label, ch.off, ch.lines, core[0]["allowed"]
        );
        assert!(send.choose_signer(&f.b, &f.s.m, &f.s.node, 1));
        send.edit_pay_to(&f.r.cli(&["-rpcwallet=funder", "getnewaddress"]));
        send.set_everything(true);
        send.edit_fee("2");
        let (ins, lock, _) = built(&mut f, &mut send).unwrap();
        eprintln!("ROW   inputs {ins:?} lock {lock}");
        assert!(ins.iter().any(|i| i.0 == old.txid));
        assert!(!ins.iter().any(|i| i.0 == last.txid));
        assert_eq!(
            ins.iter().any(|i| i.0 == c.txid),
            core[0]["allowed"] == json!(true)
        );
        assert!(ins.iter().all(|i| i.2 == u64::from(u)));
    }
}

/// One Send, its answer changed again and again: nothing of an earlier answer stays. Two epochs.
#[test]
#[ignore = "needs Bitcoin Core"]
fn regtest_pw_answer_changed() {
    let t = unix() / DAY * DAY + 5 * DAY + 777;
    let mut f = Fx::new(
        "edge-a",
        &format!(
            "wsh(or_d(pk(@0),or_i(and_v(v:pkh(@1),older(10)),or_i(and_v(v:pkh(@2),older({})),or_i(and_v(v:multi(2,@3,@4),and_v(v:older(3),after({t}))),and_v(v:pkh(@5),after({})))))))",
            FLAG | 200,
            t + DAY
        ),
        6,
        Delta::Seconds(31_536_000),
    )
    .unwrap();
    let ds = f.descs();
    for d in &ds {
        eprintln!("ROW desc {} change {}", d.label, d.change);
    }
    let at = |e: usize| {
        ds.iter()
            .position(|d| !d.change && d.label.starts_with(&format!("member ({e}, 0)")))
            .unwrap()
    };
    let mut have: Vec<BTreeMap<String, u64>> = vec![BTreeMap::new(), BTreeMap::new()];
    for e in 0..2 {
        for n in 0..2 {
            let a = f.addr(at(e), n);
            let c = coin(&f, &a, 100_000 + 1000 * n + 100 * e as u64);
            have[e].insert(c.txid.clone(), c.age_from);
        }
    }
    let (_, m) = info(&f);
    median_to(&f, m + 150_000);
    f.mine(8);
    for e in 0..2 {
        let a = f.addr(at(e), 2);
        let c = coin(&f, &a, 70_000);
        have[e].insert(c.txid.clone(), c.age_from);
    }
    let young: Vec<String> = have
        .iter()
        .map(|h| h.iter().max_by_key(|x| x.1).unwrap().0.clone())
        .collect();
    let open = f.r.cli(&[
        "-rpcwallet=funder",
        "sendtoaddress",
        &f.addr(at(0), 3),
        "0.002",
    ]);
    have[0].insert(open, 0);
    for round in 0..2 {
        if round == 1 {
            median_to(&f, midnight_after(t + DAY) + 1);
        }
        let (h, m) = info(&f);
        eprintln!("ROW ---- tip {h} median {m} t {t}");
        f.read();
        for e in [0usize, 1] {
            let mut send = SendModel::new();
            let v = f.view(&send);
            let i = v
                .from
                .iter()
                .position(|x| x.label.starts_with(&format!("member ({e}, 0)")))
                .unwrap();
            assert!(send.choose_from(&f.b, &f.s.m, &f.s.node, i));
            send.edit_pay_to(&f.r.cli(&["-rpcwallet=funder", "getnewaddress"]));
            send.edit_fee("2");
            let n = f.view(&send).signers.unwrap().choices.len();
            for (step, a) in [0, 1, 2, 0, 3, 1, 2, 3, 0, 1].into_iter().enumerate() {
                if a >= n || !send.choose_signer(&f.b, &f.s.m, &f.s.node, a) {
                    eprintln!("ROW epoch {e} answer {a} not choosable");
                    continue;
                }
                let v = f.view(&send);
                assert!(v.review.is_none(), "the old Review stays {a}");
                let label = v.signers.unwrap().choices[a].label.clone();
                let part = step % 2 == 1;
                send.set_everything(!part);
                if part {
                    send.edit_amount("0.00060000");
                }
                let Some((ins, lock, lines)) = built(&mut f, &mut send) else {
                    continue;
                };
                let seqs: BTreeSet<u64> = ins.iter().map(|i| i.2).collect();
                eprintln!(
                    "ROW epoch {e} a{a} {label} | part {part} | in {} young {} seqs {seqs:?} lock {lock}",
                    ins.len(),
                    ins.iter().any(|i| i.0 == young[e])
                );
                assert!(
                    ins.iter().all(|i| have[e].contains_key(&i.0)),
                    "foreign coin"
                );
                if part || a == 3 {
                    for l in lines
                        .iter()
                        .filter(|l| l.contains("change") || l.contains("Change"))
                    {
                        eprintln!("ROW      {l}");
                    }
                }
            }
        }
    }
}
