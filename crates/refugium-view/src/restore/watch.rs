//! Restore step 6 (UI §12.1 "Step 6, Watch wallet", "One setup per session",
//! the elapsed-time display) and the table "Step 6's run state" as one pure
//! state machine, fed the events the table names: "Watch this setup" (row
//! E5), Try again / Retry / Check again (E6), the wallet-file screen's
//! answers (E7, E8), the run's progress and its end (E9 to E14, E20, E22,
//! E23, E30, E18 for its own calls), and, from the node's side, a Connect
//! (E25) or a reply of row R1 to R4, R12 or R13 to any job (E18), which
//! [`Node::results_epoch`] counts. It holds the session facts ("the session's
//! setup", "scanned"; ruling S3) and step 6's kept results. Rescan ruling
//! 2026-10-21 (erratum D24-E6): rows E18 and E25 leave "scanned", no run
//! rescans by itself, and "Rescan the chain" (rows E35, E36) is the only
//! rescan. No other code
//! decides a run or the session facts. It reads no clock: the elapsed-time
//! display's lines come from the clock values it is given.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use mr_codec::api::WatchDescriptor;
use refugium_node::core::Core;
use refugium_node::job::JobKind;
use refugium_node::node::{Clock, Node, NodeState};
use refugium_node::reply::Reply;

use super::check::Inputs;
use super::lock_diag::LockWaiting;
use super::run::{self, Outcome, Progress, Resume, RunCall, RunDone};
use super::texts::*;
use super::{Gate, RestoreModel, SET_ID_PREFIX};

/// Step 6's kept results (§4.2.1): the set id that names N and the export's
/// `WatchDescriptor`s the latest run used.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Kept {
    /// The set id.
    pub set_id: String,
    /// Its watch wallet N (§12.1 item 1).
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
    /// A run in progress (its item texts).
    InProgress,
    /// The run waits at item 3's wallet-file screen.
    WalletFile,
    /// Item 4 (row E9).
    WalletUnusable,
    /// Item 5 (row E30).
    Scanning,
    /// Item 6 (row E14).
    ImportFailed,
    /// Row E22.
    CoreRefused,
    /// Row E39: the scan record's pending line could not be written before
    /// an import (whole-diff r2 I1).
    RecordUnwritable,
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
    /// The first line (the rescan text, or the rescan offer) is shown in
    /// amber.
    pub amber: bool,
    /// The elapsed-time display's two lines, while it runs.
    pub elapsed: Vec<String>,
    /// Its buttons.
    pub actions: Vec<Action>,
    /// Step 6's Continue (Watching: it opens §12.2).
    pub continue_enabled: bool,
    /// Under Continue while it is disabled [W3b].
    pub continue_reason: Option<&'static str>,
    /// [W3d] At Watching, under the state's name: what the watch wallet holds.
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
    /// Item 3: item 5c's rescan runs: the rescan text (rescan ruling
    /// 2026-10-21).
    Rescanning,
    /// Item 4: another part of a run is in progress.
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
    Importing,
    AgainAfterImport,
    Rescan,
    AgainAfterRescan,
}

