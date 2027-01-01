//! A Receive read (UI §12.2 "Receive"; §4.2.1 jobs table): a job whose
//! calls are `getblockchaininfo` (the tip; checks 5 to 7, row R14), then
//! `api::first_receivable_epoch` for the wallet's refuge at that tip (an
//! epoch other than the wallet's ends the read with no hand-out asked for;
//! when that epoch differs from the held one, the same call at `min_lead` 0
//! (o) is also asked at that tip, and the model holds d, o and the tip),
//! `deriveaddresses` and `getreceivedbyaddress` for each index from 0, then
//! `api::address` at that tip. The caller chooses the refuge and epoch;
//! the receive member uses slot zero. It runs on a thread the caller gives
//! `mr_codec::par::STACK_BYTES` of stack (§4.1.1 "Calling convention"); the
//! model takes the result back ([`super::BalanceModel::finish_receive`]).

use mr_codec::api::{
    self, AddressRequest, FirstReceivableEpochRequest, Io, Network, Outcome as MrOutcome,
    ScriptedIo, TipRequest, WatchDescriptor,
};
use refugium_node::core::{Core, Method};
use refugium_node::job::{JobEnd, JobRun};
use refugium_node::node::{Clock, Node, NodeValues, Ticket, Tip};
use serde_json::{Value, json};

use super::amount::sats;
use crate::epoch::LEAD_DAYS;
use crate::mr_panel::Shown;
use crate::restore::WatchStamp;
use crate::restore::check::{Inputs, mr_network};

/// Item 2: the indices searched, 0 to 999 (MD23-8).
pub const LAST_INDEX: u32 = 999;

/// R's label begins so (item 1).
pub const MEMBER_00_PREFIX: &str = "member (0, 0) ";

/// `api::address`, as Receive calls it: the real call in the app, a
/// recording or constructing stand-in in tests.
pub trait AddressApi: Send + Sync {
    /// Whole input weights for this specific wallet member. Unsupported calls fail closed.
    fn input_weights(
        &self,
        card: Vec<String>,
        shape: usize,
        epoch: u64,
        slot: usize,
        network: Network,
    ) -> Result<Vec<api::InputWeight>, String> {
        let _ = (card, shape, epoch, slot, network);
        Err(String::new())
    }

    /// One `api::address` call.
    fn address(
        &self,
        req: AddressRequest,
        network: Network,
        io: &mut dyn Io,
    ) -> MrOutcome<Option<String>>;

    /// One `api::first_receivable_epoch` call, as the typed answer of the screens plan's
    /// epoch seam. A stand-in that does not override it answers "refused" (fails closed).
    fn first_receivable_epoch(
        &self,
        req: FirstReceivableEpochRequest,
        network: Network,
        io: &mut dyn Io,
    ) -> FirstEpoch {
        let _ = (req, network, io);
        FirstEpoch::Refused(String::new())
    }
}

/// The typed answer of the epoch seam (plan "Test seams"): an epoch, none (mr answered
/// with no epoch receivable), or refused (mr's failure line).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FirstEpoch {
    /// The epoch mr answered.
    Epoch(u64),
    /// mr answered with no epoch receivable.
    None,
    /// mr refused: its failure line.
    Refused(String),
}

/// The real `mr_codec::api::address`.
#[derive(Clone, Copy, Debug, Default)]
pub struct RealAddressApi;

impl AddressApi for RealAddressApi {
    fn input_weights(
        &self,
        card: Vec<String>,
        shape: usize,
        epoch: u64,
        slot: usize,
        network: Network,
    ) -> Result<Vec<api::InputWeight>, String> {
        api::input_weights(card, Some(shape), epoch, slot, network).map_err(|e| e.message)
    }
    fn first_receivable_epoch(
        &self,
        req: FirstReceivableEpochRequest,
        network: Network,
        io: &mut dyn Io,
    ) -> FirstEpoch {
        let o = api::first_receivable_epoch(req, network, io);
        match &o.result {
            Ok((_, Some(e))) => FirstEpoch::Epoch(*e),
            Ok((_, None)) => FirstEpoch::None,
            Err(_) => {
                // mr's failure line: the last line of what it prints, `mr: <message>`.
                let text = o.stderr();
                let line = text.trim_end().lines().last().unwrap_or_default();
                FirstEpoch::Refused(line.to_owned())
            }
        }
    }

