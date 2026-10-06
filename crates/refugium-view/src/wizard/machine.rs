//! The wizard's navigation state machine (UI §8, §8.1, §8.2; shaped after plan
//! A9's "§8.2 draft/live state machine").
//!
//! It decides only where the user may go, given the verdicts it is handed. It
//! asks plan A9 ([`SafetyModel`]) for every answer that is a rule and reads it
//! back: every gate's verdict, every refusal, whether a consent clears a
//! refusal, what a change costs, which steps a change sends back, every plate
//! mark and whether the setup is live (review GUI-M1-R2-B I4, I6, I7). What it
//! keeps is the cursor, the rail, the header switch and the pending dialog. By
//! spec line:
//!
//! - UI §8.1 last bullet: "A disabled "Continue" always shows its reason in text.
//!   There is no "continue without verifying"" ([`WizardModel::continue_verdict`]).
//! - UI §8.1, each "Step N opens only when …": Continue into step N needs N's
//!   entry verdict open, after the step's own action gate.
//! - UI §10.2: "Refusals with no override in mr have none here"; a consent mr
//!   offers is given in Advanced and Manual only (plan A9a), and A9 answers it
//!   ([`WizardModel::resolve`]); a given consent stays listed and can be
//!   withdrawn ([`WizardModel::withdraw`]). Both are changes of the plan,
//!   answered by A9's [`SafetyModel::change`] like any other edit: the reach
//!   is A9's answer, and after engraving they show their cost (review
//!   GUI-M1-R3 I1).
//! - Forward, by Continue or the rail, never passes a step whose refusal
//!   stands, as A9 last answered it ([`WizardModel::continue_verdict`],
//!   [`WizardModel::can_visit`]): a defence in depth behind A9's reach.
//! - UI §8.2 "Draft setups": every step can be revisited; a change is made
//!   first, then A9's consequence for it is shown and confirmed
//!   ([`WizardModel::request_edit`]).
//! - UI §8.2 "Live setups": live at the first registration (A9's
//!   [`DraftView::live`]); then read-only, no step can be revisited.
//! - UI §8.2 "Resume": the app resumes at its last step.
//! - UI §8.2 "Abandon": draft setups only, listing every copy outside the app.

use std::rc::Rc;

use super::step::{DetailLevel, Preset, Step};
use super::texts;
use super::view::{Change, DraftView, Edit, Resolution, SafetyModel, StepView, Verdict};

/// Where a draft is in its life (UI §8.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lifecycle {
    /// No registration yet: every step can be revisited.
    Draft,
    /// From the first registration (A9's [`DraftView::live`]): read-only.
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
    /// A change already made to an earlier step after a plate was engraved (UI
    /// §8.2): A9's answer, with what it costs. Confirming keeps it; "Keep
    /// everything" undoes it.
    Edit {
        /// The step changed.
        step: Step,
        /// The preset the change picks, for a change of preset.
        preset: Option<Preset>,
        /// Whether the change picks `-tr` (`true`) or `wsh`, for a step-1
        /// pick of the variant.
        taproot: Option<bool>,
        /// A9's answer: the changed draft and its consequence.
        change: Box<Change>,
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
    a9: Rc<dyn SafetyModel>,
    current: Step,
    furthest: Step,
    level: DetailLevel,
    preset: Preset,
    taproot: bool,
    /// Finished or abandoned: the user's own acts, not a rule.
    closed: Option<Lifecycle>,
    pending: Option<Pending>,
    /// The draft opened at its resume step (UI §8.2).
    resumed: bool,
}

impl WizardModel {
    /// A model over `draft`, at its resume step if it has one, else step 1,
    /// asking `a9` for every rule.
    pub fn new(draft: DraftView, a9: Rc<dyn SafetyModel>) -> WizardModel {
        let current = draft.resume_at.unwrap_or(Step::Setup);
        let furthest = draft.reached.unwrap_or(current).max(current);
        WizardModel {
            preset: draft.preset,
            resumed: draft.resume_at.is_some(),
            draft,
            a9,
            current,
            furthest,
            level: DetailLevel::Guided,
            taproot: false,
            closed: None,
            pending: None,
        }
    }

