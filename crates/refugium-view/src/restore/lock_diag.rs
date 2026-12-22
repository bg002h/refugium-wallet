//! The scan record's lock file, diagnosed (UI erratum D24-E10, ratified by the
//! Brian 2026-10-21 ratification batch;
//! Brian 2026-10-21 on PR 39's review Minors M1, "make error also state
//! something like: note, network mounted folder doesn't support file lock (if
//! we can tell that statement is true)", and M4, "display lock status with
//! the id of what instance owns the lock? can we tell if that instance is
//! running?").
//!
//! - **Who holds the lock.** A write that takes the lock writes
//!   [`Holder::this_process`] into the lock file ([`HOLDER_HEADER`], then
//!   `<pid>\t<start>\t<host>`) and empties it before it lets the lock go. On
//!   Windows the lock covers one byte far past that text ([`try_lock`]), so
//!   another process can read it (a whole-file `LockFileEx` lock would make
//!   the text unreadable to every other handle).
//! - **Whether it still runs.** On the same computer, by its process id AND
//!   its start time ([`liveness`]), so a reused id does not count as the
//!   holder; on another computer Refugium cannot check.
//! - **The network-folder note.** Only when a lock error says the file system
//!   gives no lock ([`lock_unsupported`]) or the folder is on a network file
//!   system Refugium recognises ([`fs_kind`]); never when it cannot tell.

use std::fs::{File, TryLockError};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

/// How long a write waits for the lock before step 6 shows who holds it
/// (and Cancel).
pub const LOCK_WAIT_SHOW: Duration = Duration::from_secs(3);

/// How often a waiting write tries the lock again (and re-reads who holds
/// it once shown).
pub const LOCK_POLL: Duration = Duration::from_millis(100);

/// The lock file's first line while a process holds the lock.
pub const HOLDER_HEADER: &str = "refugium lock holder 1";

/// At most this many bytes of a lock file are read: a holder's text is far
/// shorter, so a longer file is not well formed.
const HOLDER_MAX_BYTES: u64 = 4_096;

/// A computer name longer than this is not well formed.
const HOST_MAX_CHARS: usize = 255;

/// The process that holds the lock, as its lock file says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Holder {
    /// Its process id.
    pub pid: u32,
    /// Its start time as the OS gives it (Linux: clock ticks since boot;
    /// macOS: microseconds since 1970; Windows: 100 ns units since 1601),
    /// when known.
    pub start: Option<u64>,
    /// Its computer's name.
    pub host: String,
}

impl Holder {
    /// This process.
    pub fn this_process() -> Holder {
        let pid = std::process::id();
        let start = match process_start(pid) {
            Probe::Started(s) => Some(s),
            Probe::Gone | Probe::CannotTell => None,
        };
        Holder {
            pid,
            start,
            host: this_host(),
        }
    }

    /// The lock file's text for this holder: [`HOLDER_HEADER`], then
    /// `<pid>\t<start>\t<host>`, with `-` for an unknown start time.
    pub fn text(&self) -> String {
        let start = self.start.map_or_else(|| "-".to_owned(), |s| s.to_string());
        format!("{HOLDER_HEADER}\n{}\t{start}\t{}\n", self.pid, self.host)
    }

    /// The holder a lock file's text names, if it is well formed: the
    /// header, one holder line and nothing after it; a host that is not
    /// empty, has no control character and is at most 255 characters.
    pub fn parse(text: &str) -> Option<Holder> {
        let mut lines = text.split('\n');
        if lines.next()? != HOLDER_HEADER {
            return None;
        }
        let line = lines.next()?;
        match (lines.next(), lines.next()) {
            (None, _) | (Some(""), None) => {}
            _ => return None,
        }
        let mut f = line.splitn(3, '\t');
        let pid = f.next()?.parse().ok()?;
        let start = match f.next()? {
            "-" => None,
            s => Some(s.parse().ok()?),
        };
        let host = f.next()?;
        if host.is_empty()
            || host.chars().count() > HOST_MAX_CHARS
            || host.chars().any(char::is_control)
        {
            return None;
        }
        Some(Holder {
            pid,
            start,
            host: host.to_owned(),
        })
    }
}

