//! The Open walk's OP-ADDR address (spec 3.3.3, RW-2 gap 2a): while mr-gui is connected, the first
//! address of a refuge comes from the node and epoch path the old step 9 used: a node job asks mr
//! whether wallet (k, e) is still the first receivable one at the online tip, then hands out its
//! index 0 address and checks it against Bitcoin Core's own derivation. Without a node nothing is
//! asked and OP-ADDR shows a reason line with Back and Skip only (fail closed).

use mr_codec::api::ScriptedIo;
use refugium_node::core::{Core, Method};
use refugium_node::identity::Identity;
use refugium_node::job::{JobEnd, JobKind, JobRun};
use refugium_node::node::{Clock, Node, NodeState, Ticket};
use serde_json::{Value, json};

use super::CreateModel;
use super::texts::FIRST_ADDRESS_TOO_CLOSE;
use crate::balance::receive;
use crate::balance::{AddressApi, FirstEpoch, disagree_for, no_member_for};
use crate::mr_panel::Shown;
use crate::restore::check::{Inputs, RestoreApi};
use crate::wizard::texts::fill;

/// OP-ADDR without a node: the address cannot be shown, so it cannot be compared.
pub const OP_ADDR_NO_NODE: &str = refugium_words::create::CONNECT_TO_YOUR_NODE_TO_SEE;

/// OP-ADDR while the node is connected but the address is not read yet.
pub const OP_ADDR_WAITING: &str = refugium_words::create::READING_THIS_ADDRESS_FROM_YOUR_NODE;

/// Why a step stopped the job.
enum Halt {
    /// An outcome of its own.
    Line(String),
    /// The first epoch that still hands out an address is this later one, and the line that says so.
    Later(u64, String),
    /// A reply ended it.
    Reply,
}

/// A walk address job, started.
#[derive(Debug)]
pub struct WalkAddressCall {
    ticket: Ticket,
    inputs: Inputs,
    k: usize,
    e: u64,
    name: String,
    stamp: Stamp,
    digest: String,
}

/// Whose first address a job reads: nothing else takes its result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Stamp {
    /// Create's wallet, in one state of its inputs.
    Create(Identity),
    /// Restore's inputs, by the model's count of their changes: a window has one Restore model.
    Restore(u64),
}

impl WalkAddressCall {
    /// A restored wallet's job: refuge 0 at R5's epoch `epoch` over its own inputs (MOH R5, W4).
    pub(crate) fn for_wallet(
        ticket: Ticket,
        inputs: Inputs,
        name: String,
        generation: u64,
        epoch: u64,
    ) -> WalkAddressCall {
        WalkAddressCall {
            ticket,
            inputs,
            k: 0,
            e: epoch,
            name,
            stamp: Stamp::Restore(generation),
            digest: String::new(),
        }
    }

    /// The values the job uses ("Which values a job uses").
    pub fn values(&self) -> &refugium_node::node::NodeValues {
        self.ticket.values()
    }

    /// A job that never ran (its thread could not start): the lock is given back.
    pub fn abandon(self, node: &mut Node) {
        node.abandon(self.ticket);
    }
}

/// A walk address job, ended.
#[derive(Debug)]
pub struct WalkAddressDone {
    ticket: Ticket,
    end: JobEnd,
    /// The address, or the line to show in its place; `None` when a reply ended the job.
    result: Option<Result<String, String>>,
    /// The later epoch the wallet has moved to, when that is why there is no address.
    later: Option<u64>,
    k: usize,
    e: u64,
    stamp: Stamp,
    digest: String,
}

impl WalkAddressDone {
    /// The node takes the job's end; whose it is and the address or line come back.
    pub(crate) fn settle(self, node: &mut Node) -> (Stamp, Option<Result<String, String>>) {
        node.finish_job(self.ticket, self.end);
        (self.stamp, self.result)
    }
}

/// Run the job (on a thread the caller gives `STACK_BYTES` of stack).
pub fn run_walk_address(
    call: WalkAddressCall,
    core: &mut dyn Core,
    clock: &dyn Clock,
    api: &dyn AddressApi,
    export: &dyn RestoreApi,
) -> WalkAddressDone {
    let WalkAddressCall {
        ticket,
        inputs,
        k,
        e,
        name,
        stamp,
        digest,
    } = call;
    let mut job = JobRun::new(&ticket, core, clock);
    let ready = crate::restore::check::prepared(inputs, crate::restore::session_network())
        .map_err(Halt::Line);
    let (result, later) =
        match ready.and_then(|inputs| steps(&inputs, (k, e), &name, &mut job, api, export)) {
            Ok(a) => (Some(Ok(a)), None),
            Err(Halt::Line(l)) => (Some(Err(l)), None),
            Err(Halt::Later(first, l)) => (Some(Err(l)), Some(first)),
            Err(Halt::Reply) => (None, None),
        };
    let end = job.end();
    WalkAddressDone {
        ticket,
        end,
        result,
        later,
        k,
        e,
        stamp,
        digest,
    }
}

fn shown_line(s: &Shown) -> String {
    s.lead().first().cloned().unwrap_or_default()
}

