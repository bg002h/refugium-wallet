//! The wizard's navigation state machine (UI §8, §8.1, §8.2; shaped after plan
//! A9's "§8.2 draft/live state machine").
//!
//! It decides only where the user may go, given the verdicts it is handed: every
//! gate's verdict and every refusal comes from the [`DraftView`] (plan A9 and the
//! library, plan M0b), never from here. What it implements, by spec line:
//!
//! - UI §8.1 last bullet: "A disabled "Continue" always shows its reason in text.
//!   There is no "continue without verifying"" ([`WizardModel::continue_verdict`]).
//! - UI §8.1, each "Step N opens only when …": Continue into step N needs N's
//!   entry verdict open ([`StepView::entry`](super::view::StepView::entry)).
//! - UI §10.2: "Refusals with no override in mr have none here"; a consent mr
//!   offers is given in Advanced only (plan A9a) ([`WizardModel::resolve`]).
//! - UI §8.2 "Draft setups": every step can be revisited; a change after the
//!   first plate is engraved shows `plates_to_destroy` and needs a confirmation
//!   ([`WizardModel::request_edit`]).
//! - UI §8.2 "Live setups": live at the first registration in step 8; then
//!   read-only, no step can be revisited.
//! - UI §8.2 "Resume": the app resumes at its last step.
//! - UI §8.2 "Abandon": draft setups only, listing every copy outside the app.

use super::step::{DetailLevel, Preset, Step};
use super::texts;
use super::view::{DraftView, Resolution, StepView, Verdict};

/// Where a draft is in its life (UI §8.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lifecycle {
    /// Before step 8: every step can be revisited.
    Draft,
    /// From the first registration in step 8: read-only.
    Live,
    /// Step 9 finished.
    Finished,
    /// Abandoned (drafts only).
    Abandoned,
}

/// A step's state on the rail.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepState {
    /// Passed; can be revisited in a draft.
    Done,
    /// On screen.
    Current,
    /// Reached before and passed again later (after going back); can be visited.
    Open,
    /// Not reached yet.
    Locked,
}

/// A confirmation the wizard waits for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Pending {
    /// A change of an earlier step after plates were engraved (UI §8.2): the
    /// plates `plates_to_destroy` names.
    Edit {
        /// The step being changed.
        step: Step,
        /// The plates to destroy.
        plates: Vec<String>,
    },
    /// Abandoning the draft (UI §8.2): every copy outside the app.
    Abandon,
}

/// Why an action was refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WizardError {
    /// Continue is disabled; the reason, in text.
    Blocked(String),
    /// That step has not been reached.
    NotReached,
    /// The setup is live: read-only (UI §8.2).
    Live,
    /// The draft is finished or abandoned.
    Closed,
    /// A consent needs the Advanced switch (plan A9a).
    NeedsAdvanced,
    /// No such refusal, or it has no such way out.
    NoSuchAction,
    /// A confirmation is pending; answer it first.
    Pending,
    /// No confirmation is pending.
    NothingPending,
    /// The preset is chosen at step 1 only, in Guided or Advanced.
    NotHere,
}

/// The wizard's state over one draft.
#[derive(Clone, Debug)]
pub struct WizardModel {
    draft: DraftView,
    current: Step,
    furthest: Step,
    level: DetailLevel,
    preset: Preset,
    taproot: bool,
    lifecycle: Lifecycle,
    pending: Option<Pending>,
    /// Refusals resolved by a consent, by step and index.
    consented: Vec<(Step, usize)>,
    /// The draft opened at its resume step (UI §8.2).
    resumed: bool,
}

impl WizardModel {
    /// A model over `draft`, at its resume step if it has one, else step 1.
    pub fn new(draft: DraftView) -> WizardModel {
        let current = draft.resume_at.unwrap_or(Step::Setup);
        let furthest = draft.reached.unwrap_or(current).max(current);
        let lifecycle = if furthest > Step::RegisterSigners {
            Lifecycle::Live
        } else {
            Lifecycle::Draft
        };
        WizardModel {
            preset: draft.preset,
            resumed: draft.resume_at.is_some(),
            draft,
            current,
            furthest,
            level: DetailLevel::Guided,
            taproot: false,
            lifecycle,
            pending: None,
            consented: Vec::new(),
        }
    }

    /// The draft.
    pub fn draft(&self) -> &DraftView {
        &self.draft
    }

    /// The step on screen.
    pub fn current(&self) -> Step {
        self.current
    }

    /// The current step's view.
    pub fn view(&self) -> &StepView {
        self.draft.step(self.current)
    }

    /// The furthest step reached.
    pub fn furthest(&self) -> Step {
        self.furthest
    }

