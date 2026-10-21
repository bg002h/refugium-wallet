//! The scan's end from earlier sessions (UI §12.1, erratum D24-E6; Brian's
//! ruling of STOP 1, 2026-10-21: "Look in debug.log; time is usually
//! recorded there. But also store time manually as in A"). Two sources of
//! the time a whole-chain scan of a watch wallet ended: Refugium's own scan
//! record (a small file in its config folder, written when a run's import or
//! rescan ends without an error, row E13) and Bitcoin Core's `debug.log`
//! (found beside the cookie file). Neither is a Core call. The newest end
//! wins; it is recent when it lies within the last 24 hours.
//!
//! Whole-diff r1 C1 fold (Brian 2026-10-21: "Debug log may not be enough";
//! "Multiple users may scan simultaneously, so knowing when your scan starts
//! and ended matters"), a hierarchy:
//! 1. Refugium's own scan: when a run's import or rescan starts, the record
//!    holds a *pending* line for the wallet. Only Core's RPC evidence clears
//!    it (row E13, built in `run.rs`): the calls returned without an error,
//!    each `rescanblockchain` pass's `stop_height` reached the wallet's
//!    `lastprocessedblock`, item 7's rule finished with its cookie read, and
//!    the last `getwalletinfo` shows `scanning` false. Never `debug.log`.
//! 2. `debug.log` (PROVISIONAL) counts only for a wallet with no line at all
//!    in the record ([`recent_scan_end`]), as a matched same-wallet
//!    whole-chain pair that added no transaction and widened no range, with
//!    the wallet at the tip by RPC now.
//!
//! PROVISIONAL (FOLLOWUPS `rescan-offer-provisional`): the config folder,
//! the record's form, where `debug.log` is looked for and the line rules.

use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

/// "Within 24 hours" (Brian's ruling, binding), in seconds.
pub const RECENT_SECS: u64 = 86_400;

/// The record file's name in Refugium's config folder.
pub const RECORD_FILE: &str = "scan-records";

/// The record file's first line.
pub const RECORD_HEADER: &str = "refugium scan records 1";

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
    /// E13: no end counts, `debug.log`'s included (whole-diff r1 C1).
    Pending,
}

/// The record file's word, in place of a time, for a pending line.
pub const PENDING_WORD: &str = "pending";

/// Where Refugium keeps the time each wallet's last scan ended.
pub trait ScanRecords: Send + Sync {
    /// What is recorded for `key`, if anything.
    fn mark(&self, key: &RecordKey) -> Option<Mark>;
    /// Row E13: `key`'s scan ended at `at` (replaces a pending line).
    /// Failures are silent.
    fn record(&self, key: &RecordKey, at: u64);
    /// A run's import or rescan of `key` starts: its line becomes a pending
    /// line, so neither an earlier end nor a `debug.log` end counts until
    /// row E13 (a cut-off scan, or one whose item 7 never ran, does not
    /// count). Failures are silent.
    fn pending(&self, key: &RecordKey);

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
        if let Ok(mut v) = self.0.lock() {
            v.retain(|(k, _)| k != key);
            v.push((key.clone(), mark));
        }
    }
}

impl ScanRecords for MemoryRecords {
    fn mark(&self, key: &RecordKey) -> Option<Mark> {
        let v = self.0.lock().ok()?;
        v.iter().find(|(k, _)| k == key).map(|(_, m)| *m)
    }

    fn record(&self, key: &RecordKey, at: u64) {
        self.set(key, Mark::Ended(at));
    }

    fn pending(&self, key: &RecordKey) {
        self.set(key, Mark::Pending);
    }
}

/// Records in a file: [`RECORD_HEADER`], then one line per key, `<time>\t
/// <port>\t<wallet>\t<cookie file>`, where `<time>` is [`PENDING_WORD`] for
/// a pending line. Read on each look-up; replaced whole (a temporary file,
/// then a rename) on each write.
#[derive(Debug, Clone)]
pub struct FileRecords {
    path: PathBuf,
}

impl FileRecords {
    /// Records in the file at `path` (it need not exist yet).
    pub fn at(path: PathBuf) -> Self {
        FileRecords { path }
    }

    /// The file's path.
    pub fn path(&self) -> &Path {
        &self.path
    }

    fn read_all(&self) -> Vec<(RecordKey, Mark)> {
        let Ok(text) = fs::read_to_string(&self.path) else {
            return Vec::new();
        };
        let mut lines = text.lines();
        if lines.next() != Some(RECORD_HEADER) {
            return Vec::new();
        }
        lines.filter_map(parse_record).collect()
    }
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
    fn mark(&self, key: &RecordKey) -> Option<Mark> {
        self.read_all()
            .into_iter()
            .find(|(k, _)| k == key)
            .map(|(_, m)| m)
    }

    fn record(&self, key: &RecordKey, at: u64) {
        self.set(key, Mark::Ended(at));
    }

