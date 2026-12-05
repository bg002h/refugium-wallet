//! Step 9, First address (C9-7, C9-20 item 8): a node job that asks mr whether wallet (k, e) is
//! still the first receivable one at the online tip, then hands out its first address and checks
//! it against Bitcoin Core's own derivation. Nothing of the result is recorded in the item
//! except the tick (`first_address`).

use mr_codec::api::ScriptedIo;
use refugium_node::core::{Core, Method};
use refugium_node::job::{JobEnd, JobKind, JobRun};
use refugium_node::node::{Clock, Node, NodeState, Ticket};
use serde_json::{Value, json};

use super::texts::*;
use super::{CreateModel, Entry, finish};
use crate::balance::receive;
use crate::balance::{AddressApi, FirstEpoch, disagree_for, no_member_for};
use crate::mr_panel::Shown;
use crate::restore::Gate;
use crate::restore::check::{Inputs, RestoreApi};
use crate::wizard::texts::fill;

/// Why a step stopped the job.
enum Halt {
    /// An outcome of its own.
    Outcome(FirstOutcome),
    /// A reply ended it.
    Reply,
}

/// A first-address job, started.
#[derive(Debug)]
pub struct FirstAddressCall {
    ticket: Ticket,
    inputs: Inputs,
    k: usize,
    e: u64,
    name: String,
    /// The model's generation and the Minted card's digest when the job started (bug hunt
    /// 2026-11-25 wallet#1): a result for another model or card is dropped.
    stamp: Stamp,
}

/// Which model and card a first-address job ran for.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Stamp {
    generation: u64,
    digest: String,
}

impl FirstAddressCall {
    /// The values the job uses ("Which values a job uses").
    pub fn values(&self) -> &refugium_node::node::NodeValues {
        self.ticket.values()
    }

    /// A job that never ran (its thread could not start): the lock is given back.
    pub fn abandon(self, node: &mut Node) {
        node.abandon(self.ticket);
    }
}

/// How the job ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FirstOutcome {
    /// mr's value equals Core's address.
    Ready {
        /// The address.
        address: String,
        /// mr's panel.
        shown: Shown,
    },
    /// mr and Core derived different addresses (T-RH-05).
    Disagree {
        /// mr's panel.
        shown: Shown,
    },
    /// mr listed no receive descriptor for (k, e) (T-RH-06).
    NoDescriptor,
    /// The first receivable epoch at the online tip is after e (T-CE-44).
    TooClose {
        /// The tip's height.
        height: u64,
        /// The tip's median time.
        time: u64,
    },
    /// mr answered that no epoch is receivable.
    EpochNone,
    /// mr refused the epoch request: its failure line.
    EpochRefused(String),
    /// `api::export` was refused.
    ExportRefused {
        /// mr's panel.
        shown: Shown,
    },
    /// `api::address` was refused.
    Refused {
        /// mr's panel.
        shown: Shown,
    },
    /// A reply ended the job (the job's end holds it).
    Ended,
    /// A result the read cannot use.
    Unreadable(Method),
}

/// A first-address job, ended.
#[derive(Debug)]
pub struct FirstAddressDone {
    ticket: Ticket,
    end: JobEnd,
    outcome: FirstOutcome,
    wallet: (usize, u64),
    name: String,
    stamp: Stamp,
}

/// What step 9 keeps of the last job, until a change of e or a new Mint.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FirstShown {
    /// The outcome.
    pub outcome: FirstOutcome,
    /// The wallet the job ran for.
    pub wallet: (usize, u64),
    /// Its `<W>` name.
    pub name: String,
}