    fn address(
        &self,
        req: AddressRequest,
        network: Network,
        io: &mut dyn Io,
    ) -> MrOutcome<Option<String>> {
        api::address(req, network, io)
    }
}

/// Item 1: R, the first `WatchDescriptor` (export order) whose label begins
/// `member (0, 0) ` and whose `change` is false (PMD-7a: shape 0's on a
/// card with several shapes).
pub fn receive_descriptor(descs: &[WatchDescriptor]) -> Option<&WatchDescriptor> {
    descs
        .iter()
        .find(|w| !w.change && w.label.starts_with(MEMBER_00_PREFIX))
}

/// W2-10 "Receive": the warnings above the address of a Receive read of `card` (its
/// strings), from the saved minted Create items of the open file `body` that hold the
/// same card, in file order. An item whose draft record does not read, or stands there twice, gives
/// one line that says so: no line would say that its plates were checked. So does an item with
/// two card texts, one of them this card's.
pub fn receive_warnings(body: &crate::saveload::format::Body, card: &[String]) -> Vec<String> {
    use crate::create::CreateModel;
    use crate::saveload::format::{KIND_CARD_TEXT, KIND_CREATE_DRAFT};
    let same = |text: &[u8]| {
        let text = String::from_utf8_lossy(text);
        let lines: Vec<&str> = text
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .collect();
        let want: Vec<&str> = card
            .iter()
            .map(|l| l.trim())
            .filter(|l| !l.is_empty())
            .collect();
        !lines.is_empty() && lines == want
    };
    let mut out = Vec::new();
    for item in body.items.iter().filter(|i| i.kind == 3) {
        let one = |kind: u16| {
            let mut all = item.records.iter().filter(|r| r.kind == kind);
            let first = all.next()?;
            all.next().is_none().then_some(first)
        };
        let Some(text) = one(KIND_CARD_TEXT) else {
            // Two card texts: the item does not say which card it is, and one of them is this one.
            let mut texts = item.records.iter().filter(|r| r.kind == KIND_CARD_TEXT);
            if texts.any(|r| same(&r.data)) {
                out.push(refugium_words::balance::RECEIVE_SETUP_UNREAD_TEXT.to_owned());
            }
            continue;
        };
        let any = item.records.iter().any(|r| r.kind == KIND_CREATE_DRAFT);
        if !same(&text.data) || !any {
            continue;
        }
        let mut m = CreateModel::new();
        match one(KIND_CREATE_DRAFT) {
            Some(draft) if m.from_draft(&draft.data) => out.extend(m.receive_plate_warnings()),
            _ => out.push(refugium_words::balance::RECEIVE_SETUP_UNREAD_TEXT.to_owned()),
        }
    }
    out
}

/// What holds "Receive" of `card` off (E18, flag true) or only shows E17's line (flag false), by
/// the kits record of a saved Create item of the open file: the line, when an item holds the card with a `0x0011` record and no kit page there is
/// made and checked (the saved-work line, which names the way to Kits: this window's Create does
/// not hold the card). A record that does not read holds Receive off too (fail closed).
pub fn receive_gate(
    body: &crate::saveload::format::Body,
    card: &[String],
) -> Option<(bool, String)> {
    use crate::saveload::format::{KIND_BACKUP_STATUS, KIND_CARD_TEXT};
    let lines = |t: &str| -> Vec<String> {
        t.lines()
            .map(|l| l.trim().to_owned())
            .filter(|l| !l.is_empty())
            .collect()
    };
    let want = lines(&card.join("\n"));
    if want.is_empty() {
        return None;
    }
    for item in body.items.iter().filter(|i| i.kind == 3) {
        let Some(text) = item.records.iter().find(|r| r.kind == KIND_CARD_TEXT) else {
            continue;
        };
        if lines(&String::from_utf8_lossy(&text.data)) != want {
            continue;
        }
        let Some(rec) = item.records.iter().find(|r| r.kind == KIND_BACKUP_STATUS) else {
            continue;
        };
        let held = crate::create::a10::KitsStatus::from_bytes(&rec.data);
        match held {
            Some(k) if k.any_checked() && k.all_packed() => {}
            Some(k) if k.any_checked() => {
                return Some((false, crate::create::k2::E17_LINE.to_owned()));
            }
            _ => return Some((true, crate::create::k2::E18_SAVED_RECEIVE_LINE.to_owned())),
        }
    }
    None
}

