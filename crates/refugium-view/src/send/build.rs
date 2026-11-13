//! A Build (UI §12.3 "Build"; §4.2.1 jobs table): a job whose calls are, in
//! this order, stopping at the first refusal or error: `getblockchaininfo`
//! (the tip; checks 5 to 7, row R14), `validateaddress` on Pay to's text,
//! only when it returns `isvalid` true `getaddressinfo` on wallet N, the
//! change address's calls (as a Receive read's after its tip read, at
//! Build's tip), `listunspent` with `minconf` 1, `walletcreatefundedpsbt`
//! and `decodepsbt`, each through "Replies after Connect" ([`JobRun`]). It
//! runs on a thread the caller gives `mr_codec::par::STACK_BYTES` of stack
//! (the change step calls `api::address`, §4.1.1); the model takes the
//! result back ([`super::SendModel::finish_build`]).

use std::collections::HashMap;

use base64::Engine;
use mr_codec::api::{AddressRequest, ScriptedIo, TipRequest, WatchDescriptor};
use refugium_node::core::{Core, Method};
use refugium_node::job::{JobEnd, JobRun};
use refugium_node::node::{Clock, Node, NodeValues, Ticket, Tip};
use serde_json::value::RawValue;
use serde_json::{Map, Value, json};

use super::amounts::{amount_string, fee_string};
use crate::balance::receive::LAST_INDEX;
use crate::balance::{AddressApi, sats};
use crate::mr_panel::Shown;
use crate::restore::WatchStamp;
use crate::restore::check::{Inputs, mr_network};

/// A Build, started: the lock it holds and every value it uses, taken
/// when "Build PSBT" was pressed.
#[derive(Debug)]
pub struct BuildCall {
    pub(crate) ticket: Ticket,
    pub(crate) wallet: String,
    /// The From member's descriptors (its receive and change chains).
    pub(crate) from: Vec<String>,
    /// The change descriptor right after member (0, 0)'s receive descriptor
    /// of the From member's shape (PMD-7b: `None` without that receive
    /// descriptor).
    pub(crate) change: Option<WatchDescriptor>,
    pub(crate) has_r: bool,
    /// The From member's shape k, when it is not shape 0 (mr's default).
    pub(crate) shape: Option<usize>,
    pub(crate) inputs: Inputs,
    /// Pay to's text, spaces and line breaks removed at both ends (PMD-7s).
    pub(crate) pay_to: String,
    /// Amount in satoshis; `None` with "Send everything".
    pub(crate) amount: Option<u64>,
    /// Fee rate in thousandths of a sat/vB.
    pub(crate) fee: u64,
    pub(crate) stamp: WatchStamp,
    /// Balance's read count when "Build PSBT" was pressed.
    pub(crate) read: u64,
}

impl BuildCall {
    /// The values the job uses ("Which values a job uses").
    pub fn values(&self) -> &NodeValues {
        self.ticket.values()
    }

    /// A Build that never ran (its thread could not start): the lock is
    /// given back; the model forgets that it was building
    /// ([`super::SendModel::abandon_build`]).
    pub fn abandon(self, node: &mut Node) {
        node.abandon(self.ticket);
    }
}

/// One output of the PSBT, as Review shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReviewOutput {
    /// Its address.
    pub address: String,
    /// Its amount, in satoshis.
    pub sats: u64,
    /// Whether it is the change (at `changepos`).
    pub change: bool,
}

/// What a Build that ended with a PSBT built.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Built {
    pub(crate) psbt: Vec<u8>,
    pub(crate) outputs: Vec<ReviewOutput>,
    pub(crate) fee: u64,
    pub(crate) inputs: usize,
    pub(crate) inputs_sum: u64,
    /// The outputs it spends, as (txid, vout): every one Build gave
    /// `walletcreatefundedpsbt` (with `add_inputs` false Core spends each).
    pub(crate) spent: Vec<(String, u64)>,
}

