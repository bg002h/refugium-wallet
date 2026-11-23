//! What the holder is editing, the overview and its actions (architect-mrgui-file-handling).
//!
//! Focus is session state and never saved. `Overview` is the only state in which nothing
//! autosaves; every control the holder may use works (there is no view mode).

use super::{CreateModel, RestoreModel, SaveJob, SaveLine, SaveSession, Shape, fill};
use crate::create::menu::{Band, RefugeId};
use crate::create::{CheckItem, Entry, GoesTo, RefugeRow, StartFrom};
use crate::saveload::texts as t;
use refugium_node::node::Node;

/// What the holder is editing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Focus {
    /// The overview: nothing is writable.
    Overview,
    /// One refuge, at step 3.
    Refuge(RefugeId),
    /// The Refugium row (people, keys, ticks).
    Refugium,
    /// The add dialog: nothing is written until its last stage's confirm.
    Adding,
    /// Every step, as before the overview existed (new work, Restore, a minted setup's steps).
    All,
}

/// What a step offers under a focus.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StepAccess {
    /// Every control works.
    On,
    /// Nothing is open (the overview or the add dialog is up).
    Off,
    /// The step is locked, with the reason.
    Locked(String),
    /// Step 3: each refuge answers for itself ([`SaveSession::refuge_lock`]).
    Refuges,
}

/// The pure gate of section 4: step `step` under `focus` of a draft that is (`bmo`) Build my
/// own or a preset. A `Locked` text for a refuge target still holds `<refuge name>`.
pub fn target_gate(focus: Focus, step: u8, bmo: bool) -> StepAccess {
    match focus {
        Focus::Overview | Focus::Adding => StepAccess::Off,
        Focus::All => StepAccess::On,
        Focus::Refuge(_) => match step {
            1 if bmo => StepAccess::Locked(t::FH_23.to_owned()),
            1 | 2 => StepAccess::Locked(t::FH_22.to_owned()),
            3 => StepAccess::Refuges,
            _ => StepAccess::On,
        },
        Focus::Refugium => match step {
            3 => StepAccess::Refuges,
            1 if bmo => StepAccess::Locked(t::FH_23.to_owned()),
            _ => StepAccess::On,
        },
    }
}

/// One line of Check's list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckLine {
    /// The gate's text.
    pub text: String,
    /// Where it is fixed; `None`: nowhere to go (a minted file, or on the overview itself).
    pub goes_to: Option<GoesTo>,
}

/// Check's result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckResult {
    /// Nothing found.
    pub ready: bool,
    /// FH-19, FH-20 or FH-29.
    pub heading: String,
    /// One line per item.
    pub items: Vec<CheckLine>,
}

/// What the overview's Mint… did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MintFromOverview {
    /// A people, refuge or key item: the list shows and step 5 is not opened.
    List,
    /// Only step-5 items remain: step 5 opened under the Refugium focus.
    Step5,
}

/// One refuge row of the overview.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RowView {
    /// The refuge; `None` for a preset draft's one row.
    pub id: Option<RefugeId>,
    /// FH-05's text.
    pub text: String,
    /// The refuge's name.
    pub name: String,
    /// Edit works.
    pub edit_enabled: bool,
    /// Rename works.
    pub rename_enabled: bool,
    /// Why it does not (FH-27).
    pub rename_reason: Option<&'static str>,
    /// Delete works.
    pub delete_enabled: bool,
    /// Why it does not (FH-18).
    pub delete_reason: Option<&'static str>,
}

/// The overview, as a screen draws it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OverviewView {
    /// FH-01 or FH-02.
    pub title: String,
    /// The setup is minted.
    pub minted: bool,
    /// FH-03.
    pub refugium_title: &'static str,
    /// The Refugium row's line.
    pub refugium_line: String,
    /// The Refugium row's Edit works.
    pub refugium_edit_enabled: bool,
    /// One row per refuge.
    pub rows: Vec<RowView>,
    /// "+ Add a refuge" works.
    pub add_enabled: bool,
    /// Why it does not.
    pub add_reason: Option<String>,
    /// Check works.
    pub check_enabled: bool,
    /// Mint… works.
    pub mint_enabled: bool,
    /// FH-24 (minted).
    pub minted_line: Option<&'static str>,
    /// "Continue at <step>" (minted).
    pub continue_label: Option<String>,
    /// FH-25 (minted).
    pub addendum_label: Option<&'static str>,
    /// The placeholder is pressable.
    pub addendum_enabled: bool,
    /// FH-28 while it shows.
    pub addendum_line: Option<&'static str>,
    /// The last Check's result.
    pub result: Option<CheckResult>,
    /// The cleared-keys notice an overview change left (BMO_CLEARED_SEATS); the overview shows
    /// it so a record cleared by a Delete is never lost unseen.
    pub notice: Option<String>,
}