    /// The draft, as A9 last answered it. While a change waits for its
    /// confirmation, the changed draft (UI §8.2: the change is made first).
    pub fn draft(&self) -> &DraftView {
        match &self.pending {
            Some(Pending::Edit { change, .. }) => &change.draft,
            _ => &self.draft,
        }
    }

    /// The step on screen.
    pub fn current(&self) -> Step {
        self.current
    }

    /// The current step's view.
    pub fn view(&self) -> &StepView {
        self.draft().step(self.current)
    }

    /// The furthest step reached.
    pub fn furthest(&self) -> Step {
        self.furthest
    }

    /// The header switch.
    pub fn level(&self) -> DetailLevel {
        self.level
    }

    /// The chosen preset (the pending change's, while one waits).
    pub fn preset(&self) -> Preset {
        match &self.pending {
            Some(Pending::Edit {
                preset: Some(p), ..
            }) => *p,
            _ => self.preset,
        }
    }

    /// Whether the `-tr` variant is chosen (Advanced; the pending change's,
    /// while one waits).
    pub fn taproot(&self) -> bool {
        match &self.pending {
            Some(Pending::Edit {
                taproot: Some(t), ..
            }) => *t,
            _ => self.taproot,
        }
    }

    /// The draft's life: finished and abandoned are the user's acts; live is
    /// A9's ([`DraftView::live`]).
    pub fn lifecycle(&self) -> Lifecycle {
        match self.closed {
            Some(c) => c,
            None if self.draft.live => Lifecycle::Live,
            None => Lifecycle::Draft,
        }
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
        // Spoken, so Arabic (owner decision 2026-10-06).
        Some(texts::fill(
            texts::RESUMED_AT,
            &[("<n>", &at.number().to_string()), ("<step>", at.title())],
        ))
    }

    fn open(&self) -> Result<(), WizardError> {
        match self.closed {
            Some(_) => Err(WizardError::Closed),
            None => Ok(()),
        }
    }

    fn idle(&self) -> Result<(), WizardError> {
        self.open()?;
        if self.pending.is_some() {
            return Err(WizardError::Pending);
        }
        Ok(())
    }

    fn draft_only(&self) -> Result<(), WizardError> {
        self.idle()?;
        if self.draft.live {
            return Err(WizardError::Live);
        }
        Ok(())
    }

    /// The refusals standing on the current step, as A9 last answered.
    pub fn standing(&self) -> &[super::view::Refusal] {
        &self.view().refusals
    }

    /// Whether the primary action is enabled, and if not why (UI §8.1).
    pub fn continue_verdict(&self) -> Verdict {
        if let Err(e) = self.idle() {
            return Verdict::Closed(match e {
                WizardError::Pending => texts::ANSWER_FIRST.to_owned(),
                _ => texts::SETUP_CLOSED.to_owned(),
            });
        }
        match self.pass_verdict(self.current) {
            Verdict::Open => self.earlier_refusal(self.current),
            closed => closed,
        }
    }

    /// Whether `step` may be passed forward, as A9 last answered: its standing
    /// refusals, its own action's gate, then the next step's entry gate.
    fn pass_verdict(&self, step: Step) -> Verdict {
        let view = self.draft.step(step);
        match view.refusals.as_slice() {
            [] => {}
            [one] => return Verdict::Closed(one.text.clone()),
            many => {
                return Verdict::Closed(texts::fill(
                    texts::SEVERAL_REFUSALS,
                    &[("<n>", &many.len().to_string())],
                ));
            }
        }
        if let Verdict::Closed(r) = &view.action_verdict {
            return Verdict::Closed(r.clone());
        }
        match step.next() {
            Some(next) => self.draft.step(next).entry.clone(),
            None => Verdict::Open,
        }
    }

    /// A refusal still standing on a step before `step` (review GUI-M1-R3
    /// I1): going forward from `step` would pass it.
    fn earlier_refusal(&self, step: Step) -> Verdict {
        Step::ALL
            .iter()
            .take_while(|s| **s < step)
            .find_map(|s| self.named_refusal(*s))
            .unwrap_or(Verdict::Open)
    }

