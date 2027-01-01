//! The transaction Send asks for, built here from the coins of [`State`] (SPEC_no_trace 4.5):
//! `walletcreatefundedpsbt` without a wallet in Bitcoin Core.

use std::collections::BTreeMap;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use miniscript::bitcoin::consensus::encode::deserialize_hex;
use miniscript::bitcoin::{
    Amount, OutPoint, Psbt, ScriptBuf, Sequence, Transaction, TxIn, TxOut, Txid, Witness,
    absolute::LockTime, transaction::Version,
};
use miniscript::miniscript::decode::Terminal;
use miniscript::{DefiniteDescriptorKey, Descriptor, Miniscript, Segwitv0};
use refugium_node::core::{CallResult, Core, Failure, Map, Method, Value};
use serde_json::json;
use serde_json::value::RawValue;

use super::core::{answer, named, refused, script_of, stop_failure};
use super::read::{ReadStop, TxOut as Unspent, parse};
use super::{Coin, Place, State};
use crate::balance::amount::sats;
use crate::send::amounts::{amount_string, parse_fee};
use crate::send::rate::estimate_fee;

/// The most this program pays in fees, Core's default.
const MOST_FEE: u64 = 10_000_000;
/// The largest transaction nodes pass on.
const MOST_WEIGHT: u64 = 400_000;
/// An input without its witness.
const BARE_INPUT: u64 = 164;
/// A replaceable input without a lock.
const REPLACEABLE: u32 = 0xFFFF_FFFD;

fn no(message: impl Into<String>) -> Failure {
    refused(-4, message)
}

fn poor() -> Failure {
    no("Insufficient funds")
}

/// One input: the coin, its script and descriptor, and its weight in the signed transaction.
struct Input<'a> {
    at: OutPoint,
    coin: &'a Coin,
    script: &'a ScriptBuf,
    sequence: Sequence,
    weight: u64,
}

/// Most witness bytes of a satisfaction and of a dissatisfaction (`None`: there is none), the
/// script itself not counted: Core's own rule (`CalcWitnessSize`, `src/script/miniscript.h`).
fn sizes(ms: &Miniscript<DefiniteDescriptorKey, Segwitv0>) -> (Option<u64>, Option<u64>) {
    const SIG: u64 = 1 + 72;
    const KEY: u64 = 1 + 33;
    let add = |a: Option<u64>, b: Option<u64>| Some(a? + b?);
    let or = |a: Option<u64>, b: Option<u64>| a.max(b);
    match &ms.node {
        Terminal::False => (None, Some(0)),
        Terminal::True | Terminal::Older(_) | Terminal::After(_) => (Some(0), None),
        Terminal::PkK(_) => (Some(SIG), Some(1)),
        Terminal::PkH(_) | Terminal::RawPkH(_) => (Some(SIG + KEY), Some(1 + KEY)),
        Terminal::Sha256(_)
        | Terminal::Hash256(_)
        | Terminal::Ripemd160(_)
        | Terminal::Hash160(_) => (Some(33), None),
        Terminal::Alt(x) | Terminal::Swap(x) | Terminal::Check(x) | Terminal::ZeroNotEqual(x) => {
            sizes(x)
        }
        Terminal::DupIf(x) => (add(Some(2), sizes(x).0), Some(1)),
        Terminal::Verify(x) => (sizes(x).0, None),
        Terminal::NonZero(x) => (sizes(x).0, Some(1)),
        Terminal::AndV(x, y) => (add(sizes(x).0, sizes(y).0), None),
        Terminal::AndB(x, y) => {
            let (x, y) = (sizes(x), sizes(y));
            (add(x.0, y.0), add(x.1, y.1))
        }
        Terminal::AndOr(x, y, z) => {
            let (x, y, z) = (sizes(x), sizes(y), sizes(z));
            (or(add(x.0, y.0), add(x.1, z.0)), add(x.1, z.1))
        }
        Terminal::OrB(x, y) => {
            let (x, y) = (sizes(x), sizes(y));
            (or(add(x.1, y.0), add(x.0, y.1)), add(x.1, y.1))
        }
        Terminal::OrC(x, y) => {
            let (x, y) = (sizes(x), sizes(y));
            (or(x.0, add(x.1, y.0)), None)
        }
        Terminal::OrD(x, y) => {
            let (x, y) = (sizes(x), sizes(y));
            (or(x.0, add(x.1, y.0)), add(x.1, y.1))
        }
        Terminal::OrI(x, y) => {
            let (x, y) = (sizes(x), sizes(y));
            (
                or(add(x.0, Some(2)), add(y.0, Some(1))),
                or(add(x.1, Some(2)), add(y.1, Some(1))),
            )
        }
        Terminal::Multi(t) | Terminal::SortedMulti(t) => {
            let k = t.k() as u64;
            (Some(k * SIG + 1), Some(k + 1))
        }
        Terminal::Thresh(t) => {
            let mut sats = vec![Some(0)];
            for sub in t.iter() {
                let (s, d) = sizes(sub);
                let mut next = vec![add(sats[0], d)];
                for j in 1..sats.len() {
                    next.push(or(add(sats[j], d), add(sats[j - 1], s)));
                }
                next.push(add(sats[sats.len() - 1], s));
                sats = next;
            }
            (sats[t.k()], sats[0])
        }
        _ => (None, None),
    }
}

