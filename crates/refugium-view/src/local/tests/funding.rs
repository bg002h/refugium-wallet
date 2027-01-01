//! 4.5: the transaction.

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use miniscript::bitcoin::{Amount, Sequence};

use super::super::core::{LocalCore, refused};
use super::super::fund::input_weight;
use super::answers::no_wallet;
use super::*;

/// The six forms of the measured table, with the locks they had there.
fn forms() -> [String; 6] {
    let k = key;
    let two_of_three = format!("thresh(2,pk({}),s:pk({}),s:pk({}))", k(0), k(1), k(2));
    let three_of_five = format!(
        "thresh(3,pk({}),s:pk({}),s:pk({}),s:pk({}),s:pk({}))",
        k(0),
        k(1),
        k(2),
        k(3),
        k(4)
    );
    let hash = "01".repeat(32);
    [
        format!("wsh(or_d(pk({}),and_v(v:pkh({}),older(10))))", k(0), k(1)),
        format!(
            "wsh(or_d({two_of_three},and_v(v:pkh({}),after(100))))",
            k(3)
        ),
        format!(
            "wsh(or_d({three_of_five},or_i(and_v(v:pkh({}),older(10)),and_v(v:pkh({}),after(100)))))",
            k(5),
            k(6)
        ),
        format!(
            "wsh(or_i(and_v(v:multi(2,{},{}),after(100)),multi(2,{},{},{})))",
            k(0),
            k(1),
            k(2),
            k(3),
            k(4)
        ),
        format!(
            "wsh(andor(multi(2,{},{}),sha256({hash}),and_v(v:pkh({}),older(100))))",
            k(0),
            k(1),
            k(2)
        ),
        format!("wsh(thresh(2,pk({}),s:pk({}),sln:older(10)))", k(0), k(1)),
    ]
}

const FOREIGN: &str = "tb1qw508d6qejxtdg4y5r3zarvary0c5xw7kxpjzsx";

/// A Refugium of `texts` with coins of `amounts` on its first chain, at index 0, 1, …
struct Funds {
    texts: Vec<String>,
    node: Node,
    wallet: LocalWallet,
    coins: Vec<Txid>,
}

impl Funds {
    fn new(texts: &[String], amounts: &[u64]) -> Self {
        let node = Node::new(200, vec![]);
        let mut coins = Vec::new();
        for (i, sats) in (0u32..).zip(amounts) {
            let to = script(&texts[0], i);
            let (id, event) = real_receive(&node, 100 + u64::from(i), i, *sats, &to);
            coins.push(id);
            node.change(|n| n.events.push(event));
        }
        let wallet = ready(texts, 1, &node);
        Self {
            texts: texts.to_vec(),
            node,
            wallet,
            coins,
        }
    }

    fn own(&self, chain: usize, index: u32) -> String {
        address_of(&self.texts[chain], index).unwrap()
    }

    /// As `send/build.rs` asks: every coin, `amount` to `to`, 100 sat/vB.
    fn params(&self, to: &str, amount: u64, change: Option<&str>) -> Map<String, Value> {
        let inputs: Vec<Value> = (self.coins.iter())
            .map(|t| json!({"txid": t.to_string(), "vout": 0}))
            .collect();
        let mut options = json!({"add_inputs": false, "fee_rate": "100.000", "replaceable": true});
        match change {
            Some(change) => options["changeAddress"] = json!(change),
            None => options["subtractFeeFromOutputs"] = json!([0]),
        }
        let p = json!({
            "inputs": inputs,
            "outputs": [{to: crate::send::amounts::amount_string(amount)}],
            "locktime": 0,
            "options": options,
            "bip32derivs": true,
        });
        p.as_object().unwrap().clone()
    }

    fn ask(&self, p: Map<String, Value>, first: fn() -> bool) -> Result<Built, Failure> {
        let core = LocalCore::new(Box::new(self.node.clone()), self.wallet.clone());
        let mut core = core.change_first(first);
        let raw = core.call_named(Some(NAME), Method::WalletCreateFundedPsbt, p)?;
        let v: Value = serde_json::from_str(raw.get()).unwrap();
        let bytes = STANDARD.decode(v["psbt"].as_str().unwrap()).unwrap();
        let fee = raw.get().split("\"fee\":").nth(1).unwrap();
        let fee = fee.split(',').next().unwrap();
        Ok(Built {
            psbt: Psbt::deserialize(&bytes).unwrap(),
            fee: crate::balance::amount::sats(fee).unwrap(),
            place: v["changepos"].as_i64().unwrap(),
        })
    }

