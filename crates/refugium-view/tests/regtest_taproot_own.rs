//! A second random comparison of Send from a taproot wallet with Bitcoin Core. Several coins of
//! several ages, receive and change chain, part payments and everything, every signature size, a
//! signer that knows only its key and the PSBT, and Core's answer one block too early.
#![allow(clippy::unwrap_used, dead_code)]

mod regtest_support;
mod watch_support;

include!("regtest_support/heir.rs");

use bitcoin::hashes::Hash;
use bitcoin::secp256k1::{Keypair, Message, Secp256k1};
use bitcoin::sighash::{Prevouts, SighashCache, TapSighashType};
use bitcoin::taproot::{LeafVersion, TapLeafHash};
use bitcoin::{
    Psbt, Transaction, consensus::encode::deserialize_hex, consensus::encode::serialize,
};
use refugium_node::core::Method;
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
    fn n(&mut self, n: usize) -> usize {
        usize::try_from(self.next() % n as u64).unwrap()
    }
}

/// One smallest set of keys that spends, with what it needs of the payment.
#[derive(Clone, Debug)]
struct Way {
    keys: Vec<usize>,
    date: bool,
    wait: u32,
    leaf: Option<usize>,
}

fn combos(k: usize, from: &[usize]) -> Vec<Vec<usize>> {
    if k == 0 {
        return vec![vec![]];
    }
    if from.len() < k {
        return vec![];
    }
    let mut out: Vec<Vec<usize>> = combos(k - 1, &from[1..])
        .into_iter()
        .map(|mut v| {
            v.insert(0, from[0]);
            v
        })
        .collect();
    out.extend(combos(k, &from[1..]));
    out
}

struct Policy {
    template: String,
    seats: usize,
    ways: Vec<Way>,
    leaf_of: BTreeMap<usize, Option<usize>>,
    /// The wallet's label begins and its last part.
    member: (&'static str, usize),
}
impl Policy {
    /// Draws 13 and 14 can put the same seat in a quorum and on a short
    /// path by itself. Compare the entire named refusal, without granting it.
    fn hot_cold_refusal(&self, reason: &str) -> bool {
        self.ways.iter().any(|single| {
            let [seat] = single.keys.as_slice() else {
                return false;
            };
            if !self
                .ways
                .iter()
                .any(|w| w.keys.len() > 1 && w.keys.contains(seat))
            {
                return false;
            }
            let blocks = if single.date {
                HEIGHT_AHEAD
            } else {
                single.wait
            };
            if blocks == 0 {
                return false;
            }
            let seat = u8::try_from(*seat).unwrap();
            let named = mr_codec::Error::HotColdSeed {
                single: seat,
                quorum: seat,
                when: format!(
                    "after {}",
                    mr_codec::hot::blocks_wait_text(i128::from(blocks))
                ),
            };
            named.to_string() == reason
        })
    }