/// What the OS says about a process id.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Probe {
    /// No process has this id (or it has exited).
    Gone,
    /// A process has this id; it started at this time.
    Started(u64),
    /// The OS does not say.
    CannotTell,
}

/// What the OS says about process `pid` (Linux `/proc/<pid>/stat`, macOS
/// `proc_pidinfo`, Windows `OpenProcess` and `GetProcessTimes`; elsewhere it
/// cannot tell).
pub fn process_start(pid: u32) -> Probe {
    os::process_start(pid)
}

/// This computer's name ("" when it has none Refugium can show).
pub fn this_host() -> String {
    let h = gethostname::gethostname().to_string_lossy().into_owned();
    if h.chars().count() > HOST_MAX_CHARS || h.chars().any(char::is_control) {
        return String::new();
    }
    h
}

/// Whether the holder still runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Liveness {
    /// Same computer: a process with its id and start time runs.
    Running,
    /// Same computer: no process with its id and start time runs.
    NotRunning,
    /// Same computer, but the OS does not say (or no start time is on file).
    CannotTell,
    /// Another computer: Refugium cannot check.
    OtherHost,
}

/// Whether `holder` still runs, seen from `this_host`, by `probe`. Another
/// computer (or this computer's name unknown) is never probed. On this
/// computer only the id AND the start time together count, so a process
/// that reused the id is not the holder.
pub fn liveness(holder: &Holder, this_host: &str, probe: &dyn Fn(u32) -> Probe) -> Liveness {
    if this_host.is_empty() || holder.host != this_host {
        return Liveness::OtherHost;
    }
    let Some(start) = holder.start else {
        return Liveness::CannotTell;
    };
    match probe(holder.pid) {
        Probe::Started(s) if s == start => Liveness::Running,
        Probe::Started(_) | Probe::Gone => Liveness::NotRunning,
        Probe::CannotTell => Liveness::CannotTell,
    }
}

/// Who holds the lock, as step 6 shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HolderView {
    /// The lock file is empty, unreadable or not well formed: "unknown
    /// holder".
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
    text: Option<&str>,
    this_host: &str,
    probe: &dyn Fn(u32) -> Probe,
) -> HolderView {
    match text.and_then(Holder::parse) {
        Some(holder) => HolderView::Known {
            liveness: liveness(&holder, this_host, probe),
            holder,
        },
        None => HolderView::Unknown,
    }
}

/// Who holds the lock, from the lock file at `lock_file` (never panics: a
/// missing, unreadable, over-long or non-UTF-8 file is "unknown holder").
pub fn read_holder(lock_file: &Path) -> HolderView {
    let text = File::open(lock_file)
        .and_then(|f| {
            let mut v = Vec::new();
            f.take(HOLDER_MAX_BYTES + 1).read_to_end(&mut v)?;
            Ok(v)
        })
        .ok()
        .filter(|v| v.len() as u64 <= HOLDER_MAX_BYTES)
        .and_then(|v| String::from_utf8(v).ok());
    holder_view(text.as_deref(), &this_host(), &process_start)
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
    /// Not a network file system Refugium recognises.
    Local,
    /// The OS did not say.
    Unknown,
}

/// Linux: a `statfs` `f_type` (only its low 32 bits count, so a 32-bit
/// `f_type` that sign-extended reads the same). FUSE and 9p are not
/// claimed: Refugium cannot tell what is behind them.
pub fn fs_kind_from_linux_magic(magic: u64) -> FsKind {
    let name = match magic & 0xFFFF_FFFF {
        0x6969 => "nfs",
        0x517B => "smb",
        0xFF53_4D42 => "cifs",
        0xFE53_4D42 => "smb2",
        0x5346_414F | 0x6B41_4653 => "afs",
        0x7375_7245 => "coda",
        0x564C => "ncp",
        0x00C3_6400 => "ceph",
        _ => return FsKind::Local,
    };
    FsKind::Network(name.to_owned())
}