    /// The header switch.
    pub fn level(&self) -> DetailLevel {
        self.level
    }

    /// The chosen preset.
    pub fn preset(&self) -> Preset {
        self.preset
    }

    /// Whether the `-tr` variant is chosen (Advanced).
    pub fn taproot(&self) -> bool {
        self.taproot
    }

    /// The draft's life.
    pub fn lifecycle(&self) -> Lifecycle {
        self.lifecycle
    }

    /// The pending confirmation.
    pub fn pending(&self) -> Option<&Pending> {
        self.pending.as_ref()
    }

    /// Whether this draft opened at its resume step.
    pub fn resumed(&self) -> bool {
        self.resumed
    }

    /// UI §8.2 "Resume": the note shown on a resumed draft.
    pub fn resume_note(&self) -> Option<String> {
        let at = self.draft.resume_at?;
        let n = at.numeral();
        Some(texts::fill(
            texts::RESUMED_AT,
            &[("<n>", n), ("<step>", at.title())],
        ))
    }

    fn open(&self) -> Result<(), WizardError> {
        match self.lifecycle {
            Lifecycle::Finished | Lifecycle::Abandoned => Err(WizardError::Closed),
            _ => Ok(()),
        }
    }

    fn idle(&self) -> Result<(), WizardError> {
        self.open()?;
        if self.pending.is_some() {
            return Err(WizardError::Pending);
        }
        Ok(())
    }

    /// Whether refusal `i` of `step` is resolved by a consent.
    pub fn is_consented(&self, step: Step, i: usize) -> bool {
        self.consented.contains(&(step, i))
    }

    /// The refusals still standing on the current step, with their indexes.
    pub fn standing(&self) -> Vec<(usize, &super::view::Refusal)> {
        self.view()
            .refusals
            .iter()
            .enumerate()
            .filter(|(i, _)| !self.is_consented(self.current, *i))
            .collect()
    }

    /// Whether the primary action is enabled, and if not why (UI §8.1).
    pub fn continue_verdict(&self) -> Verdict {
        if let Err(e) = self.idle() {
            return Verdict::Closed(match e {
                WizardError::Pending => "Answer the confirmation above first.".to_owned(),
                _ => "This setup is closed.".to_owned(),
            });
        }
        let standing = self.standing();
        match standing.as_slice() {
            [] => {}
            [(_, one)] => return Verdict::Closed(one.text.clone()),
            many => {
                return Verdict::Closed(texts::fill(
                    texts::SEVERAL_REFUSALS,
                    &[("<n>", &many.len().to_string())],
                ));
            }
        }
        match self.current.next() {
            Some(next) => self.draft.step(next).entry.clone(),
            None => Verdict::Open,
        }
    }

    /// The primary action: on to the next step, or finish at step 9. Leaving
    /// step 8 makes the setup live (UI §8 step 8, §8.2).
    pub fn proceed(&mut self) -> Result<(), WizardError> {
        self.open()?;
        if let Verdict::Closed(reason) = self.continue_verdict() {
            return Err(WizardError::Blocked(reason));
        }
        if self.current == Step::RegisterSigners {
            self.lifecycle = Lifecycle::Live;
        }
        match self.current.next() {
            Some(next) => {
                self.current = next;
                self.furthest = self.furthest.max(next);
            }
            None => self.lifecycle = Lifecycle::Finished,
        }
        Ok(())
    }

    /// A step's state on the rail.
    pub fn step_state(&self, step: Step) -> StepState {
        if step == self.current {
            StepState::Current
        } else if step > self.furthest {
            StepState::Locked
        } else if step < self.current {
            StepState::Done
        } else {
            StepState::Open
        }
    }

    /// Whether the rail may take the user to `step`.
    pub fn can_visit(&self, step: Step) -> bool {
        step != self.current
            && self.idle().is_ok()
            && self.lifecycle == Lifecycle::Draft
            && step <= self.furthest
    }

    /// Go to a reached step (UI §8.2: "Every step can be revisited" in a draft;
    /// a live setup is read-only).
    pub fn go_to(&mut self, step: Step) -> Result<(), WizardError> {
        self.idle()?;
        if step == self.current {
            return Ok(());
        }
        if self.lifecycle == Lifecycle::Live {
            return Err(WizardError::Live);
        }
        if step > self.furthest {
            return Err(WizardError::NotReached);
        }
        self.current = step;
        Ok(())
    }

    /// Back one step.
    pub fn back(&mut self) -> Result<(), WizardError> {
        let prev = self.current.prev().ok_or(WizardError::NotReached)?;
        self.go_to(prev)
    }