/// The weight of an input of `desc` when it is signed, its largest satisfaction; `None` for a
/// form other than `wsh`.
pub(crate) fn input_weight(desc: &Descriptor<DefiniteDescriptorKey>) -> Option<u64> {
    let Descriptor::Wsh(wsh) = desc else {
        return None;
    };
    let ms = wsh.as_inner();
    let script = ms.script_size() as u64;
    let length = if script < 253 { 1 } else { 3 };
    Some(BARE_INPUT + 1 + length + script + sizes(ms).0?)
}

/// One call on the node; its failure names the call.
fn ask(core: &mut dyn Core, method: Method, params: Vec<Value>) -> Result<Box<RawValue>, Failure> {
    core.call(None, method, params)
        .map_err(|f| named(method, f))
}

fn unreadable(method: Method) -> Failure {
    stop_failure(ReadStop::Unreadable(method))
}

/// The descriptor of an address of ours.
fn place_desc(state: &State, (chain, index): Place) -> Option<Descriptor<DefiniteDescriptorKey>> {
    state.chains.get(chain)?.parsed.derive_at_index(index).ok()
}

/// The inputs `p` names, each a coin that can be spent now, by our state and by the node's.
fn inputs<'a>(
    core: &mut dyn Core,
    state: &'a State,
    p: &Map<String, Value>,
) -> Result<Vec<Input<'a>>, Failure> {
    let mut all = Vec::new();
    for i in p
        .get("inputs")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        let txid = i.get("txid").and_then(Value::as_str).unwrap_or_default();
        let vout = i.get("vout").and_then(Value::as_u64).unwrap_or(u64::MAX);
        let name = format!("{txid}:{vout}");
        let gone = || no(refugium_words::variants::local_coin_unavailable(&name));
        let differs = || no(refugium_words::variants::local_coin_disagreement(&name));
        let at = (
            txid.parse::<Txid>().map_err(|_| gone())?,
            u32::try_from(vout).map_err(|_| gone())?,
        );
        let (_, coin, depth) = state.open().find(|(o, ..)| **o == at).ok_or_else(gone)?;
        if depth == 0 || State::immature(coin, depth) {
            return Err(gone());
        }
        let script = (state.chains.get(coin.chain))
            .and_then(|c| c.scripts.get(coin.index as usize))
            .ok_or_else(gone)?;
        let method = Method::GetTxOut;
        let raw = ask(core, method, vec![json!(txid), json!(vout), json!(true)])?;
        let out: Option<Unspent> = parse(method, &raw).map_err(stop_failure)?;
        if !out.ok_or_else(gone)?.is(coin.sats, Some(script)) {
            return Err(differs());
        }
        let given = i.get("weight").and_then(Value::as_u64);
        let weight = given
            .or_else(|| input_weight(&place_desc(state, (coin.chain, coin.index))?))
            .ok_or_else(|| no(refugium_words::variants::LOCAL_UNKNOWN_COIN_SIZE))?;
        let sequence = i.get("sequence").and_then(Value::as_u64);
        let sequence = sequence.map_or(Ok(REPLACEABLE), u32::try_from);
        let at = OutPoint::new(at.0, at.1);
        // Its amount would count twice.
        if all.iter().any(|i: &Input<'_>| i.at == at) {
            return Err(gone());
        }
        all.push(Input {
            at,
            coin,
            script,
            sequence: Sequence(sequence.map_err(|_| gone())?),
            weight,
        });
    }
    Ok(all)
}

