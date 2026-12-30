//! The scan's end from earlier sessions (UI §12.1, erratum D24-E6): Refugium's
//! own scan record, a small file in its config folder (Brian's ruling of STOP
//! 1, 2026-10-21: "… But also store time manually as in A"). When a run's
//! import or rescan starts, the wallet's line becomes a *pending* line; only
//! row E13, on Core's RPC evidence of the scan's end (built in `run.rs`),
//! replaces it with the end. An end within the last 24 hours is recent.
//! Bitcoin Core's `debug.log` is never read (Brian 2026-10-21, ruling on the
//! whole-diff r1 fold's provisional rule: "Never counts"): a wallet with no
//! line gets the offer.
//!
//! The pending line fails closed (whole-diff r2 I1): it is written under a
//! lock, read back, and a scan starts only when the file holds it; otherwise
//! the run refuses (rows E38 and E39). The end's write stays silent: a lost
//! end leaves the pending line, which gives the offer.
//!
//! Ratified, Brian 2026-10-21 ratification batch (FOLLOWUPS
//! `rescan-offer-provisional`): the config folder, the record's form and the
//! lock file. The lock file's holder, the wait shown
//! with Cancel and the network-folder note are erratum D24-E10's
//! ([`super::lock_diag`]; FOLLOWUPS `pr-d-lock-diag-provisional`).

use std::fmt;
use std::fs::TryLockError;
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use super::lock_diag::{self, FsKind, LockNote, LockWaiting};

/// "Within 24 hours" (Brian's ruling, binding), in seconds.
pub const RECENT_SECS: u64 = 86_400;

/// The record file's name in Refugium's config folder.
pub const RECORD_FILE: &str = "scan-records";

/// The record file's first line.
// not words: the file format `parse_all` reads back.
pub const RECORD_HEADER: &str = "refugium scan records 1";

/// The lock file beside the record (whole-diff r2 I1, ratified, Brian
/// 2026-10-21 ratification batch): every
/// write holds an exclusive lock on it from its read to its read-back, so
/// two Refugium processes never lose each other's lines.
pub const LOCK_FILE: &str = "scan-records.lock";

/// Why N's pending line could not be written, so the scan must not start
/// (whole-diff r2 I1, rows E38 and E39).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unwritable {
    /// The record file's path.
    pub path: PathBuf,
    /// What failed: the OS error's text, or that the file read back did
    /// not hold the pending line.
    pub reason: String,
    /// When the lock could not be taken: the network-folder note, when
    /// Refugium can tell it is true (erratum D24-E10, ratified, Brian
    /// 2026-10-21 ratification batch).
    pub note: Option<LockNote>,
    /// The holder pressed Cancel while the write waited for the lock
    /// (erratum D24-E10, ratified, Brian 2026-10-21 ratification batch).
    pub cancelled: bool,
}

/// What a write tells step 6 while it waits for the lock, and how it learns
/// that the holder pressed Cancel (erratum D24-E10, ratified, Brian
/// 2026-10-21 ratification batch).
pub trait LockWait {
    /// Who holds the lock, once the write has waited
    /// [`super::lock_diag::LOCK_WAIT_SHOW`] and again whenever it changes;
    /// `None` when the wait ends.
    fn holder(&mut self, waiting: Option<&LockWaiting>);
    /// Whether the holder pressed Cancel.
    fn cancelled(&self) -> bool;
}

/// A wait that shows nothing and is never cancelled.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoWait;

impl LockWait for NoWait {
    fn holder(&mut self, _: Option<&LockWaiting>) {}
    fn cancelled(&self) -> bool {
        false
    }
}

/// What a waiting write pauses with between tries of the lock (erratum
/// D24-E10). This crate holds no timer (ruling S1, plan row
/// `no_timer_in_node_or_models`): the app gives mr-gui's
/// `round_timers::LockPause`. A [`FileRecords`] without one waits on the
/// OS's blocking lock, with nothing shown and no Cancel.
pub trait LockPacer: Send + Sync {
    /// Pause for `d`.
    fn pause(&self, d: Duration);
}

