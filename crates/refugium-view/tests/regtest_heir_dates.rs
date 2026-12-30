//! A hundred random Refugiums of one to three heirs, blocks and dates mixed, each with a coin on a
//! regtest chain whose median time stands a second before, on and a second after every date: Bitcoin
//! Core says which heir can spend, and the wallet's screens must say the same.
//!
//! Needs Bitcoin Core 31.1, so `#[ignore]`d like the other regtest rows.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::print_stderr)]

mod heir_dates;
mod regtest_support;
mod watch_support;

use bitcoin::absolute::LockTime;
use bitcoin::consensus::encode::serialize_hex;
use bitcoin::opcodes::all as op;
use bitcoin::script::Builder;
use bitcoin::secp256k1::{Secp256k1, SecretKey};
use bitcoin::transaction::Version;
use bitcoin::{
    Address, Amount, Network, OutPoint, PrivateKey, PublicKey, ScriptBuf, Sequence, Transaction,
    TxIn, TxOut, Txid, Witness,
};
use heir_dates::{At, DAY, Heir, Rng, said, wrong};
use refugium_view::dashboard::grid::Tag;
use regtest_support::Regtest;

const CASES: usize = 100;
const COIN: Amount = Amount::from_sat(100_000);
const DAYS: u64 = 8;

/// Test key `i`, worth nothing anywhere but on this test's own chain.
fn key(i: usize) -> PrivateKey {
    let mut b = [7u8; 32];
    b[24..].copy_from_slice(&(i as u64 + 1).to_be_bytes());
    PrivateKey::new(SecretKey::from_slice(&b).unwrap(), Network::Regtest)
}

fn public(i: usize) -> PublicKey {
    key(i).public_key(&Secp256k1::new())
}

/// `or_i(pk(owner),or_i(heir 1,…))`, an heir as `and_v(v:pk(K),<locks>)`.
fn script(owner: usize, heirs: &[Heir]) -> ScriptBuf {
    let mut b = Builder::new()
        .push_opcode(op::OP_IF)
        .push_key(&public(owner))
        .push_opcode(op::OP_CHECKSIG)
        .push_opcode(op::OP_ELSE);
    for (i, h) in heirs.iter().enumerate() {
        let last = i + 1 == heirs.len();
        if !last {
            b = b.push_opcode(op::OP_IF);
        }
        b = b
            .push_key(&public(owner + 1 + i))
            .push_opcode(op::OP_CHECKSIGVERIFY);
        if let Some(t) = h.height.or(h.date) {
            b = b
                .push_int(i64::try_from(t).unwrap())
                .push_opcode(op::OP_CLTV);
            if h.wait.is_some() {
                b = b.push_opcode(op::OP_VERIFY);
            }
        }
        if let Some(n) = h.wait {
            b = b
                .push_int(i64::try_from(n).unwrap())
                .push_opcode(op::OP_CSV);
        }
        if !last {
            b = b.push_opcode(op::OP_ELSE);
        }
    }
    for _ in 0..heirs.len() {
        b = b.push_opcode(op::OP_ENDIF);
    }
    b.into_script()
}

fn json(text: &str) -> serde_json::Value {
    serde_json::from_str(text).unwrap()
}

/// The chain's height and median time.
fn tip(r: &Regtest) -> (u64, u64) {
    let v = json(&r.cli(&["getblockchaininfo"]));
    (
        v["blocks"].as_u64().unwrap(),
        v["mediantime"].as_u64().unwrap(),
    )
}

/// Move the median time to `t` exactly: six blocks of that time.
fn median(r: &Regtest, t: u64) {
    r.cli(&["setmocktime", &t.to_string()]);
    r.mine(6);
    assert_eq!(tip(r).1, t);
}

/// The transaction with which heir `i` alone spends `coin`, with that path's own locks.
fn spend(r: &Regtest, coin: OutPoint, script: &ScriptBuf, heir: &Heir, signer: usize) -> String {
    let lock = heir.height.or(heir.date).unwrap_or(0);
    let tx = Transaction {
        version: Version::TWO,
        lock_time: LockTime::from_consensus(u32::try_from(lock).unwrap()),
        input: vec![TxIn {
            previous_output: coin,
            script_sig: ScriptBuf::new(),
            sequence: heir.wait.map_or(Sequence::ENABLE_LOCKTIME_NO_RBF, |n| {
                Sequence::from_consensus(u32::try_from(n).unwrap())
            }),
            witness: Witness::new(),
        }],
        output: vec![TxOut {
            value: Amount::from_sat(90_000),
            script_pubkey: ScriptBuf::new_p2wsh(&script.wscript_hash()),
        }],
    };
    let prev = serde_json::json!([{
        "txid": coin.txid.to_string(),
        "vout": coin.vout,
        "scriptPubKey": ScriptBuf::new_p2wsh(&script.wscript_hash()).to_hex_string(),
        "witnessScript": script.to_hex_string(),
        "amount": COIN.to_btc(),
    }]);
    let signed = json(&r.cli(&[
        "signrawtransactionwithkey",
        &serialize_hex(&tx),
        &serde_json::json!([key(signer).to_wif()]).to_string(),
        &prev.to_string(),
    ]));
    assert_eq!(signed["complete"], true, "{heir:?}: {signed}");
    signed["hex"].as_str().unwrap().to_owned()
}

struct Case {
    heirs: Vec<Heir>,
    mined: u64,
    spends: Vec<String>,
}