/// The add dialog's stages.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AddStage {
    /// Name first (FH-11).
    Name,
    /// Start from (FH-12).
    Start,
    /// Band (FH-14), not for a copy.
    Band,
}

/// The add dialog's state.
#[derive(Clone, Debug)]
pub struct AddDialog {
    stage: AddStage,
    name: String,
    from: StartFrom,
    band: Band,
}

impl SaveSession {
    // ---- focus ------------------------------------------------------------------------------

    /// What the holder is editing.
    pub fn focus(&self) -> Focus {
        self.focus
    }

    /// Set the focus (the screens use it for T30's Continue and for tests).
    pub fn set_focus(&mut self, focus: Focus) {
        self.focus = focus;
    }

    pub(super) fn reset_focus(&mut self) {
        self.focus = Focus::All;
        self.overview_dirty = false;
        self.overview_more = false;
        self.target_saved = false;
        self.done_wanted = false;
        self.check = None;
        self.add = None;
        self.addendum = false;
    }

    /// A Create item or a minted setup opened: it lands on the overview.
    pub(super) fn land_on_overview(&mut self) {
        self.reset_focus();
        if self.question.is_some() || (self.item.is_some() && self.shape == Shape::Create) {
            self.focus = Focus::Overview;
        }
    }

    /// The write gate: nothing is due on the overview or while the add dialog shows, unless an
    /// explicit overview action's change has not landed yet.
    pub(super) fn write_blocked(&self) -> bool {
        matches!(self.focus, Focus::Overview | Focus::Adding) && !self.overview_dirty
    }

    /// The header's Done shows: a Create item of an open file is being edited.
    pub fn done_shown(&self) -> bool {
        self.is_open()
            && self.item.is_some()
            && self.question.is_none()
            && self.shape == Shape::Create
            && matches!(self.focus, Focus::Refuge(_) | Focus::Refugium | Focus::All)
    }

    /// Whether the overview shows (a draft, or a minted setup's question).
    pub fn overview_shown(&self) -> bool {
        self.focus == Focus::Overview
            && (self.question.is_some() || (self.item.is_some() && self.shape == Shape::Create))
    }

    fn draft_overview(&self) -> bool {
        self.focus == Focus::Overview
            && self.question.is_none()
            && self.item.is_some()
            && self.shape == Shape::Create
    }

    // ---- the view ---------------------------------------------------------------------------

    /// The overview, as the screen draws it; `None` when it does not show.
    pub fn overview(&self, create: &CreateModel) -> Option<OverviewView> {
        if !self.overview_shown() {
            return None;
        }
        let result = self.check.clone();
        if let Some(q) = &self.question {
            let row = |r: &RefugeRow| RowView {
                id: r.id,
                text: r.text(),
                name: r.name.clone(),
                edit_enabled: false,
                rename_enabled: false,
                rename_reason: None,
                delete_enabled: false,
                delete_reason: None,
            };
            return Some(OverviewView {
                title: fill(t::FH_02, &[("file name", &self.file_name)]),
                minted: true,
                refugium_title: t::FH_03,
                refugium_line: q.refugium_line.clone(),
                refugium_edit_enabled: false,
                rows: q.rows.iter().map(row).collect(),
                add_enabled: false,
                add_reason: None,
                check_enabled: true,
                mint_enabled: false,
                minted_line: Some(t::FH_24),
                continue_label: self.reopen_continue_label(),
                addendum_label: Some(t::FH_25),
                addendum_enabled: true,
                addendum_line: self.addendum.then_some(t::FH_28),
                result,
                notice: None,
            });
        }
        let preset = create.entry() == Entry::Preset;
        let delete_reason = create.delete_gate();
        let rows = create
            .overview_rows()
            .iter()
            .map(|r| RowView {
                id: r.id,
                text: r.text(),
                name: r.name.clone(),
                edit_enabled: true,
                rename_enabled: !preset,
                rename_reason: preset.then_some(t::FH_27),
                delete_enabled: delete_reason.is_none(),
                delete_reason,
            })
            .collect();
        let add_reason = create.add_gate().map(str::to_owned);
        Some(OverviewView {
            title: fill(t::FH_01, &[("file name", &self.file_name)]),
            minted: false,
            refugium_title: t::FH_03,
            refugium_line: create.refugium_line(),
            refugium_edit_enabled: true,
            rows,
            add_enabled: add_reason.is_none(),
            add_reason,
            check_enabled: true,
            mint_enabled: true,
            minted_line: None,
            continue_label: None,
            addendum_label: None,
            addendum_enabled: false,
            addendum_line: None,
            result,
            notice: create.cleared_notice(),
        })
    }

