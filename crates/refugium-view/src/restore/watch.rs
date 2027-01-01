//! Restore step 6 (SPEC_no_trace 4.6; UI §12.1 "One setup per session") as one pure state machine,
//! fed its events: "Watch this setup" (row E5), Retry and "Go on" (E6), "Read the chain again", the
//! run's progress and its end, and, from the node's side, a Connect (E25) or a reply of row R1 to
//! R4, R12 or R13 to any job (E18), which [`Node::results_epoch`] counts. It holds the session's
//! setup (ruling S3) and step 6's kept results. No other code decides a run. It reads no clock: the
//! elapsed-time display's lines come from the clock values it is given.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use mr_codec::api::WatchDescriptor;
use refugium_node::core::Core;
use refugium_node::job::JobKind;
use refugium_node::node::{Clock, Node, NodeState};
use refugium_node::reply::Reply;

use super::check::Inputs;
use super::run::{self, Outcome, Progress, Recorded, RunCall, RunDone};
use super::texts::*;
use super::{Gate, RestoreModel, SET_ID_PREFIX};
use crate::local::{ItemKey, LocalWallet, inputs_id};

/// Step 6's kept results (§4.2.1): the set id that names N and the export's
/// `WatchDescriptor`s the latest run used.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Kept {
    /// The set id.
    pub set_id: String,
    /// Its name in memory (`run::wallet_name`).
    pub wallet: String,
    /// The export's descriptors, in its order.
    pub descriptors: Vec<WatchDescriptor>,
    /// Each shape of the card, as the title line's refuge part (D24-E38): its
    /// name from the setup's kit notes, else its shape in words. Empty when the
    /// card cannot be read.
    pub refuges: Vec<String>,
    /// [W3e] A later one-key path is an heir's (as the title line's words).
    pub roles_known: bool,
    /// Walk-create F10: the approval's node tip when every seed was born in the sitting
    /// that made this card (Create's finish only).
    pub born: Option<refugium_node::node::Tip>,
}

/// What step 6 shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step6State {
    /// No run since step 5's results: "Watch this setup".
    Ready,
    /// A run in progress.
    InProgress,
    /// Cancel, or the reading ended before the last block.
    Stopped,
    /// Bitcoin Core works out another address than this program.
    AddressMismatch,
    /// Row E22, and a reading that could not end.
    CoreRefused,
    /// Item 8.
    Watching,
}

/// A button step 6 shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Action {
    /// Its label.
    pub label: &'static str,
    /// Whether it may be pressed, and why not.
    pub gate: Gate,
}

/// Step 6, as the screen shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step6 {
    /// The state.
    pub state: Step6State,
    /// Its texts, in order.
    pub lines: Vec<String>,
    /// The elapsed-time display's two lines, while it runs.
    pub elapsed: Vec<String>,
    /// Its buttons.
    pub actions: Vec<Action>,
    /// Step 6's Continue (Watching: it opens §12.2).
    pub continue_enabled: bool,
    /// Under Continue while it is disabled [W3b].
    pub continue_reason: Option<&'static str>,
    /// [W3d] At Watching, under the state's name: how many transactions there are.
    pub found: Option<String>,
}

/// What §12.2's and §12.3's screens may show in place of amounts and
/// addresses (§12.2 "What Balance shows", items 1 to 5; the machine's output
/// value, which D23-6's and D23-7's screens show).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Amounts {
    /// Item 1: the node state's text.
    NodeText(String),
    /// Item 2: no kept results: the check-again text.
    CheckAgain,
    /// Item 4: a run is in progress.
    RunInProgress,
    /// Item 5: the latest run ended in this state.
    RunEnded(Step6State),
    /// The latest run ended at Watching: amounts may be read.
    Watching,
}

/// Where a run in progress is, for its texts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Started,
    Deriving,
    Reading { height: u64, tip: u64 },
}

