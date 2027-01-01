//! Continue's Build job of Refresh the wait and Move forward (SP-11): the tip, d(k) and o(k) read
//! again; a changed kind or target stops before any hand-out; otherwise the target wallet's
//! next unused address (Receive's steps 1 to 4) and one PSBT spending the wallet's confirmed
//! outputs to it.

use mr_codec::api::{ScriptedIo, WatchDescriptor};
use refugium_node::core::{Core, Method};
use refugium_node::job::{JobEnd, JobRun};
use refugium_node::node::{Clock, Ticket};

use super::{ActionKind, target_epoch};
use crate::balance::receive::{self, Stop, unused};
use crate::balance::{AddressApi, FirstEpoch, first_epoch};
use crate::epoch::{Kind, LEAD_DAYS, kind_of};
use crate::mr_panel::Shown;
use crate::restore::check::{Inputs, mr_network};
use crate::send::build::{Built, SweepStop, fund_set, move_set, sweep};
use crate::variants::{AckInput, AckKind, ack_kind, move_in_kind};
use crate::wallet::Coin;

/// A Continue, started: the lock it holds and every value it uses.
#[derive(Debug)]
pub struct ActionCall {
    pub(crate) ticket: Ticket,
    pub(crate) wallet: String,
    pub(crate) descriptors: Vec<WatchDescriptor>,
    pub(crate) inputs: Inputs,
    pub(crate) kind: ActionKind,
    /// The wallet (k, e) the action runs on.
    pub(crate) at: (usize, u64),
    /// [`super::ActionModel`]'s opening count when Continue was pressed.
    pub(crate) opened: u64,
    /// The run whose wallet it is for: a Continue that ends after another wallet was opened
    /// changes nothing there.
    pub(crate) stamp: crate::restore::WatchStamp,
    /// The kind of wallet (k, e) and the target epoch step 1 was drawn for.
    pub(crate) held_kind: Option<Kind>,
    /// The Refresh review warned that the heirs can spend immediately.
    pub(crate) held_immediate: bool,
    pub(crate) held_target: Option<u64>,
    /// The descriptors of the wallet's member (both chains).
    pub(crate) from: Vec<String>,
    /// Refuge k's name, for the states' wallet name.
    pub(crate) refuge: String,
    /// Fee rate in thousandths of a sat/vB.
    pub(crate) fee: u64,
    /// What a move-in's Continue compares with step 1 (VM-7).
    pub(crate) move_in: Option<MoveInCall>,
}

/// What the move-in's step 1 held, for Continue to compare (VM-7 steps 2 and 3).
#[derive(Debug)]
pub(crate) struct MoveInCall {
    /// The block step 1 drew.
    pub(crate) held_ack: AckKind,
    /// The move set step 1 was drawn for, as (txid, vout), sorted.
    pub(crate) held_set: Vec<(String, u64)>,
    /// The variant's and wallet (k, e)'s receive labels.
    pub(crate) v_label: String,
    pub(crate) m_label: String,
    /// The variant's confirmed outputs as (satoshis, the height of the block that confirmed it).
    pub(crate) coins: Vec<(u64, u64)>,
}

/// One output of the move set, as `listunspent` gave it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct MoveCoin {
    pub(crate) sats: u64,
    pub(crate) confirmations: u64,
    pub(crate) outpoint: (String, u64),
}

impl ActionCall {
    /// The values the job uses ("Which values a job uses").
    pub fn values(&self) -> &refugium_node::node::NodeValues {
        self.ticket.values()
    }

    /// A Continue that never ran (its thread could not start): the lock is given back.
    pub fn abandon(self, node: &mut refugium_node::node::Node) {
        node.abandon(self.ticket);
    }
}

