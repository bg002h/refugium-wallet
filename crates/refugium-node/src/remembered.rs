//! Remembered cookie files (UI §4.2.1 "Remembered cookie files", D24-E17;
//! D24-E32 (3) for the file's lines): the file `cookie-paths` in Refugium's
//! config folder holds every cookie-file path a Connect used when it gave
//! Synced, most recent first. It holds no secret.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};

/// The file's name, in Refugium's config folder (the scan record's folder).
pub const FILE_NAME: &str = "cookie-paths";
/// The file written beside it, then renamed over it.
pub const TMP_NAME: &str = "cookie-paths.tmp";
/// The file's first line.
pub const FIRST_LINE: &str = "refugium cookie paths 1";

/// The paths a file holds. Bytes that are not UTF-8, or a first line other
/// than [`FIRST_LINE`], hold no path. Lines are read as `str::lines` splits
/// them (a line ends at `\n`, a `\r` just before it dropped; the last line
/// counts with or without `\n`); after the first, a line is skipped when it
/// is empty, holds a `\r`, or equals an earlier line (D24-E32 (3)).
pub fn parse(bytes: &[u8]) -> Vec<PathBuf> {
    let Ok(text) = std::str::from_utf8(bytes) else {
        return Vec::new();
    };
    let mut lines = text.lines();
    if lines.next() != Some(FIRST_LINE) {
        return Vec::new();
    }
    let mut out: Vec<PathBuf> = Vec::new();
    for line in lines {
        if line.is_empty() || line.contains('\r') {
            continue;
        }
        let p = PathBuf::from(line);
        if !out.contains(&p) {
            out.push(p);
        }
    }
    out
}

/// The file's text: [`FIRST_LINE`] and each path, each followed by `\n`.
/// Every path must be [`rememberable`].
pub fn render(paths: &[PathBuf]) -> String {
    let mut out = format!("{FIRST_LINE}\n");
    for p in paths {
        out.push_str(&p.to_string_lossy());
        out.push('\n');
    }
    out
}

/// Whether a path can be remembered: valid UTF-8, holding neither `\n` nor
/// `\r` (a line break in a path, D24-E32 (3)).
pub fn rememberable(path: &Path) -> bool {
    path.to_str()
        .is_some_and(|s| !s.contains('\n') && !s.contains('\r'))
}

/// Move `path` to the top of `list`, added if absent. False, the list
/// unchanged, when the path is not [`rememberable`].
pub fn remember(list: &mut Vec<PathBuf>, path: &Path) -> bool {
    if !rememberable(path) {
        return false;
    }
    list.retain(|p| p != path);
    list.insert(0, path.to_path_buf());
    true
}

/// Remove `path` from `list`; whether it was there.
pub fn forget(list: &mut Vec<PathBuf>, path: &Path) -> bool {
    let before = list.len();
    list.retain(|p| p != path);
    list.len() != before
}

/// Where the list is kept between sessions.
pub trait PathStore: Send {
    /// The remembered paths (none when the file cannot be read).
    fn load(&self) -> Vec<PathBuf>;
    /// Write the list.
    fn save(&self, paths: &[PathBuf]) -> std::io::Result<()>;
}

/// The file `cookie-paths` in a folder.
#[derive(Clone, Debug)]
pub struct FileStore {
    dir: PathBuf,
}

impl FileStore {
    /// The store in `dir` (Refugium's config folder).
    pub fn new(dir: PathBuf) -> Self {
        FileStore { dir }
    }
}

impl PathStore for FileStore {
    /// Reads `dir/cookie-paths`; any error gives no path.
    fn load(&self) -> Vec<PathBuf> {
        std::fs::read(self.dir.join(FILE_NAME))
            .map(|b| parse(&b))
            .unwrap_or_default()
    }

    /// Creates the folder when it is missing, writes `cookie-paths.tmp`
    /// beside the file, then renames it over `cookie-paths`. No lock.
    fn save(&self, paths: &[PathBuf]) -> std::io::Result<()> {
        std::fs::create_dir_all(&self.dir)?;
        let tmp = self.dir.join(TMP_NAME);
        std::fs::write(&tmp, render(paths))?;
        std::fs::rename(&tmp, self.dir.join(FILE_NAME))
    }
}

#[derive(Debug, Default)]
struct Memory {
    paths: Vec<PathBuf>,
    loads: usize,
    saved: Vec<Vec<PathBuf>>,
    fail_saves: bool,
}

/// A store in memory, for tests. Clones share one state.
#[derive(Clone, Debug, Default)]
pub struct MemoryStore {
    inner: Arc<Mutex<Memory>>,
}

impl MemoryStore {
    /// A store holding `initial`.
    pub fn new(initial: Vec<PathBuf>) -> Self {
        MemoryStore {
            inner: Arc::new(Mutex::new(Memory {
                paths: initial,
                ..Memory::default()
            })),
        }
    }

    fn state(&self) -> MutexGuard<'_, Memory> {
        self.inner.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// How many times it was loaded.
    pub fn loads(&self) -> usize {
        self.state().loads
    }

    /// Every list it was asked to save, in order (a failed save included).
    pub fn saved(&self) -> Vec<Vec<PathBuf>> {
        self.state().saved.clone()
    }

    /// From now on every save fails (`true`) or succeeds.
    pub fn fail_saves(&self, fail: bool) {
        self.state().fail_saves = fail;
    }
}

impl PathStore for MemoryStore {
    fn load(&self) -> Vec<PathBuf> {
        let mut s = self.state();
        s.loads += 1;
        s.paths.clone()
    }

    fn save(&self, paths: &[PathBuf]) -> std::io::Result<()> {
        let mut s = self.state();
        s.saved.push(paths.to_vec());
        if s.fail_saves {
            return Err(std::io::Error::other("the store refuses the save"));
        }
        s.paths = paths.to_vec();
        Ok(())
    }
}