#[test]
#[ignore = "needs RW_BITCOIN_BIN"]
fn regtest_heirs_can_spend_when_the_screens_say() {
    let Some(r) = Regtest::start("heir-dates") else {
        return;
    };
    let mut rng = Rng(0xC0DE_1226);
    let first_day = tip(&r).1 / DAY + 2;
    r.cli(&["setmocktime", &(first_day * DAY).to_string()]);
    let miner = Address::p2wpkh(
        &bitcoin::CompressedPublicKey(public(0).inner),
        Network::Regtest,
    );
    r.cli(&["generatetoaddress", "4", &miner.to_string()]);
    let paid = tip(&r).0 - 3;
    r.mine(101);
    let start = tip(&r).0;
    // Each round of the chain below is six blocks.
    let rounds = 3 * DAYS;
    let mut cases = vec![];
    for group in 0..4u64 {
        let mut made = vec![];
        for i in 0..CASES / 4 {
            let mut heirs: Vec<Heir> = vec![];
            for _ in 0..rng.pick(1, 4) {
                let last = heirs.iter().rev().find_map(|h| h.date);
                let date = Some(match last {
                    Some(d) if rng.below(3) == 0 => d,
                    _ => (first_day + rng.pick(0, DAYS + 2)) * DAY,
                });
                let height = Some(start + rng.below(6 * (rounds + 6)));
                let wait = Some(rng.pick(1, 6 * (rounds + 6)));
                let (height, date, wait) = match rng.below(5) {
                    0 => (height, None, None),
                    1 => (None, date, None),
                    2 => (None, None, wait),
                    3 => (height, None, wait),
                    _ => (None, date, wait),
                };
                heirs.push(Heir { height, date, wait });
            }
            let owner = 1 + 4 * (usize::try_from(group).unwrap() * CASES / 4 + i);
            made.push((owner, script(owner, &heirs), heirs));
        }
        // One coinbase of the miner pays every coin of the group.
        let hash = r.cli(&["getblockhash", &(paid + group).to_string()]);
        let coinbase = json(&r.cli(&["getblock", &hash, "2"]))["tx"][0].clone();
        let value = Amount::from_btc(coinbase["vout"][0]["value"].as_f64().unwrap()).unwrap();
        let from: Txid = coinbase["txid"].as_str().unwrap().parse().unwrap();
        let tx = Transaction {
            version: Version::TWO,
            lock_time: LockTime::ZERO,
            input: vec![TxIn {
                previous_output: OutPoint::new(from, 0),
                script_sig: ScriptBuf::new(),
                sequence: Sequence::MAX,
                witness: Witness::new(),
            }],
            output: made
                .iter()
                .map(|(_, s, _)| TxOut {
                    value: COIN,
                    script_pubkey: ScriptBuf::new_p2wsh(&s.wscript_hash()),
                })
                .chain([TxOut {
                    value: value - COIN * made.len() as u64 - Amount::from_sat(50_000),
                    script_pubkey: miner.script_pubkey(),
                }])
                .collect(),
        };
        let signed = json(&r.cli(&[
            "signrawtransactionwithkey",
            &serialize_hex(&tx),
            &serde_json::json!([key(0).to_wif()]).to_string(),
        ]));
        let sent: Txid = r
            .cli(&["sendrawtransaction", signed["hex"].as_str().unwrap()])
            .parse()
            .unwrap();
        r.mine(1);
        let mined = tip(&r).0;
        for (i, (owner, s, heirs)) in made.into_iter().enumerate() {
            let coin = OutPoint::new(sent, u32::try_from(i).unwrap());
            let spends = heirs
                .iter()
                .enumerate()
                .map(|(j, h)| spend(&r, coin, &s, h, owner + 1 + j))
                .collect();
            cases.push(Case {
                heirs,
                mined,
                spends,
            });
        }
        r.mine(u32::try_from(rng.pick(1, 12)).unwrap());
    }
    assert_eq!(cases.len(), CASES);
    let (mut bad, mut asked, mut yes, mut one_block) = (vec![], 0, 0, 0);
    for d in 1..=DAYS {
        for second in [-1i64, 0, 1] {
            let t = i64::try_from((first_day + d) * DAY).unwrap() + second;
            median(&r, u64::try_from(t).unwrap());
            let (blocks, mediantime) = tip(&r);
            for (n, c) in cases.iter().enumerate() {
                let at = At {
                    blocks,
                    mediantime,
                    confirmations: blocks + 1 - c.mined,
                };
                // The block a wait ends in can hold the spend, so Core takes it one block before.
                let next = At {
                    confirmations: at.confirmations + 1,
                    ..at
                };
                let mut core = false;
                for (h, tx) in c.heirs.iter().zip(&c.spends) {
                    let arg = serde_json::json!([tx]).to_string();
                    let v = json(&r.cli(&["testmempoolaccept", &arg]));
                    let ok = v[0]["allowed"].as_bool().unwrap();
                    asked += 1;
                    yes += u32::from(ok);
                    core |= ok;
                    if ok != (h.left(next) == 0) {
                        bad.push(format!("case {n}, Core {ok}: {h:?} {at:?} {}", v[0]));
                    }
                }
                let open = c.heirs.iter().any(|h| h.left(at) == 0);
                let s = said(&c.heirs, at);
                if s.tag == Some(Tag::OpenToHeir) && !core {
                    bad.push(format!("case {n}: open on the screen, not in Core"));
                }
                one_block += u32::from(core && !open);
                for w in wrong(&c.heirs, at, open, &s) {
                    bad.push(format!("case {n}: {w}\n  {:?}\n  {at:?}", c.heirs));
                }
            }
        }
    }
    eprintln!("Core asked {asked} times, yes {yes}; a block early {one_block}");
    assert!(yes > 500 && asked - yes > 500);
    assert!(
        bad.is_empty(),
        "{} wrong:\n{}",
        bad.len(),
        bad.iter().take(12).cloned().collect::<Vec<_>>().join("\n")
    );
    r.stop();
}
