//! A Balance read (UI §12.2 "Reads"; §4.2.1 jobs table): a job whose calls
//! are `getblockchaininfo` (checks 5 to 7, row R14), `getwalletinfo` on N
//! (its `scanning`), then, only when that is `false`, `listunspent` with
//! `minconf` 0 and `getbalances`, each through "Replies after Connect"
//! ([`JobRun`]). It runs on a worker thread; the model takes the result
//! back ([`super::BalanceModel::finish_read`]). No timer, no clock of its
//! own (ruling S1): it runs only when the holder opens the dashboard or presses
//! Recheck balance.

use std::collections::{BTreeSet, HashMap};

use mr_codec::api::WatchDescriptor;
use refugium_node::core::{Core, Method};
use refugium_node::job::{JobEnd, JobRun};
use refugium_node::node::{Clock, Node, NodeValues, Ticket, Tip};
use refugium_node::reply::http_status_text;
use serde_json::value::RawValue;
use serde_json::{Value, json};

use super::amount::sats;
use super::receive::{AddressApi, FirstEpoch};
use crate::epoch::{EpochValues, LEAD_DAYS};
use crate::restore::WatchStamp;
use crate::restore::check::mr_network;
use crate::wallet::Coin;

/// A Balance read, started: the lock it holds, N, the kept results' export
/// it counts with, and the run's Watching it reads after.
#[derive(Debug)]
pub struct ReadCall {
    pub(crate) ticket: Ticket,
    pub(crate) wallet: String,
    pub(crate) descriptors: Vec<WatchDescriptor>,
    /// The kept results' refuge parts of the title line, by shape.
    pub(crate) refuges: Vec<String>,
    pub(crate) roles_known: bool,
    /// The card's strings, for the epoch calls of SP-7.
    pub(crate) card: Vec<String>,
    pub(crate) stamp: WatchStamp,
    /// Ask Core for the payments out too ([`Self::ask_payments_out`]).
    pub(crate) payments_out: bool,
}

impl ReadCall {
    /// Ask Core too whether a payment out of N has 0 confirmations: `listunspent` leaves out the
    /// coins such a payment spends.
    pub fn ask_payments_out(&mut self) {
        self.payments_out = true;
    }

    /// The values the job uses ("Which values a job uses").
    pub fn values(&self) -> &NodeValues {
        self.ticket.values()
    }

    /// A read that never ran (its thread could not start): the lock is
    /// given back and nothing else changes.
    pub fn abandon(self, node: &mut Node) {
        node.abandon(self.ticket);
    }
}

/// One member's sums: the label of its receive `WatchDescriptor`, and its
/// counted outputs by the Confirmed/Unconfirmed split.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MemberRow {
    /// The member's label, verbatim.
    pub label: String,
    /// Its outputs with 1 confirmation or more, in satoshis.
    pub confirmed: u64,
    /// Its outputs with 0 confirmations, in satoshis.
    pub unconfirmed: u64,
}

impl MemberRow {
    /// [`Self::confirmed`] with 8 decimals and "sBTC".
    pub fn confirmed_text(&self) -> String {
        super::amount::sbtc(self.confirmed)
    }

    /// [`Self::unconfirmed`] with 8 decimals and "sBTC".
    pub fn unconfirmed_text(&self) -> String {
        super::amount::sbtc(self.unconfirmed)
    }
}

