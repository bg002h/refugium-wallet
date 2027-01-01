//! Restore step 6's run (UI §12.1 "Step 6, Watch wallet", items 2 to 7; the
//! Run job of §4.2.1's jobs table): one pass from item 2 on the wallet N,
//! each Core call through "Replies after Connect" ([`JobRun`]). It runs on a
//! worker thread; it reports what the screen shows next ([`Progress`]) before
//! the call that starts it, and ends with a [`RunDone`] the model takes back
//! ([`crate::restore::RestoreModel::finish_run`]). At item 3's wallet-file
//! screen it stops with the job lock still held: the run waits there for the
//! holder's answer (rows E7 and E8). No timer, no clock, no poll (ruling S1):
//! every call waits as long as Core takes.

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use mr_codec::api::WatchDescriptor;
use refugium_node::core::{Core, Method};
use refugium_node::job::{JobEnd, JobRun};
use refugium_node::node::{Clock, Node, NodeValues, Ticket, Tip};
use refugium_node::reply::{self, Reply};
use serde_json::value::RawValue;
use serde_json::{Map, Value, json};

use super::lock_diag::LockWaiting;
use super::scan_record::{self, LockWait, RecordKey, ScanRecords, Unwritable};

/// At most this many objects per `importdescriptors` call (§12.1 item 6).
pub const IMPORT_BATCH: usize = 1_000;

/// §12.1 item 1: `watch-` followed by the set id's first 8 characters.
pub fn wallet_name(set_id: &str) -> String {
    let first8: String = set_id.chars().take(8).collect();
    format!("watch-{first8}")
}

/// What the run reports to the model while it runs, each before the call it
/// names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Progress {
    /// Item 4 passed: N is loaded and usable (the session's setup, if none).
    Usable,
    /// Item 6, before its first `importdescriptors` call: "scanned" is
    /// cleared, mr's line and the import text show, the elapsed-time display
    /// starts.
    Importing,
    /// Item 5c, before its first `rescanblockchain` call: "scanned" is
    /// cleared, the rescan text shows, the elapsed-time display starts
    /// (rescan ruling 2026-10-21).
    Rescan,
    /// Item 7, before each further `rescanblockchain` pass.
    ScanningAgain,
    /// A scan record write waits for the lock (erratum D24-E10, ratified,
    /// Brian 2026-10-21 ratification batch): who holds it, shown with Cancel; `None` when the wait
    /// ends.
    LockWait(Option<super::lock_diag::LockWaiting>),
}

/// Where a run starts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Resume {
    /// Row E5 or E6: item 2.
    FromItem2,
    /// Row E7: "Create the wallet" at item 3's screen.
    CreateWallet,
}

/// A run, started: the lock it holds and the kept results it uses.
#[derive(Debug)]
pub struct RunCall {
    pub(crate) ticket: Ticket,
    pub(crate) wallet: String,
    pub(crate) descriptors: Vec<WatchDescriptor>,
    /// Started from "Rescan the chain" (row E35): item 5c rescans when
    /// nothing is missing (rescan ruling 2026-10-21).
    pub(crate) rescan: bool,
    /// The session fact "scanned" when the run started: when it does not
    /// hold, item 5 looks for an earlier session's scan end (erratum D24-E6).
    pub(crate) scanned: bool,
    /// The scan record (STOP 1 ruled): read at item 5; a pending line when
    /// an import or rescan starts, the end at row E13 (whole-diff r1 C1).
    pub(crate) records: Arc<dyn ScanRecords>,
    /// Whether item 3 shows the wallet-file screen before a creation.
    pub(crate) screen: bool,
    pub(crate) resume: Resume,
    /// Walk-create F10: where an import (item 6) and its item 7 passes start, when every
    /// seed was born in the sitting; `None`: the whole chain.
    pub(crate) scan_from: Option<ScanFrom>,
    /// MOH R4: where a restore's first import starts, found in the run once Core is asked.
    pub(crate) plan: StartPlan,
    /// The session tip's height when the run started (the search for H(t) is over `0..=tip`).
    pub(crate) tip: u64,
    /// MOH 5.3: the birth observation.
    pub(crate) observe: ObservePlan,
    /// Set by Cancel while a scan record write waits for the lock (erratum
    /// D24-E10).
    pub(crate) cancel: Arc<AtomicBool>,
    /// The inputs the run was started with: its end counts for no others.
    pub(crate) generation: u64,
}

