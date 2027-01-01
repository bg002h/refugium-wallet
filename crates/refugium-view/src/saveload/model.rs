//! The Save and Open dialog models, the save line, the autosave state and the
//! close question (SPEC_gui_save_load_v0 SL-3 to SL-7).

use std::ffi::OsString;
use std::io;
use std::path::{Component, Path, PathBuf};

use super::file::{
    CreateError, LockError, OpenError, OpenFile, SaveError, SaveServices, lock_path, tmp_path,
};
use super::format::{
    Body, KIND_CARD_DIGEST, KIND_CARD_TEXT, KIND_CREATE_DRAFT, KIND_KIT_NOTES, KIND_KITS,
    KIND_MINT_REPLAY, KIND_NAME, KIND_PLATE, KIND_SEAT_CHECK, KIND_STEP, KIND_STEP_RECORD,
    Password, Record,
};
use super::items::{self, Continuation, ItemRow};
use super::items::{ITEM_KIND_CREATE, ITEM_KIND_RESTORE, ITEM_KIND_SETUP};
use super::last;
use super::texts::{
    FH_SAVED, HOLDS_KEY, SAVE_HOLDS_KEY, T1, T2, T4, T5, T6, T6B, T7, T8B, T9, T10, T11, T12, T13,
    T14, T15, T15_RESTORE, T16, T16_RESTORE, T17, T17B, T17C, T18, T19, T20, T20B, T21, T22, T23,
    T24, T25, T26, T27, T28, T28M, T28S, T30, T31, T32, T32M, T33, T33_RESTORE, T34, T34_RESTORE,
    T35, T36, T36_RESTORE, T37, T37_RESTORE, T38, T39, T39_RESTORE, T40, T41, T41H, T42, T42M, T43,
    T43_RESTORE, T44, T44_RESTORE, T45, T46, T47A, T47B, T47C, T48A, T48B, T48C, T48D, T48E, T48F,
    T48G, T51, fill,
};
use crate::create::{CLOSE_QUESTION, CreateApi, CreateModel, ReplayDone, run_replay};
use crate::restore::RestoreModel;
use crate::restore::scan_record::{ConfigOs, config_dir};
use zeroize::{Zeroize, Zeroizing};

mod overview;
pub use overview::{
    AddDialog, AddStage, CheckLine, CheckResult, Focus, MintFromOverview, OverviewView, RowView,
    StepAccess, target_gate,
};

/// The save line under the header Save (SL-4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SaveLine {
    /// No open file and Create has no input.
    Nothing,
    /// T1.
    NotSaved,
    /// T2, filled.
    On(String),
    /// The last save's SL-7 text (T17, T18 or T21), filled.
    Failed(String),
    /// T20, filled.
    Changed(String),
    /// T8b: the open item is the other screen's (SL-10).
    OtherItem,
    /// FH-15: a refuge or the Refugium row is being edited and nothing has been saved since.
    Editing(String),
    /// "Saved": a save inside a target wrote.
    Saved,
}

impl SaveLine {
    /// The line's text; `None` for [`SaveLine::Nothing`].
    pub fn text(&self) -> Option<&str> {
        match self {
            SaveLine::Nothing => None,
            SaveLine::NotSaved => Some(T1),
            SaveLine::OtherItem => Some(T8B),
            SaveLine::Saved => Some(FH_SAVED),
            SaveLine::Editing(t) => Some(t),
            SaveLine::On(t) | SaveLine::Failed(t) | SaveLine::Changed(t) => Some(t),
        }
    }
}

// ---- paths -------------------------------------------------------------------

fn is_sep(c: char) -> bool {
    c == '/' || c == std::path::MAIN_SEPARATOR
}

/// Whether `text` names no file: empty, or ends with a separator.
fn names_no_file(text: &str) -> bool {
    text.is_empty() || text.ends_with(is_sep)
}

/// SL-3's start text: the app-data folder and a separator, else the home
/// directory and a separator, else nothing.
fn start_text(svc: &SaveServices) -> String {
    let dir =
        config_dir(ConfigOs::this(), &svc.env).or_else(|| svc.env.home.as_ref().map(PathBuf::from));
    dir.map_or_else(String::new, |d| {
        format!("{}{}", d.display(), std::path::MAIN_SEPARATOR)
    })
}

/// The typed path, used as typed; a relative path is relative to the home
/// directory (SL-3).
pub(super) fn typed_path(svc: &SaveServices, text: &str) -> PathBuf {
    let p = PathBuf::from(text);
    match (&svc.env.home, p.is_relative()) {
        (Some(h), true) => PathBuf::from(h).join(p),
        _ => p,
    }
}

/// `p` with `.` and `..` resolved: the longest existing prefix by the file
/// system (symbolic links followed), the rest lexically.
fn resolve(p: &Path) -> PathBuf {
    let mut existing = p.to_path_buf();
    let mut rest: Vec<OsString> = Vec::new();
    let base = loop {
        if let Ok(c) = std::fs::canonicalize(&existing) {
            break c;
        }
        match (existing.file_name(), existing.parent()) {
            (Some(n), Some(parent)) => {
                rest.push(n.to_os_string());
                existing = parent.to_path_buf();
            }
            (None, Some(parent))
                if existing.components().next_back() == Some(Component::ParentDir) =>
            {
                rest.push(OsString::from(".."));
                existing = parent.to_path_buf();
            }
            _ => break existing,
        }
    };
    let mut out = base;
    for part in rest.into_iter().rev() {
        if part == ".." {
            out.pop();
        } else if part != "." {
            out.push(part);
        }
    }
    out
}

fn folder_of(path: &Path) -> PathBuf {
    match path.parent() {
        Some(p) if !p.as_os_str().is_empty() => p.to_path_buf(),
        _ => PathBuf::from("."),
    }
}

/// SL-4 check 2: a name Refugium uses for its own files.
fn is_reserved(svc: &SaveServices, path: &Path) -> bool {
    let Some(name) = path.file_name() else {
        return false;
    };
    let mut name = name.to_string_lossy().to_lowercase();
    if cfg!(windows) {
        name = name.trim_end_matches(['.', ' ']).to_owned();
    }
    if name.ends_with(".tmp") || name.ends_with(".lock") {
        return true;
    }
    let own = name == "last-save-path"
        || name == "cookie-paths"
        || name == "app-settings"
        || name == "grid-settings"
        || name == "scan-records"
        || name.starts_with("scan-records.");
    if !own {
        return false;
    }
    config_dir(ConfigOs::this(), &svc.env)
        .is_some_and(|app| resolve(&app) == resolve(&folder_of(path)))
}

fn file_name_of(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// T17b naming the `.tmp` of the save file `path` (SL-E22).
fn in_the_way(path: &Path) -> String {
    in_the_way_as(T17B, path)
}

/// `text` (T17b, or T17c for a Delete, SL-E28) naming the `.tmp` of the save file `path`.
fn in_the_way_as(text: &str, path: &Path) -> String {
    fill(text, &[("path", &tmp_path(path).display().to_string())])
}

fn with_error(text: &str, path: &Path, e: &io::Error) -> String {
    fill(
        text,
        &[
            ("path", &path.display().to_string()),
            ("error", &e.to_string()),
        ],
    )
}

// ---- the synced-folder warning (SL-12, SL-E25, SL-E27) ----------------------------------

/// The first piece of `path`, from the left, that names a sync service (SL-12), as the path
/// spells it; the last piece (the file name) is never checked. Reads the text only.
pub fn synced_component(path: &str) -> Option<&str> {
    // The text after the last separator is the file name; every piece before it is checked.
    let folders = &path[..path.rfind(['/', '\\'])?];
    folders
        .split(['/', '\\'])
        .find(|piece| names_sync_service(piece))
}

/// The folder names SL-12 and SL-E27 list, besides the `OneDrive - ` and `OneDrive-` prefixes.
const SYNC_SERVICES: [&str; 12] = [
    "Dropbox",
    "OneDrive",
    "Google Drive",
    "My Drive",
    "iCloud Drive",
    "Mobile Documents",
    "CloudStorage",
    "Nextcloud",
    "ownCloud",
    "pCloud Drive",
    "MEGA",
    "Sync",
];

/// Whether `piece`, compared as it is and without ASCII case, is a listed name or begins
/// `OneDrive - ` or `OneDrive-` (SL-12, SL-E25, SL-E27, SL-E29).
fn names_sync_service(piece: &str) -> bool {
    const PREFIXES: [&[u8]; 2] = [b"OneDrive - ", b"OneDrive-"];
    SYNC_SERVICES.iter().any(|n| piece.eq_ignore_ascii_case(n))
        || PREFIXES.iter().any(|prefix| {
            piece
                .as_bytes()
                .get(..prefix.len())
                .is_some_and(|head| head.eq_ignore_ascii_case(prefix))
        })
}

// ---- the weak-password warning (SL-13, SL-E26) ----------------------------------

/// Whether `password`, as typed, is weak (SL-13): shorter than 12 Unicode scalar values, or a
/// zxcvbn score below 3 with no user inputs (zxcvbn 3.1.1 scores the first 100 characters, SL-E30).
pub fn weak_password(password: &str) -> bool {
    password.chars().count() < 12 || u8::from(zxcvbn::zxcvbn(password, &[]).score()) < 3
}

/// MOH A5: the Save dialog's prefilled path for a preset route,
/// `<dir>/<owner> and <heir>.refugium`. In the names `/ \ : * ? " < > |` and control characters
/// become `-`; when that file exists, the first free ` 2`, ` 3`, ... goes before `.refugium`. An
/// empty name reads "Owner" or "Heir".
pub fn default_save_path(dir: &Path, owner: &str, heir: &str) -> PathBuf {
    let base = format!(
        "{} and {}",
        clean_name(owner, "Owner"),
        clean_name(heir, "Heir")
    );
    free_path(dir, &base)
}

/// MOH A5 on a restored wallet: `<dir>/<name>.refugium`, the name cleaned and the " 2" rule as
/// [`default_save_path`]'s. An empty name reads "Refugium".
pub fn default_wallet_save_path(dir: &Path, name: &str) -> PathBuf {
    free_path(dir, &clean_name(name, "Refugium"))
}

fn clean_name(name: &str, empty: &str) -> String {
    let name = name.trim();
    if name.is_empty() {
        return empty.to_owned();
    }
    name.chars()
        .map(|c| {
            if c.is_control() || "/\\:*?\"<>|".contains(c) {
                '-'
            } else {
                c
            }
        })
        .collect()
}

fn free_path(dir: &Path, base: &str) -> PathBuf {
    let first = dir.join(format!("{base}.refugium"));
    if !first.exists() {
        return first;
    }
    (2u32..)
        .map(|n| dir.join(format!("{base} {n}.refugium")))
        .find(|p| !p.exists())
        .unwrap_or(first)
}

// ---- the Save dialog -----------------------------------------------------------

/// The Save dialog (SL-4 "The first Save").
pub struct SaveDialog {
    path: String,
    password: Zeroizing<String>,
    again: Zeroizing<String>,
    message: Option<String>,
    busy: bool,
    resolved: PathBuf,
    draft: Zeroizing<Vec<u8>>,
    /// The screen whose work the first save stores.
    shape: Shape,
}

impl SaveDialog {
    /// A new dialog, "Save to" at SL-3's start.
    pub fn new(svc: &SaveServices) -> SaveDialog {
        SaveDialog {
            path: start_text(svc),
            password: Zeroizing::default(),
            again: Zeroizing::default(),
            message: None,
            busy: false,
            resolved: PathBuf::new(),
            draft: Zeroizing::default(),
            shape: Shape::Create,
        }
    }

    /// MOH A5 on a restored wallet: prefill "Save to" with [`default_wallet_save_path`] in SL-3's
    /// folder; the start text stays when no folder is known.
    pub fn use_default_wallet_name(&mut self, svc: &SaveServices, name: &str) {
        let dir = config_dir(ConfigOs::this(), &svc.env)
            .or_else(|| svc.env.home.as_ref().map(PathBuf::from));
        if let Some(dir) = dir {
            self.path = default_wallet_save_path(&dir, name).display().to_string();
        }
    }

    /// MOH A5: prefill "Save to" with [`default_save_path`] in SL-3's folder (the app-data folder,
    /// else the home directory); the start text stays when neither is known.
    pub fn use_default_name(&mut self, svc: &SaveServices, owner: &str, heir: &str) {
        let dir = config_dir(ConfigOs::this(), &svc.env)
            .or_else(|| svc.env.home.as_ref().map(PathBuf::from));
        if let Some(dir) = dir {
            self.path = default_save_path(&dir, owner, heir).display().to_string();
        }
    }

    /// "Save to".
    pub fn path(&self) -> &str {
        &self.path
    }

    /// Set "Save to".
    pub fn set_path(&mut self, text: &str) {
        self.path = text.to_owned();
    }

    /// "Password".
    pub fn password(&self) -> &str {
        self.password.as_str()
    }

    /// Set "Password".
    pub fn set_password(&mut self, text: &str) {
        self.password = Zeroizing::new(text.to_owned());
    }

    /// "Password again".
    pub fn again(&self) -> &str {
        self.again.as_str()
    }

    /// Set "Password again".
    pub fn set_again(&mut self, text: &str) {
        self.again = Zeroizing::new(text.to_owned());
    }

    /// Whether "Save" is enabled.
    pub fn save_enabled(&self) -> bool {
        !self.busy && !names_no_file(&self.path)
    }

    /// T4 while "Save to" names no file.
    pub fn save_reason(&self) -> Option<&'static str> {
        names_no_file(&self.path).then_some(T4)
    }

    /// The message line.
    pub fn message(&self) -> Option<&str> {
        self.message.as_deref()
    }

    /// Retire feedback about an earlier entry, keeping file safety notices.
    pub fn edited(&mut self) -> bool {
        if matches!(self.message(), Some(T5 | T6 | T6B)) {
            self.message = None;
            return true;
        }
        false
    }

    /// T25 filled with the synced component of "Save to", or `None` (SL-12). It blocks nothing.
    pub fn synced_warning(&self) -> Option<String> {
        synced_component(&self.path).map(|c| fill(T25, &[("component", c)]))
    }

    /// T26 on Signet, else T27, while "Password" is weak (SL-13, SL-E26); it blocks nothing.
    pub fn weak_warning(&self, network: mr_codec::api::Network) -> Option<&'static str> {
        Self::weak_warning_for(&self.password, network)
    }

    /// Evaluate an edit in place so the GUI need not copy it into a second dialog.
    pub fn weak_warning_for(
        password: &str,
        network: mr_codec::api::Network,
    ) -> Option<&'static str> {
        if password.is_empty() {
            return Some(T51);
        }
        weak_password(password).then_some(if network == mr_codec::api::Network::Signet {
            T26
        } else {
            T27
        })
    }

    /// Whether a create job runs (T7, buttons disabled).
    pub fn busy(&self) -> bool {
        self.busy
    }

    /// Press "Save" with Create's draft: SL-4's checks 1 to 3 at once.
    pub fn press_save(&mut self, svc: &SaveServices, draft: Vec<u8>) -> Option<CreateJob> {
        self.start(svc, First::Create(Zeroizing::new(draft)))
    }

    /// Press "Save" on Restore's screen: as [`SaveDialog::press_save`], the new
    /// file's one item a Restore draft (SL-10).
    pub fn press_save_restore(
        &mut self,
        svc: &SaveServices,
        restore: &RestoreModel,
    ) -> Option<CreateJob> {
        self.start(svc, First::Restore(restore.to_draft()))
    }

    /// Press "Save" on Create's screen: a Minted card saves as a finished
    /// setup (T24's Save, D-18), else as [`SaveDialog::press_save`].
    pub fn press_save_create(
        &mut self,
        svc: &SaveServices,
        create: &CreateModel,
    ) -> Option<CreateJob> {
        match setup_work(create) {
            Some((set_id, key, records)) => self.start(svc, First::Setup(set_id, key, records)),
            None => self.press_save(svc, create.to_draft()),
        }
    }

    /// Press "Save" in the Save as dialog (FIX D5): SL-4's checks 1 to 3 at once, then the job
    /// that writes the new file's one item: the open item as the next save would leave it
    /// (kind and every record byte for byte) while the work is the open item's; else what a
    /// first save of the work writes. `None` while a save runs (the caller waits and presses
    /// again) or a check fails. The old file is not touched here: [`SaveDialog::finish`]
    /// closes it when the new file is the open file.
    pub fn press_save_as(
        &mut self,
        svc: &SaveServices,
        session: &SaveSession,
        create: &CreateModel,
        restore: &RestoreModel,
    ) -> Option<CreateJob> {
        if session.running {
            return None;
        }
        let attached = session.item.is_some() && session.new_file_needed(create, restore).is_none();
        if attached && let Some((kind, records, shape, key)) = session.save_as_item(create, restore)
        {
            return self.start(svc, First::Item(kind, records, shape, key));
        }
        let on_restore = if session.item.is_some() {
            session.item_on_restore()
        } else {
            work_on_restore(restore, session)
        };
        if on_restore {
            self.press_save_restore(svc, restore)
        } else {
            self.press_save_create(svc, create)
        }
    }

    /// SL-4's checks 1 to 3 at once, then the job that stores `first`.
    fn start(&mut self, svc: &SaveServices, first: First) -> Option<CreateJob> {
        if self.busy || names_no_file(&self.path) {
            return None;
        }
        if self.password != self.again {
            self.message = Some(T5.to_owned());
            self.password.zeroize();
            self.again.zeroize();
            return None;
        }
        let path = typed_path(svc, &self.path);
        if is_reserved(svc, &path) {
            self.message = Some(T6B.to_owned());
            return None;
        }
        if svc.ops.len(&path).is_ok() {
            self.message = Some(T6.to_owned());
            return None;
        }
        self.message = Some(T7.to_owned());
        self.busy = true;
        self.resolved = path.clone();
        (self.shape, self.draft) = match &first {
            First::Create(draft) => (Shape::Create, draft.clone()),
            First::Restore(records) => (Shape::Restore, records_bytes(records, true)),
            First::Setup(_, key, _) => (Shape::SetupCreate, key.clone()),
            First::Item(_, _, shape, key) => (*shape, key.clone()),
        };
        Some(CreateJob {
            svc: svc.clone(),
            path,
            password: Password::new(&self.password),
            first,
        })
    }

    /// The job's result; `true` when the dialog closes.
    pub fn finish(
        &mut self,
        done: Result<OpenFile, CreateError>,
        session: &mut SaveSession,
    ) -> bool {
        self.busy = false;
        let path = self.resolved.clone();
        let text = match done {
            Ok(file) => {
                let item = file.body().items.first().map(|i| i.id);
                session.install(file, item, std::mem::take(&mut self.draft), self.shape);
                self.message = None;
                self.password.zeroize();
                self.again.zeroize();
                return true;
            }
            Err(CreateError::Exists) => T6.to_owned(),
            Err(CreateError::LockHeld) => T11.to_owned(),
            // A folder that does not exist cannot take the file (SL-7, write failed).
            Err(CreateError::LockFailed(e)) if e.kind() == io::ErrorKind::NotFound => {
                with_error(T17, &path, &e)
            }
            Err(CreateError::LockFailed(e)) => with_error(T19, &path, &e),
            Err(CreateError::Full) => T21.to_owned(),
            Err(CreateError::Write(e)) => with_error(T17, &path, &e),
            Err(CreateError::TmpInTheWay(_)) => in_the_way(&path),
            Err(CreateError::HoldsKey) => SAVE_HOLDS_KEY.to_owned(),
        };
        self.message = Some(text);
        false
    }
}