fn output(sats: u64, script: &ScriptBuf) -> TxOut {
    TxOut {
        value: Amount::from_sat(sats),
        script_pubkey: script.clone(),
    }
}

fn dust(script: &ScriptBuf) -> u64 {
    script.minimal_non_dust().to_sat()
}

/// `walletcreatefundedpsbt` with the named parameters `p`, over exactly the inputs it names.
pub(crate) fn fund(
    core: &mut dyn Core,
    state: &State,
    p: &Map<String, Value>,
    change_first: &mut dyn FnMut() -> bool,
) -> CallResult {
    let used = inputs(core, state, p)?;
    let sum = (used.iter())
        .try_fold(0u64, |s, i| s.checked_add(i.coin.sats))
        .ok_or_else(poor)?;
    // The one output, and what the options say.
    if (p.get("outputs").and_then(Value::as_array)).is_some_and(|o| o.len() > 1) {
        return Err(no(refugium_words::variants::LOCAL_ONE_RECIPIENT));
    }
    let paid = (p.get("outputs").and_then(Value::as_array))
        .and_then(|o| o.first()?.as_object()?.iter().next())
        // not words: Preserve the Bitcoin Core funding error returned by the local RPC adapter.
        .ok_or_else(|| no("Transaction must have at least one recipient"))?;
    let to = script_of(paid.0)?;
    // not words: Preserve the Bitcoin Core funding error returned by the local RPC adapter.
    let amount = (paid.1.as_str().and_then(sats)).ok_or_else(|| no("Invalid amount"))?;
    let option = |name: &str| p.get("options").and_then(|o| o.get(name));
    let change = (option("changeAddress").and_then(Value::as_str))
        .map(script_of)
        .transpose()?;
    let subtract = option("subtractFeeFromOutputs").is_some();
    let rate = option("fee_rate")
        .and_then(Value::as_str)
        .and_then(parse_fee);
    let lock = p.get("locktime").and_then(Value::as_u64).unwrap_or(0);
    // not words: Preserve the Bitcoin Core funding error returned by the local RPC adapter.
    let lock = u32::try_from(lock).map_err(|_| no("Invalid parameter, locktime out of range"))?;
    let build = |output: Vec<TxOut>| Transaction {
        version: Version::TWO,
        lock_time: LockTime::from_consensus(lock),
        input: (used.iter())
            .map(|i| TxIn {
                previous_output: i.at,
                script_sig: ScriptBuf::new(),
                sequence: i.sequence,
                witness: Witness::new(),
            })
            .collect(),
        output,
    };
    let weight = |tx: &Transaction| {
        let signed: u64 = used
            .iter()
            .map(|i| i.weight.saturating_sub(BARE_INPUT))
            .sum();
        tx.weight().to_wu() + 2 + signed
    };
    let too_much = || no(refugium_words::variants::LOCAL_MAXIMUM_FEE);
    let fee_of = |tx: &Transaction| {
        rate.and_then(|r| estimate_fee(r, weight(tx).div_ceil(4)))
            .ok_or_else(too_much)
    };
    // The outputs and the fee.
    if amount < dust(&to) {
        // not words: Preserve the Bitcoin Core funding error returned by the local RPC adapter.
        return Err(no("Transaction amount too small"));
    }
    let one = build(vec![output(amount, &to)]);
    let (tx, fee, place) = if subtract {
        if amount != sum {
            return Err(poor());
        }
        let fee = fee_of(&one)?;
        let left = (amount.checked_sub(fee)).filter(|left| *left >= dust(&to));
        // not words: Preserve the Bitcoin Core funding error returned by the local RPC adapter.
        let small = || no("The transaction amount is too small to pay the fee");
        (build(vec![output(left.ok_or_else(small)?, &to)]), fee, None)
    } else {
        let rest = sum.checked_sub(amount).ok_or_else(poor)?;
        let with_change = match &change {
            Some(to_us) => {
                let fee = fee_of(&build(vec![output(amount, &to), output(0, to_us)]))?;
                let back = rest.checked_sub(fee).filter(|b| *b >= dust(to_us));
                back.map(|back| (to_us, back, fee))
            }
            None => return Err(no(refugium_words::variants::LOCAL_NO_CHANGE_ADDRESS)),
        };
        match with_change {
            Some((to_us, back, fee)) => {
                let mut outputs = vec![output(amount, &to), output(back, to_us)];
                let first = change_first();
                if first {
                    outputs.reverse();
                }
                (build(outputs), fee, Some(usize::from(!first)))
            }
            None if rest < fee_of(&one)? => return Err(poor()),
            None => (one, rest, None),
        }
    };
    if fee > MOST_FEE {
        return Err(too_much());
    }
    if weight(&tx) > MOST_WEIGHT {
        // not words: Preserve the Bitcoin Core funding error returned by the local RPC adapter.
        return Err(no("Transaction too large"));
    }
    let psbt = filled(core, state, &used, &tx)?;
    let place = place.map_or(-1, |p| p as i64);
    answer(format!(
        "{{\"psbt\":{},\"fee\":{},\"changepos\":{place}}}",
        json!(STANDARD.encode(psbt.serialize())),
        amount_string(fee),
    ))
}