/// Walk-create F10 (Brian 2026-12-11): the margin before the approval's node median time,
/// and before its height, that an import and its passes also scan (reorgs, Core's own
/// 2-hour window comes on top).
pub const BORN_MARGIN_SECS: u64 = 86_400;
/// As [`BORN_MARGIN_SECS`], in blocks.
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
    /// This run is the one catch-up of an opening: with no scan it observes (a held birth only).
    pub catch_up: bool,
    /// "Scan again from block <floor>": the rescan's start.
    pub rescan_from: Option<u64>,
    /// "Nothing is missing": the run is the check alone, no other call.
    pub only: bool,
    /// Where the wallet's first scan started, as its state says (a created wallet's: its birth):
    /// the missing-payments line speaks for a late start then. `None`: item 5 compares Core's own
    /// import time with the plan's start.
    pub start: Option<u64>,
    /// The earliest block the state says was scanned: where the first scan started, or the floor
    /// after "Scan again from block <floor>". `None`: the state names no scan (a created wallet,
    /// or one Core held before this restore).
    pub scanned_from: Option<u64>,
    /// The plan's birth is a code 1 read in this sitting, not the one the opened wallet's state
    /// brought. A month is always typed in this sitting.
    pub birth_read: bool,
    /// The session tip's height (0 without one): a start above it is no block of this node yet.
    pub tip: u64,
}

/// MOH 5.3: the birth an observation sets.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Observed {
    pub height: u64,
    /// The UTC date, ISO.
    pub date: String,
    pub fixed: bool,
}

/// Where a born-in-sitting import starts: `importdescriptors`' `timestamp` and the
/// `start_height` of item 7's passes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScanFrom {
    /// `importdescriptors`' `timestamp`.
    pub time: u64,
    /// Each item 7 pass's `start_height`.
    pub height: u64,
}

/// The scan start for a born-in-sitting card: `None` (the whole chain) without one, without a
/// session tip, or when the approval's reference is past this node's tip.
pub(crate) fn scan_from(born: Option<Tip>, tip: Option<Tip>) -> Option<ScanFrom> {
    let (b, t) = (born?, tip?);
    if b.blocks > t.blocks || b.mediantime > t.mediantime {
        return None;
    }
    Some(ScanFrom {
        time: b.mediantime.saturating_sub(BORN_MARGIN_SECS),
        height: b.blocks.saturating_sub(BORN_MARGIN_BLOCKS),
    })
}

impl RunCall {
    /// The values the job uses ("Which values a job uses").
    pub fn values(&self) -> &NodeValues {
        self.ticket.values()
    }

    /// The scan record's key: this Connect's port and cookie file, and N.
    fn record_key(&self) -> RecordKey {
        RecordKey {
            port: self.values().port,
            cookie_file: self.values().cookie_file.clone(),
            wallet: self.wallet.clone(),
        }
    }
}

/// How a run ended, or where it waits.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Outcome {
    /// At item 3's wallet-file screen, the lock still held.
    WalletFile,
    /// Item 4 (row E9).
    WalletUnusable,
    /// Item 5 (row E30): `scanning`'s progress times 100, rounded down.
    Scanning(u32),
    /// Item 6 (row E14): each failed entry's `error.message`.
    ImportFailed(Vec<String>),
    /// Item 8: rows E11 and E12 (`completed` false: no scan ran) and E13
    /// (`completed` true: an import or item 5c's rescan ended without an
    /// error, with Core's RPC evidence of its end, so it sets "scanned").
    /// An import or rescan that returned without an error but without that
    /// evidence gives `completed` false: Watching with the offer, the
    /// pending line kept (whole-diff r1 C1). `recent`: item 5 found an earlier
    /// session's scan end within 24 hours (erratum D24-E6), which also sets
    /// "scanned".
    Watching {
        completed: bool,
        recent: bool,
        /// [W3d] The run's last `getwalletinfo` `txcount`.
        txcount: Option<u64>,
    },
    /// Rows E38 (`rescan`: item 5c) and E39 (item 6): N's pending line
    /// could not be written or read back, so no scan started and nothing
    /// changed (whole-diff r2 I1).
    RecordUnwritable { refusal: Unwritable, rescan: bool },
    /// A reply ended it (rows E18, E22): the reply is in the job's end.
    Ended,
    /// A result the run cannot read: Core refused, as for a body that is not
    /// a JSON-RPC reply (row R8's "the HTTP status").
    Unreadable(Method),
}