/// For tests: taking the lock fails with this error, on a folder of this
/// kind (erratum D24-E10's note without a network file system).
#[derive(Clone, Debug)]
pub struct LockFault {
    /// The lock's error.
    pub error: fn() -> std::io::Error,
    /// The folder's file system.
    pub fs: FsKind,
}

/// The reason when the file read back does not hold N's pending line alone.
pub const READ_BACK_REASON: &str = refugium_words::restore::READ_BACK_REASON;

/// The reason when the holder pressed Cancel while the write waited for the
/// lock (erratum D24-E10; step 6 shows its own text for it).
pub const CANCELLED_REASON: &str = refugium_words::restore::CANCELLED_REASON;

/// Which wallet on which node a record is for: the Connect's port and cookie
/// file (STOP 2) and the watch wallet's name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordKey {
    /// The port.
    pub port: u16,
    /// The cookie file's path, as the Connect used it.
    pub cookie_file: PathBuf,
    /// The watch wallet N.
    pub wallet: String,
}

/// What the scan record holds for one key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    /// The key's last scan ended (row E13) at this time, seconds since 1970.
    Ended(u64),
    /// A run's import or rescan of the key started and has not reached row
    /// E13: no end counts (whole-diff r1 C1).
    Pending,
}

/// The record file's word, in place of a time, for a pending line.
pub const PENDING_WORD: &str = "pending";

/// Where Refugium keeps the time each wallet's last scan ended.
pub trait ScanRecords: Send + Sync {
    /// What is recorded for `key`, if anything.
    fn mark(&self, key: &RecordKey) -> Option<Mark>;
    /// Row E13: `key`'s scan ended at `at` (replaces a pending line).
    /// Failures are silent, a Cancel of the wait for the lock included
    /// (erratum D24-E10). `wait` is told who holds the lock while the write
    /// waits for it.
    fn record_waiting(&self, key: &RecordKey, at: u64, wait: &mut dyn LockWait);
    /// A run's import or rescan of `key` starts: its line becomes a pending
    /// line, so no earlier end counts until row E13 (a cut-off scan, or one
    /// whose item 7 never ran, does not count). An error means the line may
    /// not be there, so the scan must not start (whole-diff r2 I1); a Cancel
    /// of the wait for the lock is one (erratum D24-E10). `wait` is told who
    /// holds the lock while the write waits for it.
    fn pending_waiting(&self, key: &RecordKey, wait: &mut dyn LockWait) -> Result<(), Unwritable>;

    /// [`ScanRecords::record_waiting`], waiting for the lock as long as it
    /// takes, with nothing shown.
    fn record(&self, key: &RecordKey, at: u64) {
        self.record_waiting(key, at, &mut NoWait);
    }

    /// [`ScanRecords::pending_waiting`], waiting for the lock as long as it
    /// takes, with nothing shown.
    fn pending(&self, key: &RecordKey) -> Result<(), Unwritable> {
        self.pending_waiting(key, &mut NoWait)
    }

    /// Every line held, in the order they were written (each write puts its line last).
    fn lines(&self) -> Vec<(RecordKey, Mark)>;

    /// Whether a scan of `key`'s wallet was started and did not end, at whatever port and cookie
    /// file the node had then (MOH 5.3: a scan cut off counts for nothing). A pending line written
    /// before `key`'s own end is answered by that end.
    fn cut_off(&self, key: &RecordKey) -> bool {
        let lines: Vec<_> = self
            .lines()
            .into_iter()
            .filter(|(k, _)| k.wallet == key.wallet)
            .collect();
        let ended = lines
            .iter()
            .rposition(|(k, m)| k == key && matches!(m, Mark::Ended(_)));
        lines
            .iter()
            .skip(ended.map_or(0, |i| i + 1))
            .any(|(_, m)| *m == Mark::Pending)
    }

    /// The time `key`'s last scan ended, when its line is an end.
    fn last(&self, key: &RecordKey) -> Option<u64> {
        match self.mark(key) {
            Some(Mark::Ended(t)) => Some(t),
            _ => None,
        }
    }
}

impl fmt::Debug for dyn ScanRecords {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScanRecords")
    }
}

/// Records kept in memory only (the default: tests and the scripted-Core
/// test hook write no file).
#[derive(Debug, Default)]
pub struct MemoryRecords(Mutex<Vec<(RecordKey, Mark)>>);