#[derive(Debug)]
struct Running {
    phase: Phase,
    /// The first report of blocks read, by the clock value given with it.
    long_start: Option<Duration>,
    set_id: String,
    /// The run's Cancel flag.
    cancel: Arc<AtomicBool>,
    /// The inputs it was started with.
    generation: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Ended {
    Stopped(u64),
    AddressMismatch,
    CoreRefused(String),
    /// With the number of transactions.
    Watching(u64),
}

#[derive(Clone, Debug)]
struct Latest {
    ended: Ended,
    /// Step 5's results serial when its run started.
    serial: u64,
    epoch: u64,
    generation: u64,
}

#[derive(Clone, Debug)]
struct KeptAt {
    kept: Kept,
    /// Steps 2 to 4's values the kept results were checked with (§12.2
    /// Receive item 3: "the card, keys and seat checks of §12.1").
    inputs: Inputs,
    /// Step 5's [`super::Step5::seats`] and [`super::Step5::lines`] when the
    /// kept results' Check ended in an amber state (§12.2 Address ready
    /// repeats them), else none.
    amber_lines: Vec<String>,
    epoch: u64,
    generation: u64,
}

/// Which run's Watching a §12.2 read was made after (§12.2 "No amount read
/// before the latest run reached Watching is ever shown"): the run, the
/// node's results epoch and the inputs' generation. Two stamps are equal
/// only while no run has started, no row has cleared the kept results and
/// no input has changed since.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WatchStamp {
    run: u64,
    epoch: u64,
    generation: u64,
}

/// Step 6's state and the session's setup.
#[derive(Debug, Default)]
pub(crate) struct Watch {
    /// The session's setup: set by the session's first run past item 4;
    /// never cleared.
    session_setup: Option<String>,
    kept: Option<KeptAt>,
    latest: Option<Latest>,
    running: Option<Running>,
    /// Counts every run started this session (rows E5 and E6).
    runs: u64,
    /// The Cancel flag of the run in progress, "Nothing is missing" included.
    run_cancel: Option<Arc<AtomicBool>>,
    /// What is read from the chain.
    local: LocalWallet,
    /// The open item, and its record of the chain, for the next run.
    held_item: Option<ItemKey>,
    held_read: Option<Vec<u8>>,
}

impl Watch {
    pub(crate) fn session_setup(&self) -> Option<&str> {
        self.session_setup.as_deref()
    }
}

impl RestoreModel {
    /// Keep what is read from the chain in `local`, which the jobs' `LocalCore` shares.
    pub fn set_local_wallet(&mut self, local: LocalWallet) {
        self.watch.local = local;
    }

    /// What is read from the chain.
    pub fn local_wallet(&self) -> &LocalWallet {
        &self.watch.local
    }

    /// Before a run: the open item and the record 0x0015 its file holds.
    pub fn set_held(&mut self, record: Option<Vec<u8>>, item: Option<ItemKey>) {
        self.watch.held_read = record;
        self.watch.held_item = item;
    }

    /// The open work, until now the file item `before`'s, was saved as a new file's `item`, or, with
    /// `None`, its file is gone: what is read belongs there from now on.
    pub fn set_item(&mut self, node: &Node, before: Option<&ItemKey>, item: Option<ItemKey>) {
        let ours = self.step5(node).set_id.map(|id| run::wallet_name(&id));
        match (&item, ours) {
            (None, _) => self.watch.local.set_item(None, before, None),
            (Some(_), Some(name)) => {
                (self.watch.local).set_item(Some(&name), before, item.clone());
            }
            (Some(_), None) => {}
        }
        self.watch.held_item = item;
    }

    /// The inputs change: no run started before counts any more, and the one in progress stops.
    pub(super) fn raise_generation(&mut self) {
        self.generation += 1;
        if let Some(cancel) = &self.watch.run_cancel {
            cancel.store(true, Ordering::SeqCst);
        }
    }

    /// The session's setup (ruling S3), once set.
    pub fn session_setup(&self) -> Option<&str> {
        self.watch.session_setup()
    }

