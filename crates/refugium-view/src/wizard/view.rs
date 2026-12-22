//! What plan A9 (wizard and safety model) and the mr library (plan M0) hand the
//! wizard's screens. Every list, count, refusal, warning and note comes from
//! the library (UI §8: "the UI never composes them"); until M0 and A9 exist,
//! these are filled from [`crate::fixtures::wizard`], never computed here.
//!
//! Each field names the plan id that will supply it.

use super::step::{DetailLevel, Preset, Step};

/// How a line is drawn. Colour never carries meaning alone (UI §5.1): each tone
/// with a meaning also has a text tag or an icon.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tone {
    /// Body text.
    #[default]
    Plain,
    /// Secondary text.
    Muted,
    /// A quorum path or a passed check (`ice`).
    Quorum,
    /// An heir's role or path (`heir`, UI §5.1).
    Heir,
    /// Something the user must act on (`amber`, with a warning icon).
    Action,
    /// A record that is in (a tick mark beside it).
    Done,
    /// A record still outstanding (an open-circle mark beside it).
    Outstanding,
}

/// Which detail levels show a line.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Shown {
    /// Every level.
    #[default]
    Always,
    /// Advanced and Manual only ("adds the numbers and the slot table", UI §8).
    Advanced,
}

/// One line of a step's content.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Line {
    /// The text: the library's, or the spec's verbatim.
    pub text: String,
    /// A short text tag drawn beside it ("Heir", "ms1", "SEALED"); may be empty.
    pub tag: String,
    /// How it is drawn.
    pub tone: Tone,
    /// Which levels show it.
    pub shown: Shown,
}

impl Line {
    /// A plain line.
    pub fn new(text: impl Into<String>) -> Line {
        Line {
            text: text.into(),
            ..Line::default()
        }
    }

    /// With a tone.
    pub fn tone(mut self, tone: Tone) -> Line {
        self.tone = tone;
        self
    }

    /// With a text tag.
    pub fn tag(mut self, tag: impl Into<String>) -> Line {
        self.tag = tag.into();
        self
    }

    /// Shown in Advanced and Manual only.
    pub fn advanced(mut self) -> Line {
        self.shown = Shown::Advanced;
        self
    }

    /// Whether `level` shows this line.
    pub fn shown_at(&self, level: DetailLevel) -> bool {
        self.shown == Shown::Always || level.at_least_advanced()
    }
}

/// A titled group of lines.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Section {
    /// The section's title.
    pub title: String,
    /// Its lines.
    pub lines: Vec<Line>,
}

impl Section {
    /// A section.
    pub fn new(title: impl Into<String>, lines: Vec<Line>) -> Section {
        Section {
            title: title.into(),
            lines,
        }
    }
}

/// Who refused (UI §10.2: "every mr guardrail is shown with mr's text").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// The mr library (`create_plan`, plan M0b).
    Mr,
    /// A signer, with the device's own text (UI §8 steps 3, 4 and 8; plan A3b).
    Device,
    /// Refugium's own gate (plan A9).
    App,
}

impl Source {
    /// Who said it, shown before the text.
    pub fn label(self) -> &'static str {
        match self {
            Source::Mr => "mr",
            Source::Device => refugium_words::wizard::SIGNER_2,
            Source::App => "Refugium",
        }
    }
}

/// What the user can do about a refusal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Resolution {
    /// "Refusals with no override in mr have none here" (UI §10.2): fix the
    /// input it names.
    NoOverride,
    /// A consent mr offers, given only in Advanced (plan A9a's flag table).
    Consent {
        /// The flag passed to the library, such as `--accept-12-word C`.
        flag: String,
    },
    /// Go back to an earlier step (UI §8 step 4: "A refusal returns to step 1
    /// or 2 with the device's reason").
    ReturnTo(Step),
}

/// One refusal or blocking warning on a step. Several may stand at once: the
/// library returns every refusal of a plan together (plan M0b `create_plan`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    /// The text, verbatim from its source.
    pub text: String,
    /// Who refused.
    pub source: Source,
    /// The way out.
    pub resolution: Resolution,
}