impl MemoryRecords {
    fn set(&self, key: &RecordKey, mark: Mark) {
        let mut v = self.0.lock().unwrap_or_else(|e| e.into_inner());
        v.retain(|(k, _)| k != key);
        v.push((key.clone(), mark));
    }
}

impl ScanRecords for MemoryRecords {
    fn mark(&self, key: &RecordKey) -> Option<Mark> {
        let v = self.0.lock().unwrap_or_else(|e| e.into_inner());
        v.iter().find(|(k, _)| k == key).map(|(_, m)| *m)
    }

    fn record_waiting(&self, key: &RecordKey, at: u64, _: &mut dyn LockWait) {
        self.set(key, Mark::Ended(at));
    }

    fn pending_waiting(&self, key: &RecordKey, _: &mut dyn LockWait) -> Result<(), Unwritable> {
        self.set(key, Mark::Pending);
        Ok(())
    }

    fn lines(&self) -> Vec<(RecordKey, Mark)> {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }
}

/// Where a [`FileRecords`] write stands, for a test that puts another
/// writer between its steps (whole-diff r2 I1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WriteStep {
    /// The file was read, under the lock; nothing written yet.
    Read,
    /// The new file was renamed into place; not read back yet.
    Renamed,
}

/// A test's code run at each [`WriteStep`].
pub type StepHook = Arc<dyn Fn(WriteStep) + Send + Sync>;

/// Records in a file: [`RECORD_HEADER`], then one line per key, `<time>\t
/// <port>\t<wallet>\t<cookie file>`, where `<time>` is [`PENDING_WORD`] for
/// a pending line. Read on each look-up; replaced whole on each write: under
/// an exclusive lock on [`LOCK_FILE`] beside it, read, write a temporary
/// file, flush it to disk, rename it over the file, and (for a pending line)
/// read it back (whole-diff r2 I1).
#[derive(Clone)]
pub struct FileRecords {
    path: PathBuf,
    hook: Option<StepHook>,
    show_after: Duration,
    fault: Option<LockFault>,
    pacer: Option<Arc<dyn LockPacer>>,
}

impl fmt::Debug for FileRecords {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FileRecords")
            .field("path", &self.path)
            .finish_non_exhaustive()
    }
}

impl FileRecords {
    /// Records in the file at `path` (it need not exist yet).
    pub fn at(path: PathBuf) -> Self {
        FileRecords {
            path,
            hook: None,
            show_after: super::lock_diag::LOCK_WAIT_SHOW,
            fault: None,
            pacer: None,
        }
    }

    /// Wait for a held lock by trying it every [`lock_diag::LOCK_POLL`],
    /// pausing with `pacer`, so a waiting write can show who holds the lock
    /// and be cancelled (erratum D24-E10).
    pub fn with_pacer(mut self, pacer: Arc<dyn LockPacer>) -> Self {
        self.pacer = Some(pacer);
        self
    }

    /// For tests: show the holder after `d` instead of
    /// [`super::lock_diag::LOCK_WAIT_SHOW`].
    pub fn with_show_after(mut self, d: Duration) -> Self {
        self.show_after = d;
        self
    }

    /// For tests: taking the lock fails with `fault`.
    pub fn with_lock_fault(mut self, fault: LockFault) -> Self {
        self.fault = Some(fault);
        self
    }

    /// For tests: run `hook` at each step of every write.
    pub fn with_step_hook(mut self, hook: StepHook) -> Self {
        self.hook = Some(hook);
        self
    }

    /// The file's path.
    pub fn path(&self) -> &Path {
        &self.path
    }

    fn read_all(&self) -> Vec<(RecordKey, Mark)> {
        let Ok(text) = fs::read_to_string(&self.path) else {
            return Vec::new();
        };
        parse_all(&text)
    }

    fn step(&self, s: WriteStep) {
        if let Some(h) = &self.hook {
            h(s);
        }
    }
}

/// The lines of a record file's text (none when its header is wrong).
fn parse_all(text: &str) -> Vec<(RecordKey, Mark)> {
    let mut lines = text.lines();
    if lines.next() != Some(RECORD_HEADER) {
        return Vec::new();
    }
    lines.filter_map(parse_record).collect()
}

