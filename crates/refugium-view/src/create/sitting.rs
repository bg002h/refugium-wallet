//! W2 phase A (design/SPEC_w2_mr_gui_sitting.md §W2-5 to §W2-7): the plan file
//! (I1), Export and the sitting section of step 4's page.

use std::path::{Path, PathBuf};

use refugium_node::node::Node;

use super::CreateModel;
use super::run::{Called, CreateApi};

/// The platform the model runs on (§W2-6: mr-sitting is Linux only).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Platform {
    /// Linux: mr-gui may start a terminal.
    Linux,
    /// Any other: the command is shown for the stick or a Linux computer.
    Other,
}

impl Platform {
    /// The platform this build runs on.
    pub fn current() -> Platform {
        if cfg!(target_os = "linux") {
            Platform::Linux
        } else {
            Platform::Other
        }
    }
}

/// A button of "The sitting" (§W2-6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SittingButton {
    /// Its label.
    pub label: &'static str,
    /// Whether it is the primary button.
    pub primary: bool,
}

/// What "The sitting" shows (§W2-6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SittingSection {
    /// W2-SI-01.
    pub body: &'static str,
    /// The buttons, in order.
    pub buttons: Vec<SittingButton>,
    /// W2-X-05 while the node is not Synced and no card is minted.
    pub warning: Option<String>,
    /// The lines of the last refused Export, if any (W2-X-01 to W2-X-03).
    pub refusal: Vec<String>,
}

/// What pressing Export did (§W2-5, §W2-6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExportOutcome {
    /// Refused: the lines shown, nothing written.
    Refused(Vec<String>),
    /// Refusals 1 and 2 passed and no folder is chosen: the screen opens the folder picker.
    PickFolder,
    /// The plan file written at this path; the sitting starts.
    Written(PathBuf),
    /// Nothing written: the plan is the exported one; the sitting starts again (the plan path).
    Unchanged(PathBuf),
}

/// The exported plan (§W2-6).
#[derive(Clone, Debug)]
pub(super) struct Exported {
    pub(super) bytes: Vec<u8>,
    pub(super) plan_id: String,
    pub(super) exported_to: PathBuf,
}

/// The model's sitting state.
#[derive(Clone, Debug, Default)]
pub(super) struct State {
    pub(super) platform: Option<Platform>,
    pub(super) folder: Option<PathBuf>,
    pub(super) exported: Option<Exported>,
    pub(super) anchor: Option<Called>,
    pub(super) refusal: Vec<String>,
}

impl CreateModel {
    /// Set the platform (tests; the app uses [`Platform::current`]).
    pub fn set_platform(&mut self, p: Platform) {
        self.sitting.platform = Some(p);
    }

    /// The platform.
    pub fn platform(&self) -> Platform {
        self.sitting.platform.unwrap_or_else(Platform::current)
    }

    /// The folder chosen for the sitting (W2-6).
    pub fn sitting_folder(&self) -> Option<&Path> {
        self.sitting.folder.as_deref()
    }

    /// Choose the sitting folder; it is used by the next export only (W2-6).
    pub fn choose_sitting_folder(&mut self, _folder: PathBuf) {}

    /// The folder the exported plan was written to.
    pub fn exported_to(&self) -> Option<&Path> {
        self.sitting
            .exported
            .as_ref()
            .map(|e| e.exported_to.as_path())
    }

    /// The exported plan's bytes.
    pub fn exported_plan(&self) -> Option<&[u8]> {
        self.sitting.exported.as_ref().map(|e| e.bytes.as_slice())
    }

    /// "The sitting" (W2-6); `None` while no seed is a sitting seed.
    pub fn sitting_section(&self, _node: &Node) -> Option<SittingSection> {
        None
    }

    /// Press Export (§W2-5, §W2-6). Makes the anchor call on this thread, which
    /// the caller gives `STACK_BYTES` of stack, when step 3 has no result.
    pub fn export_plan(&mut self, _node: &Node, _api: &dyn CreateApi) -> ExportOutcome {
        ExportOutcome::Refused(Vec::new())
    }
}
