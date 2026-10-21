//! The scan's end from earlier sessions (UI §12.1, erratum D24-E6; Brian's
//! ruling of STOP 1, 2026-10-21: "Look in debug.log; time is usually
//! recorded there. But also store time manually as in A"). Two sources of
//! the time a whole-chain scan of a watch wallet ended: Refugium's own scan
//! record (a small file in its config folder, written when a run's import or
//! rescan ends without an error, row E13) and Bitcoin Core's `debug.log`
//! (found beside the cookie file). Neither is a Core call. The newest end
//! wins; it is recent when it lies within the last 24 hours.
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

/// Where Refugium keeps the time each wallet's last scan ended.
pub trait ScanRecords: Send + Sync {
    /// The time (seconds since 1970) `key`'s last scan ended, if recorded.
    fn last(&self, key: &RecordKey) -> Option<u64>;
    /// Record that `key`'s scan ended at `at`. Failures are silent.
    fn record(&self, key: &RecordKey, at: u64);
    /// Drop `key`'s record: a scan of it starts, so an earlier end no longer
    /// covers it (a cut-off scan does not count). Failures are silent.
    fn forget(&self, key: &RecordKey);
}

impl fmt::Debug for dyn ScanRecords {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScanRecords")
    }
}

/// Records kept in memory only (the default: tests and the scripted-Core
/// test hook write no file).
#[derive(Debug, Default)]
pub struct MemoryRecords(Mutex<Vec<(RecordKey, u64)>>);

impl ScanRecords for MemoryRecords {
    fn last(&self, key: &RecordKey) -> Option<u64> {
        let v = self.0.lock().ok()?;
        v.iter().find(|(k, _)| k == key).map(|(_, t)| *t)
    }

    fn record(&self, key: &RecordKey, at: u64) {
        if let Ok(mut v) = self.0.lock() {
            v.retain(|(k, _)| k != key);
            v.push((key.clone(), at));
        }
    }

    fn forget(&self, key: &RecordKey) {
        if let Ok(mut v) = self.0.lock() {
            v.retain(|(k, _)| k != key);
        }
    }
}

/// Records in a file: [`RECORD_HEADER`], then one line per key, `<time>\t
/// <port>\t<wallet>\t<cookie file>`. Read on each look-up; replaced whole
/// (a temporary file, then a rename) on each write.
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

    fn read_all(&self) -> Vec<(RecordKey, u64)> {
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

fn parse_record(line: &str) -> Option<(RecordKey, u64)> {
    let mut f = line.splitn(4, '\t');
    let at = f.next()?.parse().ok()?;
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
    fn last(&self, key: &RecordKey) -> Option<u64> {
        self.read_all()
            .into_iter()
            .find(|(k, _)| k == key)
            .map(|(_, t)| t)
    }

    fn record(&self, key: &RecordKey, at: u64) {
        let Some(cookie) = key.cookie_file.to_str() else {
            return;
        };
        if key.wallet.contains(['\t', '\n']) || cookie.contains('\n') {
            return;
        }
        let mut all = self.read_all();
        all.retain(|(k, _)| k != key);
        all.push((key.clone(), at));
        self.write_all(&all);
    }

    fn forget(&self, key: &RecordKey) {
        let mut all = self.read_all();
        let before = all.len();
        all.retain(|(k, _)| k != key);
        if all.len() != before {
            self.write_all(&all);
        }
    }
}

impl FileRecords {
    fn write_all(&self, all: &[(RecordKey, u64)]) {
        let mut text = format!("{RECORD_HEADER}\n");
        for (k, t) in all {
            if let Some(c) = k.cookie_file.to_str() {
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

/// The end of the latest whole-chain scan of `wallet` that `log` (Core's
/// `debug.log` text) shows, if that scan ended: N's latest `[wallet] Rescan
/// started from block <genesis>` line must be followed by N's `Rescan
/// completed in` line, with no Core start (`Bitcoin Core version v`), abort
/// or interruption between. A later whole-chain scan that was cut off
/// cancels an earlier end (it may have added descriptors the earlier scan
/// did not cover); load-time catch-up scans (another start block) neither
/// count nor cancel.
pub fn log_scan_end(log: &str, wallet: &str, genesis: &str) -> Option<u64> {
    let tag = format!("[{wallet}] ");
    // The latest start of a scan of `wallet` since Core's latest start:
    // Some(true) when it started at the genesis block.
    let mut started: Option<bool> = None;
    let mut best: Option<u64> = None;
    for line in log.lines() {
        if let Some(i) = line.find(&tag) {
            let msg = &line[i + tag.len()..];
            if let Some(rest) = msg.strip_prefix("Rescan started from block ") {
                let whole = rest.starts_with(genesis);
                if whole {
                    best = None;
                }
                started = Some(whole);
            } else if msg.starts_with("Rescan completed in") {
                if started == Some(true) {
                    best = log_time(line);
                }
                started = None;
            } else if msg.starts_with("Rescan aborted") || msg.starts_with("Rescan interrupted") {
                started = None;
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

/// The newest scan end of `key` from both sources (the newest wins).
pub fn newest_scan_end(records: &dyn ScanRecords, key: &RecordKey, genesis: &str) -> Option<u64> {
    let a = records.last(key);
    let b = debug_log_scan_end(&key.cookie_file, &key.wallet, genesis);
    a.max(b)
}
