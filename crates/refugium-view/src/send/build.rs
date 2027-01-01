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

use super::{schedule, timing};
use std::collections::HashMap;
use std::str::FromStr;

use base64::Engine;
use miniscript::bitcoin::{Address, Psbt, ScriptBuf};
use mr_codec::api::{AddressRequest, ScriptedIo, TipRequest, WatchDescriptor};
use refugium_node::core::{Core, Method};
use refugium_node::job::{JobEnd, JobRun};
use refugium_node::node::{Clock, Node, NodeValues, Ticket, Tip};
use serde_json::value::RawValue;
use serde_json::{Map, Value, json};

use super::amounts::{amount_string, fee_string};
use super::fallback::{Ack, FallbackKind, FallbackText, fallback_text};
use super::taproot::{Weights, weights};
use crate::balance::receive::LAST_INDEX;
use crate::balance::{AddressApi, FirstEpoch, first_epoch, sats};
use crate::dashboard::format::{Dating, when};
use crate::epoch::LEAD_DAYS;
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
    /// Every kept descriptor: the change step finds wallet (k, c)'s receive descriptor and the
    /// change descriptor right after it (PMD-7b, SP-10).
    pub(crate) descriptors: Vec<WatchDescriptor>,
    /// The From member's wallet (k, e): its shape and epoch (`None` when its label has no
    /// readable ones).
    pub(crate) at: Option<(usize, u64)>,
    /// The name of the From member's refuge, for the states' wallet name.
    pub(crate) refuge: String,
    /// The From member's label, for the fallback block's texts.
    pub(crate) label: String,
    /// The fallback block the holder has acknowledged (SP-10), if any: its kind and what it asked
    /// for. Another demand (the date has come since) is asked for again.
    pub(crate) ack: Option<(FallbackKind, Ack)>,
    pub(crate) inputs: Inputs,
    /// Pay to's text, spaces and line breaks removed at both ends (PMD-7s).
    pub(crate) pay_to: String,
    /// Amount in satoshis; `None` with "Send everything".
    pub(crate) amount: Option<u64>,
    /// Fee rate in thousandths of a sat/vB.
    pub(crate) fee: u64,
    /// The rest choice W the holder made (heir spec 3.4): only coins with W or more confirmations,
    /// each with sequence W. `None` is today's payment.
    pub(crate) rest: Option<u32>,
    pub(crate) choice: Option<schedule::Choice>,
    pub(crate) plan: schedule::Schedule,
    pub(crate) parent_times: timing::Times,
    /// The From member's waiting times for one key alone ([`super::rest::rest_waits`]).
    pub(crate) waits: Vec<u32>,
    /// Its waiting times for several keys together ([`super::rest::group_waits`]).
    pub(crate) groups: Vec<u32>,
    pub(crate) stamp: WatchStamp,
    /// Balance's read count when "Build PSBT" was pressed.
    pub(crate) read: u64,
    /// [`super::SendModel`]'s opening count when "Build PSBT" was pressed.
    pub(crate) opened: u64,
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
    /// The virtual size of the transaction signed by its cheapest path that can sign at
    /// `lock_height` (`None`: no rate can be shown).
    pub(crate) vsize: Option<u64>,
    /// The typed Fee rate, in thousandths of a sat/vB.
    pub(crate) typed: u64,
    /// Whether `decodepsbt`'s `tx.vin` is exactly the outputs given (as a set).
    pub(crate) spent_matches: bool,
    /// The sum of the outputs given, at `listunspent`'s amounts, in satoshis.
    pub(crate) selected_sum: u64,
    /// Whether the PSBT bytes `psbt` (what is kept, saved and signed) are the transaction
    /// `decodepsbt` described, input by input and output by output ([`bytes_agree`]).
    pub(crate) bytes_agree: bool,
    /// The wallet the change goes to, "<R>, <E>" (canvas Q10: the Review's change mark names it).
    pub(crate) change_name: Option<String>,
    /// The exact consensus locktime selected for this payment (height, Unix time or zero).
    pub(crate) lock_height: u32,
    /// With a `lock_height` and change: the block, with its dates, before which the heir cannot
    /// spend the change alone. `None` when the change is open to the heir too.
    pub(crate) relock: Option<String>,
    pub(crate) custom: bool,
    /// The exact relative lock encoded in every input (including its BIP68 unit bit).
    pub(crate) rest: Option<u32>,
    pub(crate) choice: Option<schedule::Choice>,
    pub(crate) plan: schedule::Schedule,
    /// [`BuildCall`]'s `waits`; empty for a sweep.
    pub(crate) waits: Vec<u32>,
    /// [`BuildCall`]'s `groups`; empty for a sweep.
    pub(crate) groups: Vec<u32>,
}

impl Built {
    /// Whether the decoded PSBT spends exactly the outputs given, all to one output at
    /// `address` that is not marked change: the move-in's check (VM-7 step 5), also made for
    /// Refresh the wait and Move forward (bug hunt 2026-11-25 wallet#3).
    pub(crate) fn sweeps_to(&self, address: &str) -> bool {
        self.sound()
            && matches!(&self.outputs[..], [o] if same_address(&o.address, address) && !o.change)
    }

    /// Whether the PSBT bytes are what `decodepsbt` described ([`bytes_agree`], bug hunt
    /// 2026-11-25 fix review r3 F1), it spends exactly the outputs given, and its values
    /// balance ([`Built::balances`]). Every other check reads `outputs`, which the bytes then
    /// hold exactly.
    fn sound(&self) -> bool {
        self.bytes_agree && self.spent_matches && self.balances()
    }

    /// Whether the values balance (bug hunt 2026-11-25 fix review r2 F1): the decoded inputs'
    /// amounts sum to the coins Build gave at `listunspent`'s amounts, and that sum equals the
    /// outputs' sum plus Core's `fee`, in exact satoshis. Otherwise the Review's fee (Core's
    /// number) would not be what the transaction pays, and a short output or change would go
    /// to fees unshown.
    pub(crate) fn balances(&self) -> bool {
        let outputs = self
            .outputs
            .iter()
            .try_fold(0u64, |s, o| s.checked_add(o.sats));
        self.inputs_sum == self.selected_sum
            && outputs.and_then(|o| self.inputs_sum.checked_sub(o)) == Some(self.fee)
    }