/// How a Build ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Outcome {
    /// `decodepsbt` returned: the PSBT and its Review.
    Built(Built),
    /// `validateaddress` returned `isvalid` false.
    PayToInvalid,
    /// From's outputs in Build's `listunspent` sum to less than Amount.
    SumShort(u64),
    /// PMD-7b: no member (0, 0) receive descriptor of the From member's
    /// shape (or no change descriptor after it).
    NoMember,
    /// Every change index 0 to 999 has received a payment.
    NoUnused,
    /// mr's change address differs from Core's, or code 0 with no value.
    Disagree { index: u32, shown: Shown },
    /// `api::address` refused (code 1 or 2).
    Refused { shown: Shown },
    /// A reply ended it: the reply is in the job's end.
    Ended,
    /// A result the Build cannot use (as the Balance read's).
    Unreadable(Method),
}

/// A Build, ended, for [`super::SendModel::finish_build`].
#[derive(Debug)]
pub struct BuildDone {
    pub(crate) ticket: Ticket,
    pub(crate) end: JobEnd,
    pub(crate) outcome: Outcome,
    /// `getaddressinfo`'s `ismine`, when the Build got that far.
    pub(crate) ismine: Option<bool>,
    pub(crate) stamp: WatchStamp,
    /// [`BuildCall`]'s `read`.
    pub(crate) read: u64,
}

enum Stop {
    Outcome(Outcome),
    Reply,
}

fn unreadable(m: Method) -> Stop {
    Stop::Outcome(Outcome::Unreadable(m))
}

type Obj = HashMap<String, Box<RawValue>>;

fn object(raw: &RawValue) -> Option<Obj> {
    serde_json::from_str(raw.get()).ok()
}

fn val(o: &Obj, k: &str) -> Option<Value> {
    serde_json::from_str(o.get(k)?.get()).ok()
}

fn text(o: &Obj, k: &str) -> Option<String> {
    val(o, k)?.as_str().map(str::to_owned)
}

fn list(o: &Obj, k: &str) -> Option<Vec<Obj>> {
    serde_json::from_str(o.get(k)?.get()).ok()
}

/// Receive's item 3 for the change: the card, keys and seat checks of
/// §12.1, `epoch` 0, `slot` 0, the From member's `shape` k (`None` for
/// shape 0), `index` `i`, `change` true and Build's tip; every other field
/// at its default.
fn change_request(
    inputs: &Inputs,
    shape: Option<usize>,
    index: u32,
    tip: Tip,
) -> Option<AddressRequest> {
    Some(AddressRequest {
        card: inputs.card.clone(),
        epoch: 0,
        slot: 0,
        shape,
        index,
        keys: inputs.keys(),
        seat_checks: inputs.seat_checks(),
        tip: TipRequest {
            height: u32::try_from(tip.blocks).ok()?,
            time: u32::try_from(tip.mediantime).ok()?,
            accept_tip: false,
        },
        change: true,
        ..AddressRequest::default()
    })
}

/// The change address: Receive's steps 1 to 4 on the change descriptor.
fn change_address(
    call: &BuildCall,
    job: &mut JobRun<'_>,
    tip: Tip,
    api: &dyn AddressApi,
) -> Result<String, Stop> {
    let Some(c) = call.change.as_ref().filter(|_| call.has_r) else {
        return Err(Stop::Outcome(Outcome::NoMember));
    };
    let mut found = None;
    for i in 0..=LAST_INDEX {
        let raw = job
            .call(
                None,
                Method::DeriveAddresses,
                vec![json!(c.descriptor), json!([i, i])],
            )
            .map_err(|_| Stop::Reply)?;
        let address = serde_json::from_str::<Value>(raw.get())
            .ok()
            .and_then(|v| v.get(0).and_then(Value::as_str).map(str::to_owned))
            .ok_or(unreadable(Method::DeriveAddresses))?;
        let raw = job
            .call(
                Some(&call.wallet),
                Method::GetReceivedByAddress,
                vec![json!(address), json!(0)],
            )
            .map_err(|_| Stop::Reply)?;
        let received = sats(raw.get()).ok_or(unreadable(Method::GetReceivedByAddress))?;
        if received == 0 {
            found = Some((i, address));
            break;
        }
    }
    let (index, core_address) = found.ok_or(Stop::Outcome(Outcome::NoUnused))?;
    let req = change_request(&call.inputs, call.shape, index, tip)
        .ok_or(unreadable(Method::GetBlockchainInfo))?;
    let mut io = ScriptedIo::new("");
    let o = api.address(req, mr_network(call.ticket.network()), &mut io);
    let shown = Shown::of(&o, &io);
    let code = o.code();
    let value = o.result.ok().and_then(|(_, a)| a);
    match (code, value) {
        (0, Some(a)) if a == core_address => Ok(a),
        (0, _) => Err(Stop::Outcome(Outcome::Disagree { index, shown })),
        _ => Err(Stop::Outcome(Outcome::Refused { shown })),
    }
}