/// The first save's slow part, for a worker thread.
pub struct CreateJob {
    svc: SaveServices,
    path: PathBuf,
    password: Password,
    first: First,
}

/// What a first save stores as the new file's one item.
enum First {
    /// A Create draft's bytes.
    Create(Zeroizing<Vec<u8>>),
    /// A Restore draft's records, without the name.
    Restore(Vec<Record>),
    /// A Minted card's finished setup: its set id, the key that stands for it
    /// in the written state and its records, without the name.
    Setup(String, Zeroizing<Vec<u8>>, Vec<Record>),
    /// Save as: the open item as the next save would leave it: kind, every record (the name
    /// included), the shape it holds and the bytes its screen compares against.
    Item(u8, Vec<Record>, Shape, Zeroizing<Vec<u8>>),
}

impl CreateJob {
    /// Run it.
    pub fn run(self) -> Result<OpenFile, CreateError> {
        // SL-3: the app-data folder is created when the path's folder is it.
        if let Some(app) = config_dir(ConfigOs::this(), &self.svc.env) {
            let folder = folder_of(&self.path);
            if !folder.exists() && resolve(&folder) == resolve(&app) {
                std::fs::create_dir_all(&folder).map_err(CreateError::Write)?;
            }
        }
        let now = self.svc.clock.now_secs();
        let clock = self.svc.clock.as_ref();
        let (kind, records) = match self.first {
            First::Create(mut draft) => {
                let name = items::name_to_write(None, &draft, clock, now);
                // The bytes move into the record, which zeroizes them.
                (
                    ITEM_KIND_CREATE,
                    draft_records(std::mem::take(&mut *draft), name),
                )
            }
            First::Restore(records) => {
                let name = items::restore_name_to_write(None, clock, now);
                (ITEM_KIND_RESTORE, with_name(records, name))
            }
            First::Setup(set_id, _, records) => (
                ITEM_KIND_SETUP,
                with_name(records, items::setup_name(&set_id).into_bytes()),
            ),
            First::Item(kind, records, _, _) => (kind, records),
        };
        let made = OpenFile::create(&self.svc, &self.path, self.password, kind, records);
        // SL-8: the new file is the last file; on this worker, not the event loop.
        if made.is_ok() {
            last::write(&self.svc, &self.path);
        }
        made
    }
}

// ---- the Open dialog -------------------------------------------------------------

/// The Open dialog (SL-5).
pub struct OpenDialog {
    path: String,
    password: Zeroizing<String>,
    message: Option<String>,
    busy: bool,
    resolved: PathBuf,
    typed: PathBuf,
    /// "Open in Restore" was pressed on RF-G9b: a finished setup opens in Restore.
    restore_forced: bool,
}

impl OpenDialog {
    /// A new dialog, "Open from" at the last file when it still exists
    /// (SL-8), else at SL-3's start.
    pub fn new(svc: &SaveServices) -> OpenDialog {
        OpenDialog {
            path: last::read(svc).unwrap_or_else(|| start_text(svc)),
            password: Zeroizing::default(),
            message: None,
            busy: false,
            resolved: PathBuf::new(),
            typed: PathBuf::new(),
            restore_forced: false,
        }
    }

    /// "Open from".
    pub fn path(&self) -> &str {
        &self.path
    }

    /// Set "Open from".
    pub fn set_path(&mut self, text: &str) {
        self.path = text.to_owned();
    }

    /// "Password".
    pub fn password(&self) -> &str {
        self.password.as_str()
    }

    /// Set "Password".
    pub fn set_password(&mut self, text: &str) {
        self.password = Zeroizing::new(text.to_owned());
    }

    /// Whether "Open" is enabled.
    pub fn open_enabled(&self) -> bool {
        !self.busy && !names_no_file(&self.path)
    }

