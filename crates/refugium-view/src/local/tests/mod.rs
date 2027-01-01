//! SPEC_no_trace 6.1: the reading, the answers, the transaction and the record, without a node.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::{BTreeSet, HashMap};
use std::sync::{Arc, Mutex};

use miniscript::bitcoin::consensus::encode::serialize_hex;
use miniscript::bitcoin::{OutPoint, Psbt, Transaction, TxIn, TxOut};
use refugium_node::cookie::Cookie;
use refugium_node::core::{CallResult, Core, Failure, Map, Value};
use refugium_node::fake::{Event, FakeChain, FakeEvent, ScriptedCore};
use serde_json::json;
use serde_json::value::RawValue;

use super::read::{ReadStep, catch_up, same_addresses};
use super::*;
use crate::balance::amount::sats;

mod answers;
mod funding;
mod reading;
mod records;

/// An RPC error of Bitcoin Core.
pub(crate) fn refused(code: i64, message: &str) -> Failure {
    Failure::Rpc {
        code,
        message: message.to_owned(),
    }
}

/// The name every row uses for its Refugium.
pub(crate) const NAME: &str = "watch-52f7710e";
const KEY_A: &str = "[9a6a2580/270028h/1h/0h]tpubDCCa6we38HRkaGX8Xt358NCHb2rmXZumb67Bh7JUP2nikAVaWnc6cQ4Ko2raVGuYmYTuQi7PiuvmvPPTdrsyWLydUyRuopMRyBXG3UCUZmZ";

/// Another key for each `n`, ranged.
pub(crate) fn key(n: u32) -> String {
    format!("{KEY_A}/{n}/*")
}

/// The chain of number `n`.
pub(crate) fn chain_text(n: u32) -> String {
    format!(
        "wsh(or_d(pk({}),and_v(v:pkh({}),older(1000))))",
        key(2 * n),
        key(2 * n + 1)
    )
}

pub(crate) fn watch(texts: &[String]) -> Vec<WatchDescriptor> {
    (texts.iter())
        .map(|t| WatchDescriptor {
            label: String::new(),
            descriptor: t.clone(),
            change: false,
            discovery: false,
        })
        .collect()
}

pub(crate) fn chains(numbers: std::ops::Range<u32>) -> Vec<String> {
    numbers.map(chain_text).collect()
}

/// The script of `text` at `index`.
pub(crate) fn script(text: &str, index: u32) -> ScriptBuf {
    let d: Descriptor<DescriptorPublicKey> = text.parse().unwrap();
    d.derive_at_index(index).unwrap().script_pubkey()
}

pub(crate) fn txid(n: u64) -> Txid {
    format!("{n:064x}").parse().unwrap()
}

/// `sats` paid to chain `text` at `index`, by output 0 of transaction `n`.
pub(crate) fn receive(height: Option<u64>, n: u64, sats: u64, text: &str, index: u32) -> FakeEvent {
    FakeEvent::Receive {
        height,
        txid: txid(n).to_string(),
        vout: 0,
        amount: crate::send::amounts::amount_string(sats),
        script: format!("{:x}", script(text, index)),
        coinbase: false,
    }
}

/// Transaction `by` spends output 0 of `n`, which paid chain `text` at `index`.
pub(crate) fn spend(height: Option<u64>, by: u64, n: u64, text: &str, index: u32) -> FakeEvent {
    FakeEvent::Spend {
        height,
        txid: txid(by).to_string(),
        prevout: (txid(n).to_string(), 0),
        script: format!("{:x}", script(text, index)),
    }
}

/// What a row does before the node answers a call: the call's number among those of its method,
/// from 1 on, the method and the node.
type Hook = Box<dyn FnMut(usize, Method, &Node) + Send>;

/// A change of `utxoupdatepsbt`'s answer.
type Spoil = fn(&mut Psbt);

/// A `getdescriptoractivity` call: first and last height, scripts, mempool.
type Asked = (Option<(u64, u64)>, u64, bool);

/// A node with a chain; `getblockchaininfo` follows the chain too. Clones are the same node.
#[derive(Clone)]
pub(crate) struct Node {
    pub(crate) sc: ScriptedCore,
    chain: Arc<Mutex<FakeChain>>,
    hook: Arc<Mutex<Option<Hook>>>,
    counts: Arc<Mutex<HashMap<Method, usize>>>,
    /// The transactions `getrawtransaction` knows.
    pub(crate) raw: Arc<Mutex<HashMap<String, String>>>,
    /// A change of `utxoupdatepsbt`'s answer.
    pub(crate) spoil: Arc<Mutex<Option<Spoil>>>,
}

