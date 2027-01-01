//! Create, open and save a v0 file (SPEC_gui_save_load_v0 SL-2, SL-7): the
//! size check, the lock, the atomic write, and the [`FileOps`] seam through
//! which a test injects a failure at create, write, flush, rename or lock.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{SystemTime, UNIX_EPOCH};

use super::format::{
    self, BODY0_OFFSET, Body, FILE_SIZE, Item, KdfParams, NONCE_LEN, PART_BODY, PART_WRAP,
    Password, Record, SALT_LEN, SLOT0_LEN, SLOT0_OFFSET, SecretBytes, WRAP_LEN,
};
use crate::restore::scan_record::ConfigEnv;

/// The clock: Unix seconds.
pub trait Clock: Send + Sync {
    /// Now, in Unix seconds.
    fn now_secs(&self) -> u64;
    /// The computer's local zone at Unix second `at_secs`: seconds east of UTC.
    fn utc_offset_secs(&self, at_secs: u64) -> i32 {
        let _ = at_secs;
        0
    }
}

/// The random source (the OS CSPRNG in production).
pub trait Random: Send + Sync {
    /// Fill `buf` with random bytes.
    fn fill(&self, buf: &mut [u8]);
}

/// A held lock; dropping it lets the lock go.
pub trait LockGuard: Send {}

/// Why a lock was not taken.
#[derive(Debug)]
pub enum LockError {
    /// Another window (or process) holds it.
    Held,
    /// Any other reason (a folder that refuses locks).
    Failed(io::Error),
}

/// The identity of a file on its volume: two paths name one file exactly when their ids are equal
/// (SL-6 "Exports and the open file", SL-E39). Unix: device and inode; Windows: volume serial
/// number and file index.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FileId {
    volume: u64,
    index: u64,
}

impl FileId {
    /// An identity, for a test's `FileOps` to return.
    pub fn new(volume: u64, index: u64) -> Self {
        FileId { volume, index }
    }
}

/// A file being written.
pub trait WriteFile {
    /// Write all of `bytes`.
    fn write_all(&mut self, bytes: &[u8]) -> io::Result<()>;
    /// Flush the file's data to the disk.
    fn flush(&mut self) -> io::Result<()>;
}

/// Everything `file` does to the file system.
pub trait FileOps: Send + Sync {
    /// The length of the file at `path` (`NotFound` when there is none).
    fn len(&self, path: &Path) -> io::Result<u64>;
    /// The whole file.
    fn read(&self, path: &Path) -> io::Result<Vec<u8>>;
    /// Create the file at `path` new for writing; any entry already there is an error.
    fn create(&self, path: &Path) -> io::Result<Box<dyn WriteFile>>;
    /// Rename `from` over `to`.
    fn rename(&self, from: &Path, to: &Path) -> io::Result<()>;
    /// Flush the folder `dir` (a no-op where a folder cannot be flushed).
    fn sync_dir(&self, dir: &Path) -> io::Result<()>;
    /// Remove the file at `path`.
    fn remove(&self, path: &Path) -> io::Result<()>;
    /// Take the exclusive lock on the lock file `path` (created empty when
    /// missing, never deleted), without waiting.
    fn lock(&self, path: &Path) -> Result<Box<dyn LockGuard>, LockError>;
    /// Mark the save file at `path` excluded from backups, after each write's rename (SL-18
    /// item 8, W5): on macOS Apple's `kCFURLIsExcludedFromBackupKey`, set on every save as
    /// Apple's documentation asks; elsewhere nothing. Best effort: a failure is ignored.
    fn exclude_from_backup(&self, path: &Path) {
        backup::exclude(path);
    }
    /// Whether a regular file (not a link, not a folder) is at `path` (SL-E20).
    fn is_regular_file(&self, path: &Path) -> io::Result<bool> {
        fs::symlink_metadata(path).map(|m| m.file_type().is_file())
    }
    /// The file `path` names: a path that is itself a symbolic link resolved, any other as it is (SL-E20).
    fn resolve(&self, path: &Path) -> io::Result<PathBuf> {
        if fs::symlink_metadata(path)?.file_type().is_symlink() {
            fs::canonicalize(path)
        } else {
            Ok(path.to_path_buf())
        }
    }
    /// The identity of the file `path` names (links followed; `NotFound` when nothing is there)
    /// (SL-E39).
    fn file_id(&self, path: &Path) -> io::Result<FileId> {
        hold_sys::file_id(path)
    }
    /// Take the shared lock on the save file `path` itself (opened for reading, never created),
    /// without waiting: the hold (SL-6 "Exports and the open file", SL-E40).
    fn hold(&self, path: &Path) -> Result<Box<dyn LockGuard>, LockError> {
        let file = File::open(path).map_err(LockError::Failed)?;
        match hold_sys::try_lock(&file, false) {
            Ok(()) => Ok(Box::new(DiskHold(file))),
            Err(fs::TryLockError::WouldBlock) => Err(LockError::Held),
            Err(fs::TryLockError::Error(e)) => Err(LockError::Failed(e)),
        }
    }
    /// Whether some process holds a lock on the regular file `path` names (links followed): an
    /// exclusive lock is tried without waiting and let go at once. `Ok(false)` for anything that
    /// is not a regular file; `NotFound` when nothing is there (SL-E40).
    fn is_held(&self, path: &Path) -> io::Result<bool> {
        if !fs::metadata(path)?.is_file() {
            return Ok(false);
        }
        let file = match hold_sys::open_probe(path) {
            Ok(f) => f,
            // Every export opens its file for writing (`write_private`), which needs the same write
            // access: it fails on its own as today and cannot overwrite the file.
            Err(e) if hold_sys::probe_unwritable(&e) => return Ok(false),
            Err(e) => return Err(e),
        };
        match hold_sys::try_lock(&file, true) {
            Ok(()) => {
                hold_sys::unlock(&file);
                Ok(false)
            }
            Err(fs::TryLockError::WouldBlock) => Ok(true),
            Err(fs::TryLockError::Error(e)) => Err(e),
        }
    }
}

/// The real file system.
pub struct StdOps;

/// A file being written to disk.
struct DiskFile(File);

impl WriteFile for DiskFile {
    fn write_all(&mut self, bytes: &[u8]) -> io::Result<()> {
        Write::write_all(&mut self.0, bytes)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.0.sync_all()
    }
}

/// The lock on a lock file; closing the file (or the process ending) lets go.
struct DiskLock {
    _file: File,
}

impl LockGuard for DiskLock {}

/// The hold on a save file (SL-E40): its lock goes before its handle closes.
struct DiskHold(File);

impl LockGuard for DiskHold {}

impl Drop for DiskHold {
    fn drop(&mut self) {
        hold_sys::unlock(&self.0);
    }
}

/// The hold's lock and the file identity, per target (SL-E39, SL-E40). Unix: flock on the whole
/// file (`try_lock_shared` for the hold, `try_lock` for the probe), which stops no read or write.
/// Windows: one byte at 2^62, past any file's end (the range restore/lock_diag.rs locks), so it
/// stops no read or write either; std's whole-range lock would.
#[cfg(unix)]
mod hold_sys {
    use std::fs::{File, OpenOptions, TryLockError};
    use std::io;
    use std::os::unix::fs::MetadataExt;
    use std::path::Path;

    use super::FileId;

    pub(super) fn file_id(path: &Path) -> io::Result<FileId> {
        let m = std::fs::metadata(path)?;
        Ok(FileId::new(m.dev(), m.ino()))
    }