fn steps(
    inputs: &Inputs,
    (k, e): (usize, u64),
    name: &str,
    job: &mut JobRun<'_>,
    api: &dyn AddressApi,
    export: &dyn RestoreApi,
) -> Result<String, Halt> {
    job.call(None, Method::GetBlockchainInfo, vec![])
        .map_err(|_| Halt::Reply)?;
    let tip = job
        .tip()
        .ok_or(Halt::Line(crate::balance::read::unreadable_text(
            Method::GetBlockchainInfo,
        )))?;
    match crate::balance::first_epoch(
        &inputs.card,
        k,
        180,
        crate::restore::session_network(),
        tip,
        api,
    ) {
        FirstEpoch::Epoch(first) if first > e => {
            let line = fill(
                FIRST_ADDRESS_TOO_CLOSE,
                &[
                    ("<H>", &tip.blocks.to_string()),
                    ("<date>", &super::approve::human_date(tip.mediantime)),
                ],
            );
            return Err(Halt::Later(first, line));
        }
        FirstEpoch::Epoch(_) => {}
        FirstEpoch::None => {
            return Err(Halt::Line(crate::wallet::texts::none_receivable(name)));
        }
        FirstEpoch::Refused(line) => return Err(Halt::Line(line)),
    }
    let mut io = ScriptedIo::new("");
    let o = export.export(
        inputs.export_request(tip),
        crate::restore::session_network(),
        &mut io,
    );
    let code = o.code();
    let shown = Shown::of(&o, &io);
    let descriptors = match o.result {
        Ok((0, d)) if code == 0 => d,
        _ => return Err(Halt::Line(shown_line(&shown))),
    };
    let r = crate::wallet::wallet_descriptor(&descriptors, k, e)
        .ok_or_else(|| Halt::Line(no_member_for(name)))?;
    let raw = job
        .call(
            None,
            Method::DeriveAddresses,
            vec![json!(r.descriptor), json!([0, 0])],
        )
        .map_err(|_| Halt::Reply)?;
    let core_address = serde_json::from_str::<Value>(raw.get())
        .ok()
        .and_then(|v| v.get(0).and_then(Value::as_str).map(str::to_owned))
        .ok_or(Halt::Line(crate::balance::read::unreadable_text(
            Method::DeriveAddresses,
        )))?;
    let req = receive::request(inputs, (k, e), 0, tip, false).ok_or(Halt::Line(
        crate::balance::read::unreadable_text(Method::GetBlockchainInfo),
    ))?;
    let mut io = ScriptedIo::new("");
    let o = api.address(req, crate::restore::session_network(), &mut io);
    let shown = Shown::of(&o, &io);
    let code = o.code();
    match (code, o.result.ok().and_then(|(_, a)| a)) {
        (0, Some(a)) if a == core_address => Ok(a),
        (0, _) => Err(Halt::Line(disagree_for(name, 0))),
        _ => Err(Halt::Line(shown_line(&shown))),
    }
}

impl CreateModel {
    /// The refuge whose address is wanted now: the walk stands inside a seed's OP-ADDR screen for
    /// it (`refuge`), mr-gui is connected, and neither the address nor a line for it is held.
    pub fn walk_address_due(&self, refuge: usize, node: &Node) -> bool {
        let Some(w) = self.walk() else {
            return false;
        };
        let Some(r) = w.input().refuges.get(refuge) else {
            return false;
        };
        w.input().connected
            && r.first_address.is_empty()
            && !w.has_address_line(refuge)
            && node.state() == &NodeState::Synced
            && node.running().is_none()
    }

    /// Start the job for the refuge at this index.
    pub fn begin_walk_address(
        &mut self,
        node: &mut Node,
        refuge: usize,
    ) -> Option<WalkAddressCall> {
        if !self.walk_address_due(refuge, node) {
            return None;
        }
        let e = self.walk()?.input().refuges.get(refuge)?.epoch;
        let name = self.walk()?.input().refuges.get(refuge)?.name.clone();
        let src = self.finish_source()?;
        let held = super::finish::held_inputs(&src).ok()?;
        let digest = held.digest.clone();
        let inputs = Inputs {
            card: held.card,
            digest: Some(held.digest),
            keys: held.plates,
            seat_checks: held
                .seat_checks
                .iter()
                .filter_map(|s| mr_codec::seatcheck::parse(s).ok())
                .collect(),
        };
        let ticket = node
            .begin_job_as(
                JobKind::ReceiveRead,
                refugium_words::create::SHOW_THE_FIRST_ADDRESS,
            )
            .ok()?;
        Some(WalkAddressCall {
            ticket,
            inputs,
            k: refuge,
            e,
            name,
            stamp: Stamp::Create(self.generation.clone()),
            digest,
        })
    }

    /// A walk address job ended: the node takes its end, the walk its address or the line.
    pub fn finish_walk_address(&mut self, node: &mut Node, done: WalkAddressDone) {
        let WalkAddressDone {
            ticket,
            end,
            result,
            later,
            k,
            e,
            stamp,
            digest,
        } = done;
        node.finish_job(ticket, end);
        if stamp != Stamp::Create(self.generation.clone()) {
            return;
        }
        if self.minted.as_ref().is_none_or(|m| m.view.digest != digest) {
            return;
        }
        let Some(w) = self.walk_mut() else { return };
        if w.input().refuges.get(k).is_none_or(|r| r.epoch != e) {
            return;
        }
        if let Some(first) = later {
            w.move_to_epoch(k, first);
            return;
        }
        match result {
            Some(Ok(address)) => w.set_first_address(k, &address),
            Some(Err(line)) => w.set_address_line(k, &line),
            None => {}
        }
    }
}