/// How a Continue ended.
#[derive(Debug)]
pub(crate) enum Outcome {
    /// No open path with a known weight.
    NoWeight(String),
    /// The PSBT, built and decoded, mr's panel of the hand-out and the target wallet's name.
    Built(Box<Built>, Shown, String),
    /// The kind of wallet (k, e), or the target, differs from what step 1 showed.
    Changed,
    /// The action is off now (d(k) refused, or a Move forward with no target).
    Off,
    /// No receive descriptor of the target wallet.
    NoMember { name: String },
    /// Every index 0 to 999 of the target has received a payment.
    NoUnused { name: String },
    /// mr's value differs from Core's address, or code 0 with no value.
    Disagree {
        index: u32,
        shown: Shown,
        name: String,
    },
    /// `api::address` gave any code but 0 (a refusal, usage or internal).
    Refused { shown: Shown },
    /// A reply ended it: the reply is in the job's end.
    Ended,
    /// A result the job cannot use.
    Unreadable(Method),
    /// The move-in's move set differs from step 1's: the new set.
    SetChanged(Vec<MoveCoin>),
    /// The move-in's move set is empty.
    EmptySet,
    /// The decoded PSBT does not spend exactly the set (the move set, or the swept outputs) to
    /// one output at the target.
    Mismatch,
}

/// A Continue, ended.
#[derive(Debug)]
pub struct ActionDone {
    pub(crate) ticket: Ticket,
    pub(crate) end: JobEnd,
    pub(crate) outcome: Outcome,
    /// d(k), o(k) and the tip it read, once it got that far.
    pub(crate) values: Option<(FirstEpoch, FirstEpoch, refugium_node::node::Tip)>,
    pub(crate) at: (usize, u64),
    /// [`ActionCall`]'s `opened`.
    pub(crate) opened: u64,
    /// [`ActionCall`]'s `stamp`.
    pub(crate) stamp: crate::restore::WatchStamp,
}

fn calls(
    call: &ActionCall,
    job: &mut JobRun<'_>,
    api: &dyn AddressApi,
    values: &mut Option<(FirstEpoch, FirstEpoch, refugium_node::node::Tip)>,
) -> Result<Outcome, Stop> {
    if let (ActionKind::MoveIn { .. }, Some(mi)) = (call.kind, call.move_in.as_ref()) {
        return calls_move_in(call, mi, job, api, values);
    }
    let unreadable = |m: Method| Stop::Outcome(receive::Outcome::Unreadable(m));
    job.call(None, Method::GetBlockchainInfo, vec![])
        .map_err(|_| Stop::Reply)?;
    let tip = job.tip().ok_or(unreadable(Method::GetBlockchainInfo))?;
    let (k, e) = call.at;
    let network = mr_network(call.ticket.network());
    let card = &call.inputs.card;
    let d = first_epoch(card, k, LEAD_DAYS, network, tip, api);
    let o = first_epoch(card, k, 0, network, tip, api);
    *values = Some((d.clone(), o.clone(), tip));
    let kind = kind_of(e, &d, &o);
    let target = target_epoch(call.kind, e, &d);
    let off = match call.kind {
        ActionKind::Refresh => kind.is_none(),
        ActionKind::Move => target.is_none(),
        ActionKind::MoveIn { .. } => false,
    };
    if off {
        return Ok(Outcome::Off);
    }
    let changed = match call.kind {
        ActionKind::Refresh => {
            let immediate = crate::wallet::wallet_descriptor(&call.descriptors, k, e)
                .and_then(|desc| crate::wallet::read_label(&desc.label))
                .is_some_and(|r| r.independent_path_open(tip.blocks, tip.mediantime));
            kind != call.held_kind || immediate != call.held_immediate
        }
        ActionKind::Move => target != call.held_target,
        ActionKind::MoveIn { .. } => false,
    };
    if changed {
        return Ok(Outcome::Changed);
    }
    let t = target.ok_or(unreadable(Method::GetBlockchainInfo))?;
    let name = crate::balance::wallet_name(&call.refuge, t);
    let tap = match crate::send::taproot::weights(
        api,
        &call.inputs.card,
        &call.descriptors,
        &call.from,
        network,
        0,
        0,
    ) {
        Ok(t) => t,
        Err(e) => return Ok(Outcome::NoWeight(e)),
    };
    let Some(r) = crate::wallet::wallet_descriptor(&call.descriptors, k, t) else {
        return Ok(Outcome::NoMember { name });
    };
    let (index, core_address) = match unused(&call.wallet, r, job) {
        Ok(x) => x,
        Err(Stop::Outcome(receive::Outcome::NoUnused)) => {
            return Ok(Outcome::NoUnused { name });
        }
        Err(s) => return Err(s),
    };
    // The deadline is accepted only for an epoch whose deadline the holder acknowledged.
    let accept_deadline =
        call.kind == ActionKind::Refresh && matches!(kind, Some(Kind::Open | Kind::InsideLead));
    let req = receive::request(&call.inputs, (k, t), index, tip, accept_deadline)
        .ok_or(unreadable(Method::GetBlockchainInfo))?;
    let mut io = ScriptedIo::new("");
    let out = api.address(req, network, &mut io);
    let shown = Shown::of(&out, &io);
    let code = out.code();
    let value = out.result.ok().and_then(|(_, a)| a);
    let address = match (code, value) {
        (0, Some(a)) if a == core_address => a,
        (0, _) => {
            return Ok(Outcome::Disagree { index, shown, name });
        }
        _ => return Ok(Outcome::Refused { shown }),
    };
    match sweep(job, &call.wallet, &call.from, &address, call.fee, tap) {
        // The move-in's check (bug hunt 2026-11-25 wallet#3): exactly the swept outputs, all
        // to the one address mr and Core agreed on.
        Ok(b) if b.sweeps_to(&address) => Ok(Outcome::Built(Box::new(b), shown, name)),
        Ok(_) => Ok(Outcome::Mismatch),
        Err(SweepStop::Mismatch) => Ok(Outcome::Mismatch),
        Err(SweepStop::Reply) => Err(Stop::Reply),
        Err(SweepStop::Unreadable(m)) => Ok(Outcome::Unreadable(m)),
    }
}