    /// "Read the chain again": a run with the kept results that starts over at the block where the
    /// first reading began.
    pub fn begin_read_again(&mut self, node: &mut Node) -> Result<RunCall, Gate> {
        let gate = self.read_again_gate(node);
        if !gate.enabled {
            return Err(gate);
        }
        self.start_over(node)
    }

    /// A run with the kept results that starts over: where, `rescan_from` of its observation says.
    pub(crate) fn start_over(&mut self, node: &mut Node) -> Result<RunCall, Gate> {
        let no = Gate {
            enabled: false,
            reason: None,
        };
        if let Some(line) = node.job_line() {
            return Err(Gate::off(line));
        }
        if node.state() != &NodeState::Synced {
            return Err(no);
        }
        let kept = self.kept_at(node).map(|k| k.kept.clone()).ok_or(no)?;
        let mut call = self.start(node, kept, true)?;
        call.again = true;
        Ok(call)
    }

    /// MOH 5.3: a run that reads the new blocks and observes the birth ("Nothing is missing");
    /// `None` without kept results.
    pub(crate) fn check_call(&mut self, node: &mut Node) -> Option<RunCall> {
        let at = self.kept_at(node)?;
        let (kept, inputs) = (at.kept.clone(), id_of(&at.inputs));
        let ticket = node.begin_job(JobKind::Run).ok()?;
        let mut observe = self.observe_plan(node, false);
        observe.only = true;
        let cancel = Arc::new(AtomicBool::new(false));
        self.watch.run_cancel = Some(Arc::clone(&cancel));
        Some(RunCall {
            ticket,
            wallet: kept.wallet,
            descriptors: kept.descriptors,
            inputs,
            again: false,
            scan_from: None,
            plan: run::StartPlan::Whole,
            recorded: Recorded::default(),
            tip: 0,
            observe,
            cancel,
            generation: self.generation,
            local: self.watch.local.clone(),
            item: self.watch.held_item.clone(),
            held: self.watch.held_read.clone(),
        })
    }

    /// "Read the chain again": while a job runs, that job's line; enabled at Watching with kept
    /// results and a Synced node.
    pub fn read_again_gate(&self, node: &Node) -> Gate {
        if let Some(line) = node.job_line() {
            return Gate::off(line);
        }
        if self.at_watching(node) && node.state() == &NodeState::Synced {
            Gate::on()
        } else {
            Gate {
                enabled: false,
                reason: None,
            }
        }
    }

    /// Whether the latest run ended at Watching and the kept results stand.
    fn at_watching(&self, node: &Node) -> bool {
        self.latest(node)
            .is_some_and(|l| matches!(l.ended, Ended::Watching(_)))
            && self.kept_at(node).is_some()
    }

    /// Press "Read the chain again" and run step 6 on this thread.
    pub fn read_again(
        &mut self,
        node: &mut Node,
        core: &mut dyn Core,
        clock: &dyn Clock,
        now: Duration,
    ) -> Result<(), Gate> {
        let call = self.begin_read_again(node)?;
        self.drive(node, call, core, clock, now);
        Ok(())
    }

    /// Step 6's kept results, while no row has cleared them.
    pub fn kept(&self, node: &Node) -> Option<Kept> {
        self.kept_at(node).map(|k| k.kept.clone())
    }

    fn kept_at(&self, node: &Node) -> Option<&KeptAt> {
        self.watch
            .kept
            .as_ref()
            .filter(|k| k.epoch == node.results_epoch() && k.generation == self.generation)
    }

    fn latest(&self, node: &Node) -> Option<&Latest> {
        self.watch
            .latest
            .as_ref()
            .filter(|l| l.epoch == node.results_epoch() && l.generation == self.generation)
    }

    /// Step 5's results as kept results: Checked or an amber state, with a
    /// set id and the export's descriptors.
    fn step5_kept(&self, node: &Node) -> Option<Kept> {
        let r = self.results(node)?;
        if !Self::state_of(r).watchable() {
            return None;
        }
        let set_id = r
            .verify
            .stdout
            .iter()
            .find_map(|l| l.strip_prefix(SET_ID_PREFIX))?
            .to_owned();
        let descriptors = r.export.as_ref()?.descriptors.clone();
        let refuges = self.refuge_titles();
        let born = self
            .held_born
            .as_ref()
            .filter(|(_, card)| self.parked.is_some() && r.inputs.card == *card)
            .map(|(t, _)| *t);
        Some(Kept {
            wallet: run::wallet_name(&set_id),
            set_id,
            descriptors,
            refuges,
            roles_known: self.roles_known,
            born,
        })
    }

