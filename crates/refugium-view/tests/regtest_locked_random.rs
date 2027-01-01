//! A random comparison of Send on wallets that start locked with Bitcoin Core: 1 to 4 ways to
//! spend with heights, dates, waits in blocks and in time, and sometimes a second coin. Every
//! offered payment is signed and given to Core, and every step asks Core whether anybody could
//! spend: Send is never on early. Even shards draw ways that need a group of keys.
//!
//! `RW_LOCKED_SEED` and `RW_LOCKED_WALLETS` (1 to 100 per shard) move the run. A seed may draw two
//! timed waits less than a day apart, which Send refuses to build: such a seed fails here.
#![cfg(feature = "test-regtest")]
#![allow(clippy::unwrap_used, dead_code)]
mod regtest_support;
mod watch_support;
include!("regtest_support/heir.rs");
struct Rng(u64);
impl Rng {
    fn below(&mut self, n: u64) -> u64 {
        // splitmix64
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        (z ^ (z >> 31)) % n
    }
}
#[derive(Clone, Debug)]
struct P {
    seats: Vec<usize>,
    key: String,
    h: u64,
    d: u64,
    w: u64,
    tw: u64,
}
impl P {
    fn lock(&self) -> u64 {
        self.h.max(self.d)
    }
    fn seq(&self) -> u64 {
        if self.tw > 0 {
            (1 << 22) | self.tw
        } else if self.w > 0 {
            self.w
        } else {
            0xffff_fffd
        }
    }
    fn timed(&self) -> bool {
        self.d > 0 || self.tw > 0
    }
    fn text(&self) -> String {
        let mut l = vec![];
        if self.w > 0 || self.tw > 0 {
            l.push(format!("older({})", self.seq()));
        }
        if self.lock() > 0 {
            l.push(format!("after({})", self.lock()));
        }
        let locks = if l.len() == 2 {
            format!("and_v(v:{},{})", l[0], l[1])
        } else {
            l[0].clone()
        };
        format!("and_v({},{locks})", self.key)
    }
}
fn mtp(f: &Fx) -> u64 {
    let v: Value = serde_json::from_str(&f.r.cli(&["getblockchaininfo"])).unwrap();
    v["mediantime"].as_u64().unwrap()
}
fn mid(t: u64) -> u64 {
    t.div_ceil(86400) * 86400
}
fn hexes(f: &Fx, paths: &[P], txid: &str, vout: u64, sats: u64, n: usize) -> Vec<String> {
    paths
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let ins = json!([{"txid": txid, "vout": vout, "sequence": p.seq()}]).to_string();
            let out = json!([{f.funder.clone(): (sats - 5000) as f64 / 1e8}]).to_string();
            let psbt = f.r.cli(&["createpsbt", &ins, &out, &p.lock().to_string()]);
            f.signed_by(&format!("p{i}"), &psbt)
                .unwrap_or_else(|| panic!("case {n} path {i} {p:?} not signed by Core"))
        })
        .collect()
}
fn fund(f: &Fx, desc: usize, n: u64, amt: &str) -> (String, u64) {
    let a = f.addr(desc, n);
    let txid = f.r.cli(&["-rpcwallet=funder", "sendtoaddress", &a, amt]);
    f.mine(1);
    let t: Value = serde_json::from_str(&f.r.cli(&[
        "-rpcwallet=funder",
        "gettransaction",
        &txid,
        "true",
        "true",
    ]))
    .unwrap();
    let v = t["decoded"].clone();
    let o = v["vout"]
        .as_array()
        .unwrap()
        .iter()
        .find(|o| o["scriptPubKey"]["address"] == json!(a))
        .unwrap();
    (txid, o["n"].as_u64().unwrap())
}
fn case(seed: u64, odd: bool) {
    let mut g = Rng(seed);
    let now = unix();
    let np = 1 + g.below(4) as usize;
    let mut seat = 0usize;
    let mut paths = vec![];
    let timed_case = g.below(2) == 0;
    for _ in 0..np {
        let (m, n) = if odd {
            [(1, 1), (1, 2), (1, 2), (1, 3), (2, 3)][g.below(5) as usize]
        } else {
            [(1, 1), (1, 1), (2, 2), (1, 2), (2, 3)][g.below(5) as usize]
        };
        let extra = odd && g.below(4) > 0 && n > 1 && m == 1;
        let lead = seat;
        if extra {
            seat += 1;
        }
        let mut ks: Vec<usize> = (seat..seat + n).collect();
        let mut key = if n == 1 {
            format!("v:pkh(@{seat})")
        } else {
            format!(
                "v:multi({m},{})",
                ks.iter()
                    .map(|k| format!("@{k}"))
                    .collect::<Vec<_>>()
                    .join(",")
            )
        };
        seat += n;
        if extra {
            key = format!("and_v(v:pkh(@{lead}),{key})");
            ks.push(lead);
            ks.sort();
        }
        let mut p = P {
            seats: ks,
            key,
            h: 0,
            d: 0,
            w: 0,
            tw: 0,
        };
        let k = g.below(8);
        if matches!(k, 0 | 1 | 4 | 6) {
            if timed_case && g.below(2) == 0 {
                p.d = now + 3600 + g.below(3 * 86400);
            } else {
                p.h = 125 + g.below(45);
            }
        }
        if matches!(k, 2..=7) {
            if timed_case && g.below(2) == 0 {
                p.tw = 169 * (1 + paths.len() as u64) - g.below(160);
            } else {
                p.w = 1 + g.below(35);
            }
        }
        paths.push(p);
    }
    let hh = paths.iter().any(|p| p.h > 0);
    let dd = paths.iter().any(|p| p.d > 0);
    let delta = match (hh, dd) {
        (true, true) => Delta::Both(DELTA, 31536000),
        (true, _) => Delta::Blocks(DELTA),
        (_, true) => Delta::Seconds(31536000),
        _ => Delta::None,
    };
    let mut t = paths.last().unwrap().text();
    for p in paths.iter().rev().skip(1) {
        t = format!("or_i({},{t})", p.text());
    }
    let t = format!("wsh({t})");
    println!("CASE {seed} {t}");
    let id = format!("locked-{seed}");
    let Some(mut f) = Fx::new(&id, &t, seat, delta) else {
        panic!("no core")
    };
    for (i, p) in paths.iter().enumerate() {
        f.signer_for(&p.seats, &format!("p{i}"), 2);
    }
    println!(
        "  label {seed} {}",
        f.s.m.kept(&f.s.node).unwrap().descriptors[0].label
    );
    let mut coins = vec![];
    let c = fund(&f, 0, 0, "0.00100000");
    coins.push((hexes(&f, &paths, &c.0, c.1, 100000, 0), f.tip(), mtp(&f)));
    let second = g.below(3) == 0;
    let mut times: Vec<u64> = vec![];
    for p in &paths {
        if p.d > 0 {
            times.extend([p.d, p.d + 1, mid(p.d), mid(p.d) + 1]);
        }
        if p.tw > 0 {
            let e = coins[0].2 + 512 * p.tw;
            times.extend([e - 1, e, e + 1, mid(e), mid(e) + 1]);
        }
    }
    times.sort_unstable();
    times.dedup();
    let (mut steps, mut firston, mut firsttruth) = (0, None, None::<(u64, u64)>);
    let mut predicted: Vec<(u64, String)> = vec![];
    let mut seen = vec![];
    loop {
        steps += 1;
        let tip = f.tip();
        let m = mtp(&f);
        let truth: Vec<Vec<bool>> = coins
            .iter()
            .map(|c| c.0.iter().map(|h| f.refused(h).is_none()).collect())
            .collect();
        let any = truth.iter().flatten().any(|x| *x);
        let exact = truth
            .iter()
            .any(|c| c.iter().zip(&paths).any(|(x, p)| *x && !p.timed()));
        f.read();
        let v = f.view(&SendModel::new());
        let item = v
            .from
            .iter()
            .find(|i| i.label.starts_with(ALL))
            .unwrap()
            .clone();
        let on = item.selectable;
        if any && firsttruth.is_none() {
            firsttruth = Some((tip, m));
        }
        if on && firston.is_none() {
            firston = Some((tip, m));
        }
        if let Some(r) = &item.reason
            && predicted.last().map(|x| &x.1) != Some(r)
        {
            predicted.push((tip, r.clone()));
        }
        assert!(
            !on || any,
            "EARLY seed {seed} tip {tip} mtp {m}: Send on, Core refuses all; {t}"
        );
        if exact && !on {
            panic!(
                "LATE seed {seed} tip {tip} mtp {m} block path open, Send off: {:?}; {t}",
                item.reason
            );
        }
        if any && !on {
            let (_, m0) = firsttruth.unwrap();
            assert!(
                m <= mid(m0),
                "LATE seed {seed} tip {tip} mtp {m} since {m0}: {:?}; {t}",
                item.reason
            );
        }
        if on && !seen.contains(&truth) {
            seen.push(truth.clone());
            // every answer that may be chosen gives a payment Core takes; each open path has one its own keys complete
            let mut probe = SendModel::new();
            let i = v
                .from
                .iter()
                .position(|f| f.label.starts_with(ALL))
                .unwrap();
            assert!(probe.choose_from(&f.b, &f.s.m, &f.s.node, i));
            let pv = f.view(&probe);
            let choices: Vec<(usize, String, Option<String>)> =
                pv.signers
                    .as_ref()
                    .map_or(vec![(0, "sole".into(), None)], |s| {
                        s.choices
                            .iter()
                            .enumerate()
                            .map(|(i, c)| (i, c.label.clone(), c.off.clone()))
                            .collect()
                    });
            let mut done = vec![false; paths.len()];
            for (i, label, off) in &choices {
                if off.is_some() {
                    continue;
                }
                let (mut s, sv) = f.send_as(ALL, *i, None);
                let rv = sv.review.clone().unwrap_or_else(|| {
                    panic!("NOBUILD seed {seed} tip {tip} {label}: {:?}", sv.result)
                });
                let psbt = f.save(&mut s, &format!("{id}-{tip}-{i}"));
                let mut anyone = false;
                for (j, p) in paths.iter().enumerate() {
                    if let Some(h) = f.signed_by(&format!("p{j}"), &psbt) {
                        let r = f.refused(&h);
                        assert!(
                            r.is_none(),
                            "BADPAY seed {seed} tip {tip} answer {label} path {j} {p:?}: {r:?}"
                        );
                        anyone = true;
                        done[j] = true;
                        let tx: bitcoin::Transaction =
                            bitcoin::consensus::encode::deserialize_hex(&h).unwrap();
                        println!(
                            "  PAY {seed} tip {tip} `{label}` path {j} lock {} seq {:x} ins {} :: {}",
                            tx.lock_time.to_consensus_u32(),
                            tx.input[0].sequence.0,
                            tx.input.len(),
                            rv.not_signed
                        );
                    }
                }
                assert!(
                    anyone,
                    "NOBODY seed {seed} tip {tip} answer {label} signs nobody; {t}"
                );
            }
            for (j, p) in paths.iter().enumerate() {
                let open = truth.iter().any(|c| c[j]);
                if open && !done[j] && !(p.timed() && m <= mid(if p.d > 0 { p.d } else { m - 1 })) {
                    println!(
                        "  GAP {seed} tip {tip} mtp {m} path {j} {p:?} open in Core, no answer; answers {choices:?}; lines {:?}",
                        pv.signers.as_ref().map(|s| s
                            .choices
                            .iter()
                            .flat_map(|c| c.lines.clone())
                            .collect::<Vec<_>>())
                    );
                }
            }
        }
        if second && coins.len() == 1 && g.below(8) == 0 {
            let c = fund(&f, 0, 1, "0.00200000");
            coins.push((hexes(&f, &paths, &c.0, c.1, 200000, 1), f.tip(), mtp(&f)));
            continue;
        }
        if truth.iter().flatten().all(|x| *x) && !times.iter().any(|t| *t > m) || steps > 90 {
            break;
        }
        times.retain(|t| *t > mtp(&f));
        let blocks_left = paths
            .iter()
            .any(|p| p.h > tip || p.w > 0 && coins.iter().any(|c| c.1 + p.w > tip + 1));
        if !times.is_empty() && (g.below(3) == 0 || !blocks_left) {
            let t = times[0];
            f.r.cli(&["setmocktime", &t.to_string()]);
            f.mine(6);
        } else {
            f.mine(1);
        }
    }
    println!(
        "  END {seed} steps {steps} Core {firsttruth:?} Send {firston:?} coin {:?} timed {}",
        (coins[0].1, coins[0].2),
        paths.iter().any(P::timed)
    );
    for (tip, r) in &predicted {
        println!("  SAID {seed} @{tip}: {r}");
    }
    assert!(firston.is_some(), "never opened {seed}");
}
fn shard(k: u64) {
    let base: u64 = std::env::var("RW_LOCKED_SEED").map_or(5_550_000, |s| s.parse().unwrap());
    let per: u64 = std::env::var("RW_LOCKED_WALLETS").map_or(1, |s| s.parse().unwrap());
    assert!(per > 0, "shard {k} needs at least one wallet");
    for i in 0..per {
        case(base + k * 100 + i, k.is_multiple_of(2));
    }
}

macro_rules! shards { ($($name:ident $n:literal)*) => { $(
    #[test]
    #[ignore = "needs Bitcoin Core"]
    fn $name() { shard($n); }
)* } }
shards! { regtest_locked_random_0 0 regtest_locked_random_1 1 regtest_locked_random_2 2 regtest_locked_random_3 3 regtest_locked_random_4 4 regtest_locked_random_5 5 regtest_locked_random_6 6 regtest_locked_random_7 7 }