/// Step 9's page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FirstAddressView {
    /// T-CE-26.
    pub button_label: &'static str,
    /// The button is enabled.
    pub button_enabled: bool,
    /// Why it is not.
    pub button_reason: Option<String>,
    /// The address, once mr's value equals Core's.
    pub address: Option<String>,
    /// T-CE-32 filled, under the address.
    pub under_address: Option<String>,
    /// T-CE-27 shows (an address shows).
    pub tick_shown: bool,
    /// T-CE-27.
    pub tick_label: &'static str,
    /// The tick is ticked.
    pub ticked: bool,
    /// Copy is enabled (the tick is ticked).
    pub copy_enabled: bool,
    /// T-CE-28, while Copy waits.
    pub copy_reason: Option<&'static str>,
    /// T-CE-44 filled (the epoch is too close).
    pub too_close: Option<String>,
    /// Lines shown with mr's panel: T-RH-05, T-RH-06, mr's failure line or its answer.
    pub lines: Vec<String>,
    /// mr's panel lines, when a call printed any.
    pub panel: Vec<String>,
}

/// Run a first-address job (on a thread the caller gives `STACK_BYTES` of stack).
pub fn run_first_address(
    call: FirstAddressCall,
    core: &mut dyn Core,
    clock: &dyn Clock,
    api: &dyn AddressApi,
    export: &dyn RestoreApi,
) -> FirstAddressDone {
    let FirstAddressCall {
        ticket,
        inputs,
        k,
        e,
        name,
        stamp,
    } = call;
    let mut job = JobRun::new(&ticket, core, clock);
    let outcome = match steps(&inputs, (k, e), &name, &mut job, api, export) {
        Ok(o) | Err(Halt::Outcome(o)) => o,
        Err(Halt::Reply) => FirstOutcome::Ended,
    };
    let end = job.end();
    FirstAddressDone {
        ticket,
        end,
        outcome,
        wallet: (k, e),
        name,
        stamp,
    }
}