/// macOS: a `statfs` `f_fstypename`.
pub fn fs_kind_from_macos_name(name: &str) -> FsKind {
    match name {
        "" => FsKind::Unknown,
        "nfs" | "smbfs" | "afpfs" | "webdav" => FsKind::Network(name.to_owned()),
        _ => FsKind::Local,
    }
}

/// Windows: a `GetDriveTypeW` value (`DRIVE_REMOTE` is 4; 0 and 1 say
/// nothing).
pub fn fs_kind_from_drive_type(drive_type: u32) -> FsKind {
    match drive_type {
        0 | 1 => FsKind::Unknown,
        4 => FsKind::Network(refugium_words::restore::WINDOWS_NETWORK_DRIVE.to_owned()),
        _ => FsKind::Local,
    }
}

/// The kind of file system `dir` is on.
pub fn fs_kind(dir: &Path) -> FsKind {
    os::fs_kind(dir)
}

/// Whether a lock error says the file system gives no lock: the kind
/// `Unsupported`, or Unix `ENOLCK`, `EOPNOTSUPP` or `ENOTSUP`, or Windows
/// `ERROR_INVALID_FUNCTION` (1) or `ERROR_NOT_SUPPORTED` (50).
pub fn lock_unsupported(e: &io::Error) -> bool {
    e.kind() == io::ErrorKind::Unsupported || e.raw_os_error().is_some_and(os::no_lock_code)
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
/// folder of kind `fs`: the network file system when known, else "no lock"
/// when the error says so, else none.
pub fn lock_note(unsupported: bool, fs: &FsKind) -> Option<LockNote> {
    match fs {
        FsKind::Network(name) => Some(LockNote::Network(name.clone())),
        FsKind::Local | FsKind::Unknown if unsupported => Some(LockNote::NoLocks),
        FsKind::Local | FsKind::Unknown => None,
    }
}

/// Try the exclusive lock on the lock file `f`, without waiting: Unix
/// `flock` (std's `try_lock`); Windows `LockFileEx` on one byte at 2^62, past
/// the holder's text, so that text stays readable to other handles.
pub fn try_lock(f: &File) -> Result<(), TryLockError> {
    os::try_lock(f)
}

/// Take the exclusive lock on the lock file `f`, waiting as long as it
/// takes (the OS's blocking lock, on the same range as [`try_lock`]).
pub fn lock(f: &File) -> io::Result<()> {
    os::lock(f)
}

/// Let the lock on `f` go (best effort: closing `f` lets it go too).
pub(crate) fn unlock(f: &File) {
    os::unlock(f);
}

/// Write this process into the held lock file `f` (best effort: the lock,
/// not this text, keeps two writers apart).
pub(crate) fn write_holder(f: &File) {
    let text = Holder::this_process().text();
    let mut w = f;
    let _ = f
        .set_len(0)
        .and_then(|()| w.seek(SeekFrom::Start(0)))
        .and_then(|_| w.write_all(text.as_bytes()))
        .and_then(|()| w.flush());
}

/// Empty the held lock file `f` before the lock goes (best effort).
pub(crate) fn clear_holder(f: &File) {
    let _ = f.set_len(0);
}

#[cfg(target_os = "linux")]
mod os {
    use super::{FsKind, Probe, fs_kind_from_linux_magic};
    use std::fs::{File, TryLockError};
    use std::path::Path;

    /// `/proc/<pid>/stat`'s field 22 (`starttime`); a zombie (`Z`, `X`) has
    /// exited.
    pub(super) fn process_start(pid: u32) -> Probe {
        match std::fs::read_to_string(format!("/proc/{pid}/stat")) {
            Ok(text) => parse_stat(&text),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Probe::Gone,
            Err(_) => Probe::CannotTell,
        }
    }

    fn parse_stat(text: &str) -> Probe {
        // `<pid> (<comm>) <state> ...`: comm may hold spaces and parens, so
        // the fields start after the last ')'.
        let Some(i) = text.rfind(')') else {
            return Probe::CannotTell;
        };
        let fields: Vec<&str> = text[i + 1..].split_whitespace().collect();
        if matches!(fields.first(), Some(&"Z" | &"X" | &"x")) {
            return Probe::Gone;
        }
        // fields[0] is field 3 (state), so field 22 is fields[19].
        fields
            .get(19)
            .and_then(|s| s.parse().ok())
            .map_or(Probe::CannotTell, Probe::Started)
    }

    pub(super) fn fs_kind(dir: &Path) -> FsKind {
        use std::os::unix::ffi::OsStrExt;
        let Ok(c) = std::ffi::CString::new(dir.as_os_str().as_bytes()) else {
            return FsKind::Unknown;
        };
        // SAFETY: `statfs` is plain data, for which all zeroes is a value.
        let mut s: libc::statfs = unsafe { std::mem::zeroed() };
        // SAFETY: `c` is a NUL-terminated path and `s` a writable `statfs`,
        // both alive across the call.
        if unsafe { libc::statfs(c.as_ptr(), &mut s) } != 0 {
            return FsKind::Unknown;
        }
        // `f_type`'s type differs between Linux targets (i64, i32, u64).
        #[allow(clippy::unnecessary_cast)]
        let magic = s.f_type as u64;
        fs_kind_from_linux_magic(magic)
    }

    pub(super) fn no_lock_code(code: i32) -> bool {
        [libc::ENOLCK, libc::EOPNOTSUPP, libc::ENOTSUP].contains(&code)
    }

    pub(super) fn try_lock(f: &File) -> Result<(), TryLockError> {
        f.try_lock()
    }

    pub(super) fn lock(f: &File) -> std::io::Result<()> {
        f.lock()
    }

    pub(super) fn unlock(f: &File) {
        let _ = f.unlock();
    }
}

#[cfg(target_os = "macos")]
mod os {
    use super::{FsKind, Probe, fs_kind_from_macos_name};
    use std::fs::{File, TryLockError};
    use std::path::Path;

    /// `proc_pidinfo(PROC_PIDTBSDINFO)`'s start time, in microseconds.
    pub(super) fn process_start(pid: u32) -> Probe {
        let Ok(pid) = libc::c_int::try_from(pid) else {
            return Probe::Gone;
        };
        let size = std::mem::size_of::<libc::proc_bsdinfo>();
        let Ok(want) = libc::c_int::try_from(size) else {
            return Probe::CannotTell;
        };
        // SAFETY: `proc_bsdinfo` is plain data, for which all zeroes is a
        // value.
        let mut info: libc::proc_bsdinfo = unsafe { std::mem::zeroed() };
        // SAFETY: `info` is a writable `proc_bsdinfo` of `want` bytes,
        // alive across the call.
        let got = unsafe {
            libc::proc_pidinfo(
                pid,
                libc::PROC_PIDTBSDINFO,
                0,
                (&mut info as *mut libc::proc_bsdinfo).cast(),
                want,
            )
        };
        if got == want {
            return Probe::Started(
                info.pbi_start_tvsec
                    .saturating_mul(1_000_000)
                    .saturating_add(info.pbi_start_tvusec),
            );
        }
        if std::io::Error::last_os_error().raw_os_error() == Some(libc::ESRCH) {
            Probe::Gone
        } else {
            Probe::CannotTell
        }
    }

    pub(super) fn fs_kind(dir: &Path) -> FsKind {
        use std::os::unix::ffi::OsStrExt;
        let Ok(c) = std::ffi::CString::new(dir.as_os_str().as_bytes()) else {
            return FsKind::Unknown;
        };
        // SAFETY: `statfs` is plain data, for which all zeroes is a value.
        let mut s: libc::statfs = unsafe { std::mem::zeroed() };
        // SAFETY: `c` is a NUL-terminated path and `s` a writable `statfs`,
        // both alive across the call.
        if unsafe { libc::statfs(c.as_ptr(), &mut s) } != 0 {
            return FsKind::Unknown;
        }
        // SAFETY: the kernel NUL-terminates `f_fstypename` within its array.
        let name = unsafe { std::ffi::CStr::from_ptr(s.f_fstypename.as_ptr()) };
        fs_kind_from_macos_name(&name.to_string_lossy())
    }

    pub(super) fn no_lock_code(code: i32) -> bool {
        [libc::ENOLCK, libc::EOPNOTSUPP, libc::ENOTSUP].contains(&code)
    }

    pub(super) fn try_lock(f: &File) -> Result<(), TryLockError> {
        f.try_lock()
    }

    pub(super) fn lock(f: &File) -> std::io::Result<()> {
        f.lock()
    }

    pub(super) fn unlock(f: &File) {
        let _ = f.unlock();
    }
}

#[cfg(windows)]
mod os {
    use super::{FsKind, Probe, fs_kind_from_drive_type};
    use std::fs::{File, TryLockError};
    use std::io;
    use std::os::windows::ffi::OsStrExt;
    use std::os::windows::io::AsRawHandle;
    use std::path::Path;

    use windows_sys::Win32::Foundation::{CloseHandle, FILETIME, HANDLE, STILL_ACTIVE};
    use windows_sys::Win32::Storage::FileSystem::{
        GetDriveTypeW, GetVolumePathNameW, LOCKFILE_EXCLUSIVE_LOCK, LOCKFILE_FAIL_IMMEDIATELY,
        LockFileEx, UnlockFileEx,
    };
    use windows_sys::Win32::System::IO::OVERLAPPED;
    use windows_sys::Win32::System::Threading::{
        GetExitCodeProcess, GetProcessTimes, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION,
    };

    /// The locked byte's offset, high half: 2^62, far past the holder's text.
    const LOCK_OFFSET_HIGH: u32 = 0x4000_0000;
    /// `ERROR_INVALID_PARAMETER`: `OpenProcess` on an id no process has.
    const ERROR_INVALID_PARAMETER: i32 = 87;
    /// `ERROR_LOCK_VIOLATION`: another handle holds the range.
    const ERROR_LOCK_VIOLATION: i32 = 33;

    /// `GetProcessTimes`' creation time, while `GetExitCodeProcess` says it
    /// still runs.
    pub(super) fn process_start(pid: u32) -> Probe {
        // SAFETY: a plain call; the handle is closed below.
        let h = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
        if h == 0 {
            return if io::Error::last_os_error().raw_os_error() == Some(ERROR_INVALID_PARAMETER) {
                Probe::Gone
            } else {
                Probe::CannotTell
            };
        }
        let zero = FILETIME {
            dwLowDateTime: 0,
            dwHighDateTime: 0,
        };
        let (mut created, mut exited, mut kernel, mut user) = (zero, zero, zero, zero);
        let mut code = 0u32;
        // SAFETY: `h` is an open process handle; each out-pointer is a
        // writable local, alive across the calls.
        let (times, ex) = unsafe {
            let times = GetProcessTimes(h, &mut created, &mut exited, &mut kernel, &mut user);
            let ex = GetExitCodeProcess(h, &mut code);
            CloseHandle(h);
            (times, ex)
        };
        if times == 0 || ex == 0 {
            return Probe::CannotTell;
        }
        if i64::from(code) != i64::from(STILL_ACTIVE) {
            return Probe::Gone;
        }
        Probe::Started((u64::from(created.dwHighDateTime) << 32) | u64::from(created.dwLowDateTime))
    }

    pub(super) fn fs_kind(dir: &Path) -> FsKind {
        let wide: Vec<u16> = dir.as_os_str().encode_wide().chain(Some(0)).collect();
        let mut root = vec![0u16; 32_768];
        let Ok(len) = u32::try_from(root.len()) else {
            return FsKind::Unknown;
        };
        // SAFETY: `wide` is NUL-terminated; `root` is writable for `len`
        // UTF-16 units; both alive across the call.
        if unsafe { GetVolumePathNameW(wide.as_ptr(), root.as_mut_ptr(), len) } == 0 {
            return FsKind::Unknown;
        }
        // SAFETY: `root` now holds a NUL-terminated volume path.
        fs_kind_from_drive_type(unsafe { GetDriveTypeW(root.as_ptr()) })
    }

    pub(super) fn no_lock_code(code: i32) -> bool {
        // ERROR_INVALID_FUNCTION, ERROR_NOT_SUPPORTED.
        code == 1 || code == 50
    }

    fn range() -> OVERLAPPED {
        // SAFETY: `OVERLAPPED` is plain data, for which all zeroes is a value.
        let mut ov: OVERLAPPED = unsafe { std::mem::zeroed() };
        ov.Anonymous.Anonymous.Offset = 0;
        ov.Anonymous.Anonymous.OffsetHigh = LOCK_OFFSET_HIGH;
        ov
    }

    pub(super) fn try_lock(f: &File) -> Result<(), TryLockError> {
        let mut ov = range();
        // SAFETY: `f`'s handle is open for the call; `ov` is alive across it
        // (a synchronous handle, so the call completes before it returns).
        let ok = unsafe {
            LockFileEx(
                f.as_raw_handle() as HANDLE,
                LOCKFILE_EXCLUSIVE_LOCK | LOCKFILE_FAIL_IMMEDIATELY,
                0,
                1,
                0,
                &mut ov,
            )
        };
        if ok != 0 {
            return Ok(());
        }
        let e = io::Error::last_os_error();
        if e.raw_os_error() == Some(ERROR_LOCK_VIOLATION) {
            Err(TryLockError::WouldBlock)
        } else {
            Err(TryLockError::Error(e))
        }
    }

    pub(super) fn lock(f: &File) -> io::Result<()> {
        let mut ov = range();
        // SAFETY: as in `try_lock`; without LOCKFILE_FAIL_IMMEDIATELY the
        // call returns once the range is locked (a synchronous handle).
        let ok = unsafe {
            LockFileEx(
                f.as_raw_handle() as HANDLE,
                LOCKFILE_EXCLUSIVE_LOCK,
                0,
                1,
                0,
                &mut ov,
            )
        };
        if ok != 0 {
            Ok(())
        } else {
            Err(io::Error::last_os_error())
        }
    }

    pub(super) fn unlock(f: &File) {
        let mut ov = range();
        // SAFETY: as in `try_lock`; the same one-byte range.
        let _ = unsafe { UnlockFileEx(f.as_raw_handle() as HANDLE, 0, 1, 0, &mut ov) };
    }
}

#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
mod os {
    use super::{FsKind, Probe};
    use std::fs::{File, TryLockError};
    use std::path::Path;

    pub(super) fn process_start(_pid: u32) -> Probe {
        Probe::CannotTell
    }

    pub(super) fn fs_kind(_dir: &Path) -> FsKind {
        FsKind::Unknown
    }

    pub(super) fn no_lock_code(_code: i32) -> bool {
        false
    }

    pub(super) fn try_lock(f: &File) -> Result<(), TryLockError> {
        f.try_lock()
    }

    pub(super) fn lock(f: &File) -> std::io::Result<()> {
        f.lock()
    }

    pub(super) fn unlock(f: &File) {
        let _ = f.unlock();
    }
}