#[derive(Debug)]
struct Running {
    phase: Phase,
    /// The run's first long call (item 6's first import, or item 5c's first
    /// rescan), by the clock value given with its progress.
    long_start: Option<Duration>,
    /// Waiting at item 3's screen: the lock is still held.
    paused: Option<RunCall>,
    set_id: String,
    /// A scan record write waits for its lock: who holds it, shown with
    /// Cancel (erratum D24-E10).
    lock_wait: Option<LockWaiting>,
    /// The run's Cancel flag (erratum D24-E10).
    cancel: Arc<AtomicBool>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Ended {
    WalletUnusable(String),
    Scanning(u32),
    ImportFailed(Vec<String>),
    CoreRefused(String),
    RecordUnwritable(String),
    Watching,
}

#[derive(Clone, Debug)]
struct Latest {
    ended: Ended,
    /// [W3d] The run's last `getwalletinfo` `txcount`, at Watching.
    txcount: Option<u64>,
    /// Row E38: at Watching, the refusal of the rescan the holder pressed
    /// (whole-diff r2 I1), shown under the offer.
    refusal: Option<String>,
    /// At Watching, when Core's own scan of the wallet started later than this restore's start:
    /// what the offer and the offer note say of it.
    late: Option<Late>,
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

/// The texts of a scan of Core's that started later than the restore's own start.
#[derive(Clone, Debug)]
struct Late {
    /// Step 6's offer.
    offer: String,
    /// The offer note on Balance, Receive and Send.
    note: String,
}

/// [`Late`] after a scan of Core's that started at `since`, later than `plan`'s own start.
fn late_text(since: u64, plan: run::StartPlan) -> Late {
    let month = |t: u64| super::device::iso(t).chars().take(7).collect::<String>();
    let from = match plan {
        run::StartPlan::Birth { date, .. } => super::device::iso(date),
        run::StartPlan::Month { first } => month(first),
        run::StartPlan::Floor(h) => crate::dashboard::format::block(i64::try_from(h).unwrap_or(0)),
        run::StartPlan::Whole => crate::dashboard::format::block(0),
    };
    Late {
        offer: refugium_words::restore::bitcoin_core_may_have_looked_only(&month(since), &from),
        note: refugium_words::restore::offer_note_looked_only_from(&month(since)),
    }
}

/// Step 6's state and the session facts.
#[derive(Debug, Default)]
pub(crate) struct Watch {
    /// The session's setup: set by the session's first run past item 4;
    /// never cleared.
    session_setup: Option<String>,
    /// "scanned": the port and cookie file of the Connect whose run set it
    /// (row E13); it holds only while the latest Connect used the same two
    /// (STOP 2). Rows E18 and E25 leave it (rescan ruling 2026-10-21); an
    /// import or a rescan clears it when it starts.
    scanned: Option<(u16, PathBuf)>,
    /// The wallet-file screen was answered "Create the wallet" (row E7).
    wallet_file_shown: bool,
    kept: Option<KeptAt>,
    latest: Option<Latest>,
    running: Option<Running>,
    /// Counts every run started this session (rows E5 and E6).
    runs: u64,
    /// Where the scan's end is recorded across sessions (erratum D24-E6):
    /// in memory unless the app installs the file store.
    records: super::scan_record::SharedRecords,
}

impl Watch {
    pub(crate) fn session_setup(&self) -> Option<&str> {
        self.session_setup.as_deref()
    }
}

impl RestoreModel {
    /// Use `records` for the scan's end across sessions (UI §12.1 "The
    /// scan's end from earlier sessions"; the app installs the file store,
    /// tests keep the in-memory default).
    pub fn set_scan_records(
        &mut self,
        records: std::sync::Arc<dyn super::scan_record::ScanRecords>,
    ) {
        self.watch.records = super::scan_record::SharedRecords(records);
    }

    /// The session's setup (ruling S3), once set.
    pub fn session_setup(&self) -> Option<&str> {
        self.watch.session_setup()
    }

    /// "Rescan the chain" (row E35; rescan ruling 2026-10-21): a run at item
    /// 2 with the kept results, which rescans at item 5c.
    pub fn begin_rescan(&mut self, node: &mut Node) -> Result<RunCall, Gate> {
        let gate = self.rescan_gate(node);
        if !gate.enabled {
            return Err(gate);
        }
        let kept = self
            .kept_at(node)
            .map(|k| k.kept.clone())
            .ok_or_else(|| gate.clone())?;
        self.start(node, kept, true, true)
    }

    /// MOH 5.3: "Scan again from block <floor>": a run at item 2 with the kept results that
    /// rescans from the floor (the caller sets where).
    pub(crate) fn begin_scan_again(&mut self, node: &mut Node) -> Result<RunCall, Gate> {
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
        let kept = self
            .kept_at(node)
            .map(|k| k.kept.clone())
            .ok_or_else(|| no.clone())?;
        self.start(node, kept, true, true)
    }

