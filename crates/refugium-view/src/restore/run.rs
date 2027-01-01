//! Restore step 6's run (SPEC_no_trace 4.6; the Run job of §4.2.1's jobs table): the chains of the
//! kept results are loaded into the [`LocalWallet`], Bitcoin Core works out the same first
//! addresses, then the blocks are read from the birth, or from where the last reading ended. It
//! runs on a worker thread; it reports what the screen shows next ([`Progress`]) and ends with a
//! [`RunDone`] the model takes back ([`crate::restore::RestoreModel::finish_run`]). No timer, no
//! clock, no poll (ruling S1): every call waits as long as Core takes.

use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use mr_codec::api::WatchDescriptor;
use refugium_node::core::{Core, Method};
use refugium_node::job::{JobEnd, JobRun};
use refugium_node::node::{Clock, Node, NodeValues, Ticket, Tip};
use refugium_node::reply::{self, Reply};
use serde_json::value::RawValue;
use serde_json::{Value, json};

use crate::local::core::stop_text;
use crate::local::read::{ReadStep, ReadStop, catch_up, same_addresses};
use crate::local::{ItemKey, LocalWallet, State};

/// `watch-` and the set id's first 8 characters: the Refugium's name in memory.
pub fn wallet_name(set_id: &str) -> String {
    let first8: String = set_id.chars().take(8).collect();
    format!("watch-{first8}")
}

/// What the run reports to the model while it runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Progress {
    /// The run has begun: the session's setup, if there is none yet.
    Usable,
    /// A restore's first reading starts at block `from`, found with the tip at `tip`.
    Started {
        /// The first block.
        from: u64,
        /// The session tip's height.
        tip: u64,
    },
    /// More addresses than a moment's work are being worked out.
    Deriving,
    /// The blocks up to `height` are read.
    Block {
        /// The last block read.
        height: u64,
        /// The node's last block.
        tip: u64,
    },
}

/// A run, started: the lock it holds and the kept results it uses.
#[derive(Debug)]
pub struct RunCall {
    pub(crate) ticket: Ticket,
    pub(crate) wallet: String,
    pub(crate) descriptors: Vec<WatchDescriptor>,
    /// What the descriptors were worked out from ([`crate::local::inputs_id`]).
    pub(crate) inputs: String,
    /// "Read the chain again" or "Scan again from block": start over.
    pub(crate) again: bool,
    /// Walk-create F10: the first block when every seed was born in the sitting.
    pub(crate) scan_from: Option<u64>,
    /// MOH R4: where a restore's first reading starts, found in the run once Core is asked.
    pub(crate) plan: StartPlan,
    /// `scan_from` and the birth's height of the wallet state when the run started.
    pub(crate) recorded: Recorded,
    /// The session tip's height when the run started (the search for H(t) is over `0..=tip`).
    pub(crate) tip: u64,
    /// MOH 5.3: the birth observation.
    pub(crate) observe: ObservePlan,
    /// Set by Cancel, and when the work this run is for has ended.
    pub(crate) cancel: Arc<AtomicBool>,
    /// The inputs the run was started with: its end counts for no others.
    pub(crate) generation: u64,
    /// Where what is read is kept.
    pub(crate) local: LocalWallet,
    /// The open item the work belongs to, and its record of the chain.
    pub(crate) item: Option<ItemKey>,
    pub(crate) held: Option<Vec<u8>>,
}

/// What the wallet state said when a run started.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Recorded {
    /// The first block of the first reading.
    pub from: Option<u64>,
    /// The birth's height.
    pub birth: Option<u64>,
}

/// Walk-create F10 (Brian 2026-12-11): the blocks before the approval's height, or before a birth,
/// that a first reading also reads (reorgs).
pub const BORN_MARGIN_BLOCKS: u64 = 144;

/// MOH R4 (RW-7): how a restore's first import finds its start S.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StartPlan {
    /// The whole chain (a created wallet's own start, or no session tip).
    Whole,
    /// Code 1's birth: S = min(`height`, H(`date`)) - 144, `date` as Unix time at 00:00 UTC.
    Birth {
        /// Code 1's height.
        height: u64,
        /// Code 1's date, 00:00 UTC.
        date: u64,
    },
    /// A month: S = H(`first`) - 144, `first` the first day of the month before, 00:00 UTC.
    Month {
        /// The Unix time.
        first: u64,
    },
    /// No month: S is this floor (0 when it is above the tip).
    Floor(u64),
}