    fn is(&self, label: &str) -> bool {
        label.starts_with(self.member.0)
            && label.contains(&format!("; shape {} (id", self.member.1))
    }
    /// The places of its receive and change descriptor.
    fn at(&self, f: &Fx) -> usize {
        f.descs()
            .iter()
            .position(|d| !d.change && self.is(&d.label))
            .unwrap()
    }
}

fn thresh(k: usize, keys: &[usize]) -> String {
    let parts: Vec<String> = keys
        .iter()
        .enumerate()
        .map(|(i, a)| format!("{}pk(@{a})", if i > 0 { "s:" } else { "" }))
        .collect();
    format!("thresh({k},{})", parts.join(","))
}
fn multi(k: usize, keys: &[usize], sorted: bool) -> String {
    let parts: Vec<String> = keys.iter().map(|a| format!("@{a}")).collect();
    format!(
        "{}multi_a({k},{})",
        if sorted { "sorted" } else { "" },
        parts.join(",")
    )
}

fn draw(r: &mut Rng) -> Policy {
    let usable = r.n(2) == 1;
    let mut seats = usize::from(usable);
    let mut ways = Vec::new();
    let mut leaf_of = BTreeMap::new();
    if usable {
        ways.push(Way {
            keys: vec![0],
            date: false,
            wait: 0,
            leaf: None,
        });
        leaf_of.insert(0, None);
    }
    let mut trees: Vec<String> = Vec::new();
    let n = 1 + r.n(5);
    for i in 0..n {
        // The first leaf of a wallet without a usable internal key is open today.
        let kind = if i == 0 && !usable { r.n(7) } else { r.n(16) };
        let size = 2 + r.n(3);
        let k = 1 + r.n(size);
        let w = 1 + r.n(30) as u32;
        let base = seats;
        let mut take = |n: usize| {
            let v: Vec<usize> = (seats..seats + n).collect();
            seats += n;
            v
        };
        let mut add = |keys: Vec<usize>, date: bool, wait: u32| {
            ways.push(Way {
                keys,
                date,
                wait,
                leaf: Some(i),
            });
        };
        let leaf = match kind {
            0 => {
                let a = take(1);
                add(a.clone(), false, 0);
                format!("pk(@{})", a[0])
            }
            1 => {
                let a = take(size);
                combos(k, &a).into_iter().for_each(|c| add(c, false, 0));
                multi(k, &a, false)
            }
            2 => {
                let a = take(size);
                combos(k, &a).into_iter().for_each(|c| add(c, false, 0));
                multi(k, &a, usable)
            }
            3 => {
                let a = take(size);
                combos(k, &a).into_iter().for_each(|c| add(c, false, 0));
                thresh(k, &a)
            }
            4 => {
                let a = take(2);
                add(vec![a[0]], false, 0);
                add(vec![a[1]], false, w);
                format!("or_d(pk(@{}),and_v(v:pkh(@{}),older({w})))", a[0], a[1])
            }
            5 => {
                let a = take(size + 1);
                combos(k, &a[..size])
                    .into_iter()
                    .for_each(|c| add(c, false, 0));
                add(vec![a[size]], true, 0);
                format!(
                    "or_d({},and_v(v:pkh(@{}),after({{H}})))",
                    multi(k, &a[..size], false),
                    a[size]
                )
            }
            6 => {
                let a = take(2);
                add(a.clone(), false, 0);
                format!("and_v(v:pk(@{}),pk(@{}))", a[0], a[1])
            }
            7 | 8 => {
                let a = take(1);
                add(a.clone(), true, 0);
                format!("and_v(v:pk(@{}),after({{H}}))", a[0])
            }
            9 | 10 => {
                let a = take(1);
                add(a.clone(), false, w);
                format!("and_v(v:pk(@{}),older({w}))", a[0])
            }
            11 => {
                let a = take(size);
                let k = k.max(2);
                combos(k, &a).into_iter().for_each(|c| add(c, true, 0));
                format!("and_v(v:{},after({{H}}))", multi(k, &a, false))
            }
            12 => {
                let a = take(size);
                let k = k.max(2);
                combos(k, &a).into_iter().for_each(|c| add(c, false, w));
                format!("and_v(v:{},older({w}))", multi(k, &a, usable))
            }
            13 | 14 => {
                // After its lock one of the two is enough.
                let a = take(2);
                let date = kind == 13;
                add(a.clone(), false, 0);
                add(vec![a[0]], date, if date { 0 } else { w });
                add(vec![a[1]], date, if date { 0 } else { w });
                let lock = if date {
                    "after({H})".to_owned()
                } else {
                    format!("older({w})")
                };
                format!("thresh(2,pk(@{}),s:pk(@{}),sln:{lock})", a[0], a[1])
            }
            _ => {
                let a = take(2);
                add(vec![a[0]], false, w);
                add(vec![a[1]], true, 0);
                format!(
                    "or_i(and_v(v:pkh(@{}),older({w})),and_v(v:pkh(@{}),after({{H}})))",
                    a[0], a[1]
                )
            }
        };
        for s in base..seats {
            leaf_of.insert(s, Some(i));
        }
        trees.push(leaf);
    }
    while trees.len() > 1 {
        let i = r.n(trees.len() - 1);
        let b = trees.remove(i + 1);
        let a = std::mem::take(&mut trees[i]);
        trees[i] = format!("{{{a},{b}}}");
    }
    let internal = if usable { "@0" } else { "UNSPENDABLE(liana)" };
    Policy {
        template: format!("tr({internal},{})", trees[0]),
        seats,
        ways,
        leaf_of,
        member: (ALL, 0),
    }
}

fn seat_of(path: &bitcoin::bip32::DerivationPath) -> Option<usize> {
    // m/270028'/1'/seat'/chain/index
    let v: Vec<bitcoin::bip32::ChildNumber> = path.into_iter().copied().collect();
    match v.get(2)? {
        bitcoin::bip32::ChildNumber::Hardened { index } if v.len() == 5 => Some(*index as usize),
        _ => None,
    }
}

/// Signs with nothing but the key of `seat` and what `p` shows it.
fn bare(p: &mut Psbt, seat: usize, all: bool) -> usize {
    let secp = Secp256k1::new();
    let master = bitcoin::bip32::Xpriv::new_master(
        bitcoin::NetworkKind::Test,
        &cards::seed(seat).seed_bytes()[..],
    )
    .unwrap();
    let ty = if all {
        TapSighashType::All
    } else {
        TapSighashType::Default
    };
    let prevouts: Vec<_> = p
        .inputs
        .iter()
        .map(|i| i.witness_utxo.clone().unwrap())
        .collect();
    let tx = p.unsigned_tx.clone();
    let mut cache = SighashCache::new(&tx);
    let mut made = 0;
    for (n, input) in p.inputs.iter_mut().enumerate() {
        let ty = input
            .sighash_type
            .map_or(ty, |t| t.taproot_hash_ty().unwrap());
        for (x, (leaves, (_, path))) in input.tap_key_origins.clone() {
            if seat_of(&path) != Some(seat) {
                continue;
            }
            let pair: Keypair = master.derive_priv(&secp, &path).unwrap().to_keypair(&secp);
            assert_eq!(pair.x_only_public_key().0, x);
            if input.tap_internal_key == Some(x) {
                let h = cache
                    .taproot_key_spend_signature_hash(n, &Prevouts::All(&prevouts), ty)
                    .unwrap();
                use bitcoin::key::TapTweak;
                let tweaked = pair.tap_tweak(&secp, input.tap_merkle_root);
                let signature = secp.sign_schnorr_no_aux_rand(
                    &Message::from_digest(h.to_byte_array()),
                    &tweaked.to_keypair(),
                );
                input.tap_key_sig = Some(bitcoin::taproot::Signature {
                    signature,
                    sighash_type: ty,
                });
                made += 1;
            }
            let shown: BTreeSet<TapLeafHash> = input
                .tap_scripts
                .values()
                .map(|(s, v)| TapLeafHash::from_script(s, *v))
                .collect();
            for l in leaves.into_iter().filter(|l| shown.contains(l)) {
                let h = cache
                    .taproot_script_spend_signature_hash(n, &Prevouts::All(&prevouts), l, ty)
                    .unwrap();
                let signature =
                    secp.sign_schnorr_no_aux_rand(&Message::from_digest(h.to_byte_array()), &pair);
                input.tap_script_sigs.insert(
                    (x, l),
                    bitcoin::taproot::Signature {
                        signature,
                        sighash_type: ty,
                    },
                );
                made += 1;
            }
        }
        if all {
            input.sighash_type = Some(TapSighashType::All.into());
        }
    }
    made
}

fn b64(p: &Psbt) -> String {
    base64::engine::general_purpose::STANDARD.encode(p.serialize())
}
fn unb64(s: &str) -> Psbt {
    Psbt::deserialize(&base64::engine::general_purpose::STANDARD.decode(s).unwrap()).unwrap()
}

fn finalize(f: &Fx, psbt: &str) -> Option<String> {
    let v: Value = serde_json::from_str(&f.r.cli(&["finalizepsbt", psbt])).unwrap();
    v["complete"]
        .as_bool()
        .unwrap()
        .then(|| v["hex"].as_str().unwrap().to_owned())
}

fn whole(f: &Fx, name: &str, psbt: &str, all: bool) -> Option<String> {
    let out: Value = serde_json::from_str(&f.r.cli(&[
        &format!("-rpcwallet={name}"),
        "walletprocesspsbt",
        psbt,
        "true",
        if all { "ALL" } else { "DEFAULT" },
    ]))
    .unwrap();
    finalize(f, out["psbt"].as_str().unwrap())
}

/// (rate shown lowest, highest) in thousandths, from the fee line.
fn shown(lines: &[String]) -> (u64, u64) {
    let l = lines
        .iter()
        .find(|l| l.starts_with("Fee: "))
        .unwrap_or_else(|| panic!("{lines:?}"));
    let inner = l
        .split('(')
        .nth(1)
        .unwrap()
        .split(" sat/vB")
        .next()
        .unwrap();
    let milli = |s: &str| s.trim().replace('.', "").parse::<u64>().unwrap();
    match inner.split_once(" to ") {
        Some((a, b)) => (milli(a), milli(b)),
        None => (milli(inner), milli(inner)),
    }
}

#[derive(Default, Debug)]
struct Tally {
    wallets: usize,
    refused_by_mr: usize,
    payments: usize,
    accepted: usize,
    closed: usize,
    too_early: usize,
    inputs_max: usize,
    slack: BTreeMap<u64, usize>,
}

fn sat(v: &Value) -> u64 {
    // Core's decimals, never through a sum of floats.
    (v.as_f64().unwrap() * 1e8).round() as u64
}

#[test]
fn draw_hot_cold_refusal_must_fit_the_policy() {
    let mut p = draw(&mut Rng(0x5eed_0316 ^ (1 << 40)));
    let reason = |seat, blocks| {
        mr_codec::Error::HotColdSeed {
            single: seat,
            quorum: seat,
            when: format!("after {}", mr_codec::hot::blocks_wait_text(blocks)),
        }
        .to_string()
    };
    assert!(p.hot_cold_refusal(&reason(3, 7)));
    assert!(!p.hot_cold_refusal(&reason(99, 7)));
    assert!(!p.hot_cold_refusal(&reason(3, 8)));
    p.ways.retain(|w| w.keys.len() == 1);
    assert!(!p.hot_cold_refusal(&reason(3, 7)));
}

fn wallet(r: &mut Rng, tag: &str, t: &mut Tally) {
    let p = draw(r);
    let has_date = p.ways.iter().any(|w| w.date);
    let delta = if has_date {
        Delta::Blocks(DELTA)
    } else {
        Delta::None
    };
    let mut f = match Fx::try_with_row(tag, &p.template, p.seats, delta, None) {
        Ok(Some(f)) => f,
        Ok(None) => panic!("no Core"),
        Err(refusal) => {
            let reason = match refusal {
                cards::DrawRefusal::Shape(reason) => reason,
                cards::DrawRefusal::HotCold(reason) => {
                    assert!(p.hot_cold_refusal(&reason), "{}: {reason}", p.template);
                    reason
                }
            };
            t.refused_by_mr += 1;
            eprintln!("REFUSED {tag}: {} ({reason})", p.template);
            return;
        }
    };
    t.wallets += 1;
    eprintln!("WALLET {tag}: {}", p.template);
    let mut waits: Vec<u32> = p.ways.iter().map(|w| w.wait).filter(|w| *w > 0).collect();
    waits.sort_unstable();
    waits.dedup();
    let w = if waits.is_empty() {
        5
    } else {
        waits[r.n(waits.len())]
    };
    let recv = f.addr(0, 0);
    let recv2 = f.addr(0, 2);
    let chg_at = f.descs().iter().position(|d| d.change).unwrap();
    eprintln!("CHANGE {}", f.descs()[chg_at].label);
    let chg = f.addr(chg_at, 1);
    let pay_in = |f: &Fx, a: &str, sats: u64| {
        f.r.cli(&[
            "-rpcwallet=funder",
            "sendtoaddress",
            a,
            &format!("0.{sats:08}"),
        ]);
    };
    // A: old. B: exactly w at the first stage. C: w - 1 there. D: not confirmed there.
    let stage = u64::from(f.h0) - 1;
    pay_in(&f, &recv, 60_000 + r.n(900_000) as u64);
    f.mine(1);
    f.mine_to(stage - u64::from(w));
    pay_in(&f, &chg, 60_000 + r.n(900_000) as u64);
    f.mine(1);
    if w > 1 {
        pay_in(&f, &recv2, 60_000 + r.n(900_000) as u64);
        f.mine(1);
    }
    f.mine_to(stage);
    pay_in(&f, &recv, 60_000 + r.n(900_000) as u64);
    let mut picked: Vec<usize> = (0..p.ways.len()).collect();
    while picked.len() > 7 {
        let i = r.n(picked.len());
        // Keep one way of every leaf and lock.
        let me = &p.ways[picked[i]];
        let twin = picked.iter().filter(|j| {
            let o = &p.ways[**j];
            (o.leaf, o.date, o.wait) == (me.leaf, me.date, me.wait)
        });
        if twin.count() > 1 {
            picked.remove(i);
        } else if picked.iter().all(|a| {
            picked
                .iter()
                .filter(|b| {
                    let (x, y) = (&p.ways[*a], &p.ways[**b]);
                    (x.leaf, x.date, x.wait) == (y.leaf, y.date, y.wait)
                })
                .count()
                == 1
        }) {
            break;
        }
    }
    for &j in &picked {
        f.signer_for(&p.ways[j].keys, &format!("s{j}"), 2);
    }
    for reached in [false, true] {
        if reached {
            f.mine(1);
        }
        f.read();
        let choices = {
            let mut send = SendModel::new();
            let i = f
                .view(&send)
                .from
                .iter()
                .position(|x| p.is(&x.label))
                .unwrap();
            assert!(send.choose_from(&f.b, &f.s.m, &f.s.node, i));
            f.view(&send).signers.map_or(1, |s| s.choices.len())
        };
        for answer in 0..choices {
            for part in [false, true] {
                let fee = [1000u64, 2345, 10_000, 37_001][r.n(4)];
                payment(
                    &mut f, r, &p, &picked, reached, answer, part, fee, &waits, t, tag,
                );
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn payment(
    f: &mut Fx,
    r: &mut Rng,
    p: &Policy,
    picked: &[usize],
    reached: bool,
    answer: usize,
    part: bool,
    fee: u64,
    waits: &[u32],
    t: &mut Tally,
    tag: &str,
) {
    let who = format!(
        "{tag} reached={reached} answer={answer} part={part} fee={fee} {}",
        p.template
    );
    f.s.log.lock().unwrap().clear();
    let mut send = SendModel::new();
    let i = f
        .view(&send)
        .from
        .iter()
        .position(|x| p.is(&x.label))
        .unwrap();
    assert!(send.choose_from(&f.b, &f.s.m, &f.s.node, i));
    if answer > 0 {
        assert!(send.choose_signer(&f.b, &f.s.m, &f.s.node, answer), "{who}");
    }
    let to = f.r.cli(&["-rpcwallet=funder", "getnewaddress"]);
    send.edit_pay_to(&to);
    let amount = 20_000 + r.n(25_000) as u64;
    if part {
        send.edit_amount(&format!("0.{amount:08}"));
    } else {
        send.set_everything(true);
    }
    send.edit_fee(&format!("{}.{:03}", fee / 1000, fee % 1000));
    f.build(&mut send);
    let v = f.view(&send);
    let Some(review) = v.review.clone() else {
        // A small coin under a high rate can be too little; anything else is a finding.
        eprintln!("NOREVIEW {who}: {:?}", v.result);
        return;
    };
    let name = format!("own-{tag}-{reached}-{answer}-{part}");
    let psbt = f.save(&mut send, &name);
    let kept = unb64(&psbt);
    t.payments += 1;

    let (params, _) = {
        let log = f.s.log.lock().unwrap();
        let x = log
            .iter()
            .rev()
            .find(|(m, _)| *m == Method::WalletCreateFundedPsbt)
            .unwrap();
        (x.1[0].clone(), ())
    };
    let given = params["inputs"][0]["weight"].as_u64().unwrap();
    for i in params["inputs"].as_array().unwrap() {
        assert_eq!(i["weight"].as_u64(), Some(given), "{who}");
    }
    let tx = &kept.unsigned_tx;
    let h = tx.lock_time.to_consensus_u32();
    let s = tx.input[0].sequence.to_consensus_u32();
    let wait = if s == 0xffff_fffd { 0 } else { s };
    assert_eq!(wait > 0, answer > 0, "{who}");
    assert!(wait == 0 || waits.contains(&wait), "{who} {wait}");
    assert!(h == 0 || h == f.h0, "{who} {h}");
    assert!(h == 0 || (reached && wait == 0), "{who} {h}");
    // The date is offered when one key alone waits for it and is in no other way.
    let heir = p.ways.iter().any(|w| {
        w.date
            && w.keys.len() == 1
            && p.ways
                .iter()
                .all(|o| o.date || !o.keys.contains(&w.keys[0]))
    });
    assert_eq!(h > 0, reached && wait == 0 && heir, "{who}");

    // The coins: every one that has waited, and no other.
    let list: Value = serde_json::from_str(&f.r.cli(&[
        &format!(
                "-rpcwallet={}",
                serde_json::from_str::<Vec<String>>(&f.r.cli(&["listwallets"]))
                    .unwrap()
                    .iter()
                    .find(|w| w.starts_with("watch-"))
                    .unwrap()
            ),
        "listunspent",
        "0",
    ]))
    .unwrap();
    let own = {
        let i = p.at(f);
        [
            f.descs()[i].descriptor.clone(),
            f.descs()[i + 1].descriptor.clone(),
        ]
    };
    let ours: Vec<Value> = list
        .as_array()
        .unwrap()
        .iter()
        .filter(|c| {
            c["parent_descs"]
                .as_array()
                .unwrap()
                .iter()
                .any(|d| own.iter().any(|o| o == d.as_str().unwrap()))
        })
        .cloned()
        .collect();
    assert!(!ours.is_empty());
    let mut want: Vec<(String, u64)> = ours
        .iter()
        .filter(|c| c["confirmations"].as_u64().unwrap() >= u64::from(wait.max(1)))
        .map(|c| {
            (
                c["txid"].as_str().unwrap().to_owned(),
                c["vout"].as_u64().unwrap(),
            )
        })
        .collect();
    want.sort();
    let mut got: Vec<(String, u64)> = tx
        .input
        .iter()
        .map(|i| {
            (
                i.previous_output.txid.to_string(),
                u64::from(i.previous_output.vout),
            )
        })
        .collect();
    got.sort();
    assert_eq!(got, want, "{who}");
    t.inputs_max = t.inputs_max.max(got.len());

    // The leaves: exactly the open ones, on each input, seen from the keys' places.
    let open = |w: &Way| (!w.date || (h > 0 && h >= f.h0)) && w.wait <= wait;
    let open_leaves: BTreeSet<usize> = p
        .ways
        .iter()
        .filter(|w| open(w))
        .filter_map(|w| w.leaf)
        .collect();
    for input in &kept.inputs {
        assert_eq!(input.tap_scripts.len(), open_leaves.len(), "{who}");
        let hashes: BTreeSet<TapLeafHash> = input
            .tap_scripts
            .values()
            .map(|(s, v)| {
                assert_eq!(*v, LeafVersion::TapScript);
                TapLeafHash::from_script(s, *v)
            })
            .collect();
        let mut seen = BTreeSet::new();
        for (leaves, (_, path)) in input.tap_key_origins.values() {
            let Some(seat) = seat_of(path) else { continue };
            seen.insert(seat);
            match p.leaf_of[&seat] {
                None => assert!(leaves.is_empty()),
                Some(l) => {
                    assert_eq!(leaves.len(), 1);
                    assert_eq!(
                        hashes.contains(&leaves[0]),
                        open_leaves.contains(&l),
                        "{who} seat {seat}"
                    );
                }
            }
        }
        assert_eq!(seen.len(), p.seats, "{who}: every key is still in the PSBT");
    }
    // Nothing but the leaves is gone: ask Core again for the same payment.
    let watch = f.r.cli(&["listwallets"]);
    let watch: Vec<String> = serde_json::from_str(&watch).unwrap();
    let watch = watch.iter().find(|w| w.starts_with("watch-")).unwrap();
    let mut same = false;
    let mut args = vec![format!("-rpcwallet={watch}")];
    // Core 32 makes a version 2 PSBT unless told otherwise: ask for what the wallet asked for.
    if let Some(version) = params.get("psbt_version") {
        args.extend([
            "-named".to_owned(),
            "walletcreatefundedpsbt".to_owned(),
            format!("inputs={}", params["inputs"]),
            format!("outputs={}", params["outputs"]),
            format!("locktime={}", params["locktime"]),
            format!("options={}", params["options"]),
            "bip32derivs=true".to_owned(),
            format!("psbt_version={version}"),
        ]);
    } else {
        args.extend([
            "walletcreatefundedpsbt".to_owned(),
            params["inputs"].to_string(),
            params["outputs"].to_string(),
            params["locktime"].to_string(),
            params["options"].to_string(),
            "true".to_owned(),
        ]);
    }
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    for _ in 0..40 {
        let raw: Value = serde_json::from_str(&f.r.cli(&args)).unwrap();
        let mut raw = unb64(raw["psbt"].as_str().unwrap());
        if raw.unsigned_tx != kept.unsigned_tx {
            continue;
        }
        for (a, b) in raw.inputs.iter_mut().zip(&kept.inputs) {
            assert!(
                b.tap_scripts
                    .iter()
                    .all(|(k, v)| a.tap_scripts.get(k) == Some(v))
            );
            a.tap_scripts.retain(|k, _| b.tap_scripts.contains_key(k));
        }
        assert_eq!(raw, kept, "{who}");
        same = true;
        break;
    }
    assert!(same, "{who}: Core did not build the same payment again");

    // Amounts, change, fee.
    let sum_in: u64 = kept
        .inputs
        .iter()
        .map(|i| i.witness_utxo.as_ref().unwrap().value.to_sat())
        .sum();
    let sum_out: u64 = tx.output.iter().map(|o| o.value.to_sat()).sum();
    assert_eq!(sum_in - sum_out, review.fee, "{who}");
    let script = |a: &str| {
        a.parse::<bitcoin::Address<_>>()
            .unwrap()
            .assume_checked()
            .script_pubkey()
    };
    let paid: Vec<_> = tx
        .output
        .iter()
        .filter(|o| o.script_pubkey == script(&to))
        .collect();
    assert_eq!(paid.len(), 1);
    if part {
        assert_eq!(paid[0].value.to_sat(), amount);
    }
    for o in tx.output.iter().filter(|o| o.script_pubkey != script(&to)) {
        let a = bitcoin::Address::from_script(&o.script_pubkey, bitcoin::Network::Regtest).unwrap();
        let info: Value = serde_json::from_str(&f.r.cli(&[
            &format!("-rpcwallet={watch}"),
            "getaddressinfo",
            &a.to_string(),
        ]))
        .unwrap();
        assert_eq!(info["ismine"], json!(true), "{who}");
        assert!(
            review
                .outputs
                .iter()
                .any(|x| x.change && x.address == a.to_string() && x.sats == o.value.to_sat())
        );
    }
    let (low, high) = shown(&review.lines);
    assert!(low >= fee, "{who} {low}");
    eprintln!(
        "SAYS {who} h={h} inputs={} given={given} | {} | {}",
        got.len(),
        review
            .lines
            .iter()
            .find(|l| l.starts_with("Fee: "))
            .unwrap(),
        review.not_signed
    );

    let mut best = 0;
    let mut largest = 0;
    let mut late: Option<String> = None;
    for &j in picked {
        let w = &p.ways[j];
        let open = open(w);
        for (kind, all) in [
            ("whole", false),
            ("whole", true),
            ("bare", false),
            ("bare", true),
        ] {
            let hex = if kind == "whole" {
                whole(
                    f,
                    &PREFIX.with(|x| format!("{}s{j}", x.borrow())),
                    &psbt,
                    all,
                )
            } else {
                let mut q = kept.clone();
                let made: usize = w.keys.iter().map(|k| bare(&mut q, *k, all)).sum();
                if w.leaf.is_some() && !open_leaves.contains(&w.leaf.unwrap()) {
                    assert_eq!(made, 0, "{who}: a closed leaf was signed");
                }
                finalize(f, &b64(&q))
            };
            assert_eq!(hex.is_some(), open, "{who} {kind} {all} {w:?}");
            let Some(hex) = hex else {
                t.closed += 1;
                continue;
            };
            let signed: Transaction = deserialize_hex(&hex).unwrap();
            for i in &signed.input {
                let real = 164 + serialize(&i.witness).len() as u64;
                assert!(real <= given, "{who} {w:?} {real} > {given}");
                largest = largest.max(real);
            }
            let res: Value = serde_json::from_str(&f.r.cli(&[
                "testmempoolaccept",
                &json!([hex]).to_string(),
                "0",
            ]))
            .unwrap();
            assert_eq!(
                res[0]["allowed"],
                json!(true),
                "{who} {kind} {all} {w:?} {res}"
            );
            let size = res[0]["vsize"].as_u64().unwrap();
            assert_eq!(sat(&res[0]["fees"]["base"]), review.fee);
            assert!(
                review.fee * 1000 >= fee * size,
                "{who} {w:?}: {} sat for {size} vB",
                review.fee
            );
            if all {
                best = best.max(review.fee * 1000 / size);
            }
            t.accepted += 1;
            if (w.date || w.wait > 0) && w.wait == wait {
                late = Some(hex);
            }
        }
    }
    // The figure on the screen is the best rate a signer of this payment really pays.
    if picked.len() == p.ways.len() {
        assert!(best <= high, "{who}: {best} above the shown {high}");
        assert!(
            best + 1 >= high.min(best.max(high)),
            "{who}: shown {high}, real {best}"
        );
        *t.slack.entry(given - largest).or_default() += 1;
    }
    assert!(best <= high, "{who}: {best} above the shown {high}");
    // One block earlier Core refuses the locked signer.
    if let Some(hex) = late {
        let tip = f.r.cli(&["getbestblockhash"]);
        let youngest = {
            let confs: Vec<u64> = list
                .as_array()
                .unwrap()
                .iter()
                .filter(|c| {
                    got.contains(&(
                        c["txid"].as_str().unwrap().to_owned(),
                        c["vout"].as_u64().unwrap(),
                    ))
                })
                .map(|c| c["confirmations"].as_u64().unwrap())
                .collect();
            *confs.iter().min().unwrap()
        };
        f.r.cli(&["invalidateblock", &tip]);
        let res: Value =
            serde_json::from_str(&f.r.cli(&["testmempoolaccept", &json!([hex]).to_string(), "0"]))
                .unwrap();
        if h > 0 {
            assert_eq!(res[0]["reject-reason"], json!("non-final"), "{who} {res}");
            t.too_early += 1;
        } else if youngest == u64::from(wait) {
            assert_eq!(
                res[0]["reject-reason"],
                json!("non-BIP68-final"),
                "{who} {res}"
            );
            t.too_early += 1;
        }
        f.r.cli(&["reconsiderblock", &tip]);
        assert_eq!(f.r.cli(&["getbestblockhash"]), tip);
    }
}

/// `RW_TR_SEED` and `RW_TR_WALLETS` (each shard) draw other wallets and more of them.
fn shard(n: u64) {
    let seed = std::env::var("RW_TR_SEED").map_or(0x5eed_0316, |s| s.parse::<u64>().unwrap());
    let want: usize = std::env::var("RW_TR_WALLETS").map_or(2, |s| s.parse().unwrap());
    let mut r = Rng(seed ^ (n << 40));
    let mut t = Tally::default();
    // Allow replacement draws, but a run of refusals must end in failure.
    for i in 0..want.saturating_mul(16) {
        if t.wallets == want {
            break;
        }
        wallet(&mut r, &format!("own{n}-{i}"), &mut t);
    }
    eprintln!("TALLY shard {n} seed {seed}: {t:?}");
    assert_eq!(t.wallets, want, "shard {n} exhausted its replacement draws");
    assert!(t.accepted > 0, "shard {n} judged no payments");
}

macro_rules! shards { ($($name:ident $n:expr;)*) => { $(
    #[test]
    #[ignore = "needs Bitcoin Core"]
    fn $name() { shard($n); }
)* } }
shards! { regtest_tr_own_0 0; regtest_tr_own_1 1; regtest_tr_own_2 2; regtest_tr_own_3 3; }

/// A node that answers `walletcreatefundedpsbt` with a changed PSBT.
struct Lying<F: FnMut(&mut Psbt)> {
    inner: Box<dyn refugium_node::core::Core + Send>,
    lie: F,
}
impl<F: FnMut(&mut Psbt)> refugium_node::core::Core for Lying<F> {
    fn read_cookie(
        &mut self,
    ) -> Result<refugium_node::cookie::Cookie, refugium_node::core::Failure> {
        self.inner.read_cookie()
    }
    fn call(
        &mut self,
        w: Option<&str>,
        m: Method,
        p: Vec<Value>,
    ) -> refugium_node::core::CallResult {
        self.inner.call(w, m, p)
    }
    fn call_named(
        &mut self,
        w: Option<&str>,
        m: Method,
        p: serde_json::Map<String, Value>,
    ) -> refugium_node::core::CallResult {
        let r = self.inner.call_named(w, m, p)?;
        if m != Method::WalletCreateFundedPsbt {
            return Ok(r);
        }
        let mut v: Value = serde_json::from_str(r.get()).unwrap();
        let mut p = unb64(v["psbt"].as_str().unwrap());
        (self.lie)(&mut p);
        v["psbt"] = json!(b64(&p));
        // Keep Core's own fee text.
        let fee = r
            .get()
            .split("\"fee\":")
            .nth(1)
            .unwrap()
            .split([',', '}'])
            .next()
            .unwrap();
        let text = format!(
            "{{\"psbt\":{},\"fee\":{fee},\"changepos\":{}}}",
            v["psbt"], v["changepos"]
        );
        Ok(serde_json::value::RawValue::from_string(text).unwrap())
    }
    fn check_cookie(&mut self) -> Result<(), refugium_node::core::Failure> {
        self.inner.check_cookie()
    }
}

#[test]
#[ignore = "needs Bitcoin Core"]
fn regtest_tr_own_lies() {
    const T: &str =
        "tr(@0,{multi_a(2,@1,@2,@3),{and_v(v:pk(@4),older(3)),and_v(v:pk(@5),after({H}))}})";
    let mut f = Fx::new("own-lies", T, 6, Delta::Blocks(DELTA)).unwrap();
    f.fund("0.00100000");
    f.mine(5);
    f.fund("0.00200000");
    f.read();
    let other: bitcoin::Address<_> =
        f.r.cli(&["-rpcwallet=funder", "getnewaddress"])
            .parse()
            .unwrap();
    let other = other.assume_checked().script_pubkey();
    let foreign: Value =
        serde_json::from_str(&f.r.cli(&["-rpcwallet=funder", "listunspent"])).unwrap();
    let foreign = foreign[0].clone();
    let x = bitcoin::XOnlyPublicKey::from_slice(
        &<[u8; 32] as bitcoin::hex::FromHex>::from_hex(
            "79be667ef9dcbbac55a06295ce870b07029bfcdb2dce28d959f2815b16f81798",
        )
        .unwrap(),
    )
    .unwrap();
    type Lie = Box<dyn FnMut(&mut Psbt) + Send>;
    let node = |b: u8| bitcoin::TapNodeHash::from_byte_array([b; 32]);
    let (o1, o2) = (other.clone(), other.clone());
    let lies: Vec<(&str, Lie)> = vec![
        ("honest", Box::new(|_| {})),
        (
            "output 0 to another place",
            Box::new(move |p| p.unsigned_tx.output[0].script_pubkey = o1.clone()),
        ),
        (
            "output 1 to another place",
            Box::new(move |p| p.unsigned_tx.output[1].script_pubkey = o2.clone()),
        ),
        (
            "output 0 less by 1",
            Box::new(|p| p.unsigned_tx.output[0].value -= bitcoin::Amount::from_sat(1)),
        ),
        (
            "output 1 less by 1",
            Box::new(|p| p.unsigned_tx.output[1].value -= bitcoin::Amount::from_sat(1)),
        ),
        (
            "sighash NONE",
            Box::new(|p| p.inputs[0].sighash_type = Some(TapSighashType::None.into())),
        ),
        (
            "sighash SINGLE|ACP",
            Box::new(|p| {
                p.inputs[1].sighash_type = Some(TapSighashType::SinglePlusAnyoneCanPay.into())
            }),
        ),
        (
            "sighash ALL|ACP",
            Box::new(|p| {
                p.inputs[1].sighash_type = Some(TapSighashType::AllPlusAnyoneCanPay.into())
            }),
        ),
        (
            "sighash ALL (allowed)",
            Box::new(|p| p.inputs[0].sighash_type = Some(TapSighashType::All.into())),
        ),
        (
            "foreign input",
            Box::new(move |p| {
                p.unsigned_tx.input[0].previous_output =
                    format!("{}:{}", foreign["txid"].as_str().unwrap(), foreign["vout"])
                        .parse()
                        .unwrap();
            }),
        ),
        (
            "one input less",
            Box::new(|p| {
                p.unsigned_tx.input.pop();
                p.inputs.pop();
            }),
        ),
        (
            "sequence",
            Box::new(|p| p.unsigned_tx.input[0].sequence = bitcoin::Sequence(3)),
        ),
        (
            "locktime",
            Box::new(|p| {
                p.unsigned_tx.lock_time = bitcoin::absolute::LockTime::from_height(100).unwrap()
            }),
        ),
        (
            "witness amount",
            Box::new(|p| {
                p.inputs[0].witness_utxo.as_mut().unwrap().value += bitcoin::Amount::from_sat(1)
            }),
        ),
        (
            "open leaf gone",
            Box::new(|p| {
                let k = p.inputs[0]
                    .tap_scripts
                    .iter()
                    .find(|(_, v)| v.0.len() > 60)
                    .unwrap()
                    .0
                    .clone();
                p.inputs[0].tap_scripts.remove(&k);
            }),
        ),
        (
            "second tapscript",
            Box::new(|p| {
                let (mut k, mut v) = p.inputs[0]
                    .tap_scripts
                    .iter()
                    .next()
                    .map(|(k, v)| (k.clone(), v.clone()))
                    .unwrap();
                k.internal_key =
                    bitcoin::XOnlyPublicKey::from_slice(&[2; 32]).unwrap_or(k.internal_key);
                v.0 = bitcoin::ScriptBuf::from_bytes(vec![0x51]);
                let b = bitcoin::taproot::TaprootMerkleBranch::decode(&[9u8; 32]).unwrap();
                k.merkle_branch = b;
                p.inputs[0].tap_scripts.insert(k, v);
            }),
        ),
        (
            "closed leaf's script changed",
            Box::new(|p| {
                for v in p.inputs[0].tap_scripts.values_mut() {
                    if v.0.len() < 40 {
                        v.0 = bitcoin::ScriptBuf::from_bytes(vec![0x51]);
                    }
                }
            }),
        ),
        (
            "merkle root changed",
            Box::new(move |p| p.inputs[0].tap_merkle_root = Some(node(7))),
        ),
        (
            "merkle root gone",
            Box::new(|p| p.inputs[0].tap_merkle_root = None),
        ),
        (
            "internal key changed",
            Box::new(move |p| p.inputs[0].tap_internal_key = Some(x)),
        ),
        (
            "internal key gone",
            Box::new(|p| p.inputs[0].tap_internal_key = None),
        ),
        (
            "input derivations gone",
            Box::new(|p| p.inputs[0].tap_key_origins.clear()),
        ),
        (
            "change: internal key changed",
            Box::new(move |p| {
                for o in &mut p.outputs {
                    if o.tap_internal_key.is_some() {
                        o.tap_internal_key = Some(x)
                    }
                }
            }),
        ),
        (
            "change: tree gone",
            Box::new(|p| {
                for o in &mut p.outputs {
                    o.tap_tree = None
                }
            }),
        ),
        (
            "change: derivations gone",
            Box::new(|p| {
                for o in &mut p.outputs {
                    o.tap_key_origins.clear()
                }
            }),
        ),
        (
            "a signature that is none",
            Box::new(|p| {
                p.inputs[0].tap_key_sig =
                    Some(bitcoin::taproot::Signature::from_slice(&[1; 64]).unwrap())
            }),
        ),
        (
            "a final witness",
            Box::new(|p| {
                p.inputs[0].final_script_witness = Some(bitcoin::Witness::from_slice(&[[1u8; 64]]))
            }),
        ),
    ];
    for (name, mut lie) in lies {
        let mut send = SendModel::new();
        let i = f
            .view(&send)
            .from
            .iter()
            .position(|x| x.label.starts_with(ALL))
            .unwrap();
        assert!(send.choose_from(&f.b, &f.s.m, &f.s.node, i));
        let to = f.r.cli(&["-rpcwallet=funder", "getnewaddress"]);
        send.edit_pay_to(&to);
        send.edit_amount("0.0004");
        send.edit_fee("2");
        let call = send.begin_build(&f.b, &f.s.m, &mut f.s.node).unwrap();
        let mut core = Lying {
            inner: f.s.core(call.values()),
            lie: &mut lie,
        };
        let done = std::thread::scope(|t| {
            std::thread::Builder::new()
                .stack_size(mr_codec::par::STACK_BYTES)
                .spawn_scoped(t, || {
                    send::run_build(call, &mut core, &SystemClock, &RealAddressApi)
                })
                .unwrap()
                .join()
                .unwrap()
        });
        send.finish_build(&mut f.s.node, done);
        let v = f.view(&send);
        let ready = v.review.is_some();
        let sent = ready.then(|| {
            // What the owner's key makes of it, from the PSBT alone.
            let mut q = unb64(&f.save(
                &mut send,
                &format!("lie-{}", name.replace([' ', '|', ':'], "-")),
            ));
            bare(&mut q, 0, false);
            finalize(&f, &b64(&q)).map(|hex| f.refused(&hex))
        });
        eprintln!(
            "LIE {name}: ready={ready} {:?} signed by @0: {sent:?}",
            v.result
        );
        // Not checked for `wsh` either: a derivation, a change output's own fields and a signature
        // that was there before.
        let open = [
            "input derivations gone",
            "change: internal key changed",
            "change: tree gone",
            "change: derivations gone",
            "a signature that is none",
            "a final witness",
        ];
        if !open.contains(&name) {
            assert_eq!(
                ready,
                ["honest", "sighash ALL (allowed)"].contains(&name),
                "{name}"
            );
            assert!(sent.is_none_or(|s| s == Some(None)), "{name}");
        }
    }
}

/// As `cards::mint_with_row`, from a shapes file.
fn mint_shapes(blocks: Vec<String>, seats: usize, height: u32) -> cards::Minted {
    use mr_codec::api::{self, CreateRequest, KeyRequest, Network, ScriptedIo};
    use std::str::FromStr;
    let file = dir("own-shapes").join("shapes.txt");
    std::fs::write(&file, format!("{}\n", blocks.join("\n\n"))).unwrap();
    cards::stack(move || {
        let letters: Vec<String> = (0..seats)
            .map(|i| char::from(b'B' + u8::try_from(i).unwrap()).to_string())
            .collect();
        let mut a = CreateRequest::default();
        a.shapes = Some(file);
        a.preset = Some("none".into());
        a.height = Some(height);
        a.time = Some(u32::try_from(unix()).unwrap());
        a.accept_tip = true;
        a.accept_deadline = true;
        a.accept_set_end = true;
        a.keys = KeyRequest {
            keys: (0..seats).map(cards::record).collect(),
            ..Default::default()
        };
        a.role = vec![format!("creator=creator:{}", letters.join(","))];
        a.seat_map = Some(letters.join(","));
        a.no_other_cards_on_these_paths = true;
        let mut io = ScriptedIo::new("");
        let o = api::create(a, Network::Signet, &mut io);
        let out = o.stdout();
        let err = o.stderr().as_str().to_owned();
        let Ok((0, Some(card))) = o.result else {
            panic!("create: {err}")
        };
        // Each shape's keys have their own tie, printed in the shapes' order.
        let mut ties: Vec<[u8; 4]> = vec![];
        for x in out.split("--tie ").filter_map(|r| r.get(..8)) {
            let b: Vec<u8> = (0..4)
                .filter_map(|i| u8::from_str_radix(&x[2 * i..2 * i + 2], 16).ok())
                .collect();
            if let Ok(b) = <[u8; 4]>::try_from(b)
                && !ties.contains(&b)
            {
                ties.push(b);
            }
        }
        eprintln!("TIES {ties:02x?}");
        assert_eq!(ties.len(), 3, "{out}");
        let plates = (0..seats)
            .map(|i| {
                let path = bitcoin::bip32::DerivationPath::from_str(&format!("m/270028'/1'/{i}'"))
                    .unwrap();
                let s = cards::seed(i);
                let kc = mk_codec::KeyCard::new(
                    vec![
                        ties[if i < 3 {
                            0
                        } else if i < 5 {
                            1
                        } else {
                            2
                        }],
                    ],
                    Some(
                        bitcoin::bip32::Fingerprint::from_str(&s.master_fingerprint().to_string())
                            .unwrap(),
                    ),
                    path.clone(),
                    s.xpub_at(&path, Network::Signet).unwrap(),
                );
                format!("@{i}={}", mk_codec::encode(&kc).unwrap().join(" "))
            })
            .collect();
        cards::Minted {
            card: card.strings.join(" "),
            plates,
            set_id: card.set_id,
        }
    })
}

fn way(keys: &[usize], date: bool, wait: u32, leaf: Option<usize>) -> Way {
    Way {
        keys: keys.to_vec(),
        date,
        wait,
        leaf,
    }
}

/// A Core wallet `l` that holds the whole receive descriptor `d` with the private keys of `keys`.
fn signer(f: &Fx, l: &str, d: &str, keys: &[usize]) {
    f.r.cli(&[
        "-named",
        "createwallet",
        &format!("wallet_name={l}"),
        "blank=true",
    ]);
    let mut body = d.split('#').next().unwrap().to_owned();
    for seat in keys {
        let (public, private) = cards::descriptor_key(*seat);
        body = body.replace(&public, &private);
    }
    let info: Value = serde_json::from_str(&f.r.cli(&["getdescriptorinfo", &body])).unwrap();
    f.r.cli(&[&format!("-rpcwallet={l}"), "importdescriptors",
        &json!([{"desc": format!("{body}#{}", info["checksum"].as_str().unwrap()), "timestamp": "now", "range": [0, 5]}]).to_string()]);
}

/// Three refuges on one card, two of them taproot with other sizes: each payment is sized by its own.
#[test]
#[ignore = "needs Bitcoin Core"]
fn regtest_tr_own_shapes() {
    let r = Regtest::start("own-shapes").unwrap();
    r.cli(&["createwallet", "funder"]);
    let funder = r.cli(&["-rpcwallet=funder", "getnewaddress"]);
    r.cli(&["generatetoaddress", "101", &funder]);
    let tip = r.cli(&["getblockcount"]).parse::<u32>().unwrap();
    let h0 = tip + 60;
    let t0 = "tr(@0,{pk(@1),and_v(v:pk(@2),older(7))})".to_owned();
    let t1 = format!("wsh(or_d(pk(@3),and_v(v:pkh(@4),after({h0}))))");
    let t2 = format!("tr(UNSPENDABLE(liana),{{multi_a(2,@5,@6,@7),and_v(v:pk(@8),after({h0}))}})");
    let card = mint_shapes(
        vec![
            format!("template {t0}\nslots none\nname One"),
            format!("template {t1}\nslots none\ndelta-blocks {DELTA}\nname Two"),
            format!("template {t2}\nslots none\ndelta-blocks {DELTA}\nname Three"),
        ],
        9,
        tip,
    );
    let mut id = [0u8; 8];
    for (i, b) in id.iter_mut().enumerate() {
        *b = u8::from_str_radix(&card.set_id[2 * i..2 * i + 2], 16).unwrap();
    }
    let keys: Vec<_> = (0..9)
        .map(|i| {
            cards::seed(i)
                .xpub_at(
                    &format!("m/270028'/1'/{i}'").parse().unwrap(),
                    mr_codec::api::Network::Signet,
                )
                .ok()
        })
        .collect();
    let sc: Vec<String> = mr_codec::render::seat_checks_of(&id, &keys)
        .unwrap()
        .iter()
        .enumerate()
        .map(|(i, v)| format!("@{i}={}{v}", if v.starts_with("sc:") { "" } else { "sc:" }))
        .collect();
    let scs: Vec<&str> = sc.iter().map(String::as_str).collect();
    let plates: Vec<&str> = card.plates.iter().map(String::as_str).collect();
    let s = first_session_of(
        Session::with_model(&r, watch_support::model(&card.card, &plates, &scs)),
        Step5State::Checked,
    );
    let mut f = Fx {
        r,
        s,
        b: BalanceModel::new(),
        funder,
        h0,
        to: String::new(),
    };
    let ps = [
        Policy {
            template: t0,
            seats: 3,
            ways: vec![
                way(&[0], false, 0, None),
                way(&[1], false, 0, Some(0)),
                way(&[2], false, 7, Some(1)),
            ],
            leaf_of: BTreeMap::from([(0, None), (1, Some(0)), (2, Some(1))]),
            member: (ALL, 0),
        },
        Policy {
            template: t2,
            seats: 4,
            ways: vec![
                way(&[5, 6], false, 0, Some(0)),
                way(&[6, 7], false, 0, Some(0)),
                way(&[8], true, 0, Some(1)),
            ],
            leaf_of: BTreeMap::from([(5, Some(0)), (6, Some(0)), (7, Some(0)), (8, Some(1))]),
            member: (ALL, 2),
        },
    ];
    for d in f.descs() {
        eprintln!("DESC {} {}", d.change, d.label);
    }
    let mut t = Tally::default();
    let mut rng = Rng(7);
    for p in &ps {
        let i = p.at(&f);
        for n in 0..2 {
            f.r.cli(&[
                "-rpcwallet=funder",
                "sendtoaddress",
                &f.addr(i, n),
                "0.00300000",
            ]);
        }
        for (j, w) in p.ways.iter().enumerate() {
            let l = format!("m{}-s{j}", p.member.1);
            let d = f.descs()[i].descriptor.clone();
            signer(&f, &l, &d, &w.keys);
        }
    }
    let wsh = f
        .descs()
        .iter()
        .position(|d| !d.change && d.label.contains("; shape 1 (id"))
        .unwrap();
    f.r.cli(&[
        "-rpcwallet=funder",
        "sendtoaddress",
        &f.addr(wsh, 0),
        "0.00300000",
    ]);
    f.mine(7);
    for reached in [false, true] {
        if reached {
            f.mine_to(u64::from(h0));
        }
        f.read();
        for p in &ps {
            let waits: Vec<u32> = p.ways.iter().map(|w| w.wait).filter(|w| *w > 0).collect();
            for answer in 0..=waits.len() {
                for part in [false, true] {
                    PREFIX.with(|x| *x.borrow_mut() = format!("m{}-", p.member.1));
                    payment(
                        &mut f,
                        &mut rng,
                        p,
                        &(0..p.ways.len()).collect::<Vec<_>>(),
                        reached,
                        answer,
                        part,
                        5_000,
                        &waits,
                        &mut t,
                        &format!("shapes{}", p.member.1),
                    );
                }
            }
        }
    }
    eprintln!("TALLY shapes {t:?}");
    assert!(t.accepted > 0, "shapes judged no payments");
}

std::thread_local! {
    static PREFIX: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
}

/// Money in slot 1 (a variant with another wait) is paid from slot 1's own lock and size.
#[test]
#[ignore = "needs Bitcoin Core"]
fn regtest_tr_own_slot() {
    const T: &str = "tr(UNSPENDABLE(liana),{thresh(2,pk(@0),s:pk(@1),s:pk(@2)),{and_v(v:pk(@3),older(20)),and_v(v:pk(@4),after({H}))}})";
    let mut f = Fx::with_row(
        "own-slot",
        T,
        5,
        Delta::Blocks(DELTA),
        Some(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/support/tr-sweep.rows"
        )),
    )
    .unwrap();
    for d in f.descs().iter().take(6) {
        eprintln!("DESC {} {}", d.change, d.label);
    }
    let v = f.view(&SendModel::new());
    assert!(v.from.is_empty());
    let slot = f
        .descs()
        .iter()
        .position(|d| !d.change && d.label.starts_with("member (0, 1) "))
        .unwrap();
    let a = f.addr(slot, 0);
    f.r.cli(&["-rpcwallet=funder", "sendtoaddress", &a, "0.00300000"]);
    f.mine(12);
    f.read();
    let p = Policy {
        template: T.to_owned(),
        seats: 5,
        ways: vec![
            way(&[0, 1], false, 0, Some(0)),
            way(&[1, 2], false, 0, Some(0)),
            way(&[3], false, 10, Some(1)),
            way(&[4], true, 0, Some(2)),
        ],
        leaf_of: BTreeMap::from([
            (0, Some(0)),
            (1, Some(0)),
            (2, Some(0)),
            (3, Some(1)),
            (4, Some(2)),
        ]),
        member: ("member (0, 1) ", 0),
    };
    let d = f.descs()[slot].descriptor.clone();
    for (j, w) in p.ways.iter().enumerate() {
        signer(&f, &format!("s{j}"), &d, &w.keys);
    }
    let (mut t, mut rng, h0) = (Tally::default(), Rng(9), f.h0);
    for reached in [false, true] {
        if reached {
            f.mine_to(u64::from(h0));
            f.read();
        }
        for answer in 0..2 {
            for part in [false, true] {
                payment(
                    &mut f,
                    &mut rng,
                    &p,
                    &[0, 1, 2, 3],
                    reached,
                    answer,
                    part,
                    5_000,
                    &[10],
                    &mut t,
                    "slot",
                );
            }
        }
    }
    eprintln!("TALLY slot {t:?}");
    assert!(t.accepted > 0, "slot judged no payments");
}

/// Refresh, Move forward and the move-in, before the date and after it: every coin goes in, the
/// money lands on the first receive descriptor of the right epoch and slot, only today's people
/// can sign, and the rest of the new coin starts at its own block.
#[test]
#[ignore = "needs Bitcoin Core"]
fn regtest_tr_own_sweeps() {
    use refugium_view::action::{ActionKind, ActionModel, run_continue};
    const T: &str = "tr(UNSPENDABLE(liana),{thresh(2,pk(@0),s:pk(@1),s:pk(@2)),{and_v(v:pk(@3),older(20)),and_v(v:pk(@4),after({H}))}})";
    let mut f = Fx::with_row(
        "own-sweeps",
        T,
        5,
        Delta::Blocks(DELTA),
        Some(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/support/tr-sweep.rows"
        )),
    )
    .unwrap();
    // Three coins, both chains: one the rest heir could spend already, one half rested, one new.
    let place = |f: &Fx, m: &str, change: bool| {
        // A change descriptor has no label of its own: it follows its receive descriptor.
        f.descs()
            .iter()
            .position(|d| !d.change && d.label.starts_with(m))
            .unwrap()
            + usize::from(change)
    };
    let (here, chg) = (
        place(&f, "member (0, 0) ", false),
        place(&f, "member (0, 0) ", true),
    );
    assert!(f.descs()[chg].change);
    let there = place(&f, "member (0, 1) ", false);
    for (i, n, wait) in [(here, 0, 25), (chg, 0, 10), (here, 1, 1)] {
        for a in [f.addr(i, n), f.addr(there, n + 2 * u64::from(i == chg))] {
            f.r.cli(&["-rpcwallet=funder", "sendtoaddress", &a, "0.00100000"]);
        }
        f.mine(wait);
    }
    for (j, keys) in [vec![0, 1], vec![1, 2], vec![3], vec![4]]
        .iter()
        .enumerate()
    {
        f.signer_for(keys, &format!("w{j}"), 2);
        signer(&f, &format!("v{j}"), &f.descs()[there].descriptor, keys);
    }
    let watch = f.s.m.kept(&f.s.node).unwrap().wallet.clone();
    let run = |f: &mut Fx, kind: ActionKind, to: &str, tag: &str| -> Option<String> {
        // The move-in takes the variant's coins, by the variant's own keys.
        let w = if matches!(kind, ActionKind::MoveIn { .. }) {
            "v"
        } else {
            "w"
        };
        let mut a = ActionModel::new();
        a.open(kind, 0, 0);
        a.edit_fee("2.345");
        let s = &mut f.s;
        if let Some(block) = a.view(&f.b, &s.m, &s.node).unwrap().block {
            if let Some(x) = block.sentence {
                eprintln!("SWEEP {tag} asks {:?}", x.sentence);
                a.edit_sentence(x.sentence);
            }
            if block.tick.is_some() {
                a.set_tick(true);
            }
        }
        s.log.lock().unwrap().clear();
        let call = match a.begin_continue(&f.b, &s.m, &mut s.node) {
            Ok(c) => c,
            Err(e) => {
                eprintln!("SWEEP {tag} off: {e:?} {:?}", a.view(&f.b, &s.m, &s.node));
                return None;
            }
        };
        let mut core = s.core(call.values());
        let done = std::thread::scope(|t| {
            std::thread::Builder::new()
                .stack_size(mr_codec::par::STACK_BYTES)
                .spawn_scoped(t, || {
                    run_continue(call, core.as_mut(), &SystemClock, &RealAddressApi)
                })
                .unwrap()
                .join()
                .unwrap()
        });
        a.finish_continue(&mut f.b, &s.m, &mut s.node, done);
        assert!(a.at_step2(), "{tag} {:?}", a.view(&f.b, &s.m, &s.node));
        let path = dir(&format!("own-sweep-{tag}")).join("unsigned.psbt");
        assert_eq!(a.save(&path, false), SaveResult::Saved);
        let psbt = base64::engine::general_purpose::STANDARD.encode(std::fs::read(path).unwrap());
        let p = unb64(&psbt);
        eprintln!(
            "SWEEP {tag} {:?}",
            a.view(&f.b, &f.s.m, &f.s.node).unwrap().step2
        );
        assert_eq!(p.unsigned_tx.input.len(), 3, "{tag}: every coin");
        assert_eq!(p.unsigned_tx.output.len(), 1, "{tag}");
        assert_eq!(p.unsigned_tx.lock_time.to_consensus_u32(), 0, "{tag}");
        assert!(
            p.inputs.iter().all(|i| i.tap_scripts.len() == 1),
            "{tag}: only today's leaf"
        );
        let out = &p.unsigned_tx.output[0];
        let address = bitcoin::Address::from_script(&out.script_pubkey, bitcoin::Network::Regtest)
            .unwrap()
            .to_string();
        let info: Value = serde_json::from_str(&f.r.cli(&[
            &format!("-rpcwallet={watch}"),
            "getaddressinfo",
            &address,
        ]))
        .unwrap();
        let want = place(f, to, false);
        assert_eq!(
            info["parent_desc"].as_str().unwrap(),
            f.descs()[want].descriptor,
            "{tag}: the target"
        );
        for (j, all) in [(2, false), (3, false)] {
            assert!(
                whole(f, &format!("{w}{j}"), &psbt, all).is_none(),
                "{tag}: heir {j} signed"
            );
        }
        let mut last = None;
        for (j, all) in [(0, false), (0, true), (1, false), (1, true)] {
            let hex = whole(f, &format!("{w}{j}"), &psbt, all).unwrap();
            let v: Value =
                serde_json::from_str(&f.r.cli(&["testmempoolaccept", &json!([hex]).to_string()]))
                    .unwrap();
            assert_eq!(v[0]["allowed"], json!(true), "{tag} {v}");
            let fee = sat(&v[0]["fees"]["base"]);
            assert_eq!(fee, 300_000 - out.value.to_sat());
            assert!(
                fee * 1000 >= 2345 * v[0]["vsize"].as_u64().unwrap(),
                "{tag}: rate under the chosen"
            );
            last = Some(hex);
        }
        last
    };
    for reached in [false, true] {
        if reached {
            f.mine_to(u64::from(f.h0));
        }
        f.read();
        let forward = run(
            &mut f,
            ActionKind::Move,
            "member (1, 0) ",
            &format!("move-{reached}"),
        );
        assert!(forward.is_some());
        let slot = run(
            &mut f,
            ActionKind::MoveIn { slot: 1 },
            "member (0, 0) ",
            &format!("movein-{reached}"),
        );
        let fresh = run(
            &mut f,
            ActionKind::Refresh,
            "member (0, 0) ",
            &format!("refresh-{reached}"),
        );
        assert!(slot.is_some() && fresh.is_some(), "{reached}");
        if !reached {
            continue;
        }
        let fresh = fresh.unwrap();
        f.r.cli(&["sendrawtransaction", &fresh]);
        f.mine(19);
        f.read();
        // 19 confirmations: the rest heir's payment is not offered; at 20 it is, and Core takes it.
        let mut send = SendModel::new();
        let i = f
            .view(&send)
            .from
            .iter()
            .position(|x| x.label.starts_with(ALL))
            .unwrap();
        assert!(send.choose_from(&f.b, &f.s.m, &f.s.node, i));
        let early = send.choose_signer(&f.b, &f.s.m, &f.s.node, 1);
        f.mine(1);
        f.read();
        let (mut send, _) = f.send_as(ALL, 1, None);
        let psbt = f.save(&mut send, "own-sweep-rested");
        let hex = whole(&f, "w2", &psbt, false).unwrap();
        assert_eq!(f.refused(&hex), None);
        assert!(!early, "the rest heir was offered at 19 confirmations");
    }
}

/// Change: none, below what Core keeps, just above it, and known again by Balance once it confirms;
/// it goes where the same payment of a `wsh` wallet puts it.
#[test]
#[ignore = "needs Bitcoin Core"]
fn regtest_tr_own_change() {
    let tr = change_of(
        "own-change",
        "tr(@0,{multi_a(2,@1,@2,@3),{and_v(v:pk(@4),older(3)),and_v(v:pk(@5),after({H}))}})",
    );
    let wsh = change_of(
        "own-change-wsh",
        "wsh(or_i(or_i(pk(@0),multi(2,@1,@2,@3)),or_i(and_v(v:pkh(@4),older(3)),and_v(v:pkh(@5),after({H})))))",
    );
    assert_eq!(tr, wsh, "the chain of the change");
}

fn change_of(name: &str, template: &str) -> String {
    let mut f = Fx::new(name, template, 6, Delta::Blocks(DELTA)).unwrap();
    f.fund("0.00100000");
    f.mine(5);
    f.signer_for(&[1, 2], "s", 4);
    let watch = f.s.m.kept(&f.s.node).unwrap().wallet.clone();
    f.read();
    let number = |d: &str| {
        d.split("/*")
            .next()
            .unwrap()
            .rsplit('/')
            .next()
            .unwrap()
            .to_owned()
    };
    let mut chain = String::new();
    let mut hold = None;
    let (mut with, mut without) = (0, 0);
    for left in [1u64, 100, 329, 330, 331, 400, 700, 1500, 40_000] {
        // The fee of the 1-in 2-out payment at 2 sat/vB, by the heaviest open path.
        let mut send = SendModel::new();
        let i = f
            .view(&send)
            .from
            .iter()
            .position(|x| x.label.starts_with(ALL))
            .unwrap();
        assert!(send.choose_from(&f.b, &f.s.m, &f.s.node, i));
        let to = f.r.cli(&["-rpcwallet=funder", "getnewaddress"]);
        send.edit_pay_to(&to);
        // 1 in, 2 out: 137 vbytes without the witness, and the heaviest input's 469 - 164 WU.
        let fee = 2 * (137u64 + 77);
        let amount = 100_000 - fee - left;
        send.edit_amount(&format!("0.{amount:08}"));
        send.edit_fee("2");
        f.build(&mut send);
        let v = f.view(&send);
        let Some(review) = v.review.clone() else {
            eprintln!("LEFT {left}: {:?}", v.result);
            continue;
        };
        let psbt = f.save(&mut send, &format!("{name}-{left}"));
        let p = unb64(&psbt);
        let sum: u64 = p.unsigned_tx.output.iter().map(|o| o.value.to_sat()).sum();
        assert_eq!(review.fee, 100_000 - sum);
        let change: Vec<_> = review.outputs.iter().filter(|o| o.change).collect();
        assert_eq!(change.len() + 1, p.unsigned_tx.output.len());
        for c in &change {
            assert!(c.sats >= 330, "dust change {}", c.sats);
            let info: Value = serde_json::from_str(&f.r.cli(&[
                &format!("-rpcwallet={watch}"),
                "getaddressinfo",
                &c.address,
            ]))
            .unwrap();
            let d = info["parent_desc"].as_str().unwrap();
            assert!(f.descs().iter().any(|x| x.change && x.descriptor == d));
            chain = number(d);
        }
        eprintln!(
            "LEFT {left}: fee {} change {:?} {:?}",
            review.fee,
            change.iter().map(|c| c.sats).collect::<Vec<_>>(),
            review.lines
        );
        if change.is_empty() {
            without += 1
        } else {
            with += 1
        }
        let hex = whole(&f, "s", &psbt, true).unwrap();
        let v: Value =
            serde_json::from_str(&f.r.cli(&["testmempoolaccept", &json!([hex]).to_string()]))
                .unwrap();
        assert_eq!(v[0]["allowed"], json!(true), "{left} {v}");
        assert!(review.fee >= 2 * v[0]["vsize"].as_u64().unwrap());
        hold = Some((hex, change.first().map(|c| c.sats)));
    }
    assert!(with > 0 && without > 0, "{with} {without}");
    let (hex, change) = hold.unwrap();
    f.r.cli(&["sendrawtransaction", &hex]);
    f.mine(1);
    f.read();
    let view = f.view(&SendModel::new());
    let from: Vec<_> = view
        .from
        .iter()
        .map(|x| {
            (
                x.label.contains(&format!("change chain {chain};")),
                x.confirmed,
            )
        })
        .collect();
    assert_eq!(from, [(true, change.unwrap())]);
    let from = view.from[0]
        .label
        .split(" [card")
        .next()
        .unwrap()
        .to_owned();
    eprintln!("CHANGE of {name}: {from}, chain {chain}");
    eprintln!(
        "BALANCE {:?}",
        f.b.balance(&f.s.m, &f.s.node, Duration::ZERO).sums
    );
    // The change is spent again.
    let (mut again, _) = f.send_as(&from, 0, None);
    let psbt = f.save(&mut again, &format!("{name}-again"));
    assert_eq!(f.refused(&whole(&f, "s", &psbt, false).unwrap()), None);
    chain
}

/// A key alone: no leaf, no merkle root, and the signature is the key path's.
#[test]
#[ignore = "needs Bitcoin Core"]
fn regtest_tr_own_key_alone() {
    let mut f = Fx::new("own-key-alone", "tr(@0)", 1, Delta::None).unwrap();
    f.fund("0.00100000");
    f.fund("0.00200000");
    f.mine(5);
    f.signer_for(&[0], "s", 2);
    f.read();
    let mut send = SendModel::new();
    let i = f
        .view(&send)
        .from
        .iter()
        .position(|x| x.label.starts_with(ALL))
        .unwrap();
    assert!(send.choose_from(&f.b, &f.s.m, &f.s.node, i));
    send.edit_pay_to(&f.r.cli(&["-rpcwallet=funder", "getnewaddress"]));
    send.edit_amount("0.00250000");
    send.edit_fee("2");
    f.build(&mut send);
    let v = f.view(&send);
    let review = v.review.clone().unwrap_or_else(|| panic!("{:?}", v.result));
    let psbt = f.save(&mut send, "own-key-alone");
    for i in &unb64(&psbt).inputs {
        assert!(i.tap_scripts.is_empty() && i.tap_merkle_root.is_none());
        assert!(i.tap_internal_key.is_some());
    }
    let hex = whole(&f, "s", &psbt, true).unwrap();
    let v: Value =
        serde_json::from_str(&f.r.cli(&["testmempoolaccept", &json!([hex]).to_string()])).unwrap();
    assert_eq!(v[0]["allowed"], json!(true), "{v}");
    let vsize = v[0]["vsize"].as_u64().unwrap();
    assert!(review.fee >= 2 * vsize, "{} {vsize}", review.fee);
}