    /// The title line's refuge part of each shape of the card in the field.
    fn refuge_titles(&self) -> Vec<String> {
        let Some(words) = crate::balance::title::card_words(&self.card_values(), self.roles_known)
        else {
            return Vec::new();
        };
        let names = crate::balance::title::kit_note_names(
            self.kit_notes.as_deref().unwrap_or_default(),
            words.len(),
        );
        crate::balance::title::refuge_titles(&names, &words)
    }

    /// "Go on" (Stopped) and Retry (Core refused), row E6: while a job runs, that job's line; enabled
    /// when the latest run ended so, kept results exist and the node is Synced.
    pub fn again_gate(&self, node: &Node) -> Gate {
        if let Some(line) = node.job_line() {
            return Gate::off(line);
        }
        let ended = self
            .latest(node)
            .is_some_and(|l| matches!(l.ended, Ended::CoreRefused(_) | Ended::Stopped(_)));
        if ended && self.kept_at(node).is_some() && node.state() == &NodeState::Synced {
            Gate::on()
        } else {
            Gate {
                enabled: false,
                reason: None,
            }
        }
    }

    fn start(&mut self, node: &mut Node, kept: Kept, again: bool) -> Result<RunCall, Gate> {
        let ticket = node
            .begin_job(JobKind::Run)
            .map_err(|_| self.watch_gate(node))?;
        if !again {
            // Row E5: step 5's results become the kept results, with the
            // inputs they were checked with.
            let Some(inputs) = self.results(node).map(|r| r.inputs.clone()) else {
                node.abandon(ticket);
                return Err(self.watch_gate(node));
            };
            let amber_lines = self
                .results(node)
                .map(|r| r.amber_lines(Self::state_of(r)))
                .unwrap_or_default();
            self.watch.kept = Some(KeptAt {
                kept: kept.clone(),
                inputs,
                amber_lines,
                epoch: node.results_epoch(),
                generation: self.generation,
            });
        }
        self.watch.runs += 1;
        self.watch.latest = None;
        let scan_from = run::scan_from(kept.born, node.session_tip());
        let (plan, tip) = if scan_from.is_some() {
            (run::StartPlan::Whole, 0)
        } else {
            self.start_plan(node)
        };
        let recorded = (self.wallet_state()).map_or_else(Recorded::default, |w| Recorded {
            from: w.scan_from,
            birth: w.birth.as_ref().map(|b| b.height),
        });
        let observe = self.observe_plan(node, !again);
        let inputs = (self.watch.kept.as_ref()).map_or_else(String::new, |k| id_of(&k.inputs));
        let cancel = Arc::new(AtomicBool::new(false));
        self.watch.run_cancel = Some(Arc::clone(&cancel));
        self.watch.running = Some(Running {
            phase: Phase::Started,
            long_start: None,
            set_id: kept.set_id.clone(),
            cancel: Arc::clone(&cancel),
            generation: self.generation,
        });
        Ok(RunCall {
            ticket,
            wallet: kept.wallet,
            descriptors: kept.descriptors,
            inputs,
            again: false,
            scan_from,
            plan,
            recorded,
            tip,
            observe,
            cancel,
            generation: self.generation,
            local: self.watch.local.clone(),
            item: self.watch.held_item.clone(),
            held: self.watch.held_read.clone(),
        })
    }

    /// "Watch this setup" (row E5): a run on step 5's results, which become the kept results.
    pub fn begin_watch(&mut self, node: &mut Node) -> Result<RunCall, Gate> {
        let gate = self.watch_gate(node);
        if !gate.enabled {
            return Err(gate);
        }
        let kept = self.step5_kept(node).ok_or_else(|| gate.clone())?;
        self.start(node, kept, false)
    }