/// MOH 5.3: what a run knows of the wallet's birth, for the birth observation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct ObservePlan {
    /// The held birth's height and whether it is fixed; `None`: no birth held.
    pub held: Option<(u64, bool)>,
    /// The scan floor of this network at the session tip (0 when above the tip).
    pub floor: u64,
    /// This run is the one catch-up of an opening: with no whole reading it observes (a held birth
    /// only).
    pub catch_up: bool,
    /// "Scan again from block <floor>": where the reading starts over.
    pub rescan_from: Option<u64>,
    /// "Nothing is missing": the new blocks and the check alone.
    pub only: bool,
}

/// MOH 5.3: the birth an observation sets.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Observed {
    pub height: u64,
    /// The UTC date, ISO.
    pub date: String,
    pub fixed: bool,
}

/// The first block for a born-in-sitting card: `None` without one, without a session tip, or when
/// the approval's reference is past this node's tip.
pub(crate) fn scan_from(born: Option<Tip>, tip: Option<Tip>) -> Option<u64> {
    let (b, t) = (born?, tip?);
    (b.blocks <= t.blocks && b.mediantime <= t.mediantime)
        .then(|| b.blocks.saturating_sub(BORN_MARGIN_BLOCKS))
}

impl RunCall {
    /// The values the job uses ("Which values a job uses").
    pub fn values(&self) -> &NodeValues {
        self.ticket.values()
    }
}

/// How a run ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Outcome {
    /// The chain is read to the node's last block.
    Watching {
        /// The transactions of this Refugium.
        txcount: u64,
    },
    /// Cancel, or the work ended: the blocks up to `height` are read, 0 for none.
    Stopped { height: u64 },
    /// Bitcoin Core works out another address than this program.
    AddressMismatch,
    /// The reading could not end, with the reason.
    Failed(String),
    /// A reply ended it (rows E18, E22): the reply is in the job's end. Without one, there was
    /// nothing to check.
    Ended,
    /// A result the run cannot read: Core refused, as for a body that is not
    /// a JSON-RPC reply (row R8's "the HTTP status").
    Unreadable(Method),
}

/// A run, ended, for the model.
#[derive(Debug)]
pub struct RunDone {
    pub(crate) call: RunCall,
    pub(crate) end: JobEnd,
    pub(crate) outcome: Outcome,
    /// MOH 5.3: the birth this run's observation sets.
    pub(crate) observed: Option<Observed>,
}

impl RunDone {
    /// The run's ticket back to the node.
    pub(crate) fn finish(self, node: &mut Node) -> (Outcome, Option<Reply>) {
        let reply = self.end.reply.clone();
        node.finish_job(self.call.ticket, self.end);
        (self.outcome, reply)
    }
}

/// The text Core refused shows for a result the run cannot read.
pub(crate) fn unreadable_text(method: Method) -> String {
    Reply::CoreRefused {
        method,
        message: reply::http_status_text(200),
    }
    .text()
    .unwrap_or_default()
}

fn value(raw: &RawValue) -> Option<Value> {
    serde_json::from_str(raw.get()).ok()
}

/// `floor(x × 100)` of a JSON number's decimal text, never through `f64`.
pub(crate) fn percent_floor(text: &str) -> Option<u32> {
    let t = text.trim();
    let (mantissa, exp) = match t.find(['e', 'E']) {
        Some(i) => (&t[..i], t[i + 1..].parse::<i32>().ok()?),
        None => (t, 0),
    };
    if mantissa.starts_with('-') {
        return Some(0);
    }
    let mantissa = mantissa.strip_prefix('+').unwrap_or(mantissa);
    let (int, frac) = match mantissa.split_once('.') {
        Some((i, f)) => (i, f),
        None => (mantissa, ""),
    };
    if !(int.bytes().all(|b| b.is_ascii_digit()) && frac.bytes().all(|b| b.is_ascii_digit())) {
        return None;
    }
    let digits = format!("{int}{frac}");
    // The decimal point sits after `point` digits of `digits` in x × 100.
    let point = i64::try_from(int.len()).ok()? + i64::from(exp) + 2;
    if point <= 0 {
        return Some(0);
    }
    let point = usize::try_from(point).ok()?;
    let whole: String = if point >= digits.len() {
        let pad = point - digits.len();
        if pad > 12 {
            return Some(u32::MAX);
        }
        format!("{digits}{}", "0".repeat(pad))
    } else {
        digits[..point].to_owned()
    };
    let whole = whole.trim_start_matches('0');
    if whole.is_empty() {
        return Some(0);
    }
    Some(whole.parse::<u32>().unwrap_or(u32::MAX))
}

