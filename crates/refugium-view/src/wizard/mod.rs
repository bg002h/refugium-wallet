//! Create-wizard view model (plan U3, UI §8). Owned by the create-wizard work.
//!
//! The real gates, verdicts and texts come from plan A9 (wizard and safety
//! model), which needs the mr library API (plan M0: `create_plan`, returning
//! every refusal at once). Until then:
//!
//! - [`view`] is the typed model A9 and the library will fill, each field naming
//!   the plan id that supplies it; the screens render only this;
//! - [`machine`] is the navigation state machine (UI §8.1, §8.2): it decides
//!   where the user may go from the verdicts it is handed, and computes none:
//!   every rule is asked of A9 through [`SafetyModel`];
//! - [`store`] is the next-start plate guidance (UI §10.3), over A2's store;
//! - [`texts`] holds the spec's verbatim texts, checked against the spec;
//! - [`crate::fixtures::wizard`] supplies stand-in drafts: a clean preset, one
//!   with several refusals at once, one needing a consent, and a resumed draft.
//!
//! Nothing here mints, signs, engraves, prints or touches a seed.

pub mod machine;
pub mod step;
pub mod store;
pub mod texts;
pub mod view;

pub use machine::{Lifecycle, Pending, StepState, WizardError, WizardModel};
pub use step::{DetailLevel, Preset, Step};
pub use store::{DraftStore, StoredSetup};
pub use view::{
    AbandonItem, Change, Consented, DraftView, Edit, EditConsequence, Line, PlateMark, PresetView,
    Refusal, Resolution, SafetyModel, Section, Shown, Source, StepView, Tone, Verdict,
};