    /// "Go on" or Retry (row E6): a run with the kept results, from where the last one ended.
    pub fn begin_again(&mut self, node: &mut Node) -> Result<RunCall, Gate> {
        let gate = self.again_gate(node);
        if !gate.enabled {
            return Err(gate);
        }
        let kept = self
            .kept_at(node)
            .map(|k| k.kept.clone())
            .ok_or_else(|| gate.clone())?;
        self.start(node, kept, true)
    }

    /// A run that never ran (its thread could not start): the lock is given
    /// back and the run ends with no call.
    pub fn abandon_run(&mut self, node: &mut Node, call: RunCall) {
        self.watch.running = None;
        self.watch.run_cancel = None;
        self.watch.kept = None;
        node.abandon(call.ticket);
    }

    /// The run reported its next item, at clock value `now`.
    pub fn run_progress(&mut self, p: Progress, now: Duration) {
        let generation = self.generation;
        let Some(r) = (self.watch.running.as_mut()).filter(|r| r.generation == generation) else {
            return;
        };
        match p {
            Progress::Usable => {
                if self.watch.session_setup.is_none() {
                    self.watch.session_setup = Some(r.set_id.clone());
                }
            }
            Progress::Started { from, tip } => self.record_start(from, tip),
            Progress::Deriving => {
                if r.phase == Phase::Started {
                    r.phase = Phase::Deriving;
                }
            }
            Progress::Block { height, tip } => {
                r.phase = Phase::Reading { height, tip };
                r.long_start.get_or_insert(now);
            }
        }
    }

    /// Cancel: the run in progress stops after the blocks at hand. Returns whether there was one
    /// that was not stopped yet.
    pub fn cancel_run(&mut self) -> bool {
        (self.current_run()).is_some_and(|r| !r.cancel.swap(true, Ordering::SeqCst))
    }

    /// The run in progress, when it is for what is open now.
    fn current_run(&self) -> Option<&Running> {
        (self.watch.running.as_ref()).filter(|r| r.generation == self.generation)
    }

    /// A run ended: the node takes its end (row N6), and step 6 its outcome. A run whose work has
    /// ended meanwhile gives the job back and nothing else.
    pub fn finish_run(&mut self, node: &mut Node, done: RunDone) {
        self.watch.running = None;
        self.watch.run_cancel = None;
        let (generation, wallet) = (done.call.generation, done.call.wallet.clone());
        let before = done.call.item.clone();
        let observe = done.call.observe;
        let observed = done.observed.clone();
        let (outcome, reply) = done.finish(node);
        if generation != self.generation {
            return;
        }
        // The work may have been saved as another file between the press and the run's start.
        let item = self.watch.held_item.clone();
        (self.watch.local).set_item(Some(&wallet), before.as_ref(), item);
        self.apply_observed(node, observed);
        if observe.only {
            let latest = self.watch.latest.as_mut().map(|l| &mut l.ended);
            if let (Some(Ended::Watching(n)), Outcome::Watching { txcount }) = (latest, outcome) {
                *n = txcount;
            }
            return;
        }
        if matches!(outcome, Outcome::Watching { .. })
            && let Some((from, true)) = self.watch.local.settle(&wallet)
            && run::first_block(from) <= observe.floor
        {
            self.mark_rescanned();
        }
        let ended = match (outcome, reply) {
            // Row E18: no result; the node's results epoch has moved.
            (_, Some(Reply::NotReachable { .. })) => None,
            (Outcome::Ended, Some(r)) => Some(Ended::CoreRefused(r.text().unwrap_or_default())),
            (Outcome::Unreadable(m), _) => Some(Ended::CoreRefused(run::unreadable_text(m))),
            (Outcome::Failed(text), _) => Some(Ended::CoreRefused(text)),
            (Outcome::Stopped { height }, _) => Some(Ended::Stopped(height)),
            (Outcome::AddressMismatch, _) => Some(Ended::AddressMismatch),
            (Outcome::Watching { txcount }, _) => Some(Ended::Watching(txcount)),
            (Outcome::Ended, None) => None,
        };
        self.watch.latest = ended.map(|ended| Latest {
            ended,
            serial: self.serial,
            epoch: node.results_epoch(),
            generation: self.generation,
        });
    }