/// One run's calls, on one job.
struct Steps<'a, 'r> {
    job: JobRun<'a>,
    call: &'r RunCall,
    report: &'r mut dyn FnMut(Progress),
    /// MOH 5.3: the birth the observation sets.
    observed: Option<Observed>,
}

/// Why the steps stopped early.
enum Stop {
    /// An outcome other than an ended reply.
    Outcome(Outcome),
    /// A reply ended the job.
    Reply,
}

type Step<T> = Result<T, Stop>;

impl Steps<'_, '_> {
    fn call(&mut self, method: Method, params: Vec<Value>) -> Step<Box<RawValue>> {
        (self.job.call(None, method, params)).map_err(|_| Stop::Reply)
    }

    /// The state of this run's Refugium; its work has ended when there is none.
    fn state(&self) -> Step<State> {
        (self
            .call
            .local
            .state()
            .filter(|s| s.wallet == self.call.wallet))
        .ok_or(Stop::Outcome(Outcome::Stopped { height: 0 }))
    }

    /// How a stopped reading ends the run.
    fn stop(&mut self, why: ReadStop) -> Stop {
        Stop::Outcome(match why {
            ReadStop::Ask(method, failure) => {
                self.job.fail(method, failure);
                return Stop::Reply;
            }
            ReadStop::Unreadable(method) => Outcome::Unreadable(method),
            ReadStop::Cancelled => Outcome::Stopped {
                height: self.state().map_or(0, |s| read_to(&s)),
            },
            ReadStop::Restart => Outcome::Ended,
            other @ (ReadStop::Moving | ReadStop::CoinDiffers | ReadStop::Behind) => {
                Outcome::Failed(refugium_words::restore::stopped_reading(stop_text(&other)))
            }
        })
    }

    /// Read the chain to the node's last block.
    fn catch_up(&mut self, may_restart: bool) -> Step<()> {
        let (job, report) = (&mut self.job, &mut *self.report);
        let end = catch_up(
            &mut |method, params| job.call_raw(None, method, params),
            &self.call.local,
            may_restart,
            &self.call.cancel,
            &mut |step| {
                report(match step {
                    ReadStep::Deriving => Progress::Deriving,
                    ReadStep::Block { height, tip } => Progress::Block { height, tip },
                });
            },
        );
        end.map_err(|why| self.stop(why))?;
        self.job.check_cookie().map_err(|_| Stop::Reply)
    }

    fn load(&mut self) -> Step<()> {
        let c = self.call;
        let held = c.held.as_deref();
        (c.local)
            .load(
                &c.cancel,
                c.item.clone(),
                &c.wallet,
                &c.descriptors,
                &c.inputs,
                held,
            )
            .map_err(|why| self.stop(why))
    }

    /// Whether Bitcoin Core works out the same first addresses.
    fn check_addresses(&mut self) -> Step<()> {
        let job = &mut self.job;
        let mut ask = |method, params| job.call_raw(None, method, params);
        match same_addresses(&mut ask, &self.call.local) {
            Ok(true) => Ok(()),
            Ok(false) => Err(Stop::Outcome(Outcome::AddressMismatch)),
            Err(why) => Err(self.stop(why)),
        }
    }

    fn reset(&mut self, start: u64, again: bool) -> Step<()> {
        let c = self.call;
        (c.local.reset(&c.cancel, start, again)).map_err(|why| self.stop(why))
    }