    /// `step`'s first standing refusal, named with its step (and the count when
    /// there are several): the words
    /// Continue shows from a later step, and the rail's for any step it
    /// would pass that is not on screen.
    fn named_refusal(&self, step: Step) -> Option<Verdict> {
        let refusals = &self.draft.step(step).refusals;
        let r = refusals.first()?;
        // Arabic, as the rail speaks a step (`STEP_SPOKEN`): this reason is
        // also Continue's and the rail's description.
        let number = step.number().to_string();
        let count = refusals.len().to_string();
        let mut args = vec![
            ("<n>", number.as_str()),
            ("<step>", step.title()),
            ("<refusal>", r.text.as_str()),
        ];
        let template = if refusals.len() > 1 {
            args.push(("<count>", count.as_str()));
            texts::EARLIER_SEVERAL_REFUSALS
        } else {
            texts::EARLIER_REFUSAL
        };
        Some(Verdict::Closed(texts::fill(template, &args)))
    }

    /// Whether the rail may go forward from the current step to `to`: every
    /// step passed on the way must be passable, as Continue would find it. A
    /// refusal on a passed step other than the current one is named with its
    /// step, as Continue names it from a later step.
    fn forward_verdict(&self, to: Step) -> Verdict {
        if to <= self.current {
            return Verdict::Open;
        }
        // The current step's own reason first, then an earlier step's: the
        // order of `continue_verdict`, so Continue and the rail's next step
        // speak the same reason (review GUI-M1-wording-R1 M1).
        let own = self.pass_verdict(self.current);
        if !own.is_open() {
            return own;
        }
        if let Verdict::Closed(r) = self.earlier_refusal(self.current) {
            return Verdict::Closed(r);
        }
        Step::ALL
            .iter()
            .filter(|s| **s > self.current && **s < to)
            .map(|s| match self.named_refusal(*s) {
                Some(v) if *s != self.current => v,
                _ => self.pass_verdict(*s),
            })
            .find(|v| !v.is_open())
            .unwrap_or(Verdict::Open)
    }