    /// T9.
    pub fn open_reason(&self) -> Option<&'static str> {
        names_no_file(&self.path).then_some(T9)
    }

    /// The message line.
    pub fn message(&self) -> Option<&str> {
        self.message.as_deref()
    }

    /// Retire feedback about an earlier entry, keeping file safety notices.
    pub fn edited(&mut self) -> bool {
        if matches!(self.message(), Some(T13)) {
            self.message = None;
            return true;
        }
        false
    }

    /// Whether an open job runs (T12).
    pub fn busy(&self) -> bool {
        self.busy
    }

    /// Whether the dialog shows RF-G9b and offers "Open in Restore".
    pub fn restore_offered(&self) -> bool {
        !self.busy && self.message.as_deref() == Some(super::texts::RF_G9B)
    }

    /// Press "Open in Restore" on RF-G9b: the same open, with the setup loaded into Restore.
    pub fn press_open_in_restore(&mut self, svc: &SaveServices) -> Option<OpenJob> {
        if !self.restore_offered() {
            return None;
        }
        self.restore_forced = true;
        let job = self.press_open(svc);
        if job.is_none() {
            self.restore_forced = false;
        }
        job
    }

    /// Press "Open": SL-5's checks 1 and 2 at once.
    pub fn press_open(&mut self, svc: &SaveServices) -> Option<OpenJob> {
        if self.busy || names_no_file(&self.path) {
            return None;
        }
        let path = typed_path(svc, &self.path);
        match svc.ops.len(&path) {
            Ok(_) => {}
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                self.message = Some(fill(T10, &[("path", &path.display().to_string())]));
                return None;
            }
            Err(e) => {
                self.message = Some(with_error(T18, &path, &e));
                return None;
            }
        }
        let path = match svc.ops.resolve(&path) {
            Ok(p) => p,
            Err(e) => {
                self.message = Some(with_error(T18, &path, &e));
                return None;
            }
        };
        // The lock is probed before any key derivation, so a held lock costs
        // no wait.
        match svc.ops.lock(&lock_path(&path)) {
            Ok(guard) => drop(guard),
            Err(LockError::Held) => {
                self.message = Some(T11.to_owned());
                return None;
            }
            Err(LockError::Failed(e)) => {
                self.message = Some(with_error(T19, &path, &e));
                return None;
            }
        }
        self.message = Some(T12.to_owned());
        self.busy = true;
        self.typed = typed_path(svc, &self.path);
        self.resolved = path.clone();
        Some(OpenJob {
            svc: svc.clone(),
            path,
            password: Password::new(&self.password),
        })
    }

    /// The job's result; `true` when the dialog closes. A file whose one item is
    /// Restore's is T14 here: only [`OpenDialog::finish_with`] loads those.
    pub fn finish(
        &mut self,
        done: Result<OpenFile, OpenError>,
        create: &mut CreateModel,
        session: &mut SaveSession,
    ) -> bool {
        self.finish_into(done, create, None, session)
    }

    /// As [`OpenDialog::finish`], with Restore's model: a lone Restore draft or
    /// finished setup loads into `restore` (SL-10).
    pub fn finish_with(
        &mut self,
        done: Result<OpenFile, OpenError>,
        create: &mut CreateModel,
        restore: &mut RestoreModel,
        session: &mut SaveSession,
    ) -> bool {
        self.finish_into(done, create, Some(restore), session)
    }

    fn finish_into(
        &mut self,
        done: Result<OpenFile, OpenError>,
        create: &mut CreateModel,
        restore: Option<&mut RestoreModel>,
        session: &mut SaveSession,
    ) -> bool {
        self.busy = false;
        let forced = std::mem::take(&mut self.restore_forced);
        let path = self.resolved.clone();
        let text = match done {
            Ok(file) => {
                let rows = items::rows(file.body(), file.clock());
                // An item with no row is one this version cannot read; it is still an item.
                let hidden = file.body().items.len() > rows.len();
                match rows.as_slice() {
                    // T14: the file is dropped, so its lock is released.
                    [] => items::foreign_network(file.body()).map_or_else(
                        || {
                            if items::old_create_draft(file.body()) {
                                super::texts::RF_G9.to_owned()
                            } else {
                                T14.to_owned()
                            }
                        },
                        refugium_words::saveload::this_file_contains_work_open_a,
                    ),
                    // An old finished setup is not continued: RF-G9b, and Open in Restore (DS-23).
                    [row] if !hidden && !forced && items::old_setup(file.body(), row.id) => {
                        // R57 first: a card this release does not read does not open in Restore either.
                        file.body()
                            .items
                            .iter()
                            .find(|i| i.id == row.id)
                            .and_then(|i| RestoreModel::unread_card(&i.records))
                            .unwrap_or_else(|| super::texts::RF_G9B.to_owned())
                    }
                    // One item, alone in the file, opens directly (SL-9).
                    [row] if !hidden => match load_item(&file, row.id, create, restore) {
                        Some(Loaded::Item(shape, bytes)) => {
                            session.install(file, Some(row.id), bytes, shape);
                            session.land_on_overview();
                            self.message = None;
                            return true;
                        }
                        // A minted setup with no engraving recorded asks first (SL-11): no item
                        // opens and Create is untouched.
                        Some(Loaded::Ask(question)) => {
                            session.install(
                                file,
                                None,
                                Zeroizing::new(create.to_draft()),
                                Shape::Create,
                            );
                            session.question = Some(*question);
                            session.land_on_overview();
                            self.message = None;
                            return true;
                        }
                        Some(Loaded::Unread(text)) => text,
                        None => T14.to_owned(),
                    },
                    // Two or more items, listed or not: the list, Create untouched.
                    _ => {
                        session.install(
                            file,
                            None,
                            Zeroizing::new(create.to_draft()),
                            Shape::Create,
                        );
                        session.list = Some(rows);
                        // D8: a file that holds several items is read only in this window.
                        session.several = true;
                        session.hidden = hidden;
                        self.message = None;
                        return true;
                    }
                }
            }
            // T10 keeps the typed path (ruling Q2), even when a link's target went.
            Err(OpenError::Missing) => fill(T10, &[("path", &self.typed.display().to_string())]),
            Err(OpenError::LockHeld) => T11.to_owned(),
            Err(OpenError::LockFailed(e)) => with_error(T19, &path, &e),
            Err(OpenError::Read(e)) => with_error(T18, &path, &e),
            Err(OpenError::HoldsKey) => HOLDS_KEY.to_owned(),
            Err(OpenError::Unreadable) => {
                self.password.zeroize();
                T13.to_owned()
            }
        };
        self.message = Some(text);
        false
    }
}

/// Open's slow part.
pub struct OpenJob {
    svc: SaveServices,
    path: PathBuf,
    password: Password,
}

impl OpenJob {
    /// Run it.
    pub fn run(self) -> Result<OpenFile, OpenError> {
        let opened = OpenFile::open(&self.svc, &self.path, self.password)
            .and_then(OpenFile::refuse_private_key);
        // SL-8: the opened file is the last file; on this worker, not the event loop.
        if opened.is_ok() {
            last::write(&self.svc, &self.path);
        }
        opened
    }
}

// ---- the session -------------------------------------------------------------------

/// What the open item holds, which decides what a save writes and which
/// screen owns it (SL-10).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shape {
    /// A Create draft.
    Create,
    /// A Restore draft.
    Restore,
    /// A finished setup shown on Restore: never written; an edit starts a new
    /// Restore draft.
    SetupRestore,
    /// A finished setup Create made at Mint: never rewritten; a change that
    /// clears the card starts a new Create draft item (SL-11).
    SetupCreate,
}

/// What the start screen's "Create a Refugium" or "Open a Refugium from its plates" starts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NewWork {
    /// Create, at step 1.
    Create,
    /// Restore, at step 1.
    Restore,
}

/// What a close question (T32 to T35, T42 to T45) goes on to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Then {
    /// The Open dialog shows.
    Open,
    /// New work starts (FIX D4).
    New(NewWork),
}

/// The close-and-open or close-and-start question while it shows.
struct OpenQ {
    text: String,
    /// The saved form (T32, T42): the buttons are "Close and open" or "Close and start" and "Go back".
    saved: bool,
    then: Then,
}

/// The question a minted setup with no engraving recorded asks on open (SL-11 "Continuing a
/// minted setup"): T30, and what Continue needs.
struct Reopen {
    /// The item asked about.
    id: [u8; 16],
    /// Its name, for T30.
    name: String,
    /// What Continue replays.
    cont: Continuation,
    /// The question came from the list (Go back shows it again), not from a direct open.
    from_list: bool,
    /// Continue's call runs.
    busy: bool,
    /// Continue gave T31.
    failed: bool,
    /// The minted overview's refuge rows, from the item's draft.
    rows: Vec<crate::create::RefugeRow>,
    /// The Refugium row's line.
    refugium_line: String,
    /// What Check can still find in a minted file (people and refuge items).
    items: Vec<crate::create::CheckItem>,
}

/// Which of the question's buttons are enabled (FIX D6, D7).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReopenButtons {
    /// "Continue at <step>".
    pub continue_enabled: bool,
    /// "Open in Restore".
    pub restore_enabled: bool,
    /// "Go back".
    pub back_enabled: bool,
}

/// Continue's call, for a worker thread with the codec's stack. It makes no Core call.
pub struct ContinueJob {
    call: crate::create::ReplayCall,
}

impl ContinueJob {
    /// Run it with `api` (the real `api::create` in the app).
    pub fn run(self, api: &dyn CreateApi) -> ContinueDone {
        ContinueDone(run_replay(self.call, api))
    }
}

/// Continue's call, ended: for [`SaveSession::finish_continue`].
pub struct ContinueDone(ReplayDone);

/// The window's open file, its autosave state and the close-and-open question.
pub struct SaveSession {
    /// The open file; `None` while a save job holds it.
    file: Option<OpenFile>,
    /// The open item; `None` while the list shows or after Close.
    item: Option<[u8; 16]>,
    /// What the open item holds (`Create` while no item is open).
    shape: Shape,
    file_name: String,
    running: bool,
    /// The path of the file the running save job was started with.
    running_path: Option<PathBuf>,
    /// The body of the file the running save job holds, for what is read meanwhile.
    while_saving: Option<Body>,
    /// The draft the last successful save (or the open) wrote.
    last_written: Option<Zeroizing<Vec<u8>>>,
    /// The filled SL-7 text of the last save, when it failed.
    last_error: Option<String>,
    /// T20 filled, until a save succeeds or Create has no input.
    latch: Option<String>,
    /// The close-and-open question (T32 to T35) while it shows, and whether it is
    /// the saved form (T32: "Close and open" and "Go back").
    open_q: Option<OpenQ>,
    /// The list's rows while the list shows.
    list: Option<Vec<ItemRow>>,
    /// A failed Delete's text above the list, or T20 after a Delete found the file changed.
    list_message: Option<String>,
    /// The save line shows a failed Close's text.
    close_failed: bool,
    /// The draft of the last save that failed: autosave tries again only at the next change (SL-7).
    tried: Option<Zeroizing<Vec<u8>>>,
    /// Create's Mint count at the last [`SaveSession::note_create`].
    seen: u64,
    /// T24 is offered: a Mint happened with no file open and was not answered.
    mint_offer: bool,
    /// The question T30 while it shows: the file is open and no item is.
    question: Option<Reopen>,
    /// The open file holds several items: it is read only in this window (D8).
    several: bool,
    /// One of them has no row: this version cannot read it, and the line above the list says so.
    hidden: bool,
    /// What the holder is editing (session state, never saved): `Overview` writes nothing.
    focus: Focus,
    /// An overview action changed the draft and its write has not landed: the change is due.
    overview_dirty: bool,
    /// An overview action changed the draft while a save ran: it stays due after that save.
    overview_more: bool,
    /// A save inside a target wrote since the target was entered ("Saved" instead of FH-15).
    target_saved: bool,
    /// Done was pressed and waits for the saves to end.
    done_wanted: bool,
    /// The last Check's result, shown under the overview's footer.
    check: Option<overview::CheckResult>,
    /// The add dialog while it shows.
    add: Option<overview::AddDialog>,
    /// FH-28 shows under the placeholder.
    addendum: bool,
}

impl Default for SaveSession {
    fn default() -> Self {
        SaveSession::new()
    }
}

impl SaveSession {
    /// No open file.
    pub fn new() -> SaveSession {
        SaveSession {
            file: None,
            item: None,
            shape: Shape::Create,
            file_name: String::new(),
            running: false,
            running_path: None,
            while_saving: None,
            last_written: None,
            last_error: None,
            latch: None,
            open_q: None,
            list: None,
            list_message: None,
            close_failed: false,
            tried: None,
            seen: 0,
            mint_offer: false,
            question: None,
            several: false,
            hidden: false,
            focus: Focus::All,
            overview_dirty: false,
            overview_more: false,
            target_saved: false,
            done_wanted: false,
            check: None,
            add: None,
            addendum: false,
        }
    }

    /// `file` becomes the open file; `item` is the item whose draft was
    /// opened (`None`: the list shows), `shape` what it holds and `draft` the
    /// bytes the screen that owns it compares against. A file still open closes
    /// first (one open file; Save as relies on it).
    fn install(
        &mut self,
        file: OpenFile,
        item: Option<[u8; 16]>,
        draft: Zeroizing<Vec<u8>>,
        shape: Shape,
    ) {
        if let Some(mut old) = self.file.take() {
            old.close();
        }
        self.several = false;
        self.hidden = false;
        self.item = item;
        self.shape = shape;
        self.file_name = file_name_of(file.path());
        self.file = Some(file);
        self.running = false;
        self.while_saving = None;
        self.last_written = Some(draft);
        self.last_error = None;
        self.latch = None;
        self.list = None;
        self.list_message = None;
        self.close_failed = false;
        self.tried = None;
        self.mint_offer = false;
        self.question = None;
        self.reset_focus();
    }

    /// W2-V-07 for a Receive read of `card` (its strings): the warnings of the saved minted
    /// Create items of the open file (none while no file is open or a save holds it).
    pub fn receive_warnings(&self, card: &[String]) -> Vec<String> {
        self.body().map_or_else(Vec::new, |body| {
            crate::balance::receive_warnings(body, card)
        })
    }

    /// What limits Receive of `card` at refuge `refuge` by the walk of a saved Create item of
    /// the open file (spec 3.3.8); `None` while no file is open.
    pub fn receive_limit(
        &self,
        card: &[String],
        refuge: usize,
        epoch: u64,
    ) -> Option<crate::create::walk::ReceiveNote> {
        crate::balance::receive_limit(self.body()?, card, refuge, epoch)
    }

    /// What holds Receive of `card` off (E18) by the open file's saved kits record.
    pub fn receive_gate(&self, card: &[String]) -> Option<(bool, String)> {
        crate::balance::receive_gate(self.body()?, card)
    }

    /// The open file's body; while a save job holds the file, as it was before that save.
    fn body(&self) -> Option<&Body> {
        (self.file.as_ref())
            .map(OpenFile::body)
            .or(self.while_saving.as_ref())
    }

    /// The open item's record of `kind`, also while a save runs.
    pub fn held_record(&self, kind: u16) -> Option<Vec<u8>> {
        let id = self.item?;
        let item = self.body()?.items.iter().find(|i| i.id == id)?;
        let record = item.records.iter().find(|r| r.kind == kind)?;
        Some(record.data.clone())
    }

    /// Which item of which file is open, also while a save runs.
    pub fn item_key(&self) -> Option<crate::local::ItemKey> {
        Some((self.last_known_path()?, self.item?))
    }

    /// The open file's full path, `None` before a file is open (MOH A5: its folder and stem name
    /// the sitting folder).
    pub fn file_path(&self) -> Option<PathBuf> {
        self.file.as_ref().map(|f| f.path().to_path_buf())
    }