    fn sum(&self) -> u64 {
        let state = self.wallet.state().unwrap();
        state.coins.values().map(|c| c.sats).sum()
    }

    /// The last `utxoupdatepsbt`'s chains, each with its range.
    fn ranges(&self) -> Vec<(String, u64, u64)> {
        let all = self.node.sc.events();
        let asked = all.iter().rev().find_map(|e| match e {
            Event::Call { method, params, .. } if *method == Method::UtxoUpdatePsbt => {
                params[1].as_array().cloned()
            }
            _ => None,
        });
        (asked.unwrap().iter())
            .map(|d| {
                let end = |i: usize| d["range"][i].as_u64().unwrap();
                (d["desc"].as_str().unwrap().to_owned(), end(0), end(1))
            })
            .collect()
    }
}

#[derive(Debug, PartialEq, Eq)]
struct Built {
    psbt: Psbt,
    fee: u64,
    place: i64,
}

impl Built {
    fn outputs(&self) -> Vec<(u64, ScriptBuf)> {
        (self.psbt.unsigned_tx.output.iter())
            .map(|o| (o.value.to_sat(), o.script_pubkey.clone()))
            .collect()
    }
}

fn last() -> bool {
    false
}
fn first() -> bool {
    true
}

fn to_script(address: &str) -> ScriptBuf {
    super::super::core::script_of(address).unwrap()
}

/// Core 31.0's fees at 100 sat/vB (section 9 of the spec), for 1 and 3 inputs, with change and as
/// a sweep.
#[test]
fn nt_fee_sizes() {
    let table = [
        [170, 127, 339, 296],
        [199, 156, 426, 383],
        [243, 200, 560, 517],
        [209, 166, 458, 415],
        [207, 164, 450, 407],
        [184, 141, 383, 340],
    ];
    for (form, sizes) in forms().iter().zip(table) {
        let mut seen = Vec::new();
        for amounts in [&[1_000_000][..], &[1_000_000; 3]] {
            let f = Funds::new(std::slice::from_ref(form), amounts);
            let change = f.own(0, 50);
            let p = f.params(FOREIGN, 100_000, Some(&change));
            seen.push(f.ask(p, last).unwrap().fee);
            let p = f.params(FOREIGN, f.sum(), None);
            seen.push(f.ask(p, last).unwrap().fee);
        }
        assert_eq!(seen, sizes.map(|s| s * 100), "{form}");
    }
    let taproot: Descriptor<DescriptorPublicKey> = format!("tr({})", key(0)).parse().unwrap();
    assert_eq!(input_weight(&taproot.derive_at_index(0).unwrap()), None);
}

#[test]
fn nt_fund_change() {
    let form = &forms()[..1];
    let f = Funds::new(form, &[100_000]);
    let change = f.own(0, 7);
    let (to, back) = (to_script(FOREIGN), to_script(&change));
    let fee = 17_000;
    let ask = |amount| f.ask(f.params(FOREIGN, amount, Some(&change)), last);
    let b = ask(40_000).unwrap();
    assert_eq!((b.fee, b.place), (fee, 1));
    let both = vec![(40_000, to.clone()), (100_000 - 40_000 - fee, back.clone())];
    assert_eq!(b.outputs(), both);
    let tx = &b.psbt.unsigned_tx;
    assert_eq!(tx.version.0, 2);
    assert_eq!(tx.lock_time.to_consensus_u32(), 0);
    assert_eq!(tx.input[0].sequence, Sequence(0xFFFF_FFFD));
    let input = &b.psbt.inputs[0];
    assert_eq!(
        input.witness_utxo.as_ref().unwrap().value,
        Amount::from_sat(100_000)
    );
    let before = input.non_witness_utxo.as_ref().unwrap();
    assert_eq!(before.compute_txid(), f.coins[0]);
    assert!(before.input.iter().all(|i| i.witness.is_empty()));
    // The change of exactly dust stays, one less goes to the fee.
    let dust = 330;
    let b = ask(100_000 - fee - dust).unwrap();
    assert_eq!((b.outputs().len(), b.fee), (2, fee));
    assert_eq!(b.outputs()[1], (dust, back));
    let b = ask(100_000 - fee - dust + 1).unwrap();
    assert_eq!((b.outputs().len(), b.fee, b.place), (1, fee + dust - 1, -1));
    // Down to the fee of the transaction with one output, and not below.
    let b = ask(100_000 - 12_700).unwrap();
    assert_eq!((b.outputs(), b.fee), (vec![(87_300, to)], 12_700));
    let poor = refused(-4, "Insufficient funds");
    assert_eq!(ask(100_000 - 12_699), Err(poor.clone()));
    assert_eq!(ask(100_001), Err(poor));
}

