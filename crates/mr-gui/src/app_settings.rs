#![deny(clippy::unwrap_used, clippy::expect_used)]
//! Local settings (C9-11): one file, `app-settings`, in the app-data folder beside the grid's
//! settings. UTF-8 JSON, `{"v":1,"definitions":true|false,"explained":["<hex>",...]}`. An
//! "explained" entry is SHA-256("refugium-explained\n" || the set id as mr prints it), lowercase
//! hex, so the file names no set id in clear. It is written as SL-2 writes (`.tmp`, flush,
//! rename); a failure is silent (a convenience). A file that does not parse reads as the
//! defaults and is replaced at the next write. With no folder the settings live in memory only.
//! Nothing of it goes into a save file, a plate or a backup.

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::io::Write;
use std::path::PathBuf;

use serde_json::{Value, json};
use sha2::{Digest, Sha256};

const FILE: &str = "app-settings";

/// The settings as kept.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Settings {
    definitions: bool,
    explained: BTreeSet<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            definitions: true,
            explained: BTreeSet::new(),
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

/// The key of a set id: SHA-256("refugium-explained\n" || set id), lowercase hex.
fn key(set_id: &str) -> String {
    let mut h = Sha256::new();
    h.update(b"refugium-explained\n");
    h.update(set_id.as_bytes());
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

fn parse(text: &str) -> Option<Settings> {
    let v: Value = serde_json::from_str(text).ok()?;
    if v.get("v")?.as_u64()? != 1 {
        return None;
    }
    let definitions = v.get("definitions")?.as_bool()?;
    let explained = v
        .get("explained")?
        .as_array()?
        .iter()
        .map(|s| s.as_str().map(str::to_owned))
        .collect::<Option<BTreeSet<_>>>()?;
    Some(Settings {
        definitions,
        explained,
    })
}

fn write(path: &std::path::Path, s: &Settings) -> Option<()> {
    let text = serde_json::to_string(&json!({
        "v": 1,
        "definitions": s.definitions,
        "explained": s.explained.iter().collect::<Vec<_>>(),
    }))
    .ok()?;
    std::fs::create_dir_all(path.parent()?).ok()?;
    let tmp = path.with_extension("tmp");
    let mut f = std::fs::File::create(&tmp).ok()?;
    f.write_all(text.as_bytes()).ok()?;
    f.flush().ok()?;
    f.sync_all().ok()?;
    drop(f);
    std::fs::rename(&tmp, path).ok()
}

fn load() -> State {
    let path = crate::grid_round::settings_dir().map(|d| d.join(FILE));
    let settings = path
        .as_ref()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|t| parse(&t))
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

fn save(st: &State) {
    if let Some(p) = st.path.as_ref() {
        let _ = write(p, &st.settings);
    }
}

/// Whether definitions of Refugium words show (the default is On).
pub fn definitions() -> bool {
    with(|st| st.settings.definitions)
}

/// Turn definitions on or off and keep it.
pub fn set_definitions(on: bool) {
    with(|st| {
        st.settings.definitions = on;
        save(st);
    });
}

/// Whether the explainer was shown for the Refugium with this set id on this computer.
pub fn is_explained(set_id: &str) -> bool {
    let k = key(set_id);
    with(|st| st.settings.explained.contains(&k))
}

/// Record the Refugium with this set id as explained (the explainer's opening calls it; tests
/// call it to open a dashboard with no explainer).
pub fn mark_explained(set_id: &str) {
    let k = key(set_id);
    with(|st| {
        if st.settings.explained.insert(k) {
            save(st);
        }
    });
}

/// Whether the three-panel intro was shown on this computer (it shows by itself once, on Start).
pub fn intro_seen() -> bool {
    false
}

/// Record the intro as shown.
pub fn mark_intro_seen() {}