    /// The median time of the block at `height`: `getblockhash`, then `getblockheader`.
    fn block_median(&mut self, height: u64) -> Step<u64> {
        let unreadable = || Stop::Outcome(Outcome::Unreadable(Method::GetBlockHeader));
        let hash = self.call(Method::GetBlockHash, vec![json!(height)])?;
        let hash = value(&hash).ok_or_else(unreadable)?;
        let header = self.call(Method::GetBlockHeader, vec![hash])?;
        value(&header)
            .and_then(|v| v.get("mediantime").and_then(Value::as_u64))
            .ok_or_else(unreadable)
    }

    /// H(t): the highest block whose median time is before `t`, over `0..=tip`.
    fn h_of(&mut self, t: u64) -> Step<u64> {
        let mut stop = None;
        let tip = self.call.tip;
        let found = refugium_node::birth::h_of_t(
            &mut |h| match self.block_median(h) {
                Ok(m) => Ok(m),
                Err(e) => {
                    stop = Some(e);
                    Err(refugium_node::core::Failure::Rpc {
                        code: -1,
                        message: String::new(),
                    })
                }
            },
            tip,
            t,
        );
        match (found, stop) {
            (Ok(h), _) => Ok(h),
            (Err(_), Some(e)) => Err(e),
            (Err(_), None) => Err(Stop::Reply),
        }
    }

    /// MOH R4: S for a restore's first reading (the spec's scan start); `None`: the whole chain.
    fn resolve_start(&mut self) -> Step<Option<u64>> {
        Ok(Some(match self.call.plan {
            StartPlan::Whole => return Ok(None),
            StartPlan::Birth { height, date } => height
                .min(self.h_of(date)?)
                .saturating_sub(BORN_MARGIN_BLOCKS),
            StartPlan::Month { first } => self.h_of(first)?.saturating_sub(BORN_MARGIN_BLOCKS),
            StartPlan::Floor(floor) => floor,
        }))
    }

    /// Start over at `s`, a start this run has found, and say so.
    fn begin_at(&mut self, s: u64) -> Step<()> {
        self.reset(s, false)?;
        (self.report)(Progress::Started {
            from: s,
            tip: self.call.tip,
        });
        Ok(())
    }

    /// The start that code 1 or a month typed since asks for, when it is before `from`.
    fn earlier_start(&mut self, from: u64) -> Step<Option<u64>> {
        let asked = match self.call.plan {
            StartPlan::Month { .. } => true,
            // The birth this program observed stands up to the margin below the first block read.
            StartPlan::Birth { height, .. } => {
                let own =
                    self.call.recorded.birth == Some(height) && height + BORN_MARGIN_BLOCKS >= from;
                height < from && !own
            }
            StartPlan::Whole | StartPlan::Floor(_) => false,
        };
        if !asked {
            return Ok(None);
        }
        Ok(self.resolve_start()?.filter(|s| (*s).max(1) < from))
    }

    /// Where the reading starts, SPEC_no_trace 4.6 step 3.
    fn choose_start(&mut self) -> Step<()> {
        let c = self.call;
        let state = self.state()?;
        let from = state.from;
        if c.again {
            return self.reset(c.observe.rescan_from.unwrap_or(from), true);
        }
        if state.top.is_none() && !state.again {
            if let Some(s) = c.scan_from {
                return self.reset(s, false);
            }
            if let (StartPlan::Floor(_), Some(r)) = (c.plan, c.recorded.from) {
                return self.reset(r, false);
            }
            // The earlier scan may have been saved without its reading. Neither a
            // later code 1 nor a later month should skip the blocks it covered.
            // An explicit rescan and an explicit starting block were handled above.
            let hint = matches!(c.plan, StartPlan::Birth { .. } | StartPlan::Month { .. });
            let recorded = c.recorded.from.filter(|_| hint);
            return match self.resolve_start()? {
                Some(s) => match recorded.filter(|r| *r < s) {
                    Some(r) => self.reset(r, false),
                    None => self.begin_at(s),
                },
                None => self.reset(0, false),
            };
        }
        if let Some(s) = self.earlier_start(from)? {
            return self.begin_at(s);
        }
        match c.recorded.from {
            Some(r) if state.top.is_some() && !state.again && r.max(1) < from => {
                self.reset(r, false)
            }
            _ => Ok(()),
        }
    }