    /// The refuge ids of the overview's rows in order (`None` for a preset draft's row).
    pub fn overview_row_ids(&self, create: &CreateModel) -> Vec<Option<RefugeId>> {
        self.overview(create)
            .map_or_else(Vec::new, |v| v.rows.iter().map(|r| r.id).collect())
    }

    // ---- targets ----------------------------------------------------------------------------

    /// Edit on a refuge row: the refuge's target at step 3 (a preset draft: everything, at step
    /// 1). A people problem that keeps step 3 shut opens the Refugium target at step 2.
    pub fn edit_refuge(&mut self, create: &mut CreateModel, id: RefugeId) -> bool {
        if !self.draft_overview() {
            return false;
        }
        if create.entry() == Entry::Preset {
            return self.enter_all(create);
        }
        if !create.refuges().contains(&id) {
            return false;
        }
        if create.open_step(3) {
            self.enter(Focus::Refuge(id));
        } else {
            create.open_step(2);
            self.enter(Focus::Refugium);
        }
        true
    }

    /// Edit on the Refugium row (a preset draft: everything, at step 1).
    pub fn edit_refugium(&mut self, create: &mut CreateModel) -> bool {
        self.edit_refugium_at(create, 2)
    }

    /// The Refugium row's Edit at Build my own's step `step` (2, 4 or 5; a preset numbers them
    /// by [`CreateModel::step_for`]).
    pub fn edit_refugium_at(&mut self, create: &mut CreateModel, step: u8) -> bool {
        if !self.draft_overview() {
            return false;
        }
        if create.entry() == Entry::Preset {
            if step == 2 {
                return self.enter_all(create);
            }
            create.open_step(create.step_for(step));
            self.enter(Focus::All);
            return true;
        }
        create.open_step(step);
        self.enter(Focus::Refugium);
        true
    }

    fn enter_all(&mut self, create: &mut CreateModel) -> bool {
        create.open_step(1);
        self.enter(Focus::All);
        true
    }

    fn enter(&mut self, focus: Focus) {
        self.focus = focus;
        self.target_saved = false;
        self.check = None;
        self.addendum = false;
    }

    /// FH-15 or "Saved" while a target is being edited and nothing is wrong.
    pub(super) fn target_line(&self, create: &CreateModel) -> Option<SaveLine> {
        if !self.is_open() || self.last_error.is_some() || self.close_failed {
            return None;
        }
        let target = match self.focus {
            Focus::Refuge(id) => create.refuge_name(id),
            Focus::Refugium => "the Refugium itself".to_owned(),
            _ => return None,
        };
        Some(if self.target_saved {
            SaveLine::Saved
        } else {
            SaveLine::Editing(fill(t::FH_15, &[("target", &target)]))
        })
    }

    /// What step `step` offers now.
    pub fn step_access(&self, create: &CreateModel, step: u8) -> StepAccess {
        let bmo = create.entry() == Entry::BuildMyOwn;
        match target_gate(self.focus, step, bmo) {
            StepAccess::Locked(text) => {
                let name = match self.focus {
                    Focus::Refuge(id) => create.refuge_name(id),
                    _ => String::new(),
                };
                StepAccess::Locked(fill(&text, &[("refuge name", &name)]))
            }
            other => other,
        }
    }

    /// FH-21 for refuge `id` at step 3, when it is locked.
    pub fn refuge_lock(&self, create: &CreateModel, id: RefugeId) -> Option<String> {
        let target = match self.focus {
            Focus::Refuge(r) if r == id => return None,
            Focus::Refuge(r) => create.refuge_name(r),
            Focus::Refugium => "the Refugium itself".to_owned(),
            _ => return None,
        };
        Some(fill(
            t::FH_21,
            &[
                ("target", &target),
                ("refuge name", &create.refuge_name(id)),
            ],
        ))
    }