/// A run, ended (or waiting at item 3's screen), for the model.
#[derive(Debug)]
pub struct RunDone {
    pub(crate) call: RunCall,
    pub(crate) end: JobEnd,
    pub(crate) outcome: Outcome,
    /// MOH R4: S of an import this run started (0: the whole chain); `None`: it started none.
    pub(crate) started: Option<u64>,
    /// MOH 5.3: the birth this run's observation sets.
    pub(crate) observed: Option<Observed>,
    /// Core holds every descriptor, but its scan started later (at this time) than this restore's
    /// own start: no recorded or remembered end covers this restore.
    pub(crate) held_late: Option<u64>,
    /// The wallet's state speaks of blocks that the scan behind Core's wallet here did not reach:
    /// a scan that ended here in this session does not take the offer away.
    pub(crate) elsewhere: bool,
}

impl RunDone {
    /// The run's ticket back to the node (a run that waits keeps it).
    pub(crate) fn finish(self, node: &mut Node) -> (Outcome, Option<Reply>, Option<RunCall>) {
        let RunDone {
            call, end, outcome, ..
        } = self;
        if outcome == Outcome::WalletFile {
            return (outcome, None, Some(call));
        }
        let reply = end.reply.clone();
        node.finish_job(call.ticket, end);
        (outcome, reply, None)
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

fn members(raw: &RawValue) -> Option<HashMap<String, Box<RawValue>>> {
    serde_json::from_str(raw.get()).ok()
}

fn value(raw: &RawValue) -> Option<Value> {
    serde_json::from_str(raw.get()).ok()
}

/// `getwalletinfo`'s `lastprocessedblock.height` (Core 26.0 and 31.1).
fn last_processed(info: &HashMap<String, Box<RawValue>>) -> Option<u64> {
    info.get("lastprocessedblock")
        .and_then(|r| value(r))
        .and_then(|v| v.get("height").and_then(Value::as_u64))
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
    clock: &'a dyn Clock,
    /// [W3d] The last `getwalletinfo` `txcount` this run read.
    txcount_seen: Option<u64>,
    /// Where the import and its passes start (the call's, or found at its plan).
    scan_from: Option<ScanFrom>,
    /// S of the import this run started.
    started: Option<u64>,
    /// MOH 5.3: the birth the observation sets.
    observed: Option<Observed>,
    /// The latest `timestamp` of the wanted descriptors Core holds, when Core gives one.
    held_since: Option<u64>,
    /// As [`RunDone::held_late`].
    held_late: Option<u64>,
    /// As [`RunDone::elsewhere`].
    elsewhere: bool,
}

/// A scan record write's wait for the lock, told to the model as
/// [`Progress::LockWait`] and cancelled by its Cancel (erratum D24-E10).
struct RunWait<'w> {
    report: &'w mut dyn FnMut(Progress),
    cancel: &'w AtomicBool,
}

impl LockWait for RunWait<'_> {
    fn holder(&mut self, waiting: Option<&LockWaiting>) {
        (self.report)(Progress::LockWait(waiting.cloned()));
    }

    fn cancelled(&self) -> bool {
        self.cancel.load(Ordering::SeqCst)
    }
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
    fn n(&self) -> &str {
        &self.call.wallet
    }

    fn call(&mut self, wallet: bool, method: Method, params: Vec<Value>) -> Step<Box<RawValue>> {
        let w = wallet.then(|| self.call.wallet.clone());
        match self.job.call(w.as_deref(), method, params) {
            Ok(raw) => Ok(raw),
            Err(Reply::GoOnAtItem4) => Err(Stop::Outcome(Outcome::Ended)),
            Err(_) => Err(Stop::Reply),
        }
    }

    /// `getwalletinfo` on N, its members.
    fn walletinfo(&mut self) -> Step<HashMap<String, Box<RawValue>>> {
        let raw = self.call(true, Method::GetWalletInfo, vec![])?;
        let info =
            members(&raw).ok_or(Stop::Outcome(Outcome::Unreadable(Method::GetWalletInfo)))?;
        if let Some(n) = info
            .get("txcount")
            .and_then(|r| value(r))
            .and_then(|v| v.as_u64())
        {
            self.txcount_seen = Some(n);
        }
        Ok(info)
    }