    /// Read and write, never created or truncated: an NFS client takes flock's exclusive lock only
    /// on a file open for writing (flock(2), "NFS details").
    pub(super) fn open_probe(path: &Path) -> io::Result<File> {
        OpenOptions::new().read(true).write(true).open(path)
    }

    pub(super) fn probe_unwritable(e: &io::Error) -> bool {
        matches!(
            e.kind(),
            io::ErrorKind::PermissionDenied | io::ErrorKind::ReadOnlyFilesystem
        )
    }

    pub(super) fn try_lock(f: &File, exclusive: bool) -> Result<(), TryLockError> {
        if exclusive {
            f.try_lock()
        } else {
            f.try_lock_shared()
        }
    }

    pub(super) fn unlock(f: &File) {
        let _ = f.unlock();
    }
}

#[cfg(windows)]
mod hold_sys {
    use std::fs::{File, OpenOptions, TryLockError};
    use std::io;
    use std::os::windows::fs::OpenOptionsExt;
    use std::os::windows::io::AsRawHandle;
    use std::path::Path;

    use windows_sys::Win32::Foundation::HANDLE;
    use windows_sys::Win32::Storage::FileSystem::{
        BY_HANDLE_FILE_INFORMATION, FILE_FLAG_BACKUP_SEMANTICS, FILE_SHARE_DELETE, FILE_SHARE_READ,
        FILE_SHARE_WRITE, GetFileInformationByHandle, LOCKFILE_EXCLUSIVE_LOCK,
        LOCKFILE_FAIL_IMMEDIATELY, LockFileEx, UnlockFileEx,
    };
    use windows_sys::Win32::System::IO::OVERLAPPED;

    use super::FileId;

    /// The locked byte's offset, high half: 2^62.
    const OFFSET_HIGH: u32 = 0x4000_0000;
    /// `ERROR_LOCK_VIOLATION`: another handle holds the range.
    const ERROR_LOCK_VIOLATION: i32 = 33;

    /// The identity, read from a handle opened with no access and every share (so a file another
    /// program holds without sharing still opens); backup semantics lets a folder path open too.
    pub(super) fn file_id(path: &Path) -> io::Result<FileId> {
        let file = OpenOptions::new()
            .access_mode(0)
            .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE)
            .custom_flags(FILE_FLAG_BACKUP_SEMANTICS)
            .open(path)?;
        // SAFETY: `BY_HANDLE_FILE_INFORMATION` is plain data, for which all zeroes is a value.
        let mut info: BY_HANDLE_FILE_INFORMATION = unsafe { std::mem::zeroed() };
        // SAFETY: `file`'s handle is open for the call and `info` is a live out-parameter.
        let ok = unsafe { GetFileInformationByHandle(file.as_raw_handle() as HANDLE, &mut info) };
        if ok == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(FileId::new(
            u64::from(info.dwVolumeSerialNumber),
            (u64::from(info.nFileIndexHigh) << 32) | u64::from(info.nFileIndexLow),
        ))
    }

    pub(super) fn open_probe(path: &Path) -> io::Result<File> {
        File::open(path)
    }

    pub(super) fn probe_unwritable(_: &io::Error) -> bool {
        false
    }

    fn range() -> OVERLAPPED {
        // SAFETY: `OVERLAPPED` is plain data, for which all zeroes is a value.
        let mut ov: OVERLAPPED = unsafe { std::mem::zeroed() };
        ov.Anonymous.Anonymous.Offset = 0;
        ov.Anonymous.Anonymous.OffsetHigh = OFFSET_HIGH;
        ov
    }

    pub(super) fn try_lock(f: &File, exclusive: bool) -> Result<(), TryLockError> {
        let mut ov = range();
        let flags = if exclusive {
            LOCKFILE_EXCLUSIVE_LOCK | LOCKFILE_FAIL_IMMEDIATELY
        } else {
            LOCKFILE_FAIL_IMMEDIATELY
        };
        // SAFETY: `f`'s handle is open for the call; `ov` is alive across it (a synchronous
        // handle, so the call completes before it returns).
        let ok = unsafe { LockFileEx(f.as_raw_handle() as HANDLE, flags, 0, 1, 0, &mut ov) };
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

    pub(super) fn unlock(f: &File) {
        let mut ov = range();
        // SAFETY: as in `try_lock`; the same one-byte range.
        let _ = unsafe { UnlockFileEx(f.as_raw_handle() as HANDLE, 0, 1, 0, &mut ov) };
    }
}

#[cfg(not(any(unix, windows)))]
mod hold_sys {
    use std::fs::{File, TryLockError};
    use std::io;
    use std::path::Path;

    use super::FileId;

    pub(super) fn file_id(_: &Path) -> io::Result<FileId> {
        Err(io::ErrorKind::Unsupported.into())
    }

    pub(super) fn open_probe(path: &Path) -> io::Result<File> {
        File::open(path)
    }

    pub(super) fn probe_unwritable(_: &io::Error) -> bool {
        false
    }

    pub(super) fn try_lock(_: &File, _: bool) -> Result<(), TryLockError> {
        Err(TryLockError::Error(io::ErrorKind::Unsupported.into()))
    }

    pub(super) fn unlock(_: &File) {}
}

/// The paths of the save files this process holds open: one entry per `OpenFile` from the moment
/// it is returned until its `close` runs (SL-E39). An export compares its path with each.
static OPEN_FILES: Mutex<Vec<(u64, PathBuf)>> = Mutex::new(Vec::new());
static NEXT_TOKEN: AtomicU64 = AtomicU64::new(0);

/// Enter `path` in the list; the token removes exactly this entry.
fn register(path: &Path) -> u64 {
    let token = NEXT_TOKEN.fetch_add(1, Ordering::Relaxed);
    OPEN_FILES
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .push((token, path.to_path_buf()));
    token
}

fn unregister(token: u64) {
    OPEN_FILES
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .retain(|(t, _)| *t != token);
}

fn open_paths() -> Vec<PathBuf> {
    OPEN_FILES
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .iter()
        .map(|(_, p)| p.clone())
        .collect()
}

/// On Unix a file this opens is created with mode 0600 (the mask can only narrow it); Windows keeps
/// its default.
pub(crate) fn private(options: &mut OpenOptions) -> &mut OpenOptions {
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    options
}

/// Write `bytes` to `path` for an export (file-output convention R2, R4): a regular file or no
/// file at `path` (a symbolic link resolved first) is replaced whole by a renamed temporary file,
/// or not at all; anything else is written directly, as before.
pub fn write_private(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let ops = StdOps;
    let fin = match fs::symlink_metadata(path) {
        Ok(m) if m.file_type().is_symlink() => match ops.resolve(path) {
            Ok(p) => p,
            Err(_) => return write_direct(path, bytes),
        },
        _ => path.to_path_buf(),
    };
    match fs::metadata(&fin) {
        Ok(m) if m.is_file() => {
            let f = OpenOptions::new().write(true).open(&fin)?;
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                f.set_permissions(fs::Permissions::from_mode(0o600))?;
            }
            drop(f);
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        _ => return write_direct(path, bytes),
    }
    let dir = folder(&fin);
    let pid = std::process::id();
    let mut n = 0u32;
    let (tmp, mut w) = loop {
        let t = dir.join(format!(".refugium-wallet.{pid}.{n}.tmp"));
        match private(OpenOptions::new().write(true).create_new(true)).open(&t) {
            Ok(w) => break (t, w),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists && n < 99 => n += 1,
            Err(e) => return Err(e),
        }
    };
    let written = w.write_all(bytes).and_then(|()| sync_export(&w));
    drop(w);
    if let Err(e) = written {
        let _ = ops.remove(&tmp);
        return Err(e);
    }
    finish_rename(&ops, &tmp, &fin)
}