/// What a read that ended with no error counted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Counted {
    /// Parent block height to hash and median time for day waits only.
    pub(crate) parent_times: crate::send::timing::Times,
    /// The tip read's `blocks`.
    pub(crate) blocks: u64,
    /// Every member, in the export's order.
    pub(crate) members: Vec<MemberRow>,
    /// The refuge parts of the title line, by shape (the kept results').
    pub(crate) refuges: Vec<String>,
    pub(crate) roles_known: bool,
    /// Each member's count of outputs with 1 confirmation or more (§12.3
    /// From), in the same order.
    pub(crate) confirmed_outputs: Vec<usize>,
    /// The members' outputs with 1 confirmation or more, as (txid, vout)
    /// (Send: a Review is withheld when one it spends is not here).
    pub(crate) confirmed_outpoints: BTreeSet<(String, u64)>,
    /// Each member's counted outputs (amount and confirmations), in the same order (the wallet screen).
    pub(crate) coins: Vec<Vec<Coin>>,
    /// Each coin's (txid, vout), parallel to `coins` (the grid's dismissed set, GR-21 item 6).
    pub(crate) coin_outpoints: Vec<Vec<Option<(String, u64)>>>,
    /// `mine.trusted` plus `mine.untrusted_pending` less the members' total.
    pub(crate) difference: i128,
    /// `mine.immature`: newly mined coins, in no `listunspent` reply. `None`: not readable.
    pub(crate) immature: Option<u64>,
    /// Whether a payment out has 0 confirmations. `None`: not asked, or the reply is not readable.
    pub(crate) unconfirmed_out: Option<bool>,
    /// d(k), o(k) and the tip of this read (SP-7).
    pub(crate) epochs: EpochValues,
}

/// How a read ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Outcome {
    /// `scanning` false: the sums.
    Counted(Box<Counted>),
    /// `scanning` not false: its progress times 100, rounded down.
    Scanning(u32),
    /// A reply ended it: the reply is in the job's end.
    Ended,
    /// A result the read cannot use: shown as row R10's text with "the HTTP
    /// status" of a body that is not a JSON-RPC reply (D23-2 STOP 3 (c)).
    Unreadable(Method),
}

/// A Balance read, ended, for [`super::BalanceModel::finish_read`].
#[derive(Debug)]
pub struct ReadDone {
    pub(crate) ticket: Ticket,
    pub(crate) end: JobEnd,
    pub(crate) outcome: Outcome,
    pub(crate) stamp: WatchStamp,
}

/// Row R10's text for a result a job cannot use.
pub(crate) fn unreadable_text(method: Method) -> String {
    refugium_words::balance::bitcoin_core_answered_with_an_error(
        method.name(),
        http_status_text(200),
    )
}

/// The members of an export: each labelled `WatchDescriptor` starts one;
/// one with an empty label is the change chain of the labelled one before
/// it (API spec §3.4). Returns each member's label and, for each
/// descriptor text, its member's index.
pub(crate) fn members(descs: &[WatchDescriptor]) -> (Vec<String>, HashMap<String, usize>) {
    let mut labels: Vec<String> = Vec::new();
    let mut of: HashMap<String, usize> = HashMap::new();
    for w in descs {
        if !w.label.is_empty() || labels.is_empty() {
            labels.push(w.label.clone());
        }
        of.entry(w.descriptor.clone()).or_insert(labels.len() - 1);
    }
    (labels, of)
}

fn object(raw: &RawValue) -> Option<HashMap<String, Box<RawValue>>> {
    serde_json::from_str(raw.get()).ok()
}

/// One `listunspent` entry, as the split needs it.
struct Output {
    /// Its txid and vout; `None` when either is missing or not readable.
    outpoint: Option<(String, u64)>,
    sats: u64,
    confirmations: u64,
    parents: Vec<String>,
}

fn outputs(raw: &RawValue) -> Option<Vec<Output>> {
    let entries: Vec<HashMap<String, Box<RawValue>>> = serde_json::from_str(raw.get()).ok()?;
    entries
        .iter()
        .map(|e| {
            let sats = sats(e.get("amount")?.get())?;
            let confirmations = serde_json::from_str::<Value>(e.get("confirmations")?.get())
                .ok()?
                .as_u64()?;
            let parents = match e.get("parent_descs") {
                Some(p) => serde_json::from_str::<Vec<String>>(p.get()).ok()?,
                None => Vec::new(),
            };
            let outpoint = e
                .get("txid")
                .and_then(|t| serde_json::from_str::<String>(t.get()).ok())
                .zip(
                    e.get("vout")
                        .and_then(|v| serde_json::from_str::<u64>(v.get()).ok()),
                );
            Some(Output {
                outpoint,
                sats,
                confirmations,
                parents,
            })
        })
        .collect()
}