    /// `getwalletinfo`'s `txcount` (item 7's reads).
    fn txcount(&mut self) -> Step<u64> {
        Ok(self.txcount_info()?.0)
    }

    /// `getwalletinfo`'s `txcount`, and its members.
    fn txcount_info(&mut self) -> Step<(u64, HashMap<String, Box<RawValue>>)> {
        let info = self.walletinfo()?;
        let n = info
            .get("txcount")
            .and_then(|r| value(r))
            .and_then(|v| v.as_u64())
            .ok_or(Stop::Outcome(Outcome::Unreadable(Method::GetWalletInfo)))?;
        Ok((n, info))
    }

    /// `rescanblockchain` with no arguments: its `stop_height`, `None` when
    /// null or absent ("May be null in rare cases if there was a reorg",
    /// Core 26.0 and 31.1 help).
    /// Walk-create F10: `start`, when given, is its `start_height`.
    fn rescan_pass(&mut self, start: Option<u64>) -> Step<Option<u64>> {
        let params = start.map(|h| vec![json!(h)]).unwrap_or_default();
        let raw = self.call(true, Method::RescanBlockchain, params)?;
        Ok(value(&raw).and_then(|v| v.get("stop_height").and_then(Value::as_u64)))
    }

    /// Items 2 and 3: N loaded, or `Outcome::WalletFile` at the screen.
    fn items_2_3(&mut self) -> Step<()> {
        if self.call.resume == Resume::CreateWallet {
            return self.create();
        }
        let raw = self.call(false, Method::ListWallets, vec![])?;
        let listed = value(&raw)
            .and_then(|v| v.as_array().cloned())
            .ok_or(Stop::Outcome(Outcome::Unreadable(Method::ListWallets)))?;
        if listed.iter().any(|w| w.as_str() == Some(self.n())) {
            return Ok(());
        }
        let raw = self.call(false, Method::ListWalletDir, vec![])?;
        let dir = value(&raw)
            .and_then(|v| v.get("wallets").and_then(Value::as_array).cloned())
            .ok_or(Stop::Outcome(Outcome::Unreadable(Method::ListWalletDir)))?;
        let in_dir = dir
            .iter()
            .any(|w| w.get("name").and_then(Value::as_str) == Some(self.n()));
        if in_dir {
            let n = self.call.wallet.clone();
            return match self.job.call(None, Method::LoadWallet, vec![json!(n)]) {
                // Row R6 (-35, already loaded): item 4 (row E20).
                Ok(_) | Err(Reply::GoOnAtItem4) => Ok(()),
                Err(_) => Err(Stop::Reply),
            };
        }
        if self.call.screen {
            return Err(Stop::Outcome(Outcome::WalletFile));
        }
        self.create()
    }

    /// Item 3's `createwallet`, with exactly the five named arguments.
    fn create(&mut self) -> Step<()> {
        let mut p = Map::new();
        p.insert("wallet_name".into(), json!(self.call.wallet));
        p.insert("disable_private_keys".into(), json!(true));
        p.insert("blank".into(), json!(true));
        p.insert("descriptors".into(), json!(true));
        p.insert("load_on_startup".into(), json!(false));
        match self.job.call_named(None, Method::CreateWallet, p) {
            Ok(_) => Ok(()),
            Err(_) => Err(Stop::Reply),
        }
    }

    /// Item 4.
    fn item_4(&mut self) -> Step<()> {
        let info = self.walletinfo()?;
        let flag = |k: &str| info.get(k).and_then(|r| value(r)).and_then(|v| v.as_bool());
        if flag("private_keys_enabled") != Some(false) || flag("descriptors") != Some(true) {
            return Err(Stop::Outcome(Outcome::WalletUnusable));
        }
        (self.report)(Progress::Usable);
        Ok(())
    }