fn write_direct(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut f = private(OpenOptions::new().write(true).create(true).truncate(true)).open(path)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        f.set_permissions(fs::Permissions::from_mode(0o600))?;
    }
    f.write_all(bytes)
}

/// The temporary export's sync: `sync_all`, and on Apple targets, when `F_FULLFSYNC` gives ENOTSUP
/// (45, SMB and some FUSE volumes), a plain `fsync(2)` whose result stands (architect-me41-s1-i1;
/// mnemonic-io-lib 0.1.5 `sync_temp`).
fn sync_export(f: &File) -> io::Result<()> {
    #[cfg(test)]
    tests::EVENTS.with(|e| e.borrow_mut().push("sync"));
    full_sync_or_plain(cfg!(target_vendor = "apple"), f.sync_all(), || {
        plain_fsync(f)
    })
}

/// `sync_export`'s rule, apart so every platform tests it: only ENOTSUP on Apple falls back.
fn full_sync_or_plain(
    apple: bool,
    full: io::Result<()>,
    plain: impl FnOnce() -> io::Result<()>,
) -> io::Result<()> {
    match full {
        Err(e) if apple && e.raw_os_error() == Some(45) => plain(),
        r => r,
    }
}

#[cfg(unix)]
fn plain_fsync(f: &File) -> io::Result<()> {
    use std::os::fd::AsRawFd;
    // SAFETY: `f`'s descriptor is open for the whole call.
    if unsafe { libc::fsync(f.as_raw_fd()) } == 0 {
        Ok(())
    } else {
        Err(io::Error::last_os_error())
    }
}

#[cfg(not(unix))]
fn plain_fsync(f: &File) -> io::Result<()> {
    f.sync_all()
}

impl FileOps for StdOps {
    fn len(&self, path: &Path) -> io::Result<u64> {
        fs::metadata(path).map(|m| m.len())
    }
    fn read(&self, path: &Path) -> io::Result<Vec<u8>> {
        fs::read(path)
    }
    fn create(&self, path: &Path) -> io::Result<Box<dyn WriteFile>> {
        Ok(Box::new(DiskFile(
            private(OpenOptions::new().write(true).create_new(true)).open(path)?,
        )))
    }
    fn rename(&self, from: &Path, to: &Path) -> io::Result<()> {
        #[cfg(test)]
        tests::EVENTS.with(|e| e.borrow_mut().push("rename"));
        fs::rename(from, to)
    }
    fn sync_dir(&self, dir: &Path) -> io::Result<()> {
        // A folder cannot be opened as a file on Windows.
        #[cfg(unix)]
        {
            File::open(dir)?.sync_all()
        }
        #[cfg(not(unix))]
        {
            let _ = dir;
            Ok(())
        }
    }
    fn remove(&self, path: &Path) -> io::Result<()> {
        fs::remove_file(path)
    }
    fn lock(&self, path: &Path) -> Result<Box<dyn LockGuard>, LockError> {
        let file = private(OpenOptions::new().create(true).write(true).truncate(false))
            .open(path)
            .map_err(LockError::Failed)?;
        // `create(true)` leaves an older, wider lock file as it was: narrow it (best effort; the
        // file is empty, so only its existence shows).
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = file.set_permissions(fs::Permissions::from_mode(0o600));
        }
        match file.try_lock() {
            Ok(()) => Ok(Box::new(DiskLock { _file: file })),
            Err(fs::TryLockError::WouldBlock) => Err(LockError::Held),
            Err(fs::TryLockError::Error(e)) => Err(LockError::Failed(e)),
        }
    }
}

/// The system clock.
pub struct SystemClock;

impl Clock for SystemClock {
    fn now_secs(&self) -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_secs())
    }
    fn utc_offset_secs(&self, at_secs: u64) -> i32 {
        use chrono::TimeZone;
        i64::try_from(at_secs)
            .ok()
            .and_then(|s| chrono::Local.timestamp_opt(s, 0).single())
            .map_or(0, |t| t.offset().local_minus_utc())
    }
}

/// The OS CSPRNG.
pub struct OsRandom;

impl Random for OsRandom {
    fn fill(&self, buf: &mut [u8]) {
        // No key or nonce may come from a failed generator: stop the thread.
        if let Err(e) = getrandom::fill(buf) {
            // not words: this panic is the guard itself.
            panic!("the OS random source failed: {e}");
        }
    }
}

/// The handle `mr-gui` receives: clock, file operations, KDF parameters,
/// random source and the folder environment the start folder comes from.
#[derive(Clone)]
pub struct SaveServices {
    /// The clock.
    pub clock: Arc<dyn Clock>,
    /// The file system.
    pub ops: Arc<dyn FileOps>,
    /// The KDF parameters.
    pub kdf: KdfParams,
    /// The random source.
    pub random: Arc<dyn Random>,
    /// The variables SL-3's app-data folder and home directory come from.
    pub env: ConfigEnv,
}

impl SaveServices {
    /// The production services: the real file system, clock and CSPRNG, the
    /// production KDF parameters and this process's environment.
    pub fn production() -> Self {
        SaveServices {
            clock: Arc::new(SystemClock),
            ops: Arc::new(StdOps),
            kdf: KdfParams::V0,
            random: Arc::new(OsRandom),
            env: ConfigEnv::from_process(),
        }
    }
}

/// `Open` failed.
#[derive(Debug)]
pub enum OpenError {
    /// No file at the path (T10).
    Missing,
    /// Another window holds the lock (T11).
    LockHeld,
    /// The lock failed otherwise (T19).
    LockFailed(io::Error),
    /// A read error that is not the one failure (T18).
    Read(io::Error),
    /// The file holds a private key: it is closed as it was.
    HoldsKey,
    /// The one failure: a wrong password, a damaged file, a file of the wrong
    /// size, a file this format did not write (T13).
    Unreadable,
}

/// `create` failed.
#[derive(Debug)]
pub enum CreateError {
    /// A file exists at the path (T6).
    Exists,
    /// Another window holds the lock (T11).
    LockHeld,
    /// The lock failed otherwise (T19).
    LockFailed(io::Error),
    /// The records do not fit (T21).
    Full,
    /// The write failed, or a check for an existing file failed other than
    /// NotFound (T17); the `.tmp` is removed.
    Write(io::Error),
    /// Something other than a regular file is at the `.tmp` name, or it could not be replaced (T17 naming the `.tmp`, SL-E20).
    TmpInTheWay(io::Error),
    /// The records hold a private key; nothing was written.
    HoldsKey,
}

/// `save` failed.
#[derive(Debug)]
pub enum SaveError {
    /// The file is missing, of another size, with another salt, another slot
    /// 0 body nonce or another slot 0 wrap, or the item to save is not in the body this window holds
    /// (a caller's stale id) (T20); the file is no longer open.
    Changed,
    /// The records do not fit (T21); nothing was written.
    Full,
    /// The read failed (T18).
    Read(io::Error),
    /// The write failed (T17); the `.tmp` is removed.
    Write(io::Error),
    /// Something other than a regular file is at the `.tmp` name, or it could not be replaced (T17 naming the `.tmp`, SL-E20).
    TmpInTheWay(io::Error),
    /// The file would hold a private key; nothing was written.
    HoldsKey,
}

