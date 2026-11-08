//! Create, open and save a v0 file (SPEC_gui_save_load_v0 SL-2, SL-7): the
//! size check, the lock, the atomic write, and the [`FileOps`] seam through
//! which a test injects a failure at create, write, flush, rename or lock.

use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use super::format::{Body, KdfParams, Password, Record};
use crate::restore::scan_record::ConfigEnv;

/// The clock: Unix seconds.
pub trait Clock: Send + Sync {
    /// Now, in Unix seconds.
    fn now_secs(&self) -> u64;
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
    /// Create (or truncate) the file at `path` for writing.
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
}

/// The real file system.
pub struct StdOps;

impl FileOps for StdOps {
    fn len(&self, _path: &Path) -> io::Result<u64> {
        unimplemented!()
    }
    fn read(&self, _path: &Path) -> io::Result<Vec<u8>> {
        unimplemented!()
    }
    fn create(&self, _path: &Path) -> io::Result<Box<dyn WriteFile>> {
        unimplemented!()
    }
    fn rename(&self, _from: &Path, _to: &Path) -> io::Result<()> {
        unimplemented!()
    }
    fn sync_dir(&self, _dir: &Path) -> io::Result<()> {
        unimplemented!()
    }
    fn remove(&self, _path: &Path) -> io::Result<()> {
        unimplemented!()
    }
    fn lock(&self, _path: &Path) -> Result<Box<dyn LockGuard>, LockError> {
        unimplemented!()
    }
}

/// The system clock.
pub struct SystemClock;

impl Clock for SystemClock {
    fn now_secs(&self) -> u64 {
        unimplemented!()
    }
}

/// The OS CSPRNG.
pub struct OsRandom;

impl Random for OsRandom {
    fn fill(&self, _buf: &mut [u8]) {
        unimplemented!()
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
        unimplemented!()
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
    /// The write failed (T17); the `.tmp` is removed.
    Write(io::Error),
}

/// `save` failed.
#[derive(Debug)]
pub enum SaveError {
    /// The file is missing, of another size, with another salt or another slot
    /// 0 body nonce (T20); the file is no longer open.
    Changed,
    /// The records do not fit (T21); nothing was written.
    Full,
    /// The read failed (T18).
    Read(io::Error),
    /// The write failed (T17); the `.tmp` is removed.
    Write(io::Error),
}

/// The save file this window opened or created: its lock and its key.
pub struct OpenFile {
    _private: (),
}

impl Drop for OpenFile {
    fn drop(&mut self) {}
}

/// The lock file's path: the whole file name with `.lock` appended.
pub fn lock_path(_path: &Path) -> PathBuf {
    unimplemented!()
}

/// The temporary file's path: the whole file name with `.tmp` appended.
pub fn tmp_path(_path: &Path) -> PathBuf {
    unimplemented!()
}

impl OpenFile {
    /// Create the file at `path` (never over an existing file) holding one
    /// item of `kind` with `records`, under `password`. Takes the lock before
    /// the key derivation and keeps it across the last existence check and the
    /// rename.
    pub fn create(
        _svc: &SaveServices,
        _path: &Path,
        _password: Password,
        _kind: u8,
        _records: Vec<Record>,
    ) -> Result<OpenFile, CreateError> {
        unimplemented!()
    }

    /// Open the file at `path` under `password`: the existence and lock checks
    /// first, the size check before any read, then the key derivation.
    pub fn open(
        _svc: &SaveServices,
        _path: &Path,
        _password: Password,
    ) -> Result<OpenFile, OpenError> {
        unimplemented!()
    }

    /// The path this file was opened or created at.
    pub fn path(&self) -> &Path {
        unimplemented!()
    }

    /// The body as this window last read or wrote it.
    pub fn body(&self) -> &Body {
        unimplemented!()
    }

    /// Whether the file is still the open file (not closed, not `Changed`).
    pub fn is_open(&self) -> bool {
        unimplemented!()
    }

    /// Save item `item`: its known records (those of a kind in
    /// [`KNOWN_KINDS`]) are replaced by `records`, in place and in order
    /// (extra new ones are appended to the item, missing ones dropped); every
    /// other record is kept byte for byte; its saved-at becomes the clock's.
    /// Only slot 0's body is rewritten.
    pub fn save(&mut self, _item: [u8; 16], _records: &[Record]) -> Result<(), SaveError> {
        unimplemented!()
    }

    /// Release the lock and zeroize K1. The file is no longer open.
    pub fn close(&mut self) {
        unimplemented!()
    }

    /// The secret buffers this file holds, for a test seam: not for use.
    #[doc(hidden)]
    pub fn k1_is_held(&self) -> bool {
        unimplemented!()
    }
}

/// The record kinds this build owns (SL-2's phase 1 kinds): a save replaces
/// these within the open item and keeps every other kind.
pub const KNOWN_KINDS: &[u16] = &[super::format::KIND_CREATE_DRAFT];