/// A gate's verdict (UI §8.1), as plan A9 computes it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// The step may be entered.
    Open,
    /// The step stays closed; the reason is shown in text beside the disabled
    /// "Continue" (UI §8.1: "A disabled "Continue" always shows its reason in
    /// text").
    Closed(String),
}

impl Verdict {
    /// Whether the gate is open.
    pub fn is_open(&self) -> bool {
        matches!(self, Verdict::Open)
    }
}

/// One step's screen content and gate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StepView {
    /// Which step.
    pub step: Step,
    /// The question or heading the screen asks.
    pub heading: String,
    /// One paragraph under it.
    pub intro: String,
    /// The step's content (A9, M0b, A10, A11 by step; see the fixtures).
    pub sections: Vec<Section>,
    /// Refusals standing on this step (M0b `create_plan`, A3b device texts).
    pub refusals: Vec<Refusal>,
    /// The §8.1 gate on entering this step (plan A9).
    pub entry: Verdict,
    /// The gate on this step's own primary action, such as step 4's Mint
    /// (UI §8 step 4: "the disabled reason names the letters still missing";
    /// plan A9). Checked before the next step's entry gate.
    pub action_verdict: Verdict,
    /// The consents given on this step, each kept listed with the refusal it
    /// answered so it can be seen and withdrawn (plan A9a; UI §10.2).
    pub consented: Vec<Consented>,
    /// The primary action's label ("Continue", "Mint", "Finish").
    pub action: String,
    /// What on this screen is stand-in for a deferred phase, naming its plan
    /// id; empty when nothing is.
    pub stand_in: String,
    /// The label of a secret entry this step would hold (the secret widget, plan
    /// U1 with A5's arena), drawn as a marked placeholder, never a text field.
    pub secret_placeholder: Option<String>,
}

/// A consent given on a step: the flag passed to the library and the refusal
/// it answered (plan A9a). Supplied by A9 after the plan is run again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Consented {
    /// The flag, such as `--accept-12-word E`.
    pub flag: String,
    /// The refusal it answered, verbatim.
    pub refusal: Refusal,
}

/// One preset card (UI §8 step 1). Supplied by M0b's preset table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PresetView {
    /// Which preset.
    pub preset: Preset,
    /// The card's title.
    pub title: String,
    /// mr's own description of the preset, verbatim (mr-cli
    /// `TEMPLATE_PRESETS`, third field; UI §8: the UI never composes it).
    pub blurb: String,
    /// Who can spend, and when, each duration worded by the library.
    pub paths: Vec<Line>,
    /// mr's notes for this preset, verbatim (the privacy note and its duties,
    /// mr-cli `preset_notes`), shown while the preset is selected.
    pub notes: Vec<String>,
    /// mr's alternative for this preset, worded by the library (UI §8 step 1:
    /// `3of5-2heirs` "shows mr's alternative (a to-deadline row)"); none for
    /// the others.
    pub alternative: Option<String>,
}

/// What a change of an earlier step costs (UI §8.2), returned by plan A9 for
/// that change once it is made (M0b `plates_to_destroy` and the same call's
/// other results). Never computed by the navigation.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EditConsequence {
    /// The plates `plates_to_destroy` names for this change.
    pub plates_to_destroy: Vec<String>,
    /// The seeds that need a new export or sitting.
    pub seeds_to_reexport: Vec<String>,
    /// Whether the check sheet needs a policy sitting.
    pub policy_sitting: bool,
    /// The draft registrations the change invalidates, each to delete on its
    /// device.
    pub registrations_to_delete: Vec<String>,
}

/// A change the user makes to a step of a draft (UI §8.2). Until the step
/// forms exist (plan A9), the concrete ones are a preset or the `-tr` variant
/// picked at step 1 (first or again) and a consent given or withdrawn; "Change this step" stands in for
/// every other. A consent and its withdrawal change the plan like any other
/// edit (UI §8.2, §10.2), so A9 answers them through the same
/// [`SafetyModel::change`]: the reach it leaves and, after engraving, what
/// they cost (review GUI-M1-R3 I1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edit {
    /// A preset picked at step 1, the first time or again.
    Preset(Preset),
    /// `-tr` (`true`) or `wsh` (`false`) picked at step 1 (Advanced).
    Taproot(bool),
    /// The consent of refusal `i` on the step is given (plan A9a); A9 runs
    /// the plan again.
    Consent(usize),
    /// Consent `i` of the step is withdrawn; A9 runs the plan again.
    Withdraw(usize),
    /// A stand-in change of the step's content.
    StandIn,
}