    /// The primary action: on to the next step, or finish at step 9. A9 is told
    /// of the step entered and may answer a new draft (a registration in step 8
    /// makes the setup live, UI §8.2).
    pub fn proceed(&mut self) -> Result<(), WizardError> {
        self.open()?;
        if let Verdict::Closed(reason) = self.continue_verdict() {
            return Err(WizardError::Blocked(reason));
        }
        match self.current.next() {
            Some(next) => {
                self.current = next;
                self.furthest = self.furthest.max(next);
                // A9's answer for the step entered: its reach is the one the
                // rail opens, as after a change (review GUI-M1-R3 I1).
                if let Some(d) = self.a9.entered(&self.draft, next) {
                    self.draft = d;
                    self.take_reach();
                }
            }
            None => self.closed = Some(Lifecycle::Finished),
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

    /// Whether the rail may take the user to `step`: a reached step, and
    /// forward only past steps Continue would pass.
    pub fn can_visit(&self, step: Step) -> bool {
        step != self.current && self.visit_check(step).is_ok()
    }

    /// Why the rail will not take the user to `step`, in the words a screen
    /// reader speaks (owner decision 2026-10-06: "give the rail a spoken
    /// reason"); `None` for a step it can take and for the current step. It is
    /// [`WizardModel::go_to`]'s answer: past a standing refusal, the same
    /// reason Continue shows.
    pub fn visit_refusal(&self, step: Step) -> Option<String> {
        if step == self.current {
            return None;
        }
        let e = self.visit_check(step).err()?;
        Some(match e {
            WizardError::Blocked(reason) => reason,
            WizardError::NotReached => texts::fill(
                texts::NOT_REACHED,
                &[
                    ("<n>", &step.number().to_string()),
                    ("<step>", step.title()),
                ],
            ),
            WizardError::Live => texts::LIVE_READ_ONLY.to_owned(),
            WizardError::Pending => texts::ANSWER_FIRST.to_owned(),
            _ => texts::SETUP_CLOSED.to_owned(),
        })
    }

    /// Whether the rail may go to `step` (not the current one): a draft, a
    /// reached step, and forward only past steps Continue would pass.
    fn visit_check(&self, step: Step) -> Result<(), WizardError> {
        self.draft_only()?;
        if step > self.furthest {
            return Err(WizardError::NotReached);
        }
        if let Verdict::Closed(reason) = self.forward_verdict(step) {
            return Err(WizardError::Blocked(reason));
        }
        Ok(())
    }

    /// Go to a reached step (UI §8.2: "Every step can be revisited" in a draft;
    /// a live setup is read-only). Forward, it never passes a step whose
    /// refusal stands (review GUI-M1-R3 I1).
    pub fn go_to(&mut self, step: Step) -> Result<(), WizardError> {
        self.idle()?;
        if step == self.current {
            return Ok(());
        }
        self.visit_check(step)?;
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
        self.draft_only().is_ok() && self.current < self.furthest
    }

    /// Change the current step (UI §8.2), with a stand-in change until the
    /// step forms exist (plan A9).
    pub fn request_edit(&mut self) -> Result<(), WizardError> {
        self.make_change(Edit::StandIn)
    }

    /// Make `edit` on the current, revisited step. A9 answers the changed draft
    /// and, after a plate is engraved, what the change costs: then the change
    /// waits for the user's confirmation; otherwise it applies at once.
    fn make_change(&mut self, edit: Edit) -> Result<(), WizardError> {
        self.draft_only()?;
        if self.current >= self.furthest {
            return Err(WizardError::NotHere);
        }
        self.ask(edit);
        Ok(())
    }

    /// Ask A9 for `edit` on the current step and take its answer: at once,
    /// or, when it costs something, once the user confirms it.
    fn ask(&mut self, edit: Edit) {
        // The furthest step is the model's, not the draft's: an A9 that leaves
        // `reached` unset, or behind (a reach it echoed back before the user
        // went on), must not make an earlier-step edit look like an edit on
        // the furthest step (reviews GUI-M1-R5 M3, GUI-M1-R6 Minor 1).
        let reached = self
            .draft
            .reached
            .map_or(self.furthest, |r| r.max(self.furthest));
        let basis = DraftView {
            reached: Some(reached),
            ..self.draft.clone()
        };
        let change = self.a9.change(&basis, self.current, edit);
        let (preset, taproot) = match edit {
            Edit::Preset(p) => (Some(p), None),
            Edit::Taproot(t) => (None, Some(t)),
            Edit::Consent(_) | Edit::Withdraw(_) | Edit::StandIn => (None, None),
        };
        if change.consequence.is_some() {
            self.pending = Some(Pending::Edit {
                step: self.current,
                preset,
                taproot,
                change: Box::new(change),
            });
        } else {
            self.apply(change, preset, taproot);
        }
    }

    /// Take A9's changed draft: the steps it leaves reached are the ones the
    /// rail opens.
    fn apply(&mut self, change: Change, preset: Option<Preset>, taproot: Option<bool>) {
        self.draft = change.draft;
        self.take_reach();
        if let Some(p) = preset {
            self.preset = p;
        }
        if let Some(t) = taproot {
            self.taproot = t;
        }
    }

    /// The reach is A9's last answer ([`DraftView::reached`]), never less than
    /// the step on screen.
    fn take_reach(&mut self) {
        self.furthest = self.draft.reached.unwrap_or(self.current).max(self.current);
    }

    /// Ask to abandon the draft (UI §8.2: draft setups only).
    pub fn request_abandon(&mut self) -> Result<(), WizardError> {
        self.draft_only()?;
        self.pending = Some(Pending::Abandon);
        Ok(())
    }

    /// Whether "Abandon this draft" is offered.
    pub fn can_abandon(&self) -> bool {
        self.draft_only().is_ok()
    }

    /// Confirm the pending change or the abandon.
    pub fn confirm(&mut self) -> Result<(), WizardError> {
        self.open()?;
        match self.pending.take() {
            None => Err(WizardError::NothingPending),
            Some(Pending::Edit {
                change,
                preset,
                taproot,
                ..
            }) => {
                self.apply(*change, preset, taproot);
                Ok(())
            }
            Some(Pending::Abandon) => {
                self.closed = Some(Lifecycle::Abandoned);
                Ok(())
            }
        }
    }

    /// Withdraw the pending confirmation: a pending change is undone ("Keep
    /// everything").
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

    /// Step 1's pick entry points: open, a draft, at step 1, not Manual. A
    /// pending step-1 pick of the same kind is allowed through (the caller
    /// replaces or clears it); any other pending confirmation is refused.
    fn at_presets(&self, same_kind_pending: fn(&Pending) -> bool) -> Result<(), WizardError> {
        self.open()?;
        if self.pending.as_ref().is_some_and(|p| !same_kind_pending(p)) {
            return Err(WizardError::Pending);
        }
        if self.draft.live {
            return Err(WizardError::Live);
        }
        if self.current != Step::Setup || self.level == DetailLevel::Manual {
            return Err(WizardError::NotHere);
        }
        Ok(())
    }

    /// Pick a preset at step 1. Before step 1 is passed the pick is still a
    /// change A9 answers (it runs the plan for the pick; review GUI-M1-R3 M3);
    /// once step 1 has been passed, picking another preset is a change of an
    /// earlier step (UI §8.2), and A9 may price it. The pick is compared with
    /// the effective value ([`WizardModel::preset`]): re-picking the pending
    /// value changes nothing; picking the committed value while another pick
    /// waits withdraws it; picking a third value replaces it (review
    /// GUI-M1-R5 M2).
    pub fn select_preset(&mut self, preset: Preset) -> Result<(), WizardError> {
        self.at_presets(|p| {
            matches!(
                p,
                Pending::Edit {
                    preset: Some(_),
                    ..
                }
            )
        })?;
        if preset == self.preset() {
            return Ok(());
        }
        // A pending pick of another value: withdraw it, then judge the pick
        // against the committed draft.
        self.pending = None;
        if preset != self.preset {
            self.ask(Edit::Preset(preset));
        }
        Ok(())
    }

    /// Pick `wsh` or `-tr` (Advanced only, UI §8 step 1), before step 1 is
    /// passed. A9 answers the pick like any other edit (review GUI-M1-R3 M3);
    /// a pending pick is handled as in [`WizardModel::select_preset`].
    pub fn set_taproot(&mut self, taproot: bool) -> Result<(), WizardError> {
        self.at_presets(|p| {
            matches!(
                p,
                Pending::Edit {
                    taproot: Some(_),
                    ..
                }
            )
        })?;
        if self.furthest > Step::Setup {
            return Err(WizardError::NotHere);
        }
        if taproot && !self.level.at_least_advanced() {
            return Err(WizardError::NeedsAdvanced);
        }
        if taproot == self.taproot() {
            return Ok(());
        }
        self.pending = None;
        if taproot != self.taproot {
            self.ask(Edit::Taproot(taproot));
        }
        Ok(())
    }

    /// Take refusal `i`'s way out: give its consent (Advanced and Manual only),
    /// a change A9 answers by running the plan again (with its cost after
    /// engraving), or go back to the step it names. A refusal with no override
    /// has no action.
    pub fn resolve(&mut self, i: usize) -> Result<(), WizardError> {
        self.idle()?;
        let refusal = self.standing().get(i).ok_or(WizardError::NoSuchAction)?;
        match refusal.resolution.clone() {
            Resolution::NoOverride => Err(WizardError::NoSuchAction),
            Resolution::Consent { .. } => {
                if !self.level.at_least_advanced() {
                    return Err(WizardError::NeedsAdvanced);
                }
                self.draft_only()?;
                self.ask(Edit::Consent(i));
                Ok(())
            }
            Resolution::ReturnTo(step) => self.go_to(step),
        }
    }

    /// Withdraw consent `i` of the current step: a change A9 answers by
    /// running the plan again, with its cost after engraving (review GUI-M1-R3
    /// I1).
    pub fn withdraw(&mut self, i: usize) -> Result<(), WizardError> {
        self.draft_only()?;
        if i >= self.view().consented.len() {
            return Err(WizardError::NoSuchAction);
        }
        self.ask(Edit::Withdraw(i));
        Ok(())
    }
}