#[test]
fn nt_fund_sweep() {
    let f = Funds::new(&forms()[..1], &[50_000, 60_000]);
    let mut p = f.params(FOREIGN, 110_000, None);
    p["locktime"] = json!(1_260_000);
    p["inputs"][0]["sequence"] = json!(1_000);
    let b = f.ask(p.clone(), first).unwrap();
    let vsize = 211;
    assert_eq!((b.fee, b.place), (vsize * 100, -1));
    assert_eq!(b.outputs(), [(110_000 - vsize * 100, to_script(FOREIGN))]);
    let tx = &b.psbt.unsigned_tx;
    assert_eq!(tx.lock_time.to_consensus_u32(), 1_260_000);
    let inputs: Vec<_> = (tx.input.iter())
        .map(|i| (i.previous_output.txid, i.sequence.0))
        .collect();
    assert_eq!(inputs, [(f.coins[0], 1_000), (f.coins[1], 0xFFFF_FFFD)]);
    // A given weight counts in place of our own: 4 more weight units each, 2 vB together.
    for i in 0..2 {
        p["inputs"][i]["weight"] = json!(own_weight(&f) + 4);
    }
    assert_eq!(f.ask(p, first).unwrap().fee, (vsize + 2) * 100);
}

fn own_weight(f: &Funds) -> u64 {
    let d: Descriptor<DescriptorPublicKey> = f.texts[0].parse().unwrap();
    input_weight(&d.derive_at_index(0).unwrap()).unwrap()
}

/// An output of ours is filled in too, whatever its chain and index.
#[test]
fn nt_fund_own_output() {
    let texts = [forms()[0].clone(), chain_text(9)];
    let f = Funds::new(&texts, &[50_000, 60_000]);
    let ask = |to: &str| {
        f.ask(f.params(to, 110_000, None), last).unwrap();
        f.ranges()
    };
    let (a, b) = (texts[0].clone(), texts[1].clone());
    assert_eq!(ask(FOREIGN), [(a.clone(), 0, 1)]);
    assert_eq!(ask(&f.own(0, 40)), [(a.clone(), 0, 40)]);
    assert_eq!(ask(&f.own(1, 5)), [(a, 0, 1), (b, 5, 5)]);
}

#[test]
fn nt_fund_change_place() {
    let f = Funds::new(&forms()[..1], &[100_000]);
    let change = f.own(0, 7);
    for (toss, place) in [(first as fn() -> bool, 0), (last, 1)] {
        let b = f
            .ask(f.params(FOREIGN, 40_000, Some(&change)), toss)
            .unwrap();
        assert_eq!(b.place, place);
        let at = usize::try_from(place).unwrap();
        assert_eq!(b.outputs()[at].1, to_script(&change));
    }
}