/// Whether a record file's text holds a pending line for `key` and no end
/// for it (whole-diff r2 I1: the read-back).
pub fn holds_pending(text: &str, key: &RecordKey) -> bool {
    let marks: Vec<Mark> = parse_all(text)
        .into_iter()
        .filter(|(k, _)| k == key)
        .map(|(_, m)| m)
        .collect();
    !marks.is_empty() && marks.iter().all(|m| *m == Mark::Pending)
}

fn parse_record(line: &str) -> Option<(RecordKey, Mark)> {
    let mut f = line.splitn(4, '\t');
    let at = match f.next()? {
        PENDING_WORD => Mark::Pending,
        t => Mark::Ended(t.parse().ok()?),
    };
    let port = f.next()?.parse().ok()?;
    let wallet = f.next()?.to_owned();
    let cookie_file = PathBuf::from(f.next()?);
    if wallet.is_empty() || wallet.contains(['\t', '\n']) {
        return None;
    }
    Some((
        RecordKey {
            port,
            cookie_file,
            wallet,
        },
        at,
    ))
}

impl ScanRecords for FileRecords {
    fn lines(&self) -> Vec<(RecordKey, Mark)> {
        self.read_all()
    }

    fn mark(&self, key: &RecordKey) -> Option<Mark> {
        self.read_all()
            .into_iter()
            .find(|(k, _)| k == key)
            .map(|(_, m)| m)
    }

    fn record_waiting(&self, key: &RecordKey, at: u64, wait: &mut dyn LockWait) {
        // Silent: an end not written leaves the pending line (the offer).
        let _ = self.set(key, Mark::Ended(at), wait);
    }

    fn pending_waiting(&self, key: &RecordKey, wait: &mut dyn LockWait) -> Result<(), Unwritable> {
        self.set(key, Mark::Pending, wait).map_err(|r| {
            let (reason, note, cancelled) = match r {
                Refused::Io(reason) => (reason, None, false),
                Refused::Lock { reason, note } => (reason, note, false),
                Refused::Cancelled => (CANCELLED_REASON.to_owned(), None, true),
            };
            Unwritable {
                path: self.path.clone(),
                reason,
                note,
                cancelled,
            }
        })
    }
}

/// Why a write did not happen.
enum Refused {
    /// The folder, the lock file's opening, the write or the read-back.
    Io(String),
    /// The lock could not be taken: an error, with its note (erratum
    /// D24-E10).
    Lock {
        reason: String,
        note: Option<LockNote>,
    },
    /// The holder pressed Cancel while the write waited (erratum D24-E10).
    Cancelled,
}

impl From<String> for Refused {
    fn from(reason: String) -> Self {
        Refused::Io(reason)
    }
}

impl FileRecords {
    /// Replace `key`'s line by `mark`'s, under the lock; a pending line is
    /// read back before the lock is let go. A key the file cannot hold (a
    /// wallet name with a tab or a line break, or a cookie path that is not
    /// UTF-8 or has a line break) writes nothing and is `Ok`: no line of the
    /// file can match it, so no end of it can ever count (it always gets the
    /// offer) and no pending line is needed to cover its scan.
    fn set(&self, key: &RecordKey, mark: Mark, wait: &mut dyn LockWait) -> Result<(), Refused> {
        let Some(cookie) = key.cookie_file.to_str() else {
            return Ok(());
        };
        if key.wallet.contains(['\t', '\n']) || cookie.contains('\n') {
            return Ok(());
        }
        let dir = self
            .path
            .parent()
            .ok_or_else(|| refugium_words::restore::IT_HAS_NO_FOLDER.to_owned())?;
        fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        let lock = OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(false)
            .open(dir.join(LOCK_FILE))
            .map_err(|e| refugium_words::restore::its_lock_file_could_not_be(LOCK_FILE, &e))?;
        self.take_lock(&lock, dir, wait)?;
        // Erratum D24-E10: who holds the lock, for a write that waits for it.
        lock_diag::write_holder(&lock);
        let written = self.set_locked(key, mark, dir);
        lock_diag::clear_holder(&lock);
        // The lock goes after the read-back.
        lock_diag::unlock(&lock);
        drop(lock);
        written.map_err(Refused::Io)
    }