/// The limit on Receive of `card` at refuge `refuge`, from the saved Create items of the open
/// file `body` that hold the same card (spec 3.3.8, D8, D9): the note of the first item whose
/// walk still limits it. `None` when no item holds the card, when an item has no walk at all
/// (made before the walk existed), or when every walk has lifted the limit. An item whose walk
/// records do not read, or only one of them, limits it with [`ReceiveNote::closed`].
pub fn receive_limit(
    body: &crate::saveload::format::Body,
    card: &[String],
    refuge: usize,
    epoch: u64,
) -> Option<crate::create::walk::ReceiveNote> {
    use crate::create::walk::{ReceiveNote, Walk, WalkInput, WalkRecord};
    use crate::saveload::format::{
        KIND_CARD_TEXT, KIND_CREATE_DRAFT, KIND_WALK_INPUT, KIND_WALK_RECORD,
    };
    let lines = |t: &str| -> Vec<String> {
        t.lines()
            .map(|l| l.trim().to_owned())
            .filter(|l| !l.is_empty())
            .collect()
    };
    let want = lines(&card.join("\n"));
    if want.is_empty() {
        return None;
    }
    let mut other = None;
    let mut checked_here = false;
    for item in body.items.iter().filter(|i| i.kind == 3) {
        let one = |kind: u16| {
            let mut all = item.records.iter().filter(|r| r.kind == kind);
            let first = all.next()?;
            all.next().is_none().then_some(first)
        };
        let any = |kind: u16| item.records.iter().any(|r| r.kind == kind);
        let has_walk = any(KIND_WALK_INPUT) || any(KIND_WALK_RECORD);
        let (Some(text), Some(_)) = (one(KIND_CARD_TEXT), one(KIND_CREATE_DRAFT)) else {
            // An item with a walk whose card or draft record is missing or duplicated cannot
            // be told apart from this card's item: fail closed.
            if has_walk {
                return Some(ReceiveNote::closed());
            }
            continue;
        };
        if lines(&String::from_utf8_lossy(&text.data)) != want {
            continue;
        }
        if !has_walk {
            continue;
        }
        let walk = one(KIND_WALK_INPUT)
            .zip(one(KIND_WALK_RECORD))
            .and_then(|(i, r)| {
                Some(Walk::resume(
                    WalkInput::from_bytes(&i.data)?,
                    WalkRecord::from_bytes(&r.data)?,
                ))
            });
        let Some(w) = walk else {
            return Some(ReceiveNote::closed());
        };
        match w.limit_note(refuge, epoch) {
            None => checked_here = true,
            Some(n) if n.condition == crate::create::walk::RcvCondition::OtherWallet => {
                other.get_or_insert(n);
            }
            Some(n) => return Some(n),
        }
    }
    if checked_here { None } else { other }
}

/// What started a Receive read (SP-7: row R14 names the starting button).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReceiveStart {
    /// A Recheck balance press on a wallet that shows an address.
    Recheck,
    /// T-RH-02, the Receive button.
    ShowNext,
}

/// A Receive read, started.
#[derive(Debug)]
pub struct ReceiveCall {
    pub(crate) ticket: Ticket,
    pub(crate) wallet: String,
    pub(crate) r: Option<WatchDescriptor>,
    pub(crate) inputs: Inputs,
    pub(crate) stamp: WatchStamp,
    /// The wallet (k, e) the read hands out for (SP-9).
    pub(crate) target: (usize, u64),
    /// `<W>`: "<R>, <E>".
    pub(crate) name: String,
    /// `<R>`: refuge k's name.
    pub(crate) refuge: String,
    /// Refuge k's held d(k) when the read began (SP-7); `None` without one.
    pub(crate) held: Option<FirstEpoch>,
    pub(crate) held_o: Option<FirstEpoch>,
    pub(crate) ack: Option<crate::epoch::Kind>,
    /// The walk's limit holds for this refuge (spec 3.3.8): the read hands out index 0 only.
    pub(crate) pinned: bool,
}

