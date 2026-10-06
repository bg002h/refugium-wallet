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
            Source::Device => "Signer",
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
    /// The primary action's label ("Continue", "Mint", "Finish").
    pub action: String,
    /// What on this screen is stand-in for a deferred phase, naming its plan
    /// id; empty when nothing is.
    pub stand_in: String,
    /// The label of a secret entry this step would hold (the secret widget, plan
    /// U1 with A5's arena), drawn as a marked placeholder, never a text field.
    pub secret_placeholder: Option<String>,
}

/// One preset card (UI §8 step 1). Supplied by M0b's preset table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PresetView {
    /// Which preset.
    pub preset: Preset,
    /// The card's title.
    pub title: String,
    /// One sentence.
    pub blurb: String,
    /// Who can spend, and when, each duration worded by the library.
    pub paths: Vec<Line>,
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
    /// The preset cards (M0b's preset table).
    pub presets: Vec<PresetView>,
    /// mr's preset notes, verbatim (the privacy note and per-preset duties).
    pub preset_notes: Vec<String>,
    /// The preset this draft started from.
    pub preset: Preset,
    /// Manual's template text (A9a: Manual's template entry is deferred).
    pub manual_template: String,
    /// One view per step, in [`Step::ALL`]'s order.
    pub steps: [StepView; 9],
    /// The step a resumed draft opens at (UI §8.2 "Resume"; A2's store).
    pub resume_at: Option<Step>,
    /// The furthest step this draft reached before it was left.
    pub reached: Option<Step>,
    /// Every plate's mark (A9, A2's store).
    pub plates: Vec<PlateMark>,
    /// What a change of an earlier step would destroy (M0b `plates_to_destroy`).
    pub plates_to_destroy: Vec<String>,
    /// What abandoning leaves outside the app (A9).
    pub abandon: Vec<AbandonItem>,
}

impl DraftView {
    /// The view of `step`.
    pub fn step(&self, step: Step) -> &StepView {
        &self.steps[step.index()]
    }

    /// Whether any plate has been engraved (UI §8.2: a change after the first
    /// plate is engraved needs a confirmation).
    pub fn any_plate_engraved(&self) -> bool {
        self.plates.iter().any(|p| p.started)
    }
}