    /// Item 5: the missing descriptors, in the export's order.
    fn item_5(&mut self) -> Step<Vec<WatchDescriptor>> {
        let info = self.walletinfo()?;
        let scanning = info.get("scanning").map(|r| r.get().trim().to_owned());
        if scanning.as_deref() != Some("false") {
            let p = info
                .get("scanning")
                .and_then(|r| members(r))
                .and_then(|m| m.get("progress").and_then(|p| percent_floor(p.get())))
                .unwrap_or(0);
            return Err(Stop::Outcome(Outcome::Scanning(p)));
        }
        let raw = self.call(true, Method::ListDescriptors, vec![])?;
        let listed = value(&raw)
            .and_then(|v| v.get("descriptors").and_then(Value::as_array).cloned())
            .ok_or(Stop::Outcome(Outcome::Unreadable(Method::ListDescriptors)))?;
        let held: Vec<String> = listed
            .iter()
            .filter_map(|d| d.get("desc").and_then(Value::as_str).map(str::to_owned))
            .collect();
        let wanted = &self.call.descriptors;
        self.held_since = listed
            .iter()
            .filter(|d| {
                let desc = d.get("desc").and_then(Value::as_str);
                wanted.iter().any(|w| Some(w.descriptor.as_str()) == desc)
            })
            .filter_map(|d| d.get("timestamp").and_then(Value::as_u64))
            .max();
        Ok(self
            .call
            .descriptors
            .iter()
            .filter(|w| !held.contains(&w.descriptor))
            .cloned()
            .collect())
    }

    /// Item 6: the import, in calls of at most [`IMPORT_BATCH`] objects.
    fn item_6(&mut self, missing: &[WatchDescriptor]) -> Step<()> {
        for batch in missing.chunks(IMPORT_BATCH) {
            let objects: Vec<Value> = batch
                .iter()
                .map(|w| {
                    let mut o: Value =
                        serde_json::from_str(&mr_codec::export::import_object(&w.descriptor))
                            .unwrap_or(Value::Null);
                    if let (Some(s), Some(m)) = (self.scan_from, o.as_object_mut()) {
                        m.insert("timestamp".to_owned(), json!(s.time));
                    }
                    o
                })
                .collect();
            let raw = self.call(true, Method::ImportDescriptors, vec![Value::Array(objects)])?;
            let entries = value(&raw)
                .and_then(|v| v.as_array().cloned())
                .ok_or(Stop::Outcome(Outcome::Unreadable(
                    Method::ImportDescriptors,
                )))?;
            let failed: Vec<String> = entries
                .iter()
                .filter(|e| e.get("success").and_then(Value::as_bool) != Some(true))
                .map(|e| {
                    e.get("error")
                        .and_then(|x| x.get("message"))
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_owned()
                })
                .collect();
            if !failed.is_empty() {
                return Err(Stop::Outcome(Outcome::ImportFailed(failed)));
            }
        }
        Ok(())
    }

    /// Item 7's passes, then the cookie read after its last reply. `stop`:
    /// item 5c's pass's `stop_height` (none for an import). Gives whether
    /// Core's RPC evidence of the scan's end holds (whole-diff r1 C1, rule
    /// 1): each `rescanblockchain` pass's `stop_height` is at or past the
    /// `lastprocessedblock` height of the `getwalletinfo` after it, and the
    /// last `getwalletinfo` shows `scanning` false.
    fn item_7(&mut self, before: u64, stop: Option<Option<u64>>) -> Step<bool> {
        let import = stop.is_none();
        let mut before = before;
        let mut stop = stop;
        let mut evidence = true;
        let (mut last, mut info) = self.txcount_info()?;
        loop {
            if let Some(s) = stop {
                evidence &= matches!((s, last_processed(&info)), (Some(s), Some(h)) if s >= h);
            }
            if last <= before {
                break;
            }
            (self.report)(Progress::ScanningAgain);
            // Walk-create F10: after a born-in-sitting import (item 6; item 5c gives a `stop`), each
            // pass starts at the scan-from height when this wallet has processed that far.
            let start = match (import, self.scan_from, last_processed(&info)) {
                (true, Some(s), Some(h)) if s.height <= h => Some(s.height),
                _ => None,
            };
            stop = Some(self.rescan_pass(start)?);
            before = last;
            (last, info) = self.txcount_info()?;
        }
        evidence &= info.get("scanning").map(|r| r.get().trim()) == Some("false");
        self.job.check_cookie().map_err(|_| Stop::Reply)?;
        Ok(evidence)
    }

    /// Whether the scan record shows a scan of N that ended within 24 hours
    /// (UI §12.1 "The scan's end from earlier sessions"; never while N's line
    /// is pending; Core's debug.log is never read). No Core call.
    fn recent_end(&self) -> bool {
        scan_record::recent_scan_end(
            self.call.records.as_ref(),
            &self.call.record_key(),
            self.clock.now(),
        )
    }