    /// Send's check of the decoded PSBT (bug hunt 2026-11-25 wallet#3): it spends exactly the
    /// outputs given and its values balance ([`Built::balances`], so the change output, too,
    /// holds exactly what is left after Amount and the fee); with an amount, exactly one output
    /// not marked change pays `pay` (the Pay to typed, compared by script) exactly `amount`
    /// satoshis and the change output, if any, is at the cross-checked `change` address; with
    /// "Send everything", its one output pays `pay` and none is change.
    pub(crate) fn pays(&self, pay: &str, amount: Option<u64>, change: Option<&str>) -> bool {
        if !self.sound() {
            return false;
        }
        match amount {
            None => matches!(&self.outputs[..], [o] if same_address(&o.address, pay) && !o.change),
            Some(a) => {
                let (chg, paid): (Vec<&ReviewOutput>, Vec<&ReviewOutput>) =
                    self.outputs.iter().partition(|o| o.change);
                let paid_ok =
                    matches!(&paid[..], [o] if same_address(&o.address, pay) && o.sats == a);
                let change_ok = match &chg[..] {
                    [] => true,
                    [o] => change.is_some_and(|c| same_address(&o.address, c)),
                    _ => false,
                };
                paid_ok && change_ok
            }
        }
    }
}

/// How a Build ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Outcome {
    /// No open path with a known weight.
    NoWeight(String),
    /// `decodepsbt` returned: the PSBT and its Review.
    Built(Box<Built>),
    /// Core rejected the address or it does not parse on the selected network.
    PayToInvalid,
    /// An address Core accepts whose type this version does not know.
    PayToUnknownType,
    /// From's outputs in Build's `listunspent` sum to less than Amount.
    SumShort(u64),
    /// Under a rest choice, none of From's outputs in Build's `listunspent` has rested (T-RP-06),
    /// or it holds none with 1 or more confirmations (T-RP-13): the line. Nothing was built.
    NothingRested(String),
    /// PMD-7b: no receive descriptor of wallet (k, c) (or no change descriptor after it); `name`
    /// is the wallet's name (T-RH-06).
    NoMember { name: String },
    /// Every change index 0 to 999 has received a payment (T-RH-04).
    NoUnused { name: String },
    /// mr's change address differs from Core's, or code 0 with no value (T-RH-05).
    Disagree {
        index: u32,
        shown: Shown,
        name: String,
    },
    /// `api::first_receivable_epoch` refused d(k): mr's failure line (SP-10).
    DepositRefused(String),
    /// d(k) is none and the Build has no acknowledgement of e's kind: the block to draw (SP-10).
    Fallback {
        kind: FallbackKind,
        text: FallbackText,
    },
    /// `api::address` gave any code but 0 (a refusal, usage or internal).
    Refused { shown: Shown },
    /// A reply ended it: the reply is in the job's end.
    Ended,
    /// A result the Build cannot use (as the Balance read's).
    Unreadable(Method),
    /// The decoded PSBT does not spend exactly the outputs given, or does not pay what Pay to,
    /// Amount and the cross-checked change address say ([`Built::pays`]).
    Mismatch,
}