    /// Tests: step 6 at Watching on step 5's results, with no Core call and nothing read.
    #[cfg(debug_assertions)]
    #[doc(hidden)]
    pub fn stand_in_watched(&mut self, node: &mut Node) -> Result<(), Gate> {
        let call = self.begin_watch(node)?;
        self.run_progress(Progress::Usable, Duration::ZERO);
        let done = RunDone {
            call,
            end: refugium_node::job::JobEnd::default(),
            outcome: Outcome::Watching { txcount: 0 },
            observed: None,
        };
        self.finish_run(node, done);
        Ok(())
    }

    pub(super) fn drive(
        &mut self,
        node: &mut Node,
        call: RunCall,
        core: &mut dyn Core,
        clock: &dyn Clock,
        now: Duration,
    ) {
        let mut progress = Vec::new();
        let done = run::run_watch(call, core, clock, &mut |p| progress.push(p));
        for p in progress {
            self.run_progress(p, now);
        }
        self.finish_run(node, done);
    }

    /// Press "Watch this setup" and run step 6 on this thread.
    pub fn watch(
        &mut self,
        node: &mut Node,
        core: &mut dyn Core,
        clock: &dyn Clock,
        now: Duration,
    ) -> Result<(), Gate> {
        let call = self.begin_watch(node)?;
        self.drive(node, call, core, clock, now);
        Ok(())
    }

    /// Press "Go on" or Retry and run step 6 on this thread.
    pub fn again(
        &mut self,
        node: &mut Node,
        core: &mut dyn Core,
        clock: &dyn Clock,
        now: Duration,
    ) -> Result<(), Gate> {
        let call = self.begin_again(node)?;
        self.drive(node, call, core, clock, now);
        Ok(())
    }

    /// Whether a run is in progress.
    pub fn run_in_progress(&self) -> bool {
        self.current_run().is_some()
    }

    /// Whether the elapsed-time display runs (the screen redraws it once a
    /// minute while it does).
    pub fn elapsed_runs(&self) -> bool {
        self.current_run().is_some_and(|r| r.long_start.is_some())
    }

    /// What step 6 shows, the elapsed-time display at clock value `now`.
    pub fn step6(&self, node: &Node, now: Duration) -> Step6 {
        let mut s = self.step6_shown(node, now);
        if !s.continue_enabled {
            s.continue_reason = Some(CONTINUE_WAITS);
        }
        s
    }

    fn step6_shown(&self, node: &Node, now: Duration) -> Step6 {
        let mut s = Step6 {
            state: Step6State::Ready,
            lines: Vec::new(),
            elapsed: Vec::new(),
            actions: Vec::new(),
            continue_enabled: false,
            continue_reason: None,
            found: None,
        };
        if let Some(r) = self.current_run() {
            s.state = Step6State::InProgress;
            s.lines = match r.phase {
                Phase::Started => vec![JobKind::Run.line().to_owned()],
                Phase::Deriving => vec![DERIVING_TEXT.to_owned()],
                Phase::Reading { height, tip } => {
                    vec![READING_TEXT.to_owned(), reading_line(height, tip)]
                }
            };
            if let Some(start) = r.long_start {
                s.elapsed = vec![
                    ELAPSED_LEAD.to_owned(),
                    elapsed_line(now.saturating_sub(start)),
                ];
            }
            s.actions = vec![Action {
                label: CANCEL_LABEL,
                gate: Gate {
                    enabled: !r.cancel.load(Ordering::SeqCst),
                    reason: None,
                },
            }];
            return s;
        }
        if let Some(l) = self.latest(node).filter(|l| l.serial == self.serial) {
            let again = |label| Action {
                label,
                gate: self.again_gate(node),
            };
            s.lines = ended_lines(&l.ended);
            match &l.ended {
                Ended::Stopped(_) => {
                    s.state = Step6State::Stopped;
                    s.actions = vec![again(GO_ON_LABEL)];
                }
                Ended::AddressMismatch => s.state = Step6State::AddressMismatch,
                Ended::CoreRefused(_) => {
                    s.state = Step6State::CoreRefused;
                    s.actions = vec![again(RETRY_LABEL)];
                }
                Ended::Watching(n) => {
                    s.state = Step6State::Watching;
                    s.continue_enabled = self.kept_at(node).is_some();
                    s.found = Some(holds_text(*n));
                    if self.watch.local.too_many() {
                        s.lines.push(TOO_MANY_PAYMENTS.to_owned());
                    }
                    s.lines.push(READ_AGAIN_NOTE.to_owned());
                    s.actions = vec![Action {
                        label: READ_AGAIN_LABEL,
                        gate: self.read_again_gate(node),
                    }];
                }
            }
            return s;
        }
        // No run since step 5's results (or none kept): "Watch this setup",
        // with the node state's text while it is not Synced.
        if let Some(t) = node.state().text() {
            s.lines = vec![t];
        }
        s.actions = vec![Action {
            label: WATCH_LABEL,
            gate: self.watch_gate(node),
        }];
        s
    }