    /// Take the lock on `lock` in `dir`. With a pacer: try again every
    /// [`lock_diag::LOCK_POLL`]; once the write has paused for `show_after`
    /// in all, tell `wait` who holds it (again whenever that changes), and
    /// give up when `wait` is cancelled (erratum D24-E10). Without one: the
    /// OS's blocking lock. A lock error refuses, with the network-folder
    /// note when Refugium can tell it is true.
    fn take_lock(&self, lock: &File, dir: &Path, wait: &mut dyn LockWait) -> Result<(), Refused> {
        let lock_file = dir.join(LOCK_FILE);
        let poll_ms = lock_diag::LOCK_POLL.as_millis().max(1);
        let show_at = self.show_after.as_millis().div_ceil(poll_ms);
        let mut pauses: u128 = 0;
        let mut shown: Option<LockWaiting> = None;
        let end = |wait: &mut dyn LockWait, shown: &Option<LockWaiting>| {
            if shown.is_some() {
                wait.holder(None);
            }
        };
        loop {
            let tried = match (&self.fault, &self.pacer) {
                (Some(f), _) => Err(TryLockError::Error((f.error)())),
                (None, Some(_)) => lock_diag::try_lock(lock),
                (None, None) => lock_diag::lock(lock).map_err(TryLockError::Error),
            };
            match tried {
                Ok(()) => {
                    end(wait, &shown);
                    return Ok(());
                }
                Err(TryLockError::WouldBlock) => {}
                Err(TryLockError::Error(e)) => {
                    end(wait, &shown);
                    let fs = match &self.fault {
                        Some(f) => f.fs.clone(),
                        None => lock_diag::fs_kind(dir),
                    };
                    return Err(Refused::Lock {
                        reason: refugium_words::restore::its_lock_file_could_not_be_2(
                            LOCK_FILE, &e,
                        ),
                        note: lock_diag::lock_note(lock_diag::lock_unsupported(&e), &fs),
                    });
                }
            }
            if wait.cancelled() {
                end(wait, &shown);
                return Err(Refused::Cancelled);
            }
            if pauses >= show_at {
                let now = LockWaiting {
                    lock_file: lock_file.clone(),
                    holder: lock_diag::read_holder(&lock_file),
                };
                if shown.as_ref() != Some(&now) {
                    wait.holder(Some(&now));
                    shown = Some(now);
                }
            }
            if let Some(p) = &self.pacer {
                p.pause(lock_diag::LOCK_POLL);
            }
            pauses += 1;
        }
    }

    /// Under the lock: read, replace `key`'s line, write, and read a
    /// pending line back.
    fn set_locked(&self, key: &RecordKey, mark: Mark, dir: &Path) -> Result<(), String> {
        let mut all = self.read_all();
        self.step(WriteStep::Read);
        all.retain(|(k, _)| k != key);
        all.push((key.clone(), mark));
        self.write_all(dir, &all)?;
        self.step(WriteStep::Renamed);
        if mark == Mark::Pending {
            let text = fs::read_to_string(&self.path).map_err(|e| e.to_string())?;
            if !holds_pending(&text, key) {
                return Err(READ_BACK_REASON.to_owned());
            }
        }
        Ok(())
    }

    fn write_all(&self, dir: &Path, all: &[(RecordKey, Mark)]) -> Result<(), String> {
        let mut text = format!("{RECORD_HEADER}\n");
        for (k, m) in all {
            if let Some(c) = k.cookie_file.to_str() {
                let t = match m {
                    Mark::Ended(t) => t.to_string(),
                    Mark::Pending => PENDING_WORD.to_owned(),
                };
                text.push_str(&format!("{t}\t{}\t{}\t{c}\n", k.port, k.wallet));
            }
        }
        let tmp = self.path.with_extension("tmp");
        let written = File::create(&tmp)
            .and_then(|mut f| {
                f.write_all(text.as_bytes())?;
                f.sync_all()
            })
            .and_then(|()| fs::rename(&tmp, &self.path));
        if let Err(e) = written {
            let _ = fs::remove_file(&tmp);
            return Err(e.to_string());
        }
        // The rename reaches the disk with the folder's own flush (Unix; a
        // folder cannot be opened as a file on Windows). Best effort: some
        // file systems refuse it.
        #[cfg(unix)]
        if let Ok(d) = File::open(dir) {
            let _ = d.sync_all();
        }
        #[cfg(not(unix))]
        let _ = dir;
        Ok(())
    }
}