/// Plan A9's answer to a change: the draft with the change made, and, when a
/// plate has been engraved, what it costs. `None` applies the change at once.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    /// The draft after the change.
    pub draft: DraftView,
    /// What the change costs, to be confirmed before going on.
    pub consequence: Option<EditConsequence>,
}

/// Plan A9, the wizard and safety model, as the navigation asks it. The
/// machine ([`super::WizardModel`]) only asks and reads the answers: every
/// verdict, every list and the setup's life come from here. Until A9 exists
/// [`crate::fixtures::wizard::StandInA9`] answers.
pub trait SafetyModel: std::fmt::Debug {
    /// The user entered `step`; A9 records it and may answer a new draft (a
    /// registration recorded in step 8 makes the setup live, UI §8.2). The
    /// steps an answered draft leaves reached ([`DraftView::reached`]) are the
    /// ones the rail opens.
    fn entered(&self, draft: &DraftView, step: Step) -> Option<DraftView>;
    /// `edit` is made on `step` of a draft: a change of the step's content, a
    /// consent given or withdrawn ([`Edit::Consent`], [`Edit::Withdraw`]), or a
    /// step-1 pick ([`Edit::Preset`], [`Edit::Taproot`]). The answered draft's
    /// [`DraftView::reached`] is the reach the rail opens. An edit on the
    /// furthest step reached is not a change of an earlier step: it has no
    /// consequence and leaves the reach and the resume step as they are.
    fn change(&self, draft: &DraftView, step: Step, edit: Edit) -> Change;
}

/// The per-plate "engraving completed" mark (plan A9, kept in A2's store; UI §8
/// step 6). `started` is A9's step-6 queue position: the plate's payload went to
/// the SeedHammer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlateMark {
    /// The plate's label, as the kit sheets name it.
    pub label: String,
    /// Its engraving was started in step 6.
    pub started: bool,
    /// The user marked it "engraving completed".
    pub completed: bool,
}

impl PlateMark {
    /// Started and never marked: what UI §10.3's next-start guidance is about.
    pub fn unfinished(&self) -> bool {
        self.started && !self.completed
    }
}

/// One copy outside the app that abandoning a draft leaves behind, with its
/// guide (UI §8.2 "Abandon"; plan A9's abandon list, `plates_to_destroy` from
/// M0b).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AbandonItem {
    /// What it is.
    pub what: String,
    /// What to do with it.
    pub guide: String,
}

/// One draft setup as the wizard shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DraftView {
    /// The setup code the user chose (UI §11).
    pub code: String,
    /// The preset cards (M0b's preset table), each with its own notes.
    pub presets: Vec<PresetView>,
    /// The draft's preset.
    pub preset: Preset,
    /// Whether the setup is live: a registration is recorded in step 8 or
    /// later (UI §8.2; plan A9 over A2's registration records). A live setup is
    /// read-only and is never abandoned.
    pub live: bool,
    /// Manual's template text (A9a: Manual's template entry is deferred).
    pub manual_template: String,
    /// One view per step, in [`Step::ALL`]'s order.
    pub steps: [StepView; 9],
    /// The step a resumed draft opens at (UI §8.2 "Resume"; A2's store).
    pub resume_at: Option<Step>,
    /// The furthest step this draft reached before it was left.
    pub reached: Option<Step>,
    /// Every plate's mark (A9, A2's store). The navigation never changes it.
    pub plates: Vec<PlateMark>,
    /// What abandoning leaves outside the app (A9).
    pub abandon: Vec<AbandonItem>,
}

impl DraftView {
    /// The view of `step`.
    pub fn step(&self, step: Step) -> &StepView {
        &self.steps[step.index()]
    }

    /// The card of `preset`.
    pub fn preset_view(&self, preset: Preset) -> Option<&PresetView> {
        self.presets.iter().find(|p| p.preset == preset)
    }
}