/// One `listunspent` entry, as the inputs need it.
struct Unspent {
    txid: String,
    vout: u64,
    sats: u64,
    confirmations: u64,
    parents: Vec<String>,
}

fn unspent(raw: &RawValue) -> Option<Vec<Unspent>> {
    let entries: Vec<Obj> = serde_json::from_str(raw.get()).ok()?;
    entries
        .iter()
        .map(|e| {
            Some(Unspent {
                txid: text(e, "txid")?,
                vout: val(e, "vout")?.as_u64()?,
                sats: sats(e.get("amount")?.get())?,
                confirmations: val(e, "confirmations")?.as_u64()?,
                parents: match e.get("parent_descs") {
                    Some(p) => serde_json::from_str::<Vec<String>>(p.get()).ok()?,
                    None => Vec::new(),
                },
            })
        })
        .collect()
}

/// `decodepsbt`'s outputs (address and amount) and its inputs' count and sum.
fn decoded(raw: &RawValue, changepos: i64) -> Option<(Vec<ReviewOutput>, usize, u64)> {
    let top = object(raw)?;
    let tx = object(top.get("tx")?)?;
    let vout = list(&tx, "vout")?;
    let outputs = vout
        .iter()
        .enumerate()
        .map(|(n, o)| {
            let spk = object(o.get("scriptPubKey")?)?;
            Some(ReviewOutput {
                address: text(&spk, "address")?,
                sats: sats(o.get("value")?.get())?,
                change: i64::try_from(n).ok()? == changepos,
            })
        })
        .collect::<Option<Vec<_>>>()?;
    let inputs = list(&top, "inputs")?;
    let mut sum: u64 = 0;
    for i in &inputs {
        let utxo = object(i.get("witness_utxo")?)?;
        sum = sum.checked_add(sats(utxo.get("amount")?.get())?)?;
    }
    Some((outputs, inputs.len(), sum))
}