/// The save file this window opened or created: its lock and its key.
pub struct OpenFile {
    svc: SaveServices,
    path: PathBuf,
    lock: Option<Box<dyn LockGuard>>,
    /// The hold: a shared lock on the save file itself (SL-E40).
    hold: Option<Box<dyn LockGuard>>,
    /// This file's entry in the process's list of open files.
    token: Option<u64>,
    k1: Option<SecretBytes>,
    salt: [u8; SALT_LEN],
    body_nonce: [u8; NONCE_LEN],
    /// Slot 0's wrap as this window last read or wrote it (SL-E41).
    wrap: [u8; WRAP_LEN],
    body: Body,
}

impl Drop for OpenFile {
    fn drop(&mut self) {
        self.close();
    }
}

/// The whole file name, its trailing dots and spaces dropped, with `suffix` appended: Windows
/// drops them, so `w.dat.` and `w.dat` are one file there and get one lock and one `.tmp` (SL-E23).
fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let whole = path.file_name().unwrap_or_default();
    let mut name = match whole.to_str().map(|n| n.trim_end_matches(['.', ' '])) {
        Some(n) if !n.is_empty() => n.into(),
        _ => whole.to_os_string(),
    };
    name.push(suffix);
    path.with_file_name(name)
}

/// Whether `path`'s `.lock` is there and held: the test of Open's T11, for a name that is the
/// open file's own (a free lock is taken and released at once; a lock file that is not there is
/// not created).
fn lock_name_held(ops: &dyn FileOps, path: &Path) -> bool {
    let Ok(file) = ops.resolve(path) else {
        return false;
    };
    let lock = lock_path(&file);
    matches!(ops.is_regular_file(&lock), Ok(true))
        && matches!(ops.lock(&lock), Err(LockError::Held))
}

/// The export check (SL-6 "Exports and the open file", SL-E23, SL-E39, SL-E40): `Some(text)` when
/// an export to `path` must be refused: T29 for a name of a save file this window has open, T50
/// for a file some other process holds, T49 when that cannot be told (fail closed).
pub fn export_refusal(ops: &dyn FileOps, path: &Path) -> Option<String> {
    let t49 = |e: &io::Error| {
        super::texts::fill(
            super::texts::T49,
            &[
                ("path", &path.display().to_string()),
                ("error", &e.to_string()),
            ],
        )
    };
    let t29 = || super::texts::T29.to_owned();
    // 1. The name's own `.lock`.
    if lock_name_held(ops, path) {
        return Some(t29());
    }
    // 2. The same file as one this process holds open, under any name.
    let open = open_paths();
    if !open.is_empty() {
        let target = match ops.file_id(path) {
            Ok(id) => id,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return None,
            Err(e) => return Some(t49(&e)),
        };
        for listed in &open {
            match ops.file_id(listed) {
                Ok(id) if id == target => return Some(t29()),
                Ok(_) => {}
                Err(e) if e.kind() == io::ErrorKind::NotFound => {}
                Err(e) => return Some(t49(&e)),
            }
        }
    }
    // 3. A file another process holds.
    match ops.is_held(path) {
        Ok(true) => Some(super::texts::T50.to_owned()),
        Ok(false) => None,
        Err(e) if e.kind() == io::ErrorKind::NotFound => None,
        Err(e) => Some(t49(&e)),
    }
}

/// A hold's failure as the `io::Error` T19 names: `Held` is an exclusive lock (an export's probe
/// at that instant, or another program), never a Refugium Wallet window.
fn held_io(e: LockError) -> io::Error {
    match e {
        LockError::Held => io::Error::from(io::ErrorKind::WouldBlock),
        LockError::Failed(e) => e,
    }
}

/// The lock file's path: the whole file name with `.lock` appended.
pub fn lock_path(path: &Path) -> PathBuf {
    with_suffix(path, ".lock")
}

/// The temporary file's path: the whole file name with `.tmp` appended.
pub fn tmp_path(path: &Path) -> PathBuf {
    with_suffix(path, ".tmp")
}

/// The folder a path is in (the current folder for a bare name).
fn folder(path: &Path) -> &Path {
    match path.parent() {
        Some(p) if !p.as_os_str().is_empty() => p,
        _ => Path::new("."),
    }
}

/// One wrap trial: open the wrap of `slot`, then count it for the test seam (the count proves the open ran).
fn wrap_trial(p: &[u8; 32], slot: u16, salt: &[u8; SALT_LEN], bytes: &[u8]) -> Option<SecretBytes> {
    let at = format::slot_offset(slot);
    let opened = format::open_block(
        p,
        &format::aad(slot, PART_WRAP, salt),
        &bytes[at..at + WRAP_LEN],
    );
    #[cfg(any(test, feature = "test-kdf"))]
    format::seam::note_wrap_trial(slot, opened.is_some());
    opened
}

pub(super) enum TmpError {
    Write(io::Error),
    InTheWay(io::Error),
}

/// Write `bytes` to the temporary file, created new: an entry already at its name is never written
/// through. With `remove_left_over` (Refugium's own settings file in the app-data folder) a regular
/// file there is removed and the create tried once more; any other entry, a regular file beside a save
/// file (the Open dialog and Create's and Send's exports can put a holder's file at that name), or a
/// failure of that removal or second create, is `InTheWay` (SL-2 "Writing", SL-E20). A failure after
/// this call's own create removes the file.
pub(super) fn write_tmp(
    svc: &SaveServices,
    tmp: &Path,
    bytes: &[u8],
    remove_left_over: bool,
) -> Result<(), TmpError> {
    let mut w = match svc.ops.create(tmp) {
        Ok(w) => w,
        Err(e) => match svc.ops.is_regular_file(tmp) {
            Ok(true) if remove_left_over => svc
                .ops
                .remove(tmp)
                .and_then(|()| svc.ops.create(tmp))
                .map_err(TmpError::InTheWay)?,
            Ok(_) => return Err(TmpError::InTheWay(e)),
            Err(_) => return Err(TmpError::Write(e)),
        },
    };
    let written = w.write_all(bytes).and_then(|()| w.flush());
    drop(w);
    if written.is_err() {
        let _ = svc.ops.remove(tmp);
    }
    written.map_err(TmpError::Write)
}

/// Backup exclusion of a save file (SL-18 item 8).
#[cfg(target_os = "macos")]
mod backup {
    use core_foundation_sys::base::{CFRelease, CFTypeRef, kCFAllocatorDefault};
    use core_foundation_sys::error::CFErrorRef;
    use core_foundation_sys::number::kCFBooleanTrue;
    use core_foundation_sys::url::{
        CFURLCreateFromFileSystemRepresentation, CFURLSetResourcePropertyForKey,
        kCFURLIsExcludedFromBackupKey,
    };
    use std::os::unix::ffi::OsStrExt;
    use std::path::Path;

    /// Set `kCFURLIsExcludedFromBackupKey` to true on `path`; any failure is ignored.
    pub(super) fn exclude(path: &Path) {
        let bytes = path.as_os_str().as_bytes();
        let Ok(len) = isize::try_from(bytes.len()) else {
            return;
        };
        // SAFETY: `bytes` lives for the call; a null URL is checked before use, every object
        // this function creates is released once, and `err` is released only when set.
        unsafe {
            let url = CFURLCreateFromFileSystemRepresentation(
                kCFAllocatorDefault,
                bytes.as_ptr(),
                len,
                0,
            );
            if url.is_null() {
                return;
            }
            let mut err: CFErrorRef = std::ptr::null_mut();
            let _ = CFURLSetResourcePropertyForKey(
                url,
                kCFURLIsExcludedFromBackupKey,
                kCFBooleanTrue as CFTypeRef,
                &mut err,
            );
            if !err.is_null() {
                CFRelease(err as CFTypeRef);
            }
            CFRelease(url as CFTypeRef);
        }
    }
}