fn steps(
    inputs: &Inputs,
    (k, e): (usize, u64),
    name: &str,
    job: &mut JobRun<'_>,
    api: &dyn AddressApi,
    export: &dyn RestoreApi,
) -> Result<FirstOutcome, Halt> {
    let _ = name;
    job.call(None, Method::GetBlockchainInfo, vec![])
        .map_err(|_| Halt::Reply)?;
    let tip = job.tip().ok_or(Halt::Outcome(FirstOutcome::Unreadable(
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
            return Ok(FirstOutcome::TooClose {
                height: tip.blocks,
                time: tip.mediantime,
            });
        }
        FirstEpoch::Epoch(_) => {}
        FirstEpoch::None => return Ok(FirstOutcome::EpochNone),
        FirstEpoch::Refused(line) => return Ok(FirstOutcome::EpochRefused(line)),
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
        _ => return Ok(FirstOutcome::ExportRefused { shown }),
    };
    let Some(r) = crate::wallet::wallet_descriptor(&descriptors, k, e) else {
        return Ok(FirstOutcome::NoDescriptor);
    };
    let change_desc = crate::wallet::label::change_descriptor(&descriptors, k, e)
        .ok_or(Halt::Outcome(FirstOutcome::NoDescriptor))?;
    // Core's address at index 0 of one branch against mr's (receive, then change): a
    // difference ends the job on the existing mismatch outcome.
    let mut checked = |descriptor: &str, change: bool| {
        let raw = job
            .call(
                None,
                Method::DeriveAddresses,
                vec![json!(descriptor), json!([0, 0])],
            )
            .map_err(|_| Halt::Reply)?;
        let core_address = serde_json::from_str::<Value>(raw.get())
            .ok()
            .and_then(|v| v.get(0).and_then(Value::as_str).map(str::to_owned))
            .ok_or(Halt::Outcome(FirstOutcome::Unreadable(
                Method::DeriveAddresses,
            )))?;
        let mut req = receive::request(inputs, (k, e), 0, tip, false).ok_or(Halt::Outcome(
            FirstOutcome::Unreadable(Method::GetBlockchainInfo),
        ))?;
        req.change = change;
        let mut io = ScriptedIo::new("");
        let o = api.address(req, crate::restore::session_network(), &mut io);
        let shown = Shown::of(&o, &io);
        let code = o.code();
        let value = o.result.ok().and_then(|(_, a)| a);
        match (code, value) {
            (0, Some(a)) if a == core_address => Ok((a, shown)),
            (0, _) => Err(Halt::Outcome(FirstOutcome::Disagree { shown })),
            _ => Err(Halt::Outcome(FirstOutcome::Refused { shown })),
        }
    };
    let (address, shown) = checked(&r.descriptor, false)?;
    // A change mismatch shows the receive call's panel, never the change call's (Q4: the
    // change address stays off the screen).
    match checked(&change_desc.descriptor, true) {
        Err(Halt::Outcome(FirstOutcome::Disagree { .. })) => {
            return Err(Halt::Outcome(FirstOutcome::Disagree { shown }));
        }
        other => other?,
    };
    Ok(FirstOutcome::Ready { address, shown })
}

impl CreateModel {
    /// Whether step 9's tick is ticked (the item's "first_address").
    pub fn first_address_ticked(&self) -> bool {
        self.minted.as_ref().is_some_and(|m| m.late.first_address)
    }

    /// Whether step 9 is done: its tick is ticked.
    pub(super) fn first_address_done(&self) -> bool {
        self.first_address_ticked()
    }

    /// Tick or untick T-CE-27. It can be ticked only while an address shows.
    pub fn set_first_address_tick(&mut self, ticked: bool) {
        let Some(m) = self.minted.as_mut() else {
            return;
        };
        let shown = matches!(
            m.late.first.as_ref().map(|f| &f.outcome),
            Some(FirstOutcome::Ready { .. })
        );
        if !ticked || shown {
            m.late.first_address = ticked;
        }
    }

    /// The button's gate: a job's line, the node's state, then a card with no epoch.
    pub fn first_address_gate(&self, node: &Node) -> Gate {
        let Some(m) = self.minted.as_ref() else {
            return Gate::off(String::new());
        };
        if let Some(line) = job_line_on_create(node, self.finish_holds) {
            return Gate::off(line);
        }
        if node.state() != &NodeState::Synced {
            return Gate::off(crate::restore::check_waits(node.state().name()));
        }
        if m.late.e.is_none() {
            return Gate::off(m.late.answer.clone().unwrap_or_default());
        }
        Gate::on()
    }

    /// Start the first-address job (T-CE-26).
    pub fn begin_first_address(&mut self, node: &mut Node) -> Result<FirstAddressCall, Gate> {
        let gate = self.first_address_gate(node);
        if !gate.enabled {
            return Err(gate);
        }
        let (Some(src), Some(m)) = (self.finish_source(), self.minted.as_ref()) else {
            return Err(gate);
        };
        let Some(e) = m.late.e else {
            return Err(gate);
        };
        let k = m.late.k as usize;
        let held = finish::held_inputs(&src).map_err(Gate::off)?;
        let stamp = Stamp {
            generation: self.generation,
            digest: held.digest.clone(),
        };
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
        let name = crate::balance::wallet_name(&self.refuge_label(k), e);
        let ticket = node
            .begin_job_as(JobKind::ReceiveRead, "Show the first address")
            .map_err(|_| self.first_address_gate(node))?;
        Ok(FirstAddressCall {
            ticket,
            inputs,
            k,
            e,
            name,
            stamp,
        })
    }

    /// A first-address job ended: the node takes its end, step 9 its result.
    pub fn finish_first_address(&mut self, node: &mut Node, done: FirstAddressDone) {
        let FirstAddressDone {
            ticket,
            end,
            outcome,
            wallet,
            name,
            stamp,
        } = done;
        node.finish_job(ticket, end);
        // A result for another model (one opened while the job ran) or another card is
        // dropped, as `finish_mint` drops one (bug hunt 2026-11-25 wallet#1).
        if stamp.generation != self.generation {
            return;
        }
        let Some(m) = self.minted.as_mut() else {
            return;
        };
        if stamp.digest != m.view.digest {
            return;
        }
        // A result for a wallet that is no longer the chosen one is dropped.
        if wallet != (m.late.k as usize, m.late.e.unwrap_or(u64::MAX)) {
            return;
        }
        // A run that ended with no reply drops the last run's result and keeps the tick: with
        // no result in memory step 9 shows no address and no Copy, and `receive_wait_for`
        // holds the Receive hand-outs until a run in memory has both branches agree (rw#240).
        if outcome == FirstOutcome::Ended {
            m.late.first = None;
            return;
        }
        // A run that ends on anything but both branches agreeing un-ticks step 9.
        if !matches!(outcome, FirstOutcome::Ready { .. }) {
            m.late.first_address = false;
        }
        m.late.first = Some(FirstShown {
            outcome,
            wallet,
            name,
        });
    }

    /// Step 9's page; `None` while no card is Minted.
    pub fn first_address_view(&self, node: &Node) -> Option<FirstAddressView> {
        let m = self.minted.as_ref()?;
        let gate = self.first_address_gate(node);
        let mut v = FirstAddressView {
            button_label: FIRST_ADDRESS_BUTTON,
            button_enabled: gate.enabled,
            button_reason: gate.reason,
            address: None,
            under_address: None,
            tick_shown: false,
            tick_label: FIRST_ADDRESS_TICK,
            ticked: m.late.first_address,
            copy_enabled: false,
            copy_reason: None,
            too_close: None,
            lines: Vec::new(),
            panel: Vec::new(),
        };
        let Some(f) = m.late.first.as_ref() else {
            return Some(v);
        };
        let panel = |s: &Shown| s.panel().lines().iter().map(|l| l.text.clone()).collect();
        match &f.outcome {
            FirstOutcome::Ready { address, shown } => {
                v.address = Some(address.clone());
                v.tick_shown = true;
                v.copy_enabled = m.late.first_address;
                v.copy_reason = (!m.late.first_address).then_some(FIRST_ADDRESS_COPY_WAITS);
                let id: String = m.view.set_id.chars().take(8).collect();
                let name = format!("{id}-r{}e{}s0", m.late.k, m.late.e.unwrap_or(0));
                v.under_address = Some(fill(FIRST_ADDRESS_UNDER, &[("<NAME>", &name)]));
                v.panel = panel(shown);
            }
            FirstOutcome::Disagree { shown } => {
                v.lines = vec![disagree_for(&f.name, 0)];
                v.panel = panel(shown);
            }
            FirstOutcome::NoDescriptor => v.lines = vec![no_member_for(&f.name)],
            FirstOutcome::TooClose { height, time } => {
                v.too_close = Some(fill(
                    FIRST_ADDRESS_TOO_CLOSE,
                    &[("<H>", &height.to_string()), ("<T>", &time.to_string())],
                ));
            }
            FirstOutcome::EpochNone => {
                let name = self.refuge_label(m.late.k as usize);
                let name = if name.is_empty() {
                    "this Refugium".to_owned()
                } else {
                    name
                };
                v.lines = vec![crate::wallet::texts::none_receivable(&name)];
            }
            FirstOutcome::EpochRefused(line) => v.lines = vec![line.clone()],
            FirstOutcome::ExportRefused { shown } | FirstOutcome::Refused { shown } => {
                v.lines = shown.lead().to_vec();
                v.panel = panel(shown);
            }
            FirstOutcome::Ended => {}
            FirstOutcome::Unreadable(method) => {
                v.lines = vec![crate::balance::read::unreadable_text(*method)];
            }
        }
        Some(v)
    }

    /// Whether the entry's step 9 is the one shown: preset step 9, Build my own step 10 hold the
    /// same page after Register signers.
    pub fn first_address_step(&self) -> u8 {
        match self.entry {
            Entry::Preset => 9,
            Entry::BuildMyOwn => 10,
        }
    }
}

impl CreateModel {
    /// The screen says whether the finish's run stands at Watching (Restore step 6's state).
    pub fn set_run_watching(&mut self, watching: bool) {
        self.run_watching = watching;
    }

    /// The screen says whether Restore holds the finish's inputs (Create's finish block, with the
    /// wallet-file question's buttons, shows then; fold rw181 I-1).
    pub fn set_finish_holds(&mut self, holds: bool) {
        self.finish_holds = holds;
    }

    /// The ready note (C9-8 item 3): title T-CE-29 and line T-CE-30, shown while every step 1 to 9
    /// is done and the run is at Watching.
    pub fn ready_note(&self) -> Option<(&'static str, &'static str)> {
        (self.setup_done() && self.run_watching).then_some((READY_TITLE, READY_LINE))
    }

    /// Whether the finish's run starts by itself now (C9-8 item 2): step 9 is done and the
    /// finish's enabling conditions hold.
    pub fn finish_due(&self, node: &Node) -> bool {
        self.setup_done() && self.finish_gate(node).enabled
    }

    /// The last step (step 9; 10 for Build my own) is done, and so every step 1 to 9 (C9-3 item 2).
    fn setup_done(&self) -> bool {
        self.step_done(self.first_late_step() + 3)
    }
}

/// The export seam of step 9's job (a `Debug` wrapper, as the model derives it).
#[derive(Clone)]
pub struct ExportApi(pub(super) std::sync::Arc<dyn RestoreApi>);

impl std::fmt::Debug for ExportApi {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("ExportApi")
    }
}

