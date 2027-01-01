//! Compare local funding and signing with an isolated regtest wallet.
//! C22_SEED fixes the sequence. C22_LONG expands four wallets into 24.
//! The Taproot output comparison checks the committed root and all leaves,
//! since Core may emit siblings in a different order.
use super::super::core::LocalCore;
use super::real::{Real, address, catch, pair};
use super::*;
use refugium_node::node::Network as Net;

struct Rng(u64);
impl Rng {
    fn n(&mut self, max: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % max
    }
}

const T0: u64 = 1_600_000_000;

/// One way to spend, with its waits and dates; `free`: no lock at all.
fn way(r: &mut Rng, next: &mut u32, tap: bool, free: bool, b: u32) -> String {
    let mut key = || {
        *next += 1;
        pair(2000 + *next, b).0
    };
    let who = match r.n(4) {
        0 => format!("v:pk({})", key()),
        1 => format!("v:pkh({})", key()),
        2 => {
            let m = if tap { "multi_a" } else { "multi" };
            format!("v:{m}(2,{},{},{})", key(), key(), key())
        }
        _ => format!("v:thresh(2,pk({}),s:pk({}),s:pk({}))", key(), key(), key()),
    };
    if free {
        return who.strip_prefix("v:").unwrap().to_owned();
    }
    let dated = r.n(2) == 0;
    let date = if r.n(2) == 0 {
        1 + r.n(100)
    } else {
        T0 + r.n(1000)
    };
    let wait = if r.n(2) == 0 {
        1 + r.n(5)
    } else {
        (1 << 22) | (1 + r.n(5))
    };
    let lock = match (dated, r.n(3)) {
        (true, 0) => format!("and_v(v:after({date}),older({wait}))"),
        (true, _) => format!("after({date})"),
        (false, _) => format!("older({wait})"),
    };
    format!("and_v({who},{lock})")
}

fn shape(r: &mut Rng, base: u32, tap: bool, locked: bool, b: u32) -> String {
    let mut next = base;
    let ways = 2 + r.n(3) as usize;
    let all: Vec<String> = (0..ways)
        .map(|i| way(r, &mut next, tap, !locked && i == 0, b))
        .collect();
    let join = |f: &dyn Fn(String, String) -> String| {
        let mut it = all.iter().rev().cloned();
        let last = it.next().unwrap();
        it.fold(last, |acc, w| f(w, acc))
    };
    if tap {
        let tree = join(&|a, b| format!("{{{a},{b}}}"));
        format!("tr({},{tree})", pair(1999, b).0)
    } else {
        let text = join(&|a, b| format!("or_i({a},{b})"));
        format!("wsh({text})")
    }
}