/// A Build, ended, for [`super::SendModel::finish_build`].
#[derive(Debug)]
pub struct BuildDone {
    pub(crate) ticket: Ticket,
    pub(crate) end: JobEnd,
    pub(crate) outcome: Outcome,
    /// `getaddressinfo`'s `ismine`, when the Build got that far.
    pub(crate) ismine: Option<bool>,
    /// Whether the change step read d(k): `Some(true)` when it was none, `Some(false)` when it
    /// was an epoch (the fallback block goes), `None` when the Build never read it or d was
    /// refused.
    pub(crate) d_none: Option<bool>,
    pub(crate) stamp: WatchStamp,
    /// [`BuildCall`]'s `read`.
    pub(crate) read: u64,
    /// [`BuildCall`]'s `opened`.
    pub(crate) opened: u64,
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

/// SP-10's change request for wallet (k, c): the card, keys and seat checks of §12.1, `epoch` c,
/// `slot` 0, `shape` k (`None` for 0), `index` `i`, `change` true, Build's tip, `guards.min_lead`
/// 180 and `guards.accept_deadline` as given; every other field at its default.
fn change_request(
    inputs: &Inputs,
    (k, c): (usize, u64),
    index: u32,
    tip: Tip,
    accept_deadline: bool,
) -> Option<AddressRequest> {
    Some(AddressRequest {
        card: inputs.card.clone(),
        epoch: c,
        slot: 0,
        shape: (k > 0).then_some(k),
        guards: mr_codec::api::GuardRequest {
            min_lead: LEAD_DAYS,
            accept_deadline,
            ..mr_codec::api::GuardRequest::default()
        },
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

/// The change address of wallet (k, c): Receive's steps 1 to 4 on its change descriptor.
fn change_address(
    call: &BuildCall,
    job: &mut JobRun<'_>,
    tip: Tip,
    api: &dyn AddressApi,
    (k, c): (usize, u64),
    accept_deadline: bool,
) -> Result<String, Stop> {
    let name = crate::balance::wallet_name(&call.refuge, c);
    let Some(chg) = crate::wallet::label::change_descriptor(&call.descriptors, k, c) else {
        return Err(Stop::Outcome(Outcome::NoMember { name }));
    };
    let mut found = None;
    for i in 0..=LAST_INDEX {
        let raw = job
            .call(
                None,
                Method::DeriveAddresses,
                vec![json!(chg.descriptor), json!([i, i])],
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
    let (index, core_address) =
        found.ok_or(Stop::Outcome(Outcome::NoUnused { name: name.clone() }))?;
    let req = change_request(&call.inputs, (k, c), index, tip, accept_deadline)
        .ok_or(unreadable(Method::GetBlockchainInfo))?;
    let mut io = ScriptedIo::new("");
    let o = api.address(req, mr_network(call.ticket.network()), &mut io);
    let shown = Shown::of(&o, &io);
    let code = o.code();
    let value = o.result.ok().and_then(|(_, a)| a);
    match (code, value) {
        (0, Some(a)) if a == core_address => Ok(a),
        (0, _) => Err(Stop::Outcome(Outcome::Disagree { index, shown, name })),
        _ => Err(Stop::Outcome(Outcome::Refused { shown })),
    }
}

/// One `listunspent` entry, as the inputs need it.
pub(crate) struct Unspent {
    pub(crate) txid: String,
    pub(crate) vout: u64,
    pub(crate) sats: u64,
    pub(crate) confirmations: u64,
    pub(crate) parents: Vec<String>,
    /// The output's definite descriptor (also binds the Taproot leaf proofs).
    pub(crate) desc: Option<String>,
    /// `listunspent`'s `scriptPubKey`: the bytes check compares each input's `witness_utxo` script with it.
    pub(crate) spk: ScriptBuf,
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
                spk: ScriptBuf::from_hex(&text(e, "scriptPubKey")?).ok()?,
                confirmations: val(e, "confirmations")?.as_u64()?,
                parents: match e.get("parent_descs") {
                    Some(p) => serde_json::from_str::<Vec<String>>(p.get()).ok()?,
                    None => Vec::new(),
                },
                desc: text(e, "desc"),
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
    let amounts = decoded_amounts(raw)?;
    let sum = amounts.iter().try_fold(0u64, |s, a| s.checked_add(*a))?;
    Some((outputs, amounts.len(), sum))
}

/// `decodepsbt`'s `inputs[i].witness_utxo.amount`, in satoshis (`None` when an input has none).
fn decoded_amounts(raw: &RawValue) -> Option<Vec<u64>> {
    let top = object(raw)?;
    list(&top, "inputs")?
        .iter()
        .map(|i| sats(object(i.get("witness_utxo")?)?.get("amount")?.get()))
        .collect()
}

/// The script an address pays to (`None`: not an address). Only the script is compared, so
/// the network is not checked here: Pay to's was checked locally and by Core, the change and target
/// addresses' by the cross-check against mr.
fn script_of(address: &str) -> Option<ScriptBuf> {
    Address::from_str(address)
        .ok()
        .map(|a| a.assume_checked().script_pubkey())
}

/// `address`'s script written as an address of `network`: the Review shows this program's own text,
/// so a node that writes the same script under another network's prefix does not reach the screen.
/// `None`: not an address.
fn on_network(address: &str, network: miniscript::bitcoin::Network) -> Option<String> {
    Address::from_script(&script_of(address)?, network)
        .ok()
        .map(|a| a.to_string())
}

/// Whether `address` reads as an address whose type this version does not know: any script
/// but P2PKH, P2SH, P2WPKH, P2WSH and P2TR (so witness version 2 and up). Bitcoin Core
/// accepts those, and coins paid to them have no known spending rule yet.
fn unknown_type(address: &str) -> bool {
    script_of(address).is_some_and(|s| {
        !(s.is_p2pkh() || s.is_p2sh() || s.is_p2wpkh() || s.is_p2wsh() || s.is_p2tr())
    })
}

/// Whether two addresses pay to the same script (both readable).
fn same_address(a: &str, b: &str) -> bool {
    matches!((script_of(a), script_of(b)), (Some(x), Some(y)) if x == y)
}

/// The locks a PSBT is asked for, and then checked for: its `locktime` (0 for none) and the
/// BIP68 sequence of every input, if a waiting answer is selected.
#[derive(Clone, Copy, Debug, Default)]
struct Locks {
    height: u32,
    rest: Option<u32>,
}

impl Locks {
    /// Every input's sequence: the chosen BIP68 value, else 0xfffffffd.
    fn sequence(self) -> miniscript::bitcoin::Sequence {
        self.rest.map_or(
            miniscript::bitcoin::Sequence::ENABLE_RBF_NO_LOCKTIME,
            miniscript::bitcoin::Sequence,
        )
    }
}

/// Bug hunt 2026-11-25 fix review r3 F1: whether `psbt`, the bytes Core's
/// `walletcreatefundedpsbt` returned (kept, saved and handed to the signer), are the
/// transaction `decodepsbt` described in `raw` and `outputs`, so that no check reads only the
/// node's account of them. The bytes must parse as a PSBT whose unsigned transaction has
/// the exact requested locktime (`locks.height`, 0 for no lock) and spends `decodepsbt`'s
/// `tx.vin` in order; every input's sequence is the one asked for ([`Locks::sequence`]:
/// 0xfffffffd, replaceable, no relative lock, so no `older()` path is satisfiable; or exactly the
/// chosen BIP68 sequence with transaction version 2, since version 1 ignores relative locks).
/// Each input carries `witness_utxo` of exactly `decodepsbt`'s amount for it,
/// which is `listunspent`'s for that output among `mine`, and whose script is `listunspent`'s
/// `scriptPubKey` for that output; an input that carries `non_witness_utxo` has it be the
/// transaction it spends (its txid), whose output at the input's vout is exactly `witness_utxo`
/// (so a signer that prefers it signs for the same amount); an input's sighash type, when
/// given, is ALL, or DEFAULT only when its `witness_utxo` script is taproot; and the outputs
/// are `outputs`, in order, by script and exact satoshis.
fn bytes_agree(
    psbt: &[u8],
    raw: &RawValue,
    outputs: &[ReviewOutput],
    mine: &[&Unspent],
    locks: Locks,
    tap: Option<Weights>,
) -> bool {
    bytes_agree_at(psbt, raw, outputs, mine, locks, tap).is_some()
}

fn bytes_agree_at(
    psbt: &[u8],
    raw: &RawValue,
    outputs: &[ReviewOutput],
    mine: &[&Unspent],
    locks: Locks,
    tap: Option<Weights>,
) -> Option<()> {
    let p = Psbt::deserialize(psbt).ok()?;
    let tx = &p.unsigned_tx;
    (tx.lock_time == miniscript::bitcoin::absolute::LockTime::from_consensus(locks.height))
        .then_some(())?;
    (locks.rest.is_none() || tx.version == miniscript::bitcoin::transaction::Version::TWO)
        .then_some(())?;
    let vin = decoded_vin(raw)?;
    let amounts = decoded_amounts(raw)?;
    let n = vin.len();
    (tx.input.len() == n && p.inputs.len() == n && amounts.len() == n).then_some(())?;
    for ((txin, input), ((txid, vout), amount)) in
        tx.input.iter().zip(&p.inputs).zip(vin.iter().zip(&amounts))
    {
        let at = txin.previous_output;
        (at.txid.to_string() == *txid && u64::from(at.vout) == *vout).then_some(())?;
        let utxo = input.witness_utxo.as_ref()?;
        // Only SIGHASH_ALL (1), or SIGHASH_DEFAULT (0) on a taproot input, if any: a signature
        // under another type (NONE, SINGLE, ANYONECANPAY) would let whoever holds it change what
        // it pays. 0 exists only for taproot (BIP 341 SIGHASH_DEFAULT), so on any other input it
        // is not a type Core would sign under.
        (input.sighash_type.is_none_or(|t| match t.to_u32() {
            0 => utxo.script_pubkey.is_p2tr(),
            1 => true,
            _ => false,
        }))
        .then_some(())?;
        let coin = mine.iter().find(|o| o.txid == *txid && o.vout == *vout)?;
        (utxo.value.to_sat() == *amount && *amount == coin.sats).then_some(())?;
        (utxo.script_pubkey == coin.spk).then_some(())?;
        if let Some(t) = tap {
            t.agrees(
                input,
                coin.desc.as_deref(),
                &coin.spk,
                locks.height,
                locks.rest.unwrap_or(0),
            )
            .then_some(())?;
        }
        (txin.sequence == locks.sequence()).then_some(())?;
        if let Some(prev) = &input.non_witness_utxo {
            (prev.compute_txid() == at.txid).then_some(())?;
            (prev.output.get(usize::try_from(at.vout).ok()?) == Some(utxo)).then_some(())?;
        }
    }
    (tx.output.len() == outputs.len()).then_some(())?;
    for (out, shown) in tx.output.iter().zip(outputs) {
        let script = script_of(&shown.address)?;
        (out.value.to_sat() == shown.sats && out.script_pubkey == script).then_some(())?;
    }
    Some(())
}

/// `decodepsbt`'s `tx.vin` as (txid, vout).
fn decoded_vin(raw: &RawValue) -> Option<Vec<(String, u64)>> {
    let top = object(raw)?;
    let tx = object(top.get("tx")?)?;
    list(&tx, "vin")?
        .iter()
        .map(|i| Some((text(i, "txid")?, val(i, "vout")?.as_u64()?)))
        .collect()
}

/// SP-10 Change: d(k) read at `min_lead` 180 with Build's tip, then the change address of
/// wallet (k, c), c = max(e, d(k)). A refused d stops Build before any hand-out. With d none the
/// change goes back to (k, e) (the fallback): o(k) is read at `min_lead` 0 for e's kind, and a
/// Build whose acknowledgement is not of that kind, or not what the block asks for at this tip,
/// stops before any hand-out with the block's texts; one that has it asks for (k, e) with `accept_deadline` true. The result is the address,
/// the wallet's name and the wallet.
fn change_step(
    call: &BuildCall,
    job: &mut JobRun<'_>,
    tip: Tip,
    api: &dyn AddressApi,
    d_none: &mut Option<bool>,
) -> Result<(String, String, (usize, u64)), Stop> {
    let Some((k, e)) = call.at else {
        let name = crate::balance::wallet_name(&call.refuge, 0);
        return Err(Stop::Outcome(Outcome::NoMember { name }));
    };
    let network = mr_network(call.ticket.network());
    let card = &call.inputs.card;
    if call.plan.locked.is_some() {
        let at = (k, e);
        let name = crate::balance::wallet_name(&call.refuge, e);
        return change_address(call, job, tip, api, at, true).map(|a| (a, name, at));
    }
    match first_epoch(card, k, LEAD_DAYS, network, tip, api) {
        FirstEpoch::Epoch(d) => {
            *d_none = Some(false);
            let name = crate::balance::wallet_name(&call.refuge, e.max(d));
            let at = (k, e.max(d));
            change_address(call, job, tip, api, at, false).map(|a| (a, name, at))
        }
        FirstEpoch::Refused(line) => Err(Stop::Outcome(Outcome::DepositRefused(line))),
        FirstEpoch::None => {
            *d_none = Some(true);
            let kind = match first_epoch(card, k, 0, network, tip, api) {
                FirstEpoch::Epoch(o) if o <= e => FallbackKind::InsideLead,
                _ => FallbackKind::Open,
            };
            // A tick for a date ahead, or no demand under a floor ahead, is not the sentence asked
            // for once the date has come, though the kind is still the same.
            let text = fallback_text(
                &call.refuge,
                e,
                &call.label,
                kind,
                tip.blocks,
                tip.mediantime,
            );
            if call.ack.as_ref() != Some(&(kind, text.ack.clone())) {
                return Err(Stop::Outcome(Outcome::Fallback { kind, text }));
            }
            let name = crate::balance::wallet_name(&call.refuge, e);
            change_address(call, job, tip, api, (k, e), true).map(|a| (a, name, (k, e)))
        }
    }
}

/// Dates opened by this payment that have not come in the change wallet.
/// A later epoch advances every date of a shape in the same order.
fn next_dates(
    source: &schedule::Schedule,
    target: &schedule::Schedule,
    lock: u32,
    wait: Option<u32>,
    tip: Tip,
) -> Option<String> {
    let mut later = std::collections::BTreeSet::new();
    let mut compare = |before: &[u32], after: &[u32]| {
        for (&a, &b) in before.iter().zip(after) {
            if a <= lock && !timing::reached(b, tip.blocks, tip.mediantime) {
                later.insert(b);
            }
        }
    };
    compare(&source.today, &target.today);
    if let Some(w) = wait {
        for (c, dates) in &source.answers {
            if c.dated
                && c.sequence <= w
                && (c.sequence ^ w) & timing::TIME_FLAG == 0
                && let Some((_, next)) = target.answers.iter().find(|(a, _)| a == c)
            {
                compare(dates, next);
            }
        }
    }
    if later.is_empty() {
        return None;
    }
    let mut line = later
        .iter()
        .map(|&d| timing::when(d, tip.blocks, tip.mediantime))
        .collect::<Vec<_>>()
        .join(" or ");
    if later.len() > 1 {
        line.push_str(super::texts::WHICHEVER_DATE);
    }
    Some(line)
}

fn relock(descriptors: &[WatchDescriptor], at: (usize, u64), tip: Tip) -> Option<String> {
    let descs: Vec<String> = descriptors
        .iter()
        .filter(|d| super::is_wallet_member(&d.label, at.0, at.1))
        .map(|d| d.descriptor.clone())
        .collect();
    let h = heir_height(&descs).filter(|h| u64::from(*h) > tip.blocks)?;
    let dating = Dating::Live(crate::dashboard::format::Tip {
        height: i64::try_from(tip.blocks).ok()?,
        time: i64::try_from(tip.mediantime).ok()?,
    });
    Some(when(i64::from(h), dating))
}

fn calls(
    call: &BuildCall,
    job: &mut JobRun<'_>,
    api: &dyn AddressApi,
    ismine: &mut Option<bool>,
    d_none: &mut Option<bool>,
) -> Result<Outcome, Stop> {
    let n = Some(call.wallet.as_str());
    job.call(None, Method::GetBlockchainInfo, vec![])
        .map_err(|_| Stop::Reply)?;
    let tip = job.tip().ok_or(unreadable(Method::GetBlockchainInfo))?;

    let raw = job
        .call(None, Method::ValidateAddress, vec![json!(call.pay_to)])
        .map_err(|_| Stop::Reply)?;
    let validated = object(&raw);
    let valid = validated
        .as_ref()
        .and_then(|o| val(o, "isvalid"))
        .and_then(|v| v.as_bool())
        .ok_or(unreadable(Method::ValidateAddress))?;
    let network = mr_network(call.ticket.network()).to_bitcoin();
    if !valid
        || Address::from_str(&call.pay_to)
            .and_then(|address| address.require_network(network))
            .is_err()
    {
        return Ok(Outcome::PayToInvalid);
    }
    if unknown_type(&call.pay_to) {
        return Ok(Outcome::PayToUnknownType);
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

    let dates = match call.choice {
        None => &call.plan.today,
        Some(c) => {
            let Some((_, dates)) = call.plan.answers.iter().find(|(a, _)| *a == c) else {
                return Ok(Outcome::Mismatch);
            };
            if let Some(line) = schedule::date_off(dates, c.sequence, tip.blocks, tip.mediantime) {
                return Ok(Outcome::NothingRested(line));
            }
            dates
        }
    };
    let locks = Locks {
        height: schedule::reached(dates, tip.blocks, tip.mediantime)
            .last()
            .copied()
            .unwrap_or(0),
        rest: call.rest,
    };
    let tap = weights(
        api,
        &call.inputs.card,
        &call.descriptors,
        &call.from,
        mr_network(call.ticket.network()),
        locks.height,
        locks.rest.unwrap_or(0),
    )
    .map_err(|e| Stop::Outcome(Outcome::NoWeight(e)))?;
    // The change step: only a Build that sends an amount makes change (SP-10).
    let (change, change_name, change_at) = match call.amount {
        Some(_) => {
            let (a, n, at) = change_step(call, job, tip, api, d_none)?;
            (Some(a), Some(n), Some(at))
        }
        None => (None, None, None),
    };

    let raw = job
        .call(n, Method::ListUnspent, vec![json!(1)])
        .map_err(|_| Stop::Reply)?;
    let outs = unspent(&raw).ok_or(unreadable(Method::ListUnspent))?;
    let mut mine: Vec<&Unspent> = outs
        .iter()
        .filter(|o| o.confirmations >= 1 && o.parents.iter().any(|p| call.from.contains(p)))
        .collect();
    if let Some(w) = call.rest {
        let coins: Vec<super::rest::Coin> =
            mine.iter().map(|o| (o.sats, o.confirmations)).collect();
        if w & timing::TIME_FLAG != 0 {
            let mut current = timing::Times::new();
            let missing = || Outcome::NothingRested(super::texts::MISSING_TIMES.to_owned());
            for o in &mine {
                let Some(h) = tip.blocks.checked_sub(o.confirmations) else {
                    return Ok(missing());
                };
                let now = current.entry(h).or_insert_with(|| job.parent_time(h));
                if now.is_none() || call.parent_times.get(&h) != Some(now) {
                    return Ok(missing());
                }
            }
            mine.retain(|o| {
                timing::opens_at(&current, tip.blocks, o.confirmations, w)
                    .is_some_and(|t| t <= tip.mediantime)
            });
            if mine.is_empty() {
                let r =
                    super::rest::Rested::by_time(&coins, w, tip.blocks, tip.mediantime, &current);
                return Ok(Outcome::NothingRested(r.none.unwrap_or_else(|| {
                    super::texts::NO_CONFIRMED_MONEY_NOW.to_owned()
                })));
            }
        } else {
            mine.retain(|o| super::rest::rested(o.confirmations, w));
        }
        if mine.is_empty() {
            let line = super::rest::none_rested(&coins, w, tip.blocks, tip.mediantime)
                .unwrap_or_else(|| super::texts::NO_CONFIRMED_MONEY_NOW.to_owned());
            return Ok(Outcome::NothingRested(line));
        }
    }
    let sum = mine
        .iter()
        .try_fold(0u64, |s, o| s.checked_add(o.sats))
        .ok_or(unreadable(Method::ListUnspent))?;
    if let Some(a) = call.amount
        && sum < a
    {
        return Ok(Outcome::SumShort(sum));
    }

    let amount = call.amount.unwrap_or(sum);
    fund(
        job,
        n,
        &mine,
        &call.pay_to,
        amount,
        call.fee,
        change.as_deref(),
        call.amount.is_none(),
        locks,
        tap,
    )
    .map(|mut b| {
        // The paid output is bound to the Pay to typed, by script (a bech32 address typed in
        // capitals is the same address), never to `validateaddress`'s reply (bug hunt fix review
        // Fable F1: a node naming another address there would otherwise be paid).
        if !b.pays(&call.pay_to, call.amount, change.as_deref()) {
            return Outcome::Mismatch;
        }
        b.change_name = change_name;
        b.choice = call.choice;
        b.plan.clone_from(&call.plan);
        if let Some(plan) = &mut b.plan.locked
            && let Some(w) = call
                .from
                .first()
                .and_then(|d| crate::wallet::locked::Locked::read(d, &call.label))
        {
            plan.open = w.open_locks(crate::dashboard::format::Tip {
                height: tip.blocks as i64,
                time: tip.mediantime as i64,
            });
        }
        b.custom = if call.choice.is_some() {
            call.from.iter().all(|s| s.starts_with("wsh("))
        } else {
            b.lock_height > 0 && reached_height(&call.from, tip.blocks) != b.lock_height
        };
        b.waits.clone_from(&call.waits);
        b.groups.clone_from(&call.groups);
        if b.lock_height > 0 && b.outputs.iter().any(|o| o.change) {
            b.relock = change_at.filter(|&at| Some(at) != call.at).and_then(|at| {
                if !b.custom {
                    return relock(&call.descriptors, at, tip);
                }
                let ds = call
                    .descriptors
                    .iter()
                    .filter(|d| super::is_wallet_member(&d.label, at.0, at.1))
                    .map(|d| d.descriptor.clone())
                    .collect::<Vec<_>>();
                let target = crate::wallet::wallet_descriptor(&call.descriptors, at.0, at.1)
                    .and_then(|d| crate::wallet::locked::Locked::read(&d.descriptor, &d.label))
                    .map_or_else(
                        || schedule::of(&ds),
                        |w| {
                            super::locked::plan(
                                &w,
                                crate::dashboard::format::Tip {
                                    height: tip.blocks as i64,
                                    time: tip.mediantime as i64,
                                },
                            )
                        },
                    );
                next_dates(&call.plan, &target, b.lock_height, b.rest, tip)
            });
        }
        Outcome::Built(Box::new(b))
    })
}

/// Why [`sweep`] stopped.
pub(crate) enum SweepStop {
    Mismatch,
    /// A reply ended the job (it is in the job's end).
    Reply,
    /// A result the job cannot use.
    Unreadable(Method),
}

/// Refresh the wait and Move forward (SP-11, I-8): `listunspent`, then one
/// `walletcreatefundedpsbt` spending exactly the confirmed outputs of the wallet whose descriptors
/// are `from`, all of them to `pay_to` with the fee taken from the output and no change address.
pub(crate) fn sweep(
    job: &mut JobRun<'_>,
    wallet: &str,
    from: &[String],
    pay_to: &str,
    fee_rate: u64,
    tap: Option<Weights>,
) -> Result<Built, SweepStop> {
    let part = |s: Stop| match s {
        Stop::Reply => SweepStop::Reply,
        Stop::Outcome(Outcome::Mismatch) => SweepStop::Mismatch,
        Stop::Outcome(Outcome::Unreadable(m)) => SweepStop::Unreadable(m),
        Stop::Outcome(_) => SweepStop::Unreadable(Method::ListUnspent),
    };
    let n = Some(wallet);
    let raw = job
        .call(n, Method::ListUnspent, vec![json!(1)])
        .map_err(|_| SweepStop::Reply)?;
    let outs = unspent(&raw).ok_or(SweepStop::Unreadable(Method::ListUnspent))?;
    let mine: Vec<&Unspent> = outs
        .iter()
        .filter(|o| o.confirmations >= 1 && o.parents.iter().any(|p| from.contains(p)))
        .collect();
    let sum = mine
        .iter()
        .try_fold(0u64, |s, o| s.checked_add(o.sats))
        .ok_or(SweepStop::Unreadable(Method::ListUnspent))?;
    fund(
        job,
        n,
        &mine,
        pay_to,
        sum,
        fee_rate,
        None,
        true,
        Locks::default(),
        tap,
    )
    .map_err(part)
}

/// The move-in's move set (VM-7 step 3): every `listunspent` entry (`minconf` 1) of wallet `wallet`
/// with 1 or more confirmations whose `parent_descs` contain one of `from`, and no other.
pub(crate) fn move_set(
    job: &mut JobRun<'_>,
    wallet: &str,
    from: &[String],
) -> Result<Vec<Unspent>, SweepStop> {
    let raw = job
        .call(Some(wallet), Method::ListUnspent, vec![json!(1)])
        .map_err(|_| SweepStop::Reply)?;
    let outs = unspent(&raw).ok_or(SweepStop::Unreadable(Method::ListUnspent))?;
    Ok(outs
        .into_iter()
        .filter(|o| o.confirmations >= 1 && o.parents.iter().any(|p| from.contains(p)))
        .collect())
}

/// The move-in's PSBT (VM-7 step 5): `walletcreatefundedpsbt` over exactly `mine`, one output of
/// their sum to `pay_to`, the fee taken from it, no change; then `decodepsbt`.
pub(crate) fn fund_set(
    job: &mut JobRun<'_>,
    wallet: &str,
    mine: &[Unspent],
    pay_to: &str,
    fee_rate: u64,
    tap: Option<Weights>,
) -> Result<Built, SweepStop> {
    let part = |s: Stop| match s {
        Stop::Reply => SweepStop::Reply,
        Stop::Outcome(Outcome::Mismatch) => SweepStop::Mismatch,
        Stop::Outcome(Outcome::Unreadable(m)) => SweepStop::Unreadable(m),
        Stop::Outcome(_) => SweepStop::Unreadable(Method::WalletCreateFundedPsbt),
    };
    let refs: Vec<&Unspent> = mine.iter().collect();
    let sum = mine
        .iter()
        .try_fold(0u64, |s, o| s.checked_add(o.sats))
        .ok_or(SweepStop::Unreadable(Method::ListUnspent))?;
    fund(
        job,
        Some(wallet),
        &refs,
        pay_to,
        sum,
        fee_rate,
        None,
        true,
        Locks::default(),
        tap,
    )
    .map_err(part)
}

/// The first Bitcoin Core whose `walletcreatefundedpsbt` takes `psbt_version` (32.0).
const CORE_PSBT_VERSION_PARAM: u64 = 320_000;

pub(super) fn funding_input(o: &Unspent, rest: Option<u32>, tap: Option<Weights>) -> Value {
    let mut input = json!({"txid":o.txid,"vout":o.vout});
    if let Some(w) = rest {
        input["sequence"] = json!(w);
    }
    if let Some(t) = tap {
        input["weight"] = json!(t.largest);
    }
    input
}

/// `walletcreatefundedpsbt` over exactly `mine` as inputs (with `add_inputs` false), one output of
/// `amount` to `pay_to`, and `decodepsbt` of the result; the change address when given, the fee
/// taken from the output when `subtract_fee`.
#[allow(clippy::too_many_arguments)]
fn fund(
    job: &mut JobRun<'_>,
    wallet: Option<&str>,
    mine: &[&Unspent],
    pay_to: &str,
    amount: u64,
    fee_rate: u64,
    change: Option<&str>,
    subtract_fee: bool,
    locks: Locks,
    tap: Option<Weights>,
) -> Result<Built, Stop> {
    let n = wallet;
    let mut options = Map::new();
    options.insert("add_inputs".into(), json!(false));
    if let Some(change) = change {
        options.insert("changeAddress".into(), json!(change));
    }
    options.insert("fee_rate".into(), json!(fee_string(fee_rate)));
    options.insert("replaceable".into(), json!(true));
    if subtract_fee {
        options.insert("subtractFeeFromOutputs".into(), json!([0]));
    }
    let mut params = Map::new();
    params.insert(
        "inputs".into(),
        Value::Array(
            mine.iter()
                .map(|o| funding_input(o, locks.rest, tap))
                .collect(),
        ),
    );
    params.insert("outputs".into(), json!([{ pay_to: amount_string(amount) }]));
    params.insert("locktime".into(), json!(locks.height));
    params.insert("options".into(), Value::Object(options));
    params.insert("bip32derivs".into(), json!(true));
    // Core 32 makes a version 2 PSBT unless asked; `Psbt` reads version 0 only. An older Core has
    // no such parameter and refuses a call that names it.
    if job.version().is_some_and(|v| v >= CORE_PSBT_VERSION_PARAM) {
        params.insert("psbt_version".into(), json!(0));
    }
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

    let (psbt, b64) = if let Some(t) = tap {
        let mut p = Psbt::deserialize(&psbt).map_err(|_| Stop::Outcome(Outcome::Mismatch))?;
        t.trim(&mut p, mine, locks.height, locks.rest.unwrap_or(0))
            .ok_or(Stop::Outcome(Outcome::Mismatch))?;
        let bytes = p.serialize();
        let encoded = base64::engine::general_purpose::STANDARD.encode(&bytes);
        (bytes, encoded)
    } else {
        (psbt, b64)
    };
    let raw = job
        .call(None, Method::DecodePsbt, vec![json!(b64)])
        .map_err(|_| Stop::Reply)?;
    let (mut outputs, inputs, inputs_sum) =
        decoded(&raw, changepos).ok_or(unreadable(Method::DecodePsbt))?;
    let network = mr_network(job.network()).to_bitcoin();
    for o in &mut outputs {
        // Text that is no address stays as it is: `bytes_agree` refuses it.
        if let Some(own) = on_network(&o.address, network) {
            o.address = own;
        }
    }
    let selected_sum = mine
        .iter()
        .try_fold(0u64, |s, o| s.checked_add(o.sats))
        .ok_or(unreadable(Method::ListUnspent))?;
    // The paid-rate estimate uses a witness plan. A descriptor for a
    // different coin is not evidence of the weight of this payment.
    // bytes_agree also checks this script against the actual witness UTXO.
    let descs: Vec<Option<&str>> = mine
        .iter()
        .map(|o| {
            let desc = o.desc.as_deref()?;
            let parsed =
                miniscript::Descriptor::<miniscript::DefiniteDescriptorKey>::from_str(desc).ok()?;
            (parsed.script_pubkey() == o.spk).then_some(desc)
        })
        .collect();
    let local_weight = Psbt::deserialize(&psbt)
        .ok()
        .map(|p| p.unsigned_tx.weight().to_wu());
    let vsize = local_weight.and_then(|w| match tap {
        Some(t) => t.vsize(w, mine.len()),
        None => super::rate::vsize(w, &descs, locks.height, locks.rest),
    });
    let bytes_agree = bytes_agree(&psbt, &raw, &outputs, mine, locks, tap);
    Ok(Built {
        psbt,
        outputs,
        fee,
        inputs,
        inputs_sum,
        spent: mine.iter().map(|o| (o.txid.clone(), o.vout)).collect(),
        vsize,
        typed: fee_rate,
        spent_matches: decoded_vin(&raw).is_some_and(|mut v| {
            let mut m: Vec<(String, u64)> = mine.iter().map(|o| (o.txid.clone(), o.vout)).collect();
            v.sort();
            m.sort();
            v == m
        }),
        selected_sum,
        bytes_agree,
        change_name: None,
        lock_height: locks.height,
        relock: None,
        choice: None,
        plan: Default::default(),
        custom: false,
        rest: locks.rest,
        waits: Vec::new(),
        groups: Vec::new(),
    })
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
    let mut d_none = None;
    let (outcome, end) = {
        let mut job = JobRun::new(&call.ticket, core, clock);
        let outcome = match calls(&call, &mut job, api, &mut ismine, &mut d_none) {
            Ok(o) | Err(Stop::Outcome(o)) => o,
            Err(Stop::Reply) => Outcome::Ended,
        };
        (outcome, job.end())
    };
    BuildDone {
        stamp: call.stamp,
        read: call.read,
        opened: call.opened,
        ticket: call.ticket,
        end,
        outcome,
        ismine,
        d_none,
    }
}

/// Whether the key `who` alone satisfies `p` at tip height `height`. A wait, a time lock and a
/// hash count as closed.
fn alone(
    p: &miniscript::policy::Semantic<miniscript::DescriptorPublicKey>,
    who: &miniscript::DescriptorPublicKey,
    height: u32,
) -> bool {
    use miniscript::policy::Semantic;
    match p {
        Semantic::Trivial => true,
        Semantic::Key(k) => k == who,
        Semantic::After(l) => l.is_block_height() && l.to_consensus_u32() <= height,
        Semantic::Thresh(t) => t.iter().filter(|s| alone(s, who, height)).count() >= t.k(),
        _ => false,
    }
}

/// The `after()` height from which an heir can spend the member `descs` alone: every descriptor
/// has a path that spends at any time, and every absolute lock in them is one and the same
/// height, that opens a path of one key which signs in no any-time path. `None` for every
/// other form (a time lock, several heights, a group of heirs) and for a set that cannot be read.
fn heir_height(descs: &[String]) -> Option<u32> {
    use miniscript::policy::{Liftable, Semantic};
    use miniscript::{Descriptor, DescriptorPublicKey, ForEachKey};
    let mut locked = None;
    let mut found = None;
    for desc in descs {
        let d = Descriptor::<DescriptorPublicKey>::from_str(desc).ok()?;
        let policy = d.lift().ok()?;
        let heights = policy.absolute_timelocks();
        let [h] = heights.as_slice() else {
            return None;
        };
        if *h >= 500_000_000 || found.is_some_and(|prev| prev != *h) {
            return None;
        }
        let now = policy
            .clone()
            .at_age(miniscript::bitcoin::relative::LockTime::ZERO)
            .at_lock_time(miniscript::bitcoin::absolute::LockTime::ZERO);
        let closed = matches!(now, Semantic::Unsatisfiable);
        if locked.replace(closed).is_some_and(|old| old != closed) {
            return None;
        }
        if closed && desc.starts_with("wsh(") && !desc.contains("older(") {
            found = Some(*h);
            continue;
        }
        if closed {
            return None;
        }
        let mut heir = false;
        d.for_each_key(|k| {
            heir |= alone(&policy, k, *h) && now.for_each_key(|n| n != k);
            true
        });
        if !heir {
            return None;
        }
        found = Some(*h);
    }
    found
}

/// The `locktime` of a Send from the member `from`: its heir's height once the tip has reached
/// it, else 0. Every other path signs at that locktime too. No change to sweeps.
pub(crate) fn reached_height(from: &[String], tip: u64) -> u32 {
    heir_height(from)
        .filter(|h| u64::from(*h) <= tip)
        .unwrap_or(0)
}

#[cfg(test)]
mod reached_tests {
    use super::reached_height;
    use miniscript::{Descriptor, DescriptorPublicKey, policy::Liftable};
    use std::str::FromStr;
    #[test]
    fn ts_unusable_key_is_nobody() {
        use crate::send::{any_time_parts, rest, texts};
        let p1 = include_str!("../../tests/support/taproot-coins.txt")
            .lines()
            .next()
            .unwrap()
            .to_owned();
        let from = [p1];
        assert_eq!(super::heir_height(&from), Some(300));
        assert!(rest::rest_waits(&from).is_empty());
        let parts = any_time_parts(
            "member (0, 0) [card 0011aabb]: chain 0, change chain 1; @0 any time; @1 from height 300; shape 0 (id 01020300)",
        );
        assert_eq!(parts, ["@0 any time"]);
        assert_eq!(
            texts::not_signed(&parts),
            "Not signed. This PSBT can be signed only by a path that spends at any time: @0 any time. Refugium Wallet cannot sign or broadcast in this version."
        );
    }
    #[test]
    fn send_selects_only_a_common_reached_height() {
        let owner = "0279be667ef9dcbbac55a06295ce870b07029bfcdb2dce28d959f2815b16f81798";
        let heir = "02c6047f9441ed7d6d3045406e95c07cd85c778e4b8cef3ca7abac09b95c709ee5";
        let path = |l: &str| format!("wsh(or_d(pk({owner}),and_v(v:pkh({heir}),{l})))");
        let h = || path("after(101)");
        let first = || format!("wsh(or_i(and_v(v:pk({heir}),after(101)),pk({owner})))");
        assert_eq!(reached_height(&[first()], 100), 0);
        assert_eq!(reached_height(&[first(), h()], 101), 101);
        assert_eq!(reached_height(&[first()], 800_000), 101);
        assert_eq!(reached_height(&[format!("wsh(pk({owner}))")], 800_000), 0);
        assert_eq!(reached_height(&[h()], 100), 0);
        assert_eq!(reached_height(&[h()], 101), 101);
        assert_eq!(reached_height(&[h(), h()], 102), 101);
        assert_eq!(reached_height(&[h(), path("after(102)")], 103), 0);
        assert_eq!(reached_height(&[h(), "unreadable".into()], 120), 0);
        assert_eq!(reached_height(&[path("older(1)")], 130), 0);
        assert_eq!(reached_height(&[path("after(1700000000)")], u64::MAX), 0);
        assert_eq!(reached_height(&[], 102), 0);
        // A date alone opens a locked wallet. It cannot be pooled with another wallet.
        for (other, expected) in [
            (format!("wsh(and_v(v:pk({owner}),after(101)))"), 101),
            (path("and_v(v:after(101),older(1))"), 0),
        ] {
            let policy = Descriptor::<DescriptorPublicKey>::from_str(&other)
                .ok()
                .and_then(|d| d.lift().ok());
            assert_eq!(policy.map(|p| p.absolute_timelocks()), Some(vec![101]));
            assert_eq!(reached_height(std::slice::from_ref(&other), 101), expected);
            assert_eq!(reached_height(&[h(), other], 102), 0);
        }
    }

    // The public keys of the secrets 1 to 7.
    const K: [&str; 7] = [
        "0279be667ef9dcbbac55a06295ce870b07029bfcdb2dce28d959f2815b16f81798",
        "02c6047f9441ed7d6d3045406e95c07cd85c778e4b8cef3ca7abac09b95c709ee5",
        "02f9308a019258c31049344f85f89d5229b531c845836f99b08601f113bce036f9",
        "02e493dbf1c10d80f3581e4904930b1404cc6c13900ee0758474fa94abe8c4cd13",
        "022f8bde4d1a07209355b4a7250a5c5128e88b84bddc619ab7cba8d569b240efe4",
        "03fff97bd5755eeea420453a14355235d382f6472f8568a18b2f057a1460297556",
        "025cbdf0646e5db4eaa398f365f2ea7a0e3d419b7e0330e39ce92bddedcac4f9bc",
    ];

    fn two_of_three(heir: &str) -> String {
        format!(
            "wsh(or_d(thresh(2,pk({}),s:pk({}),s:pk({})),{heir}))",
            K[0], K[1], K[2]
        )
    }

    /// The presets 2of3-heir and 3of5-2heirs: the date heir's height; the rest-period heir adds none.
    #[test]
    fn heir_height_of_every_preset() {
        let family = two_of_three(&format!("and_v(v:pkh({}),after(101))", K[3]));
        let estate = format!(
            "wsh(or_d(thresh(3,pk({}),s:pk({}),s:pk({}),s:pk({}),s:pk({})),or_i(and_v(v:pkh({}),older(65535)),and_v(v:pkh({}),after(101)))))",
            K[0], K[1], K[2], K[3], K[4], K[5], K[6]
        );
        // Two heirs, each alone from the same height: one height, so the wallet has an heir's path.
        let twins = two_of_three(&format!(
            "or_i(and_v(v:pkh({}),after(101)),and_v(v:pkh({}),after(101)))",
            K[3], K[4]
        ));
        for d in [family, estate, twins] {
            assert_eq!(reached_height(std::slice::from_ref(&d), 100), 0, "{d}");
            assert_eq!(reached_height(std::slice::from_ref(&d), 101), 101, "{d}");
        }
    }

    /// The single-height description stays off. The full schedule can still offer a lock.
    #[test]
    fn heir_height_leaves_other_forms() {
        for (row, d) in [
            // a co-signer's own key after the date
            two_of_three(&format!("and_v(v:pkh({}),after(101))", K[0])),
            // two heirs together
            two_of_three(&format!("and_v(v:multi(2,{},{}),after(101))", K[3], K[4])),
            // a date and a wait on one path
            two_of_three(&format!(
                "and_v(v:pkh({}),and_v(v:after(101),older(5)))",
                K[3]
            )),
            // A relative wait is not an any-time path, even with a separate date.
            format!(
                "wsh(or_i(and_v(v:pkh({}),older(1)),and_v(v:pkh({}),after(101))))",
                K[3], K[4]
            ),
            // two dates
            two_of_three(&format!(
                "or_i(and_v(v:pkh({}),after(101)),and_v(v:pkh({}),after(102)))",
                K[3], K[4]
            )),
        ]
        .into_iter()
        .enumerate()
        {
            assert!(
                Descriptor::<DescriptorPublicKey>::from_str(&d).is_ok(),
                "{d}"
            );
            assert_eq!(reached_height(std::slice::from_ref(&d), 200), 0, "{d}");
            let plan = super::schedule::of(&[d]);
            match row {
                1 => assert_eq!(plan.today, [101]),
                2 => assert!(
                    plan.answers
                        .iter()
                        .any(|(a, dates)| a.sequence == 5 && dates == &[101])
                ),
                3 => assert!(plan.today.is_empty() && plan.answers.is_empty()),
                4 => assert_eq!(plan.today, [101, 102]),
                _ => {}
            }
        }
    }

    /// The change wallet's date is named while it is ahead of the tip, never once it is reached
    /// (the change fallback goes back to the wallet spent from).
    #[test]
    fn relock_only_ahead_of_the_tip() {
        let wallet = |e: u64, h: u32| super::WatchDescriptor {
            label: format!("member ({e}, 0) [card c4b1d34d]: chain 0; shape 0 (id c4b1d34d)"),
            descriptor: two_of_three(&format!("and_v(v:pkh({}),after({h}))", K[3])),
            change: false,
            discovery: false,
        };
        let all = [wallet(0, 101), wallet(1, 52_661)];
        let tip = |blocks| super::Tip {
            blocks,
            mediantime: 1_790_000_000,
        };
        assert_eq!(super::relock(&all, (0, 0), tip(101)), None);
        let line = super::relock(&all, (0, 1), tip(101)).unwrap();
        assert!(
            line.starts_with("block 52,661, estimated between "),
            "{line}"
        );
        assert_eq!(super::relock(&all, (0, 1), tip(52_661)), None);
        assert_eq!(super::relock(&all, (0, 2), tip(101)), None);
    }
}

#[test]
fn pw_change_two_dates() {
    let plan = |today| schedule::Schedule {
        today,
        ..Default::default()
    };
    let a = plan(vec![1260000, 1300000]);
    let b = plan(vec![1312560, 1352560]);
    let tip = Tip {
        blocks: 1300000,
        mediantime: 1790000000,
    };
    let line = next_dates(&a, &b, 1300000, None, tip).unwrap();
    assert!(line.starts_with("block 1,312,560, estimated between"));
    assert!(line.contains(" or block 1,352,560, estimated between"));
    assert!(line.ends_with(", whichever is your date"));
    assert_eq!(
        next_dates(
            &a,
            &a,
            1260000,
            None,
            Tip {
                blocks: 1260000,
                ..tip
            }
        ),
        None
    );
}
