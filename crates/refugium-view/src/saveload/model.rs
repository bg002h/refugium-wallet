//! The Save and Open dialog models, the save line, the autosave state and the
//! close question (SPEC_gui_save_load_v0 SL-3 to SL-7).

use super::file::{CreateError, OpenError, OpenFile, SaveError, SaveServices};
use crate::create::CreateModel;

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
}

impl SaveLine {
    /// The line's text; `None` for [`SaveLine::Nothing`].
    pub fn text(&self) -> Option<&str> {
        unimplemented!()
    }
}

/// The Save dialog (SL-4 "The first Save").
pub struct SaveDialog;

impl SaveDialog {
    /// A new dialog, "Save to" at SL-3's start.
    pub fn new(svc: &SaveServices) -> SaveDialog { let _ = svc; unimplemented!() }
    /// "Save to".
    pub fn path(&self) -> &str { unimplemented!() }
    /// Set "Save to".
    pub fn set_path(&mut self, text: &str) { let _ = text; unimplemented!() }
    /// "Password".
    pub fn password(&self) -> &str { unimplemented!() }
    /// Set "Password".
    pub fn set_password(&mut self, text: &str) { let _ = text; unimplemented!() }
    /// "Password again".
    pub fn again(&self) -> &str { unimplemented!() }
    /// Set "Password again".
    pub fn set_again(&mut self, text: &str) { let _ = text; unimplemented!() }
    /// Whether "Save" is enabled.
    pub fn save_enabled(&self) -> bool { unimplemented!() }
    /// T4 while "Save to" names no file.
    pub fn save_reason(&self) -> Option<&'static str> { unimplemented!() }
    /// The message line.
    pub fn message(&self) -> Option<&str> { unimplemented!() }
    /// Whether a create job runs (T7, buttons disabled).
    pub fn busy(&self) -> bool { unimplemented!() }
    /// Press "Save" with Create's draft.
    pub fn press_save(&mut self, svc: &SaveServices, draft: Vec<u8>) -> Option<CreateJob> { let _ = (svc, draft); unimplemented!() }
    /// The job's result; `true` when the dialog closes.
    pub fn finish(&mut self, done: Result<OpenFile, CreateError>, session: &mut SaveSession) -> bool { let _ = (done, session); unimplemented!() }
}

/// The first save's slow part, for a worker thread.
pub struct CreateJob { _svc: SaveServices, _path: std::path::PathBuf, _password: super::format::Password, _draft: Vec<u8> }

impl CreateJob {
    /// Run it.
    pub fn run(self) -> Result<OpenFile, CreateError> { unimplemented!() }
}

/// The Open dialog (SL-5).
pub struct OpenDialog;

impl OpenDialog {
    /// A new dialog, "Open from" at SL-3's start.
    pub fn new(svc: &SaveServices) -> OpenDialog { let _ = svc; unimplemented!() }
    /// "Open from".
    pub fn path(&self) -> &str { unimplemented!() }
    /// Set "Open from".
    pub fn set_path(&mut self, text: &str) { let _ = text; unimplemented!() }
    /// "Password".
    pub fn password(&self) -> &str { unimplemented!() }
    /// Set "Password".
    pub fn set_password(&mut self, text: &str) { let _ = text; unimplemented!() }
    /// Whether "Open" is enabled.
    pub fn open_enabled(&self) -> bool { unimplemented!() }
    /// T9.
    pub fn open_reason(&self) -> Option<&'static str> { unimplemented!() }
    /// The message line.
    pub fn message(&self) -> Option<&str> { unimplemented!() }
    /// Whether an open job runs (T12).
    pub fn busy(&self) -> bool { unimplemented!() }
    /// Press "Open".
    pub fn press_open(&mut self, svc: &SaveServices) -> Option<OpenJob> { let _ = svc; unimplemented!() }
    /// The job's result; `true` when the dialog closes.
    pub fn finish(&mut self, done: Result<OpenFile, OpenError>, create: &mut CreateModel, session: &mut SaveSession) -> bool { let _ = (done, create, session); unimplemented!() }
}

/// Open's slow part.
pub struct OpenJob { _svc: SaveServices, _path: std::path::PathBuf, _password: super::format::Password }

impl OpenJob {
    /// Run it.
    pub fn run(self) -> Result<OpenFile, OpenError> { unimplemented!() }
}

/// The window's open file, its autosave state and the start screen's T8.
pub struct SaveSession;

impl Default for SaveSession { fn default() -> Self { SaveSession::new() } }

impl SaveSession {
    /// No open file.
    pub fn new() -> SaveSession { unimplemented!() }
    /// Whether a file is open.
    pub fn is_open(&self) -> bool { unimplemented!() }
    /// The save line.
    pub fn save_line(&mut self, has_input: bool) -> SaveLine { let _ = has_input; unimplemented!() }
    /// Whether `draft` is not yet written.
    pub fn is_due(&self, draft: &[u8]) -> bool { let _ = draft; unimplemented!() }
    /// Start a save.
    pub fn begin_save(&mut self, draft: Vec<u8>) -> Option<SaveJob> { let _ = draft; unimplemented!() }
    /// A save's result.
    pub fn finish_save(&mut self, done: SaveDone) { let _ = done; unimplemented!() }
    /// Close.
    pub fn close(&mut self) { unimplemented!() }
    /// Press "Open saved work".
    pub fn press_open(&mut self, svc: &SaveServices, create: &CreateModel) -> Option<OpenDialog> { let _ = (svc, create); unimplemented!() }
    /// T8.
    pub fn open_refusal(&self) -> Option<&'static str> { unimplemented!() }
    /// Leaving start.
    pub fn leave_start(&mut self) { unimplemented!() }
}

/// A later save.
pub struct SaveJob { _file: OpenFile, _item: [u8; 16], _draft: Vec<u8> }

impl SaveJob {
    /// Run it.
    pub fn run(self) -> SaveDone { unimplemented!() }
}

/// A later save's result.
pub struct SaveDone { _file: OpenFile, _draft: Vec<u8>, _result: Result<(), SaveError> }

/// The close question.
pub fn close_question(create: &CreateModel, session: &SaveSession) -> Option<&'static str> { let _ = (create, session); unimplemented!() }