    /// The open file's path, or the path its running save job started with: Print's save dialog
    /// opens in this file's folder while a save runs.
    pub fn last_known_path(&self) -> Option<PathBuf> {
        self.file_path()
            .or_else(|| self.running.then(|| self.running_path.clone()).flatten())
    }

    /// The open file's name (the last path part), empty before a file is open.
    pub fn file_name(&self) -> &str {
        &self.file_name
    }

    /// Whether a file is open (true while a save runs).
    pub fn is_open(&self) -> bool {
        self.file.is_some() || self.running
    }

    /// Whether an item is open.
    pub fn item_open(&self) -> bool {
        self.item.is_some()
    }

    /// The save line on Create's screen; `has_input` false ends the T20 latch.
    pub fn save_line(&mut self, has_input: bool) -> SaveLine {
        self.save_line_for(false, has_input)
    }

    /// The save line on Create's screen (`restore` false) or Restore's: as
    /// [`SaveSession::save_line`], T8b when the open item is the other screen's
    /// and this one has input (SL-10); after a failed Close, its failure on
    /// either screen (SL-9).
    pub fn save_line_for(&mut self, restore: bool, has_input: bool) -> SaveLine {
        if !has_input {
            self.latch = None;
        }
        if self.is_open() {
            if has_input
                && self.item.is_some()
                && self.item_on_restore() != restore
                && !self.close_failed
            {
                return SaveLine::OtherItem;
            }
            return match &self.last_error {
                Some(t) => SaveLine::Failed(t.clone()),
                None => SaveLine::On(fill(
                    T2,
                    &[(refugium_words::saveload::FILE_NAME_2, &self.file_name)],
                )),
            };
        }
        if let Some(t) = &self.latch {
            return SaveLine::Changed(t.clone());
        }
        if has_input {
            SaveLine::NotSaved
        } else {
            SaveLine::Nothing
        }
    }

    /// The save line of the screen (`on_restore`), both screens' work counting (D6, D8): T39,
    /// T39R or T40 when the work cannot go into the open file; T46 for a file that holds
    /// several items while nothing is due; else as [`SaveSession::save_line_for`].
    pub fn save_line_with(
        &mut self,
        on_restore: bool,
        create: &CreateModel,
        restore: &RestoreModel,
    ) -> SaveLine {
        if let Some(text) = self.new_file_needed(create, restore) {
            return SaveLine::Failed(text);
        }
        if self.several && self.is_open() && self.last_error.is_none() && !self.close_failed {
            return SaveLine::Failed(fill(
                T46,
                &[(refugium_words::saveload::FILE_NAME_3, &self.file_name)],
            ));
        }
        if let Some(line) = self.target_line(create) {
            return line;
        }
        let has_input = if on_restore {
            restore.has_input()
        } else {
            create.has_input()
        };
        self.save_line_for(on_restore, has_input)
    }

    /// Whether the open item is Restore's: a Restore draft, or a finished setup
    /// opened on Restore.
    pub fn item_on_restore(&self) -> bool {
        self.item.is_some() && matches!(self.shape, Shape::Restore | Shape::SetupRestore)
    }

    /// Whether the open item is a finished setup shown on Restore (SP-4 item 2).
    pub fn item_is_setup_on_restore(&self) -> bool {
        self.item.is_some() && self.shape == Shape::SetupRestore
    }

    /// Whether `draft` is not yet written.
    pub fn is_due(&self, draft: &[u8]) -> bool {
        self.is_open() && self.last_written.as_deref().map(Vec::as_slice) != Some(draft)
    }

    /// Whether the autosave should save `draft`: it is due and is not the draft
    /// whose save last failed (SL-7: autosave tries again at the next change).
    pub fn autosave_due(&self, draft: &[u8]) -> bool {
        self.is_due(draft) && self.tried.as_deref().map(Vec::as_slice) != Some(draft)
    }

    /// Start a save; `None` with no open file or while a save runs. With a
    /// file open and no item, the job adds a new item (SL-9); it is `None`
    /// until `draft` differs from what Create last held with no item.
    pub fn begin_save(&mut self, draft: Vec<u8>) -> Option<SaveJob> {
        // D1 and D8: no item open, or a file that holds several items, writes nothing.
        let item = self.item?;
        if self.running || self.several {
            return None;
        }
        self.start(Action::Save(item), Zeroizing::new(draft), Vec::new())
    }

    /// The save due on either screen, with the bytes it will leave as the
    /// written state and the Restore records it writes (SL-9, SL-10): the open
    /// item's own screen only; with no item open, Create's work first, then
    /// Restore's, each as a new item.
    fn pending(
        &self,
        create: &CreateModel,
        restore: &RestoreModel,
    ) -> Option<(Action, Zeroizing<Vec<u8>>, Vec<Record>)> {
        // The one choke point of the write gate: nothing is due on the overview.
        if self.write_blocked() {
            return None;
        }
        self.pending_raw(create, restore)
    }

    /// [`SaveSession::pending`] without the overview's gate: the explicit overview actions use it.
    fn pending_raw(
        &self,
        create: &CreateModel,
        restore: &RestoreModel,
    ) -> Option<(Action, Zeroizing<Vec<u8>>, Vec<Record>)> {
        if !self.is_open() {
            return None;
        }
        let differs = |bytes: &[u8]| self.last_written.as_deref().map(Vec::as_slice) != Some(bytes);
        // A Minted card: Create's work is a finished setup now (SL-11).
        let setup = setup_work(create);
        match (self.item, self.shape) {
            (Some(id), Shape::Create) => {
                if let Some((set_id, bytes, records)) = setup {
                    return Some((Action::FinishCreate(id, set_id), bytes, records));
                }
                let draft = Zeroizing::new(create.to_draft());
                differs(&draft).then_some((Action::Save(id), draft, Vec::new()))
            }
            (Some(id), Shape::SetupCreate) => {
                if let Some((set_id, bytes, records)) = setup {
                    // The same card with another step, walk or kit record: only those are written.
                    let held = self.last_written.as_deref().map(Vec::as_slice);
                    if held.is_some_and(|h| stamp_card(h) == stamp_card(&bytes)) {
                        let record: Vec<Record> = records
                            .into_iter()
                            .filter(|r| {
                                [
                                    KIND_STEP_RECORD,
                                    super::format::KIND_WALK_INPUT,
                                    super::format::KIND_WALK_RECORD,
                                    super::format::KIND_BACKUP_STATUS,
                                    super::format::KIND_WALLET_STATE,
                                ]
                                .contains(&r.kind)
                            })
                            .collect();
                        return differs(&bytes).then_some((
                            Action::SaveStepRecord(id),
                            bytes,
                            record,
                        ));
                    }
                    return differs(&bytes).then_some((Action::AddSetup(set_id), bytes, records));
                }
                // The card was cleared: the work after it is a new Create draft.
                create
                    .has_input()
                    .then(|| (Action::Add, Zeroizing::new(create.to_draft()), Vec::new()))
            }
            (Some(id), Shape::Restore) => {
                let records = restore.to_draft();
                let bytes = records_bytes(&records, true);
                differs(&bytes).then_some((Action::SaveRestore(id), bytes, records))
            }
            (Some(id), Shape::SetupRestore) => {
                let records = restore.to_draft();
                let plain = records_bytes(&records, false);
                if !differs(&plain) {
                    return None;
                }
                // D7: the same card and digest as the item: the plates and seat checks go
                // into the item. A different card or digest is a different Refugium (D6).
                let same_card = self
                    .last_written
                    .as_deref()
                    .is_some_and(|held| card_part(held) == card_part(&plain));
                if same_card {
                    let inputs = records
                        .into_iter()
                        .filter(|r| {
                            r.kind == KIND_PLATE
                                || r.kind == KIND_SEAT_CHECK
                                || r.kind == super::format::KIND_WALLET_STATE
                        })
                        .collect();
                    Some((Action::SaveInputs(id), plain, inputs))
                } else {
                    let bytes = records_bytes(&records, true);
                    Some((Action::AddRestore, bytes, records))
                }
            }
            // D1: no work is written while no item is open (the list, T30 and T31 show).
            (None, _) => None,
        }
    }

    /// FIX D6 and D8: the text (T39, T39R or T40) saying why the work the screens hold cannot
    /// go into the open file; `None` when it can, or nothing is due. Filled with the file name.
    pub fn new_file_needed(&self, create: &CreateModel, restore: &RestoreModel) -> Option<String> {
        self.item?;
        let (action, _, _) = self.pending(create, restore)?;
        self.blocked(&action)
    }

    /// What Save as writes as the new file's one item while the work is the open item's (FIX
    /// D5 a): the item as the next save would leave it (kind and every record byte for byte,
    /// computed in memory, nothing written), the shape it holds and the bytes its screen
    /// compares against. `None` with no file or item.
    fn save_as_item(&self, create: &CreateModel, restore: &RestoreModel) -> Option<SaveAsItem> {
        let file = self.file.as_ref()?;
        let id = self.item?;
        if let Some((action, draft, records)) = self.writable(create, restore) {
            let item = match plan(&action, file, &draft, records) {
                Write::Rewrite(item, kind, records) => file.preview_save(item, kind, &records)?,
                Write::Inputs(item, records) => file.preview_inputs(item, &records)?,
                Write::Add(..) | Write::Delete(..) | Write::Kits(..) => return None,
            };
            return Some((item.kind, item.records, action.shape(self.shape), draft));
        }
        let item = file.body().items.iter().find(|i| i.id == id)?;
        Some((
            item.kind,
            item.records.clone(),
            self.shape,
            self.last_written.clone()?,
        ))
    }

    /// The text of `action` when the open file cannot take it.
    fn blocked(&self, action: &Action) -> Option<String> {
        let text = if self.several {
            T40
        } else {
            match action {
                Action::Add | Action::AddSetup(_) => T39,
                Action::AddRestore => T39_RESTORE,
                _ => return None,
            }
        };
        Some(fill(
            text,
            &[(refugium_words::saveload::FILE_NAME_4, &self.file_name)],
        ))
    }

    /// [`SaveSession::pending`] without the work the file cannot take.
    fn writable(
        &self,
        create: &CreateModel,
        restore: &RestoreModel,
    ) -> Option<(Action, Zeroizing<Vec<u8>>, Vec<Record>)> {
        self.pending(create, restore)
            .filter(|(action, _, _)| self.blocked(action).is_none())
    }

    /// Whether the autosave should save: either screen's work is due and is not
    /// what the last failed save tried (SL-7).
    pub fn autosave_due_with(&self, create: &CreateModel, restore: &RestoreModel) -> bool {
        self.writable(create, restore).is_some_and(|(_, bytes, _)| {
            self.tried.as_deref().map(Vec::as_slice) != Some(&bytes[..])
        })
    }

    /// Whether a save is due on either screen (a failed one included).
    pub fn is_due_with(&self, create: &CreateModel, restore: &RestoreModel) -> bool {
        self.pending(create, restore).is_some()
    }

    /// Whether the last save failed: the save line holds its text.
    pub fn save_failed(&self) -> bool {
        self.last_error.is_some()
    }

    /// Start the save that is due on either screen; `None` when nothing is due,
    /// no file is open or a save runs. With nothing due after a failed save of
    /// a Restore draft (a finishing save included), it lets
    /// [`SaveSession::begin_finish`] try the finishing save again (SL-7: the
    /// next Save).
    pub fn begin_save_with(
        &mut self,
        create: &CreateModel,
        restore: &RestoreModel,
    ) -> Option<SaveJob> {
        if self.running {
            return None;
        }
        let Some((action, draft, records)) = self.writable(create, restore) else {
            // SL-7: after a failed Restore save, a Save lets begin_finish try again.
            if self.last_error.is_some() && self.shape == Shape::Restore {
                self.tried = None;
            }
            return None;
        };
        self.start(action, draft, records)
    }

    /// Start the save that finishes the open Restore draft as a setup named for
    /// `set_id` (SL-10), with `restore`'s inputs; `None` unless a Restore draft
    /// is open and no save runs or failed with these inputs.
    pub fn begin_finish(&mut self, restore: &RestoreModel, set_id: &str) -> Option<SaveJob> {
        let (Some(id), Shape::Restore) = (self.item, self.shape) else {
            return None;
        };
        if self.several {
            return None;
        }
        let records = restore.to_draft();
        let bytes = records_bytes(&records, false);
        if self.running || self.tried.as_deref().map(Vec::as_slice) == Some(&bytes[..]) {
            return None;
        }
        self.start(Action::Finish(id, set_id.to_owned()), bytes, records)
    }

    /// Start the save that makes a Minted card a finished setup at once
    /// (SL-11); `None` when none is due: no file is open, a save runs, the
    /// card is already written, a Restore item is open (D-17: the Minted work
    /// waits for Close) or the same save failed (SL-7: the next change tries
    /// again).
    pub fn begin_minted(
        &mut self,
        create: &CreateModel,
        restore: &RestoreModel,
    ) -> Option<SaveJob> {
        if self.running {
            return None;
        }
        // Done was pressed while the Mint ran: the overview shows, and the card is written still.
        if self.overview_shown() && self.question.is_none() && create.minted().is_some() {
            self.overview_dirty = true;
        }
        let (action, bytes, records) = self.writable(create, restore)?;
        let setup = matches!(action, Action::FinishCreate(..) | Action::AddSetup(_));
        if !setup || self.tried.as_deref().map(Vec::as_slice) == Some(&bytes[..]) {
            return None;
        }
        self.start(action, bytes, records)
    }

