//! The Sitting directory (S4-12 **Where** and **Removal**): the places, the
//! flock, the dev/inode check, the running-core count and the removal on exit.
#![deny(clippy::unwrap_used, clippy::expect_used)]

use std::ffi::OsStr;
use std::fs::File;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex};

use crate::worker;

/// The running-core count (r1-m3): raised on the UI thread before a core is
/// spawned, lowered by a guard that lives as long as the core's work.
#[derive(Clone, Default)]
pub struct CoreCount {
    count: Arc<(Mutex<usize>, Condvar)>,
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
        unimplemented!("w14s4 B3")
    }

    /// Wait until no core is running (no timeout: a core ends with the file
    /// call it is in).
    pub fn wait_idle(&self) {
        unimplemented!("w14s4 B3")
    }
}

/// Wait for every running core to return, then remove the directory.
pub fn remove_when_idle(cores: &CoreCount, path: &Path) -> std::io::Result<()> {
    unimplemented!("w14s4 B3")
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
    AllFailed(Vec<(PathBuf, std::io::Error)>),
}

impl StartError {
    /// The lines the window shows: S4-T32 once, or S4-T31 once per place.
    pub fn lines(&self) -> Vec<String> {
        unimplemented!("w14s4 B3")
    }
}

/// The places in order: `/run/refugium-sitting`, then
/// `<xdg_runtime_dir>/refugium-sitting` when that is an absolute path.
pub fn default_places(xdg_runtime_dir: Option<&OsStr>) -> Vec<PathBuf> {
    unimplemented!("w14s4 B3")
}

/// `start_with` with no hook.
pub fn start(places: &[PathBuf]) -> Result<Sitting, StartError> {
    start_with(places, &mut |_| {})
}

/// Choose and make the sitting directory; `hook(place)` runs after each lock
/// is taken, before the dev/inode check (the tests' seam).
pub fn start_with(places: &[PathBuf], hook: &mut dyn FnMut(&Path)) -> Result<Sitting, StartError> {
    unimplemented!("w14s4 B3")
}