    /// MOH 5.3: a run that only observes the birth ("Nothing is missing"); no wallet screen,
    /// no scan.
    pub(crate) fn check_call(
        &self,
        ticket: refugium_node::node::Ticket,
        wallet: String,
        observe: run::ObservePlan,
    ) -> RunCall {
        RunCall {
            ticket,
            wallet,
            descriptors: Vec::new(),
            rescan: false,
            scanned: false,
            records: self.watch.records.0.clone(),
            screen: false,
            resume: Resume::FromItem2,
            cancel: Arc::new(AtomicBool::new(false)),
            scan_from: None,
            plan: run::StartPlan::Whole,
            tip: 0,
            observe,
            generation: self.generation,
        }
    }

    /// Whether step 6 offers a rescan (item 5a): the latest run ended at
    /// Watching, the kept results stand, and "scanned" does not hold.
    fn offered(&self, node: &Node) -> bool {
        self.latest(node)
            .is_some_and(|l| l.ended == Ended::Watching)
            && self.kept_at(node).is_some()
            && !self.scanned(node)
    }

    /// "Rescan the chain" (row E35): while a job runs, that job's line;
    /// enabled while the offer stands and the node is Synced.
    pub fn rescan_gate(&self, node: &Node) -> Gate {
        if let Some(line) = node.job_line() {
            return Gate::off(line);
        }
        if self.offered(node) && node.state() == &NodeState::Synced {
            Gate::on()
        } else {
            Gate {
                enabled: false,
                reason: None,
            }
        }
    }

    /// Press "Rescan the chain" and run step 6 on this thread.
    pub fn rescan(
        &mut self,
        node: &mut Node,
        core: &mut dyn Core,
        clock: &dyn Clock,
        now: Duration,
    ) -> Result<(), Gate> {
        let call = self.begin_rescan(node)?;
        self.drive(node, call, core, clock, now);
        Ok(())
    }

    /// §12.2 "The offer note": shown on Balance, Receive and Send while the
    /// offer stands and they may show amounts (rescan ruling 2026-10-21); after a scan of Core's
    /// that began too late it names that cause, as step 6 does.
    pub fn offer_note(&self, node: &Node) -> Option<String> {
        if self.amounts(node) != Amounts::Watching || !self.offered(node) {
            return None;
        }
        let late = self.latest(node).and_then(|l| l.late.as_ref());
        Some(late.map_or_else(|| OFFER_NOTE.to_owned(), |l| l.note.clone()))
    }

