//! The scan record's lock file, diagnosed (UI erratum D24-E7, PROVISIONAL;
//! Brian 2026-10-21 on PR 39's review Minors M1 and M4). RED stubs.

use std::fs::{File, TryLockError};
use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// How long a write waits for the lock before step 6 shows who holds it.
pub const LOCK_WAIT_SHOW: Duration = Duration::from_secs(0);

/// How often a waiting write tries the lock again.
pub const LOCK_POLL: Duration = Duration::from_millis(100);

/// The lock file's first line while a process holds the lock.
pub const HOLDER_HEADER: &str = "";

/// The process that holds the lock, as its lock file says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Holder {
    /// Its process id.
    pub pid: u32,
    /// Its start time as the OS gives it, when known.
    pub start: Option<u64>,
    /// Its computer's name.
    pub host: String,
}

impl Holder {
    /// This process.
    pub fn this_process() -> Holder {
        Holder {
            pid: 0,
            start: None,
            host: String::new(),
        }
    }

    /// The lock file's text for this holder.
    pub fn text(&self) -> String {
        String::new()
    }

    /// The holder a lock file's text names, if it is well formed.
    pub fn parse(_text: &str) -> Option<Holder> {
        None
    }
}

/// What the OS says about a process id.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Probe {
    /// No process has this id.
    Gone,
    /// A process has this id; it started at this time.
    Started(u64),
    /// The OS does not say.
    CannotTell,
}

/// What the OS says about process `pid`.
pub fn process_start(_pid: u32) -> Probe {
    Probe::CannotTell
}

/// This computer's name.
pub fn this_host() -> String {
    String::new()
}

/// Whether the holder still runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Liveness {
    /// Same computer: a process with its id and start time runs.
    Running,
    /// Same computer: no process with its id and start time runs.
    NotRunning,
    /// Same computer, but the OS does not say.
    CannotTell,
    /// Another computer: Refugium cannot check.
    OtherHost,
}

/// Whether `holder` still runs, seen from `this_host`.
pub fn liveness(_holder: &Holder, _this_host: &str, _probe: &dyn Fn(u32) -> Probe) -> Liveness {
    Liveness::CannotTell
}

/// Who holds the lock, as step 6 shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HolderView {
    /// The lock file is empty or not well formed: "unknown holder".
    Unknown,
    /// The lock file names a holder.
    Known {
        /// The holder.
        holder: Holder,
        /// Whether it still runs.
        liveness: Liveness,
    },
}

/// Who holds the lock, from the lock file's text (`None`: unreadable).
pub fn holder_view(
    _text: Option<&str>,
    _this_host: &str,
    _probe: &dyn Fn(u32) -> Probe,
) -> HolderView {
    HolderView::Unknown
}

/// Who holds the lock, from the lock file at `lock_file`.
pub fn read_holder(_lock_file: &Path) -> HolderView {
    HolderView::Unknown
}

/// A write waits for the lock: the lock file and who holds it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LockWaiting {
    /// The lock file's path.
    pub lock_file: PathBuf,
    /// Who holds it.
    pub holder: HolderView,
}

/// The kind of file system a folder is on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FsKind {
    /// A network file system, by its name.
    Network(String),
    /// Not a network file system Refugium knows.
    Local,
    /// The OS did not say.
    Unknown,
}

/// Linux: a `statfs` `f_type`.
pub fn fs_kind_from_linux_magic(_magic: u64) -> FsKind {
    FsKind::Unknown
}

/// macOS: a `statfs` `f_fstypename`.
pub fn fs_kind_from_macos_name(_name: &str) -> FsKind {
    FsKind::Unknown
}

/// Windows: a `GetDriveTypeW` value.
pub fn fs_kind_from_drive_type(_drive_type: u32) -> FsKind {
    FsKind::Unknown
}

/// The kind of file system `dir` is on.
pub fn fs_kind(_dir: &Path) -> FsKind {
    FsKind::Unknown
}

/// Whether a lock error says the file system has no lock support.
pub fn lock_unsupported(_e: &io::Error) -> bool {
    false
}

/// The note a lock refusal adds, when Refugium can tell it is true.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LockNote {
    /// The folder is on this network file system.
    Network(String),
    /// The lock error says the file system gives no lock.
    NoLocks,
}

/// The note for a lock error (`unsupported`: [`lock_unsupported`]) on a
/// folder of kind `fs`; `None` when neither says so.
pub fn lock_note(_unsupported: bool, _fs: &FsKind) -> Option<LockNote> {
    None
}

/// Try the exclusive lock on the lock file `f`, without waiting.
pub fn try_lock(f: &File) -> Result<(), TryLockError> {
    f.try_lock()
}

/// Write this process into the held lock file `f` (best effort).
pub(crate) fn write_holder(_f: &File) {}

/// Empty the held lock file `f` before the lock goes (best effort).
pub(crate) fn clear_holder(_f: &File) {}