/// `mine.trusted` plus `mine.untrusted_pending`, and `mine.immature` where it can be read, in
/// satoshis.
fn core_total(raw: &RawValue) -> Option<(u64, Option<u64>)> {
    let top = object(raw)?;
    let mine = object(top.get("mine")?)?;
    let trusted = sats(mine.get("trusted")?.get())?;
    let pending = sats(mine.get("untrusted_pending")?.get())?;
    let immature = mine.get("immature").and_then(|v| sats(v.get()));
    Some((trusted.checked_add(pending)?, immature))
}

/// The split (§12.2): an output counts when its `parent_descs` include the
/// `descriptor` (with its checksum) of one of the export's
/// `WatchDescriptor`s, for that descriptor's member.
type Split = (
    Vec<MemberRow>,
    Vec<usize>,
    BTreeSet<(String, u64)>,
    Vec<Vec<Coin>>,
    Vec<Vec<Option<(String, u64)>>>,
);

fn count(descs: &[WatchDescriptor], outs: &[Output]) -> Split {
    let (labels, of) = members(descs);
    let mut confirmed_outputs = vec![0; labels.len()];
    let mut confirmed_outpoints = BTreeSet::new();
    let mut coins: Vec<Vec<Coin>> = vec![Vec::new(); labels.len()];
    let mut coin_outpoints: Vec<Vec<Option<(String, u64)>>> = vec![Vec::new(); labels.len()];
    let mut rows: Vec<MemberRow> = labels
        .into_iter()
        .map(|label| MemberRow {
            label,
            confirmed: 0,
            unconfirmed: 0,
        })
        .collect();
    for o in outs {
        let Some((parent, i)) = o.parents.iter().find_map(|p| of.get(p).map(|i| (p, *i))) else {
            continue;
        };
        let change = descs.iter().any(|w| &w.descriptor == parent && w.change);
        let Some(row) = rows.get_mut(i) else {
            continue;
        };
        if let Some(c) = coins.get_mut(i) {
            c.push(Coin {
                before: None,
                sats: o.sats,
                confirmations: o.confirmations,
                block_time: None,
                change,
                from_me: None,
            });
        }
        if let Some(c) = coin_outpoints.get_mut(i) {
            c.push(o.outpoint.clone());
        }
        if o.confirmations >= 1 {
            row.confirmed = row.confirmed.saturating_add(o.sats);
            if let Some(n) = confirmed_outputs.get_mut(i) {
                *n += 1;
            }
            if let Some(p) = &o.outpoint {
                confirmed_outpoints.insert(p.clone());
            }
        } else {
            row.unconfirmed = row.unconfirmed.saturating_add(o.sats);
        }
    }
    (
        rows,
        confirmed_outputs,
        confirmed_outpoints,
        coins,
        coin_outpoints,
    )
}

/// Whether a `listsinceblock` reply lists a payment out with 0 confirmations that is not
/// abandoned (a conflicted one has fewer than 0). The list has no length limit, and N holds every
/// wallet and epoch of the set. `None`: not a reply this reads.
fn payment_out(raw: &RawValue) -> Option<bool> {
    let reply = serde_json::from_str::<Value>(raw.get()).ok()?;
    let mut found = false;
    for t in reply.get("transactions")?.as_array()? {
        let category = t.get("category")?.as_str()?;
        let confirmations = t.get("confirmations")?.as_i64()?;
        let abandoned = match t.get("abandoned") {
            Some(a) => a.as_bool()?,
            None => false,
        };
        found |= category == "send" && confirmations == 0 && !abandoned;
    }
    Some(found)
}