    /// A scan is about to start (item 6's import, item 5c's rescan): N's
    /// line becomes pending, before "scanned" is cleared, until row E13
    /// (whole-diff r1 C1: a scan cut off, or one whose item 7 never ran, does
    /// not count). When the line cannot be written or read back, the run
    /// ends here with no scan and nothing changed (rows E38 and E39,
    /// whole-diff r2 I1).
    /// While the write waits for the lock, the model is told who holds it
    /// and its Cancel refuses the scan the same way (erratum D24-E10).
    fn pending_start(&mut self, rescan: bool) -> Step<()> {
        let mut wait = RunWait {
            report: &mut *self.report,
            cancel: &self.call.cancel,
        };
        self.call
            .records
            .pending_waiting(&self.call.record_key(), &mut wait)
            .map_err(|refusal| Stop::Outcome(Outcome::RecordUnwritable { refusal, rescan }))
    }

    /// Row E13: the scan and item 7 ended without an error (its cookie read
    /// included); record its end, replacing the pending line. While the
    /// write waits for the lock, the model is told who holds it; its Cancel
    /// leaves the end unwritten, silently (erratum D24-E10).
    fn record_end(&mut self) {
        let mut wait = RunWait {
            report: &mut *self.report,
            cancel: &self.call.cancel,
        };
        self.call
            .records
            .record_waiting(&self.call.record_key(), self.clock.now(), &mut wait);
    }

    /// Item 8 after an import or item 5c's rescan: row E13 (the end
    /// recorded, "scanned" set) only with Core's RPC evidence (rule 1);
    /// otherwise Watching with the offer and the pending line kept.
    fn scan_ended(&mut self, evidence: bool) -> Outcome {
        if evidence {
            self.record_end();
        }
        Outcome::Watching {
            completed: evidence,
            recent: false,
            txcount: self.txcount_seen,
        }
    }