    /// T23, the warning above Mint, while no file is open (SL-11).
    pub fn mint_warning(&self) -> Option<&'static str> {
        (!self.is_open()).then_some(T23)
    }

    /// Note Create's Mint count after a redraw: a new Mint with no file open
    /// offers T24 (SL-11).
    pub fn note_create(&mut self, create: &CreateModel) {
        let minted = create.mints_minted();
        if minted != self.seen {
            self.seen = minted;
            self.mint_offer = create.minted().is_some() && !self.is_open();
        }
    }

    /// T24, while it is offered (SL-11).
    pub fn mint_question(&self, create: &CreateModel) -> Option<&'static str> {
        (self.mint_offer && !self.is_open() && create.minted().is_some()).then_some(T24)
    }

    /// T24's Not now: the question closes; the close question stays armed.
    pub fn mint_not_now(&mut self) {
        self.mint_offer = false;
    }

    /// Whether the open file holds `create`'s Minted card as a finished setup:
    /// nothing failed and the open item last wrote this card (its key, kit notes
    /// left out: they may be an earlier Mint's, SL-E31).
    fn card_held(&self, create: &CreateModel) -> bool {
        self.is_open()
            && self.last_error.is_none()
            && self.item.is_some()
            && self.shape == Shape::SetupCreate
            && setup_work(create).is_some_and(|(_, key, _)| {
                self.last_written
                    .as_deref()
                    .is_some_and(|h| stamp_card(h) == stamp_card(&key))
            })
    }

    /// Hand the open file to a job doing `action`.
    fn start(
        &mut self,
        action: Action,
        draft: Zeroizing<Vec<u8>>,
        records: Vec<Record>,
    ) -> Option<SaveJob> {
        let file = self.file.take()?;
        self.running_path = Some(file.path().to_path_buf());
        self.while_saving = Some(file.body().clone());
        self.running = true;
        self.close_failed = false;
        Some(SaveJob {
            file,
            action,
            draft,
            records,
        })
    }

    /// Start the write of `record` as the open item's kits record; `None` with no open item,
    /// while a save runs, or when the file holds more than one Refugium.
    pub fn begin_kits(&mut self, record: Vec<u8>) -> Option<SaveJob> {
        self.begin_record(KIND_KITS, record)
    }

    /// Start the write of `data` as the open item's record of `kind`, one of
    /// [`super::file::OWN_KINDS`]; `None` as at [`SaveSession::begin_kits`]. Its result goes to
    /// [`SaveSession::finish_kits`].
    pub fn begin_record(&mut self, kind: u16, data: Vec<u8>) -> Option<SaveJob> {
        let item = self.item?;
        if self.running || self.several {
            return None;
        }
        let tier = if kind == KIND_KITS { 2 } else { 1 };
        let record = Record { kind, tier, data };
        self.start(Action::SaveKits(item), Zeroizing::default(), vec![record])
    }

    /// A kits save's result; `Err` holds the save's text, and the move it wrote did not happen.
    /// It changes no other save state, so other work stays due. A file changed by another
    /// window closes as at any save ([`SaveSession::finish_save`]).
    pub fn finish_kits(&mut self, done: SaveDone) -> Result<(), String> {
        let path = done.file.path().to_path_buf();
        self.while_saving = None;
        let failure = match done.result {
            Ok(_) => {
                self.running = false;
                self.file = Some(done.file);
                return Ok(());
            }
            Err(SaveError::Changed) => {
                self.finish_save(done);
                return Err(self.latch.clone().unwrap_or_default());
            }
            Err(SaveError::Full) => T21.to_owned(),
            Err(SaveError::Read(ref e)) => with_error(T18, &path, e),
            Err(SaveError::Write(ref e)) => with_error(T17, &path, e),
            Err(SaveError::TmpInTheWay(_)) => in_the_way_as(T17B, &path),
            Err(SaveError::HoldsKey) => SAVE_HOLDS_KEY.to_owned(),
        };
        self.running = false;
        self.file = Some(done.file);
        Err(failure)
    }

    /// The open item's records, for the Kits page; `None` with no open item, or while a save holds
    /// the file.
    pub fn kits_records(&self) -> Option<Vec<Record>> {
        let item = self.item?;
        if self.running {
            return None;
        }
        let items = &self.file.as_ref()?.body().items;
        let found = items.iter().find(|i| i.id == item)?;
        Some(found.records.clone())
    }

    /// A save's result (also a Delete's).
    pub fn finish_save(&mut self, done: SaveDone) {
        let SaveDone {
            mut file,
            draft,
            action,
            result,
        } = done;
        self.running = false;
        self.while_saving = None;
        self.close_failed = false;
        let path = file.path().to_path_buf();
        let shape = action.shape(self.shape);
        let deleting = matches!(action, Action::Delete(..));
        let failure = match result {
            Ok(id) => {
                if deleting {
                    self.list = Some(items::rows(file.body(), file.clock()));
                    self.list_message = None;
                } else {
                    self.item = Some(id);
                    self.shape = shape;
                    self.last_written = Some(draft);
                    self.last_error = None;
                    self.tried = None;
                    // An overview action's own write keeps FH-15 ("Editing <name>.").
                    self.target_saved = self.target_saved || !self.overview_dirty;
                    self.overview_dirty = std::mem::take(&mut self.overview_more);
                    // Section 4: Mint -> All (the setup is minted; steps 6-10 continue).
                    if shape == Shape::SetupCreate {
                        self.focus = Focus::All;
                        self.done_wanted = false;
                        self.target_saved = false;
                    }
                }
                self.file = Some(file);
                return;
            }
            Err(SaveError::Changed) => {
                file.close();
                drop(file);
                // SL-E28: a Delete's text asks for a Delete, not a save.
                let changed = if deleting { T20B } else { T20 };
                let text = fill(
                    changed,
                    &[(refugium_words::saveload::FILE_NAME_5, &file_name_of(&path))],
                );
                self.item = None;
                self.last_error = None;
                self.last_written = None;
                if deleting {
                    // SL-E24a: the list closes; T20b shows on the start screen.
                    self.list = None;
                    self.list_message = Some(text);
                } else {
                    self.latch = Some(text);
                }
                return;
            }
            Err(SaveError::Full) => T21.to_owned(),
            Err(SaveError::Read(e)) => with_error(T18, &path, &e),
            Err(SaveError::Write(e)) => with_error(T17, &path, &e),
            Err(SaveError::TmpInTheWay(_)) => {
                in_the_way_as(if deleting { T17C } else { T17B }, &path)
            }
            Err(SaveError::HoldsKey) => SAVE_HOLDS_KEY.to_owned(),
        };
        if deleting {
            self.list_message = Some(failure);
        } else {
            self.last_error = Some(failure);
            self.tried = Some(draft);
        }
        self.file = Some(file);
    }

    /// Close: release the lock and zeroize K1.
    pub fn close(&mut self) {
        if let Some(mut file) = self.file.take() {
            file.close();
        }
        self.running = false;
        self.while_saving = None;
        self.item = None;
        self.shape = Shape::Create;
        self.last_written = None;
        self.last_error = None;
        self.list = None;
        self.list_message = None;
        self.close_failed = false;
        self.question = None;
        self.open_q = None;
        self.several = false;
        self.hidden = false;
        self.reset_focus();
    }

    /// Press "Open saved work": the dialog (no file open and no input), or
    /// `None` with the close-and-open question in [`SaveSession::open_question`]
    /// (a file open with an item open, or input on Create or Restore), or, with a
    /// file open and nothing else open, the file's list in [`SaveSession::list`]
    /// (no password asked). The caller first ends a running save and writes any
    /// due save.
    pub fn press_open(&mut self, svc: &SaveServices, create: &CreateModel) -> Option<OpenDialog> {
        self.press_open_with(svc, create, &RestoreModel::new())
    }

    /// As [`SaveSession::press_open`], Restore's input counting too (SL-10).
    pub fn press_open_with(
        &mut self,
        svc: &SaveServices,
        create: &CreateModel,
        restore: &RestoreModel,
    ) -> Option<OpenDialog> {
        if self.question.is_some() || self.open_q.is_some() {
            return None;
        }
        let input = create.has_input() || restore.has_input();
        if !self.is_open() && !input {
            return Some(OpenDialog::new(svc));
        }
        if self.item.is_some() || input {
            self.ask(create, restore, Then::Open);
            return None;
        }
        if let Some(file) = &self.file {
            self.list = Some(items::rows(file.body(), file.clock()));
            self.list_message = None;
        }
        None
    }

    /// The close-and-open (`Then::Open`) or close-and-start question for what the screens hold.
    fn ask(&mut self, create: &CreateModel, restore: &RestoreModel, then: Then) {
        let new = matches!(then, Then::New(_));
        let (text, saved) = match close_question_with(create, restore, self) {
            Some(lost) => (
                if new {
                    new_form_of(lost)
                } else {
                    open_form_of(lost)
                }
                .to_owned(),
                false,
            ),
            None if self.is_due_with(create, restore) => {
                let form = match (new, create.has_input()) {
                    (false, true) => T33,
                    (false, false) => T33_RESTORE,
                    (true, true) => T43,
                    (true, false) => T43_RESTORE,
                };
                (form.to_owned(), false)
            }
            None => (
                fill(
                    if new { T42 } else { T32 },
                    &[(refugium_words::saveload::FILE_NAME_6, &self.file_name)],
                ),
                true,
            ),
        };
        self.open_q = Some(OpenQ { text, saved, then });
    }

    /// Press "Create a Refugium" or "Open a Refugium from its plates" on the start screen
    /// (FIX D4). `true`: nothing is held, start `what` now. `false`: the New question shows in
    /// [`SaveSession::open_question`] (T42 to T45); the caller first ends a running save and
    /// writes any due save.
    pub fn press_new(
        &mut self,
        create: &CreateModel,
        restore: &RestoreModel,
        what: NewWork,
    ) -> bool {
        if self.question.is_some() || self.open_q.is_some() {
            return false;
        }
        if !holds_work(create, restore, self) {
            return true;
        }
        self.ask(create, restore, Then::New(what));
        false
    }

    /// What the question that shows does after its buttons (FIX D4).
    pub fn open_question_then(&self) -> Option<Then> {
        self.open_q.as_ref().map(|q| q.then)
    }

    /// The close-and-open or close-and-start question's text (T32 to T35, T42 to T45), while it
    /// shows.
    pub fn open_question(&self) -> Option<&str> {
        self.open_q.as_ref().map(|q| q.text.as_str())
    }

    /// The line under Restore's card field when another card was typed over the open file's
    /// Refugium: that one's birth, name and devices are off the screen, and the file still has
    /// them. `None` where the file holds a draft, which each save replaces.
    pub fn another_card_line(&self, restore: &RestoreModel) -> Option<String> {
        if !self.is_open() || self.item.is_none() || self.shape != Shape::SetupRestore {
            return None;
        }
        let name = restore.left_name().filter(|_| !restore.held())?;
        let name = if name.is_empty() {
            &self.file_name
        } else {
            name
        };
        Some(refugium_words::restore::another_card_open_the_file_again(
            name,
        ))
    }

    /// [`Self::open_question`] while a Mint runs for Create's work: T32M says that opening another
    /// wallet stops the Mint, T42M that starting a new one does. The question stands without it
    /// once the Mint has ended.
    pub fn open_question_minting(&self, create: &CreateModel) -> Option<String> {
        let q = self.open_q.as_ref()?;
        let says = match q.then {
            Then::Open => T32M,
            Then::New(_) => T42M,
        };
        Some(format!("{} {}", self.minting(says, create), q.text))
    }

    /// `says` with the name of the work Create's Mint runs for: the open file's, or the name the
    /// work would have in one when no file holds it.
    fn minting(&self, says: &str, create: &CreateModel) -> String {
        let name = if self.is_open() && !self.item_on_restore() {
            self.file_name.clone()
        } else {
            items::create_entry(&create.to_draft())
        };
        fill(says, &[("name", &name)])
    }

    /// Whether the question that shows no longer tells what its buttons lose, because a job ended
    /// under it (a Mint gave a card, say): it is asked again, with what is lost now, and nothing
    /// may end on the press.
    pub fn open_question_asked_again(
        &mut self,
        create: &CreateModel,
        restore: &RestoreModel,
    ) -> bool {
        let Some(q) = self.open_q.take() else {
            return false;
        };
        self.ask(create, restore, q.then);
        if self
            .open_q
            .as_ref()
            .is_some_and(|now| !now.saved && now.text != q.text)
        {
            return true;
        }
        self.open_q = Some(q);
        false
    }

    /// Whether the question is the saved form, T32 or T42 (buttons "Close and open" or "Close
    /// and start", and "Go back").
    pub fn open_question_saved(&self) -> bool {
        self.open_q.as_ref().is_some_and(|q| q.saved)
    }

    /// The question's "Go back": nothing ends.
    pub fn open_question_back(&mut self) {
        self.open_q = None;
    }

    /// The question's "Close and open" (T32) or "Close without saving" (T33 to T35),
    /// and the end of its "Save": Create and Restore start afresh, nothing more is
    /// written, the open file closes (lock released, K1 zeroized) and the Open
    /// dialog is returned. `None` while no question shows or a save runs.
    pub fn close_and_open(
        &mut self,
        svc: &SaveServices,
        create: &mut CreateModel,
        restore: &mut RestoreModel,
    ) -> Option<OpenDialog> {
        if self.open_q.as_ref().is_none_or(|q| q.then != Then::Open) || self.running {
            return None;
        }
        *create = CreateModel::new();
        restore.clear();
        self.close();
        Some(OpenDialog::new(svc))
    }

    /// The New question's "Close and start" (T42) or "Close without saving" (T43 to T45), and
    /// the end of its "Save": Create and Restore start afresh, nothing more is written, the
    /// open file closes (lock released, K1 zeroized) and what starts is returned. `None` while
    /// no New question shows or a save runs.
    pub fn close_and_start(
        &mut self,
        create: &mut CreateModel,
        restore: &mut RestoreModel,
    ) -> Option<NewWork> {
        let Some(OpenQ {
            then: Then::New(what),
            ..
        }) = self.open_q
        else {
            return None;
        };
        if self.running {
            return None;
        }
        *create = CreateModel::new();
        restore.clear();
        self.close();
        Some(what)
    }

    /// T41 above the list of a file that holds several items (FIX D8), while the list shows; T41H
    /// in its place when one of them is saved work that this version cannot read.
    pub fn list_intro(&self) -> Option<String> {
        (self.several && self.list.is_some()).then(|| {
            fill(
                if self.hidden { T41H } else { T41 },
                &[(refugium_words::saveload::FILE_NAME_7, &self.file_name)],
            )
        })
    }

    /// Whether the open file holds several items and is read only in this window (FIX D8).
    pub fn is_read_only(&self) -> bool {
        self.several && self.is_open()
    }

    /// T38, the Save as dialog's first line, filled with the open file's name.
    pub fn save_as_intro(&self) -> String {
        fill(
            T38,
            &[(refugium_words::saveload::FILE_NAME_8, &self.file_name)],
        )
    }

    /// Leaving the start screen clears a closed list's T20.
    pub fn leave_start(&mut self) {
        if self.list.is_none() {
            self.list_message = None;
        }
    }

    /// The list's rows while the list shows.
    pub fn list(&self) -> Option<&[ItemRow]> {
        self.list.as_deref()
    }

    /// The text above the list's rows: a failed Delete's failure; after a
    /// Delete found the file changed (the list closed), T20 on the start screen.
    pub fn list_message(&self) -> Option<&str> {
        self.list_message.as_deref()
    }

    /// The list's Open on row `index`: `true` when that item's draft is in
    /// Create, its item open and the list gone. A Restore row is refused here.
    pub fn open_item(&mut self, index: usize, create: &mut CreateModel) -> bool {
        self.open_row(index, create, None)
    }

    /// As [`SaveSession::open_item`], a Restore draft or finished setup loading
    /// into `restore` (SL-10).
    pub fn open_item_with(
        &mut self,
        index: usize,
        create: &mut CreateModel,
        restore: &mut RestoreModel,
    ) -> bool {
        self.open_row(index, create, Some(restore))
    }

    fn open_row(
        &mut self,
        index: usize,
        create: &mut CreateModel,
        restore: Option<&mut RestoreModel>,
    ) -> bool {
        let Some(id) = self.list.as_ref().and_then(|l| l.get(index)).map(|r| r.id) else {
            return false;
        };
        let Some(file) = self.file.as_ref() else {
            return false;
        };
        let (shape, bytes) = match load_item(file, id, create, restore) {
            Some(Loaded::Item(shape, bytes)) => (shape, bytes),
            Some(Loaded::Ask(question)) => {
                // A minted setup with no engraving recorded asks first (SL-11).
                self.question = Some(Reopen {
                    from_list: true,
                    ..*question
                });
                self.list = None;
                self.list_message = None;
                self.land_on_overview();
                return false;
            }
            Some(Loaded::Unread(text)) => {
                self.list_message = Some(text);
                return false;
            }
            None => return false,
        };
        self.item = Some(id);
        self.shape = shape;
        self.last_written = Some(bytes);
        self.last_error = None;
        self.list = None;
        self.list_message = None;
        self.land_on_overview();
        true
    }

    // ---- the question on opening a minted setup (SL-11 "Continuing a minted setup") ----------

    /// T30 filled with the item's name, while the question shows.
    pub fn reopen_question(&self) -> Option<String> {
        let q = self.question.as_ref()?;
        Some(fill(T30, &[("name", &q.name), ("step", q.cont.title)]))
    }

    /// The question's first button: "Continue at <step>", the step Continue opens ("Plate plan"
    /// for a preset, "Backup kits" for Build my own), while the question shows.
    pub fn reopen_continue_label(&self) -> Option<String> {
        let q = self.question.as_ref()?;
        Some(refugium_words::saveload::continue_at(q.cont.title))
    }

    /// The question's message line: T12 while Continue runs, T31 after it failed.
    pub fn reopen_message(&self) -> Option<&'static str> {
        let q = self.question.as_ref()?;
        if q.busy {
            Some(T12)
        } else if q.failed {
            Some(T31)
        } else {
            None
        }
    }

    /// Which buttons of the question are enabled: all three, none while Continue runs, and
    /// not Continue after it failed.
    pub fn reopen_buttons(&self) -> ReopenButtons {
        let (busy, failed) = self
            .question
            .as_ref()
            .map_or((true, false), |q| (q.busy, q.failed));
        ReopenButtons {
            continue_enabled: !busy && !failed,
            restore_enabled: !busy,
            back_enabled: !busy,
        }
    }

    /// "Continue at <step>": the call that makes the card again, or `None` while no question
    /// shows, a call runs or Continue failed. The question's message line reads T12 until
    /// [`SaveSession::finish_continue`].
    pub fn press_continue(&mut self) -> Option<ContinueJob> {
        let q = self.question.as_mut()?;
        if q.busy || q.failed {
            return None;
        }
        match CreateModel::replay_call(&q.cont.draft, &q.cont.replay) {
            Some(call) => {
                q.busy = true;
                Some(ContinueJob { call })
            }
            None => {
                q.failed = true;
                None
            }
        }
    }

    /// Continue's thread could not start: its buttons come back, a press tries again.
    pub fn abandon_continue(&mut self) {
        if let Some(q) = self.question.as_mut() {
            q.busy = false;
        }
    }

    /// Continue's call ended: Create shows the card on the step after Check and mint and the
    /// finished setup is the open item, with nothing to write; or the call gave another card
    /// and T31 shows, with Create as it was.
    pub fn finish_continue(&mut self, done: ContinueDone, create: &mut CreateModel) {
        let Some(q) = self.question.as_mut() else {
            return;
        };
        q.busy = false;
        let made = create
            .replayed(
                &q.cont.draft,
                &q.cont.replay,
                done.0,
                &q.cont.card_text,
                &q.cont.digest,
                &q.cont.kit_notes,
            )
            .and_then(|mut m| {
                if let Some((input, record)) = &q.cont.walk {
                    let _ = m.resume_walk(input, record);
                }
                m.resume_a8_records(q.cont.backup_status.clone(), q.cont.wallet_state.clone());
                let _ = m.open_step(q.cont.step);
                let key = setup_work(&m)?.1;
                Some((m, key))
            });
        let Some((model, key)) = made else {
            q.failed = true;
            return;
        };
        let id = q.id;
        *create = model;
        self.question = None;
        self.item = Some(id);
        self.shape = Shape::SetupCreate;
        self.last_written = Some(key);
        self.last_error = None;
        self.reset_focus();
    }

    /// "Open in Restore": the item opens as a finished setup does in Restore (SL-10); `false`
    /// while no question shows or Continue runs.
    pub fn open_in_restore(&mut self, restore: &mut RestoreModel) -> bool {
        let Some(q) = self.question.as_ref().filter(|q| !q.busy) else {
            return false;
        };
        let id = q.id;
        let Some(file) = self.file.as_ref() else {
            return false;
        };
        let Some(item) = file.body().items.iter().find(|i| i.id == id) else {
            return false;
        };
        if !restore.from_setup(&item.records) {
            return false;
        }
        self.question = None;
        self.item = Some(id);
        self.shape = Shape::SetupRestore;
        self.last_written = Some(records_bytes(&restore.to_draft(), false));
        self.last_error = None;
        self.reset_focus();
        true
    }

    /// "Go back": from the list, the list shows again and the file stays open; from a direct
    /// open, the file closes. Nothing while Continue runs.
    pub fn reopen_go_back(&mut self) {
        let Some(q) = self.question.as_ref().filter(|q| !q.busy) else {
            return;
        };
        if !q.from_list {
            self.close();
            return;
        }
        self.question = None;
        if let Some(file) = &self.file {
            self.list = Some(items::rows(file.body(), file.clock()));
            self.list_message = None;
        }
    }

    /// T22 filled with row `index`'s name; `None` for a row without Delete.
    pub fn delete_question(&self, index: usize) -> Option<String> {
        if self.running {
            return None;
        }
        let row = self.list.as_ref()?.get(index)?;
        row.deletable.then(|| fill(T22, &[("name", &row.name)]))
    }

    /// T22's Delete: the job that removes row `index`'s item; its result goes
    /// to [`SaveSession::finish_save`]. `None` while a save runs or for a row
    /// without Delete.
    pub fn delete_item(&mut self, index: usize) -> Option<SaveJob> {
        if self.running {
            return None;
        }
        let row = self.list.as_ref()?.get(index)?;
        if !row.deletable {
            return None;
        }
        let id = row.id;
        let file = self.file.as_ref()?;
        let at = items::place_of_row(file.body(), file.clock(), index)?;
        self.start(Action::Delete(at, id), Zeroizing::default(), Vec::new())
    }

    /// The list's Go back: as [`SaveSession::close`].
    pub fn list_go_back(&mut self) {
        if self.running {
            return;
        }
        self.close();
    }

    /// The list's Open another file: as [`SaveSession::list_go_back`], the file
    /// closes (lock released, K1 zeroized; no item is open, so nothing is lost),
    /// and the Open dialog is returned. `None` while a save runs.
    pub fn list_open_another(&mut self, svc: &SaveServices) -> Option<OpenDialog> {
        if self.running {
            return None;
        }
        self.close();
        Some(OpenDialog::new(svc))
    }

    /// The header Close: nothing due, the item ends and its screen is a fresh
    /// start; else the save to run first (the caller first ends a running
    /// save, as for [`SaveSession::close`]).
    pub fn press_close(&mut self, create: &mut CreateModel) -> Closing {
        self.press_close_with(create, &mut RestoreModel::new())
    }

    /// As [`SaveSession::press_close`], with Restore's model: the screen that
    /// owns the open item starts afresh and the file closes (lock released, K1 zeroized);
    /// work the file cannot take is asked about, never dropped (D3).
    pub fn press_close_with(
        &mut self,
        create: &mut CreateModel,
        restore: &mut RestoreModel,
    ) -> Closing {
        if self.new_file_needed(create, restore).is_some() {
            // D3: work the file cannot take (D6, D8) is asked about, never dropped.
            return Closing::Asks;
        }
        if let Some((action, draft, records)) = self.pending(create, restore)
            && let Some(job) = self.start(action, draft, records)
        {
            return Closing::Save(job);
        }
        self.end_item(create, restore);
        // D3: Close closes the file too.
        self.close();
        Closing::Ended
    }

    /// The Close's save ended: `true` when it wrote and the item ended; `false`
    /// when it failed (the save line holds the failure, Create is unchanged and
    /// [`SaveSession::close_failed`] is true).
    pub fn finish_close(&mut self, done: SaveDone, create: &mut CreateModel) -> bool {
        self.finish_close_with(done, create, &mut RestoreModel::new())
    }

    /// As [`SaveSession::finish_close`], with Restore's model.
    pub fn finish_close_with(
        &mut self,
        done: SaveDone,
        create: &mut CreateModel,
        restore: &mut RestoreModel,
    ) -> bool {
        let wrote = done.result.is_ok();
        self.finish_save(done);
        if !wrote {
            self.close_failed = self.file.is_some();
            return false;
        }
        if self.pending(create, restore).is_some() {
            // The screen changed while the save ran: the caller runs Close again.
            return false;
        }
        self.end_item(create, restore);
        self.close();
        true
    }

    /// The save line shows a failed Close's text: "Close without saving" shows.
    pub fn close_failed(&self) -> bool {
        self.close_failed
    }

    /// "Close without saving": the item ends as for Close, nothing is written,
    /// the file closes (lock released, K1 zeroized).
    pub fn close_without_saving(&mut self, create: &mut CreateModel) {
        self.close_without_saving_with(create, &mut RestoreModel::new());
    }

    /// As [`SaveSession::close_without_saving`], with Restore's model.
    pub fn close_without_saving_with(
        &mut self,
        create: &mut CreateModel,
        restore: &mut RestoreModel,
    ) {
        if !self.close_failed || self.running {
            return;
        }
        self.end_item(create, restore);
        self.close();
    }

    /// A failed header Close's question, "Close without saving" (SL-9): the item ends as for
    /// Close, nothing is written, the file closes (lock released, K1 zeroized). Not while a save runs, nor with no
    /// item open.
    pub fn end_item_without_saving(
        &mut self,
        create: &mut CreateModel,
        restore: &mut RestoreModel,
    ) {
        if self.running || self.item.is_none() {
            return;
        }
        self.end_item(create, restore);
        self.close();
    }

    /// The open item ends: its screen is a fresh start, which the file holds.
    /// The other screen's work, if any, is now due as a new item.
    fn end_item(&mut self, create: &mut CreateModel, restore: &mut RestoreModel) {
        // The window leaves this Refugium: what Create's finish held goes (SP-4 item 3).
        restore.release_held();
        if self.item_on_restore() {
            restore.clear();
        } else {
            *create = CreateModel::new();
        }
        self.item = None;
        self.shape = Shape::Create;
        self.last_written = Some(Zeroizing::new(CreateModel::new().to_draft()));
        self.last_error = None;
        self.close_failed = false;
        self.tried = None;
    }
}