/// G2-W7: `gettransaction <txid>` once per distinct txid of the confirmed coins, for the `blocktime` of its
/// confirming block (the Activity list's WHEN). An answer that fails or has no `blocktime` leaves that coin's
/// `block_time` `None` (the built confirmations text stays); after the first call that gets no answer none is
/// asked again, and nothing here changes an amount or stops the read.
fn block_times(
    job: &mut JobRun<'_>,
    wallet: Option<&str>,
    coins: &mut [Vec<Coin>],
    outpoints: &[Vec<Option<(String, u64)>>],
) {
    let mut times: HashMap<String, (Option<u64>, Option<bool>)> = HashMap::new();
    for (cs, ops) in coins.iter_mut().zip(outpoints) {
        for (coin, op) in cs.iter_mut().zip(ops) {
            let Some((txid, _)) = op else { continue };
            if coin.confirmations == 0 {
                continue;
            }
            if !times.contains_key(txid) {
                let asked = job.call(wallet, Method::GetTransaction, vec![json!(txid)]);
                let Ok(raw) = asked else {
                    return;
                };
                let reply = serde_json::from_str::<Value>(raw.get()).ok();
                let time = reply.as_ref().and_then(|v| v.get("blocktime")?.as_u64());
                // G2-C3: Core gives `fee` exactly when the wallet spent in the transaction (a move).
                let from_me = reply
                    .as_ref()
                    .and_then(Value::as_object)
                    .map(|o| o.contains_key("fee"));
                times.insert(txid.clone(), (time, from_me));
            }
            let (time, from_me) = times.get(txid).copied().unwrap_or((None, None));
            coin.block_time = time;
            coin.from_me = from_me;
        }
    }
}

fn tip_blocks(raw: &RawValue) -> Option<u64> {
    serde_json::from_str::<Value>(raw.get())
        .ok()?
        .get("blocks")?
        .as_u64()
}

/// The `bestblockhash` of a `getblockchaininfo` reply.
fn tip_hash(raw: &RawValue) -> Option<String> {
    let reply = serde_json::from_str::<Value>(raw.get()).ok()?;
    Some(reply.get("bestblockhash")?.as_str()?.to_owned())
}

/// The `mediantime` of a `getblockchaininfo` reply.
fn tip_mediantime(raw: &RawValue) -> Option<u64> {
    serde_json::from_str::<Value>(raw.get())
        .ok()?
        .get("mediantime")?
        .as_u64()
}

enum Stop {
    Outcome(Outcome),
    Reply,
}