/// Backup exclusion of a save file: Windows and Linux have no per-file mark (SL-18 item 8).
#[cfg(not(target_os = "macos"))]
mod backup {
    pub(super) fn exclude(_: &std::path::Path) {}
}

/// Rename the temporary file over `path`, removing it on failure, then flush
/// the folder (best effort, as the scan record does).
pub(super) fn finish_rename(ops: &dyn FileOps, tmp: &Path, path: &Path) -> io::Result<()> {
    if let Err(e) = ops.rename(tmp, path) {
        let _ = ops.remove(tmp);
        return Err(e);
    }
    let _ = ops.sync_dir(folder(path));
    Ok(())
}

fn take_lock(svc: &SaveServices, path: &Path) -> Result<Box<dyn LockGuard>, LockError> {
    svc.ops.lock(&lock_path(path))
}

impl OpenFile {
    /// Create the file at `path` (never over an existing file) holding one
    /// item of `kind` with `records`, under `password`. Takes the lock before
    /// the key derivation and keeps it across the last existence check and the
    /// rename.
    pub fn create(
        svc: &SaveServices,
        path: &Path,
        password: Password,
        kind: u8,
        records: Vec<Record>,
    ) -> Result<OpenFile, CreateError> {
        let lock = take_lock(svc, path).map_err(|e| match e {
            LockError::Held => CreateError::LockHeld,
            LockError::Failed(e) => CreateError::LockFailed(e),
        })?;
        match svc.ops.len(path) {
            Ok(_) => return Err(CreateError::Exists),
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(e) => return Err(CreateError::Write(e)),
        }
        let mut id = [0u8; 16];
        svc.random.fill(&mut id);
        let mut body = Body {
            items: vec![Item {
                id,
                kind,
                saved_at: svc.clock.now_secs(),
                records,
            }],
        };
        if super::clean::body_holds_private_key(&body) {
            return Err(CreateError::HoldsKey);
        }
        let plain = encode_without_chain(&mut body, true).ok_or(CreateError::Full)?;

        // The whole file from the CSPRNG; the salt is kept; slot 0 is sealed
        // over its part of it.
        let mut file = vec![0u8; FILE_SIZE];
        svc.random.fill(&mut file);
        let mut salt = [0u8; SALT_LEN];
        salt.copy_from_slice(&file[..SALT_LEN]);
        let derived = format::derive(&svc.kdf, &password, &salt)
            .map_err(|e| CreateError::Write(io::Error::other(e.0)))?;
        drop(password);
        let mut k1_bytes = vec![0u8; 32];
        svc.random.fill(&mut k1_bytes);
        let k1 = SecretBytes::new(k1_bytes);
        let (Some(p), Some(k1_key)) = (derived.p.as_key(), k1.as_key()) else {
            return Err(CreateError::Write(io::Error::other(
                refugium_words::saveload::KEY_LENGTH,
            )));
        };
        let wrap = format::seal(
            p,
            svc.random.as_ref(),
            &format::aad(0, PART_WRAP, &salt),
            format::wrap_plaintext(k1_key).as_slice(),
        );
        let body_block = format::seal(
            k1_key,
            svc.random.as_ref(),
            &format::aad(0, PART_BODY, &salt),
            plain.as_slice(),
        );
        drop(derived);
        drop(plain);
        file[SLOT0_OFFSET..SLOT0_OFFSET + WRAP_LEN].copy_from_slice(&wrap);
        file[BODY0_OFFSET..SLOT0_OFFSET + SLOT0_LEN].copy_from_slice(&body_block);
        let mut body_nonce = [0u8; NONCE_LEN];
        body_nonce.copy_from_slice(&body_block[..NONCE_LEN]);
        let mut wrap_kept = [0u8; WRAP_LEN];
        wrap_kept.copy_from_slice(&file[SLOT0_OFFSET..SLOT0_OFFSET + WRAP_LEN]);

        let tmp = tmp_path(path);
        write_tmp(svc, &tmp, &file, false).map_err(|e| match e {
            TmpError::Write(e) => CreateError::Write(e),
            TmpError::InTheWay(e) => CreateError::TmpInTheWay(e),
        })?;
        // The last check, under the lock, just before the rename: only a
        // NotFound goes on; an error is a refusal, never "no file".
        match svc.ops.len(path) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Ok(_) => {
                let _ = svc.ops.remove(&tmp);
                return Err(CreateError::Exists);
            }
            Err(e) => {
                let _ = svc.ops.remove(&tmp);
                return Err(CreateError::Write(e));
            }
        }
        let hold = match svc.ops.hold(&tmp) {
            Ok(h) => h,
            Err(e) => {
                let _ = svc.ops.remove(&tmp);
                return Err(CreateError::LockFailed(held_io(e)));
            }
        };
        finish_rename(&*svc.ops, &tmp, path).map_err(CreateError::Write)?;
        svc.ops.exclude_from_backup(path);
        Ok(OpenFile {
            svc: svc.clone(),
            path: path.to_path_buf(),
            lock: Some(lock),
            hold: Some(hold),
            token: Some(register(path)),
            k1: Some(k1),
            salt,
            body_nonce,
            wrap: wrap_kept,
            body,
        })
    }

    /// Open the file at `path` under `password`: the existence and lock checks
    /// first, the size check before any read, then the key derivation.
    pub fn open(
        svc: &SaveServices,
        path: &Path,
        password: Password,
    ) -> Result<OpenFile, OpenError> {
        let len = svc.ops.len(path).map_err(|e| {
            if e.kind() == io::ErrorKind::NotFound {
                OpenError::Missing
            } else {
                OpenError::Read(e)
            }
        })?;
        // One file, one lock: a path that is a symbolic link is followed once, here (SL-E20).
        let real = svc.ops.resolve(path).map_err(OpenError::Read)?;
        let path = real.as_path();
        let lock = take_lock(svc, path).map_err(|e| match e {
            LockError::Held => OpenError::LockHeld,
            LockError::Failed(e) => OpenError::LockFailed(e),
        })?;
        if len != FILE_SIZE as u64 {
            return Err(OpenError::Unreadable);
        }
        let hold = svc
            .ops
            .hold(path)
            .map_err(|e| OpenError::LockFailed(held_io(e)))?;
        let bytes = svc.ops.read(path).map_err(OpenError::Read)?;
        if bytes.len() != FILE_SIZE {
            return Err(OpenError::Unreadable);
        }
        let mut salt = [0u8; SALT_LEN];
        salt.copy_from_slice(&bytes[..SALT_LEN]);
        let derived = format::derive(&svc.kdf, &password, &salt)
            .map_err(|e| OpenError::Read(io::Error::other(e.0)))?;
        drop(password);
        let Some(p) = derived.p.as_key() else {
            return Err(OpenError::Unreadable);
        };
        // Both trials always run, so the work does not depend on the password, and a version that
        // builds tier 2 does the same work.
        let wrap0 = wrap_trial(p, 0, &salt, &bytes);
        let _tier2 = wrap_trial(p, format::TIER2_SLOT, &salt, &bytes);
        drop(derived);
        let k1 = wrap0
            .and_then(|w| w.as_slice().get(..32).map(|k| SecretBytes::new(k.to_vec())))
            .ok_or(OpenError::Unreadable)?;
        let k1_key = k1.as_key().ok_or(OpenError::Unreadable)?;
        let block = &bytes[BODY0_OFFSET..SLOT0_OFFSET + SLOT0_LEN];
        let plain = format::open_block(k1_key, &format::aad(0, PART_BODY, &salt), block)
            .ok_or(OpenError::Unreadable)?;
        let body = Body::parse(plain.as_slice()).map_err(|_| OpenError::Unreadable)?;
        let mut body_nonce = [0u8; NONCE_LEN];
        body_nonce.copy_from_slice(&block[..NONCE_LEN]);
        let mut wrap_kept = [0u8; WRAP_LEN];
        wrap_kept.copy_from_slice(&bytes[SLOT0_OFFSET..SLOT0_OFFSET + WRAP_LEN]);
        Ok(OpenFile {
            svc: svc.clone(),
            path: path.to_path_buf(),
            lock: Some(lock),
            hold: Some(hold),
            token: Some(register(path)),
            k1: Some(k1),
            salt,
            body_nonce,
            wrap: wrap_kept,
            body,
        })
    }

    /// This file, or `HoldsKey` (closed, never written) when it holds a private key.
    pub(super) fn refuse_private_key(self) -> Result<OpenFile, OpenError> {
        if super::clean::body_holds_private_key(&self.body) {
            return Err(OpenError::HoldsKey);
        }
        Ok(self)
    }

    /// The path this file was opened or created at.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// The clock this file was opened with.
    pub(super) fn clock(&self) -> &dyn Clock {
        self.svc.clock.as_ref()
    }

    /// The body as this window last read or wrote it.
    pub fn body(&self) -> &Body {
        &self.body
    }

    /// Whether the file is still the open file (not closed, not `Changed`).
    pub fn is_open(&self) -> bool {
        self.lock.is_some() && self.k1.is_some()
    }

    /// Save item `item`: its known records (those of a kind in
    /// [`KNOWN_KINDS`]) are replaced by `records`, in place and in order
    /// (extra new ones are appended to the item, missing ones dropped); every
    /// other record is kept byte for byte; its saved-at becomes the clock's.
    /// Only slot 0's body is rewritten. An `item` not in the body is
    /// `Changed`: nothing is written and the file is closed.
    pub fn save(&mut self, item: [u8; 16], records: &[Record]) -> Result<(), SaveError> {
        self.rewrite(item, None, records)
    }

    /// As [`OpenFile::save`], and the item becomes one of `kind` (a Create or
    /// Restore draft finished as a setup, SL-10 and SL-11).
    pub fn convert(
        &mut self,
        item: [u8; 16],
        kind: u8,
        records: &[Record],
    ) -> Result<(), SaveError> {
        self.rewrite(item, Some(kind), records)
    }

    /// The body change `save` and `convert` share.
    fn rewrite(
        &mut self,
        item: [u8; 16],
        kind: Option<u8>,
        records: &[Record],
    ) -> Result<(), SaveError> {
        self.commit(|body, svc| edit_rewrite(body, svc, item, kind, records))
    }

    /// Replace `item`'s record of `record`'s kind, one of [`OWN_KINDS`], by `record`, in its
    /// place, or append it when the item has none; every other record stays byte for byte. With
    /// `save`'s checks and write.
    pub fn set_kits(&mut self, item: [u8; 16], record: Record) -> Result<(), SaveError> {
        let spare = record.kind != super::format::KIND_CHAIN_READ;
        self.commit_with(spare, |body, svc| edit_kits(body, svc, item, record))
    }

    /// Replace `item`'s Restore plates and seat checks (kinds 0x0006 and 0x0007) by `records`,
    /// appended after the item's other records; every other record stays byte for byte and
    /// the kind is kept (FIX file workflow D7). With `save`'s checks and write.
    pub fn set_inputs(&mut self, item: [u8; 16], records: &[Record]) -> Result<(), SaveError> {
        self.commit(|body, svc| edit_inputs(body, svc, item, records))
    }

    /// The item `save` (or, with `kind`, `convert`) would leave, computed on a copy of the body
    /// and never written; `None` when `item` is not in the body.
    pub fn preview_save(
        &self,
        item: [u8; 16],
        kind: Option<u8>,
        records: &[Record],
    ) -> Option<Item> {
        let mut body = self.body.clone();
        edit_rewrite(&mut body, &self.svc, item, kind, records)?;
        body.items.into_iter().find(|i| i.id == item)
    }

    /// The item `set_inputs` would leave, computed on a copy of the body and never written.
    pub fn preview_inputs(&self, item: [u8; 16], records: &[Record]) -> Option<Item> {
        let mut body = self.body.clone();
        edit_inputs(&mut body, &self.svc, item, records)?;
        body.items.into_iter().find(|i| i.id == item)
    }

    /// Append a new item of `kind` holding `records` (its id from the
    /// CSPRNG, saved-at the clock's), with `save`'s checks and write.
    pub fn add_item(&mut self, kind: u8, records: &[Record]) -> Result<[u8; 16], SaveError> {
        self.commit(|body, svc| {
            let mut id = [0u8; 16];
            svc.random.fill(&mut id);
            body.items.push(Item {
                id,
                kind,
                saved_at: svc.clock.now_secs(),
                records: records.to_vec(),
            });
            Some(id)
        })
    }

    /// Remove the item at place `at` of the body and every record it holds, with `save`'s
    /// checks and write; a place with no item of id `item` is `Changed`.
    pub fn delete_item(&mut self, at: usize, item: [u8; 16]) -> Result<(), SaveError> {
        self.commit(|body, _| {
            body.items.get(at).filter(|i| i.id == item)?;
            body.items.remove(at);
            Some(())
        })
    }

    /// The checks and the write every body change shares: the file on disk is
    /// still the one this window read (else `Changed`), `edit` changes a copy
    /// of the body (`None`: the item it needs is not there, `Changed`), and
    /// the copy is sealed and written atomically.
    fn commit<R>(
        &mut self,
        edit: impl FnOnce(&mut Body, &SaveServices) -> Option<R>,
    ) -> Result<R, SaveError> {
        self.commit_with(true, edit)
    }

    /// As [`OpenFile::commit`]; `spare`: in a body that is too large, what was read from the chain
    /// makes room.
    fn commit_with<R>(
        &mut self,
        spare: bool,
        edit: impl FnOnce(&mut Body, &SaveServices) -> Option<R>,
    ) -> Result<R, SaveError> {
        if !self.is_open() {
            return Err(SaveError::Changed);
        }
        let mut bytes = match self.svc.ops.read(&self.path) {
            Ok(b) => b,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Err(self.changed()),
            Err(e) => return Err(SaveError::Read(e)),
        };
        let same = bytes.len() == FILE_SIZE
            && bytes[..SALT_LEN] == self.salt
            && bytes[BODY0_OFFSET..BODY0_OFFSET + NONCE_LEN] == self.body_nonce
            && bytes[SLOT0_OFFSET..SLOT0_OFFSET + WRAP_LEN] == self.wrap;
        if !same {
            return Err(self.changed());
        }
        let mut body = self.body.clone();
        let Some(made) = edit(&mut body, &self.svc) else {
            return Err(self.changed());
        };
        if super::clean::body_holds_private_key(&body) {
            return Err(SaveError::HoldsKey);
        }
        let plain = encode_without_chain(&mut body, spare).ok_or(SaveError::Full)?;
        let Some(k1) = self.k1.as_ref().and_then(SecretBytes::as_key) else {
            return Err(SaveError::Changed);
        };
        let block = format::seal(
            k1,
            self.svc.random.as_ref(),
            &format::aad(0, PART_BODY, &self.salt),
            plain.as_slice(),
        );
        drop(plain);
        bytes[BODY0_OFFSET..SLOT0_OFFSET + SLOT0_LEN].copy_from_slice(&block);
        let tmp = tmp_path(&self.path);
        write_tmp(&self.svc, &tmp, &bytes, false).map_err(|e| match e {
            TmpError::Write(e) => SaveError::Write(e),
            TmpError::InTheWay(e) => SaveError::TmpInTheWay(e),
        })?;
        let hold = match self.svc.ops.hold(&tmp) {
            Ok(h) => h,
            Err(e) => {
                let _ = self.svc.ops.remove(&tmp);
                return Err(SaveError::Write(held_io(e)));
            }
        };
        // The old file's hold goes before the rename (a Windows file system may not replace a
        // file another handle holds open); the new file is held already.
        self.hold = None;
        if let Err(e) = finish_rename(&*self.svc.ops, &tmp, &self.path) {
            self.hold = self.svc.ops.hold(&self.path).ok();
            return Err(SaveError::Write(e));
        }
        self.svc.ops.exclude_from_backup(&self.path);
        self.hold = Some(hold);
        self.body = body;
        self.body_nonce.copy_from_slice(&block[..NONCE_LEN]);
        Ok(made)
    }

    /// The file changed under this window: it is no longer open.
    fn changed(&mut self) -> SaveError {
        self.close();
        SaveError::Changed
    }

    /// Release the lock and zeroize K1. The file is no longer open.
    pub fn close(&mut self) {
        self.k1 = None;
        self.hold = None;
        self.lock = None;
        if let Some(token) = self.token.take() {
            unregister(token);
        }
        // The decrypted body goes now, not when this value drops (its records zeroize on drop).
        self.body = Body::default();
    }

    /// The secret buffers this file holds, for a test seam: not for use.
    #[doc(hidden)]
    pub fn k1_is_held(&self) -> bool {
        self.k1.is_some()
    }
}