impl CreateModel {
    /// The `api::export` seam step 9's job calls.
    pub fn export_api(&self) -> std::sync::Arc<dyn RestoreApi> {
        std::sync::Arc::clone(&self.export_api.0)
    }
}

/// T-CE-40's reason for a Receive hand-out that waits for step 9 (C9-8 item 6).
/// `<step>` is the title of the first of steps 6 to 9 that is not done (E6-9: "Engrave" for a
/// re-saved old record, "First address" otherwise).
pub fn receive_wait_reason(step: &str) -> String {
    fill(LOCKED_STEP, &[("<step>", step)])
}

impl CreateModel {
    /// C9-8 item 6: the reason every hand-out on `card` waits, while the Create item open in
    /// this window holds that card with step 9 not done. The wait is per card: steps 8 and 9
    /// serve one wallet (C9-7 item 2), and its check releases every refuge of the card
    /// (architect-rw241-i1-1204); a per-wallet gate is UI §7's "Register this member".
    pub fn receive_wait_for(&self, card: &[String]) -> Option<String> {
        let lines = |v: &[String]| -> Vec<String> {
            v.iter()
                .map(|l| l.trim().to_owned())
                .filter(|l| !l.is_empty())
                .collect()
        };
        let m = self.minted.as_ref()?;
        // A saved tick (a reopened draft's) finishes the wait only once a change check ran in
        // memory for the wallet steps 8 and 9 serve and both branches agreed (Astra Q10). That
        // one check releases the whole card: the card's other refuges were neither registered
        // at step 8 nor checked at step 9 (architect-rw241-i1-1204).
        let checked = m.late.first.as_ref().is_some_and(|f| {
            matches!(f.outcome, FirstOutcome::Ready { .. })
                && f.wallet == (m.late.k as usize, m.late.e.unwrap_or(u64::MAX))
        });
        if lines(&m.view.strings) != lines(card)
            || lines(card).is_empty()
            || (self.setup_done() && checked)
        {
            return None;
        }
        let first = (self.first_late_step()..=self.first_late_step() + 3)
            .find(|n| !self.step_done(*n))
            .unwrap_or(self.first_late_step() + 3);
        Some(self.late_receive_wait(usize::from(first - self.first_late_step())))
    }

    /// The title of the late step (0 to 3 for steps 6 to 9) a saved record's index names.
    pub fn late_step_title(&self, index: usize) -> &'static str {
        self.step_title(self.first_late_step() + u8::try_from(index).unwrap_or(3).min(3))
    }

    /// What the holder can do when a creation step is holding Receive.
    pub fn late_receive_wait(&self, index: usize) -> String {
        if index == 0 && self.entry == Entry::BuildMyOwn {
            return "Open Backup kits in the creation workflow to review the sitting’s paper or steel backup checks.".into();
        }
        receive_wait_reason(self.late_step_title(index))
    }
}