    /// Step 3 removed the target refuge: Done runs (the save, then the overview), as section 4
    /// says. Nothing happens under any other focus or while the target still exists.
    pub fn refuge_removed(
        &mut self,
        create: &mut CreateModel,
        restore: &RestoreModel,
    ) -> Option<SaveJob> {
        match self.focus {
            Focus::Refuge(id) if !create.refuges().contains(&id) => {
                self.press_done(create, restore)
            }
            _ => None,
        }
    }

    /// Why step 3's "Remove refuge" is off under a file's target (FH-18: the last refuge stays).
    pub fn refuge_remove_reason(&self, create: &CreateModel) -> Option<&'static str> {
        match self.focus {
            Focus::Refuge(_) | Focus::Refugium => create.delete_gate(),
            _ => None,
        }
    }

    // ---- Done -------------------------------------------------------------------------------

    /// Done is enabled: no Mint job runs.
    pub fn done_enabled(&self, create: &CreateModel) -> bool {
        !create.is_live() && self.question.as_ref().is_none_or(|q| !q.busy)
    }

    /// Press Done: an open path editor closes as its Done does and an open person picker as its
    /// Cancel does, then the due save runs (the job returned); the overview returns once no
    /// save is due ([`SaveSession::done_step`]).
    pub fn press_done(
        &mut self,
        create: &mut CreateModel,
        restore: &RestoreModel,
    ) -> Option<SaveJob> {
        if !self.done_shown() || !self.done_enabled(create) {
            return None;
        }
        create.close_editor();
        create.picker_cancel();
        self.done_wanted = true;
        self.done_step(create, restore)
    }

    /// After a save ended while Done waits: the next due save, or the overview, or Done gives
    /// up (a failed save keeps the focus; work the file cannot take stays too).
    pub fn done_step(
        &mut self,
        create: &mut CreateModel,
        restore: &RestoreModel,
    ) -> Option<SaveJob> {
        if !self.done_wanted || self.running {
            return None;
        }
        if self.last_error.is_some() || self.new_file_needed(create, restore).is_some() {
            self.done_wanted = false;
            // A target removed at step 3 keeps no focus: the overview, the removal still due.
            if let Focus::Refuge(id) = self.focus
                && !create.refuges().contains(&id)
            {
                self.focus = Focus::Overview;
                self.overview_dirty = true;
                self.target_saved = false;
            }
            return None;
        }
        if let Some((action, draft, records)) = self.writable(create, restore) {
            if self.tried.as_deref().map(Vec::as_slice) == Some(&draft[..]) {
                self.done_wanted = false;
                return None;
            }
            return self.start(action, draft, records);
        }
        self.done_wanted = false;
        self.focus = Focus::Overview;
        self.target_saved = false;
        None
    }

    /// Done waits for a save to end.
    pub fn done_waiting(&self) -> bool {
        self.done_wanted
    }

    // ---- explicit overview actions ------------------------------------------------------------

    /// The one write path while the overview is up: the change just made is saved at once, by
    /// the same writer as the autosave. A failed save leaves the change due.
    fn save_after_overview_action(
        &mut self,
        create: &CreateModel,
        restore: &RestoreModel,
    ) -> Option<SaveJob> {
        self.overview_dirty = true;
        // A change on the overview makes the last Check's result stale.
        self.check = None;
        if self.running {
            // Written when the running save ends: it stays due.
            self.overview_more = true;
            return None;
        }
        let (action, draft, records) = self
            .pending_raw(create, restore)
            .filter(|(a, _, _)| self.blocked(a).is_none())?;
        self.start(action, draft, records)
    }

    /// Rename refuge `id`: refused with the name rules (nothing changes, nothing is written);
    /// else the change is written at once (the job returned; `None` when the name is as it was).
    pub fn rename_refuge(
        &mut self,
        create: &mut CreateModel,
        restore: &RestoreModel,
        id: RefugeId,
        name: &str,
    ) -> Result<Option<SaveJob>, String> {
        if !self.draft_overview() {
            return Ok(None);
        }
        if create.entry() == Entry::Preset {
            return Err(t::FH_27.to_owned());
        }
        let changed = create.rename_refuge(id, name)?;
        Ok(changed
            .then(|| self.save_after_overview_action(create, restore))
            .flatten())
    }

    /// FH-17 for refuge `id`; `None` when it cannot be deleted.
    pub fn refuge_delete_question(&self, create: &CreateModel, id: RefugeId) -> Option<String> {
        if !self.draft_overview() || create.delete_gate().is_some() {
            return None;
        }
        let name = create.refuge_name(id);
        let mut question = fill(t::FH_17, &[("name", &name), ("file name", &self.file_name)]);
        // A Delete that clears another refuge's key record says so before it runs.
        if let Some(names) = create.delete_clears_seats(id) {
            question.push(' ');
            question.push_str(&fill(t::FH_17_KEYS, &[("names", &names)]));
        }
        Some(question)
    }

    /// Why Delete is disabled (FH-18).
    pub fn delete_gate(&self, create: &CreateModel) -> Option<&'static str> {
        create.delete_gate()
    }

    /// Delete refuge `id` and write at once.
    pub fn delete_refuge(
        &mut self,
        create: &mut CreateModel,
        restore: &RestoreModel,
        id: RefugeId,
    ) -> Result<Option<SaveJob>, &'static str> {
        if !self.draft_overview() {
            return Ok(None);
        }
        create.delete_refuge(id)?;
        Ok(self.save_after_overview_action(create, restore))
    }

    // ---- Check and Mint… --------------------------------------------------------------------

    /// Check: every check Mint would run, nothing written, nothing changed.
    pub fn press_check(&mut self, create: &CreateModel, node: &Node) {
        if !self.overview_shown() {
            return;
        }
        self.addendum = false;
        let (items, minted): (Vec<CheckItem>, bool) = match &self.question {
            Some(q) => (q.items.clone(), true),
            None => (create.check_all(node, false), false),
        };
        let ready = items.is_empty();
        let heading = match (ready, minted) {
            (true, true) => t::FH_29,
            (true, false) => t::FH_19,
            (false, _) => t::FH_20,
        };
        self.check = Some(CheckResult {
            ready,
            heading: heading.to_owned(),
            items: items
                .into_iter()
                .map(|i| CheckLine {
                    text: i.text,
                    goes_to: (!minted && i.goes_to != GoesTo::Overview).then_some(i.goes_to),
                })
                .collect(),
        });
    }

    /// The last Check's result.
    pub fn check_result(&self) -> Option<&CheckResult> {
        self.check.as_ref()
    }

    /// "Go to it" on a Check line: the Edit of its `goes_to`.
    pub fn go_to(&mut self, create: &mut CreateModel, goes: GoesTo) -> bool {
        match goes {
            GoesTo::Refuge(id) => self.edit_refuge(create, id),
            GoesTo::Refugium(step) => self.edit_refugium_at(create, step),
            GoesTo::Overview => false,
        }
    }

    /// Mint… on the overview: Check first. A people, refuge or key item shows the list and step
    /// 5 stays shut; else step 5 opens under the Refugium focus, where the real Mint button is
    /// gated by the same list. Mint itself never runs from here.
    pub fn press_mint(&mut self, create: &mut CreateModel, node: &Node) -> MintFromOverview {
        self.press_check(create, node);
        let only_step5 = self.check.as_ref().is_some_and(|r| {
            r.items
                .iter()
                .all(|i| i.goes_to == Some(GoesTo::Refugium(5)))
        });
        if !only_step5 || !self.edit_refugium_at(create, 5) {
            return MintFromOverview::List;
        }
        MintFromOverview::Step5
    }

    // ---- the minted placeholder ---------------------------------------------------------------

    /// The placeholder "Add a refuge (addendum)": it is visible, not functional yet, and writes
    /// nothing; it shows FH-28. `None` when the setup is not minted (a minted setup's question,
    /// or Create holding a card whatever the session shape).
    pub fn press_addendum(&mut self, create: &CreateModel) -> Option<&'static str> {
        if self.question.is_none() && create.minted().is_none() {
            return None;
        }
        self.addendum = true;
        Some(t::FH_28)
    }

    /// FH-28 while it shows.
    pub fn addendum_line(&self) -> Option<&'static str> {
        self.addendum.then_some(t::FH_28)
    }

    /// Another control was pressed: FH-28 goes.
    pub fn clear_addendum(&mut self) {
        self.addendum = false;
    }

    // ---- the add dialog ---------------------------------------------------------------------

    /// Why "+ Add a refuge" is disabled, the first that applies.
    pub fn add_gate(&self, create: &CreateModel) -> Option<String> {
        if !self.draft_overview() {
            return Some(String::new());
        }
        create.add_gate().map(str::to_owned)
    }

    /// "+ Add a refuge": the dialog opens at stage 1 (focus Adding); `Err` with the reason when
    /// it is disabled.
    pub fn add_start(&mut self, create: &CreateModel) -> Result<(), String> {
        if let Some(why) = self.add_gate(create) {
            return Err(why);
        }
        let from = create
            .add_choices()
            .into_iter()
            .next()
            .unwrap_or(StartFrom::BuildMyOwn);
        self.add = Some(AddDialog {
            stage: AddStage::Name,
            name: create.default_new_name(),
            from,
            band: Band::Middle,
        });
        self.focus = Focus::Adding;
        self.check = None;
        Ok(())
    }

    /// The stage that shows.
    pub fn add_stage(&self) -> Option<AddStage> {
        self.add.as_ref().map(|a| a.stage)
    }

    /// The name typed so far.
    pub fn add_name(&self) -> &str {
        self.add.as_ref().map_or("", |a| a.name.as_str())
    }

    /// Type the name.
    pub fn add_set_name(&mut self, name: &str) {
        if let Some(a) = self.add.as_mut() {
            a.name = name.to_owned();
        }
    }

    /// Why the typed name is refused (the name rules and a duplicate of any refuge).
    pub fn add_name_refusal(&self, create: &CreateModel) -> Option<String> {
        create.refuge_name_check(self.add_name(), None)
    }

    /// Next is enabled: stage 1 while the name is refused is not.
    pub fn add_next_enabled(&self, create: &CreateModel) -> bool {
        match self.add_stage() {
            Some(AddStage::Name) => self.add_name_refusal(create).is_none(),
            Some(_) => true,
            None => false,
        }
    }

    /// Stage 2's choices.
    pub fn add_choices(&self, create: &CreateModel) -> Vec<StartFrom> {
        create.add_choices()
    }

    /// The choice picked at stage 2.
    pub fn add_chosen(&self) -> Option<StartFrom> {
        self.add.as_ref().map(|a| a.from)
    }

    /// Pick a start at stage 2.
    pub fn add_choose(&mut self, from: StartFrom) {
        if let Some(a) = self.add.as_mut() {
            a.from = from;
        }
    }

    /// Pick the band at stage 3.
    pub fn add_set_band(&mut self, band: Band) {
        if let Some(a) = self.add.as_mut() {
            a.band = band;
        }
    }

    /// The band picked.
    pub fn add_band(&self) -> Band {
        self.add.as_ref().map_or(Band::Middle, |a| a.band)
    }

    /// Back one stage.
    pub fn add_back(&mut self) {
        if let Some(a) = self.add.as_mut() {
            a.stage = match a.stage {
                AddStage::Band => AddStage::Start,
                _ => AddStage::Name,
            };
        }
    }

    /// Cancel at any stage: the draft and the file are as they were.
    pub fn add_cancel(&mut self) {
        if self.add.take().is_some() {
            self.focus = Focus::Overview;
        }
    }

    /// Next, or at the last stage the confirm: the refuge is added in one atomic step, saved at
    /// once (the job returned) and the new refuge's target opens at step 3 ("Editing <name>.").
    /// `Err` with the reason when the stage's answer is refused.
    pub fn add_next(
        &mut self,
        create: &mut CreateModel,
        restore: &RestoreModel,
    ) -> Result<Option<SaveJob>, String> {
        let Some(a) = self.add.clone() else {
            return Ok(None);
        };
        match a.stage {
            AddStage::Name => {
                if let Some(why) = self.add_name_refusal(create) {
                    return Err(why);
                }
                self.set_stage(AddStage::Start);
                Ok(None)
            }
            AddStage::Start if !matches!(a.from, StartFrom::Copy(_)) => {
                self.set_stage(AddStage::Band);
                Ok(None)
            }
            AddStage::Start | AddStage::Band => {
                let id = create.add_refuge_as(&a.name, a.from, a.band)?;
                self.add = None;
                create.open_step(3);
                self.enter(Focus::Refuge(id));
                Ok(self.save_after_overview_action(create, restore))
            }
        }
    }

    fn set_stage(&mut self, stage: AddStage) {
        if let Some(a) = self.add.as_mut() {
            a.stage = stage;
        }
    }
}

impl SaveSession {
    /// FH-13's second line, for the dialog's copy rows.
    pub fn copy_row_title(create: &CreateModel, id: RefugeId) -> String {
        fill(t::FH_13, &[("refuge name", &create.refuge_name(id))])
    }
}