impl Node {
    pub(crate) fn new(tip: u64, events: Vec<FakeEvent>) -> Self {
        let chain = FakeChain {
            tip,
            fork: None,
            time: 1_790_985_704,
            events,
            derive: Arc::new(|text, i| address_of(text, i).unwrap_or_default()),
        };
        let node = Self {
            sc: ScriptedCore::new(),
            chain: Arc::new(Mutex::new(chain)),
            hook: Arc::default(),
            counts: Arc::default(),
            raw: Arc::default(),
            spoil: Arc::default(),
        };
        node.change(|_| {});
        node
    }

    pub(crate) fn chain(&self) -> FakeChain {
        self.chain.lock().unwrap().clone()
    }

    pub(crate) fn change(&self, f: impl FnOnce(&mut FakeChain)) {
        let mut chain = self.chain.lock().unwrap();
        f(&mut chain);
        self.sc.chain(chain.clone());
    }

    pub(crate) fn before(&self, hook: impl FnMut(usize, Method, &Node) + Send + 'static) {
        self.counts.lock().unwrap().clear();
        *self.hook.lock().unwrap() = Some(Box::new(hook));
    }

    /// The `getdescriptoractivity` calls so far.
    pub(crate) fn asked(&self) -> Vec<Asked> {
        let known = self.chain();
        let height = |v: &Value| {
            let hash = v.as_str().unwrap();
            if hash == known.hash(1) {
                return 1;
            }
            u64::from_str_radix(&hash[2..], 16).unwrap()
        };
        (self.sc.events().iter())
            .filter_map(|e| match e {
                Event::Call { method, params, .. } if *method == Method::GetDescriptorActivity => {
                    let blocks = params[0].as_array().unwrap();
                    let ends = blocks.first().zip(blocks.last());
                    let ends = ends.map(|(a, b)| (height(a), height(b)));
                    let mempool = params[2].as_bool().unwrap();
                    Some((ends, params[1].as_u64().unwrap(), mempool))
                }
                _ => None,
            })
            .collect()
    }

    fn respond(&mut self, wallet: Option<&str>, method: Method, params: Vec<Value>) -> CallResult {
        let count = {
            let mut counts = self.counts.lock().unwrap();
            let count = counts.entry(method).or_default();
            *count += 1;
            *count
        };
        let hook = self.hook.lock().unwrap().take();
        if let Some(mut hook) = hook {
            hook(count, method, self);
            self.hook.lock().unwrap().get_or_insert(hook);
        }
        let text = |v: Value| RawValue::from_string(v.to_string()).map_err(|_| Failure::NoReply);
        match method {
            Method::GetBlockchainInfo => {
                let c = self.chain();
                text(json!({"blocks": c.tip, "bestblockhash": c.hash(c.tip)}))
            }
            Method::GetRawTransaction => {
                let _ = self.sc.call(wallet, method, params.clone());
                let raw = self.raw.lock().unwrap();
                match raw.get(params[0].as_str().unwrap()) {
                    Some(hex) => text(json!(hex)),
                    None => Err(refused(-5, "No such transaction found in the block")),
                }
            }
            Method::UtxoUpdatePsbt => {
                let _ = self.sc.call(wallet, method, params.clone());
                text(json!(self.update(params[0].as_str().unwrap())))
            }
            _ => self.sc.call(wallet, method, params),
        }
    }

    fn update(&self, b64: &str) -> String {
        use base64::Engine;
        let base = base64::engine::general_purpose::STANDARD;
        let mut psbt = Psbt::deserialize(&base.decode(b64).unwrap()).unwrap();
        let events = self.chain().events;
        for (i, input) in psbt.unsigned_tx.input.iter().enumerate() {
            let at = input.previous_output;
            let coin = events.iter().find_map(|e| match e {
                FakeEvent::Receive {
                    txid,
                    amount,
                    script,
                    ..
                } if *txid == at.txid.to_string() => Some(TxOut {
                    value: miniscript::bitcoin::Amount::from_sat(sats(amount).unwrap()),
                    script_pubkey: ScriptBuf::from_hex(script).unwrap(),
                }),
                _ => None,
            });
            psbt.inputs[i].witness_utxo = coin;
        }
        if let Some(spoil) = *self.spoil.lock().unwrap() {
            spoil(&mut psbt);
        }
        base.encode(psbt.serialize())
    }
}