    /// The median time of the block at `height`: `getblockhash`, then `getblockheader`.
    fn block_median(&mut self, height: u64) -> Step<u64> {
        let unreadable = || Stop::Outcome(Outcome::Unreadable(Method::GetBlockHeader));
        let hash = self.call(false, Method::GetBlockHash, vec![json!(height)])?;
        let hash = value(&hash).ok_or_else(unreadable)?;
        let header = self.call(false, Method::GetBlockHeader, vec![hash])?;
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

    /// MOH R4: S for a restore's first import (the spec's scan start), then its timestamp, the
    /// median time of block S. S of 0 is the whole chain: no call, no scan-from.
    fn resolve_start(&mut self) -> Step<()> {
        let s = match self.call.plan {
            StartPlan::Whole => return Ok(()),
            StartPlan::Birth { height, date } => height
                .min(self.h_of(date)?)
                .saturating_sub(BORN_MARGIN_BLOCKS),
            StartPlan::Month { first } => self.h_of(first)?.saturating_sub(BORN_MARGIN_BLOCKS),
            StartPlan::Floor(floor) => floor,
        };
        self.started = Some(s);
        if s > 0 {
            let time = self.block_median(s)?;
            self.scan_from = Some(ScanFrom { time, height: s });
        }
        Ok(())
    }

    /// The lowest block of a confirmed transaction of the wallet.
    fn first_payment(&mut self) -> Step<Option<u64>> {
        let unreadable = || Stop::Outcome(Outcome::Unreadable(Method::ListSinceBlock));
        let list = self.call(true, Method::ListSinceBlock, vec![])?;
        let list = value(&list).ok_or_else(unreadable)?;
        Ok(list
            .get("transactions")
            .and_then(Value::as_array)
            .ok_or_else(unreadable)?
            .iter()
            .filter_map(|t| t.get("blockheight").and_then(Value::as_u64))
            .min())
    }

    /// MOH 5.3: the birth observation (a check event or a catch-up): the tip, then the wallet's
    /// transactions; F is the lowest block of a confirmed one. A confirmed transaction fixes the
    /// birth at F - 144 (a fixed birth only ever moves earlier); none rolls an unfixed birth to
    /// T - 144 when that is later. `check`: a check event, which may set a birth where none is
    /// held; a catch-up may not.
    fn observe(&mut self, check: bool) -> Step<()> {
        let unreadable = |m| Stop::Outcome(Outcome::Unreadable(m));
        let info = self.call(false, Method::GetBlockchainInfo, vec![])?;
        let info = value(&info).ok_or_else(|| unreadable(Method::GetBlockchainInfo))?;
        if !check && info.get("initialblockdownload").and_then(Value::as_bool) != Some(false) {
            return Ok(());
        }
        let tip = info
            .get("blocks")
            .and_then(Value::as_u64)
            .ok_or_else(|| unreadable(Method::GetBlockchainInfo))?;
        let first = self.first_payment()?;
        let (target, fixed) = match first {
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
                .ok_or_else(|| unreadable(Method::GetBlockHeader))?;
            self.observed = Some(Observed {
                height: target,
                date,
                fixed,
            });
        }
        Ok(())
    }

    /// MOH 5.3: whether a scan that started at `s` and ended counts as a check event or a roll.
    fn counts(&self, s: u64) -> bool {
        let o = &self.call.observe;
        s <= o.floor || o.held.is_some_and(|(h, _)| s <= h)
    }

    /// Item 8 after a scan that started at `s`: as [`Self::scan_ended`], then the observation
    /// when the scan completed and counts.
    fn scan_checked(&mut self, evidence: bool, s: u64) -> Step<Outcome> {
        let outcome = self.scan_ended(evidence);
        if evidence && self.counts(s) {
            self.observe(true)?;
        }
        Ok(outcome)
    }

    /// Whether this restore's own start (code 1's date or its block, the month's first day, the
    /// floor) is before `time`.
    fn starts_before(&mut self, time: u64) -> Step<bool> {
        Ok(match self.call.plan {
            StartPlan::Whole => false,
            // The scan starts at the earlier of the two; they can differ in a code 1 typed by hand.
            StartPlan::Birth { height, date } => {
                time > date
                    || height <= self.call.observe.tip && time > self.block_median(height)?
            }
            StartPlan::Month { first } => time > first,
            StartPlan::Floor(floor) => time > self.block_median(floor)?,
        })
    }

    /// Whether the plan is the holder's own word of this sitting: a typed month, a code 1 read.
    fn given(&self) -> bool {
        match self.call.plan {
            StartPlan::Birth { .. } => self.call.observe.birth_read,
            StartPlan::Month { .. } => true,
            StartPlan::Floor(_) | StartPlan::Whole => false,
        }
    }

    /// Core's import time, when a rescan from block `from` left blocks unread that the holder asked
    /// for in this sitting.
    fn before_rescan(&mut self, from: u64) -> Step<Option<u64>> {
        let Some(since) = self.held_since.filter(|_| from > 0 && self.given()) else {
            return Ok(None);
        };
        let left = self.starts_before(since)? && {
            let scanned = self.block_median(from)?;
            self.starts_before(scanned)?
        };
        Ok(left.then_some(since))
    }

    /// When the scan Core made when it took the descriptors started, if that is later than this
    /// restore's own start: payments before it were never looked for. Where the wallet's state
    /// knows its start, only what the holder gave in this sitting counts (a typed month, a code 1
    /// read), and only when it is from before every block the state says was scanned (row E34).
    /// `None` otherwise, or when Core gives no time.
    fn started_late(&mut self) -> Step<Option<u64>> {
        let Some(since) = self.held_since else {
            return Ok(None);
        };
        let observe = self.call.observe;
        let given = self.given();
        let late = match observe.scanned_from {
            _ if observe.start.is_some() && !given => false,
            // A scan from block 0 left nothing older. A start above this node's tip is
            // `started_elsewhere`'s.
            Some(from) if from == 0 || from > observe.tip => false,
            Some(from) => {
                self.starts_before(since)? && {
                    let scanned = self.block_median(from)?;
                    self.starts_before(scanned)?
                }
            }
            None => self.starts_before(since)?,
        };
        Ok(late.then_some(since))
    }

    /// Whether the scan Core made when it took the descriptors started later than the start the
    /// wallet's state knows: the state speaks of a scan on another computer, or of a rescan here.
    /// Nothing tells the two apart, so an empty list then says nothing of the birth, and a scan
    /// that ended here lately does not take the offer away.
    fn started_elsewhere(&mut self) -> Step<bool> {
        match (self.held_since, self.call.observe.start) {
            // The node is behind that block: nothing here says that its payments were looked for.
            (Some(_), Some(start)) if start > self.call.observe.tip => Ok(true),
            (Some(since), Some(start)) => Ok(since > self.block_median(start)?),
            _ => Ok(false),
        }
    }

    /// Whether the state's fixed birth speaks of a first payment that Core's wallet here lacks: Core
    /// took the descriptors after that birth and lists no payment that old, so the scan that found
    /// it ran on another node.
    fn first_payment_absent(&mut self) -> Step<bool> {
        let (Some(since), Some((h, true))) = (self.held_since, self.call.observe.held) else {
            return Ok(false);
        };
        if h > self.call.observe.tip || since <= self.block_median(h)? {
            return Ok(false);
        }
        let first = self.first_payment()?;
        Ok(first.is_none_or(|f| f.saturating_sub(BORN_MARGIN_BLOCKS) > h))
    }

    fn all(&mut self) -> Step<Outcome> {
        if self.call.observe.only {
            self.observe(true)?;
            return Ok(Outcome::Watching {
                completed: false,
                recent: false,
                txcount: None,
            });
        }
        self.items_2_3()?;
        self.item_4()?;
        let missing = self.item_5()?;
        if missing.is_empty() {
            if !self.call.rescan {
                // 5a or 5b (rows E11, E12): no rescan by itself (rescan
                // ruling 2026-10-21); an earlier session's recent end gives
                // 5b (STOP 1 ruled); the model decides the offer.
                self.held_late = self.started_late()?;
                if self.held_late.is_some() {
                    // The offer outlives the sitting: no recorded end takes it away and no birth
                    // rolls until a rescan ends. A record that cannot be written changes nothing.
                    let _ = self.pending_start(true);
                }
                self.elsewhere = self.held_late.is_none()
                    && (self.started_elsewhere()? || self.first_payment_absent()?);
                let late = self.held_late.is_some() || self.elsewhere;
                let recent = !late && !self.call.scanned && self.recent_end();
                // A scan cut off before its end counts for nothing (MOH 5.3): Core holds the
                // descriptors, but an empty wallet then says nothing of the birth.
                let cut = self.call.records.cut_off(&self.call.record_key());
                if self.call.observe.catch_up && self.call.observe.held.is_some() && !cut && !late {
                    self.observe(false)?;
                }
                return Ok(Outcome::Watching {
                    completed: false,
                    recent,
                    txcount: self.txcount_seen,
                });
            }
            // 5c (row E36): "Rescan the chain" was pressed.
            let before = self.txcount()?;
            self.pending_start(true)?;
            (self.report)(Progress::Rescan);
            let from = self.call.observe.rescan_from;
            let stop = self.rescan_pass(from)?;
            let evidence = self.item_7(before, Some(stop))?;
            // A month or a birth given from before that block is not read yet: its offer stands.
            self.held_late = self.before_rescan(from.unwrap_or(0))?;
            if self.held_late.is_some() {
                return Ok(Outcome::Watching {
                    completed: evidence,
                    recent: false,
                    txcount: self.txcount_seen,
                });
            }
            return self.scan_checked(evidence, from.unwrap_or(0));
        }
        self.resolve_start()?;
        let before = self.txcount()?;
        self.pending_start(false)?;
        (self.report)(Progress::Importing);
        self.item_6(&missing)?;
        let evidence = self.item_7(before, None)?;
        let s = self
            .started
            .or(self.scan_from.map(|f| f.height))
            .unwrap_or(0);
        self.scan_checked(evidence, s)
    }
}

/// Run step 6 (on a worker thread): items 2 to 7 on N, each call through
/// "Replies after Connect"; `report` is told what the screen shows next.
pub fn run_watch(
    call: RunCall,
    core: &mut dyn Core,
    clock: &dyn Clock,
    report: &mut dyn FnMut(Progress),
) -> RunDone {
    let (outcome, end, started, observed, held_late, elsewhere) = {
        let mut steps = Steps {
            job: JobRun::new(&call.ticket, core, clock),
            call: &call,
            report,
            clock,
            txcount_seen: None,
            scan_from: call.scan_from,
            started: None,
            observed: None,
            held_since: None,
            held_late: None,
            elsewhere: false,
        };
        let outcome = match steps.all() {
            Ok(o) | Err(Stop::Outcome(o)) => o,
            Err(Stop::Reply) => Outcome::Ended,
        };
        let (started, observed, held_late) = (steps.started, steps.observed, steps.held_late);
        let elsewhere = steps.elsewhere;
        (
            outcome,
            steps.job.end(),
            started,
            observed,
            held_late,
            elsewhere,
        )
    };
    RunDone {
        call,
        end,
        outcome,
        started,
        observed,
        held_late,
        elsewhere,
    }
}