/// What "Close" does (SL-9). One value lives for one button press, so the
/// size gap between the variants costs nothing.
#[allow(clippy::large_enum_variant)]
pub enum Closing {
    /// Nothing was due: the item ended and its screen is fresh.
    Ended,
    /// A save is due: run it, then [`SaveSession::finish_close`].
    Save(SaveJob),
    /// The work cannot go into the open file (D6, D8): nothing ends and the close question asks.
    Asks,
}

/// Create's Minted card as a finished setup's work: the set id, the key that
/// stands for it in the written state and the records without the name. The key
/// is the bytes of the records other than the kit notes, the kept draft, the Mint replay
/// and the step record (which move with a step or a later tip, SL-E31) and the count of Mints
/// that gave a new card, so a later Mint after a change that cleared the card is
/// new work (SL-11: a second finished setup), and a Mint again that gives the
/// same card is not, though its kit notes name a later tip (SL-E31: the setup
/// keeps the notes of the Mint that wrote it).
fn setup_work(create: &CreateModel) -> Option<(String, Zeroizing<Vec<u8>>, Vec<Record>)> {
    let (set_id, records) = items::setup_records(create)?;
    // The kit notes carry the tip of the Mint that printed them: not part of the key (SL-E31).
    let card: Vec<Record> = records
        .iter()
        .filter(|r| {
            ![
                KIND_KIT_NOTES,
                KIND_CREATE_DRAFT,
                KIND_MINT_REPLAY,
                super::format::KIND_MINT_REPLAY_SET_END,
                KIND_STEP_RECORD,
                super::format::KIND_WALK_INPUT,
                super::format::KIND_WALK_RECORD,
                super::format::KIND_BACKUP_STATUS,
                super::format::KIND_WALLET_STATE,
            ]
            .contains(&r.kind)
        })
        .cloned()
        .collect();
    // The card's key: its records, then the Mint count.
    let card = records_bytes(&card, false);
    let minted = create.cards_minted().to_le_bytes();
    let key_len = card.len() + minted.len();
    // The stamp: the card's key, its length first, then the step record (C9-20 item 6). A tick
    // changes the stamp, so it is work due; it does not change the card.
    let record: &[u8] = records
        .iter()
        .find(|r| r.kind == KIND_STEP_RECORD)
        .map_or(&[], |r| &r.data);
    let mut stamp = Zeroizing::new(Vec::with_capacity(4 + key_len + record.len()));
    stamp.extend_from_slice(&u32::try_from(key_len).unwrap_or(u32::MAX).to_le_bytes());
    stamp.extend_from_slice(&card);
    stamp.extend_from_slice(&minted);
    stamp.extend_from_slice(record);
    // MOH A8/A10: the status records change with the holder's kit edits and are saved with them;
    // so do the Open walk's records with its answers.
    for r in &records {
        if [
            super::format::KIND_WALK_INPUT,
            super::format::KIND_WALK_RECORD,
            super::format::KIND_BACKUP_STATUS,
            super::format::KIND_WALLET_STATE,
        ]
        .contains(&r.kind)
        {
            stamp.extend_from_slice(&r.data);
        }
    }
    Some((set_id, stamp, records))
}