fn calls(
    call: &BuildCall,
    job: &mut JobRun<'_>,
    api: &dyn AddressApi,
    ismine: &mut Option<bool>,
) -> Result<Outcome, Stop> {
    let n = Some(call.wallet.as_str());
    job.call(None, Method::GetBlockchainInfo, vec![])
        .map_err(|_| Stop::Reply)?;
    let tip = job.tip().ok_or(unreadable(Method::GetBlockchainInfo))?;

    let raw = job
        .call(None, Method::ValidateAddress, vec![json!(call.pay_to)])
        .map_err(|_| Stop::Reply)?;
    let valid = object(&raw)
        .and_then(|o| val(&o, "isvalid"))
        .and_then(|v| v.as_bool())
        .ok_or(unreadable(Method::ValidateAddress))?;
    if !valid {
        return Ok(Outcome::PayToInvalid);
    }
    let raw = job
        .call(n, Method::GetAddressInfo, vec![json!(call.pay_to)])
        .map_err(|_| Stop::Reply)?;
    *ismine = Some(
        object(&raw)
            .and_then(|o| val(&o, "ismine"))
            .and_then(|v| v.as_bool())
            .ok_or(unreadable(Method::GetAddressInfo))?,
    );

    let change = change_address(call, job, tip, api)?;

    let raw = job
        .call(n, Method::ListUnspent, vec![json!(1)])
        .map_err(|_| Stop::Reply)?;
    let outs = unspent(&raw).ok_or(unreadable(Method::ListUnspent))?;
    let mine: Vec<&Unspent> = outs
        .iter()
        .filter(|o| o.confirmations >= 1 && o.parents.iter().any(|p| call.from.contains(p)))
        .collect();
    let sum = mine
        .iter()
        .try_fold(0u64, |s, o| s.checked_add(o.sats))
        .ok_or(unreadable(Method::ListUnspent))?;
    if let Some(a) = call.amount
        && sum < a
    {
        return Ok(Outcome::SumShort(sum));
    }

    let mut options = Map::new();
    options.insert("add_inputs".into(), json!(false));
    options.insert("changeAddress".into(), json!(change));
    options.insert("fee_rate".into(), json!(fee_string(call.fee)));
    options.insert("replaceable".into(), json!(true));
    if call.amount.is_none() {
        options.insert("subtractFeeFromOutputs".into(), json!([0]));
    }
    let mut params = Map::new();
    params.insert(
        "inputs".into(),
        Value::Array(
            mine.iter()
                .map(|o| json!({ "txid": o.txid, "vout": o.vout }))
                .collect(),
        ),
    );
    let amount = call.amount.unwrap_or(sum);
    params.insert(
        "outputs".into(),
        json!([{ call.pay_to.as_str(): amount_string(amount) }]),
    );
    params.insert("locktime".into(), json!(0));
    params.insert("options".into(), Value::Object(options));
    params.insert("bip32derivs".into(), json!(true));
    let raw = job
        .call_named(n, Method::WalletCreateFundedPsbt, params)
        .map_err(|_| Stop::Reply)?;
    let funded = object(&raw).ok_or(unreadable(Method::WalletCreateFundedPsbt))?;
    let b64 = text(&funded, "psbt").ok_or(unreadable(Method::WalletCreateFundedPsbt))?;
    let fee = funded
        .get("fee")
        .and_then(|f| sats(f.get()))
        .ok_or(unreadable(Method::WalletCreateFundedPsbt))?;
    let changepos = val(&funded, "changepos")
        .and_then(|v| v.as_i64())
        .ok_or(unreadable(Method::WalletCreateFundedPsbt))?;
    let psbt = base64::engine::general_purpose::STANDARD
        .decode(b64.as_bytes())
        .map_err(|_| unreadable(Method::WalletCreateFundedPsbt))?;

    let raw = job
        .call(None, Method::DecodePsbt, vec![json!(b64)])
        .map_err(|_| Stop::Reply)?;
    let (outputs, inputs, inputs_sum) =
        decoded(&raw, changepos).ok_or(unreadable(Method::DecodePsbt))?;
    Ok(Outcome::Built(Built {
        psbt,
        outputs,
        fee,
        inputs,
        inputs_sum,
        spent: mine.iter().map(|o| (o.txid.clone(), o.vout)).collect(),
    }))
}

/// Run a Build (on a `STACK_BYTES` thread): each Core call through "Replies
/// after Connect", the change step's `api::address` with
/// `ScriptedIo::new("")` (§4.1.1 "The `Io`").
pub fn run_build(
    call: BuildCall,
    core: &mut dyn Core,
    clock: &dyn Clock,
    api: &dyn AddressApi,
) -> BuildDone {
    let mut ismine = None;
    let (outcome, end) = {
        let mut job = JobRun::new(&call.ticket, core, clock);
        let outcome = match calls(&call, &mut job, api, &mut ismine) {
            Ok(o) | Err(Stop::Outcome(o)) => o,
            Err(Stop::Reply) => Outcome::Ended,
        };
        (outcome, job.end())
    };
    BuildDone {
        stamp: call.stamp,
        read: call.read,
        ticket: call.ticket,
        end,
        outcome,
        ismine,
    }
}