impl ReceiveCall {
    /// The refuge's limit holds (D8, D9): the read hands out address index 0 only, whether
    /// or not it has been paid to.
    pub fn pin_first(&mut self) {
        self.pinned = true;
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

/// How a Receive read ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Outcome {
    /// PMD-7b: no R; no call was made.
    NoMember,
    /// Every path is beyond the representable horizon.
    NeverOpens,
    /// Item 2: every index 0 to 999 has received a payment.
    NoUnused,
    /// Item 4: mr's value equals Core's address.
    Ready {
        address: String,
        index: u32,
        shown: Shown,
    },
    /// Item 4: different, or no value with code 0.
    Disagree { index: u32, shown: Shown },
    /// Item 4: a refusal (1 to 63), usage (64) or internal (101 or any other code).
    Refused { shown: Shown },
    /// No classification possible at this tip.
    DepositRefused { refuge: String, line: String },
    /// No address requested. Consent must match the new classification.
    NeedsTick {
        name: String,
        kind: crate::epoch::Kind,
    },
    /// A reply ended it: the reply is in the job's end.
    Ended,
    /// A result the read cannot use (as [`super::read`]'s).
    Unreadable(Method),
}

/// A Receive read, ended, for [`super::BalanceModel::finish_receive`].
#[derive(Debug)]
pub struct ReceiveDone {
    pub(crate) ticket: Ticket,
    pub(crate) end: JobEnd,
    pub(crate) outcome: Outcome,
    pub(crate) stamp: WatchStamp,
    pub(crate) target: (usize, u64),
    pub(crate) name: String,
    /// d(k), o(k) and the tip this read asked them at, when its d(k) was not the held one
    /// (Brian 2026-11-28): they replace refuge k's held values, as a Continue's do (SP-7).
    pub(crate) values: Option<(FirstEpoch, FirstEpoch, Tip)>,
}

/// Item 3's request (SP-9): the card, keys and seat checks of §12.1, `epoch` e, `slot` 0, `shape`
/// k (`None` for 0), `index` `i`, `change` false, this read's tip, `guards.min_lead` 180 and
/// `guards.accept_deadline` only for an acknowledged deadline; every other field at its default.
pub(crate) fn request(
    inputs: &Inputs,
    (k, e): (usize, u64),
    index: u32,
    tip: Tip,
    accept_deadline: bool,
) -> Option<AddressRequest> {
    Some(AddressRequest {
        card: inputs.card.clone(),
        epoch: e,
        slot: 0,
        shape: (k > 0).then_some(k),
        guards: mr_codec::api::GuardRequest {
            min_lead: 180,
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
        change: false,
        ..AddressRequest::default()
    })
}

pub(crate) enum Stop {
    Outcome(Outcome),
    Reply,
}

/// While the walk's limit holds: index 0 and Core's address of it, with no payment search.
fn first(r: &WatchDescriptor, job: &mut JobRun<'_>) -> Result<(u32, String), Stop> {
    let raw = job
        .call(
            None,
            Method::DeriveAddresses,
            vec![json!(r.descriptor), json!([0, 0])],
        )
        .map_err(|_| Stop::Reply)?;
    serde_json::from_str::<Value>(raw.get())
        .ok()
        .and_then(|v| v.get(0).and_then(Value::as_str).map(str::to_owned))
        .map(|a| (0, a))
        .ok_or(Stop::Outcome(Outcome::Unreadable(Method::DeriveAddresses)))
}

/// Item 2: the smallest unused index and Core's address of it.
pub(crate) fn unused(
    wallet: &str,
    r: &WatchDescriptor,
    job: &mut JobRun<'_>,
) -> Result<(u32, String), Stop> {
    for i in 0..=LAST_INDEX {
        let raw = job
            .call(
                None,
                Method::DeriveAddresses,
                vec![json!(r.descriptor), json!([i, i])],
            )
            .map_err(|_| Stop::Reply)?;
        let address = serde_json::from_str::<Value>(raw.get())
            .ok()
            .and_then(|v| v.get(0).and_then(Value::as_str).map(str::to_owned))
            .ok_or(Stop::Outcome(Outcome::Unreadable(Method::DeriveAddresses)))?;
        let raw = job
            .call(
                Some(wallet),
                Method::GetReceivedByAddress,
                vec![json!(address), json!(0)],
            )
            .map_err(|_| Stop::Reply)?;
        let received = sats(raw.get()).ok_or(Stop::Outcome(Outcome::Unreadable(
            Method::GetReceivedByAddress,
        )))?;
        if received == 0 {
            return Ok((i, address));
        }
    }
    Err(Stop::Outcome(Outcome::NoUnused))
}

fn calls(
    call: &ReceiveCall,
    r: &WatchDescriptor,
    job: &mut JobRun<'_>,
    api: &dyn AddressApi,
    values: &mut Option<(FirstEpoch, FirstEpoch, Tip)>,
) -> Result<Outcome, Stop> {
    job.call(None, Method::GetBlockchainInfo, vec![])
        .map_err(|_| Stop::Reply)?;
    let tip = job.tip().ok_or(Stop::Outcome(Outcome::Unreadable(
        Method::GetBlockchainInfo,
    )))?;
    // Re-evaluate the chosen wallet at one tip before asking Core for an address.
    let (k, e) = call.target;
    let network = mr_network(call.ticket.network());
    let d = super::read::first_epoch(&call.inputs.card, k, LEAD_DAYS, network, tip, api);
    let changed = call.held.as_ref() != Some(&d);
    let o = if changed || !matches!(d,FirstEpoch::Epoch(x) if x<=e) {
        let o = super::read::first_epoch(&call.inputs.card, k, 0, network, tip, api);
        if changed || call.held_o.as_ref() != Some(&o) || matches!(d, FirstEpoch::Refused(_)) {
            *values = Some((d.clone(), o.clone(), tip));
        }
        o
    } else {
        // The suggestion and later epochs are independent of the zero-lead answer.
        FirstEpoch::None
    };
    if let FirstEpoch::Refused(line) = d {
        return Ok(Outcome::DepositRefused {
            refuge: call.refuge.clone(),
            line,
        });
    }
    if crate::wallet::locked::never_opens(r, tip.blocks, tip.mediantime) {
        return Ok(Outcome::NeverOpens);
    }
    let kind = super::choice::receive_kind(e, &d, &o).ok_or(Stop::Outcome(Outcome::Unreadable(
        Method::GetBlockchainInfo,
    )))?;
    let accept_deadline = super::choice::needs_tick(kind);
    if accept_deadline && call.ack != Some(kind) {
        return Ok(Outcome::NeedsTick {
            name: call.name.clone(),
            kind,
        });
    }
    let (index, core_address) = if call.pinned {
        first(r, job)?
    } else {
        unused(&call.wallet, r, job)?
    };
    let req = request(&call.inputs, call.target, index, tip, accept_deadline).ok_or(
        Stop::Outcome(Outcome::Unreadable(Method::GetBlockchainInfo)),
    )?;
    let mut io = ScriptedIo::new("");
    let o = api.address(req, network, &mut io);
    let shown = Shown::of(&o, &io);
    let code = o.code();
    let value = o.result.ok().and_then(|(_, a)| a);
    Ok(match (code, value) {
        (0, Some(a)) if a == core_address => Outcome::Ready {
            address: a,
            index,
            shown,
        },
        (0, _) => Outcome::Disagree { index, shown },
        _ => Outcome::Refused { shown },
    })
}

/// Run a Receive read (on a `STACK_BYTES` thread): with no R, no call
/// (PMD-7b); otherwise each Core call through "Replies after Connect", then
/// `api::address` with `ScriptedIo::new("")` (§4.1.1 "The `Io`").
pub fn run_receive(
    call: ReceiveCall,
    core: &mut dyn Core,
    clock: &dyn Clock,
    api: &dyn AddressApi,
) -> ReceiveDone {
    let mut values = None;
    let (outcome, end) = match call.r.clone() {
        None => (Outcome::NoMember, JobEnd::default()),
        Some(r) => {
            let mut job = JobRun::new(&call.ticket, core, clock);
            let outcome = match calls(&call, &r, &mut job, api, &mut values) {
                Ok(o) | Err(Stop::Outcome(o)) => o,
                Err(Stop::Reply) => Outcome::Ended,
            };
            (outcome, job.end())
        }
    };
    ReceiveDone {
        stamp: call.stamp,
        ticket: call.ticket,
        end,
        outcome,
        target: call.target,
        name: call.name,
        values,
    }
}