/// The move-in's Continue (VM-7): the tip, d(k) and o(k) and the block compared; the move set
/// compared; the target address; one PSBT over exactly the move set, decoded and checked.
fn calls_move_in(
    call: &ActionCall,
    mi: &MoveInCall,
    job: &mut JobRun<'_>,
    api: &dyn AddressApi,
    values: &mut Option<(FirstEpoch, FirstEpoch, refugium_node::node::Tip)>,
) -> Result<Outcome, Stop> {
    let unreadable = |m: Method| Stop::Outcome(receive::Outcome::Unreadable(m));
    job.call(None, Method::GetBlockchainInfo, vec![])
        .map_err(|_| Stop::Reply)?;
    let tip = job.tip().ok_or(unreadable(Method::GetBlockchainInfo))?;
    let (k, e) = call.at;
    let network = mr_network(call.ticket.network());
    let card = &call.inputs.card;
    let d = first_epoch(card, k, LEAD_DAYS, network, tip, api);
    let o = first_epoch(card, k, 0, network, tip, api);
    *values = Some((d.clone(), o.clone(), tip));
    let Some(kind) = move_in_kind(e, &d, &o) else {
        return Ok(Outcome::Off);
    };
    // The coins' confirmations at this tip: the block they were confirmed in is fixed.
    let coins: Vec<Coin> = mi
        .coins
        .iter()
        .map(|(sats, at)| Coin {
            before: None,
            sats: *sats,
            confirmations: (tip.blocks + 1).saturating_sub(*at),
            block_time: None,
            change: false,
            from_me: None,
        })
        .collect();
    let ack = ack_kind(&AckInput {
        kind: Some(kind),
        m_label: &mi.m_label,
        v_label: &mi.v_label,
        blocks: tip.blocks,
        mediantime: tip.mediantime,
        coins: &coins,
    });
    if ack != mi.held_ack {
        return Ok(Outcome::Changed);
    }
    let name = crate::balance::wallet_name(&call.refuge, e);
    let set = match move_set(job, &call.wallet, &call.from) {
        Ok(s) => s,
        Err(SweepStop::Mismatch) => return Ok(Outcome::Mismatch),
        Err(SweepStop::Reply) => return Err(Stop::Reply),
        Err(SweepStop::Unreadable(m)) => return Ok(Outcome::Unreadable(m)),
    };
    if set.is_empty() {
        return Ok(Outcome::EmptySet);
    }
    let mut now: Vec<(String, u64)> = set.iter().map(|o| (o.txid.clone(), o.vout)).collect();
    now.sort();
    if now != mi.held_set {
        return Ok(Outcome::SetChanged(
            set.iter()
                .map(|o| MoveCoin {
                    sats: o.sats,
                    confirmations: o.confirmations,
                    outpoint: (o.txid.clone(), o.vout),
                })
                .collect(),
        ));
    }
    let tap = match crate::send::taproot::weights(
        api,
        &call.inputs.card,
        &call.descriptors,
        &call.from,
        network,
        0,
        0,
    ) {
        Ok(t) => t,
        Err(e) => return Ok(Outcome::NoWeight(e)),
    };
    let Some(r) = crate::wallet::wallet_descriptor(&call.descriptors, k, e) else {
        return Ok(Outcome::NoMember { name });
    };
    let (index, core_address) = match unused(&call.wallet, r, job) {
        Ok(x) => x,
        Err(Stop::Outcome(receive::Outcome::NoUnused)) => {
            return Ok(Outcome::NoUnused { name });
        }
        Err(s) => return Err(s),
    };
    // The deadline is accepted only for an epoch whose block the holder satisfied.
    let accept_deadline = matches!(kind, Kind::Open | Kind::InsideLead);
    let req = receive::request(&call.inputs, (k, e), index, tip, accept_deadline)
        .ok_or(unreadable(Method::GetBlockchainInfo))?;
    let mut io = ScriptedIo::new("");
    let out = api.address(req, network, &mut io);
    let shown = Shown::of(&out, &io);
    let code = out.code();
    let value = out.result.ok().and_then(|(_, a)| a);
    let address = match (code, value) {
        (0, Some(a)) if a == core_address => a,
        (0, _) => {
            return Ok(Outcome::Disagree { index, shown, name });
        }
        _ => return Ok(Outcome::Refused { shown }),
    };
    match fund_set(job, &call.wallet, &set, &address, call.fee, tap) {
        Ok(b) if b.sweeps_to(&address) => Ok(Outcome::Built(Box::new(b), shown, name)),
        Ok(_) => Ok(Outcome::Mismatch),
        Err(SweepStop::Mismatch) => Ok(Outcome::Mismatch),
        Err(SweepStop::Reply) => Err(Stop::Reply),
        Err(SweepStop::Unreadable(m)) => Ok(Outcome::Unreadable(m)),
    }
}

/// Run a Continue (on a `STACK_BYTES` thread): each Core call through "Replies after Connect",
/// `api::first_receivable_epoch` twice, then `api::address` with `ScriptedIo::new("")`.
pub fn run_continue(
    call: ActionCall,
    core: &mut dyn Core,
    clock: &dyn Clock,
    api: &dyn AddressApi,
) -> ActionDone {
    let mut values = None;
    let (outcome, end) = {
        let mut job = JobRun::new(&call.ticket, core, clock);
        let outcome = match calls(&call, &mut job, api, &mut values) {
            Ok(o) => o,
            Err(Stop::Outcome(receive::Outcome::Unreadable(m))) => Outcome::Unreadable(m),
            Err(Stop::Outcome(_)) | Err(Stop::Reply) => Outcome::Ended,
        };
        (outcome, job.end())
    };
    ActionDone {
        ticket: call.ticket,
        end,
        outcome,
        values,
        at: call.at,
        opened: call.opened,
        stamp: call.stamp,
    }
}