    /// Whether the session fact "scanned" holds: set by row E13 under a
    /// Connect with the latest Connect's port and cookie file.
    pub fn scanned(&self, node: &Node) -> bool {
        match (&self.watch.scanned, node.connected_to()) {
            (Some((port, cookie)), Some((p, c))) => *port == p && cookie.as_path() == c,
            _ => false,
        }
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

    /// Try again (Import failed), Retry (Core refused, Scan record
    /// unwritable) and Check again (Scanning), row E6: while a job runs, that job's line; enabled when
    /// the latest run ended so, kept results exist and the node is Synced.
    pub fn again_gate(&self, node: &Node) -> Gate {
        if let Some(line) = node.job_line() {
            return Gate::off(line);
        }
        let ended = self.latest(node).is_some_and(|l| {
            matches!(
                l.ended,
                Ended::ImportFailed(_)
                    | Ended::CoreRefused(_)
                    | Ended::Scanning(_)
                    | Ended::RecordUnwritable(_)
            )
        });
        if ended && self.kept_at(node).is_some() && node.state() == &NodeState::Synced {
            Gate::on()
        } else {
            Gate {
                enabled: false,
                reason: None,
            }
        }
    }

    fn start(
        &mut self,
        node: &mut Node,
        kept: Kept,
        again: bool,
        rescan: bool,
    ) -> Result<RunCall, Gate> {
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
        let observe = self.observe_plan(node, !again);
        let cancel = Arc::new(AtomicBool::new(false));
        self.watch.running = Some(Running {
            phase: Phase::Started,
            long_start: None,
            paused: None,
            set_id: kept.set_id.clone(),
            lock_wait: None,
            cancel: cancel.clone(),
        });
        Ok(RunCall {
            ticket,
            wallet: kept.wallet,
            descriptors: kept.descriptors,
            rescan,
            scanned: self.scanned(node),
            records: self.watch.records.0.clone(),
            screen: !self.watch.wallet_file_shown,
            resume: Resume::FromItem2,
            cancel,
            scan_from,
            plan,
            tip,
            observe,
            generation: self.generation,
        })
    }

    /// "Watch this setup" (row E5): a run at item 2 on the N step 5's set id
    /// names; step 5's results become the kept results.
    pub fn begin_watch(&mut self, node: &mut Node) -> Result<RunCall, Gate> {
        let gate = self.watch_gate(node);
        if !gate.enabled {
            return Err(gate);
        }
        let kept = self.step5_kept(node).ok_or_else(|| gate.clone())?;
        self.start(node, kept, false, false)
    }

    /// MOH R4: "Watch this Refugium" after A5's save: as [`Self::begin_watch`], with no
    /// wallet-file screen; a wallet Core lacks is created at item 3 (today's second click goes).
    pub fn begin_watch_saved(&mut self, node: &mut Node) -> Result<RunCall, Gate> {
        let call = self.begin_watch(node)?;
        // The screen is not shown again this session (as row E7's second click sets it).
        self.watch.wallet_file_shown = true;
        Ok(RunCall {
            screen: false,
            ..call
        })
    }

    /// Try again, Retry or Check again (row E6): a run at item 2 with the
    /// kept results.
    pub fn begin_again(&mut self, node: &mut Node) -> Result<RunCall, Gate> {
        let gate = self.again_gate(node);
        if !gate.enabled {
            return Err(gate);
        }
        let kept = self
            .kept_at(node)
            .map(|k| k.kept.clone())
            .ok_or_else(|| gate.clone())?;
        self.start(node, kept, true, false)
    }

    /// "Create the wallet" at item 3's screen (row E7): the run goes on with
    /// `createwallet`; the screen is not shown again this session.
    pub fn begin_create_the_wallet(&mut self, node: &mut Node) -> Result<RunCall, Gate> {
        let Some(mut call) = self.watch.running.as_mut().and_then(|r| r.paused.take()) else {
            return Err(Gate {
                enabled: false,
                reason: None,
            });
        };
        node.set_run_waits(false);
        self.watch.wallet_file_shown = true;
        call.resume = Resume::CreateWallet;
        call.screen = false;
        Ok(call)
    }

    /// "Back" at item 3's screen (row E8): the run ends with no further call
    /// and no wallet; step 5's results stay, no longer kept results. Returns
    /// whether the run was at that screen.
    pub fn back_at_wallet_file(&mut self, node: &mut Node) -> bool {
        let Some(call) = self.watch.running.as_mut().and_then(|r| r.paused.take()) else {
            return false;
        };
        self.watch.running = None;
        self.watch.kept = None;
        self.watch.latest = None;
        node.finish_job(call.ticket, refugium_node::job::JobEnd::default());
        true
    }

    /// A run that never ran (its thread could not start): the lock is given
    /// back and the run ends with no call (as row E8).
    pub fn abandon_run(&mut self, node: &mut Node, call: RunCall) {
        self.watch.running = None;
        self.watch.kept = None;
        node.abandon(call.ticket);
    }

    /// The run reported its next item, at clock value `now`.
    pub fn run_progress(&mut self, p: Progress, now: Duration) {
        let Some(r) = self.watch.running.as_mut() else {
            return;
        };
        match p {
            Progress::Usable => {
                if self.watch.session_setup.is_none() {
                    self.watch.session_setup = Some(r.set_id.clone());
                }
            }
            Progress::Importing => {
                // Item 6: "Before its first call, Refugium clears 'scanned'."
                self.watch.scanned = None;
                r.phase = Phase::Importing;
                r.long_start.get_or_insert(now);
            }
            Progress::Rescan => {
                // Item 5c: Refugium clears "scanned" before the rescan.
                self.watch.scanned = None;
                r.phase = Phase::Rescan;
                r.long_start.get_or_insert(now);
            }
            Progress::ScanningAgain => {
                r.phase = match r.phase {
                    Phase::Rescan | Phase::AgainAfterRescan => Phase::AgainAfterRescan,
                    _ => Phase::AgainAfterImport,
                };
            }
            // Erratum D24-E10: who holds the lock, or the wait ended. Once
            // Cancel is pressed, a late report shows nothing.
            Progress::LockWait(w) => {
                r.lock_wait = w.filter(|_| !r.cancel.load(Ordering::SeqCst));
            }
        }
    }

    /// Cancel, while a scan record write waits for the lock (erratum
    /// D24-E10): the run's write stops waiting (before a scan: no scan, row
    /// E38 or E39; at row E13's end: the end is not written), and the wait's
    /// lines and Cancel go at once. Returns whether a wait was shown.
    pub fn cancel_lock_wait(&mut self) -> bool {
        let Some(r) = self.watch.running.as_mut() else {
            return false;
        };
        if r.lock_wait.take().is_none() {
            return false;
        }
        r.cancel.store(true, Ordering::SeqCst);
        true
    }

    /// A run ended, or waits at item 3's screen: the node takes its end (row
    /// N6), and step 6 and the session facts its outcome.
    pub fn finish_run(&mut self, node: &mut Node, done: RunDone) {
        if done.call.generation != self.generation {
            // Another wallet was opened while it ran: neither its birth nor its Watching is this
            // one's. A run that waits at item 3's screen has nobody left to answer it.
            self.watch.running = None;
            if let (_, _, Some(call)) = done.finish(node) {
                node.abandon(call.ticket);
            }
            return;
        }
        let wallet = done.call.wallet.clone();
        let (started, run_tip) = (done.started, done.call.tip);
        let observed = done.observed.clone();
        let late = done.held_late.map(|since| late_text(since, done.call.plan));
        if late.is_some() || done.elsewhere {
            // An end this session saw was another start's: the offer stands.
            self.watch.scanned = None;
        }
        let rescanned = done.call.observe.rescan_from.is_some()
            && matches!(
                done.outcome,
                Outcome::Watching {
                    completed: true,
                    ..
                }
            );
        let watched = matches!(done.outcome, Outcome::Watching { .. });
        let place = (
            done.call.values().port,
            done.call.values().cookie_file.clone(),
        );
        let (outcome, reply, paused) = done.finish(node);
        let txcount = match &outcome {
            Outcome::Watching { txcount, .. } => *txcount,
            _ => None,
        };
        if let Some(call) = paused {
            if let Some(r) = self.watch.running.as_mut() {
                r.paused = Some(call);
                // D24-E5: the Run's line now says it waits for the holder.
                node.set_run_waits(true);
            } else {
                // A defence: no run is recorded; give the lock back.
                node.abandon(call.ticket);
            }
            return;
        }
        self.watch.running = None;
        if let (Some(s), true) = (started, watched) {
            self.record_start(s, run_tip);
        }
        if rescanned {
            self.mark_rescanned();
        }
        self.apply_observed(node, observed);
        let mut refusal = None;
        let ended = match (outcome, reply) {
            // Row E18: no result; the node's results epoch has moved.
            (_, Some(Reply::NotReachable { .. })) => None,
            (Outcome::Ended, Some(r)) => Some(Ended::CoreRefused(r.text().unwrap_or_default())),
            (Outcome::Unreadable(m), _) => Some(Ended::CoreRefused(run::unreadable_text(m))),
            (Outcome::WalletUnusable, _) => Some(Ended::WalletUnusable(wallet)),
            (Outcome::Scanning(p), _) => Some(Ended::Scanning(p)),
            (Outcome::ImportFailed(m), _) => Some(Ended::ImportFailed(m)),
            (Outcome::RecordUnwritable { refusal: r, rescan }, _) => {
                // With the network-folder note, or Cancel's text (erratum
                // D24-E10).
                let text = refusal_text(&r);
                if rescan {
                    // Row E38: item 5c found what row E11 finds; no scan
                    // started, "scanned" was not cleared: Watching with the
                    // offer, and the refusal under it.
                    refusal = Some(text);
                    Some(Ended::Watching)
                } else {
                    // Row E39: a descriptor is missing and was not imported.
                    Some(Ended::RecordUnwritable(text))
                }
            }
            (
                Outcome::Watching {
                    completed, recent, ..
                },
                _,
            ) => {
                if (completed || recent) && late.is_none() {
                    // Row E13, or an earlier session's recent end (erratum
                    // D24-E6): with the run's port and cookie file.
                    self.watch.scanned = Some(place);
                }
                Some(Ended::Watching)
            }
            (Outcome::Ended | Outcome::WalletFile, _) => None,
        };
        self.watch.latest = ended.map(|ended| Latest {
            ended,
            txcount,
            refusal,
            late: late.clone(),
            serial: self.serial,
            epoch: node.results_epoch(),
            generation: self.generation,
        });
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

    /// Press Try again, Retry or Check again and run step 6 on this thread.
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

    /// Press "Create the wallet" and run the rest of step 6 on this thread.
    pub fn create_the_wallet(
        &mut self,
        node: &mut Node,
        core: &mut dyn Core,
        clock: &dyn Clock,
        now: Duration,
    ) -> Result<(), Gate> {
        let call = self.begin_create_the_wallet(node)?;
        self.drive(node, call, core, clock, now);
        Ok(())
    }

    /// Whether a run is in progress (waiting at item 3's screen included).
    pub fn run_in_progress(&self) -> bool {
        self.watch.running.is_some()
    }

    /// Whether the elapsed-time display runs (the screen redraws it once a
    /// minute while it does).
    pub fn elapsed_runs(&self) -> bool {
        self.watch
            .running
            .as_ref()
            .is_some_and(|r| r.long_start.is_some() && r.paused.is_none())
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
            amber: false,
            elapsed: Vec::new(),
            actions: Vec::new(),
            continue_enabled: false,
            continue_reason: None,
            found: None,
        };
        if let Some(r) = &self.watch.running {
            if r.paused.is_some() {
                s.state = Step6State::WalletFile;
                s.lines = vec![WALLET_FILE_TEXT.to_owned(), WALLET_FILE_NEXT.to_owned()];
                s.actions = vec![
                    Action {
                        label: CREATE_WALLET_LABEL,
                        gate: Gate::on(),
                    },
                    Action {
                        label: WALLET_FILE_BACK_LABEL,
                        gate: Gate::on(),
                    },
                ];
                return s;
            }
            s.state = Step6State::InProgress;
            let blockfilter = || {
                mr_codec::export::rescan_rule(crate::restore::session_network())[1].replace('`', "")
            };
            s.lines = match r.phase {
                Phase::Started => vec![JobKind::Run.line().to_owned()],
                Phase::Importing => vec![blockfilter(), IMPORTING_TEXT.to_owned()],
                Phase::AgainAfterImport => vec![blockfilter(), SCANNING_AGAIN_TEXT.to_owned()],
                Phase::Rescan => vec![RESCAN_TEXT.to_owned()],
                Phase::AgainAfterRescan => {
                    vec![RESCAN_TEXT.to_owned(), SCANNING_AGAIN_TEXT.to_owned()]
                }
            };
            s.amber = matches!(r.phase, Phase::Rescan | Phase::AgainAfterRescan);
            // Erratum D24-E10: a scan record write waits for its lock.
            if let Some(w) = &r.lock_wait {
                s.lines.extend(lock_wait_lines(w));
                s.actions = vec![Action {
                    label: CANCEL_LABEL,
                    gate: Gate::on(),
                }];
            }
            if let Some(start) = r.long_start {
                s.elapsed = vec![
                    ELAPSED_LEAD.to_owned(),
                    elapsed_line(now.saturating_sub(start)),
                ];
            }
            return s;
        }
        if let Some(l) = self.latest(node).filter(|l| l.serial == self.serial) {
            let again = |label| Action {
                label,
                gate: self.again_gate(node),
            };
            s.lines = ended_lines(&l.ended);
            match &l.ended {
                Ended::WalletUnusable(_) => {
                    s.state = Step6State::WalletUnusable;
                }
                Ended::Scanning(_) => {
                    s.state = Step6State::Scanning;
                    s.actions = vec![again(CHECK_AGAIN_LABEL)];
                }
                Ended::ImportFailed(_) => {
                    s.state = Step6State::ImportFailed;
                    s.actions = vec![again(TRY_AGAIN_LABEL)];
                }
                Ended::CoreRefused(_) => {
                    s.state = Step6State::CoreRefused;
                    s.actions = vec![again(RETRY_LABEL)];
                }
                Ended::RecordUnwritable(_) => {
                    s.state = Step6State::RecordUnwritable;
                    s.actions = vec![again(RETRY_LABEL)];
                }
                Ended::Watching => {
                    s.state = Step6State::Watching;
                    s.continue_enabled = self.kept_at(node).is_some();
                    s.found = l.txcount.map(holds_text);
                    // Item 5a: the rescan offer (rescan ruling 2026-10-21),
                    // with row E38's refusal under it.
                    if self.offered(node) {
                        s.lines = std::iter::once(l.late.as_ref())
                            .map(|late| {
                                late.map(|l| l.offer.clone())
                                    .unwrap_or_else(|| OFFER_TEXT.to_owned())
                            })
                            .chain(l.refusal.clone())
                            .collect();
                        s.amber = true;
                        s.actions = vec![Action {
                            label: RESCAN_LABEL,
                            gate: self.rescan_gate(node),
                        }];
                    }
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
        if let Some(r) = &self.watch.running {
            return if matches!(r.phase, Phase::Rescan | Phase::AgainAfterRescan) {
                Amounts::Rescanning
            } else {
                Amounts::RunInProgress
            };
        }
        match self.latest(node).map(|l| &l.ended) {
            Some(Ended::Watching) => Amounts::Watching,
            Some(Ended::WalletUnusable(_)) => Amounts::RunEnded(Step6State::WalletUnusable),
            Some(Ended::Scanning(_)) => Amounts::RunEnded(Step6State::Scanning),
            Some(Ended::ImportFailed(_)) => Amounts::RunEnded(Step6State::ImportFailed),
            Some(Ended::CoreRefused(_)) => Amounts::RunEnded(Step6State::CoreRefused),
            Some(Ended::RecordUnwritable(_)) => Amounts::RunEnded(Step6State::RecordUnwritable),
            None => Amounts::CheckAgain,
        }
    }
}

/// The texts of the state a run ended in, as step 6 shows them.
fn ended_lines(ended: &Ended) -> Vec<String> {
    match ended {
        Ended::WalletUnusable(n) => vec![wallet_unusable_text(n)],
        Ended::Scanning(p) => vec![scanning_text(*p)],
        Ended::ImportFailed(m) => std::iter::once(IMPORT_FAILED_TEXT.to_owned())
            .chain(m.iter().cloned())
            .collect(),
        Ended::CoreRefused(t) | Ended::RecordUnwritable(t) => vec![t.clone()],
        Ended::Watching => Vec::new(),
    }
}
