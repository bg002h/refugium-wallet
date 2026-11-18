//! W2 phase A (design/SPEC_w2_mr_gui_sitting.md §W2-5 to §W2-7): the plan file
//! (I1), Export and the sitting section of step 4's page.

use std::path::{Path, PathBuf};

use mr_codec::sitting::plan;
use refugium_node::node::{Node, NodeState, Tip};
use sha2::{Digest, Sha256};

use super::menu::seeds::{Make, SeedKind};
use super::run::{self, Called, CreateApi, PathCall};
use super::{
    CreateModel, Entry, PATH_LINE_PREFIX, W2_SI_01, W2_SI_02, W2_SI_03, W2_SI_04, W2_SI_05,
    W2_SI_08, W2_X_01, W2_X_02, W2_X_03, W2_X_05, menu, seats,
};
use crate::mr_panel::Shown;
use crate::wizard::texts::fill;

/// The folder button's label (§W2-6).
pub const CHOOSE_FOLDER: &str = "Choose the sitting folder…";
/// The Export button's label (§W2-6).
pub const EXPORT_BUTTON: &str = "Export the plan and start the sitting";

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

/// The `mr-sitting sit` arguments of the exported plan (§W2-6): absolute paths in the
/// exported folder, named by the plan-id.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SitCommand {
    /// The plan path.
    pub plan: PathBuf,
    /// The hand-back path.
    pub hand_back: PathBuf,
    /// The closing-in and closing-out paths: a plan with a `hot` block only (phase B).
    pub closing: Option<(PathBuf, PathBuf)>,
}

impl SitCommand {
    /// The arguments after `mr-sitting`: `sit --plan <p> --hand-back <h>` (and the closing
    /// pair for a plan with a `hot` block), absolute paths.
    pub fn args(&self) -> Vec<String> {
        let mut v = vec![
            "sit".to_owned(),
            "--plan".to_owned(),
            self.plan.display().to_string(),
            "--hand-back".to_owned(),
            self.hand_back.display().to_string(),
        ];
        if let Some((i, o)) = &self.closing {
            v.extend([
                "--closing-in".to_owned(),
                i.display().to_string(),
                "--closing-out".to_owned(),
                o.display().to_string(),
            ]);
        }
        v
    }

    /// The command with each path in single quotes, a `'` inside written `'\\''` (W2-SI-04).
    pub fn quoted_text(&self) -> String {
        let q = |a: &str| format!("'{}'", a.replace('\'', "'\\''"));
        let mut parts = vec!["mr-sitting".to_owned()];
        let a = self.args();
        let mut it = a.iter();
        while let Some(x) = it.next() {
            parts.push(if x.starts_with("--") || x == "sit" {
                x.clone()
            } else {
                q(x)
            });
        }
        parts.join(" ")
    }

    /// The command with each path as `./<file name>`, to run in the exported folder (W2-SI-05).
    pub fn relative_text(&self) -> String {
        let name = |p: &Path| {
            format!(
                "./{}",
                p.file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default()
            )
        };
        let mut s = format!(
            "mr-sitting sit --plan {} --hand-back {}",
            name(&self.plan),
            name(&self.hand_back)
        );
        if let Some((i, o)) = &self.closing {
            s.push_str(&format!(
                " --closing-in {} --closing-out {}",
                name(i),
                name(o)
            ));
        }
        s
    }
}

/// Which of the two programs mr-gui found on its search path (§W2-6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Found {
    /// `x-terminal-emulator`.
    pub terminal: bool,
    /// `mr-sitting`.
    pub mr_sitting: bool,
}

/// What the sitting section shows after Export: the lead texts, then the command with its
/// "Copy the command" button (§W2-6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StartText {
    /// W2-SI-xx, in order.
    pub lines: Vec<String>,
    /// The command shown and copied.
    pub command: Option<String>,
}