impl Core for Node {
    fn read_cookie(&mut self) -> Result<Cookie, Failure> {
        self.sc.read_cookie()
    }
    fn call(&mut self, wallet: Option<&str>, method: Method, params: Vec<Value>) -> CallResult {
        self.respond(wallet, method, params)
    }
    fn call_named(
        &mut self,
        wallet: Option<&str>,
        method: Method,
        params: Map<String, Value>,
    ) -> CallResult {
        self.sc.call_named(wallet, method, params)
    }
    fn check_cookie(&mut self) -> Result<(), Failure> {
        self.sc.check_cookie()
    }
}

/// A block's transaction that pays `sats` to `script`, known to `node`; its event. `n` makes it
/// another one each time.
pub(crate) fn real_receive(
    node: &Node,
    height: u64,
    n: u32,
    sats: u64,
    script: &ScriptBuf,
) -> (Txid, FakeEvent) {
    let tx = Transaction {
        version: miniscript::bitcoin::transaction::Version::TWO,
        lock_time: miniscript::bitcoin::absolute::LockTime::from_consensus(n),
        input: vec![TxIn {
            previous_output: OutPoint::new(txid(7), n),
            ..TxIn::default()
        }],
        output: vec![TxOut {
            value: miniscript::bitcoin::Amount::from_sat(sats),
            script_pubkey: script.clone(),
        }],
    };
    let id = tx.compute_txid();
    let mut raw = node.raw.lock().unwrap();
    raw.insert(id.to_string(), serialize_hex(&tx));
    let event = FakeEvent::Receive {
        height: Some(height),
        txid: id.to_string(),
        vout: 0,
        amount: crate::send::amounts::amount_string(sats),
        script: format!("{script:x}"),
        coinbase: false,
    };
    (id, event)
}

/// A wallet with `texts` loaded, its reading starting at `from`.
pub(crate) fn loaded(texts: &[String], from: u64) -> LocalWallet {
    let w = LocalWallet::default();
    load(&w, texts, "one").unwrap();
    w.reset(&AtomicBool::new(false), from, false).unwrap();
    w
}

pub(crate) fn load(w: &LocalWallet, texts: &[String], inputs: &str) -> Result<(), ReadStop> {
    let go = AtomicBool::new(false);
    w.load(&go, None, NAME, &watch(texts), inputs, None)
}

pub(crate) fn read_with(
    w: &LocalWallet,
    node: &Node,
    may_restart: bool,
    cancel: &AtomicBool,
) -> (Result<(), ReadStop>, Vec<ReadStep>) {
    let mut core = node.clone();
    let mut steps = Vec::new();
    let mut ask = |m: Method, p: Vec<Value>| core.call(None, m, p);
    let end = catch_up(&mut ask, w, may_restart, cancel, &mut |s| steps.push(s));
    (end, steps)
}

/// A Restore run's reading.
pub(crate) fn read(w: &LocalWallet, node: &Node) -> Result<(), ReadStop> {
    read_with(w, node, true, &AtomicBool::new(false)).0
}

pub(crate) fn check(w: &LocalWallet, node: &Node) -> Result<bool, ReadStop> {
    let mut core = node.clone();
    same_addresses(&mut |m, p| core.call(None, m, p), w)
}

/// Loaded, checked and read up to the tip.
pub(crate) fn ready(texts: &[String], from: u64, node: &Node) -> LocalWallet {
    let w = loaded(texts, from);
    assert_eq!(check(&w, node), Ok(true));
    assert_eq!(read(&w, node), Ok(()));
    assert!(w.state().unwrap().ready());
    w
}

/// The coins as (transaction number, height, spent), for transactions made by [`txid`].
pub(crate) fn coins(w: &LocalWallet) -> BTreeSet<(u64, u64, bool)> {
    let number = |t: &Txid| u64::from_str_radix(&t.to_string()[48..], 16).unwrap();
    (w.state().unwrap().coins.iter())
        .map(|((t, _), c)| (number(t), c.height, c.spent.is_some()))
        .collect()
}

pub(crate) fn top(w: &LocalWallet) -> Option<u64> {
    w.state().unwrap().top.map(|t| t.height)
}