/// The body change `save` and `convert` make, shared with their previews.
fn edit_rewrite(
    body: &mut Body,
    svc: &SaveServices,
    item: [u8; 16],
    kind: Option<u8>,
    records: &[Record],
) -> Option<()> {
    let target = body.items.iter_mut().find(|i| i.id == item)?;
    target.saved_at = svc.clock.now_secs();
    if let Some(kind) = kind {
        target.kind = kind;
    }
    let mut fresh = records.iter();
    let mut merged: Vec<Record> = Vec::new();
    // A record with its own save stays unless the new records hold one of its kind.
    let stays =
        |kind: u16| OWN_KINDS.contains(&kind) && !records.iter().any(|new| new.kind == kind);
    for old in &target.records {
        if KNOWN_KINDS.contains(&old.kind) && !stays(old.kind) {
            merged.extend(fresh.next().cloned());
        } else {
            merged.push(old.clone());
        }
    }
    merged.extend(fresh.cloned());
    target.records = merged;
    Some(())
}

/// The body change `set_kits` makes.
fn edit_kits(body: &mut Body, svc: &SaveServices, item: [u8; 16], record: Record) -> Option<()> {
    let target = body.items.iter_mut().find(|i| i.id == item)?;
    // The others are no work of the holder's: "Last saved" does not count them.
    if record.kind == super::format::KIND_KITS {
        target.saved_at = svc.clock.now_secs();
    }
    match (target.records.iter_mut()).find(|r| r.kind == record.kind) {
        Some(old) => *old = record,
        None => target.records.push(record),
    }
    Some(())
}