fn calls(call: &ReadCall, job: &mut JobRun<'_>, api: &dyn AddressApi) -> Result<Outcome, Stop> {
    let n = Some(call.wallet.as_str());
    let mut send = |wallet: Option<&str>, method: Method, params: Vec<Value>| {
        job.call(wallet, method, params).map_err(|_| Stop::Reply)
    };
    let raw = send(None, Method::GetBlockchainInfo, vec![])?;
    let tip_raw = raw.clone();
    let blocks = tip_blocks(&raw).ok_or(Stop::Outcome(Outcome::Unreadable(
        Method::GetBlockchainInfo,
    )))?;
    let raw = send(n, Method::GetWalletInfo, vec![])?;
    let info = object(&raw).ok_or(Stop::Outcome(Outcome::Unreadable(Method::GetWalletInfo)))?;
    let scanning = info.get("scanning").map(|r| r.get().trim().to_owned());
    if scanning.as_deref() != Some("false") {
        let p = info
            .get("scanning")
            .and_then(|r| object(r))
            .and_then(|m| {
                m.get("progress")
                    .and_then(|p| crate::restore::run::percent_floor(p.get()))
            })
            .unwrap_or(0);
        return Ok(Outcome::Scanning(p));
    }
    let raw = send(n, Method::ListUnspent, vec![json!(0)])?;
    let outs = outputs(&raw).ok_or(Stop::Outcome(Outcome::Unreadable(Method::ListUnspent)))?;
    let raw = send(n, Method::GetBalances, vec![])?;
    let (core, immature) =
        core_total(&raw).ok_or(Stop::Outcome(Outcome::Unreadable(Method::GetBalances)))?;
    // After `listunspent`, so a payment made between the two calls is listed.
    let unconfirmed_out = match tip_hash(&tip_raw).filter(|_| call.payments_out) {
        Some(hash) => {
            // The last `true` is `include_change`: without it a payment whose outputs are all
            // N's own change has no entry at all.
            let since = vec![json!(hash), json!(1), json!(true), json!(true), json!(true)];
            payment_out(&send(n, Method::ListSinceBlock, since)?)
        }
        None => None,
    };
    let (members, confirmed_outputs, confirmed_outpoints, mut coins, coin_outpoints) =
        count(&call.descriptors, &outs);
    block_times(job, n, &mut coins, &coin_outpoints);
    let mut parent_times = crate::send::timing::Times::new();
    for (member, cs) in members.iter().zip(&mut coins) {
        if !cs.iter().any(|c| c.confirmations > 0) {
            continue;
        }
        let ds = crate::send::from_descriptors(&call.descriptors, &member.label);
        if !ds.iter().any(|s| s.contains("older(")) {
            continue;
        }
        let timed = ds
            .first()
            .and_then(|d| crate::wallet::locked::Locked::read(d, &member.label))
            .map_or_else(
                || {
                    crate::send::schedule::of(&ds)
                        .answers
                        .iter()
                        .any(|(c, _)| c.sequence & crate::send::timing::TIME_FLAG != 0)
                },
                |locked| locked.timed_wait(),
            );
        if !timed {
            continue;
        }
        for coin in cs.iter_mut().filter(|c| c.confirmations > 0) {
            if let Some(h) = blocks.checked_sub(coin.confirmations) {
                coin.before = parent_times
                    .entry(h)
                    .or_insert_with(|| job.parent_time(h))
                    .as_ref()
                    .map(|(_, t)| *t);
            }
        }
    }
    let total: u128 = members
        .iter()
        .map(|m| u128::from(m.confirmed) + u128::from(m.unconfirmed))
        .sum();
    let difference = i128::from(core) - i128::try_from(total).unwrap_or(i128::MAX);
    Ok(Outcome::Counted(Box::new(Counted {
        parent_times,
        blocks,
        members,
        refuges: call.refuges.clone(),
        roles_known: call.roles_known,
        confirmed_outputs,
        confirmed_outpoints,
        coins,
        coin_outpoints,
        difference,
        immature,
        unconfirmed_out,
        epochs: epoch_calls(
            &call.card,
            call.refuges.len().max(1),
            mr_network(call.ticket.network()),
            Tip {
                blocks,
                mediantime: tip_mediantime(&tip_raw).unwrap_or(0),
            },
            api,
        ),
    })))
}

/// Run a Balance read (on a worker thread): each call through "Replies
/// after Connect"; it stops at the first reply that ends it.
pub fn run_read(
    call: ReadCall,
    core: &mut dyn Core,
    clock: &dyn Clock,
    api: &dyn AddressApi,
) -> ReadDone {
    let (outcome, end) = {
        let mut job = JobRun::new(&call.ticket, core, clock);
        let outcome = match calls(&call, &mut job, api) {
            Ok(o) | Err(Stop::Outcome(o)) => o,
            Err(Stop::Reply) => Outcome::Ended,
        };
        (outcome, job.end())
    };
    ReadDone {
        stamp: call.stamp,
        ticket: call.ticket,
        end,
        outcome,
    }
}

/// SP-7: for each refuge k in shape order, `api::first_receivable_epoch` at `min_lead` 180 (d)
/// then 0 (o), each with `tip`; a refusal makes that value refused and stops nothing.
pub fn epoch_calls(
    card: &[String],
    refuges: usize,
    network: mr_codec::api::Network,
    tip: refugium_node::node::Tip,
    api: &dyn AddressApi,
) -> EpochValues {
    let mut out = EpochValues {
        blocks: tip.blocks,
        mediantime: tip.mediantime,
        ..EpochValues::default()
    };
    for k in 0..refuges {
        out.d
            .push(first_epoch(card, k, LEAD_DAYS, network, tip, api));
        out.o.push(first_epoch(card, k, 0, network, tip, api));
    }
    out.limit = hand_out_limits(card, refuges, network, tip);
    out.time_axis = time_axes(card, refuges, network);
    out
}

