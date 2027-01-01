#![deny(clippy::unwrap_used, clippy::expect_used)]
//! Local settings (C9-11): one file, `app-settings`, in the app-data folder beside the grid's
//! settings. UTF-8 JSON, `{"v":1,"definitions":true|false}`, and `"intro_seen":true` once the intro showed. It
//! says nothing about any Refugium (SPEC_no_trace 4.8): an earlier version's "explained" list still
//! reads, and the next write drops it. The file is written as SL-2 writes (`.tmp`, flush,
//! rename); a failure is silent (a convenience). A file that does not parse reads as the
//! defaults and is replaced at the next write. With no folder the settings live in memory only.
//! Nothing of it goes into a save file, a plate or a backup.

use std::cell::RefCell;
use std::fs::File;
use std::io::Write;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

const FILE: &str = "app-settings";

/// The settings as kept.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Settings {
    dashboard_view: String,
    palette: String,
    definitions: bool,
    /// The three-panel intro showed by itself once on this computer.
    intro_seen: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            dashboard_view: "Map".into(),
            palette: "Midnight".into(),
            definitions: true,
            intro_seen: false,
        }
    }
}

struct State {
    path: Option<PathBuf>,
    settings: Settings,
}

thread_local! {
    static STATE: RefCell<Option<State>> = const { RefCell::new(None) };
}

fn parse(text: &str) -> Option<Settings> {
    let v: Value = serde_json::from_str(text).ok()?;
    if v.get("v")?.as_u64()? != 1 {
        return None;
    }
    let definitions = v.get("definitions")?.as_bool()?;
    // Absent in a file written before the intro: not seen.
    let intro_seen = v
        .get("intro_seen")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let dashboard_view = v
        .get("dashboard_view")
        .and_then(Value::as_str)
        .filter(|name| crate::designs::known(name))
        .unwrap_or("Map")
        .to_owned();
    Some(Settings {
        dashboard_view,
        palette: v
            .get("palette")
            .and_then(Value::as_str)
            .unwrap_or_else(|| {
                if v.get("paper").and_then(Value::as_bool) == Some(true) {
                    "Paper"
                } else {
                    "Midnight"
                }
            })
            .to_owned(),
        definitions,
        intro_seen,
    })
}

fn write(path: &std::path::Path, s: &Settings) -> Option<()> {
    let mut v = json!({
        "v": 1,
        "definitions": s.definitions,
    });
    // Written only once true, so a file with the intro unseen is as it was before the intro.
    if s.dashboard_view != "Map" {
        v["dashboard_view"] = json!(s.dashboard_view);
    }
    if s.palette == "Paper" {
        v["paper"] = json!(true);
    } else if s.palette != "Midnight" {
        v["palette"] = json!(s.palette);
    }
    if s.intro_seen {
        v["intro_seen"] = json!(true);
    }
    let text = serde_json::to_string(&v).ok()?;
    let tmp = path.with_extension("tmp");
    let mut f = std::fs::File::create(&tmp).ok()?;
    f.write_all(text.as_bytes()).ok()?;
    f.flush().ok()?;
    f.sync_all().ok()?;
    drop(f);
    std::fs::rename(&tmp, path).ok()
}

fn read_settings(path: &Path) -> std::io::Result<Option<Settings>> {
    match std::fs::read(path) {
        Ok(bytes) => Ok(std::str::from_utf8(&bytes).ok().and_then(parse)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

fn load() -> State {
    let path = crate::grid_round::settings_dir().map(|d| d.join(FILE));
    let settings = path
        .as_deref()
        .and_then(|p| read_settings(p).ok().flatten())
        .unwrap_or_default();
    State { path, settings }
}

/// Forget what was read: the next use reads the file again (the settings folder changed).
pub fn reset() {
    STATE.with(|s| *s.borrow_mut() = None);
}

fn with<R>(f: impl FnOnce(&mut State) -> R) -> R {
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        f(s.get_or_insert_with(load))
    })
}

/// The data file is atomically replaced, so all windows lock a separate, stable file.
fn lock_settings(path: &Path) -> Option<File> {
    std::fs::create_dir_all(path.parent()?).ok()?;
    let lock = File::options()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(path.with_extension("lock"))
        .ok()?;
    lock.lock().ok()?;
    Some(lock)
}

/// Merge only the user's edit into the latest disk state while holding the lock.
/// When persistence is unavailable, the choice still applies to this session.
fn update(edit: impl Fn(&mut Settings)) {
    with(|st| {
        if let Some(path) = &st.path
            && let Some(_lock) = lock_settings(path)
            && let Ok(previous) = read_settings(path)
        {
            let mut merged = previous.clone().unwrap_or_default();
            edit(&mut merged);
            if previous.as_ref() == Some(&merged) || write(path, &merged).is_some() {
                st.settings = merged;
                return;
            }
        }
        edit(&mut st.settings);
    });
}

/// Whether definitions of Refugium words show (the default is On).
pub fn definitions() -> bool {
    with(|st| st.settings.definitions)
}

/// Turn definitions on or off and keep it.
pub fn set_definitions(on: bool) {
    update(|s| s.definitions = on);
}

/// Whether the three-panel intro was shown on this computer (it shows by itself once, on Start).
pub fn intro_seen() -> bool {
    with(|st| st.settings.intro_seen)
}

/// Record the intro as shown.
pub fn mark_intro_seen() {
    update(|s| s.intro_seen = true);
}

pub fn appearance() -> (String, bool) {
    with(|st| {
        (
            st.settings.dashboard_view.clone(),
            st.settings.palette == "Paper",
        )
    })
}

pub fn set_dashboard_view(view: &str) {
    update(|s| view.clone_into(&mut s.dashboard_view));
}

pub fn set_paper(paper: bool) {
    set_palette(if paper { "Paper" } else { "Midnight" });
}

pub(crate) fn palette() -> String {
    with(|st| st.settings.palette.clone())
}

pub(crate) fn set_palette(name: &str) {
    update(|s| name.clone_into(&mut s.palette));
}