#[test]
#[ignore = "needs Bitcoin Core"]
fn regtest_nt_random_payments() {
    let Some(r) = Real::start() else { return };
    assert!(Net::regtest().bind_session());
    let version = r.json("", &["getnetworkinfo"])["version"].as_u64().unwrap();
    let seed: u64 = std::env::var("C22_SEED").map_or(77, |s| s.parse().unwrap());
    r.cli("", &["createwallet", "miner"]);
    let miner = r.cli("miner", &["getnewaddress"]);
    r.mine(130, &miner);
    let payees: Vec<String> = ["legacy", "p2sh-segwit", "bech32", "bech32m"]
        .iter()
        .map(|t| r.cli("miner", &["getnewaddress", "", t]))
        .collect();
    let mut tally: BTreeMap<String, u64> = BTreeMap::new();
    let mut bad = Vec::new();
    let mut clock = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let mut g = Rng(0x9E37_79B9 ^ (seed * 0x1_0001));
    let wallets = if std::env::var_os("C22_LONG").is_some() {
        24
    } else {
        4
    };
    for w in 0..wallets {
        eprintln!("C22_SEED={seed} wallet {w}");
        let (tap, locked) = (w % 2 == 1, w % 4 >= 2);
        let kind = format!(
            "{}{}",
            if tap { "tr" } else { "wsh" },
            if locked { " locked" } else { "" }
        );
        // The same draw for both branches.
        let keep = g.0;
        let recv = shape(&mut g, 20 * w, tap, locked, 0);
        g.0 = keep;
        let chg = shape(&mut g, 20 * w, tap, locked, 1);
        let name = format!("c22-{w}");
        let texts = [recv, chg];
        r.import(&name, &texts, false);
        let keys: Vec<String> = texts
            .iter()
            .enumerate()
            .map(|(b, t)| {
                (20 * w + 1..20 * w + 20)
                    .chain([0])
                    .fold(t.clone(), |t, n| {
                        let (a, z) = pair(if n == 0 { 1999 } else { 2000 + n }, b as u32);
                        t.replace(&a, &z)
                    })
            })
            .collect();
        // The own key of a taproot tree stays away, so that only the ways can sign.
        let keys: Vec<String> = if tap {
            keys.iter()
                .enumerate()
                .map(|(b, t)| {
                    let (a, z) = pair(1999, b as u32);
                    t.replace(&z, &a)
                })
                .collect()
        } else {
            keys
        };
        for k in &keys {
            assert!(k.contains("prv"));
        }
        let summed = texts.clone().map(|t| {
            t.parse::<Descriptor<DescriptorPublicKey>>()
                .unwrap()
                .to_string()
        });
        for i in 0..5 {
            let sats = 2_000 + g.n(3_000_000);
            r.cli(
                "miner",
                &[
                    "sendtoaddress",
                    &address(&texts[(i % 3 == 2) as usize], i),
                    &crate::send::amounts::amount_string(sats),
                ],
            );
        }
        r.mine(6, &miner);
        // Two hours later for the median time, so that waits in time are over too.
        clock += 7_200;
        r.cli("", &["setmocktime", &clock.to_string()]);
        r.mine(12, &miner);
        r.cli("", &["syncwithvalidationinterfacequeue"]);
        let wallet = loaded(&summed, 1);
        catch(&r, &wallet);
        let mut local = LocalCore::new(r.core(), wallet);
        let core_coins = r.json(&name, &["listunspent", "1"]);
        let ours: Value = serde_json::from_str(
            local
                .call(Some(NAME), Method::ListUnspent, vec![json!(1)])
                .unwrap()
                .get(),
        )
        .unwrap();
        let key = |v: &Value| {
            v.as_array()
                .unwrap()
                .iter()
                .map(|o| {
                    format!(
                        "{} {} {} {} {}",
                        o["txid"], o["vout"], o["amount"], o["confirmations"], o["scriptPubKey"]
                    )
                })
                .collect::<BTreeSet<_>>()
        };
        assert_eq!(key(&core_coins), key(&ours), "{kind}");
        // These five payments share one height. The miner changes their txids on
        // each run. Draw from the five distinct, repeatable scripts instead.
        let mut coins = ours.as_array().unwrap().clone();
        coins.sort_by(|a, b| {
            a["scriptPubKey"]
                .as_str()
                .unwrap()
                .cmp(b["scriptPubKey"].as_str().unwrap())
        });
        assert!(
            coins
                .windows(2)
                .all(|w| w[0]["scriptPubKey"] != w[1]["scriptPubKey"])
        );
        assert_eq!(coins.len(), 5);
        let mut compared = 0;
        for case in 0..30 {
            eprintln!("C22_SEED={seed} wallet {w} case {case}");
            let count = 1 + g.n(5) as usize;
            let at = g.n(5) as usize;
            let used: Vec<&Value> = (0..count).map(|i| &coins[(at + i) % 5]).collect();
            let sum: u64 = used
                .iter()
                .map(|o| (o["amount"].as_f64().unwrap() * 1e8).round() as u64)
                .sum();
            let sequence =
                [None, Some(1 + g.n(5)), Some((1 << 22) | (1 + g.n(5)))][g.n(3) as usize];
            let weight = 200 + g.n(2000);
            let inputs: Vec<Value> = used
                .iter()
                .map(|o| {
                    let mut i = json!({"txid": o["txid"], "vout": o["vout"]});
                    if let Some(s) = sequence {
                        i["sequence"] = json!(s);
                    }
                    if tap {
                        i["weight"] = json!(weight);
                    }
                    i
                })
                .collect();
            let rate = match g.n(4) {
                0 => 1_000,
                1 => 1_000 + g.n(3_000),
                2 => 1_000 + g.n(60_000),
                _ => 1_000 + g.n(999_000),
            };
            let mut options = json!({"add_inputs": false, "replaceable": true, "fee_rate": crate::send::amounts::fee_string(rate)});
            let to = match g.n(6) {
                4 => address(&texts[0], 40),
                5 => address(&texts[1], 41),
                n => payees[n as usize].clone(),
            };
            let all = g.n(3) == 0;
            let amount = if all {
                options["subtractFeeFromOutputs"] = json!([0]);
                sum
            } else {
                options["changeAddress"] = json!(address(&texts[1], 7));
                match g.n(5) {
                    0 => 290 + g.n(260),
                    1 => sum.saturating_sub(g.n(3_000)).max(1),
                    _ => 600 + g.n(sum),
                }
            };
            let lock = [0, 1 + g.n(130), T0 + g.n(1000)][g.n(3) as usize];
            let p = json!({"inputs": inputs, "outputs": [{&to: crate::send::amounts::amount_string(amount)}],
                "locktime": lock, "options": options, "bip32derivs": true});
            let a = local.call_named(
                Some(NAME),
                Method::WalletCreateFundedPsbt,
                p.as_object().unwrap().clone(),
            );
            let mut args = vec!["-named".to_owned(), "walletcreatefundedpsbt".to_owned()];
            args.extend(
                p.as_object()
                    .unwrap()
                    .iter()
                    .map(|(k, v)| format!("{k}={v}")),
            );
            if version >= 320_000 {
                args.push("psbt_version=0".into());
            }
            let b = r.try_cli(&name, &args.iter().map(String::as_str).collect::<Vec<_>>());
            let class = match (&a, &b) {
                (Err(Failure::Rpc { message, .. }), Err(t)) => {
                    format!(
                        "both refuse: {message} | {}",
                        t.lines().last().unwrap_or("")
                    )
                }
                (Ok(a), Ok(b)) => {
                    let (a, b): (Value, Value) = (
                        serde_json::from_str(a.get()).unwrap(),
                        serde_json::from_str(b).unwrap(),
                    );
                    let read = |v: &Value| {
                        let d = r.json("", &["decodepsbt", v["psbt"].as_str().unwrap()]);
                        let bytes = base64::Engine::decode(
                            &base64::engine::general_purpose::STANDARD,
                            v["psbt"].as_str().unwrap(),
                        )
                        .unwrap();
                        let p = miniscript::bitcoin::Psbt::deserialize(&bytes).unwrap();
                        let secp = Secp256k1::new();
                        let outs: BTreeSet<String> = d["tx"]["vout"]
                            .as_array()
                            .unwrap()
                            .iter()
                            .zip(d["outputs"].as_array().unwrap())
                            .enumerate()
                            .map(|(n, (o, x))| {
                                let (mut x, q) = (x.clone(), &p.outputs[n]);
                                if let Some(t) = &q.tap_tree {
                                    let root = t.node_info().node_hash();
                                    let spk = miniscript::bitcoin::ScriptBuf::new_p2tr(
                                        &secp,
                                        q.tap_internal_key.unwrap(),
                                        Some(root),
                                    );
                                    assert_eq!(spk, p.unsigned_tx.output[n].script_pubkey);
                                    let mut l: Vec<String> = x["taproot_tree"]
                                        .as_array()
                                        .unwrap()
                                        .iter()
                                        .map(|l| format!("{} {}", l["leaf_ver"], l["script"]))
                                        .collect();
                                    l.sort();
                                    x["taproot_tree"] = json!([root.to_string(), l]);
                                }
                                format!("{} {} {x}", o["value"], o["scriptPubKey"]["hex"])
                            })
                            .collect();
                        (
                            d["tx"]["vin"].clone(),
                            d["tx"]["version"].clone(),
                            d["tx"]["locktime"].clone(),
                            outs,
                            d["inputs"].clone(),
                        )
                    };
                    let (x, y) = (read(&a), read(&b));
                    compared += 1;
                    if a["fee"] == b["fee"] && x == y {
                        "equal".to_owned()
                    } else if a["changepos"] != json!(-1)
                        && b["changepos"] == json!(-1)
                        && x.0 == y.0
                        && x.1 == y.1
                        && x.2 == y.2
                        && x.4 == y.4
                        && y.3.len() == 1
                        && x.3.len() == 2
                        && y.3.is_subset(&x.3)
                    {
                        let back: u64 =
                            sum - amount - (a["fee"].as_f64().unwrap() * 1e8).round() as u64;
                        assert!(back < 10 * 600, "change {back}");
                        "Core leaves a small change to the fee, we pay it back".to_owned()
                    } else {
                        bad.push(format!(
                            "seed {seed} {kind} wallet {w} case {case}: funding differs"
                        ));
                        "DIFFER".to_owned()
                    }
                }
                (a, b) => {
                    bad.push(format!(
                        "seed {seed} {kind} wallet {w} case {case}: local ok {}, Core ok {}",
                        a.is_ok(),
                        b.is_ok()
                    ));
                    "ONE REFUSES".to_owned()
                }
            };
            println!(
                "DRAW seed={seed} wallet={w} case={case} sum={sum} amount={amount} rate={rate} outcome={class}"
            );
            *tally.entry(format!("{kind}: {class}")).or_default() += 1;
        }
        assert!(
            compared > 0,
            "seed {seed} wallet {w}: all funding attempts refused"
        );
        // The app's own payment, sized as Send sizes it, signed with the keys of the ways only.
        let mut paid = 0;
        for (lock, rest) in [
            (0u64, 0u64),
            (130, 5),
            (130, (1 << 22) | 5),
            (T0 + 1000, 5),
            (T0 + 1000, (1 << 22) | 5),
        ] {
            let coin = &coins[g.n(5) as usize];
            let sum = (coin["amount"].as_f64().unwrap() * 1e8).round() as u64;
            let mut input = json!({"txid": coin["txid"], "vout": coin["vout"]});
            if rest > 0 {
                input["sequence"] = json!(rest);
            }
            if tap {
                let d: Descriptor<DescriptorPublicKey> = coin["desc"]
                    .as_str()
                    .unwrap()
                    .split('#')
                    .next()
                    .unwrap()
                    .parse()
                    .unwrap();
                let most = d
                    .into_definite()
                    .unwrap()
                    .max_weight_to_satisfy()
                    .unwrap()
                    .to_wu();
                input["weight"] = json!(164 + most);
            }
            let rate = 10_000;
            let change = address(&texts[1], 7);
            let p = json!({"inputs": [input], "outputs": [{&payees[3]: crate::send::amounts::amount_string(800)}], "locktime": lock,
                "options": {"add_inputs": false, "replaceable": true, "fee_rate": crate::send::amounts::fee_string(rate), "changeAddress": change}, "bip32derivs": true});
            let a: Value = match local.call_named(
                Some(NAME),
                Method::WalletCreateFundedPsbt,
                p.as_object().unwrap().clone(),
            ) {
                Ok(a) => serde_json::from_str(a.get()).unwrap(),
                Err(e) => {
                    *tally
                        .entry(format!("{kind}: pay: refused {e:?}"))
                        .or_default() += 1;
                    continue;
                }
            };
            let descs: Vec<Value> = keys
                .iter()
                .map(|k| json!({"desc": k, "range": [0, 50]}))
                .collect();
            // Do not include private test descriptors in the assertion output.
            let Ok(reply) = r.try_cli(
                "",
                &[
                    "descriptorprocesspsbt",
                    a["psbt"].as_str().unwrap(),
                    &json!(descs).to_string(),
                ],
            ) else {
                panic!(
                    "signing RPC failed for seed {seed} wallet {w}, lock {lock}, sequence {rest}"
                );
            };
            let signed: Value = serde_json::from_str(&reply).unwrap();
            if signed["complete"] != json!(true) {
                *tally
                    .entry(format!("{kind}: pay: no way open at this lock"))
                    .or_default() += 1;
                continue;
            }
            let end = r.json(
                "",
                &["testmempoolaccept", &json!([signed["hex"]]).to_string()],
            );
            assert_eq!(
                end[0]["allowed"],
                json!(true),
                "{kind} {w} {lock} {rest}: {end} {}",
                texts[0]
            );
            let fee = (a["fee"].as_f64().unwrap() * 1e8).round() as u64;
            let vsize = end[0]["vsize"].as_u64().unwrap();
            assert!(fee * 1000 >= vsize * rate, "paid {fee} for {vsize}");
            assert!(fee <= sum);
            *tally
                .entry(format!("{kind}: pay: signed by its ways and accepted"))
                .or_default() += 1;
            paid += 1;
        }
        assert!(paid > 0, "{kind} {w}: no payment signed");
    }
    for (k, n) in &tally {
        println!("TALLY {n:4} {k}");
    }
    for b in bad.iter().take(4) {
        println!("BAD {b}");
    }
    assert!(bad.is_empty(), "{} differences", bad.len());
}