/// The PSBT of `tx`, with the coins and keys of each input and of each output that is ours.
fn filled(
    core: &mut dyn Core,
    state: &State,
    used: &[Input<'_>],
    tx: &Transaction,
) -> Result<Psbt, Failure> {
    let incomplete = || no(refugium_words::variants::LOCAL_INCOMPLETE_PSBT);
    let empty = Psbt::from_unsigned_tx(tx.clone()).map_err(|_| incomplete())?;
    // Each chain that is used, with its lowest and highest index.
    let mut ranges: BTreeMap<usize, (u32, u32)> = BTreeMap::new();
    let outputs = (tx.output.iter()).filter_map(|o| state.by_script.get(&o.script_pubkey).copied());
    for (chain, index) in (used.iter().map(|i| (i.coin.chain, i.coin.index))).chain(outputs) {
        let range = ranges.entry(chain).or_insert((index, index));
        *range = (range.0.min(index), range.1.max(index));
    }
    let descs: Vec<Value> = (ranges.iter())
        .filter_map(|(chain, (a, b))| {
            let text = &state.chains.get(*chain)?.text;
            Some(json!({"desc": text, "range": [a, b]}))
        })
        .collect();
    let method = Method::UtxoUpdatePsbt;
    let params = vec![
        json!(STANDARD.encode(empty.serialize())),
        Value::Array(descs),
    ];
    let raw = ask(core, method, params)?;
    let text: String = parse(method, &raw).map_err(stop_failure)?;
    let bytes = STANDARD.decode(text).map_err(|_| unreadable(method))?;
    let mut psbt = Psbt::deserialize(&bytes).map_err(|_| unreadable(method))?;
    if psbt.unsigned_tx != *tx || psbt.inputs.iter().any(|i| i.witness_utxo.is_none()) {
        return Err(incomplete());
    }
    for (i, filled) in used.iter().zip(&mut psbt.inputs) {
        if i.script.is_p2tr() {
            continue;
        }
        let method = Method::GetBlockHash;
        let raw = ask(core, method, vec![json!(i.coin.height)])?;
        let block: String = parse(method, &raw).map_err(stop_failure)?;
        let method = Method::GetRawTransaction;
        let params = vec![json!(i.at.txid.to_string()), json!(0), json!(block)];
        let raw = ask(core, method, params)?;
        let hex: String = parse(method, &raw).map_err(stop_failure)?;
        let mut before: Transaction = deserialize_hex(&hex).map_err(|_| unreadable(method))?;
        let coin = output(i.coin.sats, i.script);
        let same = before.compute_txid() == i.at.txid
            && before.output.get(i.at.vout as usize) == Some(&coin);
        if !same {
            return Err(no(refugium_words::variants::local_outpoint_disagreement(
                i.at.txid, i.at.vout,
            )));
        }
        // As Bitcoin Core writes it: without the earlier transaction's own signatures.
        for i in &mut before.input {
            i.witness.clear();
        }
        filled.non_witness_utxo = Some(before);
    }
    Ok(psbt)
}