#[test]
fn nt_fund_refusals() {
    let f = Funds::new(&forms()[..1], &[100_000, 50_000]);
    let change = f.own(0, 7);
    let with = |edit: &dyn Fn(&mut Map<String, Value>)| {
        let mut p = f.params(FOREIGN, 40_000, Some(&change));
        edit(&mut p);
        f.ask(p, last).unwrap_err()
    };
    let name = format!("{}:0", f.coins[0]);
    let gone = |name: &str| refused(-4, format!("The coin {name} cannot be spent now"));
    let other = txid(99).to_string();
    let r = with(&|p| p["inputs"][0]["txid"] = json!(other));
    assert_eq!(r, gone(&format!("{other}:0")));
    let r = with(&|p| p["inputs"][0]["vout"] = json!(1));
    assert_eq!(r, gone(&format!("{}:1", f.coins[0])));
    let r = with(&|p| {
        let first = p["inputs"][0].clone();
        p["inputs"].as_array_mut().unwrap().push(first);
    });
    assert_eq!(r, gone(&name));
    let two = json!([{FOREIGN: "0.0001"}, {FOREIGN: "0.0002"}]);
    let r = with(&|p| p["outputs"] = two.clone());
    assert_eq!(r, refused(-4, "This version pays one recipient"));
    // The node no longer has it, or has another one there.
    f.node.sc.reply(Method::GetTxOut, Value::Null);
    assert_eq!(with(&|_| {}), gone(&name));
    let out = "{\"value\":0.00100001,\"scriptPubKey\":{\"hex\":\"00\"},\"coinbase\":false}";
    f.node.sc.reply_text(Method::GetTxOut, out);
    let differs = "Bitcoin Core and Refugium Wallet do not agree on the coin ";
    assert_eq!(with(&|_| {}), refused(-4, format!("{differs}{name}")));
    // Amounts and fees.
    let pay = |sats: &str| {
        let p = json!([{FOREIGN: sats}]);
        with(&move |m| m["outputs"] = p.clone())
    };
    let small = refused(-4, "Transaction amount too small");
    assert_eq!(pay("0.00000293"), small);
    assert_eq!(pay("0.00150000"), refused(-4, "Insufficient funds"));
    let sweep = |sats: u64, rate: &str| {
        let mut p = f.params(FOREIGN, sats, None);
        p["options"]["fee_rate"] = json!(rate);
        f.ask(p, last).map(|b| b.fee)
    };
    let poor = Err(refused(-4, "Insufficient funds"));
    assert_eq!(sweep(149_999, "100.000"), poor);
    let little = "The transaction amount is too small to pay the fee";
    assert_eq!(sweep(150_000, "710.000"), Err(refused(-4, little)));
    assert_eq!(sweep(150_000, "709.000"), Ok(211 * 709));
    let most = "The fee is above the most this program pays, 10,000,000 sats";
    assert_eq!(sweep(150_000, "x"), Err(refused(-4, most)));
    let r = with(&|p| p["inputs"][0]["weight"] = json!(500_000));
    assert_eq!(r, refused(-4, "Insufficient funds"));
    let bad = "Invalid Bitcoin address";
    let r = with(&|p| p["outputs"] = json!([{"x": "0.00040000"}]));
    assert_eq!(r, refused(-5, bad));
    let r = with(&|p| p["options"]["changeAddress"] = json!("x"));
    assert_eq!(r, refused(-5, bad));
    let r = with(&|p| {
        p["options"]
            .as_object_mut()
            .unwrap()
            .remove("changeAddress");
    });
    let none = "This payment has no address for the change";
    assert_eq!(r, refused(-4, none));
    // Rich enough for each limit.
    let rich = Funds::new(&forms()[..1], &[2_100_000_000]);
    let mut p = rich.params(FOREIGN, 2_100_000_000, None);
    p["inputs"][0]["weight"] = json!(400_000);
    p["options"]["fee_rate"] = json!("1.000");
    let r = rich.ask(p.clone(), last).unwrap_err();
    assert_eq!(r, refused(-4, "Transaction too large"));
    p["inputs"][0]["weight"] = json!(390_000);
    p["options"]["fee_rate"] = json!("1000.000");
    assert_eq!(rich.ask(p, last).unwrap_err(), refused(-4, most));
    // A form without a size, unless its weight is given.
    let tr = Funds::new(&[format!("tr({})", key(0))], &[100_000]);
    let mut p = tr.params(FOREIGN, 100_000, None);
    let form = refused(-4, "This version cannot size this kind of coin");
    assert_eq!(tr.ask(p.clone(), last).unwrap_err(), form);
    p["inputs"][0]["weight"] = json!(230);
    let b = tr.ask(p, last).unwrap();
    assert_eq!(b.fee, 9_900);
    assert!(b.psbt.inputs[0].non_witness_utxo.is_none());
}