    /// MOH 5.3: the birth observation (a check event or a catch-up): F is the lowest block of a
    /// payment. One fixes the birth at F - 144 (a fixed birth only ever moves earlier); none rolls
    /// an unfixed birth to T - 144 when that is later. `check`: a check event, which may set a
    /// birth where none is held; a catch-up may not.
    fn observe(&mut self, check: bool) -> Step<()> {
        let unreadable = || Stop::Outcome(Outcome::Unreadable(Method::GetBlockchainInfo));
        let info = self.call(Method::GetBlockchainInfo, vec![])?;
        let info = value(&info).ok_or_else(unreadable)?;
        if !check && info.get("initialblockdownload").and_then(Value::as_bool) != Some(false) {
            return Ok(());
        }
        let tip = info
            .get("blocks")
            .and_then(Value::as_u64)
            .ok_or_else(unreadable)?;
        let (target, fixed) = match self.call.local.first_height() {
            Some(f) => (f.saturating_sub(BORN_MARGIN_BLOCKS), true),
            None => (tip.saturating_sub(BORN_MARGIN_BLOCKS), false),
        };
        let apply = match (self.call.observe.held, fixed) {
            (None, _) => check,
            (Some((h, true)), true) => target < h,
            (Some((_, true)), false) => false,
            (Some(_), true) => true,
            (Some((h, false)), false) => target > h,
        };
        if apply {
            let time = self.block_median(target)?;
            let date = chrono::DateTime::from_timestamp(i64::try_from(time).unwrap_or(0), 0)
                .map(|t| t.format("%Y-%m-%d").to_string())
                .ok_or(Stop::Outcome(Outcome::Unreadable(Method::GetBlockHeader)))?;
            self.observed = Some(Observed {
                height: target,
                date,
                fixed,
            });
        }
        Ok(())
    }

    /// MOH 5.3: whether a whole reading that started at `s` counts as a check event.
    fn counts(&self, s: u64) -> bool {
        let o = &self.call.observe;
        s <= o.floor || o.held.is_some_and(|(h, _)| s <= h)
    }

    fn all(&mut self) -> Step<Outcome> {
        if self.call.observe.only {
            self.load()?;
            if !self.state()?.ready() {
                return Ok(Outcome::Ended);
            }
            self.catch_up(false)?;
            self.observe(true)?;
        } else {
            (self.report)(Progress::Usable);
            self.load()?;
            self.check_addresses()?;
            self.choose_start()?;
            self.catch_up(true)?;
            let state = self.state()?;
            if state.owed {
                if self.counts(first_block(state.from)) {
                    self.observe(true)?;
                }
            } else if self.call.observe.catch_up && self.call.observe.held.is_some() {
                self.observe(false)?;
            }
        }
        Ok(Outcome::Watching {
            txcount: self.state()?.txcount(),
        })
    }
}

/// The start a reading from `from` stands for: block 0 pays nobody, so 1 is the whole chain.
pub(crate) fn first_block(from: u64) -> u64 {
    if from == 1 { 0 } else { from }
}

/// The last block that is read for every chain; 0 for none.
fn read_to(state: &State) -> u64 {
    match (&state.behind, &state.top) {
        (Some(b), _) => b.next.saturating_sub(1),
        (None, Some(top)) => top.height,
        (None, None) => 0,
    }
}

/// Run step 6 (on a worker thread), each call through "Replies after Connect"; `report` is told
/// what the screen shows next.
pub fn run_watch(
    call: RunCall,
    core: &mut dyn Core,
    clock: &dyn Clock,
    report: &mut dyn FnMut(Progress),
) -> RunDone {
    let (outcome, end, observed) = {
        let mut steps = Steps {
            job: JobRun::new(&call.ticket, core, clock),
            call: &call,
            report,
            observed: None,
        };
        let outcome = match steps.all() {
            Ok(o) | Err(Stop::Outcome(o)) => o,
            Err(Stop::Reply) => Outcome::Ended,
        };
        let observed = steps.observed.take();
        (outcome, steps.job.end(), observed)
    };
    RunDone {
        call,
        end,
        outcome,
        observed,
    }
}