    /// While §12.2's screens may read (the latest run ended at Watching,
    /// the kept results stand, the node is Synced): which run's Watching.
    pub fn watch_stamp(&self, node: &Node) -> Option<WatchStamp> {
        (self.amounts(node) == Amounts::Watching).then(|| WatchStamp {
            run: self.watch.runs,
            epoch: node.results_epoch(),
            generation: self.generation,
        })
    }

    /// §12.2 item 5: the text of the state the latest run ended in, as step
    /// 6 shows it (none while no run has ended since the kept results).
    pub fn latest_run_lines(&self, node: &Node) -> Vec<String> {
        self.latest(node)
            .map(|l| ended_lines(&l.ended))
            .unwrap_or_default()
    }

    /// The kept results' inputs (steps 2 to 4's values they were checked
    /// with), and the lines that Check's amber state showed, if it was one.
    pub(crate) fn kept_inputs(&self, node: &Node) -> Option<(&Inputs, &[String])> {
        self.kept_at(node)
            .map(|k| (&k.inputs, k.amber_lines.as_slice()))
    }

    /// What §12.2's and §12.3's screens may show (the machine's output
    /// value): the first of §12.2 items 1 to 5 that applies, or Watching.
    pub fn amounts(&self, node: &Node) -> Amounts {
        if node.state() != &NodeState::Synced
            && let Some(t) = node.state().text()
        {
            return Amounts::NodeText(t);
        }
        if self.kept_at(node).is_none() {
            return Amounts::CheckAgain;
        }
        if self.current_run().is_some() {
            return Amounts::RunInProgress;
        }
        match self.latest(node).map(|l| &l.ended) {
            Some(Ended::Watching(_)) => Amounts::Watching,
            Some(Ended::Stopped(_)) => Amounts::RunEnded(Step6State::Stopped),
            Some(Ended::AddressMismatch) => Amounts::RunEnded(Step6State::AddressMismatch),
            Some(Ended::CoreRefused(_)) => Amounts::RunEnded(Step6State::CoreRefused),
            None => Amounts::CheckAgain,
        }
    }
}

/// The texts of the state a run ended in, as step 6 shows them.
fn ended_lines(ended: &Ended) -> Vec<String> {
    match ended {
        Ended::Stopped(height) => vec![stopped_text(*height)],
        Ended::AddressMismatch => vec![ADDRESS_MISMATCH_TEXT.to_owned()],
        Ended::CoreRefused(t) => vec![t.clone()],
        Ended::Watching(_) => Vec::new(),
    }
}

/// What the kept results' descriptors were worked out from.
fn id_of(inputs: &Inputs) -> String {
    inputs_id(&inputs.card, &inputs.keys, &inputs.seat_checks)
}