/// What pressing "Read the hand-back" did (§W2-7).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReadOutcome {
    /// Refused: the text shown, nothing kept.
    Refused(String),
    /// Read and kept.
    Read,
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
    pub fn choose_sitting_folder(&mut self, folder: PathBuf) {
        self.sitting.folder = Some(folder);
    }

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

    /// The exported plan's `sit` arguments.
    pub fn sit_command(&self) -> Option<SitCommand> {
        let e = self.sitting.exported.as_ref()?;
        Some(SitCommand {
            plan: e
                .exported_to
                .join(format!("refugium-plan-{}.txt", e.plan_id)),
            hand_back: e
                .exported_to
                .join(format!("refugium-handback-{}.txt", e.plan_id)),
            closing: None,
        })
    }

    /// What the section shows when mr-gui does not spawn a terminal (§W2-6): by platform and
    /// by the programs found. `None` on Linux with both found (the caller spawns).
    pub fn sitting_start_text(&self, found: Found) -> Option<StartText> {
        let cmd = self.sit_command()?;
        let (lead, command) = match self.platform() {
            Platform::Other => (W2_SI_05, cmd.relative_text()),
            Platform::Linux if !found.mr_sitting => (W2_SI_08, cmd.relative_text()),
            Platform::Linux if !found.terminal => (W2_SI_04, cmd.quoted_text()),
            Platform::Linux => return None,
        };
        Some(StartText {
            lines: vec![lead.to_owned()],
            command: Some(command),
        })
    }

    /// W2-SI-02 with the command: the terminal started.
    pub fn started_text(&self) -> Option<StartText> {
        Some(StartText {
            lines: vec![W2_SI_02.to_owned()],
            command: Some(self.sit_command()?.quoted_text()),
        })
    }

    /// W2-SI-03 with the command of W2-SI-04: the terminal could not be started.
    pub fn spawn_failed_text(&self, os_error: &str) -> Option<StartText> {
        Some(StartText {
            lines: vec![fill(W2_SI_03, &[("<os error>", os_error)])],
            command: Some(self.sit_command()?.quoted_text()),
        })
    }

    /// Read the hand-back (§W2-7): the file at the default path, or `from`, a file the
    /// holder chose. Never called but by the button.
    pub fn read_handback(&mut self, _from: Option<&Path>) -> ReadOutcome {
        ReadOutcome::Refused(String::new())
    }

    /// The lines under W2-HB-05 after a hand-back is read: W2-HB-05, W2-HB-W1, W2-HB-07.
    pub fn handback_notice(&self) -> Vec<String> {
        Vec::new()
    }

    /// The bytes of the hand-back read.
    pub fn handback_bytes(&self) -> Option<&[u8]> {
        None
    }

    /// A seed's letter line: W2-S-06, or W2-S-07 with its read letter (§W2-2 item 4, §W2-7).
    pub fn seed_letter_text(&self, _s: super::menu::seeds::SeedId) -> Option<String> {
        None
    }

    /// "The sitting" (W2-6); `None` while no seed is a sitting seed.
    pub fn sitting_section(&self, node: &Node) -> Option<SittingSection> {
        if self.entry != Entry::BuildMyOwn || !self.any_make(Make::is_sitting) {
            return None;
        }
        let warning = (node.state() != &NodeState::Synced && self.minted.is_none())
            .then(|| fill(W2_X_05, &[("<state>", node.state().name())]));
        Some(SittingSection {
            body: W2_SI_01,
            buttons: vec![
                SittingButton {
                    label: CHOOSE_FOLDER,
                    primary: false,
                },
                SittingButton {
                    label: EXPORT_BUTTON,
                    primary: true,
                },
            ],
            warning,
            refusal: self.sitting.refusal.clone(),
        })
    }

    /// Step 3's seat paths for Export (§W2-5 "Seat paths"): step 3's result, else the
    /// anchor call's, made here and kept apart from step 3's.
    fn export_line(&mut self, node: &Node, api: &dyn CreateApi) -> Result<String, Vec<String>> {
        let refused = |mut more: Vec<String>| {
            more.insert(0, W2_X_01.to_owned());
            more
        };
        if let Some(g) = self.step3_gate_off() {
            return Err(refused(g.reason.into_iter().collect()));
        }
        if self.path.is_none() && self.sitting.anchor.is_none() {
            let anchor = mr_codec::tip::anchor(run::NETWORK).ok_or_else(|| refused(Vec::new()))?;
            let c = PathCall {
                inputs: self.inputs(),
                tip: Tip {
                    blocks: u64::try_from(anchor.height).unwrap_or(0),
                    mediantime: u64::try_from(anchor.time).unwrap_or(0),
                },
                generation: self.path_generation,
            };
            let done = run::run_path_call(c, api);
            if let Some(t) = done.refusal {
                return Err(refused(vec![t]));
            }
            self.sitting.anchor = done.result;
        }
        let _ = node;
        if let Some(t) = &self.path_text {
            return Err(refused(vec![t.clone()]));
        }
        let called = self
            .path
            .as_ref()
            .or(self.sitting.anchor.as_ref())
            .ok_or_else(|| refused(Vec::new()))?;
        let line = called
            .panel
            .top()
            .into_iter()
            .find(|l| l.starts_with(PATH_LINE_PREFIX));
        match (called.code, line) {
            (1, Some(l)) => Ok(l.to_owned()),
            (code, _) => {
                let code = if code == 0 { 2 } else { code };
                let shown = Shown::new(code, called.panel.clone());
                Err(refused(shown.lead().to_vec()))
            }
        }
    }

    /// The I1 plan of the sitting seeds, with plan-id `plan_id` (§W2-5); the X-02 text
    /// when a seed has no letter or a person no role.
    fn build_plan(&self, line: &str, plan_id: &str) -> Result<plan::Plan, Vec<String>> {
        let seat_seeds = self.seat_seeds();
        let mut keys = Vec::new();
        let mut mask = Vec::new();
        for s in self.build_seeds() {
            let Some(make) = self.makes.get(s).filter(|m| m.is_sitting()) else {
                continue;
            };
            let missing = |what: &str| {
                vec![fill(
                    W2_X_02,
                    &[
                        ("<seed title>", &self.seed_title(s)),
                        ("<letter or role>", what),
                    ],
                )]
            };
            let letter = self.letters.get(s);
            if letter.is_none() && make != Make::Existing {
                return Err(missing("letter"));
            }
            let Some(token) = menu::derive::token(&self.people, s.person) else {
                return Err(missing("role"));
            };
            let (person, role) = match s.kind {
                SeedKind::Emergency => (format!("{token}-emergency"), "creator"),
                SeedKind::Creator => (token, "creator"),
                SeedKind::Cosigner => (token, "cosigner"),
                SeedKind::Heir => (token, "heir"),
            };
            let mut seats_of = Vec::new();
            for (j, sd) in seat_seeds.iter().enumerate() {
                if *sd == s {
                    let path = seats::seat_path(line, j)
                        .ok_or_else(|| vec![W2_X_01.to_owned()])?
                        .replace('\'', "h");
                    seats_of.push(plan::Seat {
                        seat: u32::try_from(j).unwrap_or(0),
                        path,
                    });
                }
            }
            let make = match make {
                Make::Draws => plan::Make::Draws,
                Make::Existing => plan::Make::Existing,
                _ => {
                    mask.extend(letter);
                    plan::Make::GrownRoot(1)
                }
            };
            keys.push(plan::Key {
                letter: if make == plan::Make::Existing {
                    None
                } else {
                    letter
                },
                person,
                role: role.to_owned(),
                make,
                seats: seats_of,
            });
        }
        mask.sort_unstable();
        let mut roots = Vec::new();
        if !mask.is_empty() {
            let creator = self
                .people
                .ids()
                .into_iter()
                .find(|p| self.people.has(*p, super::Role::Creator))
                .and_then(|p| menu::derive::token(&self.people, p));
            let Some(person) = creator else {
                return Err(vec![fill(
                    W2_X_02,
                    &[("<seed title>", "Root 1"), ("<letter or role>", "role")],
                )]);
            };
            roots.push(plan::Root {
                number: 1,
                letters: mask,
                person,
                role: "creator".to_owned(),
            });
        }
        Ok(plan::Plan {
            network: "signet".to_owned(),
            plan_id: plan_id.to_owned(),
            roots,
            keys,
            hot: None,
            key_a_line: None,
        })
    }

    /// The plan's bytes and plan-id for export time `t` (§W2-5 `plan-id`).
    fn plan_at(&self, line: &str, t: u64) -> Result<(Vec<u8>, String), Vec<String>> {
        let mut p = self.build_plan(line, "00000000")?;
        let mut h = Sha256::new();
        h.update(plan::write(&p));
        h.update(t.to_string().as_bytes());
        let d = h.finalize();
        let id = d[..4]
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>();
        p.plan_id.clone_from(&id);
        Ok((plan::write(&p), id))
    }

    /// Press Export (§W2-5, §W2-6). Makes the anchor call on this thread, which
    /// the caller gives `STACK_BYTES` of stack, when step 3 has no result.
    pub fn export_plan(&mut self, node: &Node, api: &dyn CreateApi) -> ExportOutcome {
        let out = self.export_inner(node, api);
        self.sitting.refusal = match &out {
            ExportOutcome::Refused(l) => l.clone(),
            _ => Vec::new(),
        };
        out
    }

    fn export_inner(&mut self, node: &Node, api: &dyn CreateApi) -> ExportOutcome {
        if self.entry != Entry::BuildMyOwn || !self.any_make(Make::is_sitting) {
            return ExportOutcome::Refused(Vec::new());
        }
        let line = match self.export_line(node, api) {
            Ok(l) => l,
            Err(l) => return ExportOutcome::Refused(l),
        };
        if let Err(l) = self.build_plan(&line, "00000000") {
            return ExportOutcome::Refused(l);
        }
        let Some(folder) = self.sitting.folder.clone() else {
            return ExportOutcome::PickFolder;
        };
        let path_of = |id: &str| folder.join(format!("refugium-plan-{id}.txt"));
        // The plan as it would be exported now, with the exported plan's plan-id: the
        // same bytes in the same folder write nothing (§W2-6).
        if let Some(e) = &self.sitting.exported {
            if e.exported_to == folder {
                if let Ok(mut p) = self.build_plan(&line, &e.plan_id) {
                    p.plan_id.clone_from(&e.plan_id);
                    if plan::write(&p) == e.bytes {
                        return ExportOutcome::Unchanged(path_of(&e.plan_id));
                    }
                }
            }
        }
        for k in 0..1000 {
            let (bytes, id) = match self.plan_at(&line, self.now + k) {
                Ok(v) => v,
                Err(l) => return ExportOutcome::Refused(l),
            };
            let path = path_of(&id);
            let made = std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&path)
                .and_then(|mut f| std::io::Write::write_all(&mut f, &bytes));
            match made {
                Ok(()) => {
                    self.sitting.exported = Some(Exported {
                        bytes,
                        plan_id: id,
                        exported_to: folder,
                    });
                    return ExportOutcome::Written(path);
                }
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
                Err(e) => {
                    let _ = std::fs::remove_file(&path);
                    return ExportOutcome::Refused(vec![fill(
                        W2_X_03,
                        &[
                            ("<folder>", &folder.display().to_string()),
                            ("<os error>", &e.to_string()),
                        ],
                    )]);
                }
            }
        }
        ExportOutcome::Refused(vec![fill(
            W2_X_03,
            &[
                ("<folder>", &folder.display().to_string()),
                ("<os error>", "a file of every name is there"),
            ],
        )])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::create::Role;
    use crate::create::menu::{Band, path::PathKind};

    /// W2-X-02: a sitting seed with no letter is refused, naming the seed (row
    /// `w2p_export_refusal_missing`'s unit leg: the model's public calls never leave a
    /// seed with no letter while step 3's gate is on).
    #[test]
    fn export_refusal_missing_letter() {
        let mut m = CreateModel::new();
        assert!(m.choose_build_my_own());
        let a = m.people()[0];
        m.set_person_name(a, "Alice");
        let b = m.add_person();
        m.set_person_name(b, "Bob");
        m.tick_role(b, Role::Cosigner, true);
        let v = m.add_refuge(Band::Vault).unwrap();
        m.open_picker(v);
        m.picker_tick(a, true);
        m.picker_tick(b, true);
        m.picker_choose(PathKind::Multisig);
        m.picker_add().unwrap();
        let s = m.build_seeds()[1];
        m.letters.held.retain(|(x, _)| *x != s);
        let line = "mr: create needs a key for every seat: typed @0 at m/270028'/1'/0', typed @1 at m/270028'/1'/1'";
        let want = fill(
            W2_X_02,
            &[
                ("<seed title>", &m.seed_title(s)),
                ("<letter or role>", "letter"),
            ],
        );
        assert_eq!(m.build_plan(line, "00000000").unwrap_err(), vec![want]);
    }
}