/// The body change `set_inputs` makes, shared with its preview.
fn edit_inputs(
    body: &mut Body,
    svc: &SaveServices,
    item: [u8; 16],
    records: &[Record],
) -> Option<()> {
    let target = body.items.iter_mut().find(|i| i.id == item)?;
    target.saved_at = svc.clock.now_secs();
    // The plates and seat checks always go; so does a kind the new records hold again (a
    // finished setup's step record, C9-20 item 6).
    // The wallet-state record (0x0012) keeps its place in the item (rw#327 C1): the item's other
    // records stay in their order.
    let mut fresh: Vec<Record> = records.to_vec();
    if let Some(p) = fresh
        .iter()
        .position(|n| n.kind == super::format::KIND_WALLET_STATE)
        && let Some(old) = target
            .records
            .iter_mut()
            .find(|r| r.kind == super::format::KIND_WALLET_STATE)
    {
        *old = fresh.remove(p);
    }
    target.records.retain(|r| {
        r.kind != super::format::KIND_PLATE
            && r.kind != super::format::KIND_SEAT_CHECK
            && (r.kind == super::format::KIND_WALLET_STATE
                || !fresh.iter().any(|n| n.kind == r.kind))
    });
    target.records.extend(fresh);
    Some(())
}

/// The record kinds this build owns (the Create draft, the name, Restore's
/// card, digest, plates, seat checks and step, and a finished setup's kit
/// notes, Mint replay and step record): a save replaces these within the
/// open item and keeps every other kind.
pub const KNOWN_KINDS: &[u16] = &[
    super::format::KIND_CREATE_DRAFT,
    super::format::KIND_NAME,
    super::format::KIND_CARD_TEXT,
    super::format::KIND_CARD_DIGEST,
    super::format::KIND_PLATE,
    super::format::KIND_SEAT_CHECK,
    super::format::KIND_STEP,
    super::format::KIND_KIT_NOTES,
    super::format::KIND_NETWORK,
    super::format::KIND_MINT_REPLAY,
    super::format::KIND_MINT_REPLAY_SET_END,
    super::format::KIND_STEP_RECORD,
    super::format::KIND_WALK_RECORD,
    super::format::KIND_WALK_INPUT,
    super::format::KIND_BACKUP_STATUS,
    super::format::KIND_WALLET_STATE,
    super::format::KIND_KITS,
    super::format::KIND_CHAIN_READ,
    super::format::KIND_GRID_SETTINGS,
];

/// The kinds of [`KNOWN_KINDS`] that are written by their own save ([`OpenFile::set_kits`]): no
/// other save carries them.
pub const OWN_KINDS: &[u16] = &[
    super::format::KIND_KITS,
    super::format::KIND_CHAIN_READ,
    super::format::KIND_GRID_SETTINGS,
];

/// `body` in its stored form. When it is too large and `spare` is true, what was read from the
/// chain goes first: the next opening can read it again. `None`: still too large.
fn encode_without_chain(body: &mut Body, spare: bool) -> Option<SecretBytes> {
    let first = body.encode();
    if let Ok(bytes) = first {
        return Some(SecretBytes::new(bytes));
    }
    if !spare {
        return None;
    }
    for item in &mut body.items {
        (item.records).retain(|r| r.kind != super::format::KIND_CHAIN_READ);
    }
    body.encode().ok().map(SecretBytes::new)
}

/// A device registration file: the wallet it is for, and what it holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Registration {
    /// The wallet's name, as somebody typed it.
    pub name: String,
    /// What tells this wallet from another of its name: the first digits of its set id.
    pub set: String,
    /// The file: `mr`'s policy in the Coldcard form.
    pub bytes: Vec<u8>,
}

/// Where a registration file was written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Registered {
    /// The file.
    pub path: PathBuf,
    /// Its first choice of a name, while something that is not this wallet's has it.
    pub taken: Option<String>,
}