/// The card's key inside a setup stamp ([`setup_work`]); all the bytes when they hold no stamp.
fn stamp_card(stamp: &[u8]) -> &[u8] {
    let Some((len, rest)) = stamp.split_first_chunk::<4>() else {
        return stamp;
    };
    let n = usize::try_from(u32::from_le_bytes(*len)).unwrap_or(usize::MAX);
    rest.get(..n).unwrap_or(stamp)
}

/// `item`'s Create draft in `file`'s body.
fn item_draft(file: &OpenFile, item: [u8; 16]) -> Option<Zeroizing<Vec<u8>>> {
    file.body()
        .items
        .iter()
        .find(|i| i.id == item)?
        .records
        .iter()
        .find(|r| r.kind == KIND_CREATE_DRAFT)
        .map(|r| Zeroizing::new(r.data.clone()))
}

/// A Create draft item's records: the draft (tier 2), then its name (tier 1).
fn draft_records(draft: Vec<u8>, name: Vec<u8>) -> Vec<Record> {
    vec![
        Record {
            kind: KIND_CREATE_DRAFT,
            tier: 2,
            data: draft,
        },
        Record {
            kind: KIND_NAME,
            tier: 1,
            data: name,
        },
    ]
}

/// What Save as writes as the new file's one item: kind, every record, the shape it holds and
/// the bytes its screen compares against ([`SaveSession::save_as_item`]).
type SaveAsItem = (u8, Vec<Record>, Shape, Zeroizing<Vec<u8>>);

/// What opening an item gives.
enum Loaded {
    /// The item is loaded: the shape it opens as and the bytes its screen compares against.
    Item(Shape, Zeroizing<Vec<u8>>),
    /// A minted setup with no engraving recorded: T30 asks first; nothing is loaded.
    Ask(Box<Reopen>),
    /// Its card is one this release does not read: what Open says (R57).
    Unread(String),
}

/// Load item `id` of `file` into the screen that owns its kind (a Restore kind
/// needs `restore`): what it gives; `None` (T14) when it does not load.
fn load_item(
    file: &OpenFile,
    id: [u8; 16],
    create: &mut CreateModel,
    restore: Option<&mut RestoreModel>,
) -> Option<Loaded> {
    let item = file.body().items.iter().find(|i| i.id == id)?;
    if matches!(item.kind, ITEM_KIND_RESTORE | ITEM_KIND_SETUP)
        && restore.is_some()
        && let Some(text) = RestoreModel::unread_card(&item.records)
    {
        return Some(Loaded::Unread(text));
    }
    match item.kind {
        ITEM_KIND_CREATE => {
            let data = item_draft(file, id)?;
            create
                .from_draft(&data)
                .then_some(Loaded::Item(Shape::Create, data))
        }
        ITEM_KIND_RESTORE => {
            let restore = restore?;
            restore
                .from_draft(&item.records)
                .then(|| Loaded::Item(Shape::Restore, records_bytes(&restore.to_draft(), true)))
        }
        ITEM_KIND_SETUP => {
            let restore = restore?;
            if let Some(cont) = items::continuation(item) {
                let mut scratch = CreateModel::new();
                let held = scratch.from_draft(&cont.draft);
                if held {
                    scratch.tick_every_need();
                    scratch.tick_every_lock();
                }
                return Some(Loaded::Ask(Box::new(Reopen {
                    id,
                    name: items::setup_display_name(item),
                    from_list: false,
                    busy: false,
                    failed: false,
                    rows: if held {
                        scratch.overview_rows()
                    } else {
                        Vec::new()
                    },
                    refugium_line: scratch.refugium_line(),
                    items: if held {
                        scratch.check_settled()
                    } else {
                        Vec::new()
                    },
                    cont,
                })));
            }
            restore.from_setup(&item.records).then(|| {
                Loaded::Item(
                    Shape::SetupRestore,
                    records_bytes(&restore.to_draft(), false),
                )
            })
        }
        _ => None,
    }
}

/// `records` as bytes, to compare what Restore holds with what the file does;
/// the step record only when `with_step`.
fn records_bytes(records: &[Record], with_step: bool) -> Zeroizing<Vec<u8>> {
    let kept = || records.iter().filter(|r| with_step || r.kind != KIND_STEP);
    // Sized first, so it never grows into a new block and frees a copy.
    let mut out = Zeroizing::new(Vec::with_capacity(kept().map(|r| 6 + r.data.len()).sum()));
    for r in kept() {
        out.extend_from_slice(&r.kind.to_le_bytes());
        out.extend_from_slice(
            &u32::try_from(r.data.len())
                .unwrap_or(u32::MAX)
                .to_le_bytes(),
        );
        out.extend_from_slice(&r.data);
    }
    out
}

/// The card and digest records of `bytes` (as [`records_bytes`] wrote them), in order: what makes
/// a finished setup this Refugium and no other (D7).
fn card_part(bytes: &[u8]) -> Zeroizing<Vec<u8>> {
    // At most `bytes`: it never grows into a new block.
    let mut out = Zeroizing::new(Vec::with_capacity(bytes.len()));
    let mut rest = bytes;
    while let (Some(kind), Some(len)) = (rest.get(..2), rest.get(2..6)) {
        let kind = u16::from_le_bytes([kind[0], kind[1]]);
        let len = u32::from_le_bytes([len[0], len[1], len[2], len[3]]) as usize;
        let Some(end) = 6usize.checked_add(len).filter(|e| *e <= rest.len()) else {
            break;
        };
        if kind == KIND_CARD_TEXT || kind == KIND_CARD_DIGEST {
            out.extend_from_slice(&rest[..end]);
        }
        rest = &rest[end..];
    }
    out
}

/// `records` followed by the name record (tier 1).
fn with_name(mut records: Vec<Record>, name: Vec<u8>) -> Vec<Record> {
    records.push(Record {
        kind: KIND_NAME,
        tier: 1,
        data: name,
    });
    records
}

/// What a [`SaveJob`] does to the file.
enum Action {
    /// Rewrite the open item's draft and name.
    Save([u8; 16]),
    /// Append a new item holding the draft and its name.
    Add,
    /// Remove the item at this place of the body, and every record it holds.
    Delete(usize, [u8; 16]),
    /// Rewrite the open Restore draft's records and name.
    SaveRestore([u8; 16]),
    /// Append a new Restore draft.
    AddRestore,
    /// The open Restore draft becomes a finished setup named for this set id.
    Finish([u8; 16], String),
    /// The open Create draft becomes a finished setup, named for this set id,
    /// at Mint (SL-11).
    FinishCreate([u8; 16], String),
    /// Append a finished setup, named for this set id, made at Mint.
    AddSetup(String),
    /// Replace a finished setup's plates and seat checks, nothing else (D7).
    SaveInputs([u8; 16]),
    /// Replace a finished setup's step record, nothing else (C9-20 item 6).
    SaveStepRecord([u8; 16]),
    /// Replace a finished setup's kits record, nothing else (spec 5.4).
    SaveKits([u8; 16]),
}

impl Action {
    /// What the open item holds once this action has written; `current` for a
    /// Delete.
    fn shape(&self, current: Shape) -> Shape {
        match self {
            Action::Save(_) | Action::Add => Shape::Create,
            Action::SaveRestore(_) | Action::AddRestore => Shape::Restore,
            Action::Finish(..) | Action::SaveInputs(_) => Shape::SetupRestore,
            Action::FinishCreate(..) | Action::AddSetup(_) | Action::SaveStepRecord(_) => {
                Shape::SetupCreate
            }
            Action::Delete(..) | Action::SaveKits(_) => current,
        }
    }
}

/// The change to the file body an [`Action`] makes (one place, for the write and for Save as's
/// preview).
enum Write {
    /// `save` (kind `None`) or `convert` (kind `Some`) of an item with these records.
    Rewrite([u8; 16], Option<u8>, Vec<Record>),
    /// `set_inputs`.
    Inputs([u8; 16], Vec<Record>),
    /// `set_kits`, once per record (a kits save holds one).
    Kits([u8; 16], Vec<Record>),
    /// `add_item`.
    Add(u8, Vec<Record>),
    /// `delete_item`.
    Delete(usize, [u8; 16]),
}