/// A block's reward can be spent with 101 confirmations, a payment in the mempool cannot.
#[test]
fn nt_fund_only_ripe_coins() {
    let f = Funds::new(&forms()[..1], &[100_000]);
    let p = f.params(FOREIGN, 100_000, None);
    let gone = format!("The coin {}:0 cannot be spent now", f.coins[0]);
    f.node.change(|n| {
        for e in &mut n.events {
            if let FakeEvent::Receive { coinbase, .. } = e {
                *coinbase = true;
            }
        }
        n.tip = 199;
    });
    let f = Funds {
        wallet: ready(&f.texts, 1, &f.node),
        ..f
    };
    assert_eq!(f.ask(p.clone(), last), Err(refused(-4, gone.clone())));
    f.node.change(|n| n.tip = 200);
    assert!(f.ask(p.clone(), last).is_ok());
    f.node.change(|n| {
        if let FakeEvent::Receive { height, .. } = &mut n.events[0] {
            *height = None;
        }
        *n = n.clone().fork(100, 0xab);
    });
    let f = Funds {
        wallet: ready(&f.texts, 1, &f.node),
        ..f
    };
    assert_eq!(f.ask(p, last), Err(refused(-4, gone)));
}

#[test]
fn nt_fund_wrong_previous() {
    let f = Funds::new(&forms()[..1], &[100_000]);
    let p = f.params(FOREIGN, 100_000, None);
    let id = f.coins[0].to_string();
    let right = f.node.raw.lock().unwrap()[&id].clone();
    let put = |hex: String| f.node.raw.lock().unwrap().insert(id.clone(), hex);
    let spare = Node::new(1, vec![]);
    let to = script(&f.texts[0], 0);
    let made = |sats, to: &ScriptBuf| {
        let (other, _) = real_receive(&spare, 1, 9, sats, to);
        spare.raw.lock().unwrap()[&other.to_string()].clone()
    };
    let differs = refused(
        -4,
        format!("Bitcoin Core and Refugium Wallet do not agree on the coin {id}:0"),
    );
    // Another transaction id; and with it another amount or script.
    for hex in [
        made(100_000, &to),
        made(99_999, &to),
        made(100_000, &ScriptBuf::new()),
    ] {
        put(hex);
        assert_eq!(f.ask(p.clone(), last), Err(differs.clone()));
    }
    put("00".into());
    let text = "getrawtransaction gave an answer Refugium Wallet cannot read";
    assert_eq!(f.ask(p.clone(), last), Err(refused(-1, text)));
    f.node.raw.lock().unwrap().insert(id.clone(), right);
    assert!(f.ask(p.clone(), last).is_ok());
    // `utxoupdatepsbt` leaves a coin out, or gives back another transaction.
    let half = refused(-4, "utxoupdatepsbt gave an incomplete PSBT");
    let less: fn(&mut Psbt) = |p| p.inputs[0].witness_utxo = None;
    let other: fn(&mut Psbt) = |p| p.unsigned_tx.output[0].value = Amount::from_sat(1);
    for spoil in [less, other] {
        *f.node.spoil.lock().unwrap() = Some(spoil);
        assert_eq!(f.ask(p.clone(), last), Err(half.clone()));
    }
}

/// The calls of a Build, in order, none of them on a wallet.
#[test]
fn nt_fund_calls() {
    let f = Funds::new(&forms()[..1], &[100_000, 50_000]);
    let core = LocalCore::new(Box::new(f.node.clone()), f.wallet.clone());
    let mut core = core.change_first(last);
    core.call(Some(NAME), Method::GetBalances, vec![]).unwrap();
    let before = f.node.sc.calls().len();
    let p = f.params(FOREIGN, 150_000, None);
    let r = core.call_named(Some(NAME), Method::WalletCreateFundedPsbt, p);
    assert!(r.is_ok());
    let one = [Method::GetBlockHash, Method::GetRawTransaction];
    let mut all = vec![Method::GetTxOut, Method::GetTxOut, Method::UtxoUpdatePsbt];
    all.extend(one.iter().chain(&one));
    assert_eq!(f.node.sc.calls()[before..], all);
    assert!(no_wallet(&f.node));
}
