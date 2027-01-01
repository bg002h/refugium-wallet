//! Tests of the window: a Bitcoin Core for a whole Build. The chain itself is
//! `refugium_node::fake::FakeChain`; here are payments made by real transactions, and the calls
//! about a transaction that a Build makes.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, OnceLock};

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use miniscript::bitcoin::absolute::LockTime;
use miniscript::bitcoin::consensus::encode::serialize_hex;
use miniscript::bitcoin::transaction::Version;
use miniscript::bitcoin::{
    Address, Amount, Network, OutPoint, Psbt, ScriptBuf, Transaction, TxIn, TxOut, Txid,
};
use refugium_node::cookie::Cookie;
use refugium_node::core::{CallResult, Core, Failure, Map, Method, Value};
use refugium_node::fake::{FakeEvent, ScriptedCore};
use serde_json::json;

use super::core::{answer, refused};
use crate::balance::amount::sats;
use crate::send::amounts::amount_string;

/// The transactions of [`paid`], by txid.
fn known() -> MutexGuard<'static, HashMap<String, Transaction>> {
    static KNOWN: OnceLock<Mutex<HashMap<String, Transaction>>> = OnceLock::new();
    let map = KNOWN.get_or_init(Mutex::default);
    map.lock().unwrap_or_else(|e| e.into_inner())
}

/// `amount` to `text` at `index`, by output 0 of a real transaction, in block `height` or in the
/// mempool. Another `n` makes it another transaction.
pub fn paid(n: u32, amount: &str, text: &str, index: u32, height: Option<u64>) -> FakeEvent {
    let script = super::script_of_index(text, index).unwrap();
    let from: Txid = format!("{:064x}", 7).parse().unwrap();
    let tx = Transaction {
        version: Version::TWO,
        lock_time: LockTime::from_consensus(n),
        input: vec![TxIn {
            previous_output: OutPoint::new(from, n),
            ..TxIn::default()
        }],
        output: vec![TxOut {
            value: Amount::from_sat(sats(amount).unwrap()),
            script_pubkey: ScriptBuf::from_hex(&script).unwrap(),
        }],
    };
    let txid = tx.compute_txid().to_string();
    known().insert(txid.clone(), tx);
    FakeEvent::Receive {
        height,
        txid,
        vout: 0,
        amount: amount.to_owned(),
        script,
        coinbase: false,
    }
}

/// The transaction of a payment made by [`paid`].
pub fn txid(payment: &FakeEvent) -> String {
    match payment {
        FakeEvent::Receive { txid, .. } | FakeEvent::Spend { txid, .. } => txid.clone(),
    }
}

/// Transaction `by` spends `payment`, in block `height` or in the mempool.
pub fn spent(by: u64, payment: &FakeEvent, height: Option<u64>) -> FakeEvent {
    let FakeEvent::Receive {
        txid, vout, script, ..
    } = payment
    else {
        panic!("not a payment");
    };
    FakeEvent::Spend {
        height,
        txid: format!("{by:064x}"),
        prevout: (txid.clone(), *vout),
        script: script.clone(),
    }
}

/// A PSBT's outputs, as `(address, sats)` in their order; its inputs as `(txid, vout, sequence)`.
pub type PsbtParts = (Vec<(String, u64)>, Vec<(String, u32, u32)>);

/// What is in the PSBT `bytes`.
pub fn psbt_parts(bytes: &[u8]) -> PsbtParts {
    let tx = Psbt::deserialize(bytes).unwrap().unsigned_tx;
    let outputs = tx
        .output
        .iter()
        .map(|o| (signet(&o.script_pubkey), o.value.to_sat()));
    let inputs = tx.input.iter().map(|i| {
        let at = i.previous_output;
        (at.txid.to_string(), at.vout, i.sequence.0)
    });
    (outputs.collect(), inputs.collect())
}

fn signet(script: &ScriptBuf) -> String {
    Address::from_script(script, Network::Signet)
        .unwrap()
        .to_string()
}

fn psbt_of(params: &[Value]) -> Psbt {
    let text = params[0].as_str().unwrap();
    Psbt::deserialize(&STANDARD.decode(text).unwrap()).unwrap()
}

/// `utxoupdatepsbt`: each input's output, from [`paid`]'s transactions.
fn update(params: &[Value]) -> String {
    let mut psbt = psbt_of(params);
    let known = known();
    for (i, input) in psbt.unsigned_tx.input.iter().enumerate() {
        let at = input.previous_output;
        let tx = known.get(&at.txid.to_string());
        psbt.inputs[i].witness_utxo = tx.map(|tx| tx.output[at.vout as usize].clone());
    }
    json!(STANDARD.encode(psbt.serialize())).to_string()
}

/// `decodepsbt`: what a Build reads of it.
fn decode(params: &[Value]) -> String {
    let psbt = psbt_of(params);
    let tx = &psbt.unsigned_tx;
    let vin: Vec<Value> = (tx.input.iter().map(|i| i.previous_output))
        .map(|at| json!({ "txid": at.txid.to_string(), "vout": at.vout }))
        .collect();
    let vout: Vec<String> = (tx.output.iter().enumerate())
        .map(|(n, o)| {
            let value = amount_string(o.value.to_sat());
            let address = signet(&o.script_pubkey);
            format!(
                "{{\"value\":{value},\"n\":{n},\"scriptPubKey\":{{\"address\":\"{address}\"}}}}"
            )
        })
        .collect();
    let amounts: Vec<u64> = (psbt.inputs.iter())
        .map(|i| i.witness_utxo.as_ref().unwrap().value.to_sat())
        .collect();
    let paid: u64 = tx.output.iter().map(|o| o.value.to_sat()).sum();
    let inputs: Vec<String> = (amounts.iter())
        .map(|a| format!("{{\"witness_utxo\":{{\"amount\":{}}}}}", amount_string(*a)))
        .collect();
    format!(
        "{{\"tx\":{{\"vin\":{},\"vout\":[{}]}},\"inputs\":[{}],\"fee\":{}}}",
        Value::Array(vin),
        vout.join(","),
        inputs.join(","),
        amount_string(amounts.iter().sum::<u64>() - paid)
    )
}

/// A scripted Core that also answers `getrawtransaction`, `utxoupdatepsbt`, `decodepsbt` and
/// `validateaddress`, from the transactions of [`paid`]. These take no step of the script and are
/// not among its events.
pub struct FakeNode(pub ScriptedCore);

impl Core for FakeNode {
    fn read_cookie(&mut self) -> Result<Cookie, Failure> {
        self.0.read_cookie()
    }

    fn call(&mut self, wallet: Option<&str>, method: Method, params: Vec<Value>) -> CallResult {
        match method {
            Method::GetRawTransaction => {
                let known = known();
                let tx = known.get(params[0].as_str().unwrap());
                let tx = tx.ok_or_else(|| refused(-5, "No such transaction found in the block"))?;
                answer(json!(serialize_hex(tx)).to_string())
            }
            Method::UtxoUpdatePsbt => answer(update(&params)),
            Method::DecodePsbt => answer(decode(&params)),
            Method::ValidateAddress => {
                answer(json!({ "isvalid": true, "address": params[0] }).to_string())
            }
            _ => self.0.call(wallet, method, params),
        }
    }

    fn call_named(
        &mut self,
        wallet: Option<&str>,
        method: Method,
        params: Map<String, Value>,
    ) -> CallResult {
        self.0.call_named(wallet, method, params)
    }

    fn check_cookie(&mut self) -> Result<(), Failure> {
        self.0.check_cookie()
    }
}
