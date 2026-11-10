//! The Sitting directory (S4-12 **Where** and **Removal**): the places, the
//! flock, the dev/inode check, the running-core count and the removal on exit.
#![deny(clippy::unwrap_used, clippy::expect_used)]

use std::ffi::OsStr;
use std::fs::File;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};

use crate::worker;

/// The running-core count (r1-m3): raised on the UI thread before a core is
/// spawned, lowered by a guard that lives as long as the core's work.
#[derive(Clone, Default)]
pub struct CoreCount {
    count: Arc<(Mutex<usize>, Condvar)>,
}

/// Lowers the count (and wakes the waiters) when dropped, a panic included.
struct CoreGuard(CoreCount);

impl Drop for CoreGuard {
    fn drop(&mut self) {
        let (lock, cv) = &*self.0.count;
        *lock_count(lock) -= 1;
        cv.notify_all();
    }
}

fn lock_count(lock: &Mutex<usize>) -> MutexGuard<'_, usize> {
    lock.lock().unwrap_or_else(PoisonError::into_inner)
}

impl CoreCount {
    /// A count of 0.
    pub fn new() -> CoreCount {
        CoreCount::default()
    }

    /// Raise the count, run `work` on a worker thread and `done(result)` on the
    /// UI thread (as `worker::spawn_blocking`); the count is lowered when
    /// `work` has returned, panicked, or never started.
    pub fn spawn<T, W, D>(&self, work: W, done: D) -> Result<(), worker::WorkerError>
    where
        T: Send + 'static,
        W: FnOnce() -> T + Send + 'static,
        D: FnOnce(T) + Send + 'static,
    {
        *lock_count(&self.count.0) += 1;
        let guard = CoreGuard(self.clone());
        worker::spawn_blocking(
            move || {
                let _guard = guard;
                work()
            },
            done,
        )
    }

    /// Wait until no core is running (no timeout: a core ends with the file
    /// call it is in).
    pub fn wait_idle(&self) {
        let (lock, cv) = &*self.count;
        let mut n = lock_count(lock);
        while *n > 0 {
            n = cv.wait(n).unwrap_or_else(PoisonError::into_inner);
        }
    }
}

/// Wait for every running core to return, then remove the directory.
pub fn remove_when_idle(cores: &CoreCount, path: &Path) -> io::Result<()> {
    cores.wait_idle();
    std::fs::remove_dir_all(path)
}

/// The sitting directory the start chose, locked until this value drops.
pub struct Sitting {
    path: PathBuf,
    _lock: File,
    cores: CoreCount,
}

impl Sitting {
    /// The directory.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// The running-core count of this sitting.
    pub fn cores(&self) -> &CoreCount {
        &self.cores
    }
}

/// Why no sitting directory could be chosen.
#[derive(Debug)]
pub enum StartError {
    /// Another running Sitting app holds this place's lock (S4-T32).
    InUse(PathBuf),
    /// Every place failed, with its reason (S4-T31 once per place).
    AllFailed(Vec<(PathBuf, io::Error)>),
}

impl StartError {
    /// The lines the window shows: S4-T32 once, or S4-T31 once per place.
    pub fn lines(&self) -> Vec<String> {
        match self {
            StartError::InUse(p) => vec![format!(
                "another Sitting app is using {}: close it first",
                p.display()
            )],
            StartError::AllFailed(v) => v
                .iter()
                .map(|(p, e)| format!("could not make {}: {e}", p.display()))
                .collect(),
        }
    }
}

/// The places in order: `/run/refugium-sitting`, then
/// `<xdg_runtime_dir>/refugium-sitting` when that is an absolute path.
pub fn default_places(xdg_runtime_dir: Option<&OsStr>) -> Vec<PathBuf> {
    let mut v = vec![PathBuf::from("/run/refugium-sitting")];
    if let Some(x) = xdg_runtime_dir {
        let x = Path::new(x);
        if x.is_absolute() {
            v.push(x.join("refugium-sitting"));
        }
    }
    v
}