    /// Whether the current step can be changed: a draft, revisiting a step it
    /// has passed.
    pub fn can_edit(&self) -> bool {
        self.idle().is_ok() && self.lifecycle == Lifecycle::Draft && self.current < self.furthest
    }

    /// Change the current step (UI §8.2). With no plate engraved the change
    /// applies at once and every later step is to be done again; after the first
    /// plate, the plates `plates_to_destroy` names are shown for confirmation.
    pub fn request_edit(&mut self) -> Result<(), WizardError> {
        self.idle()?;
        if self.lifecycle == Lifecycle::Live {
            return Err(WizardError::Live);
        }
        if self.current >= self.furthest {
            return Err(WizardError::NotHere);
        }
        if self.draft.any_plate_engraved() {
            self.pending = Some(Pending::Edit {
                step: self.current,
                plates: self.draft.plates_to_destroy.clone(),
            });
        } else {
            self.apply_edit();
        }
        Ok(())
    }

    fn apply_edit(&mut self) {
        self.furthest = self.current;
        let from = self.current;
        self.consented.retain(|(s, _)| *s < from);
    }

    /// Ask to abandon the draft (UI §8.2: draft setups only).
    pub fn request_abandon(&mut self) -> Result<(), WizardError> {
        self.idle()?;
        if self.lifecycle == Lifecycle::Live {
            return Err(WizardError::Live);
        }
        self.pending = Some(Pending::Abandon);
        Ok(())
    }

    /// Confirm the pending change or the abandon.
    pub fn confirm(&mut self) -> Result<(), WizardError> {
        self.open()?;
        match self.pending.take() {
            None => Err(WizardError::NothingPending),
            Some(Pending::Edit { .. }) => {
                // TODO(plan A9, M0b): the change goes to the library; the plates
                // it names are recorded as to be destroyed.
                self.draft.plates.iter_mut().for_each(|p| {
                    p.started = false;
                    p.completed = false;
                });
                self.apply_edit();
                Ok(())
            }
            Some(Pending::Abandon) => {
                self.lifecycle = Lifecycle::Abandoned;
                Ok(())
            }
        }
    }

    /// Withdraw the pending confirmation.
    pub fn cancel(&mut self) -> Result<(), WizardError> {
        self.pending
            .take()
            .map(|_| ())
            .ok_or(WizardError::NothingPending)
    }

    /// Set the header switch.
    pub fn set_level(&mut self, level: DetailLevel) -> Result<(), WizardError> {
        self.idle()?;
        self.level = level;
        if !level.at_least_advanced() {
            self.taproot = false;
        }
        Ok(())
    }

    fn editable_setup(&self) -> Result<(), WizardError> {
        self.idle()?;
        if self.lifecycle == Lifecycle::Live {
            return Err(WizardError::Live);
        }
        if self.current != Step::Setup || self.level == DetailLevel::Manual {
            return Err(WizardError::NotHere);
        }
        // A change of preset after step 1 was passed is a change of an earlier
        // step (UI §8.2): it goes through `request_edit`.
        if self.furthest > Step::Setup {
            return Err(WizardError::NotHere);
        }
        Ok(())
    }

    /// Pick a preset at step 1.
    pub fn select_preset(&mut self, preset: Preset) -> Result<(), WizardError> {
        self.editable_setup()?;
        self.preset = preset;
        Ok(())
    }

    /// Pick `wsh` or `-tr` (Advanced only, UI §8 step 1).
    pub fn set_taproot(&mut self, taproot: bool) -> Result<(), WizardError> {
        self.editable_setup()?;
        if taproot && !self.level.at_least_advanced() {
            return Err(WizardError::NeedsAdvanced);
        }
        self.taproot = taproot;
        Ok(())
    }

    /// Take refusal `i`'s way out: give its consent (Advanced only) or go back
    /// to the step it names. A refusal with no override has no action.
    pub fn resolve(&mut self, i: usize) -> Result<(), WizardError> {
        self.idle()?;
        let refusal = self
            .view()
            .refusals
            .get(i)
            .ok_or(WizardError::NoSuchAction)?;
        match refusal.resolution.clone() {
            Resolution::NoOverride => Err(WizardError::NoSuchAction),
            Resolution::Consent { .. } => {
                if !self.level.at_least_advanced() {
                    return Err(WizardError::NeedsAdvanced);
                }
                if self.lifecycle == Lifecycle::Live {
                    return Err(WizardError::Live);
                }
                // TODO(plan A9a, M0b): the consent is passed to `create_plan`,
                // which returns the new verdicts; the fixture's refusal is one the
                // consent clears.
                if !self.is_consented(self.current, i) {
                    self.consented.push((self.current, i));
                }
                Ok(())
            }
            Resolution::ReturnTo(step) => self.go_to(step),
        }
    }
}