/// Per refuge, the last epoch mr hands out: `guard::e_hi` at the tip less 180 days with the card's
/// horizon (mr-codec guard.rs `beyond_horizon_verdict`, the test `mr member` and `mr address`
/// apply); `None` where the card has no epoch axis (no limit) or cannot be read. Runs on a thread
/// with the codec's stack.
fn hand_out_limits(
    card: &[String],
    refuges: usize,
    network: mr_codec::api::Network,
    tip: refugium_node::node::Tip,
) -> Vec<Option<u64>> {
    let card = card.to_vec();
    let none = vec![None; refuges];
    let run = move || -> Option<Vec<Option<u64>>> {
        let c = mr_codec::app::common::read_card_any_network(&card, network).ok()?;
        let years = c
            .header
            .horizon
            .map_or(mr_codec::guard::DEFAULT_HORIZON_YEARS, u32::from);
        let less = mr_codec::eval::Tip {
            height: i64::try_from(tip.blocks)
                .ok()?
                .saturating_sub(mr_codec::guard::MARGIN_BLOCKS as i64),
            time: i64::try_from(tip.mediantime)
                .ok()?
                .saturating_sub(mr_codec::guard::MARGIN_SECONDS as i64),
        };
        Some(
            (0..refuges)
                .map(|k| {
                    let ev = c.shape(k).ok()?.evaluator().clone();
                    ev.axis()
                        .has_axis()
                        .then(|| mr_codec::guard::e_hi(&ev, less, years))
                })
                .collect(),
        )
    };
    std::thread::Builder::new()
        .stack_size(mr_codec::par::STACK_BYTES)
        .spawn(run)
        .ok()
        .and_then(|h| h.join().ok())
        .flatten()
        .unwrap_or(none)
}

/// Per refuge, `EpochValues::time_axis`: the card's time-axis anchor (`Evaluator::anchor(Time)`) and
/// the header's `delta_seconds`; `None` where the card has no time axis or cannot be read. Runs on a
/// thread with the codec's stack.
fn time_axes(
    card: &[String],
    refuges: usize,
    network: mr_codec::api::Network,
) -> Vec<Option<(i64, i64)>> {
    let card = card.to_vec();
    let none = vec![None; refuges];
    let run = move || -> Option<Vec<Option<(i64, i64)>>> {
        let c = mr_codec::app::common::read_card_any_network(&card, network).ok()?;
        Some(
            (0..refuges)
                .map(|k| {
                    let ev = c.shape(k).ok()?.evaluator().clone();
                    Some((
                        ev.anchor(mr_codec::tree::AbsKind::Time)?,
                        i64::from(ev.axis().delta_time?),
                    ))
                })
                .collect(),
        )
    };
    std::thread::Builder::new()
        .stack_size(mr_codec::par::STACK_BYTES)
        .spawn(run)
        .ok()
        .and_then(|h| h.join().ok())
        .flatten()
        .unwrap_or(none)
}

/// One `api::first_receivable_epoch` call for refuge k at `min_lead` with `tip` (SP-2); a tip out
/// of range is a refusal.
pub fn first_epoch(
    card: &[String],
    k: usize,
    min_lead: u32,
    network: mr_codec::api::Network,
    tip: refugium_node::node::Tip,
    api: &dyn AddressApi,
) -> FirstEpoch {
    let (Ok(height), Ok(time)) = (u32::try_from(tip.blocks), u32::try_from(tip.mediantime)) else {
        return FirstEpoch::Refused(refugium_words::balance::THE_TIP_IS_OUT_OF_RANGE.to_owned());
    };
    let req = mr_codec::api::FirstReceivableEpochRequest {
        card: card.to_vec(),
        shape: (k > 0).then_some(k),
        tip: mr_codec::api::TipRequest {
            height,
            time,
            accept_tip: false,
        },
        min_lead,
        ..Default::default()
    };
    let mut io = mr_codec::api::ScriptedIo::new("");
    api.first_receivable_epoch(req, network, &mut io)
}