/// What `action` writes into `file`, with the draft bytes and records it was started with.
fn plan(action: &Action, file: &OpenFile, draft: &[u8], records: Vec<Record>) -> Write {
    let now = file.clock().now_secs();
    let held = |item: &[u8; 16]| file.body().items.iter().find(|i| i.id == *item);
    match action {
        Action::Save(item) => {
            let name = items::name_to_write(held(item), draft, file.clock(), now);
            Write::Rewrite(*item, None, draft_records(draft.to_vec(), name))
        }
        Action::Add => {
            let name = items::name_to_write(None, draft, file.clock(), now);
            Write::Add(ITEM_KIND_CREATE, draft_records(draft.to_vec(), name))
        }
        Action::Delete(at, item) => Write::Delete(*at, *item),
        Action::SaveRestore(item) => {
            let name = items::restore_name_to_write(held(item), file.clock(), now);
            Write::Rewrite(*item, None, with_name(records, name))
        }
        Action::AddRestore => {
            let name = items::restore_name_to_write(None, file.clock(), now);
            Write::Add(ITEM_KIND_RESTORE, with_name(records, name))
        }
        Action::Finish(item, set_id) | Action::FinishCreate(item, set_id) => {
            let name = items::setup_name(set_id).into_bytes();
            Write::Rewrite(*item, Some(ITEM_KIND_SETUP), with_name(records, name))
        }
        Action::AddSetup(set_id) => {
            let name = items::setup_name(set_id).into_bytes();
            Write::Add(ITEM_KIND_SETUP, with_name(records, name))
        }
        Action::SaveInputs(item) => Write::Inputs(*item, records),
        Action::SaveStepRecord(item) => {
            // `set_inputs` takes the item's plates and seat checks out: Create holds none, so
            // the item's own go back in.
            let mut records = records;
            records.extend(
                held(item)
                    .iter()
                    .flat_map(|i| &i.records)
                    .filter(|r| r.kind == KIND_PLATE || r.kind == KIND_SEAT_CHECK)
                    .cloned(),
            );
            Write::Inputs(*item, records)
        }
        Action::SaveKits(item) => Write::Kits(*item, records),
    }
}

/// A later save, for a worker thread; it holds the open file while it runs.
pub struct SaveJob {
    file: OpenFile,
    action: Action,
    draft: Zeroizing<Vec<u8>>,
    /// Restore's records for a Restore action; empty otherwise.
    records: Vec<Record>,
}

impl SaveJob {
    /// Run it.
    pub fn run(self) -> SaveDone {
        let SaveJob {
            mut file,
            action,
            draft,
            records,
        } = self;
        let result = match plan(&action, &file, &draft, records) {
            Write::Rewrite(item, None, records) => file.save(item, &records).map(|()| item),
            Write::Rewrite(item, Some(kind), records) => {
                file.convert(item, kind, &records).map(|()| item)
            }
            Write::Inputs(item, records) => file.set_inputs(item, &records).map(|()| item),
            Write::Add(kind, records) => file.add_item(kind, &records),
            Write::Delete(at, item) => file.delete_item(at, item).map(|()| item),
            Write::Kits(item, records) => records
                .into_iter()
                .try_for_each(|r| file.set_kits(item, r))
                .map(|()| item),
        };
        SaveDone {
            file,
            draft,
            action,
            result,
        }
    }
}

/// A later save's result.
pub struct SaveDone {
    file: OpenFile,
    draft: Zeroizing<Vec<u8>>,
    action: Action,
    /// The item written, added or removed.
    result: Result<[u8; 16], SaveError>,
}

/// The close-and-open question's form of a close question's text (SL-5).
fn open_form_of(close_text: &str) -> &'static str {
    match close_text {
        t if t == T15 => T33,
        t if t == T15_RESTORE => T33_RESTORE,
        t if t == T16 => T34,
        t if t == T16_RESTORE => T34_RESTORE,
        _ => T35,
    }
}

/// The New question's form of a close question's text (FIX D4): T43 to T45 as `open_form_of`
/// maps T33 to T35.
fn new_form_of(close_text: &str) -> &'static str {
    match close_text {
        t if t == T15 => T43,
        t if t == T15_RESTORE => T43_RESTORE,
        t if t == T16 => T44,
        t if t == T16_RESTORE => T44_RESTORE,
        _ => T45,
    }
}

/// The window title (FIX D10): T47b whenever the close question would ask, else T47a with a
/// file open, else T47c.
pub fn window_title(create: &CreateModel, restore: &RestoreModel, session: &SaveSession) -> String {
    if close_question_with(create, restore, session).is_some() {
        T47B.to_owned()
    } else if session.is_open() {
        fill(
            T47A,
            &[(refugium_words::saveload::FILE_NAME_9, &session.file_name)],
        )
    } else {
        T47C.to_owned()
    }
}

/// The dashboard's eyebrow (architect Q25): "Dashboard", then " · " and the open save file's name
/// without its extension; "Dashboard" alone with no file open.
pub fn dashboard_eyebrow(session: &SaveSession) -> String {
    if !session.is_open() || session.file_name.is_empty() {
        return refugium_words::saveload::DASHBOARD_2.to_owned();
    }
    let stem = Path::new(&session.file_name).file_stem().map_or_else(
        || session.file_name.clone(),
        |s| s.to_string_lossy().into_owned(),
    );
    refugium_words::saveload::dashboard_2(&stem)
}

/// The file line (FIX D11): which file is open (T48a, T48b), then, when the close question
/// would ask, what is not saved (T48c to T48g), joined by one space. Empty: no line.
pub fn file_line(create: &CreateModel, restore: &RestoreModel, session: &SaveSession) -> String {
    let mut parts: Vec<String> = Vec::new();
    if session.is_open() {
        let text = if session.several { T48B } else { T48A };
        parts.push(fill(
            text,
            &[(refugium_words::saveload::FILE_NAME_10, &session.file_name)],
        ));
    }
    if let Some(lost) = close_question_with(create, restore, session) {
        let text = match lost {
            t if t == T15 => T48C,
            t if t == T15_RESTORE => T48D,
            t if t == T16 => T48E,
            t if t == T16_RESTORE => T48F,
            _ => T48G,
        };
        parts.push(text.to_owned());
    }
    parts.join(" ")
}

/// Whether the window holds work (FIX D4, D12): a file is open, Create or Restore has input,
/// or a minted card is not saved.
pub fn holds_work(create: &CreateModel, restore: &RestoreModel, session: &SaveSession) -> bool {
    session.is_open() || create.has_input() || restore.has_input() || create.needs_close_question()
}

/// Whether the work the window holds is Restore's (FIX D12): the open item is on Restore, or no
/// item is open and Restore has input.
pub fn work_on_restore(restore: &RestoreModel, session: &SaveSession) -> bool {
    session.item_on_restore() || (!session.item_open() && restore.has_input())
}

/// The close question a failed header Close asks (SL-9): [`close_question_with`]'s case in the
/// form that ends the work, never the window (T36, T37, their Restore forms, T28).
pub fn header_close_question_with(
    create: &CreateModel,
    restore: &RestoreModel,
    session: &SaveSession,
) -> Option<&'static str> {
    close_question_with(create, restore, session).map(|text| match text {
        t if t == T15 => T36,
        t if t == T15_RESTORE => T36_RESTORE,
        t if t == T16 => T37,
        t if t == T16_RESTORE => T37_RESTORE,
        _ => T28,
    })
}

/// The question header Close asks while a Mint runs for Create's work (SL-9): T28M, then
/// [`header_close_question_with`]'s text, or T28S when nothing else would ask. `None` where the
/// open item is Restore's: its end leaves the Mint running.
pub fn header_close_question_minting(
    create: &CreateModel,
    restore: &RestoreModel,
    session: &SaveSession,
) -> Option<String> {
    if session.item_on_restore() {
        return None;
    }
    let asks = match header_close_question_with(create, restore, session) {
        Some(text) => text.to_owned(),
        None => fill(
            T28S,
            &[(refugium_words::saveload::FILE_NAME_6, &session.file_name)],
        ),
    };
    Some(format!("{} {asks}", session.minting(T28M, create)))
}

/// The close question: none, [`CLOSE_QUESTION`], T15 or T16 (SL-6, D-9). The
/// caller first writes any due save.
pub fn close_question(create: &CreateModel, session: &SaveSession) -> Option<&'static str> {
    close_question_with(create, &RestoreModel::new(), session)
}

/// As [`close_question`], Restore's work counting too (SL-10): T15 or T16 in
/// Restore's form when only Restore's work is unsaved. With both screens' work
/// unsaved the Create form asks.
pub fn close_question_with(
    create: &CreateModel,
    restore: &RestoreModel,
    session: &SaveSession,
) -> Option<&'static str> {
    // Work is unsaved when no file holds it, a save failed, or the open item is
    // the other screen's.
    let held_open = session.is_open()
        && session.last_error.is_none()
        && session.new_file_needed(create, restore).is_none();
    let create_work =
        create.has_input() && (!held_open || (session.item.is_some() && session.item_on_restore()));
    let restore_work = restore.has_input() && (!held_open || !session.item_on_restore());
    // A Minted card the open file holds with its kit notes counts as saved.
    let card = create.needs_close_question() && !session.card_held(create);
    match (create_work, restore_work, card) {
        (true, _, true) => Some(T16),
        (true, _, false) => Some(T15),
        (false, true, true) => Some(T16_RESTORE),
        (false, true, false) => Some(T15_RESTORE),
        (false, false, true) => Some(CLOSE_QUESTION),
        (false, false, false) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn last_known_path_only_exposes_a_pending_path_while_running() {
        let mut session = SaveSession::new();
        let path = PathBuf::from("work.dat");
        session.running_path = Some(path.clone());
        assert_eq!(session.last_known_path(), None);
        session.running = true;
        assert_eq!(session.last_known_path(), Some(path));
        session.running = false;
        assert_eq!(session.last_known_path(), None);
    }

    // SL-3: the folder a typed path is in, the current folder for a bare name.
    #[test]
    fn slp1_folder_of_a_typed_path() {
        assert_eq!(folder_of(Path::new("work.dat")), Path::new("."));
        assert_eq!(folder_of(Path::new("a/work.dat")), Path::new("a"));
        assert_eq!(folder_of(Path::new("/a/b/work.dat")), Path::new("/a/b"));
    }

    /// Services that touch no file: no app-data folder, no home.
    fn bare_services() -> SaveServices {
        use super::super::file::{OsRandom, StdOps, SystemClock};
        use super::super::format::KdfParams;
        use std::sync::Arc;
        SaveServices {
            clock: Arc::new(SystemClock),
            ops: Arc::new(StdOps),
            kdf: KdfParams::TEST,
            random: Arc::new(OsRandom),
            env: Default::default(),
        }
    }

    /// Whether every byte of `text`'s block (its whole capacity) is zero once it is empty.
    fn block_is_zero(text: &mut String) -> bool {
        assert!(text.is_empty(), "the field was emptied");
        assert!(text.capacity() > 0, "the field kept its block");
        // SAFETY: nothing is written; every byte of the block was written when the field held
        // the typed text, so reading it back is reading initialized bytes.
        let block = unsafe { text.as_mut_vec() }.spare_capacity_mut();
        block.iter().all(|b| unsafe { b.assume_init() } == 0)
    }

    // T5 empties both fields: their blocks are wiped, not only emptied.
    #[test]
    fn slpw_save_mismatch_wipes_in_place() {
        let svc = bare_services();
        let mut d = SaveDialog::new(&svc);
        d.set_path("work.dat");
        d.set_password("one-password-typed");
        d.set_again("another-password-typed");
        assert!(d.press_save(&svc, Vec::new()).is_none());
        assert_eq!(d.message(), Some(T5));
        assert!(block_is_zero(&mut d.password), "Password's block");
        assert!(block_is_zero(&mut d.again), "Password again's block");
    }

    // The first save's success wipes both fields at once, not only when the dialog drops
    // (rvr1-sldpw-n2-a3-success-row: `Zeroizing` would wipe on drop, so only a kept dialog shows it).
    #[test]
    fn slpw_save_success_wipes_in_place() {
        let dir = std::env::temp_dir().join(format!("slpw-success-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("home")).unwrap();
        let mut svc = bare_services();
        let cfg = dir.join("cfg").to_string_lossy().into_owned();
        svc.env = crate::restore::scan_record::ConfigEnv {
            xdg_config_home: Some(cfg.clone()),
            home: Some(dir.join("home").to_string_lossy().into_owned()),
            appdata: Some(cfg),
        };
        let mut d = SaveDialog::new(&svc);
        d.set_path(&dir.join("home").join("work.dat").to_string_lossy());
        d.set_password("a-password-typed");
        d.set_again("a-password-typed");
        let job = d.press_save(&svc, Vec::new()).expect("the checks pass");
        let mut session = SaveSession::new();
        assert!(d.finish(job.run(), &mut session), "{:?}", d.message());
        assert!(block_is_zero(&mut d.password), "Password's block");
        assert!(block_is_zero(&mut d.again), "Password again's block");
        drop(session);
        let _ = std::fs::remove_dir_all(&dir);
    }

    // T13 empties the password: its block is wiped, not only emptied.
    #[test]
    fn slpw_open_t13_wipes_in_place() {
        let svc = bare_services();
        let mut d = OpenDialog::new(&svc);
        d.set_password("a-password-typed");
        let (mut create, mut session) = (CreateModel::new(), SaveSession::new());
        assert!(!d.finish(Err(OpenError::Unreadable), &mut create, &mut session));
        assert_eq!(d.message(), Some(T13));
        assert!(block_is_zero(&mut d.password), "Password's block");
    }
}