/// The records a model uses: shared with its runs' threads.
#[derive(Clone)]
pub struct SharedRecords(pub Arc<dyn ScanRecords>);

impl Default for SharedRecords {
    fn default() -> Self {
        SharedRecords(Arc::new(MemoryRecords::default()))
    }
}

impl fmt::Debug for SharedRecords {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SharedRecords")
    }
}

/// The variables [`record_path`] reads, so tests can give their own.
#[derive(Clone, Debug, Default)]
pub struct ConfigEnv {
    /// `XDG_CONFIG_HOME`.
    pub xdg_config_home: Option<String>,
    /// `HOME`.
    pub home: Option<String>,
    /// `APPDATA` (Windows).
    pub appdata: Option<String>,
}

impl ConfigEnv {
    /// This process's variables.
    pub fn from_process() -> Self {
        let var = |k| std::env::var(k).ok().filter(|v: &String| !v.is_empty());
        ConfigEnv {
            xdg_config_home: var("XDG_CONFIG_HOME"),
            home: var("HOME"),
            appdata: var("APPDATA"),
        }
    }
}

/// Which OS's config folder rule applies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConfigOs {
    /// Linux and other Unix.
    Unix,
    /// macOS.
    MacOs,
    /// Windows.
    Windows,
}

impl ConfigOs {
    /// The OS this build runs on.
    pub fn this() -> Self {
        if cfg!(target_os = "windows") {
            ConfigOs::Windows
        } else if cfg!(target_os = "macos") {
            ConfigOs::MacOs
        } else {
            ConfigOs::Unix
        }
    }
}

/// Refugium's config folder, the scan record's folder (UI §4.2.1
/// "Remembered cookie files", R-5). `None` when the variable it needs is
/// unset.
pub fn config_dir(os: ConfigOs, env: &ConfigEnv) -> Option<PathBuf> {
    let dir = match os {
        ConfigOs::Unix => match &env.xdg_config_home {
            Some(x) => PathBuf::from(x).join("refugium"),
            None => PathBuf::from(env.home.as_ref()?)
                .join(".config")
                .join("refugium"),
        },
        ConfigOs::MacOs => PathBuf::from(env.home.as_ref()?)
            .join("Library")
            .join("Application Support")
            .join("Refugium"),
        ConfigOs::Windows => PathBuf::from(env.appdata.as_ref()?).join("Refugium"),
    };
    let network = refugium_node::node::Network::session();
    Some(if network == refugium_node::node::Network::signet() {
        dir
    } else {
        dir.join(network.chain())
    })
}

/// The scan record's path (ratified, Brian 2026-10-21 ratification batch):
/// Unix `$XDG_CONFIG_HOME/refugium/`
/// (else `~/.config/refugium/`), macOS `~/Library/Application
/// Support/Refugium/`, Windows `%APPDATA%\Refugium\`, then
/// [`RECORD_FILE`]. `None` when the variable it needs is unset.
pub fn record_path(os: ConfigOs, env: &ConfigEnv) -> Option<PathBuf> {
    Some(config_dir(os, env)?.join(RECORD_FILE))
}

/// Whether an end at `end` is recent at `now`: not after now, and at most
/// [`RECENT_SECS`] before it.
pub fn is_recent(end: u64, now: u64) -> bool {
    end <= now && now - end <= RECENT_SECS
}

/// Whether an earlier scan of `key` ended recently, at `now`: only the scan
/// record decides. A pending line (Refugium's own scan has no RPC evidence
/// of its end), at whatever address of the node, or no line: no. An end:
/// whether it is recent.
pub fn recent_scan_end(records: &dyn ScanRecords, key: &RecordKey, now: u64) -> bool {
    if records.cut_off(key) {
        return false;
    }
    match records.mark(key) {
        Some(Mark::Ended(t)) => is_recent(t, now),
        Some(Mark::Pending) | None => false,
    }
}