impl Registered {
    /// The line that says so.
    pub fn line(&self) -> String {
        match &self.taken {
            None => refugium_words::restore::registration_saved(self.path.display()),
            Some(name) => {
                refugium_words::restore::registration_saved_beside(self.path.display(), name)
            }
        }
    }
}

/// The most bytes of a wallet's name in a file name: every file system takes 255 for the whole.
const NAME_BYTES: usize = 120;

/// `name` as one plain file name: no folder, no drive, nothing a file system of any computer
/// refuses, and never empty.
pub(crate) fn plain_file_name(name: &str) -> String {
    let mut plain = String::new();
    for c in name
        .trim_start_matches(|c: char| c == '.' || c.is_whitespace())
        .chars()
    {
        let c = if c.is_control()
            || matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|')
        {
            '-'
        } else {
            c
        };
        if plain.len() + c.len_utf8() > NAME_BYTES {
            break;
        }
        plain.push(c);
    }
    let plain = plain.trim_end_matches(|c: char| c == '.' || c.is_whitespace());
    // Windows keeps these for devices, whatever follows a dot.
    let first = plain.split('.').next().unwrap_or_default().trim_end();
    let port = |p: &str| {
        first.len() == 4
            && first.get(..3).is_some_and(|f| f.eq_ignore_ascii_case(p))
            && first.ends_with(|c: char| c.is_ascii_digit())
    };
    let device = ["con", "prn", "aux", "nul"]
        .iter()
        .any(|d| first.eq_ignore_ascii_case(d))
        || port("com")
        || port("lpt");
    if plain.is_empty() || device {
        // not words: the beginning of a file name.
        return format!("wallet-{plain}").trim_end_matches('-').to_owned();
    }
    plain.to_owned()
}

/// The keys of a registration file, in one order; `None` for any other file.
fn registered_keys(file: &[u8]) -> Option<Vec<String>> {
    let v: serde_json::Value = serde_json::from_slice(file).ok()?;
    v.get("desc_template")?.as_str()?;
    let mut keys = v
        .get("keys_info")?
        .as_array()?
        .iter()
        .map(|k| k.as_str().map(str::to_owned))
        .collect::<Option<Vec<_>>>()?;
    keys.sort();
    (!keys.is_empty()).then_some(keys)
}

/// Write a device registration file in `dir`, whole and private, under the wallet's name as one
/// plain file name ([`plain_file_name`]). The wallet's own file is replaced: a second device takes
/// the same file, and later dates, with the same keys, need a new one. Anything else of that name
/// stays, the file of another wallet and a link among them; this one then goes beside it under a
/// name with the set id's first digits.
pub fn write_registration(dir: &Path, file: &Registration) -> io::Result<Registered> {
    let ours = registered_keys(&file.bytes).ok_or(io::ErrorKind::InvalidInput)?;
    let name = plain_file_name(&file.name);
    let set = plain_file_name(&file.set);
    let first = format!("{name}.json");
    let names: Vec<String> = [first.clone(), format!("{name}-{set}.json")]
        .into_iter()
        .chain((2..100).map(|n| format!("{name}-{set}-{n}.json")))
        .collect();
    let is_file = |path: &Path| fs::symlink_metadata(path).is_ok_and(|m| m.is_file());
    let old = names.iter().find(|n| {
        let path = dir.join(n);
        is_file(&path) && fs::read(&path).is_ok_and(|f| registered_keys(&f).as_ref() == Some(&ours))
    });
    let free = || {
        names.iter().find(|n| {
            fs::symlink_metadata(dir.join(n)).is_err_and(|e| e.kind() == io::ErrorKind::NotFound)
        })
    };
    let to = old.or_else(free).ok_or(io::ErrorKind::AlreadyExists)?;
    let path = dir.join(to);
    // Whatever a name holds, the file stands in `dir` itself.
    if path.parent() != Some(dir) || path.file_name() != Some(std::ffi::OsStr::new(to)) {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    let mut temp = tempfile::NamedTempFile::new_in(dir)?;
    temp.write_all(&file.bytes)?;
    sync_export(temp.as_file())?;
    if old.is_some() {
        temp.persist(&path).map_err(|e| e.error)?;
    } else {
        temp.persist_noclobber(&path).map_err(|e| e.error)?;
    }
    Ok(Registered {
        path,
        taken: (*to != first && fs::symlink_metadata(dir.join(&first)).is_ok()).then_some(first),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    thread_local! {
        /// Test seam (rw#254 s2 I1): the order of `sync_export` and `StdOps::rename` calls on this thread.
        pub(super) static EVENTS: std::cell::RefCell<Vec<&'static str>> =
            const { std::cell::RefCell::new(Vec::new()) };
    }

    #[cfg(unix)]
    fn mode_of(p: &Path) -> u32 {
        use std::os::unix::fs::PermissionsExt;
        fs::metadata(p).unwrap().permissions().mode() & 0o777
    }

    #[cfg(unix)]
    #[test]
    fn write_private_creates_0600_and_tightens_an_existing_file() {
        use std::os::unix::fs::PermissionsExt;
        let dir = std::env::temp_dir().join(format!("wp-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let new = dir.join("new.txt");
        write_private(&new, b"abc").unwrap();
        assert_eq!(fs::read(&new).unwrap(), b"abc");
        assert_eq!(mode_of(&new), 0o600, "a new export is 0600");
        let old = dir.join("old.txt");
        fs::write(&old, b"older than the new bytes").unwrap();
        fs::set_permissions(&old, fs::Permissions::from_mode(0o644)).unwrap();
        write_private(&old, b"xy").unwrap();
        assert_eq!(fs::read(&old).unwrap(), b"xy", "replaced whole");
        assert_eq!(mode_of(&old), 0o600, "an existing file is tightened");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn rwa1_export_temp_is_synced_before_the_replace() {
        let dir = std::env::temp_dir().join(format!("wps-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        EVENTS.with(|e| e.borrow_mut().clear());
        write_private(&dir.join("x.txt"), b"abc").unwrap();
        let seen = EVENTS.with(|e| e.borrow().clone());
        assert_eq!(seen, ["sync", "rename"], "sync the temp file, then replace");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn rwa1_enotsup_from_the_full_sync_falls_back_to_fsync_on_apple_only() {
        let enotsup = || Err(io::Error::from_raw_os_error(45));
        assert!(full_sync_or_plain(true, enotsup(), || Ok(())).is_ok());
        assert_eq!(
            full_sync_or_plain(true, enotsup(), || Err(io::Error::from_raw_os_error(5)))
                .map_err(|e| e.raw_os_error()),
            Err(Some(5)),
            "the plain fsync's result stands"
        );
        assert_eq!(
            full_sync_or_plain(false, enotsup(), || Ok(())).map_err(|e| e.raw_os_error()),
            Err(Some(45)),
            "off Apple there is no fallback"
        );
        assert_eq!(
            full_sync_or_plain(true, Err(io::Error::from_raw_os_error(5)), || Ok(()))
                .map_err(|e| e.raw_os_error()),
            Err(Some(5)),
            "only ENOTSUP falls back"
        );
    }

    // SL-2 "Atomic writes": the folder flushed after the rename is the path's
    // folder, or the current folder for a bare name.
    #[test]
    fn slp1_folder_of_a_path() {
        assert_eq!(folder(Path::new("work.dat")), Path::new("."));
        assert_eq!(folder(Path::new("a/work.dat")), Path::new("a"));
        assert_eq!(folder(Path::new("/a/b/work.dat")), Path::new("/a/b"));
        assert_eq!(folder(Path::new("/work.dat")), Path::new("/"));
    }
}