/// `start_with` with no hook.
pub fn start(places: &[PathBuf]) -> Result<Sitting, StartError> {
    start_with(places, &mut |_| {})
}

/// How one place ended.
enum Place {
    Made(File),
    InUse,
    Failed(io::Error),
}

fn no_os_error() -> io::Error {
    io::Error::from(io::ErrorKind::AlreadyExists)
}

/// Choose and make the sitting directory; `hook(place)` runs after each lock
/// is taken, before the dev/inode check (the tests' seam).
pub fn start_with(places: &[PathBuf], hook: &mut dyn FnMut(&Path)) -> Result<Sitting, StartError> {
    let mut failed = Vec::new();
    for place in places {
        match try_place(place, hook) {
            Place::Made(lock) => {
                return Ok(Sitting {
                    path: place.clone(),
                    _lock: lock,
                    cores: CoreCount::new(),
                });
            }
            Place::InUse => return Err(StartError::InUse(place.clone())),
            Place::Failed(e) => failed.push((place.clone(), e)),
        }
    }
    Err(StartError::AllFailed(failed))
}

/// Whether `path` is still the directory `lock` was taken on.
fn same_dir(path: &Path, lock: &File) -> io::Result<bool> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let a = lock.metadata()?;
        let b = std::fs::symlink_metadata(path)?;
        Ok(a.dev() == b.dev() && a.ino() == b.ino())
    }
    #[cfg(not(unix))]
    {
        let _ = (path, lock);
        Ok(true)
    }
}

/// Lock the open directory: `Ok(true)` taken, `Ok(false)` held elsewhere.
fn lock_dir(f: &File) -> io::Result<bool> {
    match f.try_lock() {
        Ok(()) => Ok(true),
        Err(std::fs::TryLockError::WouldBlock) => Ok(false),
        Err(std::fs::TryLockError::Error(e)) => Err(e),
    }
}

/// Open and lock `place`, check it is the directory the path names.
fn open_locked(place: &Path, hook: &mut dyn FnMut(&Path)) -> Result<File, Place> {
    let f = File::open(place).map_err(Place::Failed)?;
    match lock_dir(&f) {
        Ok(true) => {}
        Ok(false) => return Err(Place::InUse),
        Err(e) => return Err(Place::Failed(e)),
    }
    hook(place);
    match same_dir(place, &f) {
        Ok(true) => Ok(f),
        Ok(false) => Err(Place::Failed(no_os_error())),
        Err(e) => Err(Place::Failed(e)),
    }
}

fn private_dir(path: &Path) -> io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
        std::fs::DirBuilder::new().mode(0o700).create(path)?;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o700))
    }
    #[cfg(not(unix))]
    {
        std::fs::create_dir(path)
    }
}

fn try_place(place: &Path, hook: &mut dyn FnMut(&Path)) -> Place {
    match std::fs::symlink_metadata(place) {
        Ok(md) => {
            // Something is there: only a real directory can be a leftover.
            if !md.file_type().is_dir() {
                return Place::Failed(no_os_error());
            }
            let old = match open_locked(place, hook) {
                Ok(f) => f,
                Err(p) => return p,
            };
            if let Err(e) = std::fs::remove_dir_all(place) {
                return Place::Failed(e);
            }
            drop(old);
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(e) => return Place::Failed(e),
    }
    if let Err(e) = private_dir(place) {
        return Place::Failed(e);
    }
    let lock = match open_locked(place, hook) {
        Ok(f) => f,
        // We made it a moment ago: another holder now is a failure, not a use.
        Err(Place::InUse) => return Place::Failed(no_os_error()),
        Err(p) => return p,
    };
    for sub in ["in", "out"] {
        if let Err(e) = private_dir(&place.join(sub)) {
            return Place::Failed(e);
        }
    }
    Place::Made(lock)
}