    fn pending(&self, key: &RecordKey) {
        self.set(key, Mark::Pending);
    }
}

impl FileRecords {
    /// Replace `key`'s line by `mark`'s (a key the file cannot hold, a
    /// wallet name with a tab or a line break or a cookie path that is not
    /// UTF-8 or has a line break, writes nothing).
    fn set(&self, key: &RecordKey, mark: Mark) {
        let Some(cookie) = key.cookie_file.to_str() else {
            return;
        };
        if key.wallet.contains(['\t', '\n']) || cookie.contains('\n') {
            return;
        }
        let mut all = self.read_all();
        all.retain(|(k, _)| k != key);
        all.push((key.clone(), mark));
        self.write_all(&all);
    }

    fn write_all(&self, all: &[(RecordKey, Mark)]) {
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
        let Some(dir) = self.path.parent() else {
            return;
        };
        if fs::create_dir_all(dir).is_err() {
            return;
        }
        let tmp = self.path.with_extension("tmp");
        if fs::write(&tmp, text).is_ok() && fs::rename(&tmp, &self.path).is_err() {
            let _ = fs::remove_file(&tmp);
        }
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

/// The scan record's path (PROVISIONAL): Unix `$XDG_CONFIG_HOME/refugium/`
/// (else `~/.config/refugium/`), macOS `~/Library/Application
/// Support/Refugium/`, Windows `%APPDATA%\Refugium\`, then
/// [`RECORD_FILE`]. `None` when the variable it needs is unset.
pub fn record_path(os: ConfigOs, env: &ConfigEnv) -> Option<PathBuf> {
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
    Some(dir.join(RECORD_FILE))
}

/// Where `debug.log` is looked for (PROVISIONAL): beside the cookie file.
pub fn debug_log_path(cookie_file: &Path) -> PathBuf {
    cookie_file
        .parent()
        .unwrap_or_else(|| Path::new(""))
        .join("debug.log")
}

/// The leading `YYYY-MM-DDTHH:MM:SS[.ffffff]Z` of a log line, in seconds
/// since 1970 (UTC).
pub fn log_time(line: &str) -> Option<u64> {
    let b = line.as_bytes();
    if b.len() < 20 {
        return None;
    }
    let num = |r: std::ops::Range<usize>| -> Option<u64> {
        let s = line.get(r)?;
        if !s.bytes().all(|c| c.is_ascii_digit()) {
            return None;
        }
        s.parse().ok()
    };
    if b[4] != b'-' || b[7] != b'-' || b[10] != b'T' || b[13] != b':' || b[16] != b':' {
        return None;
    }
    let (y, mo, d) = (num(0..4)?, num(5..7)?, num(8..10)?);
    let (h, mi, s) = (num(11..13)?, num(14..16)?, num(17..19)?);
    let mut i = 19;
    if b[i] == b'.' {
        i += 1;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
        }
    }
    if b.get(i) != Some(&b'Z') {
        return None;
    }
    if !(1..=12).contains(&mo) || !(1..=31).contains(&d) || h > 23 || mi > 59 || s > 60 {
        return None;
    }
    let days = days_from_civil(y, mo, d)?;
    Some(days * 86_400 + h * 3_600 + mi * 60 + s)
}

/// Days from 1970-01-01 to the given date (proleptic Gregorian).
fn days_from_civil(y: u64, m: u64, d: u64) -> Option<u64> {
    let y = i64::try_from(y).ok()? - i64::from(m <= 2);
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let m = i64::try_from(m).ok()?;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + i64::try_from(d).ok()? - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    u64::try_from(era * 146_097 + doe - 719_468).ok()
}

/// Whether a line shows that Core's log rate limit (Core 30 and later:
/// 1 MiB per source location per hour) dropped or may have dropped lines:
/// while it drops any, Core prefixes every line with `[*] ` (Core 31.1
/// `src/logging.cpp`), its "Excessive logging detected from" line included,
/// and its "Restarting logging from" line says how much it dropped.
fn log_lines_dropped(line: &str) -> bool {
    line.starts_with("[*]")
        || line.contains("Excessive logging detected from")
        || line.contains("Restarting logging from")
}

/// Whether N's message is Core's `MarkUnusedAddresses: Detected a used
/// keypool item at index …` line (Core 26.0 `scriptpubkeyman.cpp` L2207,
/// 31.1 L1073): a descriptor's index at or past its next index was used, so
/// Core widens its range (`TopUp`) in the middle of the scan. Blocks the
/// pass had already scanned are not scanned again for the new scripts: this
/// is the reason for mr's item 7.
fn widens_range(msg: &str) -> bool {
    msg.starts_with("MarkUnusedAddresses: Detected a used keypool item")
}

/// Whether N's message is Core's `AddToWallet <txid>  new…` line: the
/// transaction was not in the wallet before (Core 26.0 `wallet.cpp` L1133,
/// 31.1 L1109: `"AddToWallet %s  %s%s %s"` with `new`, then `update`, each
/// or nothing). Only this adds to `getwalletinfo`'s `txcount` while Core
/// runs (the other insertion is loading the wallet).
fn adds_transaction(msg: &str) -> bool {
    msg.strip_prefix("AddToWallet ")
        .and_then(|rest| rest.split_once("  "))
        .is_some_and(|(_, flags)| flags.starts_with("new"))
}

/// The end of the latest whole-chain scan of `wallet` that `log` (Core's
/// `debug.log` text) shows, if that scan ended and counts: N's latest
/// `[wallet] Rescan started from block <genesis>` line must be followed by
/// N's `Rescan completed in` line, with no Core start (`Bitcoin Core version
/// v`), abort or interruption between. A later whole-chain scan that was cut
/// off cancels an earlier end (it may have added descriptors the earlier
/// scan did not cover); load-time catch-up scans (another start block)
/// neither count nor cancel.
///
/// Item 7's rule (whole-diff r1 C1, PROVISIONAL): that scan counts only when
/// it added no transaction to N (no `[wallet] AddToWallet <txid>  new` line
/// between its start and its end), widened no descriptor's range (no
/// `[wallet] MarkUnusedAddresses: Detected a used keypool item` line), and
/// no line between them shows that Core dropped log lines. Such a pass is
/// the pass on which mr's rule stops ("any pass that finds something needs
/// another"): a further pass would scan the same scripts and find nothing
/// more. A pass that found something (an import's own pass on a wallet with
/// history) cancels earlier ends like a cut-off one. Lines of other wallets
/// never open, close or cancel N's pair.
pub fn log_scan_end(log: &str, wallet: &str, genesis: &str) -> Option<u64> {
    let tag = format!("[{wallet}] ");
    // The latest start of a scan of `wallet` since Core's latest start:
    // Some(true) when it started at the genesis block.
    let mut started: Option<bool> = None;
    // The current whole-chain scan added a transaction, or Core dropped log
    // lines while it ran.
    let mut found = false;
    let mut best: Option<u64> = None;
    for line in log.lines() {
        if started == Some(true) && log_lines_dropped(line) {
            found = true;
        }
        if let Some(i) = line.find(&tag) {
            let msg = &line[i + tag.len()..];
            if let Some(rest) = msg.strip_prefix("Rescan started from block ") {
                let whole = rest.starts_with(genesis);
                if whole {
                    best = None;
                    found = log_lines_dropped(line);
                }
                started = Some(whole);
            } else if msg.starts_with("Rescan completed in") {
                if started == Some(true) && !found {
                    best = log_time(line);
                }
                started = None;
            } else if msg.starts_with("Rescan aborted") || msg.starts_with("Rescan interrupted") {
                started = None;
            } else if started == Some(true) && (adds_transaction(msg) || widens_range(msg)) {
                found = true;
            }
        } else if line.contains("Bitcoin Core version v") {
            started = None;
        }
    }
    best
}

/// The scan end `debug.log` beside `cookie_file` shows for `wallet`, or
/// `None` when it cannot be read or shows none.
pub fn debug_log_scan_end(cookie_file: &Path, wallet: &str, genesis: &str) -> Option<u64> {
    let bytes = fs::read(debug_log_path(cookie_file)).ok()?;
    log_scan_end(&String::from_utf8_lossy(&bytes), wallet, genesis)
}

/// Whether an end at `end` is recent at `now`: not after now, and at most
/// [`RECENT_SECS`] before it.
pub fn is_recent(end: u64, now: u64) -> bool {
    end <= now && now - end <= RECENT_SECS
}

/// Whether an earlier scan of `key` ended recently, at `now` (whole-diff r1
/// C1's hierarchy):
/// - a pending line: no (Refugium's own scan has no RPC evidence of its
///   end; `debug.log` is not read);
/// - an end: that end decides alone (`debug.log` is not read);
/// - no line (PROVISIONAL rule 2): `debug.log`'s end ([`log_scan_end`]),
///   and only when `synced`: the wallet's `lastprocessedblock` (item 5's
///   `getwalletinfo`, the read that found `scanning` false) is at or past
///   the tip the session read. To switch to "debug.log never counts", make
///   this arm `false`.
pub fn recent_scan_end(
    records: &dyn ScanRecords,
    key: &RecordKey,
    genesis: &str,
    now: u64,
    synced: bool,
) -> bool {
    match records.mark(key) {
        Some(Mark::Pending) => false,
        Some(Mark::Ended(t)) => is_recent(t, now),
        None => {
            synced
                && debug_log_scan_end(&key.cookie_file, &key.wallet, genesis)
                    .is_some_and(|end| is_recent(end, now))
        }
    }
}
